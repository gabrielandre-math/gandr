//! Refatorações e geração de código: cada uma com o código de antes e o de
//! depois, pela sessão dos editores. Os marcadores `«` e `»` são a seleção e
//! `‸` é só o cursor.

use gandr_cli::json::Json;
use gandr_cli::lsp::sessao::{consultar, reiniciar};
use std::process::Command;

/// Posição do protocolo (linha, coluna em UTF-16) do byte `pos`.
/// (de, nome, tipo, padrão, valor nas chamadas) de um parâmetro no pedido.
type ParamTeste<'a> = (
    Option<i64>,
    &'a str,
    &'a str,
    Option<&'a str>,
    Option<&'a str>,
);

fn ponto(texto: &str, pos: usize) -> Json {
    let antes = &texto[..pos];
    let linha = antes.matches('\n').count() as i64;
    let col = antes.rsplit('\n').next().unwrap().encode_utf16().count() as i64;
    Json::objeto().com("line", linha).com("character", col)
}

/// Byte de uma posição do protocolo.
fn byte(texto: &str, p: &Json) -> usize {
    let linha = p.obter("line").and_then(Json::inteiro).unwrap() as usize;
    let col = p.obter("character").and_then(Json::inteiro).unwrap() as usize;
    let mut ini = 0;
    for _ in 0..linha {
        ini += texto[ini..].find('\n').unwrap() + 1;
    }
    let mut u = 0;
    for (i, c) in texto[ini..].char_indices() {
        if u >= col {
            return ini + i;
        }
        u += c.len_utf16();
    }
    texto.len()
}

/// Tira os marcadores: (texto, início, fim).
fn marcas(texto: &str) -> (String, usize, usize) {
    if let Some(p) = texto.find('‸') {
        return (texto.replacen('‸', "", 1), p, p);
    }
    let a = texto.find('«').expect("sem seleção");
    let limpo = texto.replacen('«', "", 1);
    let b = limpo.find('»').expect("sem fim da seleção");
    (limpo.replacen('»', "", 1), a, b)
}

/// As ações para a marca de `ativo` (com `only` se dado).
fn acoes(outros: &[(&str, &str)], ativo: &str, texto: &str, only: &[&str]) -> (String, Vec<Json>) {
    let (limpo, a, b) = marcas(texto);
    let mut arquivos: Vec<(String, String)> = outros
        .iter()
        .map(|(n, t)| (n.to_string(), t.to_string()))
        .collect();
    arquivos.push((ativo.to_string(), limpo.clone()));
    reiniciar();
    let mut ctx = Json::objeto().com("diagnostics", Json::Lista(Vec::new()));
    if !only.is_empty() {
        ctx = ctx.com(
            "only",
            Json::Lista(only.iter().map(|o| Json::from(*o)).collect()),
        );
    }
    let r = consultar(
        &arquivos,
        ativo,
        "textDocument/codeAction",
        Json::objeto()
            .com(
                "range",
                Json::objeto()
                    .com("start", ponto(&limpo, a))
                    .com("end", ponto(&limpo, b)),
            )
            .com("context", ctx),
    );
    let res = r
        .obter("resultado")
        .unwrap_or_else(|| panic!("erro: {}", r.escrever()));
    (limpo, res.lista().map(<[Json]>::to_vec).unwrap_or_default())
}

fn titulos(v: &[Json]) -> Vec<String> {
    v.iter()
        .map(|j| {
            j.obter("title")
                .and_then(Json::texto)
                .unwrap_or("")
                .to_string()
        })
        .collect()
}

/// Aplica as edições de uma ação a um arquivo.
fn aplicar_em(texto: &str, edits: &[Json]) -> String {
    let mut v: Vec<(usize, usize, String)> = edits
        .iter()
        .map(|e| {
            let r = e.obter("range").unwrap();
            (
                byte(texto, r.obter("start").unwrap()),
                byte(texto, r.obter("end").unwrap()),
                e.obter("newText")
                    .and_then(Json::texto)
                    .unwrap()
                    .to_string(),
            )
        })
        .collect();
    v.sort_by_key(|x| (x.0, x.1));
    let mut s = String::new();
    let mut ult = 0;
    for (a, b, n) in v {
        s.push_str(&texto[ult..a]);
        s.push_str(&n);
        ult = b;
    }
    s.push_str(&texto[ult..]);
    s
}

