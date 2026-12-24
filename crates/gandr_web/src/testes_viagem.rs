//! Linha do tempo aos pedaços e teste de mesa (viagem_web).

use std::time::{Duration, Instant};

use gandr_cli::json::Json;

use crate::projeto::ProjetoWeb;
use crate::{
    viagem_avaliar, viagem_csv, viagem_fechar, viagem_fluxo, viagem_fluxos, viagem_gravar,
    viagem_mesa, viagem_partes, viagem_passos, viagem_procurar,
};

fn gravar(codigo: &str) -> Json {
    gandr_vm::relogio::fixar_semente(Some(7));
    viagem_gravar(&ProjetoWeb::de_um(codigo), "", 0)
}

fn numero(j: &Json, campo: &str) -> usize {
    j.obter(campo).and_then(Json::numero).unwrap_or(-1.0) as usize
}

fn logico(j: &Json, campo: &str) -> Option<bool> {
    match j.obter(campo) {
        Some(Json::Logico(b)) => Some(*b),
        _ => None,
    }
}

fn lista<'a>(j: &'a Json, campo: &str) -> &'a [Json] {
    match j.obter(campo) {
        Some(Json::Lista(xs)) => xs,
        _ => &[],
    }
}

fn texto<'a>(j: &'a Json, campo: &str) -> &'a str {
    j.obter(campo).and_then(Json::texto).unwrap_or("")
}

const TROCA: &str = "var a = 3;\nvar b = 5;\nvar t = a;\na = b;\nb = t;\nescreva(a, b);\n";

#[test]
fn grava_e_devolve_os_passos_no_formato_da_memoria() {
    let r = gravar(TROCA);
    assert_eq!(logico(&r, "compilou"), Some(true));
    let total = numero(&r, "total");
    assert_eq!(total, 6, "{}", r.escrever());
    assert_eq!(texto(&r, "saida"), "5 3\n");
    let ps = viagem_passos(3, 2);
    let passos = lista(&ps, "passos");
    assert_eq!(passos.len(), 2);
    assert_eq!(numero(&passos[0], "passo"), 3);
    assert_eq!(numero(&passos[0], "linha"), 4);
    assert!(!lista(&passos[0], "quadros").is_empty() || !lista(&passos[0], "globais").is_empty());
    // passos fora do fim não existem
    assert!(lista(&viagem_passos(total, 4), "passos").is_empty());
}

#[test]
fn erro_de_compilacao_nao_grava() {
    let r = gravar("var x = \n");
    assert_eq!(logico(&r, "compilou"), Some(false));
    assert!(viagem_passos(0, 1).obter("erro_interno").is_some());
}

#[test]
fn teste_de_mesa_da_troca() {
    gravar(TROCA);
    let m = viagem_mesa(0, 0);
    assert!(m.obter("proximo").is_some_and(|p| *p == Json::Nulo));
    let linhas = lista(&m, "linhas");
    let resumo: Vec<String> = linhas
        .iter()
        .map(|l| {
            let vs: Vec<String> = lista(l, "valores")
                .iter()
                .map(|v| format!("{}={}", texto(v, "coluna"), texto(v, "texto")))
                .collect();
            format!(
                "{}:{}|{}",
                numero(l, "linha"),
                vs.join(","),
                texto(l, "saida")
            )
        })
        .collect();
    assert_eq!(
        resumo,
        ["1:a=3|", "2:b=5|", "3:t=3|", "4:a=5|", "5:b=3|", "6:|5 3\n"],
        "{resumo:?}"
    );
}

#[test]
fn teste_de_mesa_mostra_vetor_e_matriz_como_grade() {
    gravar("var v = [1, 2, 3];\nv[1] = 9;\nvar m = [[1, 2], [3, 4]];\nm[0][1] = 7;\n");
    let m = viagem_mesa(0, 0);
    let linhas = lista(&m, "linhas");
    let valor = |i: usize| lista(&linhas[i], "valores")[0].clone();
    let v1 = valor(1);
    assert_eq!(texto(&v1, "texto"), "[1, 9, 3]");
    let g = v1.obter("grade").unwrap();
    assert_eq!(texto(g, "tipo"), "vetor");
    assert_eq!(lista(g, "itens").len(), 3);
    let m3 = valor(3);
    assert_eq!(texto(&m3, "texto"), "[[1, 7], [3, 4]]");
    let g = m3.obter("grade").unwrap();
    assert_eq!(texto(g, "tipo"), "matriz");
    assert_eq!(lista(g, "linhas").len(), 2);
}

