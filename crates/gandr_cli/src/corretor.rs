//! Corretor automático (`gandr corrigir exercicio.toml respostas/`, seção 12.5).
//!
//! Cada resposta roda numa caixa de areia:
//!
//! - o nível do exercício é imposto: se a resposta não declara nível, vale o do
//!   exercício; se declara um nível acima, a resposta é recusada (nota zero);
//! - `importar ... de arquivos`, `de sistema` e importar outros arquivos são
//!   recusados, então a execução não lê nem grava o disco (a entrada vem do
//!   teste e a saída fica na memória, num ambiente `Captura`);
//! - cada execução tem um limite de passos (o do exercício, ou 10 milhões):
//!   um laço infinito vira teste falho por limite;
//! - funções proibidas são achadas na árvore sintática (chamadas e métodos com
//!   aquele nome) e dão nota zero, ou o desconto do exercício;
//! - erro de compilação dá nota zero, com o diagnóstico no relatório.
//!
//! A saída é comparada primeiro exatamente; se não bater, espaços e tabulações
//! no fim das linhas e a quebra de linha final são ignorados
//! (`gandr_padrao::testador::comparar_saidas`).

use crate::exercicio::{Avaliacao, Exercicio};
use crate::testes::{caminho_visivel, funcoes_com_teste, limites_de_tempo, CasoCi, SuiteCi};
use crate::{
    compilar_projeto, executar_projeto, ler_do_disco, nomes_globais, nova_vm,
    renderizar_no_projeto, Compilado,
};
use gandr_diagnosticos::{
    ordenar, renderizar_terminal, sem_acentos, Diagnostico, Estilo, Fonte, Span,
};
use gandr_padrao::testador::{self as modulo, comparar_saidas, Comparacao, Configuracao, Situacao};
use gandr_semantica::Contexto;
use gandr_sintaxe::ast::*;
use gandr_vm::{Captura, ErroExec, Isolado, Valor};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const NAO_RODOU: &str = "a resposta não rodou (veja os diagnósticos)";

/// Limite de passos quando o exercício não diz outro.
pub const LIMITE_PADRAO: u64 = 10_000_000;

/// Tempo de cada teste quando o exercício não diz outro (milissegundos).
pub const LIMITE_TEMPO_PADRAO_MS: u64 = 2_000;

/// Memória de cada teste quando o exercício não diz outro (MiB).
pub const LIMITE_MEMORIA_PADRAO_MB: u64 = 256;

/// Os testes em Gandr rodam juntos, numa execução só: o limite de tempo e o
/// de passos deles é este múltiplo do limite de um teste.
const MULTIPLO_TESTES_GANDR: u64 = 10;

/// Limites de uma execução da resposta.
#[derive(Debug, Clone, Copy)]
pub struct Limites {
    pub passos: u64,
    pub tempo: Duration,
    pub memoria: usize,
}

impl Limites {
    pub fn do_exercicio(ex: &Exercicio) -> Limites {
        Limites {
            passos: ex.limite_passos.unwrap_or(LIMITE_PADRAO),
            tempo: Duration::from_millis(ex.limite_tempo_ms.unwrap_or(LIMITE_TEMPO_PADRAO_MS)),
            memoria: ex.limite_memoria_mb.unwrap_or(LIMITE_MEMORIA_PADRAO_MB) as usize
                * 1024
                * 1024,
        }
    }

    fn aplicar(&self, vm: &mut gandr_vm::Vm) {
        vm.limite_passos = Some(self.passos);
        vm.limite_tempo = Some(self.tempo);
        vm.limite_memoria = Some(self.memoria);
    }

    fn vezes(&self, n: u64) -> Limites {
        Limites {
            passos: self.passos.saturating_mul(n),
            tempo: self.tempo.saturating_mul(n as u32),
            memoria: self.memoria,
        }
    }
}

/// Extensões que o corretor aceita.
pub const EXTENSOES: &[&str] = &["gandr", "alg", "por", "delegua", "egua"];

/// De onde veio um caso de teste.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origem {
    /// `[[teste]]` do exercício (entrada e saída).
    EntradaSaida,
    /// Teste do arquivo `testes_gandr`.
    Gandr,
}

/// O resultado de um caso para uma resposta.
#[derive(Debug, Clone)]
pub struct ResultadoCaso {
    pub nome: String,
    pub origem: Origem,
    pub peso: f64,
    pub oculto: bool,
    pub passou: bool,
    /// Passou só com a tolerância de espaços no fim e quebra de linha final.
    pub tolerado: bool,
    pub entrada: String,
    pub esperado: String,
    pub obtido: String,
    /// Por que falhou (erro, limite de passos, diferença).
    pub motivo: Option<String>,
    pub duracao: Duration,
}

/// O resultado de um critério da rubrica para uma resposta.
#[derive(Debug, Clone)]
pub struct ResultadoCriterio {
    pub nome: String,
    pub peso: f64,
    /// De 0 a 1; `None` num critério manual (o professor avalia).
    pub fracao: Option<f64>,
    /// Como o resultado saiu ("2 de 3 testes", "usa função proibida").
    pub detalhe: String,
}

/// A correção de uma resposta.
#[derive(Debug, Clone)]
pub struct Correcao {
    pub aluno: String,
    /// Nome do arquivo (sem a pasta).
    pub arquivo: String,
    pub caminho: PathBuf,
    /// Nota de 0 a 10.
    pub nota: f64,
    pub casos: Vec<ResultadoCaso>,
    /// Diagnósticos (de compilação ou da caixa de areia), já renderizados.
    pub diagnosticos: Vec<String>,
    /// Observações curtas para a planilha e o relatório.
    pub observacoes: Vec<String>,
    pub duracao: Duration,
    /// SHA-256 do arquivo entregue (o modo prova registra e mostra).
    pub hash: Option<String>,
    /// Critérios da rubrica (vazio sem rubrica).
    pub criterios: Vec<ResultadoCriterio>,
}

impl Correcao {
    pub fn passados(&self) -> usize {
        self.casos.iter().filter(|c| c.passou).count()
    }

    pub fn total(&self) -> usize {
        self.casos.len()
    }
}

// ----- nome do aluno ------------------------------------------------------------------

/// `// aluno: Nome` no começo do arquivo (como o editor web grava), ou o nome do arquivo.
pub fn nome_do_aluno(texto: &str, caminho: &Path) -> String {
    // nas primeiras linhas (depois de `#nível` ou do `Algoritmo "..."` do VisuAlg)
    for linha in texto.lines().take(5) {
        let Some(resto) = linha.trim().strip_prefix("//") else {
            continue;
        };
        let resto = resto.trim();
        let minusculo = sem_acentos(resto).to_lowercase();
        if minusculo.starts_with("aluno:") || minusculo.starts_with("aluna:") {
            let nome = resto[resto.find(':').unwrap_or(0) + 1..].trim();
            if !nome.is_empty() {
                return nome.to_string();
            }
        }
    }
    caminho
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default()
}

// ----- funções proibidas na árvore ----------------------------------------------------

/// Chamadas (`f(...)`) e métodos (`x.f(...)`) cujo nome está em `proibidas`
/// (sem diferença de acentos), com o trecho de cada uma. Uma função que a
/// própria resposta declara com aquele nome não conta: a chamada é dela.
pub fn usos_proibidos(p: &Programa, proibidas: &[String]) -> Vec<(String, Span)> {
    let alvos: Vec<String> = proibidas.iter().map(|f| sem_acentos(f)).collect();
    let mut proprias = Vec::new();
    for i in &p.instrucoes {
        let i = match &i.tipo {
            InstrK::Exportar(x) => x,
            _ => i,
        };
        if let InstrK::Funcao(f) = &i.tipo {
            if let Some(n) = &f.nome {
                proprias.push(sem_acentos(&n.nome));
            }
        }
    }
    let mut v = Achador {
        alvos,
        proprias,
        achados: Vec::new(),
    };
    for i in &p.instrucoes {
        v.instr(i);
    }
    v.achados
}