/// Aplica a ação de título `titulo`: devolve os arquivos mudados (nome, texto novo).
fn aplicar_projeto(
    outros: &[(&str, &str)],
    ativo: &str,
    texto: &str,
    titulo: &str,
    only: &[&str],
) -> Vec<(String, String)> {
    let (limpo, v) = acoes(outros, ativo, texto, only);
    let acao = v
        .iter()
        .find(|j| j.obter("title").and_then(Json::texto) == Some(titulo))
        .unwrap_or_else(|| panic!("sem a ação `{titulo}` em {:?}", titulos(&v)));
    let mudancas = acao
        .obter("edit")
        .and_then(|e| e.obter("changes"))
        .and_then(|m| match m {
            Json::Objeto(v) => Some(v),
            _ => None,
        })
        .expect("sem edição");
    let mut saida = Vec::new();
    for (nome, edits) in mudancas {
        let orig = if nome == ativo {
            limpo.clone()
        } else {
            outros
                .iter()
                .find(|(n, _)| *n == nome.as_str())
                .unwrap_or_else(|| panic!("arquivo desconhecido {nome}"))
                .1
                .to_string()
        };
        saida.push((nome.clone(), aplicar_em(&orig, edits.lista().unwrap())));
    }
    saida
}

/// Aplica a ação no arquivo único `principal.gd` e devolve o texto novo.
fn aplicar(texto: &str, titulo: &str) -> String {
    aplicar_so(texto, titulo, &[])
}

fn aplicar_so(texto: &str, titulo: &str, only: &[&str]) -> String {
    let r = aplicar_projeto(&[], "principal.gd", texto, titulo, only);
    r.into_iter()
        .find(|(n, _)| n == "principal.gd")
        .map(|x| x.1)
        .unwrap()
}

/// A ação existe?
fn tem(texto: &str, titulo: &str) -> bool {
    titulos(&acoes(&[], "principal.gd", texto, &[]).1)
        .iter()
        .any(|t| t == titulo)
}

