use gandr_semantica::{verificar, Contexto, Tipo};

fn codigos(fonte: &str) -> Vec<String> {
    let r = gandr_sintaxe::analisar(fonte);
    assert!(
        r.diagnosticos.is_empty(),
        "erro de sintaxe: {:?}",
        r.diagnosticos
    );
    let mut ctx = Contexto::new();
    let a = verificar(&r.programa, &mut ctx);
    a.diagnosticos
        .iter()
        .map(|d| d.codigo.to_string())
        .collect()
}

fn sem_erros(fonte: &str) {
    let c = codigos(fonte);
    assert!(
        c.is_empty(),
        "esperava nenhum diagnóstico, veio {c:?}\n{fonte}"
    );
}

fn tem(fonte: &str, codigo: &str) {
    let c = codigos(fonte);
    assert!(
        c.iter().any(|x| x == codigo),
        "esperava {codigo}, veio {c:?}\n{fonte}"
    );
}

fn tipo_global(fonte: &str, nome: &str) -> Tipo {
    let r = gandr_sintaxe::analisar(fonte);
    let mut ctx = Contexto::new();
    let a = verificar(&r.programa, &mut ctx);
    assert!(
        a.diagnosticos.iter().all(|d| !d.eh_erro()),
        "{:?}",
        a.diagnosticos
    );
    ctx.tipo_global(nome).unwrap()
}

#[test]
fn programa_de_algoritmos1() {
    sem_erros(
        r#"#nível algoritmos1
var n = leia.inteiro("Quantos números? ");
var soma = 0;
para i de 1 até n {
    soma += leia.inteiro("Número ${i}: ");
}
escreva("Média: ${formatar(soma / n, casas: 2)}");
"#,
    );
}

#[test]
fn inferencia_basica() {
    assert_eq!(tipo_global("var x = 1;\nescreva(x);", "x"), Tipo::Inteiro);
    assert_eq!(
        tipo_global("var v = [1, 2.5];\nescreva(v);", "v").to_string(),
        "real[]"
    );
    assert_eq!(
        tipo_global("var v: inteiro[] = [];\nescreva(v);", "v").to_string(),
        "inteiro[]"
    );
    assert_eq!(
        tipo_global("função f(a: inteiro) { retorna a * 2; }", "f").to_string(),
        "função(inteiro): inteiro"
    );
    assert_eq!(
        tipo_global("var d = {\"a\": 1};\nescreva(d);", "d").to_string(),
        "dicionário<texto, inteiro>"
    );
}

#[test]
fn erros_de_tipo_com_codigo() {
    tem("var x: inteiro = 2.5;\nescreva(x);", "E2003");
    tem("escreva(\"total: \" + 3);", "E2001");
    tem("var x = 1;\nse x { escreva(x); }", "E2010");
    tem("escreva(1 == \"1\");", "E2005");
    tem("escreva(idade);", "E2101");
    tem("var x;\nescreva(x);", "E2021");
    tem("const c = 1;\nc = 2;", "E2020");
    tem("para i de 1 até 3 { i = 5; }", "E2020");
    tem(
        "função f(): inteiro { se verdadeiro { retorna 1; } }",
        "E2017",
    );
    tem("função f(a: inteiro) {}\nf(\"x\");", "E2002");
    tem("função f(a: inteiro) {}\nf();", "E2006");
    tem("função f(a: inteiro) {}\nf(1, 2);", "E2006");
    tem("escreva(tamanho(5));", "E2002");
    tem("var v = [1, \"a\"];", "E2015");
    tem("var t = (1, 2);\nescreva(t[0]);", "E2012");
    tem("var s = \"oi\";\nescreva(s.maiusculoo());", "E2009");
}

#[test]
fn chamadas_com_nome_e_padrao() {
    sem_erros("função saudar(nome: texto, saudacao: texto = \"Olá\") { escreva(\"${saudacao}, ${nome}\"); }\nsaudar(\"Ana\");\nsaudar(\"Bia\", saudacao: \"Oi\");");
    sem_erros("escreva(1, 2, 3, separador: \", \", fim: \"\");");
    tem("função f(a: inteiro) {}\nf(b: 1);", "E2007");
}

