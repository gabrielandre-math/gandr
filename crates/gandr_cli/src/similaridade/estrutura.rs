//! Comparação pela estrutura da árvore sintática.
//!
//! A árvore de cada resposta é percorrida em pré-ordem e vira uma sequência
//! de rótulos de nós normalizados: nomes, literais, tipos anotados e posições
//! não entram. Além disso, formas equivalentes viram a mesma sequência:
//!
//! - todo laço vira `laço`, e `para i de a até b passo p { ... }` é escrito
//!   como `var i = a; enquanto i <= b { ...; i += p }`, então trocar `para`
//!   por `enquanto` (ou por `para (inicio; cond; passo)`) não esconde a cópia;
//! - `x += e`, `x = x + e` e `x++` dão a mesma atribuição;
//! - `<`, `<=`, `>` e `>=` viram a mesma comparação de ordem.
//!
//! Cada função, método ou classe do topo é uma unidade separada, e o código
//! solto do topo é outra. As sequências de `K` rótulos dentro de cada unidade
//! formam um multiconjunto; a semelhança é o coeficiente de Dice entre os
//! multiconjuntos, que não muda quando as funções trocam de ordem.

use gandr_sintaxe::ast::*;
use std::collections::HashMap;

use super::tokens::resumo;

/// Rótulos em cada sequência comparada.
pub const K: usize = 5;

/// Os rótulos de uma resposta, por unidade.
#[derive(Debug, Clone, Default)]
pub struct Arvore {
    pub unidades: Vec<Vec<&'static str>>,
}

/// O multiconjunto das sequências de rótulos de uma resposta.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Perfil {
    pub contagem: HashMap<u64, u32>,
}

impl Perfil {
    pub fn total(&self) -> u64 {
        self.contagem.values().map(|c| *c as u64).sum()
    }

    /// Desconta as sequências que também estão em `base` (o código do professor).
    pub fn sem(&mut self, base: &Perfil) {
        for (h, c) in &base.contagem {
            if let Some(x) = self.contagem.get_mut(h) {
                *x = x.saturating_sub(*c);
            }
        }
        self.contagem.retain(|_, c| *c > 0);
    }
}

/// A árvore normalizada de `codigo`; `None` se o código não compila.
pub fn arvore(codigo: &str) -> Option<Arvore> {
    let r = gandr_sintaxe::analisar(codigo);
    if r.diagnosticos.iter().any(|d| d.eh_erro()) {
        return None;
    }
    let mut a = Arvore::default();
    let mut solto = Vec::new();
    for i in &r.programa.instrucoes {
        topo(i, &mut a, &mut solto);
    }
    if !solto.is_empty() {
        a.unidades.push(solto);
    }
    Some(a)
}

fn topo(i: &Instr, a: &mut Arvore, solto: &mut Vec<&'static str>) {
    match &i.tipo {
        InstrK::Funcao(f) => {
            let mut u = Vec::new();
            funcao(f, &mut u);
            a.unidades.push(u);
        }
        InstrK::Classe(c) => {
            let mut u = vec!["classe"];
            for m in &c.membros {
                match &m.k {
                    MembroK::Campo { valor, .. } => {
                        u.push("campo");
                        if let Some(v) = valor {
                            expr(v, &mut u);
                        }
                    }
                    MembroK::Metodo { funcao: f, .. } => {
                        let mut um = vec!["método"];
                        funcao(f, &mut um);
                        a.unidades.push(um);
                    }
                }
            }
            for v in &c.variantes {
                u.push("variante");
                u.extend(std::iter::repeat_n("campo", v.campos.len()));
            }
            a.unidades.push(u);
        }
        InstrK::Exportar(dentro) => topo(dentro, a, solto),
        InstrK::Modulo(_) | InstrK::ApelidoTipo { .. } | InstrK::Invalida => {}
        _ => instr(i, solto),
    }
}

