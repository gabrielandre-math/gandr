//! Módulo `testes` (seção 13 da especificação): `teste`, `grupo`, os quatro
//! ganchos, `teste.pular`, `teste.apenas`, `teste.parametrizado` e as
//! afirmações `afirmar.*`.
//!
//! Há dois modos:
//!
//! - **imediato** (`gandr executar`, a suíte de conformidade): um `teste` no
//!   topo do arquivo roda na hora; um `grupo` no topo junta o que foi
//!   declarado dentro dele e roda tudo ao terminar. O resultado aparece na
//!   saída do programa (`✓ nome`, `✗ nome` e a mensagem da falha).
//! - **coleta** (`gandr testar` e o corretor): tudo é só registrado enquanto o
//!   programa roda; depois, quem chamou roda os testes com
//!   [`executar_coletados`] e lê os resultados com [`resultados`]. Assim
//!   `teste.apenas` vale para o arquivo inteiro.
//!
//! Uma afirmação que falha lança o erro E3040 (`ErroDeAsserção`); quem roda o
//! teste pega o erro, marca o teste como falho e segue para o próximo.

use gandr_diagnosticos::{sem_acentos, Span};
use gandr_vm::relogio::Instante as Instant;
use gandr_vm::{Chave, ErroExec, FnNativa, Resultado, Valor, Vm};
use std::cell::RefCell;
use std::cmp::Ordering;
use std::rc::Rc;
use std::time::Duration;

// ----- estado ---------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Modo {
    Normal,
    Pular,
    Apenas,
}

struct TesteDecl {
    nome: String,
    corpo: Valor,
    args: Vec<Valor>,
    modo: Modo,
    /// O teste já nasce falho (um erro ao montar o grupo).
    falha: Option<String>,
    /// `@limiteTempo`: o corpo do teste precisa terminar dentro dele.
    limite: Option<Duration>,
}

struct GrupoDecl {
    nome: String,
    itens: Vec<ItemDecl>,
    antes_todos: Vec<Valor>,
    depois_todos: Vec<Valor>,
    antes_cada: Vec<Valor>,
    depois_cada: Vec<Valor>,
}

impl GrupoDecl {
    fn novo(nome: &str) -> Self {
        GrupoDecl {
            nome: nome.to_string(),
            itens: Vec::new(),
            antes_todos: Vec::new(),
            depois_todos: Vec::new(),
            antes_cada: Vec::new(),
            depois_cada: Vec::new(),
        }
    }
}

enum ItemDecl {
    Teste(TesteDecl),
    Grupo(GrupoDecl),
}

/// Como um teste terminou.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Situacao {
    Passou,
    Falhou,
    Pulado,
}

/// O resultado de um teste.
#[derive(Debug, Clone)]
pub struct ResultadoTeste {
    /// Grupos em que o teste está, do mais externo ao mais interno.
    pub grupos: Vec<String>,
    pub nome: String,
    pub situacao: Situacao,
    /// Por que falhou (pode ter várias linhas).
    pub mensagem: Option<String>,
    /// Código do erro que derrubou o teste (E3040 para afirmações).
    pub codigo: Option<&'static str>,
    /// Onde o erro aconteceu (posição no projeto).
    pub trecho: Option<Span>,
    pub duracao: Duration,
    /// O que o teste escreveu (só no modo coleta com saída capturada).
    pub saida: String,
    /// Onde o teste está escrito (início do corpo), para a IDE ir até ele.
    pub local: Option<Span>,
}

impl ResultadoTeste {
    /// Nome completo: `Grupo > Subgrupo > teste`.
    pub fn nome_completo(&self) -> String {
        let mut partes = self.grupos.clone();
        partes.push(self.nome.clone());
        partes.join(" > ")
    }
}

/// Roda um programa (caminho, entrada) e devolve o que ele escreveu, para
/// `afirmar.saída`. Quem instala é a linha de comando, que sabe compilar.
pub type Executor = Box<dyn Fn(&str, &str) -> Result<String, String>>;

/// Como os testes rodam.
#[derive(Default)]
pub struct Configuracao {
    /// Modo coleta (`gandr testar`): só registra; quem chamou roda depois.
    pub coletar: bool,
    /// Só roda os testes cujo nome completo contém este texto.
    pub filtro: Option<String>,
    /// A saída do programa, para guardar o que cada teste escreveu.
    pub saida: Option<Rc<RefCell<String>>>,
    /// Limite de instruções de cada teste (os ganchos ganham o mesmo limite).
    pub passos_por_teste: Option<u64>,
    /// Executor de `afirmar.saída`.
    pub executor: Option<Executor>,
}

struct Estado {
    cfg: Configuracao,
    /// Grupos sendo declarados (no modo coleta, o primeiro é a raiz).
    pilha: Vec<GrupoDecl>,
    /// Ganchos declarados no topo do arquivo, no modo imediato.
    topo: GrupoDecl,
    resultados: Vec<ResultadoTeste>,
    /// Profundidade de grupos em execução (para recuar a saída do modo imediato).
    recuo: usize,
    /// O monte da máquina dona das funções e dos argumentos guardados.
    dono: Option<u64>,
}

impl Default for Estado {
    fn default() -> Self {
        Estado {
            cfg: Configuracao::default(),
            pilha: Vec::new(),
            topo: GrupoDecl::novo(""),
            resultados: Vec::new(),
            recuo: 0,
            dono: None,
        }
    }
}

thread_local! {
    static ESTADO: RefCell<Estado> = RefCell::new(Estado::default());
}

/// Os testes registrados seguram funções e argumentos do programa: o
/// coletor dos objetos os marca.
/// Os valores do programa que um grupo de testes segura (funções dos
/// testes e dos ganchos, argumentos).
fn valores_do_grupo(g: &GrupoDecl, r: &mut Vec<Valor>) {
    r.extend(
        g.antes_todos
            .iter()
            .chain(&g.depois_todos)
            .chain(&g.antes_cada)
            .chain(&g.depois_cada)
            .cloned(),
    );
    for i in &g.itens {
        match i {
            ItemDecl::Teste(t) => {
                r.push(t.corpo.clone());
                r.extend(t.args.iter().cloned());
            }
            ItemDecl::Grupo(g) => valores_do_grupo(g, r),
        }
    }
}

fn marcar_testes(m: &mut gandr_vm::monte::Marcador) {
    let mut vs = Vec::new();
    let ok = ESTADO
        .try_with(|e| match e.try_borrow() {
            // os valores são de outra máquina: quem coleta é só a dona
            Ok(e) if e.dono != Some(m.monte()) => true,
            Ok(e) => {
                valores_do_grupo(&e.topo, &mut vs);
                for g in &e.pilha {
                    valores_do_grupo(g, &mut vs);
                }
                true
            }
            Err(_) => false,
        })
        .unwrap_or(true);
    if !ok {
        m.falhou = true;
    }
    for v in &vs {
        m.valor(v);
    }
}

fn com_estado<R>(f: impl FnOnce(&mut Estado) -> R) -> R {
    ESTADO.with(|e| f(&mut e.borrow_mut()))
}

/// Recomeça do zero com a configuração dada (chame antes de rodar cada arquivo).
pub fn configurar(cfg: Configuracao) {
    gandr_vm::monte::registrar_raizes(marcar_testes);
    gandr_vm::monte::ao_fim_do_monte(largar_testes);
    com_estado(|e| {
        *e = Estado::default();
        e.dono = gandr_vm::monte::monte_atual();
        if cfg.coletar {
            e.pilha.push(GrupoDecl::novo(""));
        }
        e.cfg = cfg;
    });
}

/// Volta ao modo imediato, sem testes nem resultados.
pub fn reiniciar() {
    configurar(Configuracao::default());
}

