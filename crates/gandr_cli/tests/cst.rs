//! `gandr cst arquivo.gandr`: o despejo da árvore sintática concreta.

use std::process::Command;

fn rodar(nome: &str, texto: &str) -> (bool, String, String) {
    let dir = std::env::temp_dir().join(format!("gandr-cst-{nome}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let arquivo = dir.join("programa.gandr");
    std::fs::write(&arquivo, texto).unwrap();
    let saida = Command::new(env!("CARGO_BIN_EXE_gandr"))
        .arg("cst")
        .arg(&arquivo)
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    (
        saida.status.success(),
        String::from_utf8_lossy(&saida.stdout).into_owned(),
        String::from_utf8_lossy(&saida.stderr).into_owned(),
    )
}

#[test]
fn mostra_a_arvore_com_trivia() {
    let (ok, saida, erros) = rodar("ok", "escreva(1); // oi\n");
    assert!(ok, "{erros}");
    assert_eq!(
        saida,
        "\
Arquivo@0..18
  ComandoExpr@0..11
    ExprChamada@0..10
      ExprNome@0..7
        Nome@0..7 \"escreva\"
      ListaArgumentos@7..10
        AbreParen@7..8 \"(\"
        ExprLiteral@8..9
          Inteiro@8..9 \"1\"
        FechaParen@9..10 \")\"
    PontoEVirgula@10..11 \";\"
  Espaco@11..12 \" \"
  ComentarioLinha@12..17 \"// oi\"
  QuebraLinha@17..18 \"\\n\"
"
    );
}

#[test]
fn com_erro_mostra_a_arvore_e_o_diagnostico() {
    let (ok, saida, erros) = rodar("erro", "var = 1\n");
    assert!(!ok);
    assert!(saida.starts_with("Arquivo@0..8\n  Erro@0..7\n"), "{saida}");
    assert!(erros.contains("E1001"), "{erros}");
}
