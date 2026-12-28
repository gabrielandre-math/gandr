//! O caminho completo de um programa Gandr: texto, árvore, tipos, bytecode e execução.
//!
//! A linha de comando (`main.rs`), os testes de conformidade e, mais tarde,
//! o editor web usam estas funções.

use gandr_diagnosticos::{
    ordenar, renderizar_terminal, sem_acentos, Diagnostico, Estilo, Fonte, Quadro, Span,
};
use gandr_semantica::{Contexto, METODOS};
use gandr_sintaxe::ast::{InstrK, Programa as Arvore};
use gandr_vm::Txt;
use gandr_vm::{Ambiente, Captura, ErroExec, Valor, Vm};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;

pub mod chamadas;
pub mod cobertura;
pub mod complexidade;
pub mod corretor;
pub mod dap;
pub mod dependencias;
pub mod depurar;
pub mod desempenho;
pub mod desenhos;
pub mod dialeto;
pub mod doctest;
pub mod documentar;
pub mod executavel;
pub mod exercicio;
pub mod fluxo_vivo;
pub mod grafico;
pub mod ia;
pub mod indicios;
pub mod json;
pub mod leitura;
pub mod lsp;
pub mod mesa;
pub mod pacote;
pub mod panico;
pub mod prova;
pub mod rastreio;
pub mod similaridade;
pub mod testes;
pub use gandr_pacotes::toml;
mod ninguem;
mod partes;
mod ponteiros;
pub mod traducao;
pub mod uml;
pub mod usos;
pub mod viagem;

pub use gandr_bytecode::Proto;

/// Programa pronto para rodar.
pub struct Compilado {
    pub principal: Rc<Proto>,
    pub nglobais: usize,
    /// Avisos e dicas (não impedem a execução).
    pub avisos: Vec<Diagnostico>,
    /// Nome de cada global (para os retratos da memória).
    pub nomes_globais: Vec<Option<Txt>>,
}

/// Nomes das globais que o aluno declarou, na ordem dos índices.
pub fn nomes_globais(ctx: &Contexto) -> Vec<Option<Txt>> {
    ctx.globais
        .iter()
        .map(|g| {
            if g.nome.is_empty() || g.nome.starts_with('(') {
                None
            } else {
                Some(Txt::from(g.nome.as_str()))
            }
        })
        .collect()
}

/// Analisa, verifica e compila. Em caso de erro devolve todos os diagnósticos.
pub fn compilar(texto: &str) -> Result<Compilado, Vec<Diagnostico>> {
    let mut ctx = Contexto::new();
    compilar_com(texto, &mut ctx, 0, false).map(|(c, _)| c)
}

/// Como `compilar`, mas com um contexto que sobrevive entre chamadas (REPL).
/// Devolve também o próximo id livre para a árvore da entrada seguinte.
pub fn compilar_com(
    texto: &str,
    ctx: &mut Contexto,
    primeiro_id: u32,
    repl: bool,
) -> Result<(Compilado, u32), Vec<Diagnostico>> {
    let r = gandr_sintaxe::analisar_a_partir(texto, primeiro_id);
    let mut diags = r.diagnosticos;
    if repl {
        // no modo interativo cada entrada já é uma instrução: o `;` é opcional,
        // como no `csharp` interativo
        diags.retain(|d| d.codigo != gandr_sintaxe::E_PONTO_E_VIRGULA);
    }
    if diags.iter().any(|d| d.eh_erro()) {
        ordenar(&mut diags);
        return Err(diags);
    }
    let analise = gandr_semantica::verificar(&r.programa, ctx);
    diags.extend(analise.diagnosticos.iter().cloned());
    ordenar(&mut diags);
    // o mesmo problema achado por dois caminhos aparece uma vez só
    diags.dedup_by(|a, b| {
        a.codigo == b.codigo && a.mensagem == b.mensagem && a.span_principal() == b.span_principal()
    });
    if diags.iter().any(|d| d.eh_erro()) {
        return Err(diags);
    }
    let principal = gandr_compilador::compilar(&r.programa, &analise, repl);
    Ok((
        Compilado {
            principal,
            nglobais: ctx.globais.len(),
            avisos: diags,
            nomes_globais: nomes_globais(ctx),
        },
        r.proximo_id,
    ))
}

/// Máquina virtual com a biblioteca padrão.
pub fn nova_vm(ambiente: Box<dyn Ambiente>) -> Vm {
    gandr_padrao::nova_vm(ambiente)
}

