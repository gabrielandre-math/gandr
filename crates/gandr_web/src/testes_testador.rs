//! Testes da aba Testes do editor web (`testar_projeto`).

use super::*;

fn projeto(arquivos: &[(&str, &str)]) -> ProjetoWeb {
    let mut j = Json::objeto();
    for (n, t) in arquivos {
        j.inserir(n, *t);
    }
    ProjetoWeb::ler(&Json::objeto().com("arquivos", j).escrever()).expect("projeto válido")
}

fn numero(j: &Json, chave: &str) -> i64 {
    j.obter(chave).and_then(Json::inteiro).unwrap_or(-1)
}

fn texto<'a>(j: &'a Json, chave: &str) -> &'a str {
    j.obter(chave).and_then(Json::texto).unwrap_or_default()
}

fn arquivos(j: &Json) -> &[Json] {
    j.obter("arquivos").and_then(Json::lista).unwrap_or(&[])
}

fn testes(j: &Json) -> &[Json] {
    j.obter("testes").and_then(Json::lista).unwrap_or(&[])
}

fn ler_exemplo(caminho: &str) -> String {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../exemplos");
    std::fs::read_to_string(raiz.join(caminho)).expect("exemplo existe")
}

const CONTAS: &str = "exportar função dobro(x: inteiro): inteiro {\n    retorna x * 2;\n}\n";

const TESTES: &str = r#"importar { teste, grupo, afirmar } de testes;
importar { dobro } de "../contas";

grupo("dobro", função() {
    teste("de 2", função() {
        afirmar.igual(dobro(2), 4);
    });
    teste("errado", função() {
        afirmar.igual(dobro(3), 7);
    });
});

teste.pular("ainda não", função() {
    afirmar.verdadeiro(falso);
});

@teste
função dobroDeZero() {
    afirmar.igual(dobro(0), 0);
}
"#;

#[test]
fn roda_os_arquivos_de_teste_do_projeto() {
    let p = projeto(&[
        ("contas.gandr", CONTAS),
        ("testes/contas.teste.gandr", TESTES),
        ("programa.gandr", "escreva(1);\n"),
    ]);
    let r = testar_projeto(&p, None, None, None);
    assert_eq!(arquivos(&r).len(), 1, "{}", r.escrever());
    assert_eq!(numero(&r, "passou"), 2, "{}", r.escrever());
    assert_eq!(numero(&r, "falhou"), 1);
    assert_eq!(numero(&r, "pulado"), 1);
    assert_eq!(numero(&r, "com_erro"), 0);
    let a = &arquivos(&r)[0];
    assert_eq!(texto(a, "arquivo"), "testes/contas.teste.gandr");
    let ts = testes(a);
    let errado = ts
        .iter()
        .find(|t| texto(t, "nome") == "errado")
        .expect("teste errado");
    assert_eq!(texto(errado, "situacao"), "falhou");
    assert_eq!(texto(errado, "nome_completo"), "dobro > errado");
    assert_eq!(texto(errado, "codigo"), "E3040");
    assert_eq!(texto(errado, "arquivo"), "testes/contas.teste.gandr");
    assert_eq!(numero(errado, "linha"), 9);
    assert!(
        texto(errado, "mensagem").contains('7'),
        "{}",
        errado.escrever()
    );
    assert!(ts
        .iter()
        .any(|t| texto(t, "nome") == "dobroDeZero" && texto(t, "situacao") == "passou"));
}

#[test]
fn filtro_e_um_arquivo_so() {
    let p = projeto(&[
        ("contas.gandr", CONTAS),
        ("testes/contas.teste.gandr", TESTES),
        (
            "outro.teste.gandr",
            "importar { teste } de testes;\nteste(\"nada\", função() {});\n",
        ),
    ]);
    let todos = testar_projeto(&p, None, None, None);
    assert_eq!(arquivos(&todos).len(), 2);
    let um = testar_projeto(&p, Some("outro.teste.gandr"), None, None);
    assert_eq!(arquivos(&um).len(), 1);
    assert_eq!(numero(&um, "passou"), 1);
    let filtrado = testar_projeto(&p, None, Some("de 2"), None);
    assert_eq!(numero(&filtrado, "passou"), 1, "{}", filtrado.escrever());
    assert_eq!(numero(&filtrado, "falhou"), 0);
}

