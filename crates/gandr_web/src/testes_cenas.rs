//! Os passos do modo de assistir: as mesmas contas do painel de memória, em
//! qualquer divisão da execução em pedaços, e as voltas da recursão.

use gandr_cli::json::Json;

use crate::projeto::ProjetoWeb;
use crate::{viagem_cenas, viagem_fechar, viagem_gravar, viagem_partes};

fn lista(j: &Json, campo: &str) -> Vec<Json> {
    let l = j.obter(campo).and_then(Json::lista);
    l.map(|l| l.to_vec()).unwrap_or_default()
}
fn numero(j: &Json, campo: &str) -> usize {
    j.obter(campo).and_then(Json::numero).unwrap_or(-1.0) as usize
}
fn partes(conta: &Json) -> (usize, String) {
    let t = |p: &Json, n: &str| {
        let t = p.obter(n).and_then(Json::texto);
        t.unwrap_or("-").to_string()
    };
    let ps = lista(conta, "partes");
    let ps = ps.iter();
    let ps = ps.map(|p| format!("{} | {} | {}", t(p, "texto"), t(p, "com"), t(p, "valor")));
    (numero(conta, "linha"), ps.collect::<Vec<_>>().join("; "))
}

/// Todos os passos, pedindo de `quantos` em `quantos`: `(passo, contas)`, com
/// o fim do programa como o último.
fn assistir(codigo: &str, quantos: usize) -> Vec<(usize, Vec<(usize, String)>)> {
    let r = viagem_gravar(&ProjetoWeb::de_um(codigo), "", 0);
    let total = numero(&r, "total");
    let mut v = Vec::new();
    let mut de = 0;
    let mut resto: Vec<Json> = Vec::new();
    while de < total {
        let j = viagem_cenas(de, quantos);
        for p in lista(&j, "passos") {
            let mut c = std::mem::take(&mut resto);
            c.extend(lista(&p, "contas"));
            v.push((numero(&p, "passo"), c.iter().map(partes).collect()));
        }
        resto.extend(lista(&j, "resto"));
        de = numero(&j, "ate");
        if de >= total {
            resto.extend(lista(&j, "fim"));
        }
    }
    v.push((total, resto.iter().map(partes).collect()));
    v
}

const FATORIAL: &str = "funcao fatorial(n: inteiro): inteiro {
    se n <= 1 { retorna 1; }
    retorna n * fatorial(n - 1);
}
var r = 0;
r += fatorial(4) + fatorial(2);
escreva(r);
";

#[test]
fn as_contas_sao_as_do_painel_em_qualquer_divisao() {
    let programas = [
        FATORIAL,
        "var v = [4, 1, 3];\npara i de 0 ate 1 {\n    para j de 0 ate 1 - i {\n        \
         se v[j] > v[j + 1] { v[j], v[j + 1] = v[j + 1], v[j]; }\n    }\n}\nescreva(v);\n",
        "importar { Pilha } de estruturas;\nvar p = novo Pilha<inteiro>();\n\
         para i de 1 ate 3 { p.empilhar(i * 2); }\nescreva(p.desempilhar() + 1);\n",
    ];
    for codigo in programas {
        let inteira = assistir(codigo, 256);
        assert!(inteira.len() > 5);
        for quantos in [1, 3, 7] {
            assert_eq!(
                assistir(codigo, quantos),
                inteira,
                "de {quantos} em {quantos}"
            );
        }
        for (k, contas) in &inteira {
            for c in lista(&viagem_partes(*k), "contas") {
                let c = partes(&c);
                // a linha que acabou de chamar ainda não terminou: a conta
                // dela, com o que já foi calculado, vem quando ela volta
                let depois = || {
                    let mut contas = inteira.iter().filter(|(x, _)| x > k).flat_map(|(_, c)| c);
                    contas.any(|(linha, t)| *linha == c.0 && t.starts_with(&c.1))
                };
                assert!(
                    contas.contains(&c) || depois(),
                    "passo {k}: {c:?} em {contas:?}"
                );
            }
        }
    }
    viagem_fechar();
}

