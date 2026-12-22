//! O coletor dos objetos (o monte): valores que o Rust guarda fora da
//! máquina entre uma chamada e outra (núcleos paralelos, geradores parados,
//! memória de `@memorizar`, variantes sem campos, observadores) continuam
//! vivos. Cada programa roda com a coleta normal e com a coleta em todo
//! ponto seguro (`GANDR_MONTE_SEMPRE=1`), no nativo e no interpretador, e
//! a saída tem de ser a esperada nos quatro.

use std::process::{Command, Stdio};

fn rodar(prog: &str, sempre: bool, nativo: bool, nucleos: &str) -> (String, String, i32) {
    let mut c = Command::new(env!("CARGO_BIN_EXE_gandr"));
    if !nativo {
        c.arg("--sem-nativo");
    }
    c.args(["-c", prog])
        .env("NO_COLOR", "1")
        .env("GANDR_NUCLEOS", nucleos)
        .stdin(Stdio::null());
    if sempre {
        c.env("GANDR_MONTE_SEMPRE", "1");
    } else {
        c.env_remove("GANDR_MONTE_SEMPRE");
    }
    let s = c.output().unwrap();
    (
        String::from_utf8_lossy(&s.stdout).into_owned(),
        String::from_utf8_lossy(&s.stderr).into_owned(),
        s.status.code().unwrap_or(-1),
    )
}

fn confere(prog: &str, esperado: &str) {
    for nucleos in ["1", "4"] {
        for sempre in [false, true] {
            for nativo in [true, false] {
                let (saida, erro, codigo) = rodar(prog, sempre, nativo, nucleos);
                assert_eq!(
                    (saida.as_str(), codigo),
                    (esperado, 0),
                    "núcleos {nucleos}, coleta sempre {sempre}, nativo {nativo}\nerro: {erro}\n{prog}"
                );
            }
        }
    }
}

/// Lixo bastante para várias coletas no meio.
const LIXO: &str =
    "classe Lixo { n: inteiro; prox: Lixo? = nulo; construtor(n: inteiro) { isto.n = n; } }
funcao sujar(): inteiro {
    var s = 0;
    para i de 1 ate 30000 {
        var a = novo Lixo(i);
        var b = novo Lixo(-i);
        a.prox = b;
        b.prox = a;
        s = s + a.n + b.n;
    }
    retorna s;
}
";

/// Os itens que o núcleo ainda não rodou ficam só com o Rust; os objetos
/// novos de cada volta tomariam o lugar deles se o coletor os soltasse.
#[test]
fn paralelo_com_objetos_nos_itens() {
    let prog = r#"classe Caixa { v: inteiro; construtor(v: inteiro) { isto.v = v; } }
funcao caixas(): Caixa[] {
    var r: Caixa[] = [];
    para i de 1 ate 3000 { r.adicionar(novo Caixa(i)); }
    retorna r;
}
paralelo para cada c em caixas() {
    se c.v < 1 { escreva("errado ${c.v}"); }
    var guarda: Caixa[] = [];
    para j de 1 ate 20 { guarda.adicionar(novo Caixa(-1)); }
}
escreva("fim");
"#;
    confere(prog, "fim\n");
}

#[test]
fn tarefa_com_objetos_no_resultado() {
    let prog = format!(
        "{LIXO}
classe Par {{ a: inteiro; b: inteiro; construtor(a: inteiro, b: inteiro) {{ isto.a = a; isto.b = b; }} }}
funcao montar(n: inteiro): Par[] {{
    var r: Par[] = [];
    para i de 1 ate n {{ r.adicionar(novo Par(i, sujar() + i)); }}
    retorna r;
}}
var t1 = tarefa montar(3);
var t2 = tarefa montar(4);
var lixo = sujar();
var x = aguardar t2;
var y = aguardar t1;
escreva(tamanho(x), tamanho(y), x[3].b, y[2].a, lixo);
"
    );
    confere(&prog, "4 3 4 3 0\n");
}