struct Achador {
    alvos: Vec<String>,
    /// Funções declaradas pela resposta (no topo do arquivo).
    proprias: Vec<String>,
    achados: Vec<(String, Span)>,
}

impl Achador {
    fn confere(&mut self, nome: &str, s: Span) {
        if self.alvos.contains(&sem_acentos(nome)) {
            self.achados.push((nome.to_string(), s));
        }
    }

    fn bloco(&mut self, b: &Bloco) {
        for i in &b.instrucoes {
            self.instr(i);
        }
    }

    fn funcao(&mut self, f: &Funcao) {
        for p in &f.params {
            if let Some(e) = &p.padrao {
                self.expr(e);
            }
        }
        for d in &f.decoradores {
            self.args(&d.args);
        }
        match &f.corpo {
            CorpoFuncao::Bloco(b) => self.bloco(b),
            CorpoFuncao::Expr(e) => self.expr(e),
        }
    }

    fn args(&mut self, a: &[Arg]) {
        for x in a {
            self.expr(&x.valor);
        }
    }

    fn instr(&mut self, i: &Instr) {
        match &i.tipo {
            InstrK::Var { valor, .. } => {
                if let Some(e) = valor {
                    self.expr(e);
                }
            }
            InstrK::Funcao(f) => self.funcao(f),
            InstrK::Expr(e) | InstrK::Falhar(e) => self.expr(e),
            InstrK::Atribuicao { alvo, valor, .. } => {
                self.expr(alvo);
                self.expr(valor);
            }
            InstrK::Incremento { alvo, .. } => self.expr(alvo),
            InstrK::Se { cond, entao, senao } => {
                self.expr(cond);
                self.bloco(entao);
                if let Some(s) = senao {
                    self.instr(s);
                }
            }
            InstrK::SeVar {
                valor,
                entao,
                senao,
                ..
            } => {
                self.expr(valor);
                self.bloco(entao);
                if let Some(s) = senao {
                    self.instr(s);
                }
            }
            InstrK::EnquantoVar { valor, corpo, .. } => {
                self.expr(valor);
                self.bloco(corpo);
            }
            InstrK::Modulo(_) => {}
            InstrK::Enquanto { cond, corpo, .. }
            | InstrK::Fazer { corpo, cond, .. }
            | InstrK::Repita { corpo, cond, .. } => {
                self.expr(cond);
                self.bloco(corpo);
            }
            InstrK::ParaNumerico {
                inicio,
                fim,
                passo,
                corpo,
                ..
            } => {
                self.expr(inicio);
                self.expr(fim);
                if let Some(p) = passo {
                    self.expr(p);
                }
                self.bloco(corpo);
            }
            InstrK::ParaCada {
                iteravel, corpo, ..
            } => {
                self.expr(iteravel);
                self.bloco(corpo);
            }
            InstrK::ParaC {
                inicio,
                cond,
                passo,
                corpo,
                ..
            } => {
                if let Some(x) = inicio {
                    self.instr(x);
                }
                if let Some(c) = cond {
                    self.expr(c);
                }
                if let Some(x) = passo {
                    self.instr(x);
                }
                self.bloco(corpo);
            }
            InstrK::Escolha {
                valor,
                casos,
                padrao,
            } => {
                self.expr(valor);
                for c in casos {
                    for p in &c.padroes {
                        match p {
                            PadraoCaso::Valor(e) => self.expr(e),
                            PadraoCaso::Intervalo { inicio, fim, .. } => {
                                self.expr(inicio);
                                self.expr(fim);
                            }
                            PadraoCaso::Variante { .. } => {}
                            PadraoCaso::Completo(p) => {
                                let mut es = Vec::new();
                                p.expressoes(&mut es);
                                for e in es {
                                    self.expr(e);
                                }
                            }
                        }
                    }
                    if let Some(g) = &c.guarda {
                        self.expr(g);
                    }
                    self.bloco(&c.corpo);
                }
                if let Some(b) = padrao {
                    self.bloco(b);
                }
            }
            InstrK::Retorna(e) => {
                if let Some(e) = e {
                    self.expr(e);
                }
            }
            InstrK::Produzir(e) => self.expr(e),
            InstrK::Assercao { cond, mensagem } => {
                self.expr(cond);
                if let Some(m) = mensagem {
                    self.expr(m);
                }
            }
            InstrK::Bloco(b) => self.bloco(b),
            InstrK::Classe(c) => {
                for d in &c.decoradores {
                    self.args(&d.args);
                }
                for m in &c.membros {
                    for d in &m.decoradores {
                        self.args(&d.args);
                    }
                    match &m.k {
                        MembroK::Campo { valor, .. } => {
                            if let Some(e) = valor {
                                self.expr(e);
                            }
                        }
                        MembroK::Metodo { funcao, .. } => self.funcao(funcao),
                    }
                }
            }
            InstrK::Tente {
                corpo,
                pegues,
                senao,
                finalmente,
            } => {
                self.bloco(corpo);
                for p in pegues {
                    if let Some(f) = &p.filtro {
                        self.expr(f);
                    }
                    self.bloco(&p.corpo);
                }
                if let Some(b) = senao {
                    self.bloco(b);
                }
                if let Some(b) = finalmente {
                    self.bloco(b);
                }
            }
            InstrK::Tendo { valor, corpo, .. } => {
                self.expr(valor);
                self.bloco(corpo);
            }
            InstrK::Exportar(i) => self.instr(i),
            InstrK::Sustar(_) | InstrK::Continua(_) | InstrK::Importar(_) | InstrK::Invalida => {}
            InstrK::ApelidoTipo { .. } | InstrK::Externo(_) => {}
            InstrK::SustarValor { valor, .. } => self.expr(valor),
        }
    }

    fn expr(&mut self, e: &Expr) {
        match &e.tipo {
            ExprK::Inteiro(_)
            | ExprK::Real(_)
            | ExprK::Texto(_)
            | ExprK::Caractere(_)
            | ExprK::Regex { .. }
            | ExprK::Grande(_)
            | ExprK::Logico(_)
            | ExprK::Nulo
            | ExprK::Nome(_)
            | ExprK::Alvo
            | ExprK::Super { .. }
            | ExprK::Invalida => {}
            ExprK::Interpolacao(partes) => {
                for p in partes {
                    if let ParteInterp::Expr { expr, .. } = p {
                        self.expr(expr);
                    }
                }
            }
            ExprK::Vetor(v) | ExprK::Tupla(v) | ExprK::Conjunto(v) => {
                for x in v {
                    self.expr(x);
                }
            }
            ExprK::Dicionario(v) => {
                for (k, x) in v {
                    self.expr(k);
                    self.expr(x);
                }
            }
            ExprK::Unaria(_, x)
            | ExprK::Tarefa(x)
            | ExprK::Aguardar(x)
            | ExprK::CampoTupla(x, _)
            | ExprK::Desembrulhar(x)
            | ExprK::TipoDe(x)
            | ExprK::ImportarDinamico(x)
            | ExprK::Eh { valor: x, .. } => self.expr(x),
            ExprK::Compreensao(c) => {
                self.expr(&c.elemento);
                if let Some(v) = &c.valor {
                    self.expr(v);
                }
                for cl in &c.clausulas {
                    match cl {
                        Clausula::Para { iteravel: x, .. } | Clausula::Se(x) => self.expr(x),
                    }
                }
            }
            ExprK::Fatia {
                objeto,
                inicio,
                fim,
                passo,
            } => {
                self.expr(objeto);
                for l in [inicio, fim, passo].into_iter().flatten() {
                    self.expr(l);
                }
            }
            ExprK::Binaria(_, a, b)
            | ExprK::Logica(_, a, b)
            | ExprK::Coalescencia(a, b)
            | ExprK::Indice(a, b)
            | ExprK::Seguro {
                objeto: a,
                corpo: b,
            } => {
                self.expr(a);
                self.expr(b);
            }
            ExprK::Comparacao(a, resto) => {
                self.expr(a);
                for (_, x, _) in resto {
                    self.expr(x);
                }
            }
            ExprK::Laco { laco, senao } => {
                self.instr(laco);
                if let Some(s) = senao {
                    self.expr(s);
                }
            }
            ExprK::Ternario(a, b, c) => {
                self.expr(a);
                self.expr(b);
                self.expr(c);
            }
            ExprK::Chamada { funcao, args } => {
                match &funcao.tipo {
                    ExprK::Nome(n) if !self.proprias.contains(&sem_acentos(n)) => {
                        self.confere(n, funcao.span)
                    }
                    ExprK::Membro {
                        nome, span_nome, ..
                    } => self.confere(nome, *span_nome),
                    ExprK::Super { nome, span_nome } => self.confere(nome, *span_nome),
                    _ => {}
                }
                self.expr(funcao);
                self.args(args);
            }
            ExprK::Membro { objeto, .. } => self.expr(objeto),
            ExprK::Lambda(f) => self.funcao(f),
            ExprK::Intervalo {
                inicio, fim, passo, ..
            } => {
                self.expr(inicio);
                self.expr(fim);
                if let Some(k) = passo {
                    self.expr(k);
                }
            }
            ExprK::Novo { args, .. } => self.args(args),
        }
    }
}

