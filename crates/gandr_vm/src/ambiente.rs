//! O que o programa enxerga do mundo de fora: relógio, sorteio, arquivos,
//! variáveis do sistema e rede. A máquina pede tudo isso ao [`Ambiente`]
//! (`crate::Ambiente`), nunca direto ao sistema operacional, para que o
//! corretor, os testes e o editor web rodem a resposta isolada.
//!
//! As funções daqui são o comportamento padrão (o disco de verdade), usado
//! pelo terminal. [`Isolado`] embrulha outro ambiente e troca o disco por
//! arquivos em memória (ou recusa arquivos), não deixa ler variáveis do
//! sistema nem usar a rede, fixa a semente do sorteio (também a dos bytes
//! "seguros" do `cripto`) e faz `tempo.dormir` só adiantar o relógio, sem
//! esperar de verdade.

use crate::{relogio, Ambiente, ErroExec, Resultado};
use std::collections::{HashMap, HashSet};

/// Erro E3060 de um arquivo que não pôde ser usado.
pub fn erro_arquivo(caminho: &str, e: &std::io::Error) -> ErroExec {
    let motivo = match e.kind() {
        std::io::ErrorKind::NotFound => "o arquivo não existe".to_string(),
        _ => gandr_diagnosticos::erro_sistema(e),
    };
    ErroExec::novo(
        "E3060",
        format!("não consegui usar o arquivo \"{caminho}\": {motivo}"),
    )
    .sugerindo(
        "confira o caminho; caminhos relativos partem da pasta onde o programa foi executado",
    )
}

