//! Todo programa de `exemplos/` precisa rodar (ou falhar de propósito, se o
//! nome começar com `erro_`). Assim o README nunca mostra código quebrado.

use std::fs;
use std::path::Path;

#[test]
fn exemplos_rodam() {
    let pasta = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../exemplos");
    let mut vistos = 0;
    for entrada in fs::read_dir(&pasta).expect("a pasta exemplos/ existe") {
        let caminho = entrada.unwrap().path();
        if caminho.extension().and_then(|e| e.to_str()) != Some("gandr") {
            continue;
        }
        vistos += 1;
        let nome = caminho.file_name().unwrap().to_string_lossy().to_string();
        let texto = fs::read_to_string(&caminho).unwrap();
        let rodada = gandr_cli::rodar(&nome, &texto, "3\n7\n8\n9\n", Some(50_000_000));
        if nome.starts_with("erro_") {
            assert!(!rodada.ok(), "{nome} deveria mostrar um erro");
        } else {
            assert!(rodada.ok(), "{nome} falhou: {:?}", rodada.codigos());
        }
    }
    assert!(vistos >= 5, "esperava ao menos 5 exemplos, achei {vistos}");
}
