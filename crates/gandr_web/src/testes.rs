//! Testes da API do editor web (as funções Rust, não as exportações).

use super::*;

fn texto_de<'a>(j: &'a Json, chave: &str) -> &'a str {
    j.obter(chave).and_then(Json::texto).unwrap_or_default()
}

fn numero_de(j: &Json, chave: &str) -> i64 {
    j.obter(chave).and_then(Json::inteiro).unwrap_or(-1)
}

fn lista_de<'a>(j: &'a Json, chave: &str) -> &'a [Json] {
    j.obter(chave).and_then(Json::lista).unwrap_or_default()
}

/// O JSON devolvido precisa ser lido de novo sem erro (é o que o navegador faz).
fn ida_e_volta(j: &Json) -> Json {
    Json::ler(&j.escrever()).expect("JSON válido")
}

#[test]
fn posicao_conta_utf16() {
    let t = "var a = 1;\nescreva(\"é😀\", x);";
    let byte = t.find(", x").unwrap() as u32 + 2;
    // "escreva(\"é😀\", " : 9 + é(1) + 😀(2) + aspas(1) + vírgula e espaço(2) = 15
    assert_eq!(posicao(t, byte), (2, 16));
    assert_eq!(posicao(t, 0), (1, 1));
    // byte no meio de um caractere: recua para o começo dele
    let meio = t.find('é').unwrap() as u32 + 1;
    assert_eq!(posicao(t, meio), (2, 10));
}

#[test]
fn verificar_sem_erros_da_lista_vazia() {
    let j = ida_e_volta(&verificar("var x = 2;\nescreva(x + 1);\n"));
    assert_eq!(j.lista().unwrap().len(), 0);
}

#[test]
fn verificar_aponta_linha_e_coluna() {
    let j = ida_e_volta(&verificar(
        "var total = 3;\nescreva(\"Total: \" + total);\n",
    ));
    let ds = j.lista().unwrap();
    assert_eq!(ds.len(), 1);
    let d = &ds[0];
    assert_eq!(texto_de(d, "codigo"), "E2001");
    assert_eq!(texto_de(d, "severidade"), "erro");
    assert_eq!(numero_de(d, "linha"), 2);
    assert_eq!(numero_de(d, "coluna"), 9);
    let fim = d.obter("fim").unwrap();
    assert_eq!(numero_de(fim, "linha"), 2);
    assert!(numero_de(fim, "coluna") > 9);
    assert!(!texto_de(d, "mensagem").is_empty());
    assert!(!texto_de(d, "sugestao").is_empty());
    assert!(d.obter("explicacao").is_some());
    assert!(!lista_de(d, "rotulos").is_empty());
}

#[test]
fn verificar_mostra_avisos() {
    // variável declarada e nunca usada costuma gerar aviso; o importante é
    // que avisos não impeçam a execução e venham com severidade.
    let j = verificar("var x = 1;\nx = 2;\nescreva(\"oi\");\n");
    for d in j.lista().unwrap() {
        assert_ne!(texto_de(d, "severidade"), "erro");
    }
}

#[test]
fn executar_ola() {
    let j = ida_e_volta(&executar("escreva(\"Olá, mundo!\");\n", "", None));
    assert_eq!(texto_de(&j, "saida"), "Olá, mundo!\n");
    assert!(j.obter("erro").unwrap().eh_nulo());
    assert_eq!(j.obter("compilou").and_then(Json::logico), Some(true));
}

#[test]
fn executar_le_a_entrada_linha_a_linha() {
    let codigo = "var a = inteiro(leia());\nvar b = inteiro(leia());\nescreva(a + b);\n";
    let j = executar(codigo, "2\n3\n", None);
    assert_eq!(texto_de(&j, "saida"), "5\n");
}

#[test]
fn executar_erro_de_execucao_tem_linha() {
    let codigo = "var a = 10;\nvar b = 0;\nescreva(\"antes\");\nescreva(a / b);\n";
    let j = ida_e_volta(&executar(codigo, "", None));
    assert_eq!(texto_de(&j, "saida"), "antes\n");
    let e = j.obter("erro").unwrap();
    assert_eq!(texto_de(e, "codigo"), "E3002");
    assert_eq!(numero_de(e, "linha"), 4);
    let ds = lista_de(&j, "diagnosticos");
    assert!(ds.iter().any(|d| texto_de(d, "codigo") == "E3002"));
}

#[test]
fn executar_erro_de_compilacao_nao_roda() {
    let j = executar("escreva(naoExiste);\n", "", None);
    assert_eq!(j.obter("compilou").and_then(Json::logico), Some(false));
    assert_eq!(texto_de(&j, "saida"), "");
    let ds = lista_de(&j, "diagnosticos");
    assert!(!ds.is_empty());
    assert_eq!(numero_de(&ds[0], "linha"), 1);
}

