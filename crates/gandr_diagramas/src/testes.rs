use super::*;

fn programa(fonte: &str) -> Programa {
    let r = gandr_sintaxe::analisar(fonte);
    assert!(
        !r.diagnosticos.iter().any(|d| d.eh_erro()),
        "{:?}",
        r.diagnosticos
    );
    r.programa
}

fn classes(fonte: &str) -> String {
    diagrama_classes(&programa(fonte), Formato::Mermaid)
}

fn fluxo(fonte: &str) -> String {
    fluxograma(&programa(fonte), None, Formato::Mermaid).unwrap()
}

#[test]
fn heranca_simples() {
    let m = classes("classe Animal { nome: texto; }\nclasse Gato herda Animal { }\n");
    assert!(m.contains("Animal <|-- Gato"), "{m}");
    assert!(m.contains("+nome: texto"), "{m}");
}

#[test]
fn composicao_agregacao_e_associacao_pelos_campos() {
    let m = classes(
        "classe Motor { }\n\
         classe Roda { }\n\
         classe Dono { }\n\
         classe Carro {\n\
             motor: Motor;\n\
             rodas: Roda[] = [];\n\
             dono: Dono?;\n\
             garagem: Garagem;\n\
             construtor(g: Garagem) {\n\
                 isto.motor = novo Motor();\n\
                 isto.garagem = g;\n\
             }\n\
         }\n\
         classe Garagem { }\n",
    );
    assert!(m.contains("Carro *-- \"1\" Motor : motor"), "{m}");
    assert!(m.contains("Carro o-- \"*\" Roda : rodas"), "{m}");
    assert!(m.contains("Carro --> \"0..1\" Dono : dono"), "{m}");
    assert!(m.contains("Carro o-- \"1\" Garagem : garagem"), "{m}");
}

#[test]
fn genericos_e_colecoes() {
    let m = classes(
        "classe Item { }\n\
         classe Pilha<T> { privado itens: T[] = []; }\n\
         classe Catalogo { porNome: dicionário<texto, Item> = {:}; }\n",
    );
    assert!(m.contains("class Pilha[\"Pilha&lt;T&gt;\"]"), "{m}");
    assert!(m.contains("-itens: T[]"), "{m}");
    assert!(m.contains("+porNome: dicionário~texto, Item~"), "{m}");
    assert!(m.contains("Catalogo o-- \"*\" Item : porNome"), "{m}");
}

#[test]
fn enumeracao_com_variantes() {
    let m = classes(
        "enumeração Forma {\n    Círculo(raio: real)\n    Quadrado(lado: real)\n    Ponto\n}\n",
    );
    assert!(m.contains("<<enumeração>>"), "{m}");
    assert!(m.contains("Círculo(raio: real)"), "{m}");
    assert!(m.contains("        Ponto\n"), "{m}");
}

#[test]
fn programa_sem_classes() {
    let p = programa("escreva(1);\n");
    assert_eq!(diagrama_classes(&p, Formato::Mermaid), "classDiagram\n");
    let s = diagrama_classes(&p, Formato::Svg);
    assert!(s.starts_with("<svg") && s.ends_with("</svg>\n"));
}

#[test]
fn fluxograma_com_todas_as_construcoes() {
    let m = fluxo(
        "função dobro(x: inteiro): inteiro { retorna x * 2; }\n\
         var n = leia.inteiro(\"Quantos? \");\n\
         var total = 0;\n\
         faça {\n    total += n;\n    n--;\n} enquanto n > 0;\n\
         repita {\n    n++;\n} até n >= 3;\n\
         escolha n {\n    caso 1, 2: escreva(\"pouco\");\n    caso 3: escreva(\"três\");\n    padrão: escreva(\"muito\");\n}\n\
         para cada x em [1, 2, 3] {\n    se x == 2 { continua; }\n    escreva(x);\n}\n\
         para i de 10 até 1 passo -1 {\n    se i < 5 { sustar; }\n}\n\
         tente {\n    se total < 0 { falhar novo Erro(\"negativo\"); }\n    dobro(2);\n\
         } pegue (erro: ErroDeValor) {\n    escreva(\"valor\");\n\
         } pegue (erro) {\n    escreva(\"outro\");\n\
         } finalmente {\n    escreva(\"fim\");\n}\n\
         asserção total >= 0;\n\
         se n == 1 {\n    escreva(1);\n} senão se n == 2 {\n    escreva(2);\n} senão {\n    escreva(3);\n}\n",
    );
    for esperado in [
        "n0([\"Início\"])",
        "[/\"var n = leia.inteiro(#quot;Quantos? #quot;)\"/]",
        "[\"total += n<br/>n--\"]",
        "{\"n #gt; 0?\"}",
        "{\"até n #gt;= 3?\"}",
        "{\"escolha n\"}",
        "-->|\"1, 2\"|",
        "-->|\"padrão\"|",
        "{\"próximo x de [1, 2, 3]?\"}",
        "[\"i = 10\"]",
        "{\"i #gt;= 1?\"}",
        "[\"i += -1\"]",
        "[\"tente\"]",
        ">\"falhar novo Erro(#quot;negativo#quot;)\"]",
        "-->|\"erro\"|",
        "{\"erro é ErroDeValor?\"}",
        "[\"pegue (erro)\"]",
        "[\"finalmente\"]",
        "[[\"dobro(2)\"]]",
        "{\"total #gt;= 0?\"}",
        ">\"falhar (asserção)\"]",
        "{\"n == 2?\"}",
        "([\"Fim\"])",
        "([\"Erro\"])",
    ] {
        assert!(m.contains(esperado), "faltou {esperado:?} em\n{m}");
    }
    // a função declarada não entra no fluxo principal
    assert!(!m.contains("x * 2"), "{m}");
}