#[test]
fn a_volta_da_recursao_traz_a_conta_de_cada_chamada() {
    let v = assistir(FATORIAL, 256);
    let voltas = v.iter().find(|(_, c)| c.len() >= 3).unwrap();
    let contas: Vec<&str> = voltas.1.iter().map(|(_, t)| t.as_str()).collect();
    for esperada in [
        "n * fatorial(n - 1) | 2 * 1 | 2",
        "n * fatorial(n - 1) | 3 * 2 | 6",
        "n * fatorial(n - 1) | 4 * 6 | 24",
    ] {
        let achou = contas.iter().any(|c| c.contains(esperada));
        assert!(achou, "falta {esperada:?} em {contas:?}");
    }
    viagem_fechar();
}

#[test]
fn a_biblioteca_nao_entra_na_cena() {
    let codigo = "importar { Fila } de estruturas;\nvar f = novo Fila<inteiro>();\n\
                  f.enfileirar(5);\nescreva(f.desenfileirar());\n";
    viagem_gravar(&ProjetoWeb::de_um(codigo), "", 0);
    let j = viagem_cenas(0, 256);
    let passos = lista(&j, "passos");
    assert!(passos.len() < 6, "{}", passos.len());
    assert!(passos.iter().all(|p| p.obter("biblioteca").is_none()));
    assert!(viagem_cenas(10_000, 5).obter("passos").is_some());
    viagem_fechar();
}

/// Os números das estruturas não mudam de um pedido para o outro: sem isso, a
/// cena de um programa comprido trocaria todas de lugar.
#[test]
fn as_estruturas_continuam_as_mesmas_entre_os_pedidos() {
    let codigo = "var nomes = [\"a\", \"b\"];\nvar tabela = [[1, 2], [3, 4]];\n\
        var vistos: inteiro[] = [];\npara i em 0..300 {\n    var par = (i, nomes[i % 2]);\n    \
        vistos.adicionar(par.0);\n    tabela[i % 2][0] = i;\n}\n";
    viagem_gravar(&ProjetoWeb::de_um(codigo), "", 0);
    let ids = |j: &Json, k: usize| -> Vec<(String, usize)> {
        let p = &lista(j, "passos")[k];
        let g = lista(p, "globais");
        let g = g.iter().filter_map(|v| {
            let nome = v.obter("nome").and_then(Json::texto)?.to_string();
            let r = v.obter("valor")?.obter("ref")?.numero()?;
            Some((nome, r as usize))
        });
        g.collect()
    };
    let antes = ids(&viagem_cenas(0, 200), 199);
    assert_eq!(antes.len(), 3);
    for de in [200, 456, 712, 300] {
        assert_eq!(ids(&viagem_cenas(de, 200), 0), antes, "no passo {de}");
    }
    viagem_fechar();
}

/// Numa recursão de milhares de chamadas, cada passo traz só o que mudou na pilha.
#[test]
fn a_pilha_vai_pela_diferenca() {
    let codigo = "funcao desce(n: inteiro): inteiro {\n    retorna desce(n + 1) + 1;\n}\nescreva(desce(0));\n";
    viagem_gravar(&ProjetoWeb::de_um(codigo), "", 0);
    let j = viagem_cenas(3000, 200);
    let passos = lista(&j, "passos");
    assert_eq!(passos.len(), 200);
    let mut fundo = lista(&passos[0], "quadros").len();
    assert!(fundo > 2900, "{fundo}");
    for p in &passos[1..] {
        let mesmos = numero(p, "mesmos");
        let novos = lista(p, "quadros").len();
        assert!(
            mesmos <= fundo && novos < 4,
            "{mesmos} de {fundo}, e {novos} novos"
        );
        fundo = mesmos + novos;
    }
    viagem_fechar();
}