/// Chamada a cada máquina virtual nova: um programa que usa o módulo testes
/// começa sem os resultados de outro que rodou antes na mesma linha de
/// execução. No modo coleta (`gandr testar`, corretor) quem configurou manda.
pub fn nova_execucao(monte: u64) {
    gandr_vm::monte::registrar_raizes(marcar_testes);
    gandr_vm::monte::ao_fim_do_monte(largar_testes);
    if !com_estado(|e| e.cfg.coletar) {
        reiniciar();
    }
    com_estado(|e| e.dono = Some(monte));
}

/// A máquina dona dos testes acabou: as funções e os argumentos deles
/// deixam de existir (os resultados ficam).
fn largar_testes(monte: u64) {
    let _ = ESTADO.try_with(|e| {
        if let Ok(mut e) = e.try_borrow_mut() {
            if e.dono == Some(monte) {
                e.dono = None;
                largar_grupo(&mut e.topo);
                for g in &mut e.pilha {
                    largar_grupo(g);
                }
            }
        }
    });
}

fn largar_grupo(g: &mut GrupoDecl) {
    g.itens.clear();
    g.antes_todos.clear();
    g.depois_todos.clear();
    g.antes_cada.clear();
    g.depois_cada.clear();
}

/// Registra um teste na raiz (usado para as funções marcadas com `@teste`).
pub fn registrar(nome: &str, corpo: Valor) {
    registrar_com_limite(nome, corpo, None);
}

/// Como `registrar`, com o limite de tempo de `@limiteTempo`.
pub fn registrar_com_limite(nome: &str, corpo: Valor, limite: Option<Duration>) {
    com_estado(|e| {
        if let Some(g) = e.pilha.first_mut() {
            g.itens.push(ItemDecl::Teste(TesteDecl {
                nome: nome.to_string(),
                corpo,
                args: Vec::new(),
                modo: Modo::Normal,
                falha: None,
                limite,
            }));
        }
    });
}

/// Modo coleta: roda tudo o que foi registrado (depois de o programa terminar).
pub fn executar_coletados(vm: &mut Vm) {
    let raiz = com_estado(|e| {
        let r = e.pilha.drain(..).next();
        e.pilha.clear();
        r
    });
    if let Some(raiz) = raiz {
        // o grupo saiu do estado: os testes que ainda vão rodar seguram
        // funções e argumentos que o coletor dos objetos precisa ver
        let mut vs = Vec::new();
        valores_do_grupo(&raiz, &mut vs);
        let _segura = gandr_vm::monte::Segura::novo(vs);
        let foco = tem_apenas_grupo(&raiz);
        let mut ctx = Execucao {
            caminho: Vec::new(),
            cada: Vec::new(),
            foco,
        };
        executar_grupo(vm, raiz, &mut ctx, false, true);
    }
}

/// Os resultados acumulados (e os esquece).
pub fn resultados() -> Vec<ResultadoTeste> {
    com_estado(|e| std::mem::take(&mut e.resultados))
}

/// `3 testes, 2 passaram, 1 falhou, 1 pulado`.
pub fn texto_resumo(r: &[ResultadoTeste]) -> String {
    let total = r.len();
    let passaram = r.iter().filter(|t| t.situacao == Situacao::Passou).count();
    let falharam = r.iter().filter(|t| t.situacao == Situacao::Falhou).count();
    let pulados = r.iter().filter(|t| t.situacao == Situacao::Pulado).count();
    let mut s = format!(
        "{total} {}, {passaram} {}",
        if total == 1 { "teste" } else { "testes" },
        if passaram == 1 { "passou" } else { "passaram" }
    );
    if falharam > 0 {
        s.push_str(&format!(
            ", {falharam} {}",
            if falharam == 1 { "falhou" } else { "falharam" }
        ));
    }
    if pulados > 0 {
        s.push_str(&format!(
            ", {pulados} {}",
            if pulados == 1 { "pulado" } else { "pulados" }
        ));
    }
    s
}

// ----- comparação de saídas (afirmar.saída e o corretor) ---------------------------

/// Resultado da comparação entre a saída de um programa e a esperada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Comparacao {
    /// Exatamente igual.
    Exata,
    /// Igual depois de ignorar espaços no fim das linhas e a quebra de linha final.
    Tolerada,
    /// Diferente: linha (a partir de 1), o que se esperava e o que veio nela.
    Diferente {
        linha: usize,
        esperado: Option<String>,
        obtido: Option<String>,
    },
}

fn linhas_normalizadas(t: &str) -> Vec<&str> {
    let t = t.strip_suffix('\n').unwrap_or(t);
    let t = t.strip_suffix('\r').unwrap_or(t);
    if t.is_empty() {
        return Vec::new();
    }
    t.split('\n')
        .map(|l| l.trim_end_matches([' ', '\t', '\r']))
        .collect()
}

/// Compara a saída obtida com a esperada. A comparação exata vem primeiro; se
/// falhar, espaços e tabulações no fim de cada linha e uma quebra de linha no
/// fim do texto são ignorados (só isso: espaços no meio e linhas em branco a
/// mais no meio contam).
pub fn comparar_saidas(obtida: &str, esperada: &str) -> Comparacao {
    if obtida == esperada {
        return Comparacao::Exata;
    }
    let (a, b) = (linhas_normalizadas(obtida), linhas_normalizadas(esperada));
    if a == b {
        return Comparacao::Tolerada;
    }
    let n = a.len().max(b.len());
    for i in 0..n {
        if a.get(i) != b.get(i) {
            return Comparacao::Diferente {
                linha: i + 1,
                esperado: b.get(i).map(|s| s.to_string()),
                obtido: a.get(i).map(|s| s.to_string()),
            };
        }
    }
    Comparacao::Tolerada
}

/// Descrição da diferença, para mensagens: `na linha 2: esperava "5", veio "6"`.
pub fn descrever_diferenca(c: &Comparacao) -> String {
    match c {
        Comparacao::Diferente {
            linha,
            esperado,
            obtido,
        } => match (esperado, obtido) {
            (Some(e), Some(o)) => format!("na linha {linha}: esperava {e:?}, veio {o:?}"),
            (Some(e), None) => {
                format!("a saída acabou antes da linha {linha} (esperava {e:?})")
            }
            (None, Some(o)) => format!("linha {linha} a mais na saída: {o:?}"),
            (None, None) => String::new(),
        },
        _ => String::new(),
    }
}

// ----- execução -------------------------------------------------------------------

struct Execucao {
    caminho: Vec<String>,
    /// Ganchos antesDeCada e depoisDeCada de cada grupo aberto, do mais externo ao mais interno.
    cada: Vec<(Vec<Valor>, Vec<Valor>)>,
    /// Existe algum `teste.apenas` na árvore.
    foco: bool,
}

fn tem_apenas_grupo(g: &GrupoDecl) -> bool {
    g.itens.iter().any(|i| match i {
        ItemDecl::Teste(t) => t.modo == Modo::Apenas,
        ItemDecl::Grupo(g) => tem_apenas_grupo(g),
    })
}

#[derive(PartialEq, Eq)]
enum Decisao {
    Rodar,
    Pular,
    Omitir,
}

fn chave_filtro(t: &str) -> String {
    sem_acentos(t).to_lowercase()
}

/// O filtro tem uma ou mais linhas, e o teste roda se alguma aceitar o nome
/// completo: uma linha que começa com `=` exige o nome inteiro (é assim que a
/// IDE repete só os testes que falharam); as outras bastam estar contidas.
fn filtro_aceita(filtro: &str, nome: &str) -> bool {
    let nome = chave_filtro(nome);
    filtro
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .any(|l| match l.strip_prefix('=') {
            Some(exato) => chave_filtro(exato.trim()) == nome,
            None => nome.contains(&chave_filtro(l)),
        })
}