#[test]
fn teste_de_mesa_aos_pedacos_da_o_mesmo_que_inteiro() {
    gravar("var s = 0;\npara i de 1 até 30 {\n    s = s + i;\n}\nescreva(s);\n");
    let inteiro = lista(&viagem_mesa(0, 0), "linhas").to_vec();
    let mut aos_pedacos = Vec::new();
    let mut de = 0;
    loop {
        let m = viagem_mesa(de, 7);
        aos_pedacos.extend(lista(&m, "linhas").iter().cloned());
        match m.obter("proximo").and_then(Json::numero) {
            Some(p) => de = p as usize,
            None => break,
        }
    }
    assert_eq!(inteiro, aos_pedacos);
    assert_eq!(texto(inteiro.last().unwrap(), "saida"), "465\n");
}

#[test]
fn csv_do_teste_de_mesa() {
    gravar("var nome = \"Ana, B\";\nvar n = 2;\nn = n * 3;\nescreva(nome, n);\n");
    let r = viagem_csv();
    let csv = texto(&r, "csv");
    let linhas: Vec<&str> = csv.lines().collect();
    assert_eq!(linhas[0], "passo,linha,nome,n,saída");
    assert_eq!(linhas[1], "1,1,\"\"\"Ana, B\"\"\",,");
    assert_eq!(linhas[3], "3,3,,6,");
    assert!(csv.ends_with("\"Ana, B 6\n\"\n"), "{csv}");
    assert_eq!(logico(&r, "completo"), Some(true));
    viagem_fechar();
    assert!(viagem_csv().obter("erro_interno").is_some());
}

/// Um programa de um milhão de passos anda para trás sem que nenhum pedido
/// demore: cada passo pedido sai de uma reexecução limitada, nunca da
/// execução inteira guardada na página.
#[test]
fn um_milhao_de_passos_anda_para_tras() {
    let r = gravar("var s = 0;\npara i de 1 até 500000 {\n    s = s + 1;\n}\nescreva(s);\n");
    let total = numero(&r, "total");
    assert!(total >= 1_000_000, "total {total}");
    assert_eq!(logico(&r, "truncado"), Some(false));
    let mut pior = Duration::ZERO;
    let mut pedido = |k: usize| {
        let t = Instant::now();
        let ps = viagem_passos(k, 1);
        pior = pior.max(t.elapsed());
        lista(&ps, "passos")[0].clone()
    };
    // do fim para trás, um passo de cada vez
    let mut anterior: Option<usize> = None;
    for k in (total - 300..total).rev() {
        let p = pedido(k);
        assert_eq!(numero(&p, "passo"), k);
        let s: usize = lista(&p, "globais")
            .iter()
            .find(|v| texto(v, "nome") == "s")
            .and_then(|v| v.obter("valor"))
            .map(|v| texto(v, "texto").parse().unwrap())
            .unwrap();
        if let Some(a) = anterior {
            assert!(s <= a, "voltando no tempo, s não cresce");
        }
        anterior = Some(s);
    }
    // saltos pela barra
    for k in [total / 2, 10, total - 1, total / 3] {
        assert_eq!(numero(&pedido(k), "passo"), k);
    }
    // Em modo de depuração a máquina é bem mais lenta; o limite vale para
    // os dois, com folga, e um pedido nunca grava de novo a execução toda.
    eprintln!("total {total}, pior pedido {pior:?}");
    assert!(pior < Duration::from_secs(20), "pior pedido: {pior:?}");
}

const LACO: &str = "função soma(n: inteiro): inteiro {\n    var t = 0;\n    para i de 1 até n {\n        t += i;\n    }\n    retorna t;\n}\nvar a = soma(3);\npausar();\nvar b = soma(2);\nescreva(a + b);\n";

fn contagens(j: &Json, campo: &str) -> Vec<Option<u64>> {
    lista(j, campo)
        .iter()
        .map(|x| x.numero().map(|n| n as u64))
        .collect()
}

