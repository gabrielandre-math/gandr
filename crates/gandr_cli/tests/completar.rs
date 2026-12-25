//! Autocompletar no nível de uma IDE profissional, pela sessão dos editores:
//! ordem pelo tipo esperado, argumentos nomeados, importação automática,
//! código gerado numa classe e modelos pós-fixos.

use gandr_cli::json::Json;
use gandr_cli::lsp::sessao::{consultar, reiniciar};

const CURSOR: char = '‸';

/// Pede o completar no cursor `‸` de `ativo`. Devolve os itens.
fn completar(outros: &[(&str, &str)], ativo: &str, texto: &str) -> Vec<Json> {
    let pos = texto.find(CURSOR).expect("sem cursor");
    let limpo = texto.replacen(CURSOR, "", 1);
    let antes = &texto[..pos];
    let linha = antes.matches('\n').count() as i64;
    let col = antes.rsplit('\n').next().unwrap().encode_utf16().count() as i64;
    let mut arquivos: Vec<(String, String)> = outros
        .iter()
        .map(|(n, t)| (n.to_string(), t.to_string()))
        .collect();
    arquivos.push((ativo.to_string(), limpo));
    reiniciar();
    let r = consultar(
        &arquivos,
        ativo,
        "textDocument/completion",
        Json::objeto().com(
            "position",
            Json::objeto().com("line", linha).com("character", col),
        ),
    );
    let res = r
        .obter("resultado")
        .unwrap_or_else(|| panic!("erro: {}", r.escrever()));
    res.obter("items")
        .and_then(Json::lista)
        .map(<[Json]>::to_vec)
        .unwrap_or_default()
}

fn txt<'a>(j: &'a Json, k: &str) -> &'a str {
    j.obter(k).and_then(Json::texto).unwrap_or("")
}

fn achar<'a>(v: &'a [Json], rotulo: &str) -> &'a Json {
    v.iter()
        .find(|j| txt(j, "label") == rotulo)
        .unwrap_or_else(|| {
            let r: Vec<&str> = v.iter().map(|j| txt(j, "label")).collect();
            panic!("sem `{rotulo}` em {r:?}")
        })
}

/// Rótulos na ordem que o editor mostra (pelo sortText).
fn em_ordem(v: &[Json]) -> Vec<String> {
    let mut w: Vec<&Json> = v.iter().collect();
    w.sort_by(|a, b| txt(a, "sortText").cmp(txt(b, "sortText")));
    w.iter().map(|j| txt(j, "label").to_string()).collect()
}

fn categoria(v: &[Json], rotulo: &str) -> char {
    txt(achar(v, rotulo), "sortText").chars().next().unwrap()
}

#[test]
fn ordem_pelo_tipo_esperado_na_atribuicao() {
    let v = completar(
        &[],
        "p.gandr",
        "var nome: texto = \"a\"\nvar idade: inteiro = 3\nvar altura: real = 1.7\nfunção dobro(x: inteiro): inteiro {\n    retorna x * 2\n}\nvar y: inteiro = ‸\n",
    );
    assert_eq!(categoria(&v, "idade"), '0');
    assert_eq!(categoria(&v, "dobro"), '0');
    assert_ne!(categoria(&v, "nome"), '0');
    assert_ne!(categoria(&v, "altura"), '0');
    let o = em_ordem(&v);
    assert!(o[..2].contains(&"idade".to_string()), "{:?}", &o[..5]);
    assert_eq!(
        achar(&v, "idade").obter("preselect"),
        Some(&Json::Logico(true))
    );
}

#[test]
fn locais_antes_dos_globais_e_das_palavras() {
    let v = completar(
        &[],
        "p.gandr",
        "var global = 1;\nfunção f(param: inteiro) {\n    var perto = 2;\n    escreva(‸);\n}\n",
    );
    let o = em_ordem(&v);
    let i = |n: &str| o.iter().position(|x| x == n).unwrap();
    assert!(i("perto") < i("global"), "{o:?}");
    assert!(i("param") < i("global"), "{o:?}");
    assert!(i("global") < i("enquanto"), "{o:?}");
}

