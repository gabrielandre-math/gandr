//! Disposição do código: em que linha fica cada token, com que indentação e com
//! que espaço entre eles.
//!
//! A estrutura de linhas do original é mantida (o Gandr usa a quebra de linha
//! como fim de instrução), com três exceções seguras para o parser:
//!
//! - blocos de várias linhas ganham quebra depois de `{` e antes de `}`;
//! - blocos de uma linha que não cabem na largura são abertos em várias linhas;
//! - `senão`, `pegue`, `finalmente`, o `enquanto` de `fazer` e o `até` de `repita`
//!   sobem para a linha do `}` anterior.
//!
//! Os blocos no estilo do VisuAlg (`para ... faça ... fimpara`, `se ... então
//! ... senão ... fimse`, `repita ... até`, `escolha ... fimescolha`) ficam no
//! estilo em que foram escritos: a palavra que abre faz o papel da `{` e a
//! que fecha, o da `}`.

use crate::lacunas::{Comentario, ItemLacuna};
use crate::marcas::Marcas;
use crate::Opcoes;
use gandr_diagnosticos::sem_acentos;
use gandr_sintaxe::token::{Tk, Token};
use std::collections::HashSet;

#[derive(Debug, Clone)]
pub(crate) enum Elem {
    Tok(usize),
    Com(Comentario),
}

#[derive(Debug, Clone)]
pub(crate) struct Linha {
    pub elems: Vec<Elem>,
    pub branca_antes: bool,
}

impl Linha {
    fn nova(elems: Vec<Elem>, branca_antes: bool) -> Linha {
        Linha {
            elems,
            branca_antes,
        }
    }

    fn primeiro_tok(&self) -> Option<usize> {
        self.elems.iter().find_map(|e| match e {
            Elem::Tok(i) => Some(*i),
            Elem::Com(_) => None,
        })
    }

    fn ultimo_tok(&self) -> Option<usize> {
        self.elems.iter().rev().find_map(|e| match e {
            Elem::Tok(i) => Some(*i),
            Elem::Com(_) => None,
        })
    }

    fn eh_comentario(&self) -> bool {
        self.primeiro_tok().is_none()
    }
}

/// Palavras comuns que funcionam como palavra-chave em certos lugares
/// (`para i de 1`, `para cada (k, v) em d`, `importar tudo como m`).
const CONTEXTUAIS: [&str; 5] = ["de", "passo", "como", "cada", "tudo"];

pub(crate) struct Disposicao<'a> {
    pub fonte: &'a str,
    pub tokens: &'a [Token],
    pub marcas: &'a Marcas,
    /// Comentários e quebras de linha antes de cada token significativo,
    /// lidos da trivia da árvore concreta (veja `lacunas::lacunas`).
    pub lacunas: &'a [Vec<ItemLacuna>],
    pub opcoes: &'a Opcoes,
    /// Tokens que precisam de espaço dos dois lados para não colarem num vizinho.
    pub forcar: HashSet<usize>,
}