#[test]
fn niveis_bloqueiam_recursos() {
    tem(
        "#nível algoritmos1\nvar d = {\"a\": 1};\nescreva(d);",
        "E2050",
    );
    tem(
        "#nível algoritmos1\nvar m = [[1], [2]];\nescreva(m);",
        "E2050",
    );
    tem("#nível algoritmos1\nfunção f(n: inteiro): inteiro { retorna n == 0 ? 1 : n * f(n - 1); }\nescreva(f(3));", "E2050");
    sem_erros("#nível algoritmos2\nfunção f(n: inteiro): inteiro { retorna n == 0 ? 1 : n * f(n - 1); }\nescreva(f(3));");
    tem(
        "#nível algoritmos2\nvar x: qualquer = 1;\nescreva(x);",
        "E2050",
    );
}

#[test]
fn recursao_sem_tipo_de_retorno() {
    tem(
        "função f(n: inteiro) { retorna n == 0 ? 1 : n * f(n - 1); }",
        "E2023",
    );
}

#[test]
fn ordem_superior_e_lambdas() {
    sem_erros("var v = [3, 1, 2];\nvar dobro = v.mapear((x) => x * 2);\nescreva(dobro.somar());");
    sem_erros("var v = [3, 1, 2];\nescreva(v.filtrar(x => x > 1).tamanho());");
    sem_erros("var v = [\"b\", \"a\"];\nv.ordenar();\nescreva(v.juntar(\", \"));");
    assert_eq!(
        tipo_global(
            "var v = [1, 2];\nvar t = v.mapear(x => \"${x}\");\nescreva(t);",
            "t"
        )
        .to_string(),
        "texto[]"
    );
    assert_eq!(
        tipo_global(
            "var s = reduzir([1, 2, 3], (a, b) => a + b, 0);\nescreva(s);",
            "s"
        ),
        Tipo::Inteiro
    );
}

#[test]
fn opcionais() {
    sem_erros("var i = [1, 2].índice(2);\nescreva(i ?? -1);");
    tem(
        "var i = [1, 2].índice(2);\nvar j: inteiro = i;\nescreva(j);",
        "E2003",
    );
    sem_erros("var x: texto? = nulo;\nx = \"a\";\nescreva(x!);");
}

#[test]
fn capturas_sao_marcadas() {
    let fonte = "função contador() {\n var n = 0;\n retorna () => { n += 1;\n retorna n; };\n}\nescreva(contador()());";
    let r = gandr_sintaxe::analisar(fonte);
    let mut ctx = Contexto::new();
    let a = verificar(&r.programa, &mut ctx);
    assert!(
        a.diagnosticos.iter().all(|d| !d.eh_erro()),
        "{:?}",
        a.diagnosticos
    );
    assert_eq!(a.capturadas.len(), 1);
}

#[test]
fn avisos_didaticos() {
    tem("função f() { var nao_usada = 1; }", "W0101");
    tem("para i de 10 até 1 { escreva(i); }", "W0103");
    tem("função f(): inteiro { retorna 1;\n escreva(2); }", "W0104");
    tem("var a = 0.1;\nescreva(a == 0.3);", "D0001");
    sem_erros("var _ignorada = 1;");
}

#[test]
fn verificacoes_seguidas_nao_herdam_marcas() {
    // O editor web verifica um programa atrás do outro na mesma thread. Um `escolha` completo num
    // programa não pode fazer outro, na mesma posição, parecer completo.
    let completo = "enumeração Naipe { Copas, Espadas, Ouros, Paus }\n\nfunção cor(n: Naipe): texto {\n    escolha n {\n        caso Naipe.Copas, Naipe.Ouros: retorna \"vermelho\";\n        caso Naipe.Espadas, Naipe.Paus: retorna \"preto\";\n    }\n}\n\nescreva(cor(Naipe.Ouros));\n";
    let incompleto = "enumeração Sinal { Verde, Amarelo, Vermelho }\n\nfunção ação(s: Sinal): texto {\n    escolha s {\n        caso Sinal.Verde: retorna \"siga\";\n        caso Sinal.Vermelho: retorna \"pare\";\n    }\n}\n\nescreva(ação(Sinal.Verde));\n";
    tem(incompleto, "E2017");
    let c = codigos(completo);
    assert!(!c.iter().any(|x| x == "E2017"), "{c:?}");
    tem(incompleto, "E2017");
}