#[test]
fn executar_respeita_o_limite_de_instrucoes() {
    let j = executar(
        "var i = 0;\nenquanto verdadeiro { i += 1; }\n",
        "",
        Some(10_000),
    );
    assert_eq!(texto_de(j.obter("erro").unwrap(), "codigo"), "E3021");
}

#[test]
fn executar_entrada_acabou() {
    let j = executar("var x = leia();\nvar y = leia();\n", "só uma\n", None);
    assert_eq!(texto_de(j.obter("erro").unwrap(), "codigo"), "E3030");
}

#[test]
fn rastrear_grava_passos_e_memoria() {
    let codigo =
        "var v = [3, 1, 2];\nvar soma = 0;\npara cada x em v {\n    soma += x;\n}\nescreva(soma);\n";
    let j = ida_e_volta(&rastrear(codigo, "", 0));
    assert_eq!(j.obter("compilou").and_then(Json::logico), Some(true));
    assert_eq!(texto_de(&j, "saida"), "6\n");
    let passos = lista_de(&j, "passos");
    assert!(passos.len() > 5, "poucos passos: {}", passos.len());
    assert_eq!(numero_de(&passos[0], "linha"), 1);
    assert!(texto_de(&passos[0], "explicacao").contains("começa"));
    // em algum passo o vetor está no montão e `v` aponta para ele
    let tem_vetor = passos.iter().any(|p| {
        let globais = lista_de(p, "globais");
        let quadros = lista_de(p, "quadros");
        let variaveis = globais
            .iter()
            .chain(quadros.iter().flat_map(|q| lista_de(q, "variaveis").iter()));
        let montao = p.obter("montao").unwrap();
        variaveis.into_iter().any(|v| {
            texto_de(v, "nome") == "v"
                && v.obter("valor")
                    .and_then(|x| x.obter("ref"))
                    .and_then(Json::inteiro)
                    .and_then(|id| montao.obter(&id.to_string()))
                    .is_some_and(|c| texto_de(c, "tipo") == "vetor")
        })
    });
    assert!(tem_vetor);
    // a explicação de algum passo fala da soma
    assert!(passos
        .iter()
        .any(|p| texto_de(p, "explicacao").contains("`soma`")));
    // o último passo já tem a saída inteira ou parte dela
    assert!(texto_de(passos.last().unwrap(), "saida").len() <= 2);
}

#[test]
fn rastrear_limita_passos() {
    let j = rastrear("var i = 0;\nenquanto i < 1000 { i += 1; }\n", "", 50);
    assert_eq!(lista_de(&j, "passos").len(), 50);
    assert_eq!(j.obter("truncado").and_then(Json::logico), Some(true));
}

#[test]
fn rastrear_com_erro_de_compilacao() {
    let j = rastrear("var x = \n", "", 0);
    assert_eq!(j.obter("compilou").and_then(Json::logico), Some(false));
    assert!(lista_de(&j, "passos").is_empty());
    assert!(!lista_de(&j, "diagnosticos").is_empty());
}

#[test]
fn rastrear_erro_de_execucao() {
    let j = rastrear("var v = [1];\nescreva(v[3]);\n", "", 0);
    let e = j.obter("erro").unwrap();
    assert_eq!(texto_de(e, "codigo"), "E3007");
    assert_eq!(numero_de(e, "linha"), 2);
}

#[test]
fn formatar_arruma_o_recuo() {
    let j = formatar("se verdadeiro {\nescreva(1);\n}\n");
    assert_eq!(
        texto_de(&j, "codigo"),
        "se verdadeiro {\n    escreva(1);\n}\n"
    );
    let j = formatar("se {\n");
    assert!(j.obter("codigo").unwrap().eh_nulo());
    assert!(!lista_de(&j, "diagnosticos").is_empty());
}

#[test]
fn diagramas_em_svg() {
    let codigo = "classe Animal {\n    nome: texto = \"\";\n    falar() { escreva(isto.nome); }\n}\nclasse Cão herda Animal {\n}\n";
    let j = ida_e_volta(&diagrama_classes(codigo));
    let svg = texto_de(&j, "svg");
    assert!(svg.starts_with("<svg"), "{svg}");
    assert!(svg.contains("Animal"));
    let f = fluxograma(
        "função f(n: inteiro): inteiro {\n    se n < 2 { retorna 1; }\n    retorna n * f(n - 1);\n}\nescreva(f(3));\n",
        "f",
    );
    assert!(texto_de(&f, "svg").starts_with("<svg"));
    let principal = fluxograma("escreva(1);\n", "");
    assert!(texto_de(&principal, "svg").starts_with("<svg"));
    let inexistente = fluxograma("escreva(1);\n", "naoTem");
    assert!(inexistente.obter("svg").unwrap().eh_nulo());
    assert!(!texto_de(&inexistente, "erro").is_empty());
    let quebrado = diagrama_classes("classe {");
    assert!(quebrado.obter("svg").unwrap().eh_nulo());
}

