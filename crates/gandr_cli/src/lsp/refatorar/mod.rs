//! Refatorações e geração de código, no nível de uma IDE profissional:
//! extrair variável, constante e função; embutir variável e função; mudar a
//! assinatura; apagar com segurança; envolver com `se`, laços e `tente`;
//! gerar construtor, `paraTexto`, igualdade e dispersão; completar os casos
//! do `escolha`; criar função, classe, método ou campo a partir do uso.
//!
//! Tudo sai como ações de código (`textDocument/codeAction`) com a edição
//! pronta; a mudança de assinatura com a lista inteira de parâmetros tem um
//! pedido próprio (`gandr/assinatura` e `gandr/mudarAssinatura`).

mod arvore;
mod assinatura;
mod criar;
mod embutir;
mod envolver;
mod extrair;
pub(crate) use extrair::filhos;
mod gerar;

use std::collections::HashSet;

use gandr_diagnosticos::Span;
use gandr_semantica::{Analise, Tipo, NATIVAS};
use gandr_sintaxe::ast::*;

use super::acoes::Troca;
use super::indice::{Alvo, Especie, InfoDecl};
use super::texto::{uri_do_caminho, Linhas};
use super::{Documento, Estado};
use crate::json::Json;

pub use arvore::{visitar, No};
pub use assinatura::{assinatura_atual, decl_afetada, mudar_assinatura};

/// Fim de uma instrução gerada (o ponto e vírgula entra aqui quando ficar obrigatório).
pub const FIM: &str = ";";

/// O que a refatoração precisa saber do arquivo aberto.
pub struct Ctx<'a> {
    pub doc: &'a Documento,
    pub est: &'a Estado,
    pub texto: &'a str,
    pub arvore: &'a [Instr],
    pub analise: Option<&'a Analise>,
    pub principal: usize,
}

impl<'a> Ctx<'a> {
    pub fn novo(doc: &'a Documento, est: &'a Estado) -> Ctx<'a> {
        let principal = est.an.principal();
        let m = &est.an.modulos[principal];
        Ctx {
            doc,
            est,
            texto: &doc.texto,
            arvore: &m.arvore.instrucoes,
            analise: est.an.analises.get(principal).and_then(|x| x.as_ref()),
            principal,
        }
    }

    /// Texto de um trecho do arquivo aberto.
    pub fn trecho(&self, s: Span) -> &'a str {
        self.texto
            .get(s.inicio as usize..s.fim as usize)
            .unwrap_or("")
    }

    /// A declaração de um nome usado em `pos`, se for do usuário.
    pub fn decl_em(&self, pos: u32) -> Option<(u32, &'a InfoDecl)> {
        let o = self.est.indice.no_ponto(pos)?;
        match o.alvo {
            Alvo::Decl(p) => self.est.indice.decls.get(&p).map(|d| (p, d)),
            _ => None,
        }
    }

    /// Tipo de uma expressão, se a análise souber e valer a pena escrever.
    pub fn tipo_de(&self, e: &Expr) -> Option<Tipo> {
        let t = self.analise?.tipos.get(&e.id)?;
        let t = self.est.an.ctx.resolver(t);
        mostravel(&t).then_some(t)
    }

    /// O nome é local (variável ou parâmetro de função, não global do topo)?
    pub fn eh_local(&self, e: &Expr) -> bool {
        matches!(
            self.analise.and_then(|a| a.refs.get(&e.id)),
            Some(gandr_semantica::Ref::Local(_))
        )
    }

    /// Módulo de uma posição do projeto e a posição dentro do arquivo dele.
    pub fn local(&self, pos: u32) -> Option<(usize, usize)> {
        let m = self.est.an.indice_do_modulo(pos)?;
        Some((m, (pos - self.est.an.modulos[m].base) as usize))
    }

    /// Texto do módulo `m`.
    pub fn texto_de(&self, m: usize) -> &'a str {
        if m == self.principal {
            self.texto
        } else {
            self.est.an.modulos[m].fonte.texto.as_str()
        }
    }

    /// A pilha do nó de expressão com exatamente este trecho (no arquivo aberto).
    pub fn pilha_de(&self, s: Span) -> Option<Vec<No<'a>>> {
        let mut r = None;
        arvore::visitar(self.arvore, &mut |p| {
            if r.is_none() {
                if let Some(No::E(e)) = p.last() {
                    if e.span == s {
                        r = Some(p.to_vec());
                    }
                }
            }
        });
        r
    }

    /// Começos dos nomes que são alvo de atribuição ou incremento (no arquivo aberto).
    pub fn escritas(&self) -> HashSet<u32> {
        let mut v = HashSet::new();
        arvore::visitar(self.arvore, &mut |p| {
            if let Some(No::I(i)) = p.last() {
                if let InstrK::Atribuicao { alvo, .. } | InstrK::Incremento { alvo, .. } = &i.tipo {
                    if let ExprK::Nome(_) = alvo.tipo {
                        v.insert(alvo.span.inicio);
                    }
                }
            }
        });
        v
    }

    /// Usos (não declarações) de uma declaração.
    pub fn usos(&self, decl: u32) -> Vec<Span> {
        self.est
            .indice
            .do_alvo(&Alvo::Decl(decl))
            .filter(|o| !o.eh_decl)
            .map(|o| o.span)
            .collect()
    }

    /// O nome é de uma variável global do módulo?
    pub fn eh_global(&self, e: &Expr) -> bool {
        matches!(
            self.analise.and_then(|a| a.refs.get(&e.id)),
            Some(gandr_semantica::Ref::Global(_))
        )
    }

    /// Um nome que ainda não existe no arquivo, a partir de `base`.
    pub fn nome_livre(&self, base: &str) -> String {
        let usados: HashSet<&str> = self
            .est
            .indice
            .decls
            .values()
            .map(|d| d.nome.as_str())
            .chain(NATIVAS.iter().map(|n| n.nome))
            .collect();
        let livre =
            |n: &str| !usados.contains(n) && gandr_sintaxe::token::palavra_reservada(n).is_none();
        if livre(base) {
            return base.to_string();
        }
        (2..)
            .map(|i| format!("{base}{i}"))
            .find(|n| livre(n))
            .unwrap()
    }

    /// Endereço e linhas do módulo `i` do projeto.
    pub fn uri_do_modulo(&self, i: usize) -> String {
        if i == self.principal {
            self.doc.uri.clone()
        } else {
            uri_do_caminho(&self.est.an.caminho(i))
        }
    }
}