fn funcao(f: &Funcao, s: &mut Vec<&'static str>) {
    s.push("função");
    for p in &f.params {
        s.push("parâmetro");
        if let Some(v) = &p.padrao {
            expr(v, s);
        }
    }
    match &f.corpo {
        CorpoFuncao::Bloco(b) => bloco(b, s),
        CorpoFuncao::Expr(e) => {
            s.push("retorna");
            expr(e, s);
        }
    }
}

fn bloco(b: &Bloco, s: &mut Vec<&'static str>) {
    s.push("{");
    for i in &b.instrucoes {
        instr(i, s);
    }
    s.push("}");
}

/// `bloco` com uma instrução a mais no fim (o passo dos laços `para`).
fn bloco_com(b: &Bloco, s: &mut Vec<&'static str>, fim: impl FnOnce(&mut Vec<&'static str>)) {
    s.push("{");
    for i in &b.instrucoes {
        instr(i, s);
    }
    fim(s);
    s.push("}");
}

fn alvo(a: &Alvo, s: &mut Vec<&'static str>) {
    match a {
        Alvo::Nome(_) => s.push("nome"),
        Alvo::Tupla(v, _) => {
            s.push("tupla");
            for x in v {
                alvo(x, s);
            }
        }
        Alvo::Vetor { itens, resto, .. } => {
            s.push("vetor");
            for x in itens {
                alvo(x, s);
            }
            if resto.is_some() {
                s.push("resto");
            }
        }
        Alvo::Registro(campos, _) => {
            s.push("registro");
            for _ in campos {
                s.push("nome");
            }
        }
    }
}

fn op_bin(o: &OpBin) -> &'static str {
    o.simbolo()
}

fn op_cmp(o: &OpCmp) -> &'static str {
    match o {
        OpCmp::Igual => "==",
        OpCmp::Diferente => "!=",
        OpCmp::Menor | OpCmp::MenorIgual | OpCmp::Maior | OpCmp::MaiorIgual => "ordem",
        OpCmp::Em | OpCmp::NaoEm => "em",
        OpCmp::Contem | OpCmp::NaoContem => "contém",
    }
}

/// `alvo op= valor`, a forma comum das atribuições com conta.
fn atribuicao(alvo_e: &Expr, op: &'static str, valor: &Expr, s: &mut Vec<&'static str>) {
    s.push("atribui");
    s.push(op);
    expr(alvo_e, s);
    expr(valor, s);
}