/// Roda um programa e devolve a saída (e falha se der erro).
fn rodar(codigo: &str) -> String {
    let dir = std::env::temp_dir().join(format!("gandr-refatorar-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let arq = dir.join(format!("p{n}.gd"));
    std::fs::write(&arq, codigo).unwrap();
    let s = Command::new(env!("CARGO_BIN_EXE_gandr"))
        .arg(&arq)
        .output()
        .unwrap();
    assert!(
        s.status.success(),
        "o código não roda:\n{codigo}\n{}",
        String::from_utf8_lossy(&s.stderr)
    );
    String::from_utf8_lossy(&s.stdout).into_owned()
}

/// Antes e depois rodam com a mesma saída.
fn mesma_saida(antes: &str, depois: &str) {
    let (limpo, _, _) = marcas(antes);
    assert_eq!(rodar(&limpo), rodar(depois), "depois:\n{depois}");
}

// ----- extrair --------------------------------------------------------------------------------

#[test]
fn extrair_variavel() {
    let antes = "var preco = 10;\nescreva(«preco * 2 + 1»);\n";
    let depois = aplicar(antes, "Extrair variável");
    assert_eq!(
        depois,
        "var preco = 10;\nvar valor = preco * 2 + 1;\nescreva(valor);\n"
    );
    mesma_saida(antes, &depois);
}

#[test]
fn extrair_variavel_dentro_do_bloco_e_das_ocorrencias() {
    let antes = "função f(n: inteiro): inteiro {\n    se n > 0 {\n        escreva(«n * 3»);\n        retorna n * 3 + 1;\n    }\n    retorna 0;\n}\nescreva(f(2));\n";
    let depois = aplicar(antes, "Extrair variável");
    assert_eq!(depois, "função f(n: inteiro): inteiro {\n    se n > 0 {\n        var valor = n * 3;\n        escreva(valor);\n        retorna n * 3 + 1;\n    }\n    retorna 0;\n}\nescreva(f(2));\n");
    let todas = aplicar(antes, "Extrair variável das 2 ocorrências");
    assert_eq!(todas, "função f(n: inteiro): inteiro {\n    se n > 0 {\n        var valor = n * 3;\n        escreva(valor);\n        retorna valor + 1;\n    }\n    retorna 0;\n}\nescreva(f(2));\n");
    mesma_saida(antes, &todas);
}

#[test]
fn extrair_variavel_nao_sobe_da_condicao_do_laco() {
    assert!(!tem(
        "var i = 0;\nenquanto «i + 1» < 3 {\n    i += 1;\n}\n",
        "Extrair variável"
    ));
    assert!(tem(
        "var i = 0;\nenquanto «i + 1» < 3 {\n    i += 1;\n}\n",
        "Extrair função"
    ));
}

#[test]
fn extrair_constante() {
    let antes = "função area(r: real): real {\n    retorna «3.14159» * r * r;\n}\nescreva(area(2.0));\nescreva(3.14159);\n";
    let depois = aplicar(antes, "Extrair constante");
    assert_eq!(depois, "const VALOR = 3.14159;\n\nfunção area(r: real): real {\n    retorna VALOR * r * r;\n}\nescreva(area(2.0));\nescreva(3.14159);\n");
    let todas = aplicar(antes, "Extrair constante das 2 ocorrências");
    assert_eq!(todas, "const VALOR = 3.14159;\n\nfunção area(r: real): real {\n    retorna VALOR * r * r;\n}\nescreva(area(2.0));\nescreva(VALOR);\n");
    mesma_saida(antes, &todas);
    let t = aplicar("escreva(«\"Digite a nota\"»);\n", "Extrair constante");
    assert_eq!(
        t,
        "const DIGITE_A_NOTA = \"Digite a nota\";\n\nescreva(DIGITE_A_NOTA);\n"
    );
}

#[test]
fn extrair_funcao_de_instrucoes_com_entrada_e_saida() {
    let antes = "var notas = [7, 8, 10];\n«var soma = 0;\npara cada n em notas {\n    soma += n;\n}»\nescreva(soma);\n";
    let depois = aplicar(antes, "Extrair função");
    assert_eq!(depois, "var notas = [7, 8, 10];\nfunção novaFunção(notas: inteiro[]): inteiro {\n    var soma = 0;\n    para cada n em notas {\n        soma += n;\n    }\n    retorna soma;\n}\n\nvar soma = novaFunção(notas);\nescreva(soma);\n");
    mesma_saida(antes, &depois);
}

#[test]
fn extrair_funcao_que_altera_uma_variavel() {
    let antes = "função main() {\n    var total = 1;\n    «total = total * 5;\n    total += 2;»\n    escreva(total);\n}\nmain();\n";
    let depois = aplicar(antes, "Extrair função");
    assert_eq!(depois, "função main() {\n    var total = 1;\n    total = novaFunção(total);\n    escreva(total);\n}\n\nfunção novaFunção(total: inteiro): inteiro {\n    total = total * 5;\n    total += 2;\n    retorna total;\n}\nmain();\n");
    mesma_saida(antes, &depois);
}

#[test]
fn extrair_funcao_recusa_retorna_no_meio() {
    assert!(!tem("função f(n: inteiro): inteiro {\n    «se n > 1 {\n        retorna 1;\n    }»\n    retorna 0;\n}\n", "Extrair função"));
}

#[test]
fn extrair_metodo_numa_classe() {
    let antes = "classe Conta {\n    saldo: real = 0.0;\n    depositar(v: real) {\n        «isto.saldo = isto.saldo + v;»\n    }\n}\nvar c = novo Conta();\nc.depositar(5.0);\nescreva(c.saldo);\n";
    let depois = aplicar(antes, "Extrair método");
    assert_eq!(depois, "classe Conta {\n    saldo: real = 0.0;\n    depositar(v: real) {\n        isto.novoMétodo(v);\n    }\n\n    novoMétodo(v: real) {\n        isto.saldo = isto.saldo + v;\n    }\n}\nvar c = novo Conta();\nc.depositar(5.0);\nescreva(c.saldo);\n");
    mesma_saida(antes, &depois);
}

#[test]
fn extrair_funcao_de_uma_expressao() {
    let antes = "var a = 3;\nvar b = 4;\nescreva(«a * a + b * b»);\n";
    let depois = aplicar(antes, "Extrair função");
    assert_eq!(depois, "var a = 3;\nvar b = 4;\nfunção novaFunção(a: inteiro, b: inteiro): inteiro {\n    retorna a * a + b * b;\n}\n\nescreva(novaFunção(a, b));\n");
    mesma_saida(antes, &depois);
}

// ----- embutir --------------------------------------------------------------------------------

#[test]
fn embutir_variavel_poe_parenteses_quando_precisa() {
    let antes = "var a = 2;\nvar so‸ma = a + 1;\nescreva(soma * 3);\nescreva(soma);\n";
    let depois = aplicar(antes, "Embutir variável `soma`");
    assert_eq!(
        depois,
        "var a = 2;\nescreva((a + 1) * 3);\nescreva(a + 1);\n"
    );
    mesma_saida(antes, &depois);
}

#[test]
fn embutir_variavel_recusa_quando_muda() {
    assert!(!tem(
        "var x‸ = 1;\nx = 2;\nescreva(x);\n",
        "Embutir variável `x`"
    ));
    assert!(!tem(
        "var a = 1;\nvar x‸ = a;\na = 5;\nescreva(x);\n",
        "Embutir variável `x`"
    ));
}

#[test]
fn embutir_funcao_numa_chamada_e_em_todas() {
    let antes = "função dobro(n: inteiro): inteiro {\n    retorna n * 2;\n}\nescreva(dob‸ro(3) + 1);\nescreva(dobro(4 + 1));\n";
    let uma = aplicar(antes, "Embutir função `dobro` nesta chamada");
    assert_eq!(uma, "função dobro(n: inteiro): inteiro {\n    retorna n * 2;\n}\nescreva(3 * 2 + 1);\nescreva(dobro(4 + 1));\n");
    let todas = aplicar(
        antes,
        "Embutir função `dobro` em todas as chamadas e apagar",
    );
    assert_eq!(todas, "escreva(3 * 2 + 1);\nescreva((4 + 1) * 2);\n");
    mesma_saida(antes, &todas);
}

#[test]
fn embutir_metodo_troca_isto_pelo_objeto() {
    let antes = "classe P {\n    x: inteiro = 1;\n    dobroX(): inteiro {\n        retorna isto.x * 2;\n    }\n    mostrar() {\n        escreva(isto.dob‸roX());\n    }\n}\nnovo P().mostrar();\n";
    let depois = aplicar(
        antes,
        "Embutir método `dobroX` em todas as chamadas e apagar",
    );
    assert_eq!(depois, "classe P {\n    x: inteiro = 1;\n    mostrar() {\n        escreva(isto.x * 2);\n    }\n}\nnovo P().mostrar();\n");
    mesma_saida(antes, &depois);
}

// ----- apagar com segurança -------------------------------------------------------------------

#[test]
fn apagar_com_seguranca_variavel_funcao_e_parametro() {
    let v = aplicar(
        "var so‸bra = 3;\nescreva(1);\n",
        "Apagar `sobra` com segurança",
    );
    assert_eq!(v, "escreva(1);\n");
    assert!(!tem(
        "var us‸ada = 3;\nescreva(usada);\n",
        "Apagar `usada` com segurança"
    ));
    let f = aplicar(
        "/// Nunca chamada.\nfunção ve‸lha() {\n    escreva(0);\n}\nescreva(1);\n",
        "Apagar `velha` com segurança",
    );
    assert_eq!(f, "escreva(1);\n");
    let antes = "função f(a: inteiro, so‸bra: texto, b: inteiro): inteiro {\n    retorna a + b;\n}\nescreva(f(1, \"x\", 2));\n";
    let p = aplicar(antes, "Apagar `sobra` com segurança");
    assert_eq!(
        p,
        "função f(a: inteiro, b: inteiro): inteiro {\n    retorna a + b;\n}\nescreva(f(1, 2));\n"
    );
    mesma_saida(antes, &p);
    let efeito = aplicar(
        "função g(): inteiro {\n    escreva(\"oi\");\n    retorna 1;\n}\nvar nu‸nca = g();\n",
        "Apagar `nunca` com segurança",
    );
    assert_eq!(
        efeito,
        "função g(): inteiro {\n    escreva(\"oi\");\n    retorna 1;\n}\ng();\n"
    );
}

// ----- envolver -------------------------------------------------------------------------------

#[test]
fn envolver_com_se_para_e_tente() {
    let antes = "var n = 3;\n«escreva(n);\nescreva(n * 2);»\n";
    assert_eq!(
        aplicar_so(antes, "Envolver com se", &["refactor.surround"]),
        "var n = 3;\nse condição {\n    escreva(n);\n    escreva(n * 2);\n}\n"
    );
    assert_eq!(
        aplicar(antes, "Envolver com para"),
        "var n = 3;\npara i de 1 até n {\n    escreva(n);\n    escreva(n * 2);\n}\n"
    );
    assert_eq!(
        aplicar(antes, "Envolver com tente / pegue"),
        "var n = 3;\ntente {\n    escreva(n);\n    escreva(n * 2);\n} pegue (erro) {\n    \n}\n"
    );
    // Só o cursor: a linha dele.
    let linha = aplicar_so(
        "função f() {\n    escre‸va(1);\n}\n",
        "Envolver com enquanto",
        &["refactor.surround"],
    );
    assert_eq!(
        linha,
        "função f() {\n    enquanto condição {\n        escreva(1);\n    }\n}\n"
    );
    let pc = aplicar("var v = [1, 2];\n«escreva(v);»\n", "Envolver com para cada");
    assert_eq!(
        pc,
        "var v = [1, 2];\npara cada item em lista {\n    escreva(v);\n}\n"
    );
    rodar("tente {\n    escreva(1);\n} pegue (erro) {\n    \n}\n");
    // Variável usada depois não pode ficar presa dentro do bloco.
    assert!(!tem("«var x = 1;»\nescreva(x);\n", "Envolver com se"));
}

#[test]
fn a_selecao_do_marcador_vem_junto() {
    let (_, v) = acoes(
        &[],
        "principal.gd",
        "«escreva(1);»\n",
        &["refactor.surround"],
    );
    let se = v
        .iter()
        .find(|j| j.obter("title").and_then(Json::texto) == Some("Envolver com se"))
        .unwrap();
    let sel = se.obter("gandr").and_then(|g| g.obter("selecao")).unwrap();
    let ini = sel.obter("start").unwrap();
    assert_eq!(ini.obter("character").and_then(Json::inteiro), Some(3));
    assert_eq!(
        sel.obter("end")
            .unwrap()
            .obter("character")
            .and_then(Json::inteiro),
        Some(11)
    );
}

// ----- gerar ----------------------------------------------------------------------------------

#[test]
fn gerar_construtor_paratexto_igualdade_e_dispersao() {
    let antes =
        "classe Ponto {\n    x: inteiro;\n    y: inteiro;\n    nome: texto = \"p\";\n‸\n}\n";
    let k = aplicar(antes, "Gerar construtor");
    assert_eq!(k, "classe Ponto {\n    x: inteiro;\n    y: inteiro;\n    nome: texto = \"p\";\n\n    construtor(x: inteiro, y: inteiro) {\n        isto.x = x;\n        isto.y = y;\n    }\n}\n");
    let t = aplicar(antes, "Gerar paraTexto()");
    assert!(t.contains("    paraTexto(): texto {\n        retorna \"Ponto(x: ${isto.x}, y: ${isto.y}, nome: ${isto.nome})\";\n    }\n"), "{t}");
    let ig = aplicar(antes, "Gerar igualdade e dispersão");
    assert!(ig.contains("    operador ==(outro: Ponto): lógico {\n        retorna isto.x == outro.x e isto.y == outro.y e isto.nome == outro.nome;\n    }\n\n    dispersão(): inteiro {\n        var h = 17;\n"), "{ig}");
    // Tudo junto roda e funciona.
    let mut tudo = k.clone();
    for titulo in ["Gerar paraTexto()", "Gerar igualdade e dispersão"] {
        let pos = tudo.rfind("    }\n}").unwrap() + 6;
        let marcado = format!("{}‸{}", &tudo[..pos], &tudo[pos..]);
        tudo = aplicar(&marcado, titulo);
    }
    tudo.push_str("var a = novo Ponto(1, 2);\nvar b = novo Ponto(1, 2);\nescreva(a);\nescreva(a == b);\nescreva(a.dispersão() == b.dispersão());\nvar s = #{a, b};\nescreva(s.tamanho());\n");
    assert_eq!(
        rodar(&tudo),
        "Ponto(x: 1, y: 2, nome: p)\nverdadeiro\nverdadeiro\n1\n"
    );
}

#[test]
fn gerar_construtor_chama_o_da_mae_e_sobrescreve() {
    let antes = "classe Base {\n    nome: texto;\n    construtor(nome: texto) {\n        isto.nome = nome;\n    }\n    paraTexto(): texto {\n        retorna isto.nome;\n    }\n}\nclasse Filha herda Base {\n    idade: inteiro;\n‸\n}\n";
    let k = aplicar(antes, "Gerar construtor");
    assert!(k.contains("    construtor(nome: texto, idade: inteiro) {\n        super.construtor(nome);\n        isto.idade = idade;\n    }\n"), "{k}");
    let t = aplicar(antes, "Gerar paraTexto()");
    assert!(
        t.contains("    @sobrescreve\n    paraTexto(): texto {\n"),
        "{t}"
    );
    assert!(!tem(
        "classe A {\n    construtor() {\n        escreva(‸1);\n    }\n}\n",
        "Gerar paraTexto()"
    ));
}

#[test]
fn adicionar_os_casos_que_faltam_no_escolha() {
    let antes = "enumeração Forma {\n    Circulo(raio: real)\n    Quadrado(lado: real)\n    Ponto\n}\nvar f = Forma.Ponto;\nesc‸olha f {\n    caso Forma.Circulo(r):\n        escreva(r);\n}\n";
    let depois = aplicar(antes, "Adicionar os 2 casos que faltam");
    assert_eq!(depois, "enumeração Forma {\n    Circulo(raio: real)\n    Quadrado(lado: real)\n    Ponto\n}\nvar f = Forma.Ponto;\nescolha f {\n    caso Forma.Circulo(r):\n        escreva(r);\n    caso Forma.Quadrado(lado):\n    caso Forma.Ponto:\n}\n");
    rodar(&depois);
}

#[test]
fn criar_funcao_e_classe_a_partir_do_uso() {
    let antes = "var n = 4;\nescreva(do‸bro(n, \"x\"));\n";
    let depois = aplicar(antes, "Criar função `dobro`");
    assert_eq!(depois, "var n = 4;\nescreva(dobro(n, \"x\"));\n\nfunção dobro(n: inteiro, mensagem: texto): qualquer {\n    falhar novo Erro(\"ainda não implementado\");\n}\n");
    // Chamada sozinha não ganha tipo de retorno; dentro de uma função, entra logo depois dela.
    let antes = "função f() {\n    av‸isar(3 * 2);\n}\nf();\n";
    let depois = aplicar(antes, "Criar função `avisar`");
    assert_eq!(depois, "função f() {\n    avisar(3 * 2);\n}\n\nfunção avisar(valor: inteiro) {\n    falhar novo Erro(\"ainda não implementado\");\n}\nf();\n");
    let antes = "var c = novo Cai‸xa(3, \"a\");\nescreva(c.valor);\n";
    let depois = aplicar(antes, "Criar classe `Caixa`");
    assert_eq!(depois, "var c = novo Caixa(3, \"a\");\nescreva(c.valor);\n\nclasse Caixa {\n    valor: inteiro;\n    mensagem: texto;\n\n    construtor(valor: inteiro, mensagem: texto) {\n        isto.valor = valor;\n        isto.mensagem = mensagem;\n    }\n}\n");
    assert_eq!(rodar(&depois), "3\n");
}

#[test]
fn criar_metodo_e_campo_a_partir_do_uso() {
    let classe = "classe Conta {\n    saldo: real;\n\n    construtor(saldo: real) {\n        isto.saldo = saldo;\n    }\n}\n";
    let antes = format!("{classe}var c = novo Conta(10.0);\nvar ok: lógico = c.saq‸ue(2.5);\n");
    let depois = aplicar(&antes, "Criar método `saque` em Conta");
    assert!(depois.contains("        isto.saldo = saldo;\n    }\n\n    saque(valor: real): lógico {\n        falhar novo Erro(\"ainda não implementado\");\n    }\n}\n"), "{depois}");
    let antes =
        format!("{classe}var c = novo Conta(10.0);\nc.do‸no = \"Ana\";\nescreva(c.dono);\n");
    let depois = aplicar(&antes, "Criar campo `dono` em Conta");
    assert!(
        depois.starts_with("classe Conta {\n    saldo: real;\n    dono: texto;\n\n"),
        "{depois}"
    );
    assert_eq!(rodar(&depois), "Ana\n");
    // Classe em outro arquivo do projeto.
    let mudou = aplicar_projeto(
        &[("conta.gandr", &format!("exportar {classe}"))],
        "main.gandr",
        "importar { Conta } de \"conta\";\nvar c = novo Conta(1.0);\nc.fe‸char();\n",
        "Criar método `fechar` em Conta",
        &[],
    );
    assert_eq!(mudou.len(), 1);
    assert_eq!(mudou[0].0, "conta.gandr");
    assert!(
        mudou[0].1.contains("    fechar() {\n        falhar"),
        "{}",
        mudou[0].1
    );
}

/// Pede a mudança de assinatura no cursor: (arquivo, texto novo) de cada mudança, ou o erro.
fn mudar_assinatura(
    outros: &[(&str, &str)],
    ativo: &str,
    texto: &str,
    params: &[ParamTeste],
    retorno: Option<&str>,
) -> Result<Vec<(String, String)>, String> {
    let (limpo, a, _) = marcas(texto);
    let mut arquivos: Vec<(String, String)> = outros
        .iter()
        .map(|(n, t)| (n.to_string(), t.to_string()))
        .collect();
    arquivos.push((ativo.to_string(), limpo.clone()));
    reiniciar();
    let lista: Vec<Json> = params
        .iter()
        .map(|(de, nome, tipo, padrao, valor)| {
            let mut j = Json::objeto().com("nome", *nome).com("tipo", *tipo);
            if let Some(d) = de {
                j = j.com("de", *d);
            }
            if let Some(p) = padrao {
                j = j.com("padrao", *p);
            }
            if let Some(v) = valor {
                j = j.com("valor", *v);
            }
            j
        })
        .collect();
    let mut p = Json::objeto()
        .com("position", ponto(&limpo, a))
        .com("parametros", Json::Lista(lista));
    if let Some(r) = retorno {
        p = p.com("retorno", r);
    }
    let r = consultar(&arquivos, ativo, "gandr/mudarAssinatura", p);
    if let Some(e) = r.obter("erro") {
        return Err(e.texto().unwrap_or("").to_string());
    }
    let res = r.obter("resultado").unwrap();
    let Some(Json::Objeto(m)) = res.obter("changes") else {
        panic!("sem mudanças: {}", r.escrever())
    };
    Ok(m.iter()
        .map(|(nome, edits)| {
            let orig = if nome == ativo {
                limpo.clone()
            } else {
                outros
                    .iter()
                    .find(|(n, _)| *n == nome.as_str())
                    .unwrap()
                    .1
                    .to_string()
            };
            (nome.clone(), aplicar_em(&orig, edits.lista().unwrap()))
        })
        .collect())
}

fn mudar_um(texto: &str, params: &[ParamTeste], retorno: Option<&str>) -> Result<String, String> {
    mudar_assinatura(&[], "principal.gd", texto, params, retorno)
        .map(|v| v.into_iter().next().map(|x| x.1).unwrap_or_default())
}

#[test]
fn mudar_assinatura_reordena_renomeia_acrescenta_e_tira() {
    let antes = "função pre‸ço(base: real, taxa: real, extra: real): real {\n    retorna base * (1 + taxa) + 0 * extra;\n}\nescreva(preço(100.0, 0.1, 5.0));\nescreva(preço(taxa: 0.2, base: 10.0, extra: 1.0));\nvar f = preço(preço(1.0, 0.0, 0.0), 0.5, 0.0);\nescreva(f);\n";
    // Troca a ordem, renomeia `taxa`, tira `extra` (só usado como 0 * extra: recusa) e acrescenta `desconto`.
    let e = mudar_um(
        antes,
        &[
            (Some(1), "juros", "real", None, None),
            (Some(0), "base", "real", None, None),
        ],
        None,
    )
    .unwrap_err();
    assert!(e.contains("`extra` ainda é usado no corpo"), "{e}");
    let antes = antes.replace(" + 0 * extra", "");
    let depois = mudar_um(
        &antes,
        &[
            (Some(1), "juros", "real", None, None),
            (Some(0), "base", "real", None, None),
            (None, "desconto", "real", Some("0.0"), None),
        ],
        None,
    )
    .unwrap();
    assert_eq!(depois, "função preço(juros: real, base: real, desconto: real = 0.0): real {\n    retorna base * (1 + juros);\n}\nescreva(preço(0.1, 100.0));\nescreva(preço(0.2, 10.0));\nvar f = preço(0.5, preço(0.0, 1.0));\nescreva(f);\n");
    assert_eq!(rodar(&depois), rodar(&marcas(&antes).0));
    // Parâmetro novo sem padrão: as chamadas recebem o valor dado.
    let depois = mudar_um(
        &antes,
        &[
            (Some(0), "base", "real", None, None),
            (Some(1), "taxa", "real", None, None),
            (Some(2), "extra", "real", None, None),
            (None, "moeda", "texto", None, Some("\"BRL\"")),
        ],
        Some("real"),
    )
    .unwrap();
    assert!(
        depois.contains("função preço(base: real, taxa: real, extra: real, moeda: texto): real {"),
        "{depois}"
    );
    assert!(
        depois.contains("escreva(preço(100.0, 0.1, 5.0, \"BRL\"));"),
        "{depois}"
    );
    rodar(&depois);
    // Sem valor nem padrão: recusa com o motivo.
    let e = mudar_um(
        &antes,
        &[
            (Some(0), "base", "real", None, None),
            (Some(1), "taxa", "real", None, None),
            (Some(2), "extra", "real", None, None),
            (None, "moeda", "texto", None, None),
        ],
        None,
    )
    .unwrap_err();
    assert!(e.contains("falta o valor de `moeda`"), "{e}");
    // Padrão antes de obrigatório: recusa.
    let e = mudar_um(
        &antes,
        &[
            (Some(0), "base", "real", Some("1.0"), None),
            (Some(1), "taxa", "real", None, None),
            (Some(2), "extra", "real", None, None),
        ],
        None,
    )
    .unwrap_err();
    assert!(e.contains("não tem valor padrão e vem depois"), "{e}");
}

#[test]
fn mudar_assinatura_de_metodo_com_versoes_e_de_construtor_em_outro_arquivo() {
    let lib = "exportar classe Animal {\n    nome: texto;\n\n    construtor(nome: texto) {\n        isto.nome = nome;\n    }\n\n    som(vezes: inteiro): texto {\n        retorna \"...\";\n    }\n}\n\nexportar classe Gato herda Animal {\n    construtor(nome: texto) {\n        super.construtor(nome);\n    }\n\n    @sobrescreve\n    som(vezes: inteiro): texto {\n        retorna \"miau\" * vezes;\n    }\n}\n";
    let main = "importar { Animal, Gato } de \"bichos\";\nvar g: Animal = novo Gato(\"Tom\");\nescreva(g.s‸om(2));\n";
    let r = mudar_assinatura(
        &[("bichos.gandr", lib)],
        "main.gandr",
        main,
        &[
            (Some(0), "n", "inteiro", None, None),
            (None, "alto", "lógico", Some("falso"), None),
        ],
        None,
    )
    .unwrap();
    let bichos = &r
        .iter()
        .find(|x| x.0 == "bichos.gandr")
        .unwrap_or_else(|| panic!("{r:?}"))
        .1;
    assert!(
        bichos.contains(
            "    som(n: inteiro, alto: lógico = falso): texto {\n        retorna \"...\""
        ),
        "{bichos}"
    );
    assert!(
        bichos.contains(
            "    som(n: inteiro, alto: lógico = falso): texto {\n        retorna \"miau\" * n"
        ),
        "{bichos}"
    );
    // Construtor: `novo` e `super.construtor` mudam juntos.
    let main =
        "importar { Animal, Gato } de \"bichos\";\nvar g = novo Ani‸mal(\"Rex\");\nescreva(g.nome);\n";
    let r = mudar_assinatura(
        &[("bichos.gandr", lib)],
        "main.gandr",
        main,
        &[
            (Some(0), "nome", "texto", None, None),
            (None, "idade", "inteiro", None, Some("0")),
        ],
        None,
    )
    .unwrap();
    let bichos = &r.iter().find(|x| x.0 == "bichos.gandr").unwrap().1;
    let m = &r.iter().find(|x| x.0 == "main.gandr").unwrap().1;
    assert!(
        bichos.contains("    construtor(nome: texto, idade: inteiro) {\n        isto.nome"),
        "{bichos}"
    );
    assert!(bichos.contains("super.construtor(nome, 0)"), "{bichos}");
    assert!(m.contains("novo Animal(\"Rex\", 0);"), "{m}");
}

#[test]
fn mover_parametro_e_adicionar_o_que_sobra() {
    let antes = "função f(a: inteiro, b‸: texto) {\n    escreva(b, a);\n}\nf(1, \"x\");\n";
    let depois = aplicar(antes, "Mover parâmetro `b` para a esquerda");
    assert_eq!(
        depois,
        "função f(b: texto, a: inteiro) {\n    escreva(b, a);\n}\nf(\"x\", 1);\n"
    );
    assert!(!tem(antes, "Mover parâmetro `b` para a direita"));
    assert_eq!(rodar(&depois), rodar(&marcas(antes).0));
    // Chamada com argumento a mais: o parâmetro entra com o tipo dele, as outras chamadas recebem o neutro.
    let antes = "função soma(a: inteiro): inteiro {\n    retorna a;\n}\nescreva(soma(1));\nescreva(so‸ma(2, 3));\n";
    let depois = aplicar(antes, "Adicionar o parâmetro `valor` em `soma`");
    assert_eq!(depois, "função soma(a: inteiro, valor: inteiro): inteiro {\n    retorna a;\n}\nescreva(soma(1, 0));\nescreva(soma(2, 3));\n");
    // O diálogo é oferecido no nome da função.
    assert!(tem(
        "função ‸g() {\n}\ng();\n",
        "Mudar assinatura de `g`..."
    ));
}