/// O tipo é escrevível (nada de desconhecido)?
pub fn mostravel(t: &Tipo) -> bool {
    let s = t.to_string();
    !(s.is_empty() || s.contains('?') && s.len() == 1 || matches!(t, Tipo::Erro | Tipo::Qualquer))
        && !s.contains('#')
        && !s.contains('\'')
}

/// Uma ação pronta.
pub struct Acao {
    pub titulo: String,
    /// `refactor.extract`, `refactor.inline`, `refactor.rewrite`, `refactor.surround`,
    /// `source.generate`, `quickfix`.
    pub tipo: &'static str,
    /// Trocas por módulo (índice em `est.an.modulos`), nas posições do próprio arquivo.
    pub trocas: Vec<(usize, Vec<Troca>)>,
    /// Depois de aplicar, o cursor (ou a seleção) no arquivo aberto: (troca, deslocamento
    /// dentro do texto novo dela, tamanho).
    pub cursor: Option<(usize, usize, usize)>,
    /// Abrir o renomear no cursor depois de aplicar (escolher o nome do que nasceu).
    pub renomear: bool,
    pub preferida: bool,
}

impl Acao {
    pub fn nova(
        titulo: impl Into<String>,
        tipo: &'static str,
        modulo: usize,
        trocas: Vec<Troca>,
    ) -> Acao {
        Acao {
            titulo: titulo.into(),
            tipo,
            trocas: vec![(modulo, trocas)],
            cursor: None,
            renomear: false,
            preferida: false,
        }
    }

    pub fn com_cursor(mut self, troca: usize, desloc: usize, tamanho: usize) -> Acao {
        self.cursor = Some((troca, desloc, tamanho));
        self
    }

    pub fn renomeando(mut self) -> Acao {
        self.renomear = true;
        self
    }
}

/// Posição no texto novo de um ponto dentro do texto da troca `k`.
pub fn posicao_nova(trocas: &[Troca], k: usize, desloc: usize) -> usize {
    let alvo = &trocas[k];
    let mut delta: isize = 0;
    for (i, t) in trocas.iter().enumerate() {
        if i != k && (t.ini < alvo.ini || (t.ini == alvo.ini && i < k)) {
            delta += t.novo.len() as isize - (t.fim - t.ini) as isize;
        }
    }
    (alvo.ini as isize + delta) as usize + desloc
}