#[test]
fn argumento_pelo_tipo_e_argumentos_nomeados() {
    let base = "função frete(valor: real, taxa: real = 0, urgente: lógico = falso): real {\n    retorna valor + taxa;\n}\nvar preço = 2.5;\nvar rótulo = \"x\";\n";
    let v = completar(&[], "p.gandr", &format!("{base}escreva(frete(‸));\n"));
    assert_eq!(categoria(&v, "preço"), '0');
    assert_ne!(categoria(&v, "rótulo"), '0');
    for n in ["valor:", "taxa:", "urgente:"] {
        assert_eq!(txt(achar(&v, n), "insertText"), format!("{} ", n));
    }
    let v = completar(&[], "p.gandr", &format!("{base}escreva(frete(1, ‸));\n"));
    assert!(v.iter().all(|j| txt(j, "label") != "valor:"));
    achar(&v, "urgente:");
    let v = completar(
        &[],
        "p.gandr",
        &format!("{base}var ok = verdadeiro;\nescreva(frete(1, urgente: ‸));\n"),
    );
    assert_eq!(categoria(&v, "ok"), '0');
    assert_eq!(categoria(&v, "verdadeiro"), '0');
}

#[test]
fn retorna_e_condicao() {
    let v = completar(
        &[],
        "p.gandr",
        "função g(): texto {\n    var t = \"a\";\n    var n = 1;\n    retorna ‸\n}\n",
    );
    assert_eq!(categoria(&v, "t"), '0');
    assert_ne!(categoria(&v, "n"), '0');
    let v = completar(&[], "p.gandr", "var ok = verdadeiro\nvar n = 1\nse ‸\n");
    assert_eq!(categoria(&v, "ok"), '0');
    assert_eq!(categoria(&v, "falso"), '0');
    assert_ne!(categoria(&v, "n"), '0');
}

const UTIL: &str = "exportar função dobro(x: inteiro): inteiro {\n    retorna x * 2;\n}\n\nexportar função triplo(x: inteiro): inteiro {\n    retorna x * 3;\n}\n\nexportar classe Desenho {\n}\n";

fn edicao(j: &Json) -> (i64, String) {
    let e = &j
        .obter("additionalTextEdits")
        .and_then(Json::lista)
        .unwrap()[0];
    let l = e
        .obter("range")
        .and_then(|r| r.obter("start"))
        .and_then(|s| s.obter("line"))
        .and_then(Json::inteiro)
        .unwrap();
    (l, txt(e, "newText").to_string())
}

#[test]
fn importa_de_outro_arquivo_sozinho() {
    let v = completar(
        &[("util.gandr", UTIL)],
        "p.gandr",
        "#nível poo\n\nvar a = do‸;\n",
    );
    let d = achar(&v, "dobro");
    assert_eq!(categoria(&v, "dobro"), '7');
    assert_eq!(edicao(d), (1, "importar { dobro } de \"util\";\n".into()));
    let v = completar(
        &[("util.gandr", UTIL)],
        "p.gandr",
        "importar { triplo } de \"util\";\n\nvar a = triplo(1) + do‸;\n",
    );
    assert_eq!(edicao(achar(&v, "dobro")), (0, ", dobro".into()));
    let v = completar(
        &[("util.gandr", UTIL)],
        "p.gandr",
        "importar { triplo } de \"util\";\n\nvar a = triplo(1) + tr‸;\n",
    );
    let t: Vec<String> = v
        .iter()
        .filter(|j| txt(j, "label") == "triplo")
        .map(Json::escrever)
        .collect();
    assert!(
        t.len() == 1 && !t[0].contains("additionalTextEdits"),
        "{t:?}"
    );
    let v = completar(
        &[("util.gandr", UTIL)],
        "p.gandr",
        "importar tudo como u de \"util\";\n\nvar a = do‸;\n",
    );
    let d = achar(&v, "dobro");
    assert_eq!(txt(d, "insertText"), "u.dobro");
    assert!(d.obter("additionalTextEdits").is_none());
}