thread_local! {
    static CAIXA_FECHADA: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Fecha (ou abre) a caixa nesta thread: com ela fechada, os ambientes que
/// usam o disco, os processos, as variáveis do sistema, a rede e as
/// bibliotecas nativas do jeito padrão recusam tudo isso (E3064 e E3120), como
/// no navegador. O app de computador fecha a caixa nas threads que rodam os
/// programas dos alunos, para o programa fazer lá o mesmo que no editor web.
pub fn fechar_caixa(fechada: bool) {
    CAIXA_FECHADA.with(|c| c.set(fechada));
}

/// A caixa desta thread está fechada? (veja [`fechar_caixa`])
pub fn caixa_fechada() -> bool {
    CAIXA_FECHADA.with(|c| c.get())
}

// ----- a pasta em memória do editor --------------------------------------------

/// Os arquivos do projeto aberto no editor web ou no app: o programa lê e
/// grava aqui, e o editor recebe o que mudou no fim da execução.
#[derive(Debug, Default)]
pub struct PastaEmMemoria {
    arquivos: HashMap<String, String>,
    pastas: HashSet<String>,
    /// Caminhos gravados ou apagados pelo programa.
    mudados: std::collections::BTreeSet<String>,
}

/// A pasta que as máquinas de uma execução dividem (o app usa vários núcleos).
pub type PastaDividida = std::sync::Arc<std::sync::Mutex<PastaEmMemoria>>;

thread_local! {
    static PASTA: std::cell::RefCell<Option<PastaDividida>> = const { std::cell::RefCell::new(None) };
}

/// Enquanto existir, os programas desta linha de execução usam a pasta em
/// memória no lugar do disco.
pub struct UsandoPasta {
    pasta: PastaDividida,
    antes: Option<PastaDividida>,
}

/// Troca o disco desta linha de execução pelos `arquivos` em memória.
pub fn usar_pasta(arquivos: impl IntoIterator<Item = (String, String)>) -> UsandoPasta {
    let pasta = PastaEmMemoria {
        arquivos: arquivos.into_iter().collect(),
        ..PastaEmMemoria::default()
    };
    let pasta = std::sync::Arc::new(std::sync::Mutex::new(pasta));
    let antes = trocar_pasta(Some(pasta.clone()));
    UsandoPasta { pasta, antes }
}

impl UsandoPasta {
    /// O que o programa gravou (`Some`) ou apagou (`None`), por caminho.
    pub fn mudancas(&self) -> Vec<(String, Option<String>)> {
        let p = self.pasta.lock().unwrap_or_else(|e| e.into_inner());
        p.mudancas()
    }
}

/// O que o programa mudou até agora na pasta em memória desta linha.
pub fn mudancas_da_pasta() -> Vec<(String, Option<String>)> {
    em_memoria(|p| p.mudancas()).unwrap_or_default()
}

impl Drop for UsandoPasta {
    fn drop(&mut self) {
        trocar_pasta(self.antes.take());
    }
}

/// Põe a pasta em memória desta linha e devolve a que havia.
pub(crate) fn trocar_pasta(nova: Option<PastaDividida>) -> Option<PastaDividida> {
    PASTA.with(|p| std::mem::replace(&mut *p.borrow_mut(), nova))
}

pub(crate) fn pasta_da_linha() -> Option<PastaDividida> {
    PASTA.with(|p| p.borrow().clone())
}

/// Faz a operação na pasta em memória, se há uma (senão, `None`: vale o disco).
pub(crate) fn em_memoria<T>(f: impl FnOnce(&mut PastaEmMemoria) -> T) -> Option<T> {
    let pasta = pasta_da_linha()?;
    let mut p = pasta.lock().unwrap_or_else(|e| e.into_inner());
    Some(f(&mut p))
}

/// Caminho dentro da pasta do projeto: sem "./", barras repetidas nem ".."
/// que sobe além da raiz. A raiz é o texto vazio.
pub(crate) fn limpo(caminho: &str) -> String {
    let mut partes: Vec<&str> = Vec::new();
    for p in caminho.split(['/', '\\']) {
        match p {
            "" | "." => {}
            ".." => {
                partes.pop();
            }
            p => partes.push(p),
        }
    }
    partes.join("/")
}

fn nao_existe(caminho: &str) -> ErroExec {
    erro_arquivo(caminho, &std::io::Error::from(std::io::ErrorKind::NotFound))
}

impl PastaEmMemoria {
    fn mudancas(&self) -> Vec<(String, Option<String>)> {
        self.mudados
            .iter()
            .map(|c| (c.clone(), self.arquivos.get(c).cloned()))
            .collect()
    }

    /// Um programa não troca nem apaga os arquivos de código do projeto.
    fn conferir_gravar(&self, caminho: &str) -> Resultado<()> {
        if caminho.is_empty() || self.pastas.contains(caminho) {
            return Err(ErroExec::novo(
                "E3060",
                format!("não consegui usar o arquivo \"{caminho}\": o nome é de uma pasta"),
            ));
        }
        if caminho.ends_with(".gandr") && self.arquivos.contains_key(caminho) {
            return Err(ErroExec::novo(
                "E3060",
                format!("não consegui usar o arquivo \"{caminho}\": ele é código do projeto, e o programa não pode mudar"),
            )
            .sugerindo("grave num arquivo com outro nome, como \"dados.txt\""));
        }
        Ok(())
    }

    pub(crate) fn ler_arquivo(&mut self, c: &str) -> Resultado<String> {
        self.arquivos.get(c).cloned().ok_or_else(|| nao_existe(c))
    }

    pub(crate) fn gravar_arquivo(
        &mut self,
        c: &str,
        texto: &str,
        acrescentar: bool,
    ) -> Resultado<()> {
        self.conferir_gravar(c)?;
        if !self.mudados.contains(c) {
            self.mudados.insert(c.to_string());
        }
        let atual = self.arquivos.entry(c.to_string()).or_default();
        if !acrescentar {
            atual.clear();
        }
        atual.push_str(texto);
        Ok(())
    }

    pub(crate) fn ler_bytes(&mut self, c: &str) -> Resultado<Vec<u8>> {
        self.arquivos
            .get(c)
            .map(|t| t.as_bytes().to_vec())
            .ok_or_else(|| nao_existe(c))
    }

    pub(crate) fn gravar_bytes(&mut self, c: &str, bytes: &[u8]) -> Resultado<()> {
        match std::str::from_utf8(bytes) {
            Ok(t) => self.gravar_arquivo(c, t, false),
            Err(_) => Err(ErroExec::novo(
                "E3060",
                format!("não consegui usar o arquivo \"{c}\": o editor só guarda arquivos de texto"),
            )
            .sugerindo("use `mostrar()` para ver a imagem na saída, ou rode com `gandr executar` no terminal")),
        }
    }

    pub(crate) fn existe_arquivo(&mut self, c: &str) -> Resultado<bool> {
        Ok(self.arquivos.contains_key(c) || self.e_pasta(c)?)
    }

    pub(crate) fn remover_arquivo(&mut self, c: &str) -> Resultado<()> {
        if !self.arquivos.contains_key(c) {
            return Err(nao_existe(c));
        }
        self.conferir_gravar(c)?;
        self.arquivos.remove(c);
        self.mudados.insert(c.to_string());
        Ok(())
    }

    pub(crate) fn listar_pasta(&mut self, pasta: &str) -> Resultado<Vec<String>> {
        if !self.e_pasta(pasta)? {
            return Err(nao_existe(pasta));
        }
        let mut nomes = std::collections::BTreeSet::new();
        for caminho in self.arquivos.keys().chain(self.pastas.iter()) {
            let resto = match pasta {
                "" => Some(caminho.as_str()),
                _ => caminho
                    .strip_prefix(pasta)
                    .and_then(|r| r.strip_prefix('/')),
            };
            if let Some(nome) = resto.and_then(|r| r.split('/').next()) {
                nomes.insert(nome.to_string());
            }
        }
        Ok(nomes.into_iter().collect())
    }

    pub(crate) fn apagar_caminho(&mut self, c: &str) -> Resultado<()> {
        if self.pastas.contains(c) && self.listar_pasta(c)?.is_empty() {
            self.pastas.remove(c);
            return Ok(());
        }
        if self.e_pasta(c)? {
            let e = std::io::Error::from(std::io::ErrorKind::DirectoryNotEmpty);
            return Err(erro_arquivo(c, &e));
        }
        self.remover_arquivo(c)
    }

    pub(crate) fn e_pasta(&mut self, c: &str) -> Resultado<bool> {
        let dentro = |k: &String| k.strip_prefix(c).is_some_and(|r| r.starts_with('/'));
        Ok(c.is_empty() || self.pastas.contains(c) || self.arquivos.keys().any(dentro))
    }

    pub(crate) fn e_arquivo(&mut self, c: &str) -> Resultado<bool> {
        Ok(self.arquivos.contains_key(c))
    }

    pub(crate) fn criar_pasta(&mut self, c: &str) -> Resultado<()> {
        // a pasta e as que faltarem no caminho, como `create_dir_all`
        for (i, _) in c.match_indices('/').chain([(c.len(), "")]) {
            if i > 0 {
                self.pastas.insert(c[..i].to_string());
            }
        }
        Ok(())
    }

    pub(crate) fn tamanho_arquivo(&mut self, c: &str) -> Resultado<u64> {
        Ok(self.ler_bytes(c)?.len() as u64)
    }

    pub(crate) fn copiar_arquivo(&mut self, de: &str, para: &str) -> Resultado<()> {
        let t = self.ler_arquivo(de)?;
        self.gravar_arquivo(para, &t, false)
    }

    pub(crate) fn mover_arquivo(&mut self, de: &str, para: &str) -> Resultado<()> {
        let t = self.ler_arquivo(de)?;
        self.conferir_gravar(para)?;
        self.remover_arquivo(de)?;
        self.gravar_arquivo(para, &t, false)
    }

    pub(crate) fn pasta_atual(&mut self) -> Resultado<String> {
        Ok("/".to_string())
    }
}

/// Erro E3064: o ambiente não deixa usar o recurso.
pub fn erro_bloqueado(recurso: &str) -> ErroExec {
    ErroExec::novo(
        "E3064",
        format!("este ambiente não deixa usar {recurso}"),
    )
    .explicando("a correção automática, os testes e o editor web rodam o programa isolado, sem acesso ao disco, a outros programas nem à rede")
    .sugerindo("a entrada vem de `leia()` e a resposta sai por `escreva()`")
}

pub(crate) fn ler_do_disco(caminho: &str) -> Resultado<String> {
    std::fs::read_to_string(caminho).map_err(|e| erro_arquivo(caminho, &e))
}

pub(crate) fn gravar_no_disco(caminho: &str, texto: &str, acrescentar: bool) -> Resultado<()> {
    use std::io::Write;
    if acrescentar {
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(caminho)
            .map_err(|e| erro_arquivo(caminho, &e))?;
        f.write_all(texto.as_bytes())
            .map_err(|e| erro_arquivo(caminho, &e))
    } else {
        std::fs::write(caminho, texto.as_bytes()).map_err(|e| erro_arquivo(caminho, &e))
    }
}

pub(crate) fn existe_no_disco(caminho: &str) -> bool {
    std::path::Path::new(caminho).exists()
}

pub(crate) fn remover_do_disco(caminho: &str) -> Resultado<()> {
    std::fs::remove_file(caminho).map_err(|e| erro_arquivo(caminho, &e))
}

pub(crate) fn listar_no_disco(pasta: &str) -> Resultado<Vec<String>> {
    let mut nomes: Vec<String> = std::fs::read_dir(pasta)
        .map_err(|e| erro_arquivo(pasta, &e))?
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    nomes.sort();
    Ok(nomes)
}

pub(crate) fn apagar_do_disco(caminho: &str) -> Resultado<()> {
    let p = std::path::Path::new(caminho);
    let r = if p.is_dir() {
        std::fs::remove_dir(p)
    } else {
        std::fs::remove_file(p)
    };
    r.map_err(|e| erro_arquivo(caminho, &e))
}

/// Erro E3073 de um programa externo que não pôde rodar.
pub fn erro_processo(programa: &str, motivo: &str) -> ErroExec {
    ErroExec::novo(
        "E3073",
        format!("não consegui executar \"{programa}\": {motivo}"),
    )
    .sugerindo(
        "confira o nome do programa; os argumentos vão no segundo parâmetro, como vetor de textos",
    )
}

pub(crate) fn executar_no_sistema(
    programa: &str,
    args: &[String],
) -> Resultado<(i64, String, String)> {
    let saida = std::process::Command::new(programa)
        .args(args)
        .output()
        .map_err(|e| {
            let motivo = match e.kind() {
                std::io::ErrorKind::NotFound => "o programa não foi encontrado".to_string(),
                _ => gandr_diagnosticos::erro_sistema(&e),
            };
            erro_processo(programa, &motivo)
        })?;
    Ok((
        saida.status.code().unwrap_or(-1) as i64,
        String::from_utf8_lossy(&saida.stdout).into_owned(),
        String::from_utf8_lossy(&saida.stderr).into_owned(),
    ))
}

/// Caminho de pasta normalizado para os arquivos em memória: sem "./" no
/// começo nem "/" no fim; a pasta atual vira o texto vazio.
fn pasta_em_memoria(pasta: &str) -> String {
    let p = pasta.trim_end_matches('/');
    let p = p.strip_prefix("./").unwrap_or(p);
    if p == "." {
        String::new()
    } else {
        p.to_string()
    }
}

/// Os arquivos em memória guardam texto. Um arquivo binário que não é UTF-8
/// válido (uma imagem PNG) é guardado com esta marca na frente e um
/// caractere de U+0000 a U+00FF por byte.
const MARCA_BINARIO: char = '\u{10FFFE}';

fn bytes_para_memoria(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(t) if !t.starts_with(MARCA_BINARIO) => t.to_string(),
        _ => std::iter::once(MARCA_BINARIO)
            .chain(bytes.iter().map(|&b| b as char))
            .collect(),
    }
}

