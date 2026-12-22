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
escreva("Média: ${formatar(real(soma) / n, casas: 2)}");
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
        "dicionario<texto, inteiro>"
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

fn analise(fonte: &str) -> gandr_semantica::Analise {
    let r = gandr_sintaxe::analisar(fonte);
    assert!(r.diagnosticos.is_empty(), "{:?}", r.diagnosticos);
    let mut ctx = Contexto::new();
    verificar(&r.programa, &mut ctx)
}

#[test]
fn tipos_com_tamanho_sao_apelidos() {
    assert_eq!(
        tipo_global("var b: byte = 1;\nescreva(b);", "b"),
        Tipo::Inteiro
    );
    assert_eq!(
        tipo_global("var f: float = 1.5;\nescreva(f);", "f"),
        Tipo::Real
    );
    assert_eq!(
        tipo_global("var v: short[] = [1, 2];\nescreva(v);", "v"),
        Tipo::Vetor(Box::new(Tipo::Inteiro))
    );
    // inteiro e int se misturam como no C# (com a faixa conferida na execução)
    sem_erros("var i: inteiro = 5;\nvar n: int = i;\nvar b: byte = n;\nescreva(b + i);");
    sem_erros("var r: real = 0.5;\nvar f: float = r;\nvar d: double = f;\nescreva(d);");
}

#[test]
fn constante_fora_da_faixa_e_e2105() {
    for fonte in [
        "var b: byte = 256;\nescreva(b);",
        "var b: byte = -1;\nescreva(b);",
        "var s: sbyte = 128;\nescreva(s);",
        "var s: short = -32769;\nescreva(s);",
        "var u: ushort = 65536;\nescreva(u);",
        "var i: int = 2147483648;\nescreva(i);",
        "var u: uint = -1;\nescreva(u);",
        "var f: float = 1e39;\nescreva(f);",
        "var v: byte[] = [1, 2, 300];\nescreva(v);",
        "função f(b: byte) { escreva(b); }\nf(999);",
        "função g(): short { retorna 40000; }\nescreva(g());",
        "classe P { x: byte = 300; }\nescreva(novo P().x);",
        "escreva(int(3000000000));",
    ] {
        tem(fonte, "E2105");
    }
    // nos limites, nada
    sem_erros(
        "var a: byte = 255;\nvar b: sbyte = -128;\nvar c: uint = 4294967295;\nescreva(a, b, c);",
    );
    // long e double não têm faixa menor que inteiro e real
    sem_erros("var l: long = 9223372036854775807;\nvar d: double = 1e300;\nescreva(l, d);");
}

#[test]
fn float_com_casas_demais_e_w0114() {
    tem("var f: float = 3.14159265358979;\nescreva(f);", "W0114");
    sem_erros("var f: float = 0.5;\nvar g: float = 1.25;\nescreva(f, g);");
}

#[test]
fn valores_calculados_ficam_para_a_execucao() {
    // contas, incremento e atribuição composta são marcados para conferir
    let a = analise("var b: byte = 0;\nvar n = 300;\nb = n;\nb += 1;\nb++;\nescreva(b);");
    assert!(
        a.diagnosticos.iter().all(|d| !d.eh_erro()),
        "{:?}",
        a.diagnosticos
    );
    assert!(!a.faixas_alvo.is_empty());
    // um valor que já vem de um byte não é conferido de novo
    let a = analise("var a: byte = 1;\nvar b: byte = a;\nescreva(b);");
    assert!(a.faixas_valor.is_empty(), "{:?}", a.faixas_valor);
    // um byte cabe num int sem conferir
    let a = analise("var a: byte = 1;\nvar b: int = a;\nescreva(b);");
    assert!(a.faixas_valor.is_empty(), "{:?}", a.faixas_valor);
}

#[test]
fn limites_dos_tipos_com_tamanho() {
    assert_eq!(
        tipo_global("var m = int.máximo;\nescreva(m);", "m"),
        Tipo::Inteiro
    );
    assert_eq!(
        tipo_global("var m = float.mínimo;\nescreva(m);", "m"),
        Tipo::Real
    );
    tem("var x: Byte = 1;\nescreva(x);", "E2013");
}

#[test]
fn objetos_da_biblioteca_tem_tipo() {
    use gandr_semantica::nativas::Receptor;
    let abrir = "importar arquivos;\nvar f = arquivos.abrir(\"a.txt\");\nescreva(f);";
    assert_eq!(tipo_global(abrir, "f"), Tipo::Nativo(Receptor::Arquivo));
    let r = "var r = regex(\"\\\\d+\");\nescreva(r);";
    assert_eq!(tipo_global(r, "r"), Tipo::Nativo(Receptor::Regex));
    let lit = "var r = r/\\d+/;\nescreva(r);";
    assert_eq!(tipo_global(lit, "r"), Tipo::Nativo(Receptor::Regex));
    let m = "var m = \"a1\".buscar(\"\\\\d\");\nescreva(m);";
    assert_eq!(
        tipo_global(m, "m"),
        Tipo::Opcional(Box::new(Tipo::Nativo(Receptor::Correspondencia)))
    );
    // a anotação aceita o nome do objeto, com ou sem acento
    sem_erros("importar arquivos;\nvar f: Arquivo = arquivos.abrir(\"a.txt\");\nf.fechar();");
    sem_erros("importar tempo;\nvar d: Duração = tempo.duração(horas: 1);\nescreva(d);");
}

