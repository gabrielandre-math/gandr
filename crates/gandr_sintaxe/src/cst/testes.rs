use super::*;
use crate::analisar;

/// Confere a árvore inteira: texto igual à fonte, filhos contíguos, nós não
/// vazios que começam e terminam em token significativo.
pub(crate) fn conferir(fonte: &str, cst: &Cst) {
    assert_eq!(cst.texto(), fonte, "a árvore perdeu texto");
    let raiz = cst.raiz();
    assert_eq!(raiz.tipo(), TipoSintaxe::Arquivo);
    assert_eq!(
        raiz.intervalo(),
        gandr_diagnosticos::Span::new(0, fonte.len())
    );
    for no in raiz.descendentes() {
        let s = no.intervalo();
        assert_eq!(
            no.texto(),
            &fonte[s.inicio as usize..s.fim as usize],
            "{no:?}"
        );
        let mut pos = s.inicio;
        for f in no.filhos_e_tokens() {
            assert_eq!(f.intervalo().inicio, pos, "filhos não contíguos em {no:?}");
            pos = f.intervalo().fim;
            if let ElementoSintaxe::No(n) = &f {
                assert_eq!(n.pai().as_ref(), Some(&no));
            }
        }
        assert_eq!(pos, s.fim);
        if no.tipo() != TipoSintaxe::Arquivo {
            assert!(s.fim > s.inicio, "nó vazio {no:?}");
            assert!(!no.primeiro_token().unwrap().eh_trivia(), "{no:?}");
            assert!(!no.ultimo_token().unwrap().eh_trivia(), "{no:?}");
            assert!(no.tipo().eh_no());
        }
    }
    for t in cst.tokens() {
        assert!(!t.tipo().eh_no());
        assert!(!t.texto().is_empty());
    }
}

fn cst(fonte: &str) -> Cst {
    let (c, _) = analisar_cst(fonte);
    conferir(fonte, &c);
    c
}

const AMOSTRA: &str = "\
#nível poo
// comentário do arquivo

/// Soma dois números.
função somar(a: inteiro, b: inteiro = 2): inteiro {
    retorna a + b * (a - 1) // conta
}

classe Ponto {
    x: real
    y: real = 0.0
    norma(): real { retorna (x ** 2 + y ** 2) ** 0.5 }
}