#[test]
fn fluxograma_vivo_segue_a_funcao_e_so_manda_o_desenho_quando_muda() {
    let r = gravar(LACO);
    let total = numero(&r, "total");
    let primeiro = viagem_fluxo(0, "", "");
    assert_eq!(texto(&primeiro, "chave"), "programa.gandr:");
    assert!(texto(&primeiro, "svg").starts_with("<svg"));
    // mesma chave: sem desenho, só os números
    let de_novo = viagem_fluxo(0, "", "programa.gandr:");
    assert!(de_novo.obter("svg").is_none());
    assert!(!contagens(&de_novo, "nos").is_empty());
    // algum passo entra em soma e troca o desenho
    let dentro = (0..total)
        .map(|k| viagem_fluxo(k, "", "programa.gandr:"))
        .find(|j| texto(j, "chave") == "programa.gandr:soma")
        .expect("um passo dentro de soma");
    assert!(texto(&dentro, "svg").contains("data-conta"));
    assert!(dentro.obter("atual").and_then(Json::numero).is_some());
    // fixada pela chave, a função vale do primeiro passo ao último, e as
    // contagens no fim somam as duas chamadas
    let fim = viagem_fluxo(total + 10, "programa.gandr:soma", "");
    assert_eq!(numero(&fim, "passo"), total - 1);
    let nos = contagens(&fim, "nos");
    assert!(nos.contains(&Some(5)), "t += i rodou 3 + 2 vezes: {nos:?}");
    assert!(nos.contains(&Some(2)), "var t = 0 rodou 2 vezes: {nos:?}");
    assert_eq!(
        contagens(&fim, "arestas").len(),
        texto(&fim, "svg").matches("data-aresta=").count()
    );
    assert!(viagem_fluxo(0, "programa.gandr:nenhuma", "")
        .obter("erro")
        .is_some());
}

const RECURSAO: &str = "função fat(n: inteiro): inteiro {\n    se n <= 1 { retorna 1; }\n    retorna n * fat(n - 1);\n}\nfunção dobro(x: inteiro): inteiro {\n    retorna 2 * x;\n}\nvar a = dobro(2);\nvar b = fat(3);\nescreva(a + b);\n";

#[test]
fn quadro_traz_todas_as_funcoes_com_a_pilha() {
    let r = gravar(RECURSAO);
    let total = numero(&r, "total");
    let chaves = |j: &Json| {
        lista(j, "fluxos")
            .iter()
            .map(|f| texto(f, "chave").to_string())
            .collect::<Vec<_>>()
    };
    let primeiro = viagem_fluxos(0, "");
    // as funções na ordem em que a execução entra nelas, todas desde o início
    assert_eq!(
        chaves(&primeiro),
        [
            "programa.gandr:",
            "programa.gandr:dobro",
            "programa.gandr:fat"
        ]
    );
    assert_eq!(texto(&primeiro, "ativa"), "programa.gandr:");
    for f in lista(&primeiro, "fluxos") {
        assert!(texto(f, "svg").starts_with("<svg"));
    }
    // quem já tem o desenho não recebe de novo
    let sem = viagem_fluxos(0, "programa.gandr:\nprograma.gandr:fat");
    let svgs: Vec<bool> = lista(&sem, "fluxos")
        .iter()
        .map(|f| f.obter("svg").is_some())
        .collect();
    assert_eq!(svgs, [false, true, false]);
    // o passo mais fundo da recursão: três quadros de fat seguidos
    let fundo = (0..total)
        .map(|k| viagem_fluxos(k, ""))
        .find(|j| {
            lista(j, "pilha")
                .iter()
                .any(|q| texto(q, "chave") == "programa.gandr:fat" && numero(q, "vezes") == 3)
        })
        .expect("um passo com fat(1) rodando");
    assert_eq!(texto(&fundo, "ativa"), "programa.gandr:fat");
    let pilha = lista(&fundo, "pilha");
    assert_eq!(pilha.len(), 2);
    assert_eq!(texto(&pilha[0], "chave"), "programa.gandr:");
    // o programa principal espera em var b = fat(3); a entrada de fat também
    // espera (a chamada recursiva), e só a função ativa tem a caixa acesa
    assert!(pilha[0].obter("no").and_then(Json::numero).is_some());
    assert!(matches!(pilha[1].obter("no"), Some(Json::Nulo)));
    let fluxos = lista(&fundo, "fluxos");
    let de = |c: &str| fluxos.iter().find(|f| texto(f, "chave") == c).unwrap();
    assert_eq!(lista(de("programa.gandr:"), "esperando").len(), 1);
    assert_eq!(lista(de("programa.gandr:fat"), "esperando").len(), 1);
    assert!(de("programa.gandr:fat")
        .obter("atual")
        .and_then(Json::numero)
        .is_some());
    assert!(matches!(
        de("programa.gandr:").obter("atual"),
        Some(Json::Nulo)
    ));
    assert!(matches!(
        de("programa.gandr:dobro").obter("quadro"),
        Some(Json::Nulo)
    ));
    assert_eq!(numero(de("programa.gandr:"), "quadro"), 0);
    assert_eq!(numero(de("programa.gandr:fat"), "quadro"), 3);
    // dobro já rodou uma vez e as contagens batem com as do desenho sozinho
    let k = numero(&fundo, "passo");
    let so = viagem_fluxo(k, "programa.gandr:dobro", "");
    assert_eq!(
        contagens(de("programa.gandr:dobro"), "nos"),
        contagens(&so, "nos")
    );
    // no passo final, o programa principal chega ao Fim e a pilha esvazia
    let fim = viagem_fluxos(total, "");
    assert_eq!(lista(&fim, "pilha").len(), 1);
    let principal = &lista(&fim, "fluxos")[0];
    assert!(principal.obter("atual").and_then(Json::numero).is_some());
    // para trás e para a frente, os números são os mesmos
    let ida: Vec<String> = (0..total)
        .map(|k| format!("{:?}", viagem_fluxos(k, "")))
        .collect();
    for k in (0..total).rev() {
        assert_eq!(format!("{:?}", viagem_fluxos(k, "")), ida[k], "passo {k}");
    }
}