/// Liga o acelerador nativo (Cranelift) na máquina: as funções e os laços
/// numéricos quentes passam a rodar em código de máquina, com o mesmo
/// resultado e os mesmos contadores. Devolve se ligou. Não liga sem a
/// feature `nativo`, no WebAssembly nem com a variável `GANDR_SEM_NATIVO`;
/// `GANDR_LIMIAR=n` muda quantas chamadas ou voltas esperar antes de
/// compilar.
pub fn ligar_nativo(vm: &mut Vm) -> bool {
    #[cfg(all(feature = "nativo", not(target_arch = "wasm32")))]
    {
        if std::env::var_os("GANDR_SEM_NATIVO").is_some() {
            return false;
        }
        let Some(n) = gandr_nativo::Nativo::novo() else {
            return false;
        };
        vm.acelerador = Some(Box::new(n));
        // as máquinas dos outros núcleos também compilam o que for quente
        vm.fabrica_acelerador = Some(|| {
            gandr_nativo::Nativo::novo()
                .map(|n| Box::new(n) as Box<dyn gandr_vm::acelerador::Acelerador>)
        });
        if let Some(l) = std::env::var("GANDR_LIMIAR")
            .ok()
            .and_then(|l| l.parse().ok())
        {
            vm.limiar_acelerador = l;
        }
        true
    }
    #[cfg(not(all(feature = "nativo", not(target_arch = "wasm32"))))]
    {
        let _ = vm;
        false
    }
}

/// Executa um programa já compilado.
pub fn executar(vm: &mut Vm, c: &Compilado) -> Result<Valor, ErroExec> {
    if vm.nomes_globais.len() < c.nomes_globais.len() {
        vm.nomes_globais = c.nomes_globais.clone();
    }
    vm.executar(c.principal.clone(), c.nglobais)
}

/// Bytecode legível de um programa.
pub fn desmontar(c: &Compilado) -> String {
    desmontar_proto(&c.principal)
}

/// Bytecode legível de um proto (um arquivo do programa).
pub fn desmontar_proto(proto: &Proto) -> String {
    let nomes: Vec<&str> = gandr_semantica::NATIVAS
        .iter()
        .map(|n| n.nome)
        .chain(gandr_semantica::externo::NATIVAS_OCULTAS)
        .collect();
    gandr_bytecode::desmontar(
        proto,
        &|i| {
            nomes
                .get(i as usize)
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("#{i}"))
        },
        &|i| {
            METODOS
                .get(i as usize)
                .map(|m| format!("{}.{}", m.receptor.nome(), m.nome))
                .unwrap_or_else(|| format!("#{i}"))
        },
    )
}

/// Resultado de rodar um programa inteiro em memória (testes, editor web).
pub struct Rodada {
    pub saida: String,
    /// Erros de compilação, ou o erro de execução convertido em diagnóstico.
    pub diagnosticos: Vec<Diagnostico>,
    pub fonte: Fonte,
}

impl Rodada {
    pub fn ok(&self) -> bool {
        !self.diagnosticos.iter().any(|d| d.eh_erro())
    }

    /// Códigos dos erros, na ordem em que aparecem.
    pub fn codigos(&self) -> Vec<&'static str> {
        self.diagnosticos
            .iter()
            .filter(|d| d.eh_erro())
            .map(|d| d.codigo)
            .collect()
    }
}

/// Compila e roda `texto` com a entrada dada, capturando a saída.
/// `limite_passos` evita laços infinitos em testes e no editor web.
pub fn rodar(nome: &str, texto: &str, entrada: &str, limite_passos: Option<u64>) -> Rodada {
    let fonte = Fonte::new(nome, texto);
    match compilar(texto) {
        Err(diagnosticos) => Rodada {
            saida: String::new(),
            diagnosticos,
            fonte,
        },
        Ok(c) => {
            let captura = Captura::com_entrada(entrada);
            let saida = captura.saida.clone();
            let mut vm = nova_vm(Box::new(captura));
            vm.limite_passos = limite_passos;
            let mut diagnosticos = c.avisos.clone();
            if let Err(e) = executar(&mut vm, &c) {
                diagnosticos.push(e.para_diagnostico());
            }
            drop(vm);
            let saida = saida.borrow().clone();
            Rodada {
                saida,
                diagnosticos,
                fonte,
            }
        }
    }
}

// ----- programas com vários arquivos (módulos) -------------------------------------------

