//! UML 2.5 do projeto: os 14 diagramas saem dos exemplos de POO, e a execução do
//! banco gera o diagrama de sequência de um saque, com a criação da exceção e a
//! volta da falha para o programa.

use gandr_cli::uml::{self, Pedido};
use gandr_diagramas::uml::{Diagrama, Tipo, TIPOS};
use std::path::Path;

fn projeto(arquivo: &str) -> gandr_cli::Projeto {
    let caminho = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../exemplos/poo")
        .join(arquivo);
    let texto = std::fs::read_to_string(&caminho).unwrap();
    gandr_cli::compilar_projeto(&caminho, arquivo, &texto, &gandr_cli::ler_do_disco)
        .unwrap_or_else(|(_, d)| panic!("{d:?}"))
}

fn gerar(arquivo: &str, tipo: Tipo, foco: Option<&str>) -> Diagrama {
    let pedido = Pedido {
        foco: foco.map(String::from),
        ..Pedido::default()
    };
    uml::gerar(&projeto(arquivo), tipo, &pedido).unwrap()
}

/// (rótulo, tipo, de, para) com os nomes dos nós.
fn ligacoes(d: &Diagrama) -> Vec<(String, String, String, String)> {
    let nome = |id: &str| d.no(id).map(|n| n.nome.clone()).unwrap_or_default();
    d.ligacoes
        .iter()
        .map(|g| {
            (
                g.rotulo.clone().unwrap_or_default(),
                g.tipo.clone(),
                nome(&g.de),
                nome(&g.para),
            )
        })
        .collect()
}

fn tem(
    v: &[(String, String, String, String)],
    rotulo: &str,
    tipo: &str,
    de: &str,
    para: &str,
) -> bool {
    v.iter()
        .any(|(r, t, a, b)| r == rotulo && t == tipo && a == de && b == para)
}

#[test]
fn saque_do_banco_em_sequencia() {
    let d = gerar("banco.gandr", Tipo::Sequencia, Some("sacar"));
    let vidas: Vec<&str> = d
        .nos
        .iter()
        .filter(|n| n.forma == "linha_vida")
        .map(|n| n.nome.as_str())
        .collect();
    assert_eq!(
        vidas,
        [
            ":programa",
            "ana: ContaCorrente",
            ":Dinheiro",
            ":SaldoInsuficiente"
        ]
    );
    let l = ligacoes(&d);
    assert!(
        tem(
            &l,
            "sacar(Dinheiro(centavos: 40000))",
            "mensagem",
            ":programa",
            "ana: ContaCorrente"
        ),
        "{l:#?}"
    );
    assert!(tem(
        &l,
        "limiteDeSaque()",
        "mensagem",
        "ana: ContaCorrente",
        "ana: ContaCorrente"
    ));
    assert!(tem(
        &l,
        "comparar(Dinheiro(centavos: 20000))",
        "mensagem",
        "ana: ContaCorrente",
        ":Dinheiro"
    ));
    assert!(tem(
        &l,
        "20000",
        "resposta",
        ":Dinheiro",
        "ana: ContaCorrente"
    ));
    assert!(tem(
        &l,
        "SaldoInsuficiente(Dinheiro(centavos: 40000), Dinheiro(centavos: 20000))",
        "criacao",
        "ana: ContaCorrente",
        ":SaldoInsuficiente"
    ));
    assert!(tem(
        &l,
        "falha: SaldoInsuficiente",
        "resposta",
        "ana: ContaCorrente",
        ":programa"
    ));
    // as mensagens descem na ordem em que aconteceram
    let ys: Vec<f64> = d.ligacoes.iter().map(|g| g.y.unwrap()).collect();
    assert!(ys.windows(2).all(|w| w[0] < w[1]), "{ys:?}");
    // cada ativação fica dentro da sua linha de vida
    for a in d.nos.iter().filter(|n| n.forma == "ativacao") {
        let v = d.no(a.pai.as_deref().unwrap()).unwrap();
        assert!(
            a.y >= v.y && a.y + a.a <= v.y + v.a,
            "{} fora de {}",
            a.id,
            v.nome
        );
    }
    let m = uml::sequencia_mermaid(&d);
    assert!(m.starts_with("sequenceDiagram\n"));
    assert!(m.contains("create participant"), "{m}");
}

#[test]
fn saque_que_da_certo_move_o_saldo() {
    // a terceira chamada de sacar é a da poupança da Bia, que tem saldo
    let d = gerar("banco.gandr", Tipo::Sequencia, Some("sacar#3"));
    let l = ligacoes(&d);
    assert!(
        l.iter()
            .any(|(r, _, a, b)| r.starts_with("mover(") && a == b),
        "{l:#?}"
    );
    assert!(!l.iter().any(|(r, ..)| r.starts_with("falha")));
}

