//! Classes aninhadas, estáticas e propriedades automáticas no editor:
//! completar depois de `Externa.`, estrutura do arquivo, flutuante e ir para a definição.

use gandr_cli::json::Json;
use gandr_cli::lsp::sessao::{consultar, reiniciar};

const CURSOR: char = '‸';

const MAPA: &str = "#nível poo
classe Mapa {
    público enumeração Direcao { Norte, Sul }
    público classe Ponto {
        x: inteiro;
        construtor(x: inteiro) { isto.x = x; }
    }
    privado classe Segredo { }
    saldo: real { obter; privado definir; } = 0.0;
    nome: texto { obter; } = \"m\";
}
estático classe Contador {
    estático total: inteiro { obter; privado definir; } = 0;
    estático somar() { Contador.total += 1; }
}
";

fn pedir(texto: &str, metodo: &str) -> Json {
    let pos = texto.find(CURSOR).expect("sem cursor");
    let limpo = texto.replacen(CURSOR, "", 1);
    let antes = &texto[..pos];
    let linha = antes.matches('\n').count() as i64;
    let col = antes.rsplit('\n').next().unwrap().encode_utf16().count() as i64;
    reiniciar();
    let r = consultar(
        &[("a.gandr".to_string(), limpo)],
        "a.gandr",
        metodo,
        Json::objeto().com(
            "position",
            Json::objeto().com("line", linha).com("character", col),
        ),
    );
    r.obter("resultado")
        .cloned()
        .unwrap_or_else(|| panic!("erro: {}", r.escrever()))
}

fn txt<'a>(j: &'a Json, k: &str) -> &'a str {
    j.obter(k).and_then(Json::texto).unwrap_or("")
}

fn rotulos(texto: &str) -> Vec<String> {
    let r = pedir(texto, "textDocument/completion");
    r.obter("items")
        .and_then(Json::lista)
        .unwrap_or(&[])
        .iter()
        .map(|j| txt(j, "label").to_string())
        .collect()
}

#[test]
fn completar_depois_da_classe_de_fora() {
    let t = format!("{MAPA}var p = Mapa.‸\n");
    let r = rotulos(&t);
    assert!(r.contains(&"Ponto".to_string()), "{r:?}");
    assert!(r.contains(&"Direcao".to_string()), "{r:?}");
    assert!(!r.contains(&"Segredo".to_string()), "{r:?}");
}

#[test]
fn completar_variante_pelo_caminho() {
    let t = format!("{MAPA}var d = Mapa.Direcao.‸\n");
    let r = rotulos(&t);
    assert!(r.contains(&"Norte".to_string()), "{r:?}");
}

#[test]
fn completar_membro_estatico_da_classe_estatica() {
    let t = format!("{MAPA}var n = Contador.‸\n");
    let r = rotulos(&t);
    assert!(r.contains(&"total".to_string()), "{r:?}");
    assert!(r.contains(&"somar".to_string()), "{r:?}");
}

#[test]
fn completar_propriedade_do_objeto() {
    let t = format!("{MAPA}var m = novo Mapa();\nescreva(m.‸);\n");
    let r = rotulos(&t);
    assert!(r.contains(&"saldo".to_string()), "{r:?}");
    assert!(r.contains(&"nome".to_string()), "{r:?}");
}

#[test]
fn estrutura_aninha_as_classes() {
    let t = format!("{MAPA}‸");
    let r = pedir(&t, "textDocument/documentSymbol");
    let v = r.lista().unwrap();
    let nomes: Vec<&str> = v.iter().map(|j| txt(j, "name")).collect();
    assert_eq!(nomes, ["Mapa", "Contador"]);
    let filhos = v[0].obter("children").and_then(Json::lista).unwrap();
    let f: Vec<&str> = filhos.iter().map(|j| txt(j, "name")).collect();
    assert!(
        f.contains(&"Ponto") && f.contains(&"Direcao") && f.contains(&"Segredo"),
        "{f:?}"
    );
    let saldo = filhos.iter().find(|j| txt(j, "name") == "saldo").unwrap();
    assert_eq!(txt(saldo, "detail"), "real {obter, definir privado}");
    assert_eq!(txt(&v[1], "detail"), "estática classe");
}

#[test]
fn flutuante_da_propriedade() {
    let t = format!("{MAPA}var m = novo Mapa();\nescreva(m.sal‸do);\n");
    let r = pedir(&t, "textDocument/hover");
    let s = r.escrever();
    assert!(s.contains("obter") && s.contains("privado"), "{s}");
}

#[test]
fn definicao_pelo_caminho() {
    let t = format!("{MAPA}var p = novo Mapa.Pon‸to(1);\n");
    let r = pedir(&t, "textDocument/definition");
    let s = r.escrever();
    assert!(s.contains("\"line\":3"), "{s}");
}