fn bytes_de_memoria(t: &str) -> Vec<u8> {
    match t.strip_prefix(MARCA_BINARIO) {
        Some(resto) => resto.chars().map(|c| c as u32 as u8).collect(),
        None => t.as_bytes().to_vec(),
    }
}

/// O que um ambiente isolado faz com os arquivos.
#[derive(Debug, Clone)]
pub enum Arquivos {
    /// Qualquer uso de arquivo é recusado (E3064).
    Recusados,
    /// Arquivos só em memória: o programa lê o que ele mesmo gravou (ou o
    /// que foi posto aqui antes), e nada chega ao disco.
    EmMemoria(HashMap<String, String>),
}

/// Ambiente isolado em volta de outro (que cuida da entrada e da saída).
pub struct Isolado<A: Ambiente> {
    pub interno: A,
    pub arquivos: Arquivos,
    /// Semente fixa do sorteio (a mesma sequência a cada execução).
    pub semente: u64,
    /// Milissegundos "dormidos": adiantam o relógio sem esperar.
    dormido_ms: u64,
    /// Pastas criadas com `arquivos.criarPasta` nos arquivos em memória
    /// (as que só aparecem como parte do caminho de um arquivo não entram).
    pastas: HashSet<String>,
    /// Quantos blocos de bytes "aleatórios" (`cripto`) já saíram da semente.
    bytes_sorteados: u64,
}