#[test]
fn lista_funcoes_e_metodos() {
    let j = funcoes("função a() {}\nclasse C {\n    m() {}\n}\n");
    let nomes: Vec<&str> = j.lista().unwrap().iter().filter_map(Json::texto).collect();
    assert_eq!(nomes, ["a", "C.m"]);
}

#[test]
fn traduz_visualg() {
    let alg = "algoritmo \"soma\"\nvar\n   a, b: inteiro\ninicio\n   a <- 2\n   b <- 3\n   escreval(a + b)\nfimalgoritmo\n";
    let j = traduzir("visualg", alg);
    assert_eq!(texto_de(&j, "dialeto"), "VisuAlg");
    let codigo = texto_de(&j, "codigo");
    assert!(!codigo.is_empty(), "{}", j.escrever());
    let r = executar(codigo, "", None);
    assert_eq!(texto_de(&r, "saida"), "5\n");
    let desconhecido = traduzir("cobol", "x");
    assert!(desconhecido.obter("codigo").unwrap().eh_nulo());
}

#[test]
fn traduz_para_python_e_javascript() {
    let p = ProjetoWeb::de_um("var nome = \"Ana\";\nescreva(\"oi, ${nome}\");\n");
    for alvo in ["python", "javascript"] {
        let j = ida_e_volta(&traduzir_para(&p, alvo));
        assert!(j.obter("erro").unwrap().eh_nulo(), "{}", j.escrever());
        let arquivos = lista_de(&j, "arquivos");
        assert!(arquivos.len() >= 2, "o programa e o módulo de apoio");
        assert!(texto_de(&arquivos[0], "conteudo").contains("gandr.escreva"));
    }
    let recusado = traduzir_para(&ProjetoWeb::de_um("pausar()\n"), "python");
    assert!(lista_de(&recusado, "arquivos").is_empty());
    assert!(!lista_de(&recusado, "diagnosticos").is_empty());
    let desconhecida = traduzir_para(&p, "cobol");
    assert!(texto_de(&desconhecida, "erro").contains("python, javascript ou java"));
}

#[test]
fn explica_codigos() {
    let j = explicar("e2001");
    assert_eq!(texto_de(&j, "codigo"), "E2001");
    assert!(!texto_de(&j, "explicacao").is_empty());
    assert!(!texto_de(&j, "titulo").is_empty());
    let n = explicar("X9999");
    assert!(n.obter("explicacao").unwrap().eh_nulo());
}

#[test]
fn acha_funcoes_proibidas() {
    let codigo = "var v = [3, 1];\nordenar(v);\nv.ordenar();\nvar ordenar2 = 1;\nescreva(\"${ordenar(v)}\");\n// ordenar(v) no comentário não conta\nescreva(\"ordenar(v)\");\n";
    let j = usos_proibidos(codigo, &["ordenar".to_string()]);
    let linhas: Vec<i64> = j
        .lista()
        .unwrap()
        .iter()
        .map(|u| numero_de(u, "linha"))
        .collect();
    assert_eq!(linhas, [2, 3, 5]);
    assert_eq!(texto_de(&j.lista().unwrap()[0], "nome"), "ordenar");
    assert!(usos_proibidos(codigo, &[]).lista().unwrap().is_empty());
}

#[test]
fn abi_ida_e_volta() {
    // O protocolo também funciona no computador: texto entra por (ptr, n)
    // e a resposta vem com 4 bytes de tamanho na frente.
    let codigo = "escreva(\"oi\");";
    let entrada = "";
    unsafe {
        let r = abi::executar(codigo.as_ptr(), codigo.len(), entrada.as_ptr(), 0, 0.0);
        let n = u32::from_le_bytes(std::slice::from_raw_parts(r, 4).try_into().unwrap()) as usize;
        let t = std::str::from_utf8(std::slice::from_raw_parts(r.add(4), n)).unwrap();
        let j = Json::ler(t).unwrap();
        assert_eq!(texto_de(&j, "saida"), "oi\n");
        abi::liberar(r, 4 + n);
        let p = abi::alocar(0);
        assert!(!p.is_null());
        abi::liberar(p, 0);
    }
}