fn decidir(t: &TesteDecl, ctx: &Execucao) -> Decisao {
    let filtro = com_estado(|e| e.cfg.filtro.clone());
    if let Some(f) = filtro {
        let mut partes = ctx.caminho.clone();
        partes.push(t.nome.clone());
        if !filtro_aceita(&f, &partes.join(" > ")) {
            return Decisao::Omitir;
        }
    }
    if t.modo == Modo::Pular || (ctx.foco && t.modo != Modo::Apenas) {
        Decisao::Pular
    } else {
        Decisao::Rodar
    }
}

/// O grupo tem algum teste que vai rodar (ou aparecer como pulado)?
fn grupo_visivel(g: &GrupoDecl, ctx: &mut Execucao, so_rodar: bool) -> bool {
    ctx.caminho.push(g.nome.clone());
    let r = g.itens.iter().any(|i| match i {
        ItemDecl::Teste(t) => match decidir(t, ctx) {
            Decisao::Rodar => true,
            Decisao::Pular => !so_rodar,
            Decisao::Omitir => false,
        },
        ItemDecl::Grupo(s) => grupo_visivel(s, ctx, so_rodar),
    });
    ctx.caminho.pop();
    r
}

fn imediato() -> bool {
    com_estado(|e| !e.cfg.coletar)
}

fn escrever_linha(vm: &mut Vm, texto: &str) {
    let recuo = com_estado(|e| e.recuo);
    let mut s = String::new();
    for linha in texto.lines() {
        s.push_str(&"  ".repeat(recuo));
        s.push_str(linha);
        s.push('\n');
    }
    vm.escrever(&s);
}

/// `10000000` como `10.000.000`.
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

fn mensagem_do_erro(e: &ErroExec) -> String {
    match e.codigo {
        "E3040" | "E3074" => e.mensagem.clone(),
        "E3021" => match com_estado(|e| e.cfg.passos_por_teste) {
            Some(n) => format!(
                "o teste passou do limite de {} passos e foi interrompido (laço infinito?)",
                milhares(n)
            ),
            None => format!("o teste passou do limite de passos ({})", e.mensagem),
        },
        "E0000" => "o teste chamou sistema.sair".to_string(),
        c => format!("erro inesperado {c}: {}", e.mensagem),
    }
}

/// Executa um grupo inteiro: antesDeTodos, os itens e depoisDeTodos.
/// `raiz` é o grupo sem nome do modo coleta (ou o grupo que roda no topo).
fn executar_grupo(vm: &mut Vm, g: GrupoDecl, ctx: &mut Execucao, mostrar_nome: bool, raiz: bool) {
    let caminho_antes = ctx.caminho.len();
    let (visivel, vai_rodar) = if raiz {
        // a raiz não tem nome: decide pelos itens
        let ver = |ctx: &mut Execucao, so_rodar: bool| {
            g.itens.iter().any(|i| match i {
                ItemDecl::Teste(t) => match decidir(t, ctx) {
                    Decisao::Rodar => true,
                    Decisao::Pular => !so_rodar,
                    Decisao::Omitir => false,
                },
                ItemDecl::Grupo(s) => grupo_visivel(s, ctx, so_rodar),
            })
        };
        (ver(ctx, false), ver(ctx, true))
    } else {
        (grupo_visivel(&g, ctx, false), grupo_visivel(&g, ctx, true))
    };
    if !visivel {
        return;
    }
    if !raiz {
        ctx.caminho.push(g.nome.clone());
    }
    if mostrar_nome && imediato() {
        escrever_linha(vm, &g.nome);
        com_estado(|e| e.recuo += 1);
    }
    let mut falha_antes: Option<String> = None;
    if vai_rodar {
        for h in &g.antes_todos {
            preparar_limite(vm);
            if let Err(e) = vm.chamar(h, &[]) {
                falha_antes = Some(format!(
                    "o gancho antesDeTodos falhou: {}",
                    mensagem_do_erro(&e)
                ));
                break;
            }
        }
    }
    ctx.cada.push((g.antes_cada.clone(), g.depois_cada.clone()));
    for item in g.itens {
        match item {
            ItemDecl::Teste(t) => {
                let d = decidir(&t, ctx);
                if d == Decisao::Omitir {
                    continue;
                }
                let r = if d == Decisao::Pular {
                    pulado(&t.nome, &ctx.caminho)
                } else if let Some(m) = &falha_antes {
                    ResultadoTeste {
                        local: None,
                        grupos: ctx.caminho.clone(),
                        nome: t.nome.clone(),
                        situacao: Situacao::Falhou,
                        mensagem: Some(m.clone()),
                        codigo: None,
                        trecho: None,
                        duracao: Duration::ZERO,
                        saida: String::new(),
                    }
                } else {
                    rodar_teste(vm, &t, ctx)
                };
                anotar(vm, com_local(r, &t));
            }
            ItemDecl::Grupo(s) => executar_grupo(vm, s, ctx, true, false),
        }
    }
    ctx.cada.pop();
    if vai_rodar {
        for h in &g.depois_todos {
            preparar_limite(vm);
            if let Err(e) = vm.chamar(h, &[]) {
                let r = ResultadoTeste {
                    local: None,
                    grupos: ctx.caminho.clone(),
                    nome: "depoisDeTodos".to_string(),
                    situacao: Situacao::Falhou,
                    mensagem: Some(format!(
                        "o gancho depoisDeTodos falhou: {}",
                        mensagem_do_erro(&e)
                    )),
                    codigo: Some(e.codigo),
                    trecho: e.span,
                    duracao: Duration::ZERO,
                    saida: String::new(),
                };
                anotar(vm, r);
                break;
            }
        }
    }
    if mostrar_nome && imediato() {
        com_estado(|e| e.recuo = e.recuo.saturating_sub(1));
    }
    ctx.caminho.truncate(caminho_antes);
}

fn pulado(nome: &str, caminho: &[String]) -> ResultadoTeste {
    ResultadoTeste {
        local: None,
        grupos: caminho.to_vec(),
        nome: nome.to_string(),
        situacao: Situacao::Pulado,
        mensagem: None,
        codigo: None,
        trecho: None,
        duracao: Duration::ZERO,
        saida: String::new(),
    }
}

/// A linha onde o teste é declarado: sobe do início do corpo até três linhas
/// procurando o nome do teste (sem os argumentos de `teste.cada`).
pub fn linha_da_declaracao(texto: &str, linha_corpo: usize, nome: &str) -> usize {
    let linhas: Vec<&str> = texto.lines().collect();
    let curto = nome.rsplit_once(" (").map_or(nome, |(a, _)| a);
    for l in (linha_corpo.saturating_sub(3).max(1)..=linha_corpo).rev() {
        if let Some(t) = linhas.get(l - 1) {
            if t.contains(nome) || (!curto.is_empty() && t.contains(curto)) {
                return l;
            }
        }
    }
    linha_corpo
}

/// Põe no resultado onde o teste está escrito: a primeira linha do corpo.
fn com_local(mut r: ResultadoTeste, t: &TesteDecl) -> ResultadoTeste {
    if let Valor::Funcao(c) = &t.corpo {
        r.local = c.proto.marcas.iter().flatten().next().copied();
    }
    r
}