#[test]
fn gerador_parado_segura_os_objetos() {
    let prog = r#"classe No { v: inteiro; prox: No? = nulo; construtor(v: inteiro) { isto.v = v; } }
funcao lista(n: inteiro): Iteravel<inteiro> {
    var cabeca: No? = nulo;
    para i de 1 ate n {
        var novoNo = novo No(i);
        novoNo.prox = cabeca;
        cabeca = novoNo;
    }
    var atual = cabeca;
    enquanto var no = atual {
        produzir no.v;
        atual = no.prox;
    }
}
var soma = 0;
para cada x em lista(500) {
    var guarda: No[] = [];
    para j de 1 ate 20 { guarda.adicionar(novo No(-1000000)); }
    soma = soma + x;
}
escreva(soma);
"#;
    confere(prog, "125250\n");
}

/// A memória guarda a chave pelo endereço do objeto: um objeto novo no
/// lugar de um varrido não pode achar o resultado do antigo.
#[test]
fn memorizar_com_objetos_na_chave() {
    let prog = r#"classe Caixa { v: inteiro; construtor(v: inteiro) { isto.v = v; } }
@memorizar
funcao valor(c: Caixa): inteiro { retorna c.v; }
var total = 0;
para i de 1 ate 200 {
    var c = novo Caixa(i);
    total = total + valor(c);
}
escreva(total);
"#;
    confere(prog, "20100\n");
}

#[test]
fn variantes_sem_campos_e_estaticos_sobrevivem() {
    let prog = format!(
        "{LIXO}
enumeracao Cor {{ Vermelho, Azul }}
classe Registro {{
    estatico ultimo: Lixo? = nulo;
}}
funcao cor(i: inteiro): Cor {{ se i % 2 == 0 {{ retorna Cor.Vermelho; }} retorna Cor.Azul; }}
var vermelhos = 0;
para i de 1 ate 6 {{
    Registro.ultimo = novo Lixo(i);
    var s = sujar();
    se cor(i) == Cor.Vermelho {{ vermelhos = vermelhos + 1 + s; }}
}}
escreva(vermelhos, Registro.ultimo!.n, Cor.Azul);
paralelo para cada i em 1..=4 {{
    var s = sujar();
    se cor(i) == Cor.Azul {{ escreva(i + s); }}
}}
"
    );
    confere(&prog, "3 6 Azul\n1\n3\n");
}

#[test]
fn testes_capturam_objetos_entre_coletas() {
    // o testador guarda os testes fora da máquina até rodar cada um
    let dir = std::env::temp_dir().join(format!("gandr-monte-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let arq = dir.join("caixas.teste.gandr");
    std::fs::write(
        &arq,
        format!(
            "importar {{ teste, afirmar }} de testes;
{LIXO}
classe Caixa {{ v: inteiro; construtor(v: inteiro) {{ isto.v = v; }} }}
funcao registrar(n: inteiro) {{
    var c = novo Caixa(n);
    teste(\"caixa ${{n}}\", funcao() {{
        afirmar.igual(sujar(), 0);
        afirmar.igual(c.v, n);
    }});
}}
para i de 1 ate 5 {{ registrar(i); }}
"
        ),
    )
    .unwrap();
    for sempre in [false, true] {
        let mut c = Command::new(env!("CARGO_BIN_EXE_gandr"));
        c.args(["testar", &arq.to_string_lossy()])
            .env("NO_COLOR", "1")
            .stdin(Stdio::null());
        if sempre {
            c.env("GANDR_MONTE_SEMPRE", "1");
        }
        let s = c.output().unwrap();
        let saida = String::from_utf8_lossy(&s.stdout);
        assert_eq!(s.status.code(), Some(0), "coleta sempre {sempre}:\n{saida}");
        assert!(
            saida.contains("5 passaram"),
            "coleta sempre {sempre}:\n{saida}"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}