/// Um arquivo de um programa. As posições dele começam em `base`.
pub struct Modulo {
    pub fonte: Fonte,
    pub base: u32,
    chave: String,
    arvore: Arvore,
    /// Como cada `importar` deste arquivo foi resolvido: texto do import -> chave.
    resolucao: HashMap<String, String>,
    /// Algum arquivo pede este com `importar("nome")`.
    alvo_dinamico: bool,
    /// Só `importar("nome")` pede este: o topo dele roda na primeira importação.
    so_dinamico: bool,
    /// Nível próprio da turma que vale para este arquivo.
    pub nivel_proprio: Option<pacote::NivelProprio>,
}

impl Modulo {
    /// Os nomes das classes declaradas no topo do arquivo (exportadas ou não).
    pub(crate) fn classes_declaradas(&self) -> Vec<String> {
        use gandr_sintaxe::ast::InstrK;
        let mut nomes = Vec::new();
        for i in &self.arvore.instrucoes {
            let mut tipo = &i.tipo;
            if let InstrK::Exportar(dentro) = tipo {
                tipo = &dentro.tipo;
            }
            if let InstrK::Classe(c) = tipo {
                nomes.push(c.nome.nome.clone());
            }
        }
        nomes
    }

    /// Os campos das classes do arquivo que são da classe, e não de cada
    /// objeto, e que podem mudar: `Conta.abertas`, na ordem do código.
    pub fn campos_estaticos(&self) -> Vec<String> {
        use gandr_sintaxe::ast::{InstrK, MembroK};
        let mut nomes = Vec::new();
        for i in &self.arvore.instrucoes {
            let tipo = match &i.tipo {
                InstrK::Exportar(dentro) => &dentro.tipo,
                tipo => tipo,
            };
            let InstrK::Classe(c) = tipo else { continue };
            for m in &c.membros {
                if let MembroK::Campo {
                    decl,
                    constante: false,
                    ..
                } = &m.k
                {
                    if m.estatico || c.estatica {
                        nomes.push(format!("{}.{}", c.nome.nome, decl.nome));
                    }
                }
            }
        }
        nomes
    }
}

/// Programa de um ou mais arquivos, pronto para rodar (dependências primeiro).
pub struct Projeto {
    pub modulos: Vec<Modulo>,
    pub protos: Vec<Rc<Proto>>,
    pub nglobais: usize,
    pub avisos: Vec<Diagnostico>,
    pub nomes_globais: Vec<Option<Txt>>,
    /// Módulos pedidos por `importar("nome")`.
    pub dinamicos: Vec<Dinamico>,
}

/// Um módulo que `importar("nome")` pode pedir durante a execução.
pub struct Dinamico {
    chave: Txt,
    nome: Txt,
    /// Índice do proto do módulo em `Projeto::protos`.
    proto: usize,
    so_dinamico: bool,
    exportados: Vec<(Txt, u32)>,
}

/// Os módulos de `importar("nome")`, com o que a execução precisa deles.
fn modulos_dinamicos(modulos: &[Modulo], ctx: &Contexto) -> Vec<Dinamico> {
    modulos
        .iter()
        .enumerate()
        .filter(|(_, m)| m.alvo_dinamico)
        .map(|(i, m)| Dinamico {
            chave: Txt::from(m.chave.as_str()),
            nome: Txt::from(
                m.fonte
                    .nome
                    .rsplit('/')
                    .next()
                    .unwrap_or("")
                    .trim_end_matches(".gandr"),
            ),
            proto: i,
            so_dinamico: m.so_dinamico,
            exportados: ctx
                .modulos
                .get(&m.chave)
                .map(|e| e.iter().map(|(n, g)| (Txt::from(n.as_str()), *g)).collect())
                .unwrap_or_default(),
        })
        .collect()
}

/// `importar("nome")` com o nome escrito entre aspas, achado nos tokens do arquivo.
fn importacoes_dinamicas(texto: &str, base: u32) -> Vec<(String, Span)> {
    use gandr_sintaxe::token::Tk;
    let (tokens, _) = gandr_sintaxe::tokenizar(texto, base);
    tokens
        .windows(3)
        .filter_map(|w| match (&w[0].tk, &w[1].tk, &w[2].tk) {
            (Tk::Reservada(p), Tk::AbreParen, Tk::Texto(nome)) if sem_acentos(p) == "importar" => {
                Some((nome.clone(), w[2].span))
            }
            _ => None,
        })
        .collect()
}

/// O módulo é um dos módulos da biblioteca escritos em Gandr?
pub fn eh_modulo_embutido(m: &Modulo) -> bool {
    gandr_padrao_gandr::eh_chave_embutida(&m.chave)
}