/// As contas de um programa, na ordem em que as linhas terminaram.
fn contas_de(codigo: &str) -> Vec<Json> {
    let r = viagem_gravar(&ProjetoWeb::de_um(codigo), "", 0);
    let j = viagem_cenas(0, numero(&r, "total"));
    let mut v: Vec<Json> = lista(&j, "passos")
        .iter()
        .flat_map(|p| lista(p, "contas"))
        .collect();
    v.extend(lista(&j, "fim"));
    viagem_fechar();
    v
}
fn texto(j: &Json, campo: &str) -> String {
    let t = j.obter(campo).and_then(Json::texto);
    t.unwrap_or("-").to_string()
}
fn valor(j: &Json, campo: &str) -> String {
    j.obter(campo).map_or("-".into(), |x| {
        format!("{}={}", texto(x, "texto"), texto(x, "valor"))
    })
}
/// `e nao dono.nome(x=3) sim`, `a=1 < b=2 sim`, `ja[i]=falso (ja[2]) nao`.
fn perguntas(c: &Json) -> Vec<String> {
    let uma = |q: &Json| {
        let ligado = |campo: &str| q.obter(campo).and_then(Json::logico) == Some(true);
        let junta = q.obter("junta").and_then(Json::texto).unwrap_or("");
        let nega = if ligado("nega") { "nao " } else { "" };
        let corpo = if q.obter("op").is_some() {
            format!("{} {} {}", valor(q, "esq"), texto(q, "op"), valor(q, "dir"))
        } else if let Some(v) = q.obter("vale") {
            format!("{} ({})", valor(q, "vale"), texto(v, "com"))
        } else {
            let args = lista(q, "args");
            let args = args
                .iter()
                .map(|a| format!("{}={}", texto(a, "texto"), texto(a, "valor")));
            let args = args.collect::<Vec<_>>().join(", ");
            format!("{}.{}({args})", texto(q, "dono"), texto(q, "chama"))
        };
        let sim = if ligado("sim") { "sim" } else { "nao" };
        format!("{junta} {nega}{corpo} {sim}").trim().to_string()
    };
    lista(c, "perguntas").iter().map(uma).collect()
}

#[test]
fn a_condicao_vem_pergunta_por_pergunta_so_ate_onde_o_programa_olhou() {
    let v = contas_de(
        "var ovos = [3, 9];
var frito = [verdadeiro, falso];
var k = 1;
se k < 0 e ovos[k] > 2 { escreva(1); }
se nao frito[k] e (k == 5 ou ovos[k] > ovos[0]) { escreva(2); } senao { escreva(3); }
se nao ovos.contem(k + 1) { escreva(4); }
se 0 <= k < 2 { escreva(5); }
",
    );
    let da = |l: usize| {
        let c = v.iter().find(|c| numero(c, "linha") == l);
        c.unwrap_or_else(|| panic!("a linha {l}"))
    };
    // o lado que o `e` pulou não vem, nem entra na contagem
    assert_eq!(perguntas(da(4)), ["k=1 < 0=0 nao"]);
    assert_eq!(numero(da(4), "comparacoes"), 1);
    assert_eq!(da(4).obter("pulou").and_then(Json::logico), Some(true));
    assert_eq!(
        perguntas(da(5)),
        [
            "nao frito[k]=falso (frito[1]) nao",
            "e k=1 == 5=5 nao",
            "ou ovos[k]=9 > ovos[0]=3 sim"
        ]
    );
    assert_eq!(numero(da(5), "comparacoes"), 2);
    assert_eq!(da(5).obter("vale").and_then(Json::logico), Some(true));
    assert_eq!(da(5).obter("senao").and_then(Json::logico), Some(true));
    assert_eq!(perguntas(da(6)), ["nao ovos.contem(k + 1=2) nao"]);
    assert_eq!(
        perguntas(da(7)),
        ["0=0 <= k=1 sim", "e k=1 < 2=2 sim"],
        "uma comparação em cadeia são duas"
    );
}