#[test]
fn procura_a_proxima_linha_marcada_e_o_pausar() {
    let r = gravar(LACO);
    let total = numero(&r, "total");
    let linha_de = |k: usize| numero(&lista(&viagem_passos(k, 1), "passos")[0], "linha");
    // sem linhas marcadas, só o pausar() para
    let p = viagem_procurar(0, false, "");
    assert_eq!(texto(&p, "motivo"), "pausar");
    let k = numero(&p, "passo");
    assert_eq!(
        linha_de(k),
        10,
        "o passo depois do pausar() é a linha seguinte"
    );
    let p = viagem_procurar(k, false, "");
    assert_eq!(texto(&p, "motivo"), "fim");
    assert_eq!(numero(&p, "passo"), total - 1);
    // a linha 4 (t += i) para três vezes na primeira chamada
    let mut vistos = Vec::new();
    let mut de = 0;
    loop {
        let p = viagem_procurar(de, false, "4\tprograma.gandr\n99\tprograma.gandr\nlixo\n");
        if texto(&p, "motivo") == "fim" {
            break;
        }
        de = numero(&p, "passo");
        vistos.push((texto(&p, "motivo").to_string(), linha_de(de)));
    }
    let linhas: Vec<usize> = vistos.iter().map(|(_, l)| *l).collect();
    assert_eq!(linhas, vec![4, 4, 4, 10, 4, 4], "{vistos:?}");
    // para trás, do fim até o começo
    let p = viagem_procurar(total - 1, true, "4\tprograma.gandr");
    assert_eq!(linha_de(numero(&p, "passo")), 4);
    let p = viagem_procurar(1, true, "4\tprograma.gandr");
    assert_eq!((numero(&p, "passo"), texto(&p, "motivo")), (0, "inicio"));
    // outro arquivo não conta
    let p = viagem_procurar(0, false, "4\toutro.gandr");
    assert_eq!(texto(&p, "motivo"), "pausar");
}