#[test]
fn importa_da_biblioteca_padrao() {
    let v = completar(&[], "p.gandr", "var r = md‸;\n");
    let m = achar(&v, "mdc");
    assert_eq!(txt(m, "insertText"), "matematica.mdc");
    assert_eq!(edicao(m), (0, "importar matematica;\n".into()));
    let v = completar(&[], "p.gandr", "importar matemática;\nvar r = md‸;\n");
    let m = achar(&v, "mdc");
    assert_eq!(txt(m, "insertText"), "matemática.mdc");
    assert!(m.obter("additionalTextEdits").is_none());
    // sem nada digitado não vem nada de outro módulo
    let v = completar(&[("util.gandr", UTIL)], "p.gandr", "var r = ‸\n");
    assert!(v
        .iter()
        .all(|j| txt(j, "label") != "dobro" && txt(j, "label") != "mdc"));
}

#[test]
fn sobrescrever_implementar_e_construtor() {
    let fonte = "interface Desenhável {\n    desenhar(): texto;\n}\n\nclasse Animal {\n    nome: texto;\n\n    construtor(nome: texto) {\n        isto.nome = nome;\n    }\n\n    falar(volume: inteiro): texto {\n        retorna isto.nome;\n    }\n}\n\nclasse Cão herda Animal implementa Desenhável {\n    raça: texto;\n\n    ‸\n}\n";
    let v = completar(&[], "p.gandr", fonte);
    let f = achar(&v, "falar(volume: inteiro): texto");
    assert_eq!(txt(f, "filterText"), "falar");
    assert_eq!(
        txt(f, "insertText"),
        "@sobrescreve\n    falar(volume: inteiro): texto {\n        ${1:retorna super.falar(volume)};\n    }"
    );
    assert_eq!(f.obter("insertTextFormat").and_then(Json::inteiro), Some(2));
    let d = achar(&v, "desenhar(): texto");
    assert_eq!(
        txt(d, "insertText"),
        "@sobrescreve\n    desenhar(): texto {\n        ${0}\n    }"
    );
    let c = achar(&v, "construtor(nome: texto, raça: texto)");
    assert_eq!(
        txt(c, "insertText"),
        "construtor(nome: texto, raça: texto) {\n        super.construtor(nome);\n        isto.raça = raça;${0}\n    }"
    );
    assert_eq!(categoria(&v, "falar(volume: inteiro): texto"), '0');
}