/// Guarda o resultado e, no modo imediato, escreve a linha dele.
fn anotar(vm: &mut Vm, r: ResultadoTeste) {
    if imediato() {
        let linha = match r.situacao {
            Situacao::Passou => format!("✓ {}", r.nome),
            Situacao::Pulado => format!("○ {} (pulado)", r.nome),
            Situacao::Falhou => {
                let mut s = format!("✗ {}", r.nome);
                if let Some(m) = &r.mensagem {
                    for l in m.lines() {
                        s.push_str("\n    ");
                        s.push_str(l);
                    }
                }
                s
            }
        };
        escrever_linha(vm, &linha);
    }
    com_estado(|e| e.resultados.push(r));
}

/// Dá ao próximo teste (ou gancho) o seu limite de passos.
fn preparar_limite(vm: &mut Vm) {
    if let Some(n) = com_estado(|e| e.cfg.passos_por_teste) {
        vm.limite_passos = Some(vm.passos.saturating_add(n));
    }
}

fn tamanho_saida() -> Option<usize> {
    com_estado(|e| e.cfg.saida.as_ref().map(|s| s.borrow().len()))
}

fn saida_desde(inicio: Option<usize>) -> String {
    match inicio {
        None => String::new(),
        Some(i) => com_estado(|e| {
            e.cfg
                .saida
                .as_ref()
                .map(|s| s.borrow().get(i..).unwrap_or("").to_string())
                .unwrap_or_default()
        }),
    }
}

fn rodar_teste(vm: &mut Vm, t: &TesteDecl, ctx: &Execucao) -> ResultadoTeste {
    if let Some(m) = &t.falha {
        return ResultadoTeste {
            local: None,
            grupos: ctx.caminho.clone(),
            nome: t.nome.clone(),
            situacao: Situacao::Falhou,
            mensagem: Some(m.clone()),
            codigo: None,
            trecho: None,
            duracao: Duration::ZERO,
            saida: String::new(),
        };
    }
    let inicio_saida = tamanho_saida();
    let inicio = Instant::now();
    let limite_antes = vm.limite_passos;
    let mut erro: Option<ErroExec> = None;
    preparar_limite(vm);
    'antes: for (antes, _) in &ctx.cada {
        for h in antes {
            if let Err(e) = vm.chamar(h, &[]) {
                let mut e = e;
                e.mensagem = format!("o gancho antesDeCada falhou: {}", mensagem_do_erro(&e));
                e.codigo = "E3040";
                erro = Some(e);
                break 'antes;
            }
        }
    }
    if erro.is_none() {
        let inicio_corpo = Instant::now();
        if let Err(e) = vm.chamar(&t.corpo, &t.args) {
            erro = Some(e);
        }
        if erro.is_none() {
            erro = passou_do_limite(t.limite, inicio_corpo.elapsed());
        }
    }
    preparar_limite(vm);
    for (_, depois) in ctx.cada.iter().rev() {
        for h in depois {
            if let Err(e) = vm.chamar(h, &[]) {
                if erro.is_none() {
                    let mut e = e;
                    e.mensagem = format!("o gancho depoisDeCada falhou: {}", mensagem_do_erro(&e));
                    e.codigo = "E3040";
                    erro = Some(e);
                }
            }
        }
    }
    if com_estado(|e| e.cfg.passos_por_teste.is_some()) {
        vm.limite_passos = limite_antes;
    }
    let duracao = inicio.elapsed();
    let saida = saida_desde(inicio_saida);
    match erro {
        None => ResultadoTeste {
            local: None,
            grupos: ctx.caminho.clone(),
            nome: t.nome.clone(),
            situacao: Situacao::Passou,
            mensagem: None,
            codigo: None,
            trecho: None,
            duracao,
            saida,
        },
        Some(e) => ResultadoTeste {
            local: None,
            grupos: ctx.caminho.clone(),
            nome: t.nome.clone(),
            situacao: Situacao::Falhou,
            mensagem: Some(mensagem_do_erro(&e)),
            codigo: Some(e.codigo),
            trecho: e.span,
            duracao,
            saida,
        },
    }
}

/// `@limiteTempo`: o corpo levou mais do que o limite?
fn passou_do_limite(limite: Option<Duration>, tempo: Duration) -> Option<ErroExec> {
    let limite = limite?;
    if tempo <= limite {
        return None;
    }
    let mut e = ErroExec::new_tipo(format!(
        "o teste levou {}, mais que o limite de {}",
        segundos(tempo),
        segundos(limite)
    ));
    e.codigo = "E3074";
    Some(e)
}

/// Duração para a mensagem: `75 ms` abaixo de um segundo, `2,5 s` acima.
fn segundos(d: Duration) -> String {
    if d < Duration::from_secs(1) {
        return format!("{} ms", d.as_millis().max(1));
    }
    let s = format!("{:.2}", d.as_secs_f64());
    let s = s.trim_end_matches('0').trim_end_matches('.');
    format!("{} s", s.replace('.', ","))
}

// ----- declarações ----------------------------------------------------------------

fn nome_arg(a: &[Valor], i: usize) -> Resultado<String> {
    match a.get(i) {
        Some(Valor::Texto(t)) => Ok(t.to_string()),
        Some(v) => Err(ErroExec::new_tipo(format!(
            "o nome do teste precisa ser um texto, mas recebeu {}",
            v.nome_tipo()
        ))),
        None => Err(ErroExec::new_tipo("faltou o nome do teste")),
    }
}

fn funcao_arg(a: &[Valor], i: usize, o_que: &str) -> Resultado<Valor> {
    match a.get(i) {
        Some(v @ (Valor::Funcao(_) | Valor::Nativa(_) | Valor::Memo(_))) => Ok(v.clone()),
        Some(v) => Err(ErroExec::new_tipo(format!(
            "{o_que} precisa ser uma função, mas recebeu {}",
            v.nome_tipo()
        ))),
        None => Err(ErroExec::new_tipo(format!("faltou {o_que}"))),
    }
}

/// Declara (ou, no topo do modo imediato, roda) um teste.
fn declarar_teste(vm: &mut Vm, t: TesteDecl) -> Resultado<Valor> {
    let guardado = com_estado(|e| match e.pilha.last_mut() {
        Some(g) => {
            g.itens.push(ItemDecl::Teste(t));
            None
        }
        None => Some(t),
    });
    if let Some(t) = guardado {
        // topo do arquivo, modo imediato: roda agora
        let (antes, depois) =
            com_estado(|e| (e.topo.antes_cada.clone(), e.topo.depois_cada.clone()));
        let ctx = Execucao {
            caminho: Vec::new(),
            cada: vec![(antes, depois)],
            foco: false,
        };
        let r = match decidir(&t, &ctx) {
            Decisao::Omitir => return Ok(Valor::Nulo),
            Decisao::Pular => pulado(&t.nome, &[]),
            Decisao::Rodar => rodar_teste(vm, &t, &ctx),
        };
        anotar(vm, com_local(r, &t));
    }
    Ok(Valor::Nulo)
}

fn teste_simples(vm: &mut Vm, a: &[Valor], modo: Modo) -> Resultado<Valor> {
    let nome = nome_arg(a, 0)?;
    let corpo = funcao_arg(a, 1, "o corpo do teste")?;
    declarar_teste(
        vm,
        TesteDecl {
            nome,
            corpo,
            args: Vec::new(),
            modo,
            falha: None,
            limite: None,
        },
    )
}