#[test]
fn paradas_com_condicao_contagem_e_registro() {
    gravar(LACO);
    let linha_de = |k: usize| numero(&lista(&viagem_passos(k, 1), "passos")[0], "linha");
    let valor = |k: usize, e: &str| {
        let r = viagem_avaliar(k, e);
        let v = &lista(&r, "valores")[0];
        v.obter("valor")
            .or_else(|| v.obter("erro"))
            .and_then(Json::texto)
            .unwrap_or("")
            .to_string()
    };
    // condição: só para quando i vale 2 (uma vez em cada chamada)
    let p = viagem_procurar(0, false, "4\tprograma.gandr\ti == 2");
    assert_eq!(texto(&p, "motivo"), "linha");
    let k = numero(&p, "passo");
    assert_eq!((linha_de(k), valor(k, "i")), (4, "2".to_string()));
    assert_eq!(valor(k, "t + i * 10"), "21");
    let p = viagem_procurar(k, false, "4\tprograma.gandr\ti == 2");
    assert_eq!(
        texto(&p, "motivo"),
        "pausar",
        "o pausar() vem antes da 2ª chamada"
    );
    let p = viagem_procurar(numero(&p, "passo"), false, "4\tprograma.gandr\ti == 2");
    assert_eq!(valor(numero(&p, "passo"), "n"), "2");
    // contagem: a 4ª passagem pela linha 4 (a primeira da segunda chamada,
    // depois do pausar)
    let p = viagem_procurar(0, false, "4\tprograma.gandr\t\t== 4");
    assert_eq!(texto(&p, "motivo"), "pausar");
    let p = viagem_procurar(numero(&p, "passo"), false, "4\tprograma.gandr\t\t== 4");
    let k4 = numero(&p, "passo");
    assert_eq!(
        (valor(k4, "n"), valor(k4, "i")),
        ("2".to_string(), "1".to_string())
    );
    // a partir de um passo depois dela, a contagem continua valendo desde o começo
    let p = viagem_procurar(k4, false, "4\tprograma.gandr\t\t== 4");
    assert_eq!(texto(&p, "motivo"), "fim");
    // para trás, a mesma parada
    let total = numero(&viagem_passos(0, 1), "total");
    let p = viagem_procurar(total - 1, true, "4\tprograma.gandr\t\t== 4");
    assert_eq!(numero(&p, "passo"), k4);
    // registro: escreve e não para (só o pausar para no caminho)
    let p = viagem_procurar(0, false, "4\tprograma.gandr\t\t\ti = {i}, t = {t}");
    assert_eq!(texto(&p, "motivo"), "pausar");
    let textos: Vec<&str> = lista(&p, "registros")
        .iter()
        .filter_map(|r| r.obter("texto").and_then(Json::texto))
        .collect();
    assert_eq!(textos, vec!["i = 1, t = 0", "i = 2, t = 1", "i = 3, t = 3"]);
    // condição que não dá para avaliar para com a mensagem
    let p = viagem_procurar(0, false, "4\tprograma.gandr\tnada > 1");
    assert_eq!(texto(&p, "motivo"), "erro");
    assert!(texto(&p, "mensagem").contains("nada"), "{p:?}");
    // a observação mostra o erro de um nome que não existe
    assert!(valor(0, "nada").contains("nada"));
}

/// Linha, colunas e saída de cada linha do teste de mesa, com o arquivo.
fn resumo_da_mesa(linhas: &[Json]) -> Vec<String> {
    linhas
        .iter()
        .map(|l| {
            let vs: Vec<String> = lista(l, "valores")
                .iter()
                .map(|v| format!("{}={}", texto(v, "coluna"), texto(v, "texto")))
                .collect();
            format!(
                "{}:{}|{}|{}",
                texto(l, "arquivo"),
                numero(l, "linha"),
                vs.join(","),
                texto(l, "saida")
            )
        })
        .collect()
}

const PILHA: &str = "#nível estruturas\nimportar { Pilha } de estruturas;\nvar p = novo Pilha<inteiro>();\np.empilhar(3);\np.empilhar(5);\nvar t = p.desempilhar();\nescreva(t);\n";

#[test]
fn andar_um_passo_nao_entra_na_biblioteca() {
    gravar(PILHA);
    let j = viagem_passos(0, 256);
    let passos = lista(&j, "passos");
    let num = |p: &Json, n: &str| p.obter(n).map(|_| numero(p, n));
    // andando com "Próximo passo" desde o começo, só aparecem as linhas do aluno
    let (mut k, mut linhas, mut falas) = (0, Vec::new(), Vec::new());
    loop {
        let p = &passos[k];
        assert!(
            p.obter("biblioteca").is_none(),
            "o passo {k} caiu na biblioteca"
        );
        linhas.push(num(p, "linha").unwrap());
        falas.push(texto(p, "explicacao"));
        match num(p, "proximo") {
            Some(n) => k = n,
            None => break,
        }
    }
    assert_eq!(linhas, [3, 4, 5, 6, 7]);
    assert_eq!(falas[2], "linha 4: `p` agora vale Pilha[3]");
    assert_eq!(
        falas[4],
        "linha 6: `p` agora vale Pilha[3]; `t` agora vale 5"
    );
    // e a volta passa pelos mesmos
    let mut volta = vec![k];
    while let Some(a) = num(&passos[k], "anterior") {
        k = a;
        volta.push(k);
    }
    assert_eq!(volta.len(), linhas.len());
    // dentro da biblioteca, o passo diz de onde é, e o quadro do aluno guarda a linha da chamada
    let dentro = passos
        .iter()
        .find(|p| p.obter("biblioteca").is_some())
        .unwrap();
    assert_eq!(texto(dentro, "biblioteca"), "estruturas");
}