impl Disposicao<'_> {
    fn tk(&self, i: usize) -> &Tk {
        &self.tokens[i].tk
    }

    /// `>=` que fecha um genérico (`Lista<inteiro>=[]`) é o `>` do tipo seguido do
    /// `=` da atribuição; o parser já o lê assim, e o formatador o separa.
    pub fn generico_com_atribuicao(&self, i: usize) -> bool {
        self.marcas.generico[i] && matches!(self.tk(i), Tk::MaiorIgual)
    }

    fn texto_tok(&self, i: usize) -> &str {
        if self.generico_com_atribuicao(i) {
            return "> =";
        }
        let s = self.tokens[i].span;
        &self.fonte[s.inicio as usize..s.fim as usize]
    }

    /// Linhas do original: tokens e comentários, na ordem, com as quebras de linha.
    pub fn linhas_originais(&self) -> Vec<Linha> {
        let mut linhas = Vec::new();
        let mut atual: Vec<Elem> = Vec::new();
        let mut branca_atual = false;
        let mut quebras = 0usize;

        let abrir =
            |linhas: &mut Vec<Linha>, atual: &mut Vec<Elem>, branca: &mut bool, q: &mut usize| {
                if *q > 0 && !atual.is_empty() {
                    linhas.push(Linha::nova(std::mem::take(atual), *branca));
                    *branca = *q >= 2;
                }
                *q = 0;
            };

        let significativos: Vec<usize> = (0..self.tokens.len())
            .filter(|&i| !matches!(self.tk(i), Tk::NovaLinha | Tk::Fim))
            .collect();
        for k in 0..=significativos.len() {
            let itens = self.lacunas.get(k).cloned().unwrap_or_default();
            let tem_comentario = itens
                .iter()
                .any(|it| matches!(it, ItemLacuna::Comentario(_)));
            for item in itens {
                match item {
                    ItemLacuna::Quebra => quebras += 1,
                    ItemLacuna::Comentario(c) => {
                        abrir(&mut linhas, &mut atual, &mut branca_atual, &mut quebras);
                        atual.push(Elem::Com(c));
                    }
                }
            }
            let Some(&i) = significativos.get(k) else {
                break;
            };
            // só sobe se o `}` anterior fecha um bloco de várias linhas
            let bloco_longo = self.marcas.juntar[i]
                && match atual.iter().rev().find_map(|e| match e {
                    Elem::Tok(j) => Some(*j),
                    Elem::Com(_) => None,
                }) {
                    Some(f) => self.marcas.par[f].is_some_and(|a| {
                        !atual.iter().any(|e| matches!(e, Elem::Tok(j) if *j == a))
                    }),
                    None => false,
                };
            if bloco_longo && !tem_comentario {
                quebras = 0;
            } else {
                abrir(&mut linhas, &mut atual, &mut branca_atual, &mut quebras);
            }
            atual.push(Elem::Tok(i));
        }
        if !atual.is_empty() {
            linhas.push(Linha::nova(atual, branca_atual));
        }
        linhas
    }

    /// Blocos de várias linhas: nada de código na linha da `{` depois dela, nem na
    /// linha da `}` antes dela.
    pub fn normalizar_blocos(&self, linhas: Vec<Linha>) -> Vec<Linha> {
        let mut linha_de = vec![usize::MAX; self.tokens.len()];
        for (n, l) in linhas.iter().enumerate() {
            for e in &l.elems {
                if let Elem::Tok(i) = e {
                    linha_de[*i] = n;
                }
            }
        }
        let varias_linhas = |i: usize| -> bool {
            self.marcas.estrutural[i]
                && self.marcas.par[i].is_some_and(|f| linha_de[f] != linha_de[i])
        };
        let mut fechamentos = HashSet::new();
        for (i, par) in self.marcas.par.iter().enumerate().take(self.tokens.len()) {
            if varias_linhas(i) {
                if let Some(f) = *par {
                    fechamentos.insert(f);
                }
            }
        }
        let mut saida = Vec::new();
        for l in linhas {
            let mut atual: Vec<Elem> = Vec::new();
            let mut branca = l.branca_antes;
            // posição do último token da linha (comentários depois da `{` ficam nela)
            let ultimo_tok = l
                .elems
                .iter()
                .rposition(|e| matches!(e, Elem::Tok(_)))
                .unwrap_or(0);
            for (k, e) in l.elems.into_iter().enumerate() {
                let tok = match &e {
                    Elem::Tok(i) => Some(*i),
                    Elem::Com(_) => None,
                };
                if let Some(i) = tok {
                    if fechamentos.contains(&i) && !atual.is_empty() {
                        saida.push(Linha::nova(std::mem::take(&mut atual), branca));
                        branca = false;
                    }
                }
                atual.push(e);
                if let Some(i) = tok {
                    if varias_linhas(i) && k < ultimo_tok {
                        saida.push(Linha::nova(std::mem::take(&mut atual), branca));
                        branca = false;
                    }
                }
            }
            if !atual.is_empty() {
                saida.push(Linha::nova(atual, branca));
            }
        }
        saida
    }

    fn eh_fechamento(&self, i: usize) -> bool {
        matches!(
            self.tk(i),
            Tk::FechaParen | Tk::FechaColchete | Tk::FechaChave
        ) || self.marcas.fecha_fim[i]
    }

    /// `(`, `[`, `{` ou a palavra que abre um bloco no estilo do VisuAlg. O
    /// `senão` de `se ... então` fecha um bloco e abre outro.
    fn eh_abertura(&self, i: usize) -> bool {
        matches!(self.tk(i), Tk::AbreParen | Tk::AbreColchete | Tk::AbreChave)
            || self.marcas.abre_fim[i]
    }

    /// Uma linha que continua a expressão da linha anterior.
    fn continua(&self, ultimo_anterior: Option<usize>, linha: &Linha) -> bool {
        let Some(primeiro) = linha.primeiro_tok() else {
            return false;
        };
        if self.eh_fechamento(primeiro) {
            return false;
        }
        let m = self.marcas;
        // `.metodo()` ou `?.metodo()` no começo da linha: cadeia fluente
        match self.tk(primeiro) {
            Tk::Ponto => return true,
            Tk::Interrogacao if m.ternario[primeiro] || self.seguido_de_ponto(primeiro) => {
                return true
            }
            Tk::DoisPontos if m.ternario[primeiro] => return true,
            _ => {}
        }
        let Some(u) = ultimo_anterior else {
            return false;
        };
        match self.tk(u) {
            Tk::Mais
            | Tk::Menos
            | Tk::Asterisco
            | Tk::Barra
            | Tk::BarraInvertida
            | Tk::Porcento
            | Tk::Potencia
            | Tk::Atribui
            | Tk::SetaEsquerda
            | Tk::MaisIgual
            | Tk::MenosIgual
            | Tk::VezesIgual
            | Tk::DivIgual
            | Tk::DivIntIgual
            | Tk::ModIgual
            | Tk::PotIgual
            | Tk::EIgual
            | Tk::OuBitIgual
            | Tk::XouIgual
            | Tk::DeslocaEsqIgual
            | Tk::DeslocaDirIgual
            | Tk::CoalescenciaIgual
            | Tk::IgualIgual
            | Tk::Diferente
            | Tk::MenorIgual
            | Tk::MaiorIgual
            | Tk::EComercial
            | Tk::Barrinha
            | Tk::Circunflexo
            | Tk::DeslocaEsq
            | Tk::Coalescencia
            | Tk::E
            | Tk::Ou
            | Tk::Ponto
            | Tk::PontoPonto
            | Tk::PontoPontoIgual => !m.generico[u],
            Tk::Menor | Tk::Maior | Tk::DeslocaDir => !m.generico[u],
            Tk::Interrogacao | Tk::DoisPontos => m.ternario[u],
            _ => false,
        }
    }

    fn seguido_de_ponto(&self, i: usize) -> bool {
        matches!(self.tokens.get(i + 1).map(|t| &t.tk), Some(Tk::Ponto))
    }

    /// Nível de indentação de cada linha.
    pub fn niveis(&self, linhas: &[Linha]) -> Vec<usize> {
        // (token de abertura, nível da linha onde abriu)
        let mut pilha: Vec<(usize, usize)> = Vec::new();
        let mut niveis = vec![0usize; linhas.len()];
        let mut interno = vec![0usize; linhas.len()];
        let mut ultimo_codigo: Option<usize> = None;
        for (n, l) in linhas.iter().enumerate() {
            let base = pilha.last().map(|&(_, nv)| nv + 1).unwrap_or(0);
            let em_escolha = pilha.last().is_some_and(|&(a, _)| self.marcas.escolha[a]);
            interno[n] = base + usize::from(em_escolha);
            let Some(primeiro) = l.primeiro_tok() else {
                continue;
            };
            let nivel = if self.eh_fechamento(primeiro) {
                pilha.last().map(|&(_, nv)| nv).unwrap_or(0)
            } else {
                let caso = em_escolha && !matches!(self.tk(primeiro), Tk::Caso | Tk::Padrao);
                base + usize::from(caso) + usize::from(self.continua(ultimo_codigo, l))
            };
            niveis[n] = nivel;
            for e in &l.elems {
                if let Elem::Tok(i) = e {
                    if self.eh_fechamento(*i) {
                        pilha.pop();
                    }
                    if self.eh_abertura(*i) {
                        pilha.push((*i, nivel));
                    }
                }
            }
            ultimo_codigo = l.ultimo_tok();
        }
        // Linhas só de comentário acompanham a próxima linha de código, exceto
        // quando ela fecha um bloco (o comentário fica dentro do bloco).
        let mut proximo: Option<usize> = None;
        for n in (0..linhas.len()).rev() {
            if linhas[n].eh_comentario() {
                niveis[n] = match proximo {
                    Some(p) => {
                        let fecha = linhas[p]
                            .primeiro_tok()
                            .is_some_and(|i| self.eh_fechamento(i));
                        if fecha {
                            interno[n]
                        } else {
                            niveis[p]
                        }
                    }
                    None => interno[n],
                };
            } else {
                proximo = Some(n);
            }
        }
        niveis
    }

    fn havia_espaco(&self, a: usize, b: usize) -> bool {
        let fim = self.tokens[a].span.fim as usize;
        let inicio = self.tokens[b].span.inicio as usize;
        inicio > fim
    }

    /// Se vai um espaço entre os tokens `a` e `b`, vizinhos na mesma linha.
    fn espaco(&self, a: usize, b: usize) -> bool {
        use Tk::*;
        if self.forcar.contains(&a) || self.forcar.contains(&b) {
            return true;
        }
        let m = self.marcas;
        let (ta, tb) = (self.tk(a), self.tk(b));
        if m.rotulo[a] {
            return true;
        }
        if m.seta_comparacao[a] || m.seta_comparacao[b] {
            return self.havia_espaco(a, b);
        }
        if self.generico_com_atribuicao(a) {
            return true;
        }
        if matches!(tb, Virgula | PontoEVirgula) {
            return false;
        }
        if matches!(ta, AbreParen | AbreColchete) || matches!(tb, FechaParen | FechaColchete) {
            return false;
        }
        // chaves
        if matches!(tb, AbreChave) {
            return !matches!(ta, Cerquilha);
        }
        if matches!(ta, AbreChave) {
            return !m.literal[a];
        }
        if matches!(tb, FechaChave) {
            return !m.literal[b];
        }
        if matches!(ta, Ponto) || matches!(tb, Ponto) {
            return false;
        }
        if matches!(ta, PontoPonto | PontoPontoIgual) || matches!(tb, PontoPonto | PontoPontoIgual)
        {
            return false;
        }
        if matches!(ta, Cerquilha | Arroba | Reticencias) {
            return false;
        }
        if m.operador_decl[a] && (m.operador_decl[b] || matches!(tb, AbreParen)) {
            return false;
        }
        if m.unario[a] {
            return false;
        }
        if matches!(tb, Interrogacao) && self.seguido_de_ponto(b) {
            return false;
        }
        if matches!(tb, MaisMais | MenosMenos) {
            return false;
        }
        if matches!(tb, Exclamacao) && !m.unario[b] {
            return false;
        }
        if matches!(tb, DoisPontos) {
            return m.ternario[b];
        }
        if matches!(ta, DoisPontos) {
            return !m.fatia[a];
        }
        if matches!(tb, Interrogacao) {
            return !m.opcional[b];
        }
        if m.generico[a] && matches!(ta, Menor) {
            return false;
        }
        if m.generico[b] {
            return false;
        }
        if m.generico[a] || (matches!(ta, Interrogacao) && m.opcional[a]) {
            return !matches!(tb, AbreParen | AbreColchete | Interrogacao | Exclamacao);
        }
        if matches!(tb, AbreParen | AbreColchete) {
            // nome de método depois do ponto, mesmo que seja palavra reservada (`v.contém(x)`)
            if a > 0 && matches!(self.tk(a - 1), Ponto) {
                return false;
            }
            return match ta {
                Nome(n) => CONTEXTUAIS.contains(&sem_acentos(n).as_str()) && !m.chamada[b],
                FechaParen | FechaColchete | FechaChave | Texto(_) | TextoInterpolado(_)
                | Caractere(_) | Exclamacao | Funcao => false,
                Reservada(p) => {
                    // `importar("nome")` é uma expressão, escrita como chamada
                    !m.chamada[b]
                        && !matches!(sem_acentos(p).as_str(), "construtor" | "isto" | "super")
                }
                _ => true,
            };
        }
        true
    }

    /// Texto de uma linha, sem a indentação.
    fn conteudo(&self, l: &Linha) -> String {
        let mut s = String::new();
        let mut anterior: Option<&Elem> = None;
        for e in &l.elems {
            if let Some(ant) = anterior {
                let espacos = match (ant, e) {
                    (Elem::Tok(a), Elem::Tok(b)) => usize::from(self.espaco(*a, *b)),
                    (_, Elem::Com(c)) if c.de_linha => c.espacos_antes.max(1),
                    (Elem::Tok(a), Elem::Com(_)) => {
                        usize::from(!matches!(self.tk(*a), Tk::AbreParen | Tk::AbreColchete))
                    }
                    (Elem::Com(_), Elem::Tok(b)) => usize::from(!matches!(
                        self.tk(*b),
                        Tk::FechaParen | Tk::FechaColchete | Tk::Virgula | Tk::PontoEVirgula
                    )),
                    (Elem::Com(_), Elem::Com(_)) => 1,
                };
                for _ in 0..espacos {
                    s.push(' ');
                }
            }
            match e {
                Elem::Tok(i) => s.push_str(self.texto_tok(*i)),
                Elem::Com(c) => s.push_str(&c.texto),
            }
            anterior = Some(e);
        }
        s
    }

    fn largura(texto: &str) -> usize {
        texto
            .split('\n')
            .map(|l| l.chars().count())
            .max()
            .unwrap_or(0)
    }

    /// Abre em várias linhas o primeiro bloco de uma linha que passa da largura.
    /// Devolve `false` se não havia nada a abrir.
    fn abrir_bloco_largo(&self, linhas: &mut Vec<Linha>, niveis: &[usize]) -> bool {
        for (n, l) in linhas.iter().enumerate() {
            let recuo = niveis[n] * self.opcoes.indentacao;
            let texto = self.conteudo(l);
            if recuo + Self::largura(&texto) <= self.opcoes.largura {
                continue;
            }
            let toks: Vec<(usize, usize)> = l
                .elems
                .iter()
                .enumerate()
                .filter_map(|(k, e)| match e {
                    Elem::Tok(i) => Some((k, *i)),
                    Elem::Com(_) => None,
                })
                .collect();
            for &(k, i) in &toks {
                if !self.marcas.estrutural[i] {
                    continue;
                }
                let Some(f) = self.marcas.par[i] else {
                    continue;
                };
                let Some(&(kf, _)) = toks.iter().find(|&&(_, j)| j == f) else {
                    continue;
                };
                // bloco vazio `{ }` não tem o que abrir
                if kf == k + 1 {
                    continue;
                }
                let elems = l.elems.clone();
                let branca = l.branca_antes;
                let antes = elems[..=k].to_vec();
                let meio = elems[k + 1..kf].to_vec();
                let depois = elems[kf..].to_vec();
                linhas.splice(
                    n..=n,
                    [
                        Linha::nova(antes, branca),
                        Linha::nova(meio, false),
                        Linha::nova(depois, false),
                    ],
                );
                return true;
            }
        }
        false
    }

    /// Monta o texto final a partir das linhas.
    pub fn montar(&self, mut linhas: Vec<Linha>) -> (String, Vec<Linha>) {
        let mut niveis = self.niveis(&linhas);
        let mut limite = linhas.len() + 1000;
        while limite > 0 && self.abrir_bloco_largo(&mut linhas, &niveis) {
            niveis = self.niveis(&linhas);
            limite -= 1;
        }
        let mut saida = String::new();
        for (n, l) in linhas.iter().enumerate() {
            if n > 0 && l.branca_antes {
                let depois_de_abertura = linhas[n - 1]
                    .elems
                    .last()
                    .is_some_and(|e| matches!(e, Elem::Tok(i) if self.eh_abertura(*i)));
                let antes_de_fechamento = l.primeiro_tok().is_some_and(|i| {
                    self.eh_fechamento(i) && matches!(l.elems.first(), Some(Elem::Tok(_)))
                });
                if !depois_de_abertura && !antes_de_fechamento {
                    saida.push('\n');
                }
            }
            let texto = self.conteudo(l);
            if !texto.is_empty() {
                for _ in 0..niveis[n] * self.opcoes.indentacao {
                    saida.push(' ');
                }
                saida.push_str(&texto);
            }
            saida.push('\n');
        }
        (saida, linhas)
    }
}