// ----- correção de uma resposta -------------------------------------------------------

/// Módulos que o corretor não deixa importar.
const MODULOS_RECUSADOS: &[&str] = &["arquivos", "sistema", "rede"];

/// O que roda: a resposta sozinha ou junto com os pacotes que o exercício
/// permite (`pacotes_permitidos`).
enum Executavel {
    Unico(Compilado),
    ComPacotes(crate::Projeto),
}

struct Preparo {
    /// Texto Gandr da resposta (traduzido, se veio de um dialeto).
    codigo: String,
    fonte: Fonte,
    compilado: Option<Executavel>,
    diagnosticos: Vec<String>,
    observacoes: Vec<String>,
    /// Usa função proibida (nota zero ou desconto).
    proibida: bool,
    /// Recusada antes de rodar (nota zero).
    recusada: bool,
}

fn renderizar(diags: &[Diagnostico], fonte: &Fonte) -> Vec<String> {
    diags
        .iter()
        .map(|d| renderizar_terminal(d, fonte, Estilo::Simples))
        .collect()
}

fn resumo_diag(d: &Diagnostico, fonte: &Fonte) -> String {
    match d.span_principal() {
        Some(s) => format!(
            "{} na linha {}: {}",
            d.codigo,
            fonte.posicao(s.inicio).linha,
            d.mensagem
        ),
        None => format!("{}: {}", d.codigo, d.mensagem),
    }
}