/// Aplica as trocas num texto (para os testes e para calcular posições).
pub fn aplicar(texto: &str, trocas: &[Troca]) -> String {
    let mut v: Vec<&Troca> = trocas.iter().collect();
    v.sort_by_key(|t| (t.ini, t.fim));
    let mut s = String::new();
    let mut ult = 0;
    for t in v {
        s.push_str(&texto[ult..t.ini]);
        s.push_str(&t.novo);
        ult = t.fim;
    }
    s.push_str(&texto[ult..]);
    s
}

impl Acao {
    pub fn json(&self, c: &Ctx) -> Json {
        let mut mudancas = Json::objeto();
        for (m, trocas) in &self.trocas {
            let (texto, linhas_proprias);
            let linhas: &Linhas = if *m == c.principal {
                texto = c.texto;
                &c.doc.linhas
            } else {
                texto = c.est.an.modulos[*m].fonte.texto.as_str();
                linhas_proprias = Linhas::new(texto);
                &linhas_proprias
            };
            let lista: Vec<Json> = trocas
                .iter()
                .map(|t| {
                    Json::objeto()
                        .com("range", linhas.json_intervalo(texto, t.ini, t.fim))
                        .com("newText", t.novo.as_str())
                })
                .collect();
            mudancas.inserir(&c.uri_do_modulo(*m), Json::Lista(lista));
        }
        let mut j = Json::objeto()
            .com("title", self.titulo.as_str())
            .com("kind", self.tipo)
            .com("edit", Json::objeto().com("changes", mudancas));
        if self.preferida {
            j = j.com("isPreferred", true);
        }
        if let Some((k, desloc, tam)) = self.cursor {
            if let Some((_, trocas)) = self.trocas.iter().find(|(m, _)| *m == c.principal) {
                if k < trocas.len() {
                    let novo = aplicar(c.texto, trocas);
                    let ini = posicao_nova(trocas, k, desloc).min(novo.len());
                    let fim = (ini + tam).min(novo.len());
                    let l = Linhas::new(&novo);
                    let mut g = Json::objeto().com("selecao", l.json_intervalo(&novo, ini, fim));
                    if self.renomear {
                        g = g.com("renomear", true);
                    }
                    j = j.com("gandr", g);
                }
            }
        }
        j
    }
}

// ----- texto ---------------------------------------------------------------------------------

pub fn inicio_da_linha(texto: &str, pos: usize) -> usize {
    texto[..pos.min(texto.len())]
        .rfind('\n')
        .map(|i| i + 1)
        .unwrap_or(0)
}

pub fn fim_da_linha(texto: &str, pos: usize) -> usize {
    texto[pos.min(texto.len())..]
        .find('\n')
        .map(|i| pos + i)
        .unwrap_or(texto.len())
}

/// Recuo da linha de `pos`.
pub fn recuo(texto: &str, pos: usize) -> &str {
    let ini = inicio_da_linha(texto, pos);
    let resto = &texto[ini..];
    &resto[..resto.len() - resto.trim_start_matches([' ', '\t']).len()]
}

/// Só espaços entre o começo da linha e `pos`?
pub fn comeca_linha(texto: &str, pos: usize) -> bool {
    texto[inicio_da_linha(texto, pos)..pos]
        .chars()
        .all(|c| c == ' ' || c == '\t')
}

/// Só espaços entre `pos` e o fim da linha (comentário de linha conta como vazio)?
pub fn termina_linha(texto: &str, pos: usize) -> bool {
    let resto = texto[pos..fim_da_linha(texto, pos)].trim();
    let resto = resto.strip_prefix(';').unwrap_or(resto).trim_start();
    resto.is_empty() || resto.starts_with("//")
}