fn teste_parametrizado(vm: &mut Vm, a: &[Valor]) -> Resultado<Valor> {
    let nome = nome_arg(a, 0)?;
    let casos = match a.get(1) {
        Some(Valor::Vetor(v)) => v.borrow().to_vec(),
        Some(Valor::Tupla(t)) => t.to_vec(),
        Some(v) => {
            return Err(ErroExec::new_tipo(format!(
                "os casos de teste.parametrizado precisam estar num vetor, mas recebeu {}",
                v.nome_tipo()
            )))
        }
        None => return Err(ErroExec::new_tipo("faltaram os casos do teste")),
    };
    let corpo = funcao_arg(a, 2, "o corpo do teste")?;
    for caso in casos {
        let texto_caso = vm.exibir_modo(&caso, true)?;
        let (rotulo, args) = match &caso {
            Valor::Tupla(t) => (format!("{nome} {texto_caso}"), t.to_vec()),
            v => (format!("{nome} ({texto_caso})"), vec![v.clone()]),
        };
        declarar_teste(
            vm,
            TesteDecl {
                nome: rotulo,
                corpo: corpo.clone(),
                args,
                modo: Modo::Normal,
                falha: None,
                limite: None,
            },
        )?;
    }
    Ok(Valor::Nulo)
}

fn grupo(vm: &mut Vm, a: &[Valor]) -> Resultado<Valor> {
    let nome = nome_arg(a, 0)?;
    let corpo = funcao_arg(a, 1, "o corpo do grupo")?;
    com_estado(|e| e.pilha.push(GrupoDecl::novo(&nome)));
    let r = vm.chamar(&corpo, &[]);
    let mut g = com_estado(|e| e.pilha.pop()).unwrap_or_else(|| GrupoDecl::novo(&nome));
    if let Err(e) = r {
        if gandr_vm::erro_de_limite(e.codigo) {
            return Err(e);
        }
        // o erro ao montar o grupo vira um teste falho, e o resto continua
        g.itens.push(ItemDecl::Teste(TesteDecl {
            nome: "(ao montar o grupo)".to_string(),
            corpo: Valor::Nulo,
            args: Vec::new(),
            modo: Modo::Normal,
            falha: Some(mensagem_do_erro(&e)),
            limite: None,
        }));
    }
    let raiz = com_estado(|e| {
        if let Some(p) = e.pilha.last_mut() {
            p.itens.push(ItemDecl::Grupo(g));
            None
        } else {
            Some(g)
        }
    });
    if let Some(g) = raiz {
        let mut vs = Vec::new();
        valores_do_grupo(&g, &mut vs);
        let _segura = gandr_vm::monte::Segura::novo(vs);
        // topo do arquivo no modo imediato: roda o grupo agora
        let (antes, depois) =
            com_estado(|e| (e.topo.antes_cada.clone(), e.topo.depois_cada.clone()));
        let foco = tem_apenas_grupo(&g);
        let mut ctx = Execucao {
            caminho: Vec::new(),
            cada: vec![(antes, depois)],
            foco,
        };
        executar_grupo(vm, g, &mut ctx, true, false);
    }
    Ok(Valor::Nulo)
}

#[derive(Clone, Copy)]
enum Gancho {
    AntesTodos,
    DepoisTodos,
    AntesCada,
    DepoisCada,
}

fn gancho(vm: &mut Vm, a: &[Valor], qual: Gancho) -> Resultado<Valor> {
    let f = funcao_arg(a, 0, "o gancho")?;
    let rodar_agora = com_estado(|e| {
        let alvo = match e.pilha.last_mut() {
            Some(g) => g,
            None => {
                if matches!(qual, Gancho::AntesTodos) {
                    return true;
                }
                &mut e.topo
            }
        };
        match qual {
            Gancho::AntesTodos => alvo.antes_todos.push(f.clone()),
            Gancho::DepoisTodos => alvo.depois_todos.push(f.clone()),
            Gancho::AntesCada => alvo.antes_cada.push(f.clone()),
            Gancho::DepoisCada => alvo.depois_cada.push(f.clone()),
        }
        false
    });
    if rodar_agora {
        vm.chamar(&f, &[])?;
    }
    Ok(Valor::Nulo)
}

fn resumo(vm: &mut Vm) -> Resultado<Valor> {
    if !imediato() {
        return Ok(Valor::Inteiro(0));
    }
    let depois = com_estado(|e| std::mem::take(&mut e.topo.depois_todos));
    for h in depois {
        vm.chamar(&h, &[])?;
    }
    let (texto, falhas) = com_estado(|e| {
        let f = e
            .resultados
            .iter()
            .filter(|t| t.situacao == Situacao::Falhou)
            .count();
        (texto_resumo(&e.resultados), f)
    });
    vm.escrever(&format!("{texto}\n"));
    Ok(Valor::Inteiro(falhas as i64))
}

// ----- afirmações -----------------------------------------------------------------

fn mensagem_arg(a: &[Valor], i: usize) -> Option<String> {
    match a.get(i) {
        Some(Valor::Texto(t)) => Some(t.to_string()),
        _ => None,
    }
}

/// O erro de uma afirmação que falhou (com a mensagem personalizada antes, se houver).
fn falha(detalhe: String, mensagem: Option<String>) -> ErroExec {
    let texto = match mensagem {
        Some(m) if detalhe.is_empty() => m,
        Some(m) => format!("{m}\n{detalhe}"),
        None => detalhe,
    };
    ErroExec::novo("E3040", texto)
}

fn mostrar(vm: &mut Vm, v: &Valor) -> String {
    vm.exibir_modo(v, true).unwrap_or_else(|_| vm.exibir(v))
}

fn arg_ou_nulo(a: &[Valor], i: usize) -> Valor {
    match a.get(i) {
        None | Some(Valor::Ausente) => Valor::Nulo,
        Some(v) => v.clone(),
    }
}