fn instr(i: &Instr, s: &mut Vec<&'static str>) {
    match &i.tipo {
        InstrK::Var { alvo: a, valor, .. } => {
            s.push("var");
            alvo(a, s);
            if let Some(v) = valor {
                expr(v, s);
            }
        }
        InstrK::Funcao(f) => funcao(f, s),
        InstrK::Expr(e) => expr(e, s),
        InstrK::Atribuicao {
            alvo: a, op, valor, ..
        } => match op {
            Some(o) => atribuicao(a, op_bin(o), valor, s),
            None => match &valor.tipo {
                ExprK::Binaria(o, esq, dir) if esq.mesma_forma(a) => {
                    atribuicao(a, op_bin(o), dir, s)
                }
                _ => {
                    s.push("atribui");
                    expr(a, s);
                    expr(valor, s);
                }
            },
        },
        InstrK::Incremento { alvo: a, delta } => {
            s.push("atribui");
            s.push(if *delta >= 0 { "+" } else { "-" });
            expr(a, s);
            s.push("literal");
        }
        InstrK::Se { cond, entao, senao } => {
            s.push("se");
            expr(cond, s);
            bloco(entao, s);
            if let Some(x) = senao {
                s.push("senão");
                instr(x, s);
            }
        }
        InstrK::Enquanto { cond, corpo, .. } => {
            s.push("laço");
            expr(cond, s);
            bloco(corpo, s);
        }
        InstrK::Fazer { corpo, cond, .. } | InstrK::Repita { corpo, cond, .. } => {
            s.push("laço");
            expr(cond, s);
            bloco(corpo, s);
        }
        InstrK::ParaNumerico {
            inicio,
            fim,
            passo,
            corpo,
            ..
        } => {
            // var i = inicio; enquanto i <= fim { corpo; i += passo }
            s.push("var");
            s.push("nome");
            expr(inicio, s);
            s.push("laço");
            s.extend(["comparação", "nome", "ordem"]);
            expr(fim, s);
            bloco_com(corpo, s, |s| {
                s.extend(["atribui", "+", "nome"]);
                match passo {
                    Some(p) => expr(p, s),
                    None => s.push("literal"),
                }
            });
        }
        InstrK::ParaCada {
            alvo: a,
            iteravel,
            corpo,
            ..
        } => {
            s.push("laço");
            s.push("cada");
            alvo(a, s);
            expr(iteravel, s);
            bloco(corpo, s);
        }
        InstrK::ParaC {
            inicio,
            cond,
            passo,
            corpo,
            ..
        } => {
            if let Some(x) = inicio {
                instr(x, s);
            }
            s.push("laço");
            match cond {
                Some(c) => expr(c, s),
                None => s.push("literal"),
            }
            bloco_com(corpo, s, |s| {
                if let Some(x) = passo {
                    instr(x, s);
                }
            });
        }
        InstrK::Escolha {
            valor,
            casos,
            padrao,
        } => {
            s.push("escolha");
            expr(valor, s);
            for c in casos {
                s.push("caso");
                for p in &c.padroes {
                    match p {
                        PadraoCaso::Valor(e) => expr(e, s),
                        PadraoCaso::Intervalo { inicio, fim, .. } => {
                            s.push("intervalo");
                            expr(inicio, s);
                            expr(fim, s);
                        }
                        PadraoCaso::Variante { .. } | PadraoCaso::Completo(_) => s.push("padrão"),
                    }
                }
                if let Some(g) = &c.guarda {
                    s.push("se");
                    expr(g, s);
                }
                bloco(&c.corpo, s);
            }
            if let Some(b) = padrao {
                s.push("padrão");
                bloco(b, s);
            }
        }
        InstrK::Produzir(e) => {
            s.push("produzir");
            expr(e, s);
        }
        InstrK::Retorna(e) => {
            s.push("retorna");
            if let Some(e) = e {
                expr(e, s);
            }
        }
        InstrK::Sustar(_) => s.push("sustar"),
        InstrK::SustarValor { valor, .. } => {
            s.push("sustar");
            expr(valor, s);
        }
        InstrK::Continua(_) => s.push("continua"),
        InstrK::Assercao { cond, mensagem } => {
            s.push("asserção");
            expr(cond, s);
            if let Some(m) = mensagem {
                expr(m, s);
            }
        }
        InstrK::Bloco(b) => bloco(b, s),
        InstrK::Classe(c) => {
            s.push("classe");
            for m in &c.membros {
                if let MembroK::Metodo { funcao: f, .. } = &m.k {
                    funcao(f, s);
                } else {
                    s.push("campo");
                }
            }
        }
        InstrK::Tente {
            corpo,
            pegues,
            senao,
            finalmente,
        } => {
            s.push("tente");
            bloco(corpo, s);
            for p in pegues {
                s.push("pegue");
                if let Some(f) = &p.filtro {
                    s.push("quando");
                    expr(f, s);
                }
                bloco(&p.corpo, s);
            }
            if let Some(b) = senao {
                s.push("senão");
                bloco(b, s);
            }
            if let Some(b) = finalmente {
                s.push("finalmente");
                bloco(b, s);
            }
        }
        InstrK::Falhar(e) => {
            s.push("falhar");
            expr(e, s);
        }
        InstrK::Tendo { valor, corpo, .. } => {
            s.push("tendo");
            expr(valor, s);
            bloco(corpo, s);
        }
        InstrK::Importar(_) => s.push("importar"),
        InstrK::Exportar(x) => instr(x, s),
        InstrK::SeVar {
            valor,
            entao,
            senao,
            ..
        } => {
            s.push("se");
            s.push("padrão");
            expr(valor, s);
            bloco(entao, s);
            if let Some(x) = senao {
                s.push("senão");
                instr(x, s);
            }
        }
        InstrK::EnquantoVar { valor, corpo, .. } => {
            s.push("laço");
            s.push("padrão");
            expr(valor, s);
            bloco(corpo, s);
        }
        InstrK::Externo(e) => {
            s.push("externo");
            for _ in &e.funcoes {
                s.push("função");
            }
        }
        InstrK::ApelidoTipo { .. } | InstrK::Modulo(_) | InstrK::Invalida => {}
    }
}