/// Módulos da biblioteca padrão (não são arquivos).
fn eh_padrao(nome: &str) -> bool {
    let n = sem_acentos(nome);
    gandr_semantica::nativas::MODULOS_PADRAO
        .iter()
        .chain(gandr_semantica::nativas::ESPACOS.iter())
        .any(|m| sem_acentos(m) == n)
}

fn caminho_do_import(modulo: &str, dir: &Path) -> PathBuf {
    let mut nome = modulo.to_string();
    if !nome.ends_with(".gandr") {
        nome.push_str(".gandr");
    }
    normalizar(&dir.join(nome))
}

/// Normaliza `a/./b` e `a/x/../b` sem tocar no disco.
fn normalizar(p: &Path) -> PathBuf {
    let mut r = PathBuf::new();
    for c in p.components() {
        match c {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                if !r.pop() {
                    r.push("..");
                }
            }
            c => r.push(c),
        }
    }
    r
}

/// Opções da compilação de um programa de arquivos.
#[derive(Debug, Clone, Default)]
pub struct OpcoesProjeto {
    /// Nível imposto a todos os arquivos (`gandr --nível`), mesmo aos que
    /// declaram outro com `#nível`: um nível da linguagem ou um dos níveis
    /// próprios do pacote.
    pub nivel: Option<String>,
    /// O `pacote.toml` da turma ou do projeto (níveis próprios e nível padrão).
    pub pacote: Option<pacote::Pacote>,
    /// Os pacotes que o projeto pode importar (`pacote.toml` e `pacote.trava`).
    pub pacotes: dependencias::MapaPacotes,
}

impl OpcoesProjeto {
    /// Opções com o `pacote.toml` mais próximo de `caminho`.
    pub fn do_caminho(
        caminho: &Path,
        ler: &dyn Fn(&Path) -> Option<String>,
    ) -> Result<OpcoesProjeto, Diagnostico> {
        match pacote::achar(caminho, ler) {
            Ok(p) => Ok(OpcoesProjeto {
                nivel: None,
                pacotes: p
                    .as_ref()
                    .filter(|p| p.manifesto.tem_dependencias())
                    .map(|p| {
                        dependencias::MapaPacotes::montar(
                            &p.pasta,
                            &p.manifesto,
                            ler,
                            &gandr_pacotes::projeto::Casa::detectar(),
                        )
                    })
                    .unwrap_or_default(),
                pacote: p,
            }),
            Err((arq, m)) => Err(pacote::diagnostico_invalido(&arq, &m)),
        }
    }
}

struct Carregador<'a> {
    ler: &'a dyn Fn(&Path) -> Option<String>,
    opcoes: &'a OpcoesProjeto,
    modulos: Vec<Modulo>,
    feitos: HashMap<String, usize>,
    em_andamento: Vec<String>,
    proximo_id: u32,
    proxima_base: u32,
    diags: Vec<Diagnostico>,
    raiz: PathBuf,
    /// Pasta do programa principal como o usuário a escreveu, para nomear os módulos.
    prefixo: PathBuf,
    /// Chaves dos módulos pedidos por um import no topo de algum arquivo.
    estaticos: HashSet<String>,
    /// Chaves dos módulos pedidos por `importar("nome")`.
    alvos_dinamicos: HashSet<String>,
}