/// Procura a primeira diferença entre `obtido` e `esperado`. Devolve o
/// caminho até ela ("na posição 2") e a descrição ("esperava 5, veio 3").
fn diferenca(
    vm: &mut Vm,
    obtido: &Valor,
    esperado: &Valor,
    caminho: &mut Vec<String>,
) -> Resultado<Option<String>> {
    match (obtido, esperado) {
        (Valor::Vetor(_) | Valor::Tupla(_), Valor::Vetor(_) | Valor::Tupla(_))
            if std::mem::discriminant(obtido) == std::mem::discriminant(esperado) =>
        {
            let a = itens(obtido);
            let b = itens(esperado);
            for (i, (x, y)) in a.iter().zip(b.iter()).enumerate() {
                caminho.push(format!("na posição {i}"));
                if let Some(d) = diferenca(vm, x, y, caminho)? {
                    return Ok(Some(d));
                }
                caminho.pop();
            }
            if a.len() != b.len() {
                let d = if a.len() > b.len() {
                    let extra = mostrar(vm, &a[b.len()]);
                    format!(
                        "esperava {} {}, veio {} (a mais na posição {}: {extra})",
                        b.len(),
                        if b.len() == 1 {
                            "elemento"
                        } else {
                            "elementos"
                        },
                        a.len(),
                        b.len()
                    )
                } else {
                    let falta = mostrar(vm, &b[a.len()]);
                    format!(
                        "esperava {} {}, veio {} (faltou a posição {}: {falta})",
                        b.len(),
                        if b.len() == 1 {
                            "elemento"
                        } else {
                            "elementos"
                        },
                        a.len(),
                        a.len()
                    )
                };
                return Ok(Some(d));
            }
            Ok(None)
        }
        (Valor::Dicionario(x), Valor::Dicionario(y)) => {
            let (ex, ey) = (x.borrow().entradas.clone(), y.borrow().entradas.clone());
            for (k, vy) in &ey {
                let achado = Chave::de(k).and_then(|c| x.borrow().obter(&c).cloned());
                let nome = mostrar(vm, k);
                match achado {
                    None => return Ok(Some(format!("faltou a chave {nome}"))),
                    Some(vx) => {
                        caminho.push(format!("na chave {nome}"));
                        if let Some(d) = diferenca(vm, &vx, vy, caminho)? {
                            return Ok(Some(d));
                        }
                        caminho.pop();
                    }
                }
            }
            for (k, _) in &ex {
                let existe = Chave::de(k).is_some_and(|c| y.borrow().contem(&c));
                if !existe {
                    let nome = mostrar(vm, k);
                    return Ok(Some(format!("a chave {nome} não era esperada")));
                }
            }
            Ok(None)
        }
        (Valor::Conjunto(x), Valor::Conjunto(y)) => {
            let (ex, ey) = (x.borrow().entradas.clone(), y.borrow().entradas.clone());
            for (k, _) in &ey {
                if !Chave::de(k).is_some_and(|c| x.borrow().contem(&c)) {
                    let nome = mostrar(vm, k);
                    return Ok(Some(format!("faltou o elemento {nome}")));
                }
            }
            for (k, _) in &ex {
                if !Chave::de(k).is_some_and(|c| y.borrow().contem(&c)) {
                    let nome = mostrar(vm, k);
                    return Ok(Some(format!("o elemento {nome} não era esperado")));
                }
            }
            Ok(None)
        }
        (Valor::Objeto(a), Valor::Objeto(b))
            if !gandr_vm::monte::Gc::ptr_eq(a, b)
                && !a.classe.metodos.contains_key("operador ==") =>
        {
            if !Rc::ptr_eq(&a.classe, &b.classe) {
                return Ok(Some(format!(
                    "esperava um objeto {}, veio um objeto {}",
                    b.classe.nome, a.classe.nome
                )));
            }
            if a.variante != b.variante {
                let (x, y) = (mostrar(vm, esperado), mostrar(vm, obtido));
                return Ok(Some(format!("esperava {x}, veio {y}")));
            }
            let nomes = a.nomes_campos();
            let (ca, cb) = (a.campos.borrow().clone(), b.campos.borrow().clone());
            for ((n, x), y) in nomes.iter().zip(ca.iter()).zip(cb.iter()) {
                caminho.push(format!("no campo `{n}`"));
                if let Some(d) = diferenca(vm, x, y, caminho)? {
                    return Ok(Some(d));
                }
                caminho.pop();
            }
            Ok(None)
        }
        (Valor::Texto(a), Valor::Texto(b)) if a != b && (a.contains('\n') || b.contains('\n')) => {
            let la: Vec<&str> = a.split('\n').collect();
            let lb: Vec<&str> = b.split('\n').collect();
            for i in 0..la.len().max(lb.len()) {
                if la.get(i) != lb.get(i) {
                    caminho.push(format!("na linha {} do texto", i + 1));
                    let e = lb
                        .get(i)
                        .map(|s| format!("{s:?}"))
                        .unwrap_or("o fim do texto".into());
                    let o = la
                        .get(i)
                        .map(|s| format!("{s:?}"))
                        .unwrap_or("o fim do texto".into());
                    return Ok(Some(format!("esperava {e}, veio {o}")));
                }
            }
            Ok(None)
        }
        _ => {
            if vm.igual_valores(obtido, esperado)? {
                Ok(None)
            } else {
                let (x, y) = (mostrar(vm, esperado), mostrar(vm, obtido));
                Ok(Some(format!("esperava {x}, veio {y}")))
            }
        }
    }
}

fn itens(v: &Valor) -> Vec<Valor> {
    match v {
        Valor::Vetor(x) => x.borrow().to_vec(),
        Valor::Tupla(t) => t.to_vec(),
        _ => Vec::new(),
    }
}

fn eh_colecao(v: &Valor) -> bool {
    matches!(
        v,
        Valor::Vetor(_)
            | Valor::Tupla(_)
            | Valor::Dicionario(_)
            | Valor::Conjunto(_)
            | Valor::Objeto(_)
    )
}

fn afirmar_igual(vm: &mut Vm, a: &[Valor]) -> Resultado<Valor> {
    let (obtido, esperado) = (arg_ou_nulo(a, 0), arg_ou_nulo(a, 1));
    let mut caminho = Vec::new();
    if let Some(d) = diferenca(vm, &obtido, &esperado, &mut caminho)? {
        let mut texto = if caminho.is_empty() {
            d
        } else {
            format!("{}: {d}", caminho.join(", "))
        };
        if !caminho.is_empty() || (eh_colecao(&obtido) && eh_colecao(&esperado)) {
            let (x, y) = (mostrar(vm, &esperado), mostrar(vm, &obtido));
            // `<Ponto #2>` não ajuda: o caminho já diz o campo diferente
            let generico = |t: &str| t.starts_with('<') && t.ends_with('>') && t.contains(" #");
            if !generico(&x) && !generico(&y) {
                texto.push_str(&format!("\n  esperado: {x}\n  obtido:   {y}"));
            }
        }
        return Err(falha(texto, mensagem_arg(a, 2)));
    }
    Ok(Valor::Nulo)
}

fn afirmar_diferente(vm: &mut Vm, a: &[Valor]) -> Resultado<Valor> {
    let (obtido, esperado) = (arg_ou_nulo(a, 0), arg_ou_nulo(a, 1));
    let mut caminho = Vec::new();
    if diferenca(vm, &obtido, &esperado, &mut caminho)?.is_none() {
        let x = mostrar(vm, &obtido);
        return Err(falha(
            format!("esperava valores diferentes, mas os dois são {x}"),
            mensagem_arg(a, 2),
        ));
    }
    Ok(Valor::Nulo)
}

fn afirmar_logico(vm: &mut Vm, a: &[Valor], quer: bool) -> Resultado<Valor> {
    let v = arg_ou_nulo(a, 0);
    if !matches!(v, Valor::Logico(b) if b == quer) {
        let x = mostrar(vm, &v);
        let q = if quer { "verdadeiro" } else { "falso" };
        return Err(falha(format!("esperava {q}, veio {x}"), mensagem_arg(a, 1)));
    }
    Ok(Valor::Nulo)
}

fn afirmar_nulo(vm: &mut Vm, a: &[Valor], quer_nulo: bool) -> Resultado<Valor> {
    let v = arg_ou_nulo(a, 0);
    let eh = matches!(v, Valor::Nulo);
    if eh != quer_nulo {
        let detalhe = if quer_nulo {
            let x = mostrar(vm, &v);
            format!("esperava nulo, veio {x}")
        } else {
            "esperava um valor, veio nulo".to_string()
        };
        return Err(falha(detalhe, mensagem_arg(a, 1)));
    }
    Ok(Valor::Nulo)
}

fn afirmar_aproximado(vm: &mut Vm, a: &[Valor]) -> Resultado<Valor> {
    let numero = |i: usize| -> Resultado<f64> {
        a.get(i).and_then(Valor::como_real).ok_or_else(|| {
            ErroExec::new_tipo(format!(
                "afirmar.aproximado compara números, mas recebeu {}",
                a.get(i).map(|v| v.nome_tipo()).unwrap_or("nada")
            ))
        })
    };
    let (x, y) = (numero(0)?, numero(1)?);
    let tol = match a.get(2) {
        Some(v) if v.como_real().is_some() => v.como_real().unwrap().abs(),
        _ => 1e-6,
    };
    let ok = (x - y).abs() <= tol || (x.is_infinite() && x == y);
    if !ok {
        let (sx, sy) = (mostrar(vm, &a[0]), mostrar(vm, &a[1]));
        let st = gandr_vm::exibir_real(tol);
        // sem o ruído do ponto flutuante (0.009999999999999787 vira 0.01)
        let sd = gandr_vm::exibir_real(((x - y).abs() * 1e12).round() / 1e12);
        return Err(falha(
            format!("esperava {sy} (com tolerância {st}), veio {sx} (diferença de {sd})"),
            mensagem_arg(a, 3),
        ));
    }
    Ok(Valor::Nulo)
}