/// Semente padrão do ambiente isolado.
pub const SEMENTE_ISOLADA: u64 = 0x5EED_6A4D_2026;

impl<A: Ambiente> Isolado<A> {
    /// Isolado com arquivos em memória, começando sem nenhum.
    pub fn novo(interno: A) -> Self {
        Isolado {
            interno,
            arquivos: Arquivos::EmMemoria(HashMap::new()),
            semente: SEMENTE_ISOLADA,
            dormido_ms: 0,
            pastas: HashSet::new(),
            bytes_sorteados: 0,
        }
    }

    /// Isolado que recusa qualquer arquivo.
    pub fn sem_arquivos(interno: A) -> Self {
        Isolado {
            arquivos: Arquivos::Recusados,
            ..Isolado::novo(interno)
        }
    }

    pub fn com_semente(mut self, semente: u64) -> Self {
        self.semente = semente;
        self
    }

    fn mapa(&self) -> Resultado<&HashMap<String, String>> {
        match &self.arquivos {
            Arquivos::Recusados => Err(erro_bloqueado("arquivos")),
            Arquivos::EmMemoria(m) => Ok(m),
        }
    }

    fn memoria(&mut self) -> Resultado<&mut HashMap<String, String>> {
        match &mut self.arquivos {
            Arquivos::Recusados => Err(erro_bloqueado("arquivos")),
            Arquivos::EmMemoria(m) => Ok(m),
        }
    }
}