#[test]
fn teste_de_mesa_mostra_o_efeito_da_biblioteca_na_linha_do_aluno() {
    gravar(PILHA);
    let m = viagem_mesa(0, 0);
    assert_eq!(
        resumo_da_mesa(lista(&m, "linhas")),
        [
            "programa.gandr:3|p=Pilha[]|",
            "programa.gandr:4|p=Pilha[3]|",
            "programa.gandr:5|p=Pilha[3, 5]|",
            "programa.gandr:6|p=Pilha[3],t=5|",
            "programa.gandr:7||5\n",
        ]
    );
}

#[test]
fn teste_de_mesa_com_biblioteca_aos_pedacos_da_o_mesmo_que_inteiro() {
    gravar(
        "#nível estruturas\nimportar { Fila, FilaCircular } de estruturas;\nvar f = novo Fila<inteiro>();\nvar c = novo FilaCircular<inteiro>(3);\npara i de 1 até 6 {\n    f.enfileirar(i);\n    c.enfileirar(i);\n    se i % 2 == 0 { escreva(f.desenfileirar(), c.desenfileirar()); }\n}\n",
    );
    let inteiro = lista(&viagem_mesa(0, 0), "linhas").to_vec();
    assert!(
        resumo_da_mesa(&inteiro)
            .iter()
            .all(|l| l.starts_with("programa.gandr:")),
        "{:?}",
        resumo_da_mesa(&inteiro)
    );
    for por_pedido in [1, 2, 5] {
        let mut aos_pedacos = Vec::new();
        let mut de = 0;
        loop {
            let m = viagem_mesa(de, por_pedido);
            aos_pedacos.extend(lista(&m, "linhas").iter().cloned());
            match m.obter("proximo").and_then(Json::numero) {
                Some(p) => de = p as usize,
                None => break,
            }
        }
        assert_eq!(
            resumo_da_mesa(&inteiro),
            resumo_da_mesa(&aos_pedacos),
            "{por_pedido} por pedido"
        );
        assert_eq!(inteiro, aos_pedacos);
    }
}

#[test]
fn teste_de_mesa_mostra_a_funcao_do_aluno_chamada_pela_biblioteca() {
    gravar(
        "#nível estruturas\nimportar { Heap } de estruturas;\nfunção maior(a: inteiro, b: inteiro): inteiro {\n    var d = b - a;\n    retorna d;\n}\nvar h = novo Heap<inteiro>(comparador: maior);\nh.inserir(2);\nh.inserir(7);\nescreva(h.removerTopo());\n",
    );
    let resumo = resumo_da_mesa(lista(&viagem_mesa(0, 0), "linhas"));
    assert!(
        resumo.iter().all(|l| l.starts_with("programa.gandr:")),
        "{resumo:?}"
    );
    // as variáveis da função do aluno aparecem; as locais da biblioteca, não
    assert!(resumo.iter().any(|l| l.contains("maior.d=")), "{resumo:?}");
    assert!(
        !resumo
            .iter()
            .any(|l| l.contains("subir.") || l.contains("inserir.")),
        "{resumo:?}"
    );
    assert_eq!(
        resumo.last().map(String::as_str),
        Some("programa.gandr:10|h=Heap[2]|7\n"),
        "{resumo:?}"
    );
}
#[test]
fn teste_de_mesa_escreve_as_estruturas_como_o_aluno_as_ve() {
    gravar("#nível estruturas\nimportar { ListaLigada } de estruturas;\nvar l = novo ListaLigada<inteiro>();\npara x em [1, 2, 3] { l.inserirNoFim(x); }\nl.inserirNoInício(0);\nl.inverter();\nescreva(l);\n");
    let linhas = resumo_da_mesa(lista(&viagem_mesa(0, 0), "linhas"));
    assert_eq!(
        linhas.first().map(String::as_str),
        Some("programa.gandr:3|l=nulo|")
    );
    assert!(
        linhas.contains(&"programa.gandr:5|l=0 -> 1 -> 2 -> 3 -> nulo|".to_string()),
        "{linhas:?}"
    );
    assert!(
        linhas.contains(&"programa.gandr:6|l=3 -> 2 -> 1 -> 0 -> nulo|".to_string()),
        "{linhas:?}"
    );
    // A linha do escreva mostra o mesmo texto que o programa escreve.
    assert_eq!(
        linhas.last().map(String::as_str),
        Some("programa.gandr:7||3 -> 2 -> 1 -> 0 -> nulo\n")
    );
}