/// Lê, traduz, confere a caixa de areia e compila a resposta.
fn preparar(ex: &Exercicio, caminho: &Path, original: &str) -> Preparo {
    let nome = caminho
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let mut traduzido = false;
    let mut prep = Preparo {
        codigo: original.to_string(),
        fonte: Fonte::new(nome.clone(), original),
        compilado: None,
        diagnosticos: Vec::new(),
        observacoes: Vec::new(),
        proibida: false,
        recusada: false,
    };
    // dialetos
    if let Some(d) = gandr_dialetos::dialeto_do_arquivo(&nome, original) {
        let t = gandr_dialetos::traduzir(d, &nome, original);
        if t.tem_erros() {
            let erros: Vec<Diagnostico> =
                t.diagnosticos.into_iter().filter(|d| d.eh_erro()).collect();
            prep.diagnosticos = renderizar(&erros, &prep.fonte);
            if let Some(d) = erros.first() {
                prep.observacoes
                    .push(format!("não compilou ({})", resumo_diag(d, &prep.fonte)));
            }
            prep.recusada = true;
            return prep;
        }
        prep.codigo = t.codigo;
        traduzido = true;
        prep.fonte = Fonte::new(
            format!("{nome} (traduzido para Gandr)"),
            prep.codigo.clone(),
        );
    }
    let r = gandr_sintaxe::analisar(&prep.codigo);
    if r.diagnosticos.iter().any(|d| d.eh_erro()) {
        let mut d: Vec<Diagnostico> = r.diagnosticos.into_iter().filter(|d| d.eh_erro()).collect();
        ordenar(&mut d);
        prep.observacoes.push(format!(
            "não compilou ({})",
            resumo_diag(&d[0], &prep.fonte)
        ));
        prep.diagnosticos = renderizar(&d, &prep.fonte);
        prep.recusada = true;
        return prep;
    }
    let mut programa = r.programa;
    let mut caixa: Vec<Diagnostico> = Vec::new();
    // pacotes do pacote.toml do exercício (só se o exercício permitir algum)
    let opcoes_ex = if ex.pacotes_permitidos.is_empty() {
        crate::OpcoesProjeto::default()
    } else {
        crate::OpcoesProjeto::do_caminho(&ex.pasta.join("exercicio.toml"), &ler_do_disco)
            .unwrap_or_default()
    };
    let mut usa_pacotes = false;
    // importações proibidas
    for i in &programa.instrucoes {
        if let InstrK::Importar(imp) = &i.tipo {
            let m = sem_acentos(&imp.modulo);
            let pacote = imp.modulo.split('/').next().unwrap_or("");
            if imp.caminho && !traduzido && ex.pacotes_permitidos.iter().any(|p| p == pacote) {
                usa_pacotes = true;
            } else if !imp.caminho && gandr_padrao_gandr::modulo(&imp.modulo).is_some() {
                // módulo da biblioteca escrito em Gandr (`estruturas`, `algoritmos`):
                // compila como projeto, que sabe carregar os módulos embutidos
                usa_pacotes = true;
                if let Some(lista) = ex
                    .modulos_permitidos
                    .as_ref()
                    .filter(|l| !l.iter().any(|x| sem_acentos(x) == m))
                {
                    caixa.push(modulo_fora_da_lista(&imp.modulo, imp.span_modulo, lista));
                }
            } else if imp.caminho && opcoes_ex.pacotes.declarados.iter().any(|p| p == pacote) {
                caixa.push(
                    Diagnostico::erro(
                        "E2131",
                        format!("o exercício não deixa usar o pacote `{pacote}`"),
                    )
                    .em(imp.span_modulo, "pacote fora da lista")
                    .explicando(format!(
                        "o professor liberou só: {}",
                        ex.pacotes_permitidos
                            .iter()
                            .map(|x| format!("`{x}`"))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ))
                    .sugerindo("resolva sem este pacote"),
                );
            } else if imp.caminho || !crate::exercicio::modulo_da_biblioteca(&imp.modulo) {
                caixa.push(
                    Diagnostico::erro(
                        "E2131",
                        format!("o corretor não deixa importar `{}`", imp.modulo),
                    )
                    .em(imp.span_modulo, "importação recusada")
                    .explicando("a resposta é corrigida sozinha, sem outros arquivos")
                    .sugerindo("escreva tudo no próprio arquivo da resposta"),
                );
            } else if let Some(lista) = ex
                .modulos_permitidos
                .as_ref()
                .filter(|l| !l.iter().any(|x| sem_acentos(x) == m))
            {
                caixa.push(modulo_fora_da_lista(&imp.modulo, imp.span_modulo, lista));
            } else if MODULOS_RECUSADOS.contains(&m.as_str()) {
                caixa.push(
                    Diagnostico::erro("E2131", format!("o corretor não deixa usar o módulo `{}`", imp.modulo))
                        .em(imp.span_modulo, "módulo recusado")
                        .explicando("na correção automática o programa não pode ler nem gravar arquivos, usar a rede nem mexer no sistema; a entrada vem de `leia()` e a resposta sai por `escreva()`")
                        .sugerindo("tire este `importar` e use `leia()` e `escreva()`"),
                );
            }
        }
    }
    // nível
    if let Some(nivel_ex) = ex.nivel {
        if traduzido {
            // o nível da tradução é do tradutor, não do aluno
            programa.nivel = None;
        }
        match programa.nivel {
            Some((n, s)) if n > nivel_ex && !ex.modo_prova => {
                caixa.push(
                    Diagnostico::erro(
                        "E2132",
                        format!(
                            "o exercício é do nível {}, mas a resposta declara #nível {}",
                            nivel_ex.nome(),
                            n.nome()
                        ),
                    )
                    .em(s, "nível acima do exercício")
                    .explicando(format!(
                        "o professor fixou o nível {} ({}) para este exercício",
                        nivel_ex.nome(),
                        nivel_ex.disciplina()
                    ))
                    .sugerindo(format!(
                        "apague esta linha ou escreva `#nível {}`",
                        nivel_ex.nome()
                    )),
                );
            }
            Some((n, s)) if ex.modo_prova && n != nivel_ex => {
                caixa.push(
                    Diagnostico::erro(
                        "E2132",
                        format!(
                            "na prova o nível é travado em {}, mas a resposta declara #nível {}",
                            nivel_ex.nome(),
                            n.nome()
                        ),
                    )
                    .em(s, "nível diferente do da prova")
                    .explicando(format!(
                        "no modo prova vale só o nível {} ({})",
                        nivel_ex.nome(),
                        nivel_ex.disciplina()
                    ))
                    .sugerindo(format!(
                        "apague esta linha ou escreva `#nível {}`",
                        nivel_ex.nome()
                    )),
                );
            }
            Some(_) => {}
            None => programa.nivel = Some((nivel_ex, Span::default())),
        }
    }
    if !caixa.is_empty() {
        for d in &caixa {
            prep.observacoes.push(match d.codigo {
                "E2132" if ex.modo_prova => "recusada: nível diferente do da prova".to_string(),
                "E2132" => "recusada: nível acima do exercício".to_string(),
                _ => format!("recusada: {}", d.mensagem),
            });
        }
        prep.diagnosticos = renderizar(&caixa, &prep.fonte);
        prep.recusada = true;
        return prep;
    }
    // funções proibidas
    let usos = usos_proibidos(&programa, &ex.funcoes_proibidas);
    if !usos.is_empty() {
        prep.proibida = true;
        let mut diags = Vec::new();
        let mut nomes: Vec<String> = Vec::new();
        for (n, s) in &usos {
            let linha = prep.fonte.posicao(s.inicio).linha;
            nomes.push(format!("`{n}` (linha {linha})"));
            let consequencia = match ex.desconto_funcao_proibida {
                Some(d) => format!("desconto de {} na nota", numero_br(d)),
                None => "a nota desta resposta é zero".to_string(),
            };
            diags.push(
                Diagnostico::erro("E2130", format!("`{n}` é proibida neste exercício"))
                    .em(*s, "função proibida")
                    .explicando(format!(
                        "o exercício pede que você escreva a solução sem `{n}` ({consequencia})"
                    ))
                    .sugerindo("implemente a lógica com laços e variáveis"),
            );
        }
        prep.observacoes
            .push(format!("usa função proibida: {}", nomes.join(", ")));
        prep.diagnosticos.extend(renderizar(&diags, &prep.fonte));
    }
    if usa_pacotes {
        compilar_com_pacotes(&mut prep, &programa, &nome, opcoes_ex, ex);
        return prep;
    }
    // tipos e bytecode
    let mut ctx = Contexto::new();
    let analise = gandr_semantica::verificar(&programa, &mut ctx);
    let mut erros: Vec<Diagnostico> = analise
        .diagnosticos
        .iter()
        .filter(|d| d.eh_erro())
        .cloned()
        .collect();
    if !erros.is_empty() {
        ordenar(&mut erros);
        erros.dedup_by(|a, b| {
            a.codigo == b.codigo
                && a.mensagem == b.mensagem
                && a.span_principal() == b.span_principal()
        });
        prep.observacoes.push(format!(
            "não compilou ({})",
            resumo_diag(&erros[0], &prep.fonte)
        ));
        prep.diagnosticos.extend(renderizar(&erros, &prep.fonte));
        prep.recusada = true;
        return prep;
    }
    let principal = gandr_compilador::compilar(&programa, &analise, false);
    prep.compilado = Some(Executavel::Unico(Compilado {
        principal,
        nglobais: ctx.globais.len(),
        avisos: Vec::new(),
        nomes_globais: nomes_globais(&ctx),
    }));
    prep
}

/// Compila a resposta junto com os pacotes que ela importa. Só os arquivos
/// dos pacotes do `pacote.toml` do exercício podem ser lidos; os pacotes são
/// verificados no nível deles, e a resposta no nível do exercício.
fn compilar_com_pacotes(
    prep: &mut Preparo,
    programa: &Programa,
    nome: &str,
    mut opcoes: crate::OpcoesProjeto,
    ex: &Exercicio,
) {
    opcoes.nivel = programa.nivel.map(|(n, _)| n.nome().to_string());
    // os níveis próprios da turma não valem no corretor
    opcoes.pacote = None;
    let caminho = ex.pasta.join(nome);
    let pastas: Vec<PathBuf> = opcoes
        .pacotes
        .pacotes
        .iter()
        .map(|p| p.pasta.clone())
        .collect();
    let codigo = prep.codigo.clone();
    let alvo = caminho.clone();
    let ler = move |p: &Path| -> Option<String> {
        if p == alvo {
            Some(codigo.clone())
        } else if pastas.iter().any(|d| p.starts_with(d)) {
            ler_do_disco(p)
        } else {
            None
        }
    };
    match crate::compilar_projeto_com(&caminho, nome, &prep.codigo, &ler, &opcoes) {
        Ok(p) => prep.compilado = Some(Executavel::ComPacotes(p)),
        Err((modulos, diags)) => {
            let erros: Vec<&Diagnostico> = diags.iter().filter(|d| d.eh_erro()).collect();
            if let Some(d) = erros.first() {
                prep.observacoes
                    .push(format!("não compilou ({})", d.mensagem));
            }
            prep.diagnosticos.extend(
                erros
                    .iter()
                    .map(|d| renderizar_no_projeto(d, &modulos, Estilo::Simples)),
            );
            prep.recusada = true;
        }
    }
}