impl Carregador<'_> {
    fn carregar(&mut self, caminho: &Path, nome: String, texto: String) {
        let chave = caminho.to_string_lossy().to_string();
        let base = self.proxima_base;
        self.proxima_base += texto.len() as u32 + 1;
        // os módulos embutidos têm sempre o próprio `#nível`: o nível imposto
        // ao programa e os níveis da turma valem só para o código do aluno;
        // os arquivos de um pacote usam o nível do manifesto do pacote
        let (texto_analise, nivel) = if gandr_padrao_gandr::eh_chave_embutida(&chave) {
            (
                std::borrow::Cow::Borrowed(texto.as_str()),
                pacote::NivelEfetivo::DoArquivo,
            )
        } else {
            match self.opcoes.pacotes.dono(caminho) {
                Some(p) => pacote::preparar(&texto, p.nivel.as_deref(), None),
                None => pacote::preparar(
                    &texto,
                    self.opcoes.nivel.as_deref(),
                    self.opcoes.pacote.as_ref(),
                ),
            }
        };
        let mut r = gandr_sintaxe::analisar_modulo(&texto_analise, self.proximo_id, base);
        drop(texto_analise);
        let mut nivel_proprio = None;
        match nivel {
            pacote::NivelEfetivo::DoArquivo => {}
            pacote::NivelEfetivo::Linguagem(n) => r.programa.nivel = Some((n, Span::default())),
            pacote::NivelEfetivo::Proprio(n) => {
                r.programa.nivel = Some((n.base, Span::default()));
                nivel_proprio = Some(n);
            }
        }
        self.proximo_id = r.proximo_id;
        self.diags.extend(r.diagnosticos);
        self.em_andamento.push(chave.clone());
        let dir = caminho.parent().map(Path::to_path_buf).unwrap_or_default();
        let mut resolucao = HashMap::new();
        // imports estáticos (no topo) e dinâmicos (`importar("nome")`, achados nos tokens)
        let mut pedidos: Vec<(&str, bool, gandr_diagnosticos::Span, bool)> = Vec::new();
        for i in &r.programa.instrucoes {
            let imp = match &i.tipo {
                InstrK::Importar(imp) => imp,
                // reexportação: `exportar { x } de m` também carrega `m`
                InstrK::Exportar(dentro) => match &dentro.tipo {
                    InstrK::Importar(imp) if !imp.modulo.is_empty() => imp,
                    _ => continue,
                },
                _ => continue,
            };
            pedidos.push((&imp.modulo, imp.caminho, imp.span_modulo, false));
        }
        let dinamicos = importacoes_dinamicas(&texto, base);
        for (m, s) in &dinamicos {
            pedidos.push((m, true, *s, true));
        }
        for (modulo, eh_caminho, span_modulo, dinamico) in pedidos {
            if (!eh_caminho || dinamico) && eh_padrao(modulo) {
                continue;
            }
            if !eh_caminho {
                if let Some(m) = gandr_padrao_gandr::modulo(modulo) {
                    self.carregar_embutido(m, modulo, &mut resolucao);
                    continue;
                }
            }
            let alvo = match self.opcoes.pacotes.resolver(caminho, modulo) {
                dependencias::Resolvido::Arquivo(p) => p,
                dependencias::Resolvido::NaoEhPacote => caminho_do_import(modulo, &dir),
                r => {
                    // um arquivo do projeto com o mesmo nome ainda vale
                    let local = caminho_do_import(modulo, &dir);
                    let nao_declarado = matches!(r, dependencias::Resolvido::NaoDeclarado { .. });
                    if nao_declarado && (self.ler)(&local).is_some() {
                        local
                    } else {
                        self.diags
                            .extend(dependencias::diagnostico(&r, span_modulo));
                        continue;
                    }
                }
            };
            let ck = alvo.to_string_lossy().to_string();
            if self.em_andamento.contains(&ck) {
                let ciclo: Vec<String> = self.em_andamento
                    [self.em_andamento.iter().position(|c| *c == ck).unwrap()..]
                    .iter()
                    .chain(std::iter::once(&ck))
                    .map(|c| self.nome_relativo(Path::new(c)))
                    .collect();
                self.diags.push(
                    Diagnostico::erro("E2039", "importação circular")
                        .em(span_modulo, "este import fecha um ciclo")
                        .explicando(format!(
                            "os módulos dependem uns dos outros em círculo: {}",
                            ciclo.join(" -> ")
                        ))
                        .sugerindo("mova o que os dois usam para um terceiro módulo"),
                );
                continue;
            }
            resolucao.insert(modulo.to_string(), ck.clone());
            if dinamico {
                self.alvos_dinamicos.insert(ck.clone());
            } else {
                self.estaticos.insert(ck.clone());
            }
            if self.feitos.contains_key(&ck) {
                continue;
            }
            match (self.ler)(&alvo) {
                Some(t) => {
                    let nome = self.nome_relativo(&alvo);
                    self.carregar(&alvo, nome, t);
                }
                None => {
                    resolucao.remove(modulo);
                    let do_pacote = self
                        .opcoes
                        .pacotes
                        .dono(&alvo)
                        .filter(|_| !modulo.starts_with('.') && modulo.contains('/'));
                    let mut d =
                        Diagnostico::erro("E2039", format!("módulo `{}` não encontrado", modulo))
                            .em(span_modulo, "arquivo não encontrado")
                            .explicando(format!(
                                "procurei o arquivo {}",
                                self.nome_relativo(&alvo)
                            ));
                    d = match do_pacote {
                        Some(p) => d.sugerindo(format!(
                            "o pacote `{}` não tem este arquivo; os submódulos ficam na pasta do ponto de entrada ({})",
                            p.nome, p.entrada
                        )),
                        None => d.sugerindo("o caminho é relativo à pasta do arquivo que importa"),
                    };
                    let talvez_pacote = modulo.split('/').next().filter(|n| {
                        eh_caminho
                            && self.opcoes.pacote.is_some()
                            && gandr_pacotes::manifesto::validar_nome(n).is_ok()
                    });
                    if let (None, Some(n)) = (do_pacote, talvez_pacote) {
                        d = d.com_nota(format!(
                            "se `{n}` é um pacote, declare-o no pacote.toml com `gandr pacote adicionar {n}`"
                        ));
                    }
                    if !eh_caminho {
                        d = d.com_nota(format!(
                            "módulos da biblioteca padrão: {}",
                            gandr_semantica::nativas::MODULOS_PADRAO.join(", ")
                        ));
                    }
                    self.diags.push(d);
                }
            }
        }
        self.em_andamento.pop();
        self.feitos.insert(chave.clone(), self.modulos.len());
        self.modulos.push(Modulo {
            fonte: Fonte::new(nome, texto),
            base,
            chave,
            arvore: r.programa,
            resolucao,
            alvo_dinamico: false,
            so_dinamico: false,
            nivel_proprio,
        });
    }

    /// `importar { Pilha } de estruturas`: o módulo é escrito em Gandr e o
    /// texto vem embutido no binário, com uma chave que não é de arquivo.
    fn carregar_embutido(
        &mut self,
        m: &'static gandr_padrao_gandr::ModuloEmbutido,
        pedido: &str,
        resolucao: &mut HashMap<String, String>,
    ) {
        let ck = gandr_padrao_gandr::chave(m);
        if self.em_andamento.contains(&ck) {
            return;
        }
        resolucao.insert(pedido.to_string(), ck.clone());
        self.estaticos.insert(ck.clone());
        if !self.feitos.contains_key(&ck) {
            let nome = gandr_padrao_gandr::nome_de_arquivo(m);
            self.carregar(Path::new(&ck), nome, m.codigo.to_string());
        }
    }

    /// Marca os módulos pedidos por `importar("nome")`. O principal (base 0)
    /// sempre roda no início.
    fn marcar_dinamicos(&mut self) {
        for m in &mut self.modulos {
            m.alvo_dinamico = self.alvos_dinamicos.contains(&m.chave);
            m.so_dinamico = m.alvo_dinamico && m.base != 0 && !self.estaticos.contains(&m.chave);
        }
    }

    fn nome_relativo(&self, p: &Path) -> String {
        if let Some(n) = self.opcoes.pacotes.nome_no_pacote(p) {
            return n;
        }
        let rel = p.strip_prefix(&self.raiz).unwrap_or(p);
        self.prefixo.join(rel).to_string_lossy().replace('\\', "/")
    }
}