#[test]
fn teste_de_mesa_escreve_cada_estrutura_como_o_escreva() {
    let casos: &[(&str, &str, &str)] = &[
        ("Pilha", "()", "x.empilhar(1);\nx.empilhar(2);"),
        (
            "Fila",
            "()",
            "x.enfileirar(1);\nx.enfileirar(2);\nx.desenfileirar();",
        ),
        ("Deque", "()", "x.inserirNoFim(1);\nx.inserirNoInício(0);"),
        (
            "FilaCircular",
            "(3)",
            "x.enfileirar(1);\nx.enfileirar(2);\nx.enfileirar(3);\nx.desenfileirar();\nx.enfileirar(4);",
        ),
        ("ListaLigada", "()", "x.inserirNoFim(1);\nx.inserirNoFim(2);"),
        (
            "ListaDuplamenteLigada",
            "()",
            "x.inserirNoFim(1);\nx.inserirNoFim(2);",
        ),
        (
            "ListaCircular",
            "()",
            "x.inserirNoFim(1);\nx.inserirNoFim(2);\nx.girar();",
        ),
        ("Heap", "()", "x.inserir(5);\nx.inserir(2);\nx.inserir(8);"),
        (
            "ÁrvoreBinária",
            "()",
            "x.inserir(4);\nx.inserir(2);\nx.inserir(6);\nx.inserir(1);",
        ),
        (
            "ÁrvoreBináriaDeBusca",
            "()",
            "x.inserir(4);\nx.inserir(2);\nx.inserir(6);\nx.inserir(5);",
        ),
    ];
    for (classe, args, passos) in casos {
        let codigo = format!(
            "#nível estruturas\nimportar {{ {classe} }} de estruturas;\nvar x = novo {classe}<inteiro>{args};\n{passos}\nescreva(x);\n"
        );
        gravar(&codigo);
        let mesa = viagem_mesa(0, 0);
        let linhas = lista(&mesa, "linhas");
        let celula = linhas
            .iter()
            .flat_map(|l| lista(l, "valores"))
            .filter(|v| texto(v, "coluna") == "x")
            .map(|v| texto(v, "texto").to_string())
            .next_back()
            .unwrap_or_default();
        let escrito = linhas.last().map(|l| texto(l, "saida")).unwrap_or("");
        assert_eq!(format!("{celula}\n"), escrito, "{classe}");
    }
    // As que o desenho não escreve igual seguem com os campos de dentro.
    gravar("#nível estruturas\nimportar { FilaDePrioridade } de estruturas;\nvar x = novo FilaDePrioridade<inteiro>();\nx.enfileirar(5, 2.0);\n");
    let mesa = viagem_mesa(0, 0);
    let ultima = resumo_da_mesa(lista(&mesa, "linhas"))
        .pop()
        .unwrap_or_default();
    assert!(ultima.contains("x=FilaDePrioridade{"), "{ultima}");
}

