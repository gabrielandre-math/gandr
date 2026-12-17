//! Executáveis autocontidos (`gandr compilar programa.gandr`).
//!
//! O executável é uma cópia do próprio runtime do Gandr (o binário `gandr`)
//! com o programa anexado no fim do arquivo: o bytecode de cada arquivo do
//! projeto (módulos e pacotes incluídos), o texto de cada arquivo (para os
//! erros mostrarem o trecho, a linha e a coluna) e o que a execução precisa
//! (globais, módulos de `importar("nome")`). Depois da carga vem um trailer
//! de tamanho fixo:
//!
//! ```text
//! [runtime][carga][GANDREXE][versão u32][tamanho u64][SHA-256 da carga][zeros]
//! ```
//!
//! Ao iniciar, o runtime lê os últimos bytes do próprio arquivo; se achar o
//! trailer, confere a soma e executa a carga direto, passando todos os
//! argumentos para `sistema.argumentos()`. Sem trailer, é o `gandr` de sempre.
//!
//! No macOS o trailer não pode ficar depois da assinatura do código: a carga
//! entra no fim do segmento `__LINKEDIT` (ver [`macho`]) e, depois de
//! assinar de novo com `codesign -s -`, fica logo antes da assinatura.

use crate::{Dinamico, Modulo, Projeto};
use gandr_bytecode::serial::{self, Escritor, Leitor, R};
use gandr_diagnosticos::Fonte;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::rc::Rc;

pub mod macho;

/// Assinatura do trailer.
pub const MAGICA_TRAILER: &[u8; 8] = b"GANDREXE";
/// Versão do trailer.
pub const VERSAO_TRAILER: u32 = 1;
/// Tamanho do trailer em bytes.
pub const TAMANHO_TRAILER: usize = 64;
/// Assinatura da carga.
const MAGICA_CARGA: &[u8; 4] = b"GDRP";
/// Versão do formato da carga (o bytecode tem a versão dele, em [`serial`]).
const VERSAO_CARGA: u32 = 1;

/// Opções gravadas junto do programa.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OpcoesCarga {
    /// O programa pode chamar bibliotecas nativas (`externo`).
    pub permitir_ffi: bool,
}

/// O programa lido de volta da carga, pronto para [`crate::executar_projeto`].
pub struct ProgramaEmbutido {
    pub projeto: Projeto,
    pub opcoes: OpcoesCarga,
}

/// Impressão digital do que o bytecode supõe do runtime: a versão do
/// formato e a ordem das funções e métodos da biblioteca (as instruções
/// `NATIVA` e `CHAMA_METODO` usam a posição na tabela). Um runtime com outra
/// biblioteca recusa a carga em vez de chamar a função errada.
pub fn impressao_runtime() -> [u8; 32] {
    let mut s = format!("formato {}\n", serial::VERSAO_FORMATO);
    for n in gandr_semantica::NATIVAS {
        s.push_str(n.nome);
        s.push('\n');
    }
    for n in gandr_semantica::externo::NATIVAS_OCULTAS {
        s.push_str(n);
        s.push('\n');
    }
    for m in gandr_semantica::METODOS {
        s.push_str(&format!("{}.{}\n", m.receptor as u8, m.nome));
    }
    gandr_pacotes::soma::sha256_bytes(s.as_bytes())
}

/// O programa compilado (todos os arquivos) em bytes.
pub fn empacotar(p: &Projeto, opcoes: &OpcoesCarga) -> Vec<u8> {
    let mut e = Escritor::novo();
    e.bytes.extend_from_slice(MAGICA_CARGA);
    e.bytes.extend_from_slice(&VERSAO_CARGA.to_le_bytes());
    e.texto(env!("CARGO_PKG_VERSION"));
    e.bytes.extend_from_slice(&impressao_runtime());
    e.bool(opcoes.permitir_ffi);
    e.usize(p.nglobais);
    e.usize(p.nomes_globais.len());
    for n in &p.nomes_globais {
        match n {
            None => e.u8(0),
            Some(n) => {
                e.u8(1);
                e.texto(n);
            }
        }
    }
    e.usize(p.modulos.len());
    for m in &p.modulos {
        e.texto(&m.fonte.nome);
        e.texto(&m.fonte.texto);
        e.u32(m.base);
        e.texto(&m.chave);
    }
    e.usize(p.protos.len());
    for proto in &p.protos {
        serial::gravar_proto(&mut e, proto);
    }
    e.usize(p.dinamicos.len());
    for d in &p.dinamicos {
        e.texto(&d.chave);
        e.texto(&d.nome);
        e.usize(d.proto);
        e.bool(d.so_dinamico);
        e.usize(d.exportados.len());
        for (n, g) in &d.exportados {
            e.texto(n);
            e.u32(*g);
        }
    }
    e.bytes
}