#[test]
fn codigo_gerado_compila() {
    // o texto que os itens escrevem passa pela verificação
    let antes = "interface Desenhável {\n    desenhar(): texto;\n}\n\nclasse Animal {\n    nome: texto;\n\n    construtor(nome: texto) {\n        isto.nome = nome;\n    }\n\n    falar(volume: inteiro): texto {\n        retorna isto.nome;\n    }\n}\n\nclasse Cão herda Animal implementa Desenhável {\n    raça: texto;\n\n    ";
    let depois = "\n}\n";
    let v = completar(&[], "p.gandr", &format!("{antes}‸{depois}"));
    let mut corpo = String::new();
    for r in [
        "construtor(nome: texto, raça: texto)",
        "falar(volume: inteiro): texto",
        "desenhar(): texto",
    ] {
        let t = txt(achar(&v, r), "insertText")
            .replace("${0}", "")
            .replace("${1:", "")
            .replace(")}", ")");
        let t = if r.starts_with("desenhar") {
            t.replace("{\n        \n", "{\n        retorna \"cão\";\n")
        } else {
            t
        };
        corpo.push_str(&t);
        corpo.push_str("\n\n    ");
    }
    let fonte = format!("{antes}{corpo}{depois}var c = novo Cão(\"Rex\", \"vira-lata\");\nescreva(c.falar(1), c.desenhar());\n");
    let dir = std::env::temp_dir().join(format!("gandr-completar-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let arq = dir.join("gerado.gandr");
    std::fs::write(&arq, &fonte).unwrap();
    let s = std::process::Command::new(env!("CARGO_BIN_EXE_gandr"))
        .arg("executar")
        .arg(&arq)
        .output()
        .unwrap();
    let saida =
        String::from_utf8_lossy(&s.stdout).to_string() + &String::from_utf8_lossy(&s.stderr);
    assert!(s.status.success(), "{fonte}\n{saida}");
    assert!(saida.contains("Rex") && saida.contains("cão"), "{saida}");
}

#[test]
fn posfixos_pelo_tipo() {
    let v = completar(&[], "p.gandr", "var nums = [1, 2]\n    nums.‸\n");
    let p = achar(&v, "para");
    let e = p.obter("textEdit").unwrap();
    assert_eq!(
        txt(e, "newText"),
        "para cada ${1:item} em nums {\n        ${0}\n    }"
    );
    let ini = e.obter("range").and_then(|r| r.obter("start")).unwrap();
    assert_eq!(ini.obter("character").and_then(Json::inteiro), Some(4));
    assert!(v.iter().all(|j| txt(j, "label") != "se"));
    achar(&v, "var");
    achar(&v, "tamanho");
    let v = completar(&[], "p.gandr", "var ok = 1 < 2\nok.‸\n");
    achar(&v, "se");
    assert!(v.iter().all(|j| txt(j, "label") != "para"));
    let v = completar(
        &[],
        "p.gandr",
        "função obterNome(): texto {\n    retorna \"a\"\n}\nobterNome().‸\n",
    );
    let e = achar(&v, "var").obter("textEdit").unwrap();
    assert_eq!(txt(e, "newText"), "var ${1:nome} = obterNome();");
}

#[test]
fn objetos_da_biblioteca_completam_pelo_tipo() {
    // o retorno de arquivos.abrir é um Arquivo: o ponto lista os métodos dele
    let v = completar(
        &[],
        "p.gandr",
        "importar arquivos;\nvar f = arquivos.abrir(\"a.txt\");\nf.‸\n",
    );
    for m in ["lerLinha", "lerTudo", "escrever", "escreverLinha", "fechar"] {
        let i = achar(&v, m);
        assert!(txt(i, "detail").contains('('), "{}", i.escrever());
    }
    assert!(
        !v.iter().any(|j| txt(j, "label") == "maiúsculas"),
        "métodos de texto num arquivo"
    );
    // o tipo passa adiante: dados.tabela(...).coluna(...) é uma Série
    let v = completar(
        &[],
        "p.gandr",
        "importar dados;\nvar t = dados.tabela({\"a\": [1, 2]});\nt.coluna(\"a\").‸\n",
    );
    assert!(txt(achar(&v, "soma"), "detail").contains("soma("));
    // campos da resposta da rede, com o tipo de cada um
    let v = completar(
        &[],
        "p.gandr",
        "importar rede;\nfunção f(r: Resposta) {\n    escreva(r.‸);\n}\n",
    );
    assert_eq!(txt(achar(&v, "estado"), "detail"), "inteiro");
    assert_eq!(txt(achar(&v, "corpo"), "detail"), "texto");
    assert!(txt(achar(&v, "json"), "detail").contains("json("));
}

#[test]
fn hover_mostra_o_tipo_do_objeto_da_biblioteca() {
    let texto = "importar arquivos;\nvar f = arquivos.abrir(\"a.txt\");\nf.fechar();\n";
    reiniciar();
    let r = consultar(
        &[("p.gandr".to_string(), texto.to_string())],
        "p.gandr",
        "textDocument/hover",
        Json::objeto().com(
            "position",
            Json::objeto().com("line", 1i64).com("character", 4i64),
        ),
    );
    let s = r.escrever();
    assert!(s.contains("Arquivo"), "{s}");
}

#[test]
fn quando_depois_do_pegue() {
    let v = completar(
        &[],
        "p.gandr",
        "tente {\n    escreva(1);\n} pegue (erro: ErroDeValor) q‸ {\n}\n",
    );
    assert_eq!(em_ordem(&v)[0], "quando");
    let v = completar(&[], "p.gandr", "tente {\n} pegue q‸ {\n}\n");
    assert_eq!(em_ordem(&v)[0], "quando");
    // fora do `pegue`, `quando` não aparece na frente
    let v = completar(&[], "p.gandr", "var quantos = 1;\nescreva(q‸);\n");
    assert!(!em_ordem(&v).first().is_some_and(|r| r == "quando"));
}

/// Os rótulos dos itens.
fn rotulos(v: &[Json]) -> Vec<&str> {
    v.iter().map(|j| txt(j, "label")).collect()
}

const CONTA: &str = "classe Conta {\n    privado saldo: real = 0.0;\n    titular: texto = \"\";\n    construtor(titular: texto) { isto.titular = titular; }\n    depositar(valor: real) { isto.saldo += valor; }\n}\n";

#[test]
fn programa_pela_metade_nao_perde_variaveis_nem_membros() {
    // a linha de cima ficou pela metade
    for ruim in [
        "var x = ",
        "escreva(\"oi\"",
        "se x > 0",
        "x = (1 + ",
        "para cada em v {}",
    ] {
        let v = completar(
            &[],
            "p.gandr",
            &format!("{CONTA}var c = novo Conta(\"a\");\nvar total = 1;\n{ruim}\nescreva(‸);\n"),
        );
        let r = rotulos(&v);
        assert!(r.contains(&"total") && r.contains(&"c"), "{ruim}: {r:?}");
        let v = completar(
            &[],
            "p.gandr",
            &format!("{CONTA}var c = novo Conta(\"a\");\n{ruim}\nc.‸\n"),
        );
        assert!(rotulos(&v).contains(&"depositar"), "{ruim}: {v:?}");
    }
    // os blocos em volta ainda não foram fechados
    let v = completar(
        &[],
        "p.gandr",
        &format!(
            "{CONTA}funcao f(c: Conta) {{\n    var perto = 1;\n    se perto > 0 {{\n        ‸"
        ),
    );
    let r = rotulos(&v);
    assert!(r.contains(&"perto") && r.contains(&"c"), "{r:?}");
    let v = completar(
        &[],
        "p.gandr",
        "classe A {\n    privado nome: texto = \"\";\n    f() {\n        isto.‸",
    );
    assert!(rotulos(&v).contains(&"nome"), "{v:?}");
}

#[test]
fn membros_do_que_a_biblioteca_devolve() {
    let v = completar(&[], "p.gandr", "leia().dividir(\" \").‸\n");
    assert!(rotulos(&v).contains(&"mapear"), "{v:?}");
    let v = completar(&[], "p.gandr", "\"abc\".‸\n");
    assert!(rotulos(&v).contains(&"maiusculo"), "{v:?}");
}

#[test]
fn super_oferece_o_construtor_e_os_metodos_da_mae() {
    let v = completar(
        &[],
        "p.gandr",
        &format!("{CONTA}classe Especial herda Conta {{\n    construtor() {{\n        super.‸\n    }}\n}}\n"),
    );
    let r = rotulos(&v);
    assert_eq!(r[0], "construtor", "{r:?}");
    assert!(r.contains(&"depositar"), "{r:?}");
    assert!(!r.contains(&"saldo"), "{r:?}");
}

#[test]
fn variantes_da_enumeracao_no_caso() {
    let base = "enumeracao Cor { Vermelho, Verde, Azul }\nvar cor = Cor.Verde;\nescolha cor {\n    caso Cor.Verde: escreva(1);\n";
    let v = completar(&[], "p.gandr", &format!("{base}    caso ‸\n}}\n"));
    assert_eq!(categoria(&v, "Cor.Vermelho"), '0');
    assert_eq!(categoria(&v, "Cor.Azul"), '0');
    assert!(!rotulos(&v).contains(&"Cor.Verde"), "{v:?}");
}

#[test]
fn depois_de_dois_pontos_so_tipos_e_so_onde_cabe_um_tipo() {
    let v = completar(&[], "p.gandr", "var x: ‸\n");
    let r = rotulos(&v);
    assert!(r.contains(&"inteiro") && !r.contains(&"escreva"), "{r:?}");
    for (programa, tem) in [
        ("escolha 1 {\n    caso 1: ‸\n}\n", "escreva"),
        (
            "funcao f(a: inteiro, liga: logico) { }\nf(1, liga: ‸);\n",
            "verdadeiro",
        ),
        ("var n = 1;\nvar d = {\"a\": ‸};\n", "n"),
    ] {
        let v = completar(&[], "p.gandr", programa);
        assert!(rotulos(&v).contains(&tem), "{programa}: {v:?}");
    }
}

#[test]
fn nomes_que_faltavam_na_lista() {
    // a declaração múltipla vale no escopo de fora
    let v = completar(&[], "p.gandr", "var linhas, colunas = 3, 4;\nescreva(‸);\n");
    let r = rotulos(&v);
    assert!(r.contains(&"linhas") && r.contains(&"colunas"), "{r:?}");
    // o nome ainda não existe no próprio valor
    let v = completar(&[], "p.gandr", "var total = ‸;\n");
    assert!(!rotulos(&v).contains(&"total"));
    // o que veio de um módulo embutido, e o módulo na lista do `importar`
    let v = completar(
        &[],
        "p.gandr",
        "importar { Pilha } de estruturas;\nvar p = novo ‸\n",
    );
    let r = rotulos(&v);
    assert!(r.contains(&"Pilha") && r.contains(&"ErroDeValor"), "{r:?}");
    let v = completar(&[], "p.gandr", "importar { ‸ } de estruturas;\n");
    assert!(rotulos(&v).contains(&"Fila"), "{v:?}");
    let v = completar(&[], "p.gandr", "importar { Pilha } de ‸\n");
    assert!(rotulos(&v).contains(&"estruturas"), "{v:?}");
    // argumentos com nome depois de vários valores soltos
    let v = completar(&[], "p.gandr", "escreva(1, 2, 3, ‸);\n");
    assert!(rotulos(&v).contains(&"separador:"), "{v:?}");
    // a classe aninhada tem o nome curto dentro da de fora
    let v = completar(
        &[],
        "p.gandr",
        "classe Mapa {\n    classe Ponto { }\n    f(): texto {\n        var p = novo ‸;\n        retorna \"\";\n    }\n}\n",
    );
    assert!(rotulos(&v).contains(&"Ponto"), "{v:?}");
}

#[test]
fn o_que_o_nivel_nao_permite_vai_para_o_fim() {
    let v = completar(&[], "p.gandr", "#nivel algoritmos1\n‸\n");
    assert_eq!(categoria(&v, "classe"), '9');
    assert_eq!(categoria(&v, "mapear"), '9');
    assert_ne!(categoria(&v, "escreva"), '9');
    assert_ne!(categoria(&v, "enquanto"), '9');
    let v = completar(&[], "p.gandr", "#nivel algoritmos1\nvar t = \"a\";\nt.‸\n");
    assert_eq!(categoria(&v, "dividir"), '9');
    assert_ne!(categoria(&v, "maiusculo"), '9');
    let v = completar(&[], "p.gandr", "#nivel poo\n‸\n");
    assert_ne!(categoria(&v, "classe"), '9');
}