/// Analisa, verifica e compila um programa e os módulos que ele importa.
/// `ler` lê um arquivo (o disco, ou arquivos em memória nos testes).
pub fn compilar_projeto(
    caminho: &Path,
    nome: &str,
    texto: &str,
    ler: &dyn Fn(&Path) -> Option<String>,
) -> Result<Projeto, (Vec<Modulo>, Vec<Diagnostico>)> {
    let opcoes = OpcoesProjeto::do_caminho(caminho, ler).map_err(|d| (Vec::new(), vec![d]))?;
    compilar_projeto_com(caminho, nome, texto, ler, &opcoes)
}

/// Como [`compilar_projeto`], com opções dadas (nível imposto, pacote).
pub fn compilar_projeto_com(
    caminho: &Path,
    nome: &str,
    texto: &str,
    ler: &dyn Fn(&Path) -> Option<String>,
    opcoes: &OpcoesProjeto,
) -> Result<Projeto, (Vec<Modulo>, Vec<Diagnostico>)> {
    let caminho = &normalizar(caminho);
    let raiz = caminho.parent().map(Path::to_path_buf).unwrap_or_default();
    let mut c = Carregador {
        ler,
        opcoes,
        modulos: Vec::new(),
        feitos: HashMap::new(),
        em_andamento: Vec::new(),
        proximo_id: 0,
        proxima_base: 0,
        diags: Vec::new(),
        raiz,
        prefixo: Path::new(nome)
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_default(),
        estaticos: HashSet::new(),
        alvos_dinamicos: HashSet::new(),
    };
    c.carregar(caminho, nome.to_string(), texto.to_string());
    c.marcar_dinamicos();
    let Carregador {
        modulos, mut diags, ..
    } = c;
    if diags.iter().any(|d| d.eh_erro()) {
        ordenar(&mut diags);
        return Err((modulos, diags));
    }
    let mut ctx = Contexto::new();
    let varios = modulos.len() > 1;
    let mut analises = Vec::new();
    for m in &modulos {
        ctx.resolucao = m.resolucao.clone();
        if varios {
            ctx.novo_modulo(&m.chave);
        }
        // avisos e dicas dos módulos embutidos não são do aluno
        let embutido = eh_modulo_embutido(m);
        ctx.sem_dicas = embutido;
        let a = gandr_semantica::verificar(&m.arvore, &mut ctx);
        ctx.modulos.insert(m.chave.clone(), a.exportados.clone());
        diags.extend(
            a.diagnosticos
                .iter()
                .filter(|d| !embutido || d.eh_erro())
                .cloned(),
        );
        analises.push(a);
    }
    pacote::aplicar_niveis_proprios(&modulos, &mut diags);
    ordenar(&mut diags);
    diags.dedup_by(|a, b| {
        a.codigo == b.codigo && a.mensagem == b.mensagem && a.span_principal() == b.span_principal()
    });
    if diags.iter().any(|d| d.eh_erro()) {
        return Err((modulos, diags));
    }
    let protos = modulos
        .iter()
        .zip(analises.iter())
        .map(|(m, a)| gandr_compilador::compilar(&m.arvore, a, false))
        .collect();
    Ok(Projeto {
        dinamicos: modulos_dinamicos(&modulos, &ctx),
        modulos,
        protos,
        nglobais: ctx.globais.len(),
        avisos: diags,
        nomes_globais: nomes_globais(&ctx),
    })
}

