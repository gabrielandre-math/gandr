//! Os módulos `sistema` e `arquivos` fora do ambiente isolado: processos de
//! verdade, variáveis do sistema e o disco. A suíte de conformidade roda
//! isolada (como o corretor), então estes casos ficam aqui.

use gandr_cli::{compilar, executar, nova_vm};
use gandr_vm::Captura;

fn rodar(texto: &str) -> String {
    let c = compilar(texto).unwrap_or_else(|d| panic!("não compilou: {d:?}"));
    let cap = Captura::default();
    let saida = cap.saida.clone();
    let mut vm = nova_vm(Box::new(cap));
    if let Err(e) = executar(&mut vm, &c) {
        panic!("erro na execução: {}", e.mensagem);
    }
    drop(vm);
    let s = saida.borrow().clone();
    s
}

#[cfg(unix)]
#[test]
fn processos_de_verdade() {
    let prog = r#"importar sistema;
var r = sistema.executar("echo", ["olá", "Gandr"]);
escreva(r["código"], r["saída"].aparar(), r["erro"]);
escreva(sistema.executar("false")["código"] != 0);
escreva(sistema.arquitetura().tamanho() > 0, sistema.variáveis().tamanho() > 0);
tente {
    sistema.executar("programa_que_nao_existe_gandr");
} pegue (erro: Erro) {
    escreva(erro.mensagem);
}
"#;
    assert_eq!(
        rodar(prog),
        "0 olá Gandr \nverdadeiro\nverdadeiro verdadeiro\nnão consegui executar \"programa_que_nao_existe_gandr\": o programa não foi encontrado\n"
    );
}

#[test]
fn pastas_no_disco() {
    let base = std::env::temp_dir().join(format!("gandr_sistema_{}", std::process::id()));
    let base = base.to_string_lossy().replace('\\', "/");
    let prog = format!(
        r#"importar arquivos;
var pasta = arquivos.caminho("{base}", "sub");
arquivos.criarPasta(pasta);
var c = arquivos.caminho(pasta, "a.txt");
arquivos.escrever(c, "abc");
escreva(arquivos.tamanho(c), arquivos.éPasta(pasta), arquivos.éArquivo(c));
arquivos.copiar(c, arquivos.caminho(pasta, "b.txt"));
escreva(arquivos.listar(pasta));
tendo arquivos.abrir(c, "a") como f {{
    f.escreverLinha("def");
}}
escreva(arquivos.ler(c));
arquivos.apagar(arquivos.caminho(pasta, "b.txt"));
arquivos.apagar(c);
arquivos.apagar(pasta);
arquivos.apagar("{base}");
escreva(arquivos.existe("{base}"));
"#
    );
    assert_eq!(
        rodar(&prog),
        "3 verdadeiro verdadeiro\n[\"a.txt\", \"b.txt\"]\nabcdef\n\nfalso\n"
    );
}