/// Um arquivo vazio de árvore: o executável só precisa do texto (para os
/// erros) e do bytecode.
fn arvore_vazia() -> gandr_sintaxe::ast::Programa {
    gandr_sintaxe::ast::Programa {
        nivel: None,
        instrucoes: Vec::new(),
        documentacao: Vec::new(),
        dicas: Default::default(),
        substituidos: Vec::new(),
    }
}

/// Lê de volta o que [`empacotar`] gravou.
pub fn desempacotar(bytes: &[u8]) -> R<ProgramaEmbutido> {
    let mut l = Leitor::novo(bytes);
    if l.fatia(4).ok() != Some(&MAGICA_CARGA[..]) {
        return l.erro("o programa embutido não tem a assinatura do Gandr");
    }
    let v = l.fatia(4)?;
    let v = u32::from_le_bytes([v[0], v[1], v[2], v[3]]);
    if v != VERSAO_CARGA {
        return l.erro(format!(
            "o programa embutido está na versão {v} do formato; este runtime lê a versão {VERSAO_CARGA}"
        ));
    }
    let versao = l.texto()?;
    let impressao = l.fatia(32)?;
    if impressao != impressao_runtime() {
        return l.erro(format!(
            "o programa foi compilado pelo gandr {versao}, com outra biblioteca padrão; este runtime é o gandr {}",
            env!("CARGO_PKG_VERSION")
        ));
    }
    let opcoes = OpcoesCarga {
        permitir_ffi: l.bool()?,
    };
    let nglobais = l.usize()?;
    let n = l.tamanho()?;
    let mut nomes_globais = Vec::with_capacity(n);
    for _ in 0..n {
        nomes_globais.push(if l.bool()? { Some(l.texto()?) } else { None });
    }
    let n = l.tamanho()?;
    let mut modulos = Vec::with_capacity(n);
    for _ in 0..n {
        let nome = l.texto()?;
        let texto = l.texto()?;
        let base = l.u32()?;
        let chave = l.texto()?;
        modulos.push(Modulo {
            fonte: Fonte::new(nome.to_string(), texto.to_string()),
            base,
            chave: chave.to_string(),
            arvore: arvore_vazia(),
            resolucao: Default::default(),
            alvo_dinamico: false,
            so_dinamico: false,
            nivel_proprio: None,
        });
    }
    let n = l.tamanho()?;
    let mut protos = Vec::with_capacity(n);
    for _ in 0..n {
        protos.push(Rc::new(serial::ler_proto(&mut l)?));
    }
    if protos.len() != modulos.len() {
        return l.erro("o número de arquivos e de bytecodes não bate");
    }
    let n = l.tamanho()?;
    let mut dinamicos = Vec::with_capacity(n);
    for _ in 0..n {
        let chave = l.texto()?;
        let nome = l.texto()?;
        let proto = l.usize()?;
        if proto >= protos.len() {
            return l.erro("módulo dinâmico aponta para um arquivo que não existe");
        }
        let so_dinamico = l.bool()?;
        let k = l.tamanho()?;
        let mut exportados = Vec::with_capacity(k);
        for _ in 0..k {
            exportados.push((l.texto()?, l.u32()?));
        }
        dinamicos.push(Dinamico {
            chave,
            nome,
            proto,
            so_dinamico,
            exportados,
        });
    }
    if l.restante() != 0 {
        return l.erro("sobraram bytes depois do programa embutido");
    }
    Ok(ProgramaEmbutido {
        projeto: Projeto {
            modulos,
            protos,
            nglobais,
            avisos: Vec::new(),
            nomes_globais,
            dinamicos,
        },
        opcoes,
    })
}