/// Executa os arquivos do projeto, cada um uma vez, dependências primeiro.
pub fn executar_projeto(vm: &mut Vm, p: &Projeto) -> Result<(), ErroExec> {
    if vm.nomes_globais.len() < p.nomes_globais.len() {
        vm.nomes_globais = p.nomes_globais.clone();
    }
    for d in &p.dinamicos {
        vm.registrar_modulo(
            d.chave.clone(),
            gandr_vm::modulos::ModuloDinamico {
                nome: d.nome.clone(),
                inicio: d.so_dinamico.then(|| p.protos[d.proto].clone()),
                exportados: d.exportados.clone(),
                valor: None,
            },
        );
    }
    for (i, proto) in p.protos.iter().enumerate() {
        // o topo de um módulo pedido só por `importar("nome")` roda depois
        if p.dinamicos.iter().any(|d| d.proto == i && d.so_dinamico) {
            continue;
        }
        vm.executar(proto.clone(), p.nglobais)
            .map_err(|e| erro_na_chamada(e, &p.modulos))?;
    }
    Ok(())
}

/// Um erro que aconteceu dentro de um módulo embutido (`estruturas`,
/// `algoritmos`) aponta para a linha do aluno que chamou a operação; o
/// trecho do módulo continua na pilha de chamadas.
pub fn erro_na_chamada(mut e: ErroExec, modulos: &[Modulo]) -> ErroExec {
    let embutido = |pos: u32| modulo_de(modulos, pos).is_some_and(eh_modulo_embutido);
    if e.span.is_some_and(|s| embutido(s.inicio)) {
        if let Some((_, s)) = e.pilha.iter().find(|(_, s)| !embutido(s.inicio)) {
            e.span = Some(*s);
        }
    }
    e
}

pub fn modulo_de(modulos: &[Modulo], pos: u32) -> Option<&Modulo> {
    modulos
        .iter()
        .filter(|m| m.base <= pos)
        .max_by_key(|m| m.base)
}

fn deslocar(s: Span, base: u32) -> Span {
    Span {
        inicio: s.inicio.saturating_sub(base),
        fim: s.fim.saturating_sub(base),
    }
}