impl<A: Ambiente> Ambiente for Isolado<A> {
    fn escrever(&mut self, texto: &str) {
        self.interno.escrever(texto)
    }

    fn ler_linha(&mut self) -> Option<String> {
        self.interno.ler_linha()
    }

    fn descarregar(&mut self) {
        self.interno.descarregar()
    }

    fn escrever_erro(&mut self, texto: &str) {
        self.interno.escrever_erro(texto)
    }

    fn interativo(&self) -> bool {
        self.interno.interativo()
    }

    fn figura(&mut self, tipo: &str, conteudo: &dyn Fn() -> String, texto: &str) {
        self.interno.figura(tipo, conteudo, texto)
    }

    fn dormir(&mut self, ms: u64) {
        self.dormido_ms = self.dormido_ms.saturating_add(ms);
    }

    fn agora_segundos(&self) -> f64 {
        relogio::agora_segundos() + self.dormido_ms as f64 / 1000.0
    }

    fn semente(&mut self) -> u64 {
        self.semente
    }

    fn ler_arquivo(&mut self, caminho: &str) -> Resultado<String> {
        let m = self.memoria()?;
        m.get(caminho).cloned().ok_or_else(|| {
            erro_arquivo(caminho, &std::io::Error::from(std::io::ErrorKind::NotFound))
        })
    }

    fn gravar_arquivo(&mut self, caminho: &str, texto: &str, acrescentar: bool) -> Resultado<()> {
        let m = self.memoria()?;
        let atual = m.entry(caminho.to_string()).or_default();
        if !acrescentar {
            atual.clear();
        }
        atual.push_str(texto);
        Ok(())
    }

    fn ler_bytes(&mut self, caminho: &str) -> Resultado<Vec<u8>> {
        let t = self.ler_arquivo(caminho)?;
        Ok(bytes_de_memoria(&t))
    }

    fn gravar_bytes(&mut self, caminho: &str, bytes: &[u8]) -> Resultado<()> {
        let m = self.memoria()?;
        m.insert(caminho.to_string(), bytes_para_memoria(bytes));
        Ok(())
    }

    fn existe_arquivo(&mut self, caminho: &str) -> Resultado<bool> {
        Ok(self.memoria()?.contains_key(caminho))
    }

    fn remover_arquivo(&mut self, caminho: &str) -> Resultado<()> {
        match self.memoria()?.remove(caminho) {
            Some(_) => Ok(()),
            None => Err(erro_arquivo(
                caminho,
                &std::io::Error::from(std::io::ErrorKind::NotFound),
            )),
        }
    }