var mapa: Dicionario<texto, Lista<inteiro>> = {:}
var v = [1, 2, 3]; escreva(v[0], \"oi ${v[1]}\")
se v.tamanho() > 1 { escreva(\"muitos\") } senão { /* nada */ }
escolha v[0] {
    caso 1, 2: escreva(`a`)
    padrão: sustar
}
para cada x em v { continua }
";

#[test]
fn ida_e_volta_sem_perdas() {
    for fonte in [
        "",
        "\n\n",
        "   ",
        "// só um comentário",
        "/* bloco */",
        "/* não fechado",
        "\"texto não fechado\nvar x = 1",
        "var x = 1 § 2",
        "var é = \u{201c}x\u{201d}",
        "\u{feff}var x = 1;\r\nescreva(x);\r\n",
        "escreva(\"${\")",
        "escreva(\"${1 +}\")",
        "função f(a, {",
        "classe A {",
        "}}} var",
        "se x { senão }",
        "var x: Lista<Lista<inteiro>>= [];",
        "a?.b.c()?.d",
        "x => x * 2;\n(a, b) => { retorna a; };\n",
        "medir { var x = 1; };\ncontar operações(n) para n em [10] { }\n",
        AMOSTRA,
    ] {
        cst(fonte);
    }
}

#[test]
fn ida_e_volta_de_cada_prefixo() {
    // Cortes no meio de qualquer construção: a árvore nunca perde texto.
    let mut cortes: Vec<usize> = (0..=AMOSTRA.len())
        .filter(|&i| AMOSTRA.is_char_boundary(i))
        .collect();
    cortes.dedup();
    for i in cortes {
        cst(&AMOSTRA[..i]);
        cst(&AMOSTRA[i..]);
    }
}

#[test]
fn ida_e_volta_com_trechos_apagados() {
    // Gerador pseudoaleatório simples (sem dependências): apaga um trecho.
    let mut semente: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut proximo = || {
        semente ^= semente << 13;
        semente ^= semente >> 7;
        semente ^= semente << 17;
        semente
    };
    let limites: Vec<usize> = (0..=AMOSTRA.len())
        .filter(|&i| AMOSTRA.is_char_boundary(i))
        .collect();
    for _ in 0..300 {
        let a = limites[(proximo() as usize) % limites.len()];
        let b = limites[(proximo() as usize) % limites.len()];
        let (a, b) = (a.min(b), a.max(b));
        let fonte = format!("{}{}", &AMOSTRA[..a], &AMOSTRA[b..]);
        cst(&fonte);
    }
}

#[test]
fn a_ast_e_os_diagnosticos_nao_mudam() {
    for fonte in [AMOSTRA, "função f(a, {", "var x = 1 § 2", "classe A { 1 }"] {
        let (r, _) = analisar_com_cst(fonte);
        let normal = analisar(fonte);
        assert_eq!(
            format!("{:?}", r.programa),
            format!("{:?}", normal.programa)
        );
        assert_eq!(r.diagnosticos, normal.diagnosticos);
        assert_eq!(r.proximo_id, normal.proximo_id);
    }
}

#[test]
fn nos_das_construcoes_principais() {
    let c = cst(AMOSTRA);
    let tipos: Vec<TipoSintaxe> = c.raiz().descendentes().iter().map(|n| n.tipo()).collect();
    for t in [
        TipoSintaxe::Diretiva,
        TipoSintaxe::DeclFuncao,
        TipoSintaxe::ListaParametros,
        TipoSintaxe::Parametro,
        TipoSintaxe::Tipo,
        TipoSintaxe::Bloco,
        TipoSintaxe::ComandoRetorna,
        TipoSintaxe::ExprBinaria,
        TipoSintaxe::ExprParenteses,
        TipoSintaxe::DeclClasse,
        TipoSintaxe::Campo,
        TipoSintaxe::Metodo,
        TipoSintaxe::DeclVar,
        TipoSintaxe::ExprDicionario,
        TipoSintaxe::ExprVetor,
        TipoSintaxe::ComandoExpr,
        TipoSintaxe::ExprChamada,
        TipoSintaxe::ListaArgumentos,
        TipoSintaxe::ExprIndice,
        TipoSintaxe::ExprInterpolacao,
        TipoSintaxe::ComandoSe,
        TipoSintaxe::ExprComparacao,
        TipoSintaxe::ExprMembro,
        TipoSintaxe::ComandoEscolha,
        TipoSintaxe::CasoEscolha,
        TipoSintaxe::ComandoSustar,
        TipoSintaxe::ComandoPara,
        TipoSintaxe::ComandoContinua,
    ] {
        assert!(tipos.contains(&t), "faltou um nó {t:?}");
    }
    // o comentário de bloco dentro do `senão` fica no bloco
    let comentario = c
        .tokens()
        .into_iter()
        .find(|t| t.texto() == "/* nada */")
        .unwrap();
    assert_eq!(comentario.tipo(), TipoSintaxe::ComentarioBloco);
    assert_eq!(comentario.pai().tipo(), TipoSintaxe::Bloco);
}

#[test]
fn erros_viram_nos_de_erro_sem_perder_texto() {
    let fonte = "var x = 1\nvar = 2 3\nescreva(x)\n";
    let (c, diags) = analisar_cst(fonte);
    assert!(!diags.is_empty());
    conferir(fonte, &c);
    let filhos: Vec<TipoSintaxe> = c.raiz().filhos().iter().map(|n| n.tipo()).collect();
    assert_eq!(
        filhos,
        [
            TipoSintaxe::DeclVar,
            TipoSintaxe::Erro,
            TipoSintaxe::ComandoExpr
        ]
    );
    assert_eq!(c.raiz().filhos()[1].texto(), "var = 2 3");
}

#[test]
fn navegacao_pai_filhos_e_tokens() {
    let fonte = "função f(a: inteiro) {\n    retorna a + 1;\n}\n";
    let c = cst(fonte);
    let f = c.raiz().filho(TipoSintaxe::DeclFuncao).unwrap();
    assert_eq!(f.pai(), Some(c.raiz()));
    let params = f.filho(TipoSintaxe::ListaParametros).unwrap();
    assert_eq!(params.texto(), "(a: inteiro)");
    let p = params.filho(TipoSintaxe::Parametro).unwrap();
    assert_eq!(p.texto(), "a: inteiro");
    let textos: Vec<String> = p.tokens().iter().map(|t| t.texto().to_string()).collect();
    assert_eq!(textos, ["a", ":", " ", "inteiro"]);
    let bloco = f.filho(TipoSintaxe::Bloco).unwrap();
    let ret = bloco.filho(TipoSintaxe::ComandoRetorna).unwrap();
    let soma = ret.filho(TipoSintaxe::ExprBinaria).unwrap();
    assert_eq!(soma.texto(), "a + 1");
    let cadeia: Vec<TipoSintaxe> = soma.ancestrais().iter().map(|n| n.tipo()).collect();
    assert_eq!(
        cadeia,
        [
            TipoSintaxe::ExprBinaria,
            TipoSintaxe::ComandoRetorna,
            TipoSintaxe::Bloco,
            TipoSintaxe::DeclFuncao,
            TipoSintaxe::Arquivo
        ]
    );
    // irmãos
    match ret.irmao_anterior() {
        Some(ElementoSintaxe::Token(t)) => assert_eq!(t.texto(), "    "),
        outro => panic!("{outro:?}"),
    }
    match ret.irmao_seguinte() {
        Some(ElementoSintaxe::Token(t)) => assert_eq!(t.tipo(), TipoSintaxe::QuebraLinha),
        outro => panic!("{outro:?}"),
    }
    assert_eq!(f.primeiro_token().unwrap().texto(), "função");
    assert_eq!(f.ultimo_token().unwrap().texto(), "}");
}

#[test]
fn proximo_e_anterior_percorrem_o_arquivo_todo() {
    let c = cst(AMOSTRA);
    let todos = c.tokens();
    let mut t = todos.first().cloned();
    let mut ida = Vec::new();
    while let Some(x) = t {
        t = x.proximo_token();
        ida.push(x);
    }
    assert_eq!(ida, todos);
    let mut t = todos.last().cloned();
    let mut volta = Vec::new();
    while let Some(x) = t {
        t = x.token_anterior();
        volta.push(x);
    }
    volta.reverse();
    assert_eq!(volta, todos);
}

#[test]
fn trivia_antes_e_depois() {
    let fonte = "var a = 1 // um\n\n// sobre b\n  var b = 2 /* fim */\n";
    let c = cst(fonte);
    let um = c.token_em(8).unwrap();
    assert_eq!(um.texto(), "1");
    let depois: Vec<String> = um
        .trivia_depois()
        .iter()
        .map(|t| t.texto().to_string())
        .collect();
    assert_eq!(depois, [" ", "// um"]);
    let var_b = c
        .tokens()
        .into_iter()
        .filter(|t| t.texto() == "var")
        .nth(1)
        .unwrap();
    let antes: Vec<String> = var_b
        .trivia_antes()
        .iter()
        .map(|t| t.texto().to_string())
        .collect();
    assert_eq!(antes, ["\n", "// sobre b", "\n", "  "]);
    // a primeira palavra do arquivo não tem trivia antes
    assert!(c.token_em(0).unwrap().trivia_antes().is_empty());
    let dois = c.token_em(c.texto().find('2').unwrap() as u32).unwrap();
    let depois: Vec<String> = dois
        .trivia_depois()
        .iter()
        .map(|t| t.texto().to_string())
        .collect();
    assert_eq!(depois, [" ", "/* fim */"]);
}

#[test]
fn trivia_antes_e_depois_nao_se_repetem() {
    // juntando trivia_antes, o token e trivia_depois de cada token significativo,
    // cada pedaço do arquivo aparece no máximo uma vez, em ordem
    let c = cst(AMOSTRA);
    let mut fim = 0u32;
    for t in c.tokens().iter().filter(|t| !t.eh_trivia()) {
        for x in t
            .trivia_antes()
            .iter()
            .chain(std::iter::once(t))
            .chain(t.trivia_depois().iter())
        {
            assert!(x.intervalo().inicio >= fim, "{x:?} repetido");
            fim = x.intervalo().fim;
        }
    }
}

#[test]
fn token_e_no_sob_uma_posicao() {
    let fonte = "escreva(total + 1)\n";
    let c = cst(fonte);
    // no meio do nome
    assert_eq!(c.token_em(10).unwrap().texto(), "total");
    assert_eq!(c.no_em(10).tipo(), TipoSintaxe::ExprNome);
    // logo depois do nome, antes do espaço: o cursor ainda está no nome
    assert_eq!(c.token_em(13).unwrap().texto(), " ");
    assert_eq!(c.token_sob_cursor(13).unwrap().texto(), "total");
    // no fim do arquivo
    assert_eq!(c.token_em(fonte.len() as u32).unwrap().texto(), "\n");
    assert!(c.token_em(fonte.len() as u32 + 1).is_none());
    // menor nó que cobre um trecho
    assert_eq!(c.no_que_cobre(8, 17).tipo(), TipoSintaxe::ExprBinaria);
    assert_eq!(c.no_que_cobre(7, 18).tipo(), TipoSintaxe::ListaArgumentos);
    assert_eq!(c.no_que_cobre(0, 19).tipo(), TipoSintaxe::Arquivo);
}

#[test]
fn tokens_iguais_sao_compartilhados() {
    let c = cst("f(1)\nf(1)\n");
    let abre: Vec<TokenSintaxe> = c
        .tokens()
        .into_iter()
        .filter(|t| t.tipo() == TipoSintaxe::AbreParen)
        .collect();
    assert_eq!(abre.len(), 2);
    assert_ne!(abre[0], abre[1]);
    let verdes: Vec<_> = c
        .raiz()
        .descendentes()
        .iter()
        .filter(|n| n.tipo() == TipoSintaxe::ListaArgumentos)
        .map(|n| n.verde().filhos()[0].clone())
        .collect();
    match (&verdes[0], &verdes[1]) {
        (ElementoVerde::Token(a), ElementoVerde::Token(b)) => {
            assert!(std::rc::Rc::ptr_eq(a, b))
        }
        outro => panic!("{outro:?}"),
    }
}

#[test]
fn despejo_textual() {
    let c = cst("var x = -1 // a\n");
    assert_eq!(
        c.despejar(),
        "\
Arquivo@0..16
  DeclVar@0..10
    PalavraVar@0..3 \"var\"
    Espaco@3..4 \" \"
    Nome@4..5 \"x\"
    Espaco@5..6 \" \"
    Atribui@6..7 \"=\"
    Espaco@7..8 \" \"
    ExprUnaria@8..10
      Menos@8..9 \"-\"
      ExprLiteral@9..10
        Inteiro@9..10 \"1\"
  Espaco@10..11 \" \"
  ComentarioLinha@11..15 \"// a\"
  QuebraLinha@15..16 \"\\n\"
"
    );
}

#[test]
fn modo_sem_perdas_do_lexador_nao_muda_os_tokens() {
    for fonte in [AMOSTRA, "var x = 1 § 2\n\n\n// c\n", "/* aberto"] {
        let (t1, d1) = crate::lexer::tokenizar(fonte, 0);
        let (t2, trivia, d2) = crate::lexer::tokenizar_com_trivia(fonte, 0);
        assert_eq!(t1, t2);
        assert_eq!(d1, d2);
        // cada quebra de linha vira uma trivia, mesmo as seguidas
        let quebras = trivia
            .iter()
            .filter(|t| t.tipo == crate::lexer::TipoTrivia::QuebraLinha)
            .count();
        assert_eq!(
            quebras,
            fonte.matches('\n').count() - comentarios_com_quebra(fonte)
        );
    }
}

/// Quebras de linha dentro de comentários de bloco não são trivia própria.
fn comentarios_com_quebra(fonte: &str) -> usize {
    let (_, trivia, _) = crate::lexer::tokenizar_com_trivia(fonte, 0);
    trivia
        .iter()
        .filter(|t| t.tipo == crate::lexer::TipoTrivia::ComentarioBloco)
        .map(|t| {
            fonte[t.span.inicio as usize..t.span.fim as usize]
                .matches('\n')
                .count()
        })
        .sum()
}