/// O trailer que fecha a carga.
fn trailer(carga: &[u8]) -> [u8; TAMANHO_TRAILER] {
    let mut t = [0u8; TAMANHO_TRAILER];
    t[..8].copy_from_slice(MAGICA_TRAILER);
    t[8..12].copy_from_slice(&VERSAO_TRAILER.to_le_bytes());
    t[12..20].copy_from_slice(&(carga.len() as u64).to_le_bytes());
    t[20..52].copy_from_slice(&gandr_pacotes::soma::sha256_bytes(carga));
    t
}

/// Formato do executável do runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Formato {
    /// Linux e outros Unix.
    Elf,
    /// macOS.
    MachO,
    /// Windows.
    Pe,
    Desconhecido,
}

impl Formato {
    pub fn de_bytes(b: &[u8]) -> Formato {
        if b.starts_with(b"\x7fELF") {
            Formato::Elf
        } else if b.starts_with(b"MZ") {
            Formato::Pe
        } else if macho::eh_macho(b) {
            Formato::MachO
        } else {
            Formato::Desconhecido
        }
    }

    pub fn nome(self) -> &'static str {
        match self {
            Formato::Elf => "ELF (Linux)",
            Formato::MachO => "Mach-O (macOS)",
            Formato::Pe => "PE (Windows)",
            Formato::Desconhecido => "desconhecido",
        }
    }
}

/// O runtime com a carga anexada. No macOS, a assinatura antiga do runtime
/// sai e o executável precisa ser assinado de novo (`codesign -s -`).
pub fn anexar(runtime: &[u8], carga: &[u8]) -> Result<Vec<u8>, String> {
    if achar_carga(runtime).is_some() {
        return Err(
            "o runtime escolhido já tem um programa embutido; use o gandr original".to_string(),
        );
    }
    let t = trailer(carga);
    match Formato::de_bytes(runtime) {
        Formato::MachO => macho::anexar(runtime, carga, &t),
        _ => {
            let mut v = Vec::with_capacity(runtime.len() + carga.len() + TAMANHO_TRAILER);
            v.extend_from_slice(runtime);
            v.extend_from_slice(carga);
            v.extend_from_slice(&t);
            Ok(v)
        }
    }
}

/// Lê um trailer que termina exatamente em `fim` e devolve (início da carga, tamanho).
fn trailer_em(b: &[u8], fim: usize) -> Option<(usize, usize)> {
    if fim < TAMANHO_TRAILER || fim > b.len() {
        return None;
    }
    let t = &b[fim - TAMANHO_TRAILER..fim];
    if &t[..8] != MAGICA_TRAILER {
        return None;
    }
    let tam = u64::from_le_bytes(t[12..20].try_into().ok()?) as usize;
    let inicio = (fim - TAMANHO_TRAILER).checked_sub(tam)?;
    Some((inicio, tam))
}

/// A carga de um executável inteiro já lido (testes e `anexar`).
pub fn achar_carga(b: &[u8]) -> Option<Result<&[u8], String>> {
    let fim = trailer_em(b, b.len())
        .map(|_| b.len())
        .or_else(|| macho::fim_da_carga(b).filter(|&f| trailer_em(b, f).is_some()))?;
    Some(verificar(&b[..fim]))
}

/// Confere versão e soma do trailer que fecha `b`.
fn verificar(b: &[u8]) -> Result<&[u8], String> {
    let t = &b[b.len() - TAMANHO_TRAILER..];
    let versao = u32::from_le_bytes(t[8..12].try_into().unwrap());
    if versao != VERSAO_TRAILER {
        return Err(format!(
            "o programa embutido usa a versão {versao} do trailer; este runtime lê a versão {VERSAO_TRAILER}"
        ));
    }
    let (inicio, tam) = trailer_em(b, b.len()).ok_or("trailer inválido")?;
    let carga = &b[inicio..inicio + tam];
    if gandr_pacotes::soma::sha256_bytes(carga) != t[20..52] {
        return Err(
            "a soma de verificação não confere: o executável foi alterado ou corrompido"
                .to_string(),
        );
    }
    Ok(carga)
}