    fn listar_pasta(&mut self, pasta: &str) -> Resultado<Vec<String>> {
        let base = pasta_em_memoria(pasta);
        let existe = base.is_empty() || self.pastas.contains(&base);
        let m = self.mapa()?;
        let mut nomes: Vec<String> = Vec::new();
        for caminho in m.keys().chain(self.pastas.iter()) {
            let c = caminho.strip_prefix("./").unwrap_or(caminho);
            let resto = if base.is_empty() {
                Some(c)
            } else {
                c.strip_prefix(base.as_str())
                    .and_then(|r| r.strip_prefix('/'))
            };
            if let Some(r) = resto {
                let nome = r.split('/').next().unwrap_or(r).to_string();
                if !nome.is_empty() && !nomes.contains(&nome) {
                    nomes.push(nome);
                }
            }
        }
        if nomes.is_empty() && !existe {
            return Err(erro_arquivo(
                pasta,
                &std::io::Error::from(std::io::ErrorKind::NotFound),
            ));
        }
        nomes.sort();
        Ok(nomes)
    }

    fn apagar_caminho(&mut self, caminho: &str) -> Resultado<()> {
        if self.memoria()?.contains_key(caminho) {
            return self.remover_arquivo(caminho);
        }
        let base = pasta_em_memoria(caminho);
        let prefixo = format!("{base}/");
        let m = self.mapa()?;
        if m.keys()
            .chain(self.pastas.iter())
            .any(|k| k.starts_with(&prefixo))
        {
            return Err(erro_arquivo(
                caminho,
                &std::io::Error::from(std::io::ErrorKind::DirectoryNotEmpty),
            ));
        }
        if self.pastas.remove(&base) {
            return Ok(());
        }
        self.remover_arquivo(caminho)
    }

    fn e_pasta(&mut self, caminho: &str) -> Resultado<bool> {
        let base = pasta_em_memoria(caminho);
        if base.is_empty() {
            return Ok(true);
        }
        let prefixo = format!("{base}/");
        let m = self.mapa()?;
        Ok(self.pastas.contains(&base) || m.keys().any(|k| k.starts_with(&prefixo)))
    }

    fn e_arquivo(&mut self, caminho: &str) -> Resultado<bool> {
        self.existe_arquivo(caminho)
    }

    fn criar_pasta(&mut self, caminho: &str) -> Resultado<()> {
        self.memoria()?;
        // a pasta e as que faltarem no caminho, como `create_dir_all`
        let base = pasta_em_memoria(caminho);
        let mut atual = String::new();
        for parte in base.split('/').filter(|p| !p.is_empty()) {
            if !atual.is_empty() {
                atual.push('/');
            }
            atual.push_str(parte);
            self.pastas.insert(atual.clone());
        }
        Ok(())
    }

    fn tamanho_arquivo(&mut self, caminho: &str) -> Resultado<u64> {
        self.ler_arquivo(caminho)
            .map(|t| bytes_de_memoria(&t).len() as u64)
    }

    fn copiar_arquivo(&mut self, de: &str, para: &str) -> Resultado<()> {
        let t = self.ler_arquivo(de)?;
        self.gravar_arquivo(para, &t, false)
    }

    fn mover_arquivo(&mut self, de: &str, para: &str) -> Resultado<()> {
        let t = self.ler_arquivo(de)?;
        self.remover_arquivo(de)?;
        self.gravar_arquivo(para, &t, false)
    }

    fn pasta_atual(&mut self) -> Resultado<String> {
        self.memoria()?;
        Ok("/".to_string())
    }

    fn executar_processo(
        &mut self,
        _programa: &str,
        _args: &[String],
    ) -> Resultado<(i64, String, String)> {
        Err(erro_bloqueado("programas externos"))
    }

    fn variavel(&self, _nome: &str) -> Option<String> {
        None
    }

    fn variaveis(&self) -> Vec<(String, String)> {
        Vec::new()
    }

    fn rede_permitida(&self) -> bool {
        false
    }

    fn ffi_permitida(&self) -> bool {
        false
    }

    /// Bytes tirados da semente fixa: `cripto.uuid()` e companhia dão o mesmo
    /// resultado a cada execução, como o `aleatório` daqui.
    fn bytes_aleatorios(&mut self, n: usize) -> Vec<u8> {
        crate::rede::bytes_da_semente(self.semente, &mut self.bytes_sorteados, n)
    }
}