#[test]
fn sustar_e_continua_com_rotulo() {
    let p = programa(
        "externo: para i de 1 até 3 {\n    para j de 1 até 3 {\n        se j == 2 { continua externo; }\n        se i == 3 { sustar externo; }\n        escreva(i * j);\n    }\n}\nescreva(\"fim\");\n",
    );
    let m = fluxograma(&p, None, Formato::Mermaid).unwrap();
    let id = |rotulo: &str| {
        let linha = m.lines().find(|l| l.contains(rotulo)).unwrap();
        linha
            .trim()
            .split(['[', '{', '(', '>'])
            .next()
            .unwrap()
            .to_string()
    };
    let passo_externo = id("[\"i++\"]");
    let fim = id("escreva(#quot;fim#quot;)");
    let cont = id("{\"j == 2?\"}");
    let sus = id("{\"i == 3?\"}");
    assert!(
        m.contains(&format!("{cont} -->|\"sim\"| {passo_externo}")),
        "{m}"
    );
    assert!(m.contains(&format!("{sus} -->|\"sim\"| {fim}")), "{m}");
}

#[test]
fn fluxograma_de_funcao_e_metodo() {
    let p = programa(
        "função dobro(x: inteiro): inteiro { retorna x * 2; }\nclasse Conta {\n    saldo: real = 0.0;\n    depositar(v: real) {\n        se v <= 0 { falhar novo ErroDeValor(\"inválido\"); }\n        isto.saldo += v;\n    }\n}\n",
    );
    let m = fluxograma(&p, Some("dobro"), Formato::Mermaid).unwrap();
    assert!(m.contains("[\"retorna x * 2\"]"), "{m}");
    let m = fluxograma(&p, Some("depositar"), Formato::Mermaid).unwrap();
    assert!(m.contains("Início: Conta.depositar(v)"), "{m}");
    assert!(m.contains("[\"isto.saldo += v\"]"), "{m}");
    let s = fluxograma(&p, Some("Conta.depositar"), Formato::Svg).unwrap();
    assert!(
        s.starts_with("<svg") && s.contains("stroke-dasharray"),
        "{s}"
    );
}

#[test]
fn formatos_por_nome() {
    assert_eq!(Formato::de_nome("Mermaid"), Some(Formato::Mermaid));
    assert_eq!(Formato::de_nome("puml"), Some(Formato::PlantUml));
    assert_eq!(Formato::de_nome("svg"), Some(Formato::Svg));
    assert_eq!(Formato::de_nome("png"), None);
    assert_eq!(Formato::Svg.extensao(), "svg");
}

#[test]
fn classes_aninhadas_estaticas_e_propriedades() {
    let fonte = "classe Fila {\n\
         \x20   privado classe No { valor: inteiro = 0; }\n\
         \x20   público enumeração Estado { Vazia, Cheia }\n\
         \x20   tamanho: inteiro { obter; privado definir; } = 0;\n\
         \x20   nome: texto { obter; } = \"f\";\n\
         }\n\
         estático classe Util { estático dobro(x: inteiro): inteiro { retorna x * 2; } }\n";
    let m = classes(fonte);
    assert!(m.contains("class Fila_No[\"Fila.No\"]"), "{m}");
    assert!(m.contains("Fila -- Fila_No : «aninhada»"), "{m}");
    assert!(m.contains("Fila -- Fila_Estado : «aninhada»"), "{m}");
    assert!(
        m.contains("+tamanho: inteiro [obter, definir privado]"),
        "{m}"
    );
    assert!(m.contains("+nome: texto [obter]"), "{m}");
    assert!(m.contains("<<estática>>"), "{m}");
    let p = diagrama_classes(&programa(fonte), Formato::PlantUml);
    assert!(p.contains("Fila +-- Fila_No"), "{p}");
    let s = diagrama_classes(&programa(fonte), Formato::Svg);
    assert!(s.contains("url(#contencao)"), "{s}");
}