fn args(v: &[Arg], s: &mut Vec<&'static str>) {
    for a in v {
        expr(&a.valor, s);
    }
}

fn expr(e: &Expr, s: &mut Vec<&'static str>) {
    match &e.tipo {
        ExprK::Inteiro(_)
        | ExprK::Real(_)
        | ExprK::Texto(_)
        | ExprK::Caractere(_)
        | ExprK::Regex { .. }
        | ExprK::Grande(_)
        | ExprK::Logico(_)
        | ExprK::Nulo => s.push("literal"),
        ExprK::Interpolacao(partes) => {
            s.push("literal");
            for p in partes {
                if let ParteInterp::Expr { expr: x, .. } = p {
                    expr(x, s);
                }
            }
        }
        ExprK::Nome(_) | ExprK::Alvo => s.push("nome"),
        ExprK::Vetor(v) | ExprK::Tupla(v) | ExprK::Conjunto(v) => {
            s.push("coleção");
            for x in v {
                expr(x, s);
            }
        }
        ExprK::Dicionario(pares) => {
            s.push("dicionário");
            for (k, v) in pares {
                expr(k, s);
                expr(v, s);
            }
        }
        ExprK::Tarefa(x) => {
            s.push("tarefa");
            expr(x, s);
        }
        ExprK::Aguardar(x) => {
            s.push("aguardar");
            expr(x, s);
        }
        ExprK::Unaria(o, x) => {
            s.push(match o {
                OpUn::Neg => "neg",
                OpUn::Pos => "pos",
                OpUn::Nao => "não",
                OpUn::BitNao => "~",
            });
            expr(x, s);
        }
        ExprK::Binaria(o, a, b) => {
            s.push(op_bin(o));
            expr(a, s);
            expr(b, s);
        }
        ExprK::Comparacao(a, resto) => {
            s.push("comparação");
            expr(a, s);
            for (o, x, _) in resto {
                s.push(op_cmp(o));
                expr(x, s);
            }
        }
        ExprK::Logica(o, a, b) => {
            s.push(match o {
                OpLogico::E => "e",
                OpLogico::Ou => "ou",
            });
            expr(a, s);
            expr(b, s);
        }
        ExprK::Ternario(c, a, b) => {
            s.push("se");
            expr(c, s);
            expr(a, s);
            expr(b, s);
        }
        ExprK::Coalescencia(a, b) => {
            s.push("??");
            expr(a, s);
            expr(b, s);
        }
        ExprK::Chamada { funcao: f, args: a } => {
            s.push("chamada");
            expr(f, s);
            args(a, s);
        }
        ExprK::Membro { objeto, .. } => {
            s.push("membro");
            expr(objeto, s);
        }
        ExprK::Indice(a, b) => {
            s.push("índice");
            expr(a, s);
            expr(b, s);
        }
        ExprK::Fatia {
            objeto,
            inicio,
            fim,
            passo,
        } => {
            s.push("fatia");
            expr(objeto, s);
            for x in [inicio, fim, passo].into_iter().flatten() {
                expr(x, s);
            }
        }
        ExprK::CampoTupla(x, _) | ExprK::Desembrulhar(x) | ExprK::TipoDe(x) => {
            s.push("campo");
            expr(x, s);
        }
        ExprK::Seguro { objeto, corpo } => {
            s.push("seguro");
            expr(objeto, s);
            expr(corpo, s);
        }
        ExprK::Lambda(f) => funcao(f, s),
        ExprK::Intervalo {
            inicio, fim, passo, ..
        } => {
            s.push("intervalo");
            expr(inicio, s);
            expr(fim, s);
            if let Some(p) = passo {
                expr(p, s);
            }
        }
        ExprK::Compreensao(c) => {
            s.push("compreensão");
            expr(&c.elemento, s);
            if let Some(v) = &c.valor {
                expr(v, s);
            }
            for cl in &c.clausulas {
                match cl {
                    Clausula::Para { alvo: a, iteravel } => {
                        s.push("laço");
                        alvo(a, s);
                        expr(iteravel, s);
                    }
                    Clausula::Se(x) => {
                        s.push("se");
                        expr(x, s);
                    }
                }
            }
        }
        ExprK::Laco { laco, senao } => {
            instr(laco, s);
            if let Some(x) = senao {
                s.push("senão");
                expr(x, s);
            }
        }
        ExprK::Novo { args: a, .. } => {
            s.push("novo");
            args(a, s);
        }
        ExprK::Super { .. } => s.push("super"),
        ExprK::ImportarDinamico(x) => {
            s.push("importar");
            expr(x, s);
        }
        ExprK::Eh { valor, .. } => {
            s.push("é");
            expr(valor, s);
        }
        ExprK::Invalida => {}
    }
}