#[test]
fn foco_que_nao_foi_chamado_avisa() {
    let d = gerar("banco.gandr", Tipo::Sequencia, Some("voar"));
    assert!(d.avisos.iter().any(|a| a.contains("não chamou `voar`")));
    assert!(!d.ligacoes.is_empty());
}

#[test]
fn estados_do_livro_na_biblioteca() {
    let d = gerar("biblioteca.gandr", Tipo::Estados, None);
    let l = ligacoes(&d);
    assert!(
        tem(&l, "emprestarPara", "transicao", "Disponível", "Emprestado"),
        "{l:#?}"
    );
    assert!(d.nos.iter().any(|n| n.forma == "inicial"));
    assert!(uml::estados_mermaid(&d).contains("Disponível --> Emprestado : emprestarPara"));
    let t = gerar("biblioteca.gandr", Tipo::Tempo, None);
    assert!(t
        .nos
        .iter()
        .all(|n| n.forma == "linha_tempo" && !n.serie.is_empty()));
}

#[test]
fn objetos_e_comunicacao_do_banco() {
    let o = gerar("banco.gandr", Tipo::Objetos, None);
    let nomes: Vec<&str> = o.nos.iter().map(|n| n.nome.as_str()).collect();
    assert!(nomes.contains(&"ana: ContaCorrente") && nomes.contains(&"bia: Poupança"));
    let ana = o
        .nos
        .iter()
        .find(|n| n.nome == "ana: ContaCorrente")
        .unwrap();
    assert!(ana.secoes[0].iter().any(|l| l.texto == "titular = Ana"));
    let c = gerar("banco.gandr", Tipo::Comunicacao, Some("transferir"));
    let numeradas: Vec<&str> = c
        .ligacoes
        .iter()
        .flat_map(|g| g.mensagens.iter().map(|m| m.texto.as_str()))
        .collect();
    assert!(
        numeradas.iter().any(|t| t.starts_with("1: transferir(")),
        "{numeradas:?}"
    );
    assert!(numeradas.iter().any(|t| t.starts_with("1.1: sacar(")));
    assert!(numeradas.iter().any(|t| t.starts_with("1.2: depositar(")));
}

#[test]
fn os_quatorze_diagramas_saem_em_json_e_svg() {
    for arquivo in ["banco.gandr", "biblioteca.gandr", "zoologico.gandr"] {
        for &tipo in TIPOS.iter() {
            let d = gerar(arquivo, tipo, None);
            assert_eq!(d.tipo, tipo);
            let j = d.json();
            assert!(
                j.starts_with("{\"formato\":\"gandr-uml\",\"versao\":1,"),
                "{arquivo} {tipo:?}"
            );
            let svg = gandr_diagramas::uml::desenhar(&d, true);
            assert!(
                svg.starts_with("<svg") && svg.trim_end().ends_with("</svg>"),
                "{arquivo} {tipo:?}"
            );
            // nenhum nó sem tamanho (o editor precisa da caixa para arrastar)
            for n in &d.nos {
                assert!(n.l > 0.0 && n.a > 0.0, "{arquivo} {tipo:?} {}", n.id);
            }
            // ligações apontam para nós que existem
            for g in &d.ligacoes {
                assert!(
                    d.no(&g.de).is_some() && d.no(&g.para).is_some(),
                    "{arquivo} {tipo:?} {}",
                    g.id
                );
            }
        }
    }
}

#[test]
fn diagramas_estaticos_do_banco() {
    let c = gerar("banco.gandr", Tipo::Classes, None);
    let l = ligacoes(&c);
    assert!(tem(&l, "", "heranca", "ContaCorrente", "Conta"), "{l:#?}");
    assert!(l
        .iter()
        .any(|(_, t, a, b)| t == "realizacao" && a == "Dinheiro" && b.starts_with("Comparável")));
    let conta = c.nos.iter().find(|n| n.nome == "Conta").unwrap();
    assert!(conta.italico, "classe abstrata em itálico");
    let p = gerar("banco.gandr", Tipo::Pacotes, None);
    assert!(p
        .nos
        .iter()
        .any(|n| n.forma == "pacote" && n.nome == "banco"));
    let u = gerar("banco.gandr", Tipo::CasosDeUso, None);
    assert!(u.nos.iter().any(|n| n.forma == "ator"));
    assert!(u
        .nos
        .iter()
        .any(|n| n.forma == "caso_uso" && n.nome == "Sacar"));
    assert!(!u.avisos.is_empty(), "casos de uso são rascunho");
    let a = gerar("banco.gandr", Tipo::Atividade, None);
    assert!(a.nos.iter().any(|n| n.forma == "inicial") && a.nos.iter().any(|n| n.forma == "final"));
}