/// Mostra um diagnóstico no arquivo certo do projeto.
pub fn renderizar_no_projeto(d: &Diagnostico, modulos: &[Modulo], estilo: Estilo) -> String {
    let Some(pos) = d.span_principal().map(|s| s.inicio) else {
        let f = modulos
            .last()
            .map(|m| m.fonte.clone())
            .unwrap_or_else(|| Fonte::new("", ""));
        return renderizar_terminal(d, &f, estilo);
    };
    let Some(m) = modulo_de(modulos, pos) else {
        return renderizar_terminal(d, &Fonte::new("", ""), estilo);
    };
    if m.base == 0 && modulos.len() == 1 {
        return renderizar_terminal(d, &m.fonte, estilo);
    }
    let mut d = d.clone();
    for r in &mut d.rotulos {
        r.span = deslocar(r.span, m.base);
    }
    d.pilha = d
        .pilha
        .iter()
        .map(|q| match modulo_de(modulos, q.span.inicio) {
            Some(o) if o.base == m.base => Quadro {
                funcao: q.funcao.clone(),
                span: deslocar(q.span, m.base),
            },
            Some(o) => {
                let p = o.fonte.posicao(q.span.inicio.saturating_sub(o.base));
                Quadro {
                    funcao: format!("{} ({}:{}:{})", q.funcao, o.fonte.nome, p.linha, p.coluna),
                    span: Span::default(),
                }
            }
            None => q.clone(),
        })
        .collect();
    renderizar_terminal(&d, &m.fonte, estilo)
}

/// Lê um programa em UTF-8 ou, se não for, em Windows-1252, que é como o
/// VisuAlg grava. O editor web e o app leem do mesmo jeito.
pub fn ler_programa(p: &Path) -> std::io::Result<String> {
    decodificar(std::fs::read(p)?)
}

/// O texto de um programa a partir dos bytes do arquivo. Um byte zero mostra
/// que não é texto.
pub fn decodificar(bytes: Vec<u8>) -> std::io::Result<String> {
    match String::from_utf8(bytes) {
        Ok(t) => Ok(t),
        Err(e) if e.as_bytes().contains(&0) => {
            Err(std::io::Error::from(std::io::ErrorKind::InvalidData))
        }
        Err(e) => Ok(e.as_bytes().iter().map(|&b| windows_1252(b)).collect()),
    }
}

fn windows_1252(b: u8) -> char {
    const ALTOS: [char; 32] = [
        '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž',
        '\u{8f}', '\u{90}', '‘', '’', '“', '”', '•', '\u{2013}', '\u{2014}', '˜', '™', 'š', '›',
        'œ', '\u{9d}', 'ž', 'Ÿ',
    ];
    match b {
        0x80..=0x9f => ALTOS[(b - 0x80) as usize],
        _ => b as char,
    }
}

/// Lê um arquivo do disco, devolvendo `None` se não existir.
pub fn ler_do_disco(p: &Path) -> Option<String> {
    ler_programa(p).ok().map(|t| t.replace("\r\n", "\n"))
}

/// Resultado de rodar um programa de arquivo (com seus módulos).
pub struct RodadaProjeto {
    pub saida: String,
    pub diagnosticos: Vec<Diagnostico>,
    pub modulos: Vec<Modulo>,
}

impl RodadaProjeto {
    /// Verdadeiro se não houve erro (avisos não contam).
    pub fn ok(&self) -> bool {
        !self.diagnosticos.iter().any(|d| d.eh_erro())
    }

    pub fn renderizar(&self, estilo: Estilo) -> String {
        self.diagnosticos
            .iter()
            .map(|d| renderizar_no_projeto(d, &self.modulos, estilo) + "\n")
            .collect()
    }
}

/// Compila e roda o arquivo `caminho` (e o que ele importa), capturando a saída.
pub fn rodar_arquivo(caminho: &Path, entrada: &str, limite_passos: Option<u64>) -> RodadaProjeto {
    let texto = ler_do_disco(caminho).unwrap_or_default();
    let nome = caminho
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    match compilar_projeto(caminho, &nome, &texto, &ler_do_disco) {
        Err((modulos, diagnosticos)) => RodadaProjeto {
            saida: String::new(),
            diagnosticos,
            modulos,
        },
        Ok(p) => {
            let captura = Captura::com_entrada(entrada);
            let saida = captura.saida.clone();
            // isolado: arquivos só em memória, sem variáveis do sistema nem rede
            let mut vm = nova_vm(Box::new(gandr_vm::Isolado::novo(captura)));
            vm.limite_passos = limite_passos;
            let mut diagnosticos = p.avisos.clone();
            if let Err(e) = executar_projeto(&mut vm, &p) {
                if e.codigo != "E0000" {
                    diagnosticos.push(e.para_diagnostico());
                }
            }
            drop(vm);
            let saida = saida.borrow().clone();
            RodadaProjeto {
                saida,
                diagnosticos,
                modulos: p.modulos,
            }
        }
    }
}