/// O perfil (multiconjunto de sequências de `K` rótulos) de uma árvore.
pub fn perfil(a: &Arvore) -> Perfil {
    let mut contagem: HashMap<u64, u32> = HashMap::new();
    for u in &a.unidades {
        let hs: Vec<u64> = u.iter().map(|r| resumo(r)).collect();
        let janelas: Vec<&[u64]> = if hs.len() < K {
            vec![&hs[..]]
        } else {
            hs.windows(K).collect()
        };
        for j in janelas {
            if j.is_empty() {
                continue;
            }
            let h = j.iter().fold(0x51_7CC1_B727_220Au64, |a, x| {
                a.rotate_left(11) ^ x.wrapping_mul(0x9E37_79B9_7F4A_7C15)
            });
            *contagem.entry(h).or_insert(0) += 1;
        }
    }
    Perfil { contagem }
}

/// Coeficiente de Dice entre dois perfis (multiconjuntos), de 0 a 1.
pub fn semelhanca(a: &Perfil, b: &Perfil) -> f64 {
    let (ta, tb) = (a.total(), b.total());
    if ta == 0 || tb == 0 {
        return 0.0;
    }
    let comum: u64 = a
        .contagem
        .iter()
        .map(|(h, c)| (*c).min(*b.contagem.get(h).unwrap_or(&0)) as u64)
        .sum();
    (2 * comum) as f64 / (ta + tb) as f64
}

#[cfg(test)]
mod testes {
    use super::*;

    fn sem(a: &str, b: &str) -> f64 {
        semelhanca(&perfil(&arvore(a).unwrap()), &perfil(&arvore(b).unwrap()))
    }

    #[test]
    fn para_e_enquanto_dao_a_mesma_arvore() {
        let a = "var s = 0;\npara i de 1 até 10 {\n    s += i * i;\n}\nescreva(s);\n";
        let b =
            "var s = 0;\nvar i = 1;\nenquanto i <= 10 {\n    s = s + i * i;\n    i++;\n}\nescreva(s);\n";
        assert_eq!(arvore(a).unwrap().unidades, arvore(b).unwrap().unidades);
        assert!((sem(a, b) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn ordem_das_funcoes_nao_importa() {
        let f = "função f(n: inteiro): inteiro {\n    se n < 2 { retorna 1; }\n    retorna n * f(n - 1);\n}\n";
        let g = "função g(v: inteiro[]): inteiro {\n    var m = v[0];\n    para cada x em v { se x > m { m = x; } }\n    retorna m;\n}\n";
        assert!(
            (sem(
                &format!("{f}{g}escreva(f(3));\n"),
                &format!("{g}{f}escreva(f(3));\n")
            ) - 1.0)
                .abs()
                < 1e-9
        );
    }

    #[test]
    fn codigo_que_nao_compila_nao_tem_arvore() {
        assert!(arvore("var x = (").is_none());
    }
}