#[test]
fn arquivo_que_nao_compila_ou_para_fora_de_um_teste() {
    let p = projeto(&[
        (
            "ruim.teste.gandr",
            "importar { teste } de testes;\nvar x: inteiro = \"a\";\n",
        ),
        (
            "para.teste.gandr",
            "importar { teste } de testes;\nvar v = [1];\nescreva(v[5]);\n",
        ),
    ]);
    let r = testar_projeto(&p, None, None, None);
    assert_eq!(numero(&r, "com_erro"), 2, "{}", r.escrever());
    let ruim = arquivos(&r)
        .iter()
        .find(|a| texto(a, "arquivo") == "ruim.teste.gandr")
        .unwrap();
    assert_eq!(ruim.obter("compilou").and_then(Json::logico), Some(false));
    let para = arquivos(&r)
        .iter()
        .find(|a| texto(a, "arquivo") == "para.teste.gandr")
        .unwrap();
    let erro = para.obter("erro").unwrap();
    assert_eq!(texto(erro, "arquivo"), "para.teste.gandr");
    assert_eq!(numero(erro, "linha"), 3);
}

#[test]
fn laco_infinito_num_teste_para_pelo_limite() {
    let p = projeto(&[(
        "laco.teste.gandr",
        "importar { teste } de testes;\nteste(\"gira\", função() {\n    enquanto verdadeiro {}\n});\nteste(\"ok\", função() {});\n",
    )]);
    let r = testar_projeto(&p, None, None, Some(10_000));
    assert_eq!(numero(&r, "falhou"), 1, "{}", r.escrever());
    assert_eq!(numero(&r, "passou"), 1);
}

#[test]
fn exemplo_da_calculadora_e_afirmar_saida() {
    let p = projeto(&[
        ("media.gandr", &ler_exemplo("media.gandr")),
        (
            "testes/calculadora.gandr",
            &ler_exemplo("testes/calculadora.gandr"),
        ),
        (
            "testes/calculadora.teste.gandr",
            &ler_exemplo("testes/calculadora.teste.gandr"),
        ),
        (
            "testes/programas.teste.gandr",
            &ler_exemplo("testes/programas.teste.gandr"),
        ),
    ]);
    let r = testar_projeto(&p, None, None, None);
    assert_eq!(numero(&r, "falhou"), 0, "{}", r.escrever());
    assert_eq!(numero(&r, "com_erro"), 0, "{}", r.escrever());
    assert!(numero(&r, "passou") >= 10, "{}", r.escrever());
    // afirmar.saída com um programa que não está no projeto
    let sem_media = ProjetoWeb {
        principal: p.principal.clone(),
        arquivos: p
            .arquivos
            .iter()
            .filter(|(n, _)| n.as_str() != "media.gandr")
            .map(|(n, t)| (n.clone(), t.clone()))
            .collect(),
    };
    let r = testar_projeto(&sem_media, Some("testes/programas.teste.gandr"), None, None);
    assert_eq!(numero(&r, "falhou"), 1, "{}", r.escrever());
    let t = &testes(&arquivos(&r)[0])[0];
    assert!(
        texto(t, "mensagem").contains("não encontrei o programa"),
        "{}",
        t.escrever()
    );
}

#[test]
fn abi_de_testar_projeto() {
    let p = r#"{"arquivos": {"a.teste.gandr": "importar { teste, afirmar } de testes;\nteste(\"um\", função() { afirmar.igual(1, 1); });\n"}}"#;
    let vazio = "";
    // SAFETY: os ponteiros apontam para textos válidos durante a chamada.
    let r = unsafe {
        let ptr = abi::testar_projeto(
            p.as_ptr(),
            p.len(),
            vazio.as_ptr(),
            0,
            vazio.as_ptr(),
            0,
            0.0,
        );
        let n = u32::from_le_bytes(std::slice::from_raw_parts(ptr, 4).try_into().unwrap()) as usize;
        let s = String::from_utf8(std::slice::from_raw_parts(ptr.add(4), n).to_vec()).unwrap();
        abi::liberar(ptr, 4 + n);
        s
    };
    let j = Json::ler(&r).unwrap();
    assert_eq!(numero(&j, "passou"), 1, "{r}");
}