/// Procura um programa embutido no arquivo `exe` sem ler o arquivo inteiro
/// quando não há nenhum (o caso de todo `gandr` comum ao iniciar).
pub fn carga_do_arquivo(exe: &Path) -> Option<Result<Vec<u8>, String>> {
    let mut f = std::fs::File::open(exe).ok()?;
    let tam = f.metadata().ok()?.len();
    if tam < TAMANHO_TRAILER as u64 {
        return None;
    }
    let mut fim = [0u8; TAMANHO_TRAILER];
    f.seek(SeekFrom::Start(tam - TAMANHO_TRAILER as u64)).ok()?;
    f.read_exact(&mut fim).ok()?;
    let no_fim = &fim[..8] == MAGICA_TRAILER;
    if !no_fim {
        // no macOS a assinatura vem depois da carga
        let mut cab = [0u8; 4];
        f.seek(SeekFrom::Start(0)).ok()?;
        f.read_exact(&mut cab).ok()?;
        if !macho::eh_macho(&cab) {
            return None;
        }
    }
    let mut tudo = Vec::new();
    f.seek(SeekFrom::Start(0)).ok()?;
    if let Err(e) = f.read_to_end(&mut tudo) {
        return Some(Err(format!("não consegui ler o executável: {e}")));
    }
    achar_carga(&tudo).map(|r| r.map(<[u8]>::to_vec))
}

/// O programa embutido no executável que está rodando, se houver.
pub fn programa_embutido() -> Option<Result<ProgramaEmbutido, String>> {
    let exe = std::env::current_exe().ok()?;
    let carga = carga_do_arquivo(&exe)?;
    Some(carga.and_then(|c| {
        desempacotar(&c).map_err(|e| format!("o programa embutido está estragado: {e}"))
    }))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn projeto(texto: &str) -> Projeto {
        let ler = |_: &Path| None;
        match crate::compilar_projeto(Path::new("p.gandr"), "p.gandr", texto, &ler) {
            Ok(p) => p,
            Err((_, d)) => panic!("{d:?}"),
        }
    }

    #[test]
    fn carga_vai_e_volta() {
        let p = projeto(
            "var x = 2;\nfunção f(n: inteiro): inteiro { retorna n * x; }\nescreva(f(21));\n",
        );
        let opcoes = OpcoesCarga { permitir_ffi: true };
        let b = empacotar(&p, &opcoes);
        let q = desempacotar(&b).unwrap();
        assert_eq!(q.opcoes, opcoes);
        assert_eq!(empacotar(&q.projeto, &opcoes), b);
        assert_eq!(q.projeto.modulos[0].fonte.texto, p.modulos[0].fonte.texto);
    }

    #[test]
    fn trailer_no_fim_de_um_elf() {
        let runtime = b"\x7fELF qualquer coisa".to_vec();
        let carga = b"GDRP...".to_vec();
        let exe = anexar(&runtime, &carga).unwrap();
        assert!(exe.starts_with(&runtime));
        assert_eq!(achar_carga(&exe).unwrap().unwrap(), &carga[..]);
        assert!(achar_carga(&runtime).is_none());
        // um byte trocado na carga é percebido
        let mut estragado = exe.clone();
        estragado[runtime.len() + 1] ^= 1;
        let e = achar_carga(&estragado).unwrap().unwrap_err();
        assert!(e.contains("soma"), "{e}");
        // um runtime que já tem programa não recebe outro
        assert!(anexar(&exe, &carga).is_err());
    }

    #[test]
    fn carga_estragada_e_recusada() {
        let p = projeto("escreva(1);\n");
        let mut b = empacotar(&p, &OpcoesCarga::default());
        assert!(desempacotar(&b[..b.len() - 2]).is_err());
        b[20] ^= 0x55;
        assert!(desempacotar(&b).is_err());
    }
}