#[test]
fn metodos_da_biblioteca_sao_conferidos() {
    let base = "importar arquivos;\nvar f = arquivos.abrir(\"a.txt\", \"e\");\n";
    // aridade
    tem(&format!("{base}f.escrever(1, 2);"), "E2006");
    // método que não existe
    tem(&format!("{base}f.escreve(1);"), "E2009");
    // o retorno tem tipo: lerLinha devolve texto
    tem(&format!("{base}var n: inteiro = f.lerTudo();"), "E2003");
    // tendo aceita objetos com finalizar()
    sem_erros("importar arquivos;\ntendo arquivos.abrir(\"a.txt\") como f {\n    escreva(f.lerTudo());\n}");
    // um objeto sem finalizar() não serve ao tendo
    tem(
        "var r = regex(\"a\");\ntendo r como x {\n    escreva(x);\n}",
        "E2009",
    );
}

#[test]
fn correspondencia_pode_ser_nula() {
    let m = "var m = \"a1\".buscar(\"\\\\d\");\n";
    tem(&format!("{m}escreva(m.texto());"), "E2009");
    sem_erros(&format!("{m}escreva(m!.texto());"));
    sem_erros(&format!("{m}se m != nulo {{\n    escreva(m.texto());\n}}"));
}

#[test]
fn tabela_series_campos_e_comparacoes() {
    let t = "importar dados;\nvar t = dados.tabela({\"a\": [1, 2]});\n";
    sem_erros(&format!(
        "{t}var s = t[\"a\"];\nescreva(s.soma(), t[0][\"a\"], t[[\"a\"]]);\nt[\"b\"] = [3, 4];\npara cada linha em t {{\n    escreva(linha[\"a\"]);\n}}"
    ));
    tem(&format!("{t}t[0] = [1];"), "E2012");
    tem("var r = regex(\"a\");\nescreva(r[0]);", "E2012");
    // campos da resposta
    sem_erros("importar rede;\nfunção f(r: Resposta): inteiro {\n    se r.ok {\n        escreva(r.corpo);\n    }\n    retornar r.estado;\n}\nescreva(f);");
    tem(
        "importar rede;\nfunção f(r: Resposta): texto {\n    retornar r.estado;\n}\nescreva(f);",
        "E2004",
    );
    // datas, durações e frações se comparam entre si
    sem_erros("importar tempo;\nvar a = tempo.duração(horas: 1);\nvar b = tempo.duração(horas: 2);\nescreva(a < b);");
    tem("importar tempo;\nvar a = tempo.duração(horas: 1);\nvar b = tempo.dataHora();\nescreva(a < b);", "E2005");
}

#[test]
fn argumentos_espalhados() {
    let soma = "função soma(...n: inteiro[]): inteiro { retorna n.tamanho(); }\n";
    let rotulo = "função rotulo(p: texto, ...r: texto[]): texto { retorna p + r.juntar(\"\"); }\n";
    sem_erros(&format!(
        "{soma}var v = [1, 2];\nescreva(soma(...v), soma(...[]));"
    ));
    sem_erros(&format!("{rotulo}escreva(rotulo(\"a\", ...[\"b\"]));"));
    sem_erros("var v = [1, 2];\nescreva(...v, separador: \"-\");\nescreva(máximo(...v));\nv.adicionar(...[3]);");
    sem_erros("escreva(\"{} {}\".formatar(...[\"a\", \"b\"]));");
    // o tipo do elemento vale para a lista inteira
    tem(&format!("{soma}var t = [\"a\"];\nsoma(...t);"), "E2002");
    // sem variádico, com valores soltos antes, dois `...`, antes dos comuns
    tem("função f(a: inteiro) {}\nf(...[1]);", "E2007");
    tem(&format!("{soma}soma(1, ...[2]);"), "E2007");
    tem(&format!("{soma}soma(...[1], ...[2]);"), "E2007");
    tem(&format!("{soma}soma(...[1], 2);"), "E2007");
    tem(&format!("{rotulo}rotulo(...[\"a\"]);"), "E2007");
    tem(&format!("{rotulo}rotulo(p: \"a\", ...[\"b\"]);"), "E2007");
    tem("var v = [1];\nescreva(máximo(...v, 2));", "E2007");
    tem("var v = [1];\nescreva(v.tamanho(...v));", "E2007");
}