fn afirmar_contem(vm: &mut Vm, a: &[Valor]) -> Resultado<Valor> {
    let (col, item) = (arg_ou_nulo(a, 0), arg_ou_nulo(a, 1));
    let contem = match &col {
        Valor::Texto(t) => match &item {
            Valor::Texto(p) => t.contains(&**p),
            Valor::Caractere(c) => t.contains(*c),
            v => {
                return Err(ErroExec::new_tipo(format!(
                    "para procurar num texto, o item precisa ser texto ou caractere, mas recebeu {}",
                    v.nome_tipo()
                )))
            }
        },
        Valor::Vetor(_) | Valor::Tupla(_) => {
            let mut achou = false;
            for x in itens(&col) {
                if vm.igual_valores(&x, &item)? {
                    achou = true;
                    break;
                }
            }
            achou
        }
        Valor::Conjunto(d) | Valor::Dicionario(d) => {
            Chave::de(&item).is_some_and(|c| d.borrow().contem(&c))
        }
        v => {
            return Err(ErroExec::new_tipo(format!(
                "afirmar.contém procura em textos, vetores, tuplas, conjuntos e dicionários, mas recebeu {}",
                v.nome_tipo()
            )))
        }
    };
    if !contem {
        let (sc, si) = (mostrar(vm, &col), mostrar(vm, &item));
        let onde = if matches!(col, Valor::Dicionario(_)) {
            "a chave "
        } else {
            ""
        };
        return Err(falha(
            format!("esperava que {sc} contivesse {onde}{si}"),
            mensagem_arg(a, 2),
        ));
    }
    Ok(Valor::Nulo)
}

/// Nomes de tipo que valem para o valor (`inteiro`, `número`, `Conta`, `Erro`...).
fn nomes_de_tipo(v: &Valor) -> Vec<String> {
    let mut nomes = vec![v.nome_tipo().to_string()];
    match v {
        Valor::Inteiro(_) | Valor::Real(_) => nomes.push("número".into()),
        Valor::Objeto(o) => {
            nomes.push(o.classe.tipo_nome().to_string());
            let mut c = Some(o.classe.clone());
            while let Some(k) = c {
                nomes.push(k.nome.to_string());
                c = k.pai.clone();
            }
        }
        Valor::Memo(_) | Valor::Nativa(_) => nomes.push("função".into()),
        _ => {}
    }
    nomes
}

fn afirmar_tipo(vm: &mut Vm, a: &[Valor]) -> Resultado<Valor> {
    let v = arg_ou_nulo(a, 0);
    let (ok, nome) = match a.get(1) {
        Some(Valor::Classe(c)) => (
            matches!(&v, Valor::Objeto(o) if o.classe.ancestrais.contains(&c.global)),
            c.nome.to_string(),
        ),
        Some(Valor::Texto(t)) => {
            let alvo = chave_filtro(t);
            (
                nomes_de_tipo(&v).iter().any(|n| chave_filtro(n) == alvo),
                t.to_string(),
            )
        }
        Some(x) => {
            return Err(ErroExec::new_tipo(format!(
                "afirmar.tipo espera o nome do tipo (texto) ou uma classe, mas recebeu {}",
                x.nome_tipo()
            )))
        }
        None => return Err(ErroExec::new_tipo("faltou o tipo esperado")),
    };
    if !ok {
        let sx = mostrar(vm, &v);
        return Err(falha(
            format!(
                "esperava um valor do tipo {nome}, veio {} ({sx})",
                v.descrever_tipo()
            ),
            mensagem_arg(a, 2),
        ));
    }
    Ok(Valor::Nulo)
}

fn afirmar_ordem(vm: &mut Vm, a: &[Valor], quer: Ordering) -> Resultado<Valor> {
    let (x, y) = (arg_ou_nulo(a, 0), arg_ou_nulo(a, 1));
    let (sx, sy) = (mostrar(vm, &x), mostrar(vm, &y));
    match vm.comparar_valores(&x, &y)? {
        Some(o) if o == quer => Ok(Valor::Nulo),
        Some(_) => {
            let rel = if quer == Ordering::Greater {
                "maior"
            } else {
                "menor"
            };
            Err(falha(
                format!("esperava um valor {rel} que {sy}, veio {sx}"),
                mensagem_arg(a, 2),
            ))
        }
        None => Err(falha(
            format!("não dá para comparar {sx} com {sy}"),
            mensagem_arg(a, 2),
        )),
    }
}

/// Classe de erro da máquina para cada código (a mesma tabela da VM).
fn classe_do_codigo(codigo: &str) -> &'static str {
    match codigo {
        "E3001" | "E3002" | "E3004" | "E3012" | "E3005" | "E3006" => "ErroAritmetico",
        "E3007" => "ErroDeIndice",
        "E3008" => "ErroDeChave",
        "E3010" => "ErroDeNulo",
        "E3011" => "ErroDeTipo",
        "E3003" => "ErroDeConversao",
        "E3040" => "ErroDeAssercao",
        "E3020" => "ErroDeEstouroDePilha",
        "E3060" => "ErroDeArquivo",
        _ => "Erro",
    }
}

fn afirmar_lanca(vm: &mut Vm, a: &[Valor]) -> Resultado<Valor> {
    let (mut f, mut classe) = (arg_ou_nulo(a, 0), arg_ou_nulo(a, 1));
    if matches!(f, Valor::Classe(_) | Valor::Texto(_)) {
        std::mem::swap(&mut f, &mut classe);
    }
    let f = funcao_arg(&[f], 0, "o primeiro argumento de afirmar.lança")?;
    let mensagem = mensagem_arg(a, 2);
    let erro = match vm.chamar(&f, &[]) {
        Ok(_) => {
            let o_que = match &classe {
                Valor::Classe(c) => c.nome.to_string(),
                Valor::Texto(t) => t.to_string(),
                _ => "um erro".to_string(),
            };
            return Err(falha(
                format!("esperava que a função lançasse {o_que}, mas ela terminou sem erro"),
                mensagem,
            ));
        }
        Err(e) if gandr_vm::erro_de_limite(e.codigo) => return Err(e),
        Err(e) => e,
    };
    let valor = match &erro.valor {
        Some(v) => v.clone(),
        None => vm.objeto_erro(classe_do_codigo(erro.codigo), &erro.mensagem),
    };
    let classe_lancada = match &valor {
        Valor::Objeto(o) => Some(o.classe.clone()),
        _ => None,
    };
    let ok = match &classe {
        Valor::Nulo => true,
        Valor::Classe(c) => classe_lancada
            .as_ref()
            .is_some_and(|k| k.ancestrais.contains(&c.global)),
        Valor::Texto(t) => {
            let alvo = chave_filtro(t);
            let mut k = classe_lancada.clone();
            let mut achou = false;
            while let Some(c) = k {
                if chave_filtro(&c.nome) == alvo {
                    achou = true;
                    break;
                }
                k = c.pai.clone();
            }
            achou
        }
        x => {
            return Err(ErroExec::new_tipo(format!(
                "afirmar.lança espera uma classe de erro, mas recebeu {}",
                x.nome_tipo()
            )))
        }
    };
    if !ok {
        let esperado = match &classe {
            Valor::Classe(c) => c.nome.to_string(),
            Valor::Texto(t) => t.to_string(),
            _ => String::new(),
        };
        let veio = classe_lancada
            .map(|c| c.nome.to_string())
            .unwrap_or_else(|| valor.descrever_tipo());
        return Err(falha(
            format!(
                "esperava que a função lançasse {esperado}, mas ela lançou {veio}: {}",
                erro.mensagem
            ),
            mensagem,
        ));
    }
    Ok(valor)
}