#[test]
fn passo_a_passo_desenha_a_fila_circular_com_frente_fim_e_volta() {
    gravar("#nível estruturas\nimportar { FilaCircular } de estruturas;\nvar c = novo FilaCircular<inteiro>(3);\npara x em [1, 2, 3] { c.enfileirar(x); }\nc.desenfileirar();\nc.enfileirar(4);\nescreva(c);\n");
    let j = viagem_passos(0, 10000);
    let ultimo = lista(&j, "passos").last().cloned().unwrap_or(Json::Nulo);
    let desenhos = lista(&ultimo, "desenhos");
    let fila = desenhos
        .iter()
        .find(|d| texto(d, "forma") == "fila_circular")
        .unwrap_or_else(|| panic!("sem o desenho da fila circular: {desenhos:?}"));
    let textos: Vec<&str> = fila
        .obter("cena")
        .map(|c| lista(c, "pecas"))
        .unwrap_or(&[])
        .iter()
        .map(|p| texto(p, "texto"))
        .collect();
    for esperado in ["frente", "fim", "volta ao 0", "4", "2", "3"] {
        assert!(
            textos.contains(&esperado),
            "falta {esperado:?} em {textos:?}"
        );
    }
}

/// As contas do passo `k`: `(linha, texto, com, valor)`.
fn contas(k: usize) -> Vec<(i64, String, String, String)> {
    let r = viagem_partes(k);
    let mut v = Vec::new();
    for c in r.obter("contas").and_then(Json::lista).unwrap_or(&[]) {
        let linha = c.obter("linha").and_then(Json::numero).unwrap_or(0.0) as i64;
        for p in c.obter("partes").and_then(Json::lista).unwrap_or(&[]) {
            let t = |n: &str| {
                p.obter(n)
                    .and_then(Json::texto)
                    .unwrap_or_default()
                    .to_string()
            };
            v.push((linha, t("texto"), t("com"), t("valor")));
        }
    }
    v
}

#[test]
fn a_conta_da_linha_sai_por_partes_com_os_valores_da_execucao() {
    let codigo = "funcao dobro(n: inteiro): inteiro {\n    retorna n * 2;\n}\n\
                  var a = 3;\nvar media = (a + dobro(4)) / 2.0;\n\
                  se a > 5 e media > 1 { escreva(\"não\"); }\n";
    let r = viagem_gravar(&ProjetoWeb::de_um(codigo), "", 0);
    assert!(r.obter("erro").is_some_and(Json::eh_nulo));
    let l = |n: i64, a: &str, b: &str, c: &str| (n, a.into(), b.into(), c.into());
    // `dobro` acabou de voltar: a conta dela e a da linha que chamou
    assert_eq!(
        contas(3),
        vec![
            l(2, "n * 2", "4 * 2", "8"),
            l(5, "dobro(4)", "", "8"),
            l(5, "a + dobro(4)", "3 + 8", "11"),
            l(5, "(a + dobro(4)) / 2.0", "11 / 2.0", "5.5"),
        ]
    );
    // o lado direito do `e` não foi calculado
    assert_eq!(
        contas(4),
        vec![
            l(6, "a > 5", "3 > 5", "falso"),
            l(6, "a > 5 e media > 1", "falso e media > 1", "falso"),
        ]
    );
    assert!(contas(0).is_empty());
    viagem_fechar();
}

#[test]
fn a_conta_do_mais_igual_mostra_o_valor_somado_e_nao_a_soma() {
    let codigo = "var v = [4, 9];\nvar s = 8;\nvar i = 0;\ns += v[i];\nescreva(s);\n";
    viagem_gravar(&ProjetoWeb::de_um(codigo), "", 0);
    assert_eq!(
        contas(4),
        vec![(4, "v[i]".into(), "v[0]".into(), "4".into())]
    );
    viagem_fechar();
}

#[test]
fn a_conta_aparece_dentro_de_se_var_e_de_enquanto_var() {
    let codigo = "#nivel poo\n\
                  var a: inteiro? = 3;\n\
                  var s = 1;\n\
                  se var n = a {\n    s = n + 4;\n}\n\
                  enquanto var n = a {\n    s = n * 5;\n    a = nulo;\n}\n\
                  escreva(s);\n";
    let r = viagem_gravar(&ProjetoWeb::de_um(codigo), "", 0);
    let total = r.obter("total").and_then(Json::inteiro).unwrap_or(12) as usize;
    let todas: Vec<_> = (0..total).flat_map(contas).collect();
    let tem =
        |n: i64, a: &str, b: &str, c: &str| todas.contains(&(n, a.into(), b.into(), c.into()));
    assert!(tem(5, "n + 4", "3 + 4", "7"), "{todas:?}");
    assert!(tem(8, "n * 5", "3 * 5", "15"), "{todas:?}");
    viagem_fechar();
}