#[test]
fn o_fim_do_laco_o_escolha_e_as_contas_de_dentro_tambem_vem() {
    let v = contas_de(
        "funcao dobro(n: inteiro): inteiro { retorna n * 2; }
var agua = 0;
repita { agua += 3; } ate agua >= 5;
fazer { agua--; } enquanto agua > 5;
escolha agua {
    caso 1, 2: escreva(\"pouca\");
    caso 5: escreva(\"cheio\");
    padrao: escreva(\"outra\");
}
var copos: inteiro[] = [];
copos.adicionar(dobro(agua) + (agua & 4));
",
    );
    let papeis: Vec<String> = v
        .iter()
        .map(|c| format!("{} {}", numero(c, "linha"), texto(c, "papel")))
        .collect();
    assert_eq!(papeis.iter().filter(|p| **p == "3 ate").count(), 2);
    assert_eq!(papeis.iter().filter(|p| **p == "4 faz").count(), 1);
    let e = v.iter().find(|c| texto(c, "papel") == "escolha").unwrap();
    assert_eq!(
        (texto(e, "caso"), valor(e, "olhado")),
        ("5".into(), "agua=5".into())
    );
    let u = v.iter().rfind(|c| numero(c, "linha") == 11).unwrap();
    let c = lista(u, "calculos");
    assert_eq!(c.len(), 1);
    let conta = c[0].obter("conta").unwrap();
    assert_eq!(texto(&c[0], "valor"), "14");
    assert_eq!(
        (valor(conta, "esq"), texto(conta, "op"), valor(conta, "dir")),
        ("dobro(agua)=10".into(), "+".into(), "agua & 4=4".into())
    );
}

#[test]
fn o_que_a_linha_devolveu_vem_inteiro_e_as_contas_prontas_trazem_o_que_receberam() {
    let v = contas_de(
        "funcao pontas(v: inteiro[]): (inteiro, inteiro) {
    retorna (v[0], v[0] + v[1]);
}
var (cedo, tarde) = pontas([4, 9]);
var teto1 = maximo(cedo - 1, 7);
var brilho = 3 + (se tarde > 10 { 5 } senao { 1 });
",
    );
    let da = |linha: usize| v.iter().rfind(|c| numero(c, "linha") == linha).unwrap();
    assert_eq!(texto(da(2), "deu"), "(4, 13)");
    let maximo = lista(da(5), "calculos")
        .into_iter()
        .find(|x| texto(x, "pronta") == "maximo")
        .expect("o maximo aberto");
    let args: Vec<String> = lista(&maximo, "args")
        .iter()
        .map(|a| texto(a, "valor"))
        .collect();
    assert_eq!(
        (args.join(" "), texto(&maximo, "valor")),
        ("3 7".into(), "7".into())
    );
    // do `se` dentro da conta fica o lado que valeu, e a pergunta que o escolheu
    let conta = lista(da(6), "calculos")[0].obter("conta").cloned().unwrap();
    let (esq, dir) = (
        valor(&conta, "esq"),
        conta.obter("dir").map(|d| texto(d, "valor")),
    );
    assert_eq!((esq, dir), ("3=3".into(), Some("5".into())));
    assert_eq!(perguntas(da(6)), ["tarde=13 > 10=10 sim"]);
}

#[test]
fn uma_funcao_guardada_traz_o_corpo_e_quem_roda_diz_qual_delas_e() {
    let codigo = "funcao soma(k: inteiro) { retorna (x: inteiro) => x + k; }
var tres = soma(3);
escreva(tres(4));
";
    let r = viagem_gravar(&ProjetoWeb::de_um(codigo), "", 0);
    let j = viagem_cenas(0, numero(&r, "total"));
    let ps = lista(&j, "passos");
    let corpos: Vec<String> = ps
        .iter()
        .filter_map(|p| p.obter("funcoes").map(Json::escrever))
        .collect();
    assert!(
        corpos.iter().any(|c| c.contains("x => x + k")),
        "{corpos:?}"
    );
    let dentro = ps.iter().filter(|p| {
        lista(p, "valores")
            .last()
            .is_some_and(|x| x.numero().is_some())
    });
    assert!(dentro.count() > 0);
    viagem_fechar();
}

#[test]
fn o_corpo_comprido_vem_inteiro_e_a_que_so_esta_rodando_traz_o_que_lembra() {
    let codigo = "funcao liga(p: funcao(inteiro): inteiro, q: funcao(inteiro): inteiro): funcao(inteiro): inteiro {
    retorna (x: inteiro) => q(p(x));
}
var bloco = funcao(a: inteiro, b: inteiro): inteiro { var maior = maximo(a, b); retorna maior * 2; };
var tira = (z: inteiro) => z - 1;
escreva(bloco(2, 5), liga(tira, tira)(8));
";
    let r = viagem_gravar(&ProjetoWeb::de_um(codigo), "", 0);
    let j = viagem_cenas(0, numero(&r, "total"));
    let ps = lista(&j, "passos");
    let funcoes: Vec<String> = ps
        .iter()
        .filter_map(|p| p.obter("funcoes").map(Json::escrever))
        .collect();
    let tem = |t: &str| funcoes.iter().any(|c| c.contains(t));
    assert!(
        tem("(a, b) => { var maior = maximo(a, b); retorna maior * 2; }"),
        "{funcoes:?}"
    );
    // `liga(tira, tira)(8)`: nenhuma variável a guarda, e `p` e `q` aparecem assim mesmo
    assert!(tem("\"p\"") && tem("\"q\""), "{funcoes:?}");
    viagem_fechar();
}

#[test]
fn o_que_o_ou_pulou_no_meio_da_condicao_nao_e_o_resto_dela() {
    let v = contas_de(
        "classe Fila { topo: inteiro = 2; cheia(): logico { retorna isto.topo == 5; } }
var t = [4, 8];
var k = 0;
se (k == 0 ou t[1] > 3) e t[k] < 6 { escreva(1); }
se k == 0 ou t[1] > 3 { escreva(2); }
var f = novo Fila();
se f.topo > k { escreva(f.cheia()); }
",
    );
    let da = |l: usize| {
        let c = v.iter().find(|c| numero(c, "linha") == l);
        c.unwrap_or_else(|| panic!("a linha {l}"))
    };
    assert_eq!(perguntas(da(4)), ["k=0 == 0=0 sim", "e t[k]=4 < 6=6 sim"]);
    assert_eq!(da(4).obter("pulou"), None);
    assert_eq!(da(5).obter("pulou").and_then(Json::logico), Some(true));
    // das comparações, quais usaram o que está guardado numa estrutura
    let dados = |l: usize, tipo: &str| da(l).obter("dosDados").map(|d| numero(d, tipo));
    assert_eq!(dados(4, "vetor"), Some(1));
    assert_eq!(dados(5, "vetor"), None);
    assert_eq!(dados(7, "objeto"), Some(1));
    // `isto.topo` dentro da própria classe é só um contador
    assert_eq!(dados(1, "objeto"), None);
}

#[test]
fn o_valor_de_uma_enumeracao_nao_e_campo_de_objeto() {
    let v = contas_de(
        "enumeracao Sinal { Pare, Siga }
var s = Sinal.Pare;
se s == Sinal.Siga { escreva(1); }
",
    );
    let c = v.iter().find(|c| numero(c, "linha") == 3).unwrap();
    assert_eq!(c.obter("dosDados").map(|d| d.escrever()), None);
}

/// Um laço que chama a biblioteca passa de uma janela de reexecução para
/// outra no meio dela: a variável continua com o mesmo valor, sem parecer nova.
#[test]
fn o_que_nasceu_no_meio_continua_o_mesmo() {
    let codigo = "importar { FilaDePrioridade } de estruturas;
var vistos: inteiro[] = [];
var fila = novo FilaDePrioridade<inteiro>();
para i em 1..=30 {
    fila.enfileirar(i, 40 - i);
    vistos.adicionar(i);
}
escreva(tamanho(vistos));
";
    let total = numero(&viagem_gravar(&ProjetoWeb::de_um(codigo), "", 0), "total");
    assert!(total > 600, "precisa de mais de uma janela: {total}");
    let mut numeros = std::collections::BTreeSet::new();
    let mut de = 0;
    while de < total {
        let j = viagem_cenas(de, 100);
        for p in lista(&j, "passos") {
            for g in lista(&p, "globais") {
                if g.obter("nome").and_then(Json::texto) == Some("vistos") {
                    let valor = g.obter("valor").expect("toda variável tem valor");
                    numeros.insert(numero(valor, "ref"));
                }
            }
        }
        de = numero(&j, "ate");
    }
    assert_eq!(numeros.len(), 1, "{numeros:?}");
}

/// O último passo com um desenho desta forma, com as peças em texto.
fn cena_do_fim(codigo: &str, forma: &str) -> String {
    let r = viagem_gravar(&ProjetoWeb::de_um(codigo), "", 0);
    let j = viagem_cenas(0, numero(&r, "total"));
    let achada = lista(&j, "passos").iter().rev().find_map(|p| {
        let ds = lista(p, "desenhos");
        let d = ds
            .iter()
            .find(|d| d.obter("forma").and_then(Json::texto) == Some(forma))?;
        Some(d.escrever())
    });
    viagem_fechar();
    achada.unwrap_or_else(|| panic!("falta um desenho de {forma}"))
}

#[test]
fn a_ligacao_que_volta_faz_da_outra_a_que_segue() {
    let no = "classe Parada { nome: texto; volta: Parada? = nulo; vai: Parada? = nulo;
    construtor(nome: texto) { isto.nome = nome; } }
var a = novo Parada(\"um\");
var b = novo Parada(\"dois\");
a.vai = b;
b.volta = a;
escreva(a.nome);
";
    let d = cena_do_fim(no, "lista_dupla");
    let (um, dois) = (d.find("um").unwrap(), d.find("dois").unwrap());
    assert!(um < dois, "{d}");
}

#[test]
fn a_tabela_de_listas_mostra_o_dado_da_chave() {
    let codigo = "classe Conta { chave: texto; saldo: inteiro; seguinte: Conta?;
    construtor(chave: texto, saldo: inteiro, seguinte: Conta?) {
        isto.chave = chave; isto.saldo = saldo; isto.seguinte = seguinte; } }
var gavetas: (Conta?)[] = vetor(2, nulo);
gavetas[1] = novo Conta(\"eva\", 31, nulo);
gavetas[1] = novo Conta(\"ivo\", 57, gavetas[1]);
escreva(1);
";
    let d = cena_do_fim(codigo, "tabela_hash");
    assert!(d.contains("eva") && d.contains(": 31"), "{d}");
}

#[test]
fn a_opcao_de_uma_enumeracao_pinta_o_no() {
    let codigo = "enumeracao Tom { Vermelho, Preto }
classe Galho { valor: inteiro; tom: Tom; esq: Galho? = nulo; dir: Galho? = nulo;
    construtor(valor: inteiro, tom: Tom) { isto.valor = valor; isto.tom = tom; } }
var topo = novo Galho(9, Tom.Preto);
topo.esq = novo Galho(4, Tom.Vermelho);
escreva(topo.valor);
";
    let d = cena_do_fim(codigo, "árvore");
    assert!(d.contains("vermelho") && d.contains("preto"), "{d}");
}

/// Numa tabela, a linha que não mudou não vai de novo a cada passo, e a que
/// mudou leva só a casa nova.
#[test]
fn a_linha_parada_da_tabela_vai_uma_vez_so() {
    let codigo = "var mesa = [[1, 2, 3, 4], [5, 6, 7, 8]];
mesa[0][2] = 9;
escreva(mesa[0][2]);
";
    let r = viagem_gravar(&ProjetoWeb::de_um(codigo), "", 0);
    let j = viagem_cenas(0, numero(&r, "total"));
    let passos = lista(&j, "passos");
    let linhas = |k: usize| -> Vec<(bool, usize)> {
        let Some(Json::Objeto(caixas)) = passos[k].obter("montao") else {
            return Vec::new();
        };
        let inteira = |c: &Json| c.obter("itens").is_some();
        caixas
            .iter()
            .filter(|(_, c)| lista(c, "itens").len() == 4 || numero(c, "tamanho") == 4)
            .map(|(_, c)| (inteira(c), lista(c, "muda").len()))
            .collect()
    };
    assert_eq!(linhas(1), [(true, 0), (true, 0)]);
    assert_eq!(linhas(2), [(false, 1), (false, 0)]);
    viagem_fechar();
}

/// O objeto no meio de dois vértices escreve na ligação o que ele diz: o
/// rumo de cada lado e, quando é o mesmo dos dois, uma vez só.
#[test]
fn a_ligacao_diz_os_textos_do_objeto_que_a_faz() {
    let codigo = "classe Comodo { nome: texto; saidas: Passagem[] = []; construtor(nome: texto) { isto.nome = nome; } }
classe Passagem { rumo: texto; leva: Comodo; construtor(rumo: texto, leva: Comodo) { isto.rumo = rumo; isto.leva = leva; } }
classe Robo {
    aqui: Comodo;
    construtor(aqui: Comodo) { isto.aqui = aqui; }
    anda(rumo: texto) {
        para cada s em isto.aqui.saidas {
            se s.rumo == rumo { isto.aqui = s.leva; retorna; }
        }
        escreva(\"parede\");
    }
}
const sala = novo Comodo(\"sala\");
const copa = novo Comodo(\"copa\");
const quarto = novo Comodo(\"quarto\");
sala.saidas.adicionar(novo Passagem(\"direita\", copa));
copa.saidas.adicionar(novo Passagem(\"esquerda\", sala));
sala.saidas.adicionar(novo Passagem(\"frente\", quarto));
quarto.saidas.adicionar(novo Passagem(\"tras\", sala));
var r = novo Robo(sala);
r.anda(\"direita\");
r.anda(\"frente\");
r.anda(\"esquerda\");
r.anda(\"frente\");
escreva(r.aqui.nome);
";
    let c = cena_do_fim(codigo, "grafo");
    for x in ["o1>o2.a", "o1>o2.b", "direita", "esquerda"] {
        assert!(c.contains(x), "{x}: {c}");
    }
    let c = cena_do_fim("classe Cidade { nome: texto; rotas: Rota[] = []; construtor(nome: texto) { isto.nome = nome; } }
classe Rota { para_: Cidade; km: inteiro; construtor(para_: Cidade, km: inteiro) { isto.para_ = para_; isto.km = km; } }
const a = novo Cidade(\"Apodi\");
const b = novo Cidade(\"Bacabal\");
const c = novo Cidade(\"Caico\");
a.rotas.adicionar(novo Rota(b, 40));
b.rotas.adicionar(novo Rota(c, 15));
a.rotas.adicionar(novo Rota(c, 70));
var total = 0;
var onde = a;
enquanto nao onde.rotas.vazio() {
    var r = onde.rotas[0];
    total += r.km;
    onde = r.para_;
}
escreva(total);
", "grafo");
    assert!(c.contains(".w\"") && !c.contains(".a\""), "{c}");
}

/// O nó de uma lista que guarda um objeto escreve o campo que o programa
/// compara ao andar, e a lista presa a um nó de árvore leva o nome do dono.
#[test]
fn o_que_mora_dentro_do_no_fica_a_vista() {
    let c = cena_do_fim("classe Cliente { nome: texto; idade: inteiro; construtor(nome: texto, idade: inteiro) { isto.nome = nome; isto.idade = idade; } }
classe Vez { quem: Cliente; depois: Vez?; construtor(quem: Cliente) { isto.quem = quem; } }
var comeco: Vez? = nulo;
funcao chega(c: Cliente) {
    var n = novo Vez(c);
    se comeco == nulo ou comeco!.quem.idade < c.idade { n.depois = comeco; comeco = n; retorna; }
    var v = comeco!;
    enquanto v.depois != nulo e v.depois!.quem.idade >= c.idade { v = v.depois!; }
    n.depois = v.depois;
    v.depois = n;
}
chega(novo Cliente(\"Lia\", 40));
chega(novo Cliente(\"Davi\", 71));
chega(novo Cliente(\"Noa\", 55));
escreva(comeco!.quem.nome);
", "lista");
    assert!(c.contains("idade 71"), "{c}");
    let c = cena_do_fim("classe Nota { dia: inteiro; antes: Nota?; construtor(dia: inteiro, antes: Nota?) { isto.dia = dia; isto.antes = antes; } }
classe Livro {
    titulo: texto; menor: Livro?; maior: Livro?; saidas: Nota?;
    construtor(titulo: texto) { isto.titulo = titulo; }
}
var estante: Livro? = nulo;
funcao guarda(n: Livro?, titulo: texto): Livro {
    se n == nulo { retorna novo Livro(titulo); }
    se titulo < n!.titulo { n!.menor = guarda(n!.menor, titulo); }
    senao { n!.maior = guarda(n!.maior, titulo); }
    retorna n!;
}
funcao acha(titulo: texto): Livro? {
    var n = estante;
    enquanto n != nulo e n!.titulo != titulo { n = se titulo < n!.titulo { n!.menor } senao { n!.maior }; }
    retorna n;
}
funcao empresta(titulo: texto, dia: inteiro) {
    var l = acha(titulo)!;
    l.saidas = novo Nota(dia, l.saidas);
}
para cada t em [\"iara\", \"dom\", \"sagarana\"] { estante = guarda(estante, t); }
empresta(\"dom\", 3);
empresta(\"dom\", 9);
empresta(\"sagarana\", 12);
var s = acha(\"dom\")!.saidas;
enquanto s != nulo { escreva(s!.dia); s = s!.antes; }
", "lista");
    assert!(
        c.contains("dom.saidas") && c.contains("sagarana.saidas"),
        "{c}"
    );
}