fn modulo_fora_da_lista(modulo: &str, span: Span, lista: &[String]) -> Diagnostico {
    let permitidos = if lista.is_empty() {
        "nenhum módulo".to_string()
    } else {
        lista
            .iter()
            .map(|x| format!("`{x}`"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    Diagnostico::erro(
        "E2131",
        format!("o exercício não deixa usar o módulo `{modulo}`"),
    )
    .em(span, "módulo fora da lista")
    .explicando(format!("o professor liberou só: {permitidos}"))
    .sugerindo("resolva sem este módulo")
}

fn motivo_do_erro(e: &ErroExec, fonte: &Fonte, limites: &Limites) -> String {
    let limite = limites.passos;
    let linha = e
        .span
        .map(|s| format!(" na linha {}", fonte.posicao(s.inicio).linha))
        .unwrap_or_default();
    match e.codigo {
        "E3021" => format!(
            "passou do limite de {} passos e foi interrompido{linha} (laço infinito?)",
            milhares(limite)
        ),
        "E3024" => format!(
            "passou do limite de tempo de {} ms e foi interrompido{linha} (laço infinito ou espera longa?)",
            milhares(limites.tempo.as_millis() as u64)
        ),
        "E3023" => format!(
            "passou do limite de memória de {} MiB e foi interrompido{linha}",
            milhares((limites.memoria / (1024 * 1024)) as u64)
        ),
        "E3020" => format!("passou do limite de chamadas aninhadas e foi interrompido{linha} (recursão sem caso base?)"),
        "E3030" => format!("pediu mais entradas com leia() do que o teste fornece{linha}"),
        c => format!("parou com o erro {c}{linha}: {}", e.mensagem),
    }
}

fn rodar_caso(
    c: &Executavel,
    entrada: &str,
    limites: &Limites,
) -> (String, Option<ErroExec>, Duration) {
    modulo::reiniciar();
    let inicio = Instant::now();
    let cap = Captura::com_entrada(entrada);
    let saida = cap.saida.clone();
    let mut vm = nova_vm(Box::new(Isolado::sem_arquivos(cap)));
    limites.aplicar(&mut vm);
    let r = match c {
        Executavel::Unico(c) => vm.executar(c.principal.clone(), c.nglobais).map(|_| ()),
        Executavel::ComPacotes(p) => executar_projeto(&mut vm, p),
    };
    drop(vm);
    let s = saida.borrow().clone();
    (s, r.err(), inicio.elapsed())
}

/// Roda os testes em Gandr do exercício com a resposta como `resposta.gandr`.
fn rodar_testes_gandr(
    ex: &Exercicio,
    codigo: &str,
    limites: &Limites,
) -> Result<Vec<ResultadoCaso>, String> {
    let limite = limites.passos;
    let Some((caminho, texto)) = &ex.testes_gandr else {
        return Ok(Vec::new());
    };
    let pasta = ex.pasta.clone();
    let resposta = codigo.to_string();
    let caminho_testes = caminho.clone();
    let texto_testes = texto.clone();
    // as pastas dos pacotes que o exercício permite também podem ser lidas
    let pastas_pacotes: Vec<PathBuf> = if ex.pacotes_permitidos.is_empty() {
        Vec::new()
    } else {
        crate::OpcoesProjeto::do_caminho(caminho, &ler_do_disco)
            .map(|o| o.pacotes.pacotes.iter().map(|p| p.pasta.clone()).collect())
            .unwrap_or_default()
    };
    let ler = move |p: &Path| -> Option<String> {
        if p.file_name().is_some_and(|n| n == "resposta.gandr") {
            Some(resposta.clone())
        } else if p == caminho_testes {
            Some(texto_testes.clone())
        } else if p.starts_with(&pasta) || pastas_pacotes.iter().any(|d| p.starts_with(d)) {
            ler_do_disco(p)
        } else {
            None
        }
    };
    let nome = caminho
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let projeto = match compilar_projeto(caminho, &nome, texto, &ler) {
        Ok(p) => p,
        Err((modulos, diags)) => {
            let texto: String = diags
                .iter()
                .filter(|d| d.eh_erro())
                .map(|d| renderizar_no_projeto(d, &modulos, Estilo::Simples))
                .collect::<Vec<_>>()
                .join("\n");
            return Err(texto);
        }
    };
    // importar a resposta roda o código de fora das funções, que costuma ler a
    // entrada: ele recebe a entrada do primeiro teste de entrada e saída
    let entrada = ex.testes.first().map(|t| t.entrada.as_str()).unwrap_or("");
    let captura = Captura::com_entrada(entrada);
    let saida = captura.saida.clone();
    let mut vm = nova_vm(Box::new(Isolado::sem_arquivos(captura)));
    limites.vezes(MULTIPLO_TESTES_GANDR).aplicar(&mut vm);
    modulo::configurar(Configuracao {
        coletar: true,
        filtro: None,
        saida: Some(saida),
        passos_por_teste: Some(limite),
        executor: None,
    });
    let mut erro_topo = None;
    if let Err(e) = executar_projeto(&mut vm, &projeto) {
        erro_topo = Some(renderizar_no_projeto(
            &e.para_diagnostico(),
            &projeto.modulos,
            Estilo::Simples,
        ));
    }
    let limites = limites_de_tempo(texto);
    for f in funcoes_com_teste(texto) {
        let achada = projeto
            .nomes_globais
            .iter()
            .enumerate()
            .rev()
            .filter(|(_, n)| n.as_deref() == Some(f.as_str()))
            .map(|(i, _)| i)
            .find(|&i| matches!(vm.globais.get(i), Some(Valor::Funcao(c)) if *c.proto.nome == *f));
        if let Some(i) = achada {
            let limite = limites.get(&f).copied();
            modulo::registrar_com_limite(&f, vm.globais[i].clone(), limite);
        }
    }
    modulo::executar_coletados(&mut vm);
    let resultados = modulo::resultados();
    modulo::reiniciar();
    drop(vm);
    if resultados.is_empty() {
        if let Some(e) = erro_topo {
            return Err(e);
        }
    }
    Ok(resultados
        .into_iter()
        .map(|r| ResultadoCaso {
            nome: r.nome_completo(),
            origem: Origem::Gandr,
            peso: ex.peso_testes_gandr,
            oculto: false,
            passou: r.situacao == Situacao::Passou,
            tolerado: false,
            entrada: String::new(),
            esperado: String::new(),
            obtido: r.saida.clone(),
            motivo: match r.situacao {
                Situacao::Pulado => Some("o teste foi pulado".into()),
                _ => r.mensagem.clone(),
            },
            duracao: r.duracao,
        })
        .collect())
}

fn plural(n: usize, um: &str, varios: &str) -> String {
    format!("{n} {}", if n == 1 { um } else { varios })
}

/// Observações curtas sobre os testes que falharam (para a planilha).
fn resumir_falhas(casos: &[ResultadoCaso], obs: &mut Vec<String>) {
    let conta = |f: &dyn Fn(&str) -> bool| {
        casos
            .iter()
            .filter(|c| !c.passou && c.motivo.as_deref().is_some_and(f))
            .count()
    };
    let limite = conta(&|m| m.contains("limite de"));
    let entrada = conta(&|m| m.starts_with("pediu mais entradas"));
    let diferente = conta(&|m| m.starts_with("saída diferente"));
    let erro = conta(&|m| m.starts_with("parou com o erro"));
    if limite > 0 {
        obs.push(format!(
            "laço infinito ou lento demais em {}",
            plural(limite, "teste", "testes")
        ));
    }
    if erro > 0 {
        let mut codigos: Vec<&str> = casos
            .iter()
            .filter_map(|c| c.motivo.as_deref()?.strip_prefix("parou com o erro "))
            .filter_map(|m| m.split_whitespace().next())
            .collect();
        codigos.sort();
        codigos.dedup();
        obs.push(format!(
            "erro de execução em {} ({})",
            plural(erro, "teste", "testes"),
            codigos.join(", ")
        ));
    }
    if entrada > 0 {
        obs.push(format!(
            "leu mais entradas do que o teste fornece em {}",
            plural(entrada, "teste", "testes")
        ));
    }
    if diferente > 0 {
        obs.push(format!(
            "saída diferente da esperada em {}",
            plural(diferente, "teste", "testes")
        ));
    }
}

/// Corrige uma resposta.
pub fn corrigir_resposta(ex: &Exercicio, caminho: &Path) -> Correcao {
    let inicio = Instant::now();
    let arquivo = caminho
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let lido = std::fs::read(caminho).and_then(|b| {
        let hash = crate::prova::sha256(&b);
        String::from_utf8(b)
            .map(|t| (t, hash))
            .map_err(|_| std::io::Error::from(std::io::ErrorKind::InvalidData))
    });
    let (original, hash) = match lido {
        Ok((t, h)) => (t.replace("\r\n", "\n"), h),
        Err(e) => {
            return Correcao {
                aluno: nome_do_aluno("", caminho),
                arquivo,
                caminho: caminho.to_path_buf(),
                nota: 0.0,
                casos: Vec::new(),
                diagnosticos: Vec::new(),
                observacoes: vec![format!(
                    "não consegui ler o arquivo: {}",
                    gandr_diagnosticos::erro_sistema(&e)
                )],
                duracao: inicio.elapsed(),
                hash: None,
                criterios: Vec::new(),
            }
        }
    };
    let aluno = nome_do_aluno(&original, caminho);
    let limites = Limites::do_exercicio(ex);
    let prep = preparar(ex, caminho, &original);
    let mut casos = Vec::new();
    let mut observacoes = prep.observacoes.clone();
    let mut diagnosticos = prep.diagnosticos.clone();
    match &prep.compilado {
        Some(c) => {
            for t in &ex.testes {
                let (obtido, erro, duracao) = rodar_caso(c, &t.entrada, &limites);
                let comparacao = comparar_saidas(&obtido, &t.saida);
                let (passou, motivo) = match &erro {
                    Some(e) if e.codigo != "E0000" => {
                        (false, Some(motivo_do_erro(e, &prep.fonte, &limites)))
                    }
                    _ => match &comparacao {
                        // num teste oculto, a diferença entregaria a saída esperada
                        Comparacao::Diferente { .. } if t.oculto => {
                            (false, Some("saída diferente da esperada".to_string()))
                        }
                        Comparacao::Diferente { .. } => (
                            false,
                            Some(format!(
                                "saída diferente da esperada, {}",
                                gandr_padrao::testador::descrever_diferenca(&comparacao)
                            )),
                        ),
                        _ => (true, None),
                    },
                };
                casos.push(ResultadoCaso {
                    nome: t.nome.clone(),
                    origem: Origem::EntradaSaida,
                    peso: t.peso,
                    oculto: t.oculto,
                    passou,
                    tolerado: passou && comparacao == Comparacao::Tolerada,
                    entrada: t.entrada.clone(),
                    esperado: t.saida.clone(),
                    obtido,
                    motivo,
                    duracao,
                });
            }
            match rodar_testes_gandr(ex, &prep.codigo, &limites) {
                Ok(v) => casos.extend(v),
                Err(d) => {
                    observacoes.push("os testes em Gandr não rodaram com esta resposta".into());
                    diagnosticos.push(d.clone());
                    casos.push(ResultadoCaso {
                        nome: "testes em Gandr".into(),
                        origem: Origem::Gandr,
                        peso: ex.peso_testes_gandr,
                        oculto: false,
                        passou: false,
                        tolerado: false,
                        entrada: String::new(),
                        esperado: String::new(),
                        obtido: String::new(),
                        motivo: Some(
                            "os testes não compilaram ou pararam com esta resposta (veja os diagnósticos)"
                                .into(),
                        ),
                        duracao: Duration::ZERO,
                    });
                }
            }
        }
        None => {
            // não compilou ou foi recusada: todos os testes falham
            for t in &ex.testes {
                casos.push(ResultadoCaso {
                    nome: t.nome.clone(),
                    origem: Origem::EntradaSaida,
                    peso: t.peso,
                    oculto: t.oculto,
                    passou: false,
                    tolerado: false,
                    entrada: t.entrada.clone(),
                    esperado: t.saida.clone(),
                    obtido: String::new(),
                    motivo: Some(NAO_RODOU.into()),
                    duracao: Duration::ZERO,
                });
            }
        }
    }
    resumir_falhas(&casos, &mut observacoes);
    let peso_total: f64 = casos.iter().map(|c| c.peso).fold(0.0, |a, b| a + b);
    let peso_ok: f64 = casos
        .iter()
        .filter(|c| c.passou)
        .map(|c| c.peso)
        .fold(0.0, |a, b| a + b);
    let mut nota = if peso_total > 0.0 {
        10.0 * peso_ok / peso_total
    } else {
        0.0
    };
    let criterios = avaliar_rubrica(ex, &casos, &prep);
    if !criterios.is_empty() {
        nota = nota_da_rubrica(&criterios);
        let manuais: Vec<&ResultadoCriterio> =
            criterios.iter().filter(|c| c.fracao.is_none()).collect();
        if !manuais.is_empty() {
            observacoes.push(format!(
                "falta avaliar à mão: {}",
                manuais
                    .iter()
                    .map(|c| c.nome.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
    }
    if prep.recusada {
        nota = 0.0;
    }
    // com o critério `sem_funcoes_proibidas`, a função proibida só perde ele
    let proibida_na_rubrica = ex
        .criterios
        .iter()
        .any(|c| c.avaliacao == Avaliacao::SemProibidas);
    if prep.proibida && !proibida_na_rubrica {
        nota = match ex.desconto_funcao_proibida {
            Some(d) => (nota - d).max(0.0),
            None => 0.0,
        };
    }
    let nota = (nota * 100.0).round() / 100.0 + 0.0;
    Correcao {
        aluno,
        arquivo,
        caminho: caminho.to_path_buf(),
        nota,
        casos,
        diagnosticos,
        observacoes,
        duracao: inicio.elapsed(),
        hash: Some(hash),
        criterios,
    }
}

/// Avalia cada critério da rubrica com os casos já rodados.
fn avaliar_rubrica(
    ex: &Exercicio,
    casos: &[ResultadoCaso],
    prep: &Preparo,
) -> Vec<ResultadoCriterio> {
    ex.criterios
        .iter()
        .map(|c| {
            let (fracao, detalhe) = match &c.avaliacao {
                Avaliacao::Testes(nomes) => {
                    let escolhidos: Vec<&ResultadoCaso> = casos
                        .iter()
                        .filter(|x| nomes.is_empty() || nomes.contains(&x.nome))
                        .collect();
                    let total: f64 = escolhidos.iter().map(|x| x.peso).fold(0.0, |a, b| a + b);
                    let ok: f64 = escolhidos
                        .iter()
                        .filter(|x| x.passou)
                        .map(|x| x.peso)
                        .fold(0.0, |a, b| a + b);
                    let passaram = escolhidos.iter().filter(|x| x.passou).count();
                    let fr = if total > 0.0 { ok / total } else { 0.0 };
                    (
                        Some(fr),
                        format!(
                            "{passaram} de {}",
                            plural(escolhidos.len(), "teste", "testes")
                        ),
                    )
                }
                Avaliacao::SemProibidas => {
                    if prep.proibida {
                        (Some(0.0), "usa função proibida".to_string())
                    } else {
                        (Some(1.0), "não usa função proibida".to_string())
                    }
                }
                Avaliacao::Compila => {
                    if prep.compilado.is_some() {
                        (Some(1.0), "compila".to_string())
                    } else {
                        (Some(0.0), "não compilou ou foi recusada".to_string())
                    }
                }
                Avaliacao::Manual => (None, "a avaliar pelo professor".to_string()),
            };
            ResultadoCriterio {
                nome: c.nome.clone(),
                peso: c.peso,
                fracao,
                detalhe,
            }
        })
        .collect()
}

/// Nota de 0 a 10 pela rubrica: os critérios manuais contam no total dos
/// pesos, mas valem zero até o professor avaliar.
fn nota_da_rubrica(criterios: &[ResultadoCriterio]) -> f64 {
    let total: f64 = criterios.iter().map(|c| c.peso).fold(0.0, |a, b| a + b);
    if total <= 0.0 {
        return 0.0;
    }
    let ganho: f64 = criterios
        .iter()
        .map(|c| c.peso * c.fracao.unwrap_or(0.0))
        .fold(0.0, |a, b| a + b);
    10.0 * ganho / total
}

/// O código Gandr de uma resposta (traduzido, se veio de um dialeto), para a
/// comparação de similaridade.
pub fn codigo_gandr(caminho: &Path) -> Option<String> {
    let texto = std::fs::read_to_string(caminho).ok()?.replace("\r\n", "\n");
    let nome = caminho.file_name()?.to_string_lossy().to_string();
    match gandr_dialetos::dialeto_do_arquivo(&nome, &texto) {
        Some(d) => {
            let t = gandr_dialetos::traduzir(d, &nome, &texto);
            (!t.tem_erros()).then_some(t.codigo)
        }
        None => Some(texto),
    }
}

/// Os relatórios de similaridade de uma correção.
pub struct RelatoriosSimilaridade {
    /// Quantos pares passaram do limiar.
    pub pares: usize,
    pub csv: String,
    pub md: String,
    pub html: String,
}

/// Os pares de respostas parecidas, a planilha e os relatórios de
/// similaridade (`similaridade.csv`, `similaridade.md` e
/// `similaridade.html`). `anterior` é a planilha de uma correção anterior,
/// para manter a coluna `revisao`; `base` troca o arquivo inicial do
/// exercício como código dado pelo professor.
pub fn similaridade(
    ex: &Exercicio,
    correcoes: &[Correcao],
    limiar: f64,
    anterior: Option<&str>,
    base: Option<&str>,
) -> RelatoriosSimilaridade {
    use crate::similaridade as sim;
    let respostas: Vec<sim::Resposta> = correcoes
        .iter()
        .map(|c| sim::Resposta {
            aluno: c.aluno.clone(),
            arquivo: c.arquivo.clone(),
            codigo: codigo_gandr(&c.caminho).unwrap_or_default(),
        })
        .collect();
    let base = base.unwrap_or(&ex.arquivo_inicial);
    let pares = sim::comparar(&respostas, Some(base), limiar);
    RelatoriosSimilaridade {
        pares: pares.len(),
        csv: sim::csv(&pares, &respostas, anterior),
        md: sim::relatorio_md(&pares, &respostas, limiar),
        html: sim::relatorio::html(&pares, &respostas, limiar, None),
    }
}

/// Arquivos de resposta de uma pasta (`.gandr` e dialetos), em ordem alfabética.
pub fn respostas_da_pasta(pasta: &Path) -> Result<Vec<PathBuf>, String> {
    let ler = std::fs::read_dir(pasta).map_err(|e| {
        format!(
            "não consegui abrir a pasta {}: {}",
            pasta.display(),
            gandr_diagnosticos::erro_sistema(&e)
        )
    })?;
    let mut v: Vec<PathBuf> = ler
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .filter(|p| {
            let nome = p
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            !nome.ends_with(".teste.gandr")
                && p.extension().is_some_and(|e| {
                    EXTENSOES.contains(&e.to_string_lossy().to_lowercase().as_str())
                })
        })
        .collect();
    v.sort();
    Ok(v)
}

/// Corrige todas as respostas, em paralelo, na ordem dos arquivos.
pub fn corrigir_todas(ex: &Exercicio, arquivos: &[PathBuf]) -> Vec<Correcao> {
    let n = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .clamp(1, 16)
        .min(arquivos.len().max(1));
    let mut saida: Vec<Option<Correcao>> = vec![None; arquivos.len()];
    std::thread::scope(|s| {
        let mut alcas = Vec::new();
        for k in 0..n {
            let alca = std::thread::Builder::new()
                .stack_size(64 * 1024 * 1024)
                .spawn_scoped(s, move || {
                    let mut feitas = Vec::new();
                    let mut i = k;
                    while i < arquivos.len() {
                        feitas.push((i, corrigir_resposta(ex, &arquivos[i])));
                        i += n;
                    }
                    feitas
                })
                .expect("não consegui criar uma linha de execução");
            alcas.push(alca);
        }
        for a in alcas {
            if let Ok(v) = a.join() {
                for (i, c) in v {
                    saida[i] = Some(c);
                }
            }
        }
    });
    saida
        .into_iter()
        .zip(arquivos)
        .map(|(c, p)| {
            c.unwrap_or_else(|| Correcao {
                aluno: nome_do_aluno("", p),
                arquivo: p
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default(),
                caminho: p.clone(),
                nota: 0.0,
                casos: Vec::new(),
                diagnosticos: Vec::new(),
                observacoes: vec!["erro interno ao corrigir esta resposta".into()],
                duracao: Duration::ZERO,
                hash: None,
                criterios: Vec::new(),
            })
        })
        .collect()
}

// ----- saídas -------------------------------------------------------------------------

/// `7,5` (uma ou duas casas, vírgula decimal).
pub fn numero_br(x: f64) -> String {
    let s = format!("{x:.2}");
    let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
    let s = if s.contains('.') || !s.is_empty() {
        s
    } else {
        "0".into()
    };
    s.replace('.', ",")
}

fn nota_br(x: f64) -> String {
    format!("{x:.1}").replace('.', ",")
}

fn milhares(n: u64) -> String {
    let s = n.to_string();
    let mut r = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            r.push('.');
        }
        r.push(c);
    }
    r
}

fn csv_campo(t: &str) -> String {
    if t.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", t.replace('"', "\"\""))
    } else {
        t.to_string()
    }
}

/// A planilha `notas.csv`: separada por vírgulas, nota com ponto decimal.
pub fn csv(correcoes: &[Correcao]) -> String {
    let mut s = String::from("aluno,arquivo,nota,testes passados,total,observações\n");
    for c in correcoes {
        s.push_str(&format!(
            "{},{},{:.2},{},{},{}\n",
            csv_campo(&c.aluno),
            csv_campo(&c.arquivo),
            c.nota,
            c.passados(),
            c.total(),
            csv_campo(&c.observacoes.join("; "))
        ));
    }
    s
}

fn bloco_texto(t: &str) -> String {
    let cerca = if t.contains("```") { "~~~~" } else { "```" };
    let mut s = format!("{cerca}text\n{t}");
    if !t.ends_with('\n') {
        s.push('\n');
    }
    s.push_str(cerca);
    s.push('\n');
    s
}

/// Um texto de entrada ou saída no relatório (`rotulo:` e o bloco, ou "nenhuma").
fn secao_texto(rotulo: &str, t: &str) -> String {
    if t.is_empty() {
        format!("{rotulo}: nenhuma.\n\n")
    } else {
        format!("{rotulo}:\n\n{}\n", bloco_texto(t))
    }
}

/// Relatório da resposta, em Markdown.
pub fn relatorio(ex: &Exercicio, c: &Correcao) -> String {
    let mut s = format!("# Correção: {}\n\n", ex.titulo);
    s.push_str(&format!("- Aluno: {}\n", c.aluno));
    s.push_str(&format!("- Arquivo: {}\n", c.arquivo));
    s.push_str(&format!("- Nota: **{}** de 10\n", nota_br(c.nota)));
    s.push_str(&format!(
        "- Testes: {} de {} passaram\n",
        c.passados(),
        c.total()
    ));
    if let Some(n) = ex.nivel {
        s.push_str(&format!("- Nível do exercício: {}\n", n.nome()));
    }
    if ex.modo_prova {
        if let Some(h) = &c.hash {
            s.push_str(&format!("- Modo prova, SHA-256 da resposta: `{h}`\n"));
        }
    }
    s.push('\n');
    if !c.criterios.is_empty() {
        let total: f64 = c.criterios.iter().map(|x| x.peso).fold(0.0, |a, b| a + b);
        s.push_str("## Rubrica\n\n");
        s.push_str("| Critério | Peso | Resultado | Pontos |\n|---|---|---|---|\n");
        for x in &c.criterios {
            let maximo = if total > 0.0 {
                10.0 * x.peso / total
            } else {
                0.0
            };
            let pontos = match x.fracao {
                Some(f) => format!("{} de {}", nota_br(maximo * f + 0.0), nota_br(maximo)),
                None => format!("a avaliar (até {})", nota_br(maximo)),
            };
            s.push_str(&format!(
                "| {} | {} | {} | {} |\n",
                x.nome.replace('|', "/"),
                numero_br(x.peso),
                x.detalhe,
                pontos
            ));
        }
        s.push('\n');
    }
    if !c.observacoes.is_empty() {
        s.push_str("## Observações\n\n");
        for o in &c.observacoes {
            s.push_str(&format!("- {o}\n"));
        }
        s.push('\n');
    }
    if !c.diagnosticos.is_empty() {
        s.push_str("## Diagnósticos\n\n");
        for d in &c.diagnosticos {
            s.push_str(&bloco_texto(d.trim_end()));
            s.push('\n');
        }
    }
    let passaram: Vec<&ResultadoCaso> = c.casos.iter().filter(|x| x.passou).collect();
    let falharam: Vec<&ResultadoCaso> = c.casos.iter().filter(|x| !x.passou).collect();
    if !passaram.is_empty() {
        s.push_str("## Testes que passaram\n\n");
        for x in passaram {
            let mut linha = format!("- {} (peso {})", x.nome, numero_br(x.peso));
            if x.oculto {
                linha.push_str(", teste oculto");
            }
            if x.tolerado {
                linha.push_str(
                    ", com espaços a mais no fim das linhas ou sem a quebra de linha final",
                );
            }
            s.push_str(&linha);
            s.push('\n');
        }
        s.push('\n');
    }
    let nao_rodou = !falharam.is_empty()
        && falharam
            .iter()
            .all(|x| x.motivo.as_deref() == Some(NAO_RODOU));
    if nao_rodou {
        s.push_str("## Testes que falharam\n\n");
        s.push_str("Nenhum teste rodou, porque a resposta não compilou ou foi recusada (veja os diagnósticos).\n\n");
        for x in &falharam {
            s.push_str(&format!("- {} (peso {})\n", x.nome, numero_br(x.peso)));
        }
        s.push('\n');
    } else if !falharam.is_empty() {
        s.push_str("## Testes que falharam\n\n");
        for x in falharam {
            s.push_str(&format!("### {} (peso {})\n\n", x.nome, numero_br(x.peso)));
            if let Some(m) = &x.motivo {
                s.push_str(&format!("{m}\n\n"));
            }
            if x.oculto {
                s.push_str("Teste oculto: a entrada e a saída esperada não são mostradas.\n\n");
                continue;
            }
            if x.origem == Origem::EntradaSaida {
                s.push_str(&secao_texto("Entrada", &x.entrada));
                s.push_str(&secao_texto("Saída esperada", &x.esperado));
                s.push_str(&secao_texto("Saída obtida", &x.obtido));
            } else if !x.obtido.is_empty() {
                s.push_str(&secao_texto("O teste escreveu", &x.obtido));
            }
        }
    }
    s.push_str("---\n\nRegra de comparação: a saída precisa ser igual à esperada; espaços e tabulações no fim das linhas e a quebra de linha no fim do texto são tolerados.\n");
    s
}

/// Tabela do terminal: aluno, nota, testes e observações.
pub fn tabela(correcoes: &[Correcao]) -> String {
    let largura = correcoes
        .iter()
        .map(|c| c.aluno.chars().count())
        .max()
        .unwrap_or(5)
        .clamp(5, 40);
    let mut s = format!(
        "{:<largura$}  {:>5}  {:>7}  Observações\n",
        "Aluno", "Nota", "Testes"
    );
    for c in correcoes {
        let aluno: String = c.aluno.chars().take(largura).collect();
        let pad = largura - aluno.chars().count();
        let testes = format!("{}/{}", c.passados(), c.total());
        let obs = c.observacoes.first().cloned().unwrap_or_default();
        let obs: String = if obs.chars().count() > 70 {
            obs.chars().take(69).collect::<String>() + "…"
        } else {
            obs
        };
        s.push_str(&format!(
            "{aluno}{}  {:>5}  {testes:>7}  {obs}\n",
            " ".repeat(pad),
            nota_br(c.nota)
        ));
    }
    s
}

/// As correções como suítes de integração contínua (um aluno por suíte).
pub fn suites(correcoes: &[Correcao]) -> Vec<SuiteCi> {
    correcoes
        .iter()
        .map(|c| SuiteCi {
            nome: format!("{} ({})", c.aluno, c.arquivo),
            erro: None,
            duracao: c.duracao,
            casos: c
                .casos
                .iter()
                .map(|x| CasoCi {
                    classe: c.arquivo.clone(),
                    nome: x.nome.clone(),
                    situacao: if x.passou {
                        Situacao::Passou
                    } else {
                        Situacao::Falhou
                    },
                    mensagem: x.motivo.clone(),
                    duracao: x.duracao,
                })
                .collect(),
        })
        .collect()
}

/// Nome do relatório de cada correção (sem repetir).
pub fn nomes_de_relatorio(correcoes: &[Correcao]) -> Vec<String> {
    let mut usados = std::collections::HashSet::new();
    correcoes
        .iter()
        .map(|c| {
            let base = c
                .caminho
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "resposta".into());
            let mut nome = format!("{base}.md");
            let mut k = 2;
            while !usados.insert(nome.clone()) {
                nome = format!("{base}-{k}.md");
                k += 1;
            }
            nome
        })
        .collect()
}

/// Caminho para mostrar ao professor.
pub fn mostrar_caminho(p: &Path) -> String {
    caminho_visivel(p)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn nome_do_aluno_vem_do_comentario() {
        let p = Path::new("respostas/ana_souza.gandr");
        assert_eq!(
            nome_do_aluno("// aluno: Ana Souza\nescreva(1);", p),
            "Ana Souza"
        );
        assert_eq!(
            nome_do_aluno("#nível algoritmos1\n// Aluno:  Beto \n", p),
            "Beto"
        );
        assert_eq!(
            nome_do_aluno("Algoritmo \"x\"\n// aluno: Carlos", p),
            "Carlos"
        );
        assert_eq!(
            nome_do_aluno("a\nb\nc\nd\ne\n// aluno: Tarde", p),
            "ana_souza"
        );
        assert_eq!(nome_do_aluno("", p), "ana_souza");
    }

    #[test]
    fn acha_chamadas_e_metodos_proibidos() {
        let r = gandr_sintaxe::analisar(
            "var v = [3, 1];\nv.ordenar();\nvar w = ordenado(v);\nfunção f() { escreva(\"${máximo(1, 2)}\"); }\nvar x = ordenar;\nfunção somar(a: inteiro): inteiro { retorna a; }\nescreva(somar(2));\n",
        );
        let usos = usos_proibidos(
            &r.programa,
            &[
                "ordenar".into(),
                "ordenado".into(),
                "maximo".into(),
                "somar".into(),
            ],
        );
        let nomes: Vec<&str> = usos.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(nomes, vec!["ordenar", "ordenado", "máximo"]);
    }

    #[test]
    fn numeros_em_portugues() {
        assert_eq!(numero_br(7.5), "7,5");
        assert_eq!(numero_br(2.0), "2");
        assert_eq!(nota_br(10.0), "10,0");
        assert_eq!(milhares(10_000_000), "10.000.000");
        assert_eq!(csv_campo("a, b"), "\"a, b\"");
    }
}