/// Troca o recuo de cada linha: tira `velho` do começo e põe `novo`.
pub fn reindentar(trecho: &str, velho: &str, novo: &str) -> String {
    trecho
        .split('\n')
        .map(|l| {
            if l.trim().is_empty() {
                String::new()
            } else if let Some(r) = l.strip_prefix(velho) {
                format!("{novo}{r}")
            } else {
                format!("{novo}{}", l.trim_start())
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Unidade de recuo usada no arquivo (quatro espaços, se não der para saber).
pub fn unidade(texto: &str) -> String {
    for l in texto.lines() {
        if l.starts_with('\t') {
            return "\t".into();
        }
        let n = l.len() - l.trim_start_matches(' ').len();
        if n > 0 && n < 8 && !l.trim().is_empty() {
            return " ".repeat(n);
        }
    }
    "    ".into()
}

/// Trecho sem os espaços das pontas.
pub fn aparado(texto: &str, a: usize, b: usize) -> (usize, usize) {
    let (a, b) = (a.min(texto.len()), b.min(texto.len()));
    let s = &texto[a..b];
    let ini = a + (s.len() - s.trim_start().len());
    let fim = b - (s.len() - s.trim_end().len());
    (ini, fim.max(ini))
}

/// Fim da instrução com o `;` que a fecha, se houver (espaços no meio valem).
pub fn com_ponto_e_virgula(texto: &str, fim: usize) -> usize {
    let resto = &texto[fim..];
    let t = resto.trim_start_matches([' ', '\t']);
    if t.starts_with(';') {
        fim + (resto.len() - t.len()) + 1
    } else {
        fim
    }
}

/// Troca que apaga as linhas inteiras de `ini..fim` (com a quebra de linha).
pub fn apagar_linhas(texto: &str, ini: usize, fim: usize) -> Troca {
    // O `;` que fecha a instrução vai junto.
    let mut f = com_ponto_e_virgula(texto, fim);
    let a = inicio_da_linha(texto, ini);
    let mut b = fim_da_linha(texto, f);
    if comeca_linha(texto, ini) && termina_linha(texto, f) {
        if b < texto.len() {
            b += 1;
        }
        Troca {
            ini: a,
            fim: b,
            novo: String::new(),
        }
    } else {
        // Divide a linha com outra coisa: apaga só o trecho e os espaços depois.
        let depois = &texto[f..];
        f += depois.len() - depois.trim_start_matches([' ', '\t']).len();
        Troca {
            ini,
            fim: f,
            novo: String::new(),
        }
    }
}

// ----- expressões ----------------------------------------------------------------------------

/// Precedência de um operador binário (maior prende mais).
fn prec_bin(op: OpBin) -> u8 {
    match op {
        OpBin::Pot => 13,
        OpBin::Mul | OpBin::Div | OpBin::DivInt | OpBin::Resto => 12,
        OpBin::Soma | OpBin::Sub => 11,
        OpBin::DeslEsq | OpBin::DeslDir => 10,
        OpBin::BitE => 9,
        OpBin::BitXou => 8,
        OpBin::BitOu => 7,
        OpBin::Coalescencia => 2,
    }
}

/// Precedência da expressão como um todo (15: nunca precisa de parênteses).
pub fn prec(e: &Expr) -> u8 {
    match &e.tipo {
        ExprK::Lambda(_) | ExprK::Tarefa(_) | ExprK::Aguardar(_) | ExprK::Laco { .. } => 0,
        ExprK::Ternario(..) => 1,
        ExprK::Coalescencia(..) => 2,
        ExprK::Logica(OpLogico::Ou, ..) => 3,
        ExprK::Logica(OpLogico::E, ..) => 4,
        ExprK::Comparacao(..) | ExprK::Eh { .. } => 5,
        ExprK::Intervalo { .. } => 6,
        ExprK::Binaria(op, ..) => prec_bin(*op),
        ExprK::Unaria(..) => 14,
        _ => 15,
    }
}

/// A expressão não precisa de parênteses em nenhum lugar.
pub fn atomica(e: &Expr) -> bool {
    prec(e) == 15
}

/// Uma expressão de precedência `p` posta no lugar de `filho` dentro de `pai` pede parênteses?
pub fn pede_parenteses(pai: Option<&No>, filho: Span, p: u8) -> bool {
    if p == 15 {
        return false;
    }
    let Some(No::E(pe)) = pai else {
        return false;
    };
    match &pe.tipo {
        ExprK::Binaria(op, _, d) => {
            let q = prec_bin(*op);
            let associativo = matches!(
                op,
                OpBin::Soma | OpBin::Mul | OpBin::BitE | OpBin::BitOu | OpBin::BitXou
            );
            p < q || p == q && (d.span == filho) != (*op == OpBin::Pot) && !associativo
        }
        ExprK::Logica(op, _, _) => {
            let q = if *op == OpLogico::Ou { 3 } else { 4 };
            p < q
        }
        ExprK::Comparacao(..) | ExprK::Eh { .. } => p <= 5,
        ExprK::Intervalo { .. } => p <= 6,
        ExprK::Coalescencia(..) => p <= 2,
        ExprK::Ternario(c, _, _) => c.span == filho && p <= 1,
        ExprK::Chamada { funcao, .. } => funcao.span == filho,
        ExprK::Indice(o, _) => o.span == filho,
        ExprK::Fatia { objeto, .. } => objeto.span == filho,
        ExprK::Unaria(..)
        | ExprK::Membro { .. }
        | ExprK::CampoTupla(..)
        | ExprK::Desembrulhar(..)
        | ExprK::Seguro { .. } => true,
        _ => false,
    }
}

/// Texto de uma expressão de precedência `p` posto no lugar de `filho`.
pub fn no_lugar(texto: &str, p: u8, pai: Option<&No>, filho: Span) -> String {
    if pede_parenteses(pai, filho, p) {
        format!("({texto})")
    } else {
        texto.to_string()
    }
}

/// Os parâmetros escritos de uma função (sem o `isto` implícito dos métodos).
pub fn parametros(f: &Funcao) -> &[Param] {
    match f.params.first() {
        Some(p) if p.decl.nome == "isto" => &f.params[1..],
        _ => &f.params,
    }
}

/// Declarações locais (variável, constante, parâmetro).
pub fn eh_variavel(d: &InfoDecl) -> bool {
    matches!(
        d.especie,
        Especie::Variavel | Especie::Constante | Especie::Parametro
    )
}

/// Texto de um tipo para uma anotação, ou `qualquer`.
pub fn tipo_escrito(t: Option<&Tipo>) -> String {
    match t {
        Some(t) if mostravel(t) => t.to_string(),
        _ => "qualquer".into(),
    }
}

// ----- entrada -------------------------------------------------------------------------------

/// O pedido aceita este tipo de ação (`context.only`)?
fn pedido(only: &[String], tipo: &str) -> bool {
    only.is_empty()
        || only
            .iter()
            .any(|o| tipo == o || tipo.starts_with(&format!("{o}.")))
}

/// As refatorações e gerações para o trecho `a..b` (bytes) do arquivo aberto;
/// `a == b` é só o cursor.
pub fn acoes(doc: &Documento, est: &Estado, a: usize, b: usize, only: &[String]) -> Vec<Json> {
    let c = Ctx::novo(doc, est);
    let mut v: Vec<Acao> = Vec::new();
    let selecao = !c.texto[a..b].trim().is_empty();
    if selecao {
        v.extend(extrair::acoes(&c, a, b));
        v.extend(envolver::acoes(&c, a, b));
    } else if only.iter().any(|o| o == "refactor.surround") {
        // Ctrl+Alt+T sem seleção: envolve a linha do cursor.
        let ini = inicio_da_linha(c.texto, a);
        let fim = fim_da_linha(c.texto, a);
        v.extend(envolver::acoes(&c, ini, fim));
    }
    let (la, lb) = (inicio_da_linha(c.texto, a), fim_da_linha(c.texto, b));
    v.extend(criar::acoes(&c, la, lb));
    v.extend(assinatura::sobras(&c, la, lb));
    v.extend(gerar::casos_do_escolha(&c, la, lb));
    if !selecao || c.decl_em(a as u32).is_some() {
        v.extend(embutir::acoes(&c, a));
        v.extend(assinatura::acoes(&c, a));
        v.extend(gerar::acoes(&c, a));
        v.extend(embutir::apagar(&c, a));
    }
    // As correções primeiro; o resto na ordem acima.
    v.sort_by_key(|x| x.tipo != "quickfix");
    let mut vistos = HashSet::new();
    let mut r: Vec<Json> = v
        .into_iter()
        .filter(|x| pedido(only, x.tipo))
        .filter(|x| vistos.insert(x.titulo.clone()))
        .map(|x| x.json(&c))
        .collect();
    if !selecao && pedido(only, "refactor.rewrite") {
        r.extend(assinatura::comando(&c, a));
    }
    r
}