fn afirmar_saida(vm: &mut Vm, a: &[Valor]) -> Resultado<Valor> {
    let texto_arg = |i: usize, o_que: &str| -> Resultado<String> {
        match a.get(i) {
            Some(Valor::Texto(t)) => Ok(t.to_string()),
            Some(v) => Err(ErroExec::new_tipo(format!(
                "{o_que} precisa ser um texto, mas recebeu {}",
                v.nome_tipo()
            ))),
            None => Err(ErroExec::new_tipo(format!("faltou {o_que}"))),
        }
    };
    let programa = texto_arg(0, "o caminho do programa")?;
    let entrada = texto_arg(1, "a entrada")?;
    let esperado = texto_arg(2, "a saída esperada")?;
    // o executor sai do estado enquanto roda (o outro programa também usa este módulo)
    let executor = com_estado(|e| e.cfg.executor.take());
    let r = executor.as_ref().map(|x| x(&programa, &entrada));
    com_estado(|e| e.cfg.executor = executor);
    let obtida =
        match r {
            None => return Err(ErroExec::novo(
                "E3040",
                "afirmar.saída precisa rodar outro programa, o que só funciona em `gandr testar`",
            )),
            Some(Err(m)) => return Err(falha(m, mensagem_arg(a, 3))),
            Some(Ok(s)) => s,
        };
    let c = comparar_saidas(&obtida, &esperado);
    if matches!(c, Comparacao::Diferente { .. }) {
        let _ = vm;
        return Err(falha(
            format!(
                "a saída de {programa} não é a esperada: {}",
                descrever_diferenca(&c)
            ),
            mensagem_arg(a, 3),
        ));
    }
    Ok(Valor::Nulo)
}

/// Implementações das funções do módulo.
pub(crate) fn nativa(nome: &str) -> Option<FnNativa> {
    Some(match nome {
        "testes.teste" => |vm, a| teste_simples(vm, a, Modo::Normal),
        "testes.grupo" => grupo,
        "testes.afirmar" => |_, _| Ok(Valor::Nulo),
        "testes.antesDeTodos" => |vm, a| gancho(vm, a, Gancho::AntesTodos),
        "testes.depoisDeTodos" => |vm, a| gancho(vm, a, Gancho::DepoisTodos),
        "testes.antesDeCada" => |vm, a| gancho(vm, a, Gancho::AntesCada),
        "testes.depoisDeCada" => |vm, a| gancho(vm, a, Gancho::DepoisCada),
        "testes.pularTeste" | "teste.pular" => |vm, a| teste_simples(vm, a, Modo::Pular),
        "testes.apenasTeste" | "teste.apenas" => |vm, a| teste_simples(vm, a, Modo::Apenas),
        "testes.testeParametrizado" | "teste.parametrizado" => teste_parametrizado,
        "testes.resumo" => |vm, _| resumo(vm),
        "afirmar.igual" => afirmar_igual,
        "afirmar.diferente" => afirmar_diferente,
        "afirmar.verdadeiro" => |vm, a| afirmar_logico(vm, a, true),
        "afirmar.falso" => |vm, a| afirmar_logico(vm, a, false),
        "afirmar.nulo" => |vm, a| afirmar_nulo(vm, a, true),
        "afirmar.naoNulo" => |vm, a| afirmar_nulo(vm, a, false),
        "afirmar.aproximado" => afirmar_aproximado,
        "afirmar.contem" => afirmar_contem,
        "afirmar.tipo" => afirmar_tipo,
        "afirmar.maiorQue" => |vm, a| afirmar_ordem(vm, a, Ordering::Greater),
        "afirmar.menorQue" => |vm, a| afirmar_ordem(vm, a, Ordering::Less),
        "afirmar.lanca" => afirmar_lanca,
        "afirmar.erro" => |_, a| {
            Err(falha(
                String::new(),
                Some(mensagem_arg(a, 0).unwrap_or_else(|| "o teste foi marcado como falho".into())),
            ))
        },
        "afirmar.saida" => afirmar_saida,
        _ => return None,
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    fn resultado(situacao: Situacao) -> ResultadoTeste {
        ResultadoTeste {
            local: None,
            grupos: vec!["g".into()],
            nome: "t".into(),
            situacao,
            mensagem: None,
            codigo: None,
            trecho: None,
            duracao: Duration::ZERO,
            saida: String::new(),
        }
    }

    #[test]
    fn comparacao_exata_vem_primeiro() {
        assert_eq!(comparar_saidas("7\n", "7\n"), Comparacao::Exata);
        assert_eq!(comparar_saidas("", ""), Comparacao::Exata);
    }

    #[test]
    fn tolera_espacos_no_fim_e_quebra_final() {
        assert_eq!(comparar_saidas("7", "7\n"), Comparacao::Tolerada);
        assert_eq!(comparar_saidas("7 \t\n", "7\n"), Comparacao::Tolerada);
        assert_eq!(
            comparar_saidas("a  \nb\r\n", "a\nb\n"),
            Comparacao::Tolerada
        );
    }

    #[test]
    fn nao_tolera_o_resto() {
        // espaço no começo, linha em branco a mais e diferença no meio contam
        assert!(matches!(
            comparar_saidas(" 7\n", "7\n"),
            Comparacao::Diferente { linha: 1, .. }
        ));
        assert!(matches!(
            comparar_saidas("7\n\n", "7\n"),
            Comparacao::Diferente { linha: 2, .. }
        ));
        let c = comparar_saidas("1\n2\n", "1\n3\n");
        assert_eq!(
            descrever_diferenca(&c),
            "na linha 2: esperava \"3\", veio \"2\""
        );
        let c = comparar_saidas("1\n", "1\n2\n");
        assert_eq!(
            descrever_diferenca(&c),
            "a saída acabou antes da linha 2 (esperava \"2\")"
        );
        let c = comparar_saidas("1\n9\n", "1\n");
        assert_eq!(descrever_diferenca(&c), "linha 2 a mais na saída: \"9\"");
    }

    #[test]
    fn declaracao_acima_do_corpo() {
        let t = "grupo(\"g\", função() {\n    teste(\"um\", função() {\n        x();\n";
        assert_eq!(linha_da_declaracao(t, 3, "um"), 2);
        assert_eq!(linha_da_declaracao(t, 3, "outro"), 3);
        assert_eq!(linha_da_declaracao("teste(\"v\", f)\n", 1, "v (3, 6)"), 1);
    }

    #[test]
    fn filtro_com_linhas_e_nome_exato() {
        assert!(filtro_aceita("soma", "Contas > soma grande"));
        assert!(!filtro_aceita("=Contas > soma", "Contas > soma grande"));
        assert!(filtro_aceita(
            "=contas > SOMA grande",
            "Contas > soma grande"
        ));
        assert!(filtro_aceita("=a\n=Contas > divisão", "Contas > divisao"));
        assert!(!filtro_aceita("=a\n=b", "Contas > divisao"));
    }

    #[test]
    fn resumo_no_singular_e_no_plural() {
        let r = vec![resultado(Situacao::Passou)];
        assert_eq!(texto_resumo(&r), "1 teste, 1 passou");
        let r = vec![
            resultado(Situacao::Passou),
            resultado(Situacao::Passou),
            resultado(Situacao::Falhou),
            resultado(Situacao::Pulado),
            resultado(Situacao::Pulado),
        ];
        assert_eq!(
            texto_resumo(&r),
            "5 testes, 2 passaram, 1 falhou, 2 pulados"
        );
        assert_eq!(r[0].nome_completo(), "g > t");
    }

    #[test]
    fn milhares_com_ponto() {
        assert_eq!(milhares(7), "7");
        assert_eq!(milhares(1000), "1.000");
        assert_eq!(milhares(10_000_000), "10.000.000");
    }
}
