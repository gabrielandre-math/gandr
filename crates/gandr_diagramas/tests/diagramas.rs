//! Diagramas gerados a partir dos programas de `exemplos/` e `conformidade/`.
//!
//! Com a variável `GANDR_DIAG_DESPEJO=pasta`, todos os diagramas são gravados
//! nessa pasta, para conferir o Mermaid com o `mmdc` e o SVG com outro leitor
//! de XML.

use gandr_diagramas::{diagrama_classes, fluxograma, Formato};
use gandr_sintaxe::ast::{InstrK, Programa};
use std::path::{Path, PathBuf};

fn coletar(dir: &Path, saida: &mut Vec<PathBuf>) {
    let mut v: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .collect();
    v.sort();
    for p in v {
        if p.is_dir() {
            coletar(&p, saida);
        } else if p.extension().is_some_and(|e| e == "gandr") {
            saida.push(p);
        }
    }
}

fn raiz() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn todos() -> Vec<PathBuf> {
    let mut v = Vec::new();
    coletar(&raiz().join("exemplos"), &mut v);
    coletar(&raiz().join("conformidade"), &mut v);
    v
}

/// Programa sem erros de sintaxe, ou nada.
fn analisar(p: &Path) -> Option<Programa> {
    let texto = std::fs::read_to_string(p).unwrap();
    let r = gandr_sintaxe::analisar(&texto);
    if r.diagnosticos.iter().any(|d| d.eh_erro()) {
        None
    } else {
        Some(r.programa)
    }
}

fn exemplo(caminho: &str) -> Programa {
    analisar(&raiz().join(caminho)).expect("exemplo sem erros de sintaxe")
}

/// Conferência simples de XML bem formado: marcas abertas e fechadas na
/// ordem certa, atributos entre aspas e entidades conhecidas.
fn xml_bem_formado(s: &str) -> Result<(), String> {
    let mut pilha: Vec<String> = Vec::new();
    let b = s.as_bytes();
    let mut i = 0;
    let entidade = |resto: &str| {
        ["&amp;", "&lt;", "&gt;", "&quot;", "&#39;"]
            .iter()
            .any(|e| resto.starts_with(e))
    };
    while i < b.len() {
        match b[i] {
            b'<' => {
                let fim = s[i..].find('>').ok_or("marca sem `>`")? + i;
                let marca = &s[i + 1..fim];
                if let Some(nome) = marca.strip_prefix('/') {
                    let aberta = pilha.pop().ok_or("fechamento sem abertura")?;
                    if aberta != nome.trim() {
                        return Err(format!("fechou `{nome}` mas `{aberta}` estava aberta"));
                    }
                } else {
                    let sozinha = marca.ends_with('/');
                    let corpo = marca.trim_end_matches('/');
                    let nome = corpo.split_whitespace().next().ok_or("marca vazia")?;
                    if !corpo.matches('"').count().is_multiple_of(2) {
                        return Err(format!("aspas desiguais em `{marca}`"));
                    }
                    if corpo.contains('<') {
                        return Err(format!("`<` dentro da marca `{marca}`"));
                    }
                    if !sozinha {
                        pilha.push(nome.to_string());
                    }
                }
                i = fim + 1;
            }
            b'&' => {
                if !entidade(&s[i..]) {
                    return Err(format!(
                        "`&` solto perto de {:?}",
                        &s[i..(i + 20).min(s.len())]
                    ));
                }
                i += 1;
            }
            b'>' => return Err("`>` solto no texto".into()),
            _ => i += 1,
        }
    }
    if pilha.is_empty() {
        Ok(())
    } else {
        Err(format!("marcas sem fechar: {pilha:?}"))
    }
}

fn despejar(nome: &str, conteudo: &str) {
    if let Ok(pasta) = std::env::var("GANDR_DIAG_DESPEJO") {
        let pasta = Path::new(&pasta);
        std::fs::create_dir_all(pasta).unwrap();
        std::fs::write(pasta.join(nome), conteudo).unwrap();
    }
}

/// Nomes das funções soltas do programa.
fn funcoes(p: &Programa) -> Vec<String> {
    p.instrucoes
        .iter()
        .filter_map(|i| match &i.tipo {
            InstrK::Funcao(f) => f.nome.as_ref().map(|d| d.nome.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn todos_os_programas_geram_diagramas_validos() {
    let mut programas = 0;
    let mut com_classes = 0;
    let mut fluxos = 0;
    for p in todos() {
        let Some(prog) = analisar(&p) else { continue };
        programas += 1;
        let base = p
            .strip_prefix(raiz())
            .unwrap()
            .to_string_lossy()
            .replace(['/', '.'], "_");

        let mmd = diagrama_classes(&prog, Formato::Mermaid);
        let puml = diagrama_classes(&prog, Formato::PlantUml);
        let svg = diagrama_classes(&prog, Formato::Svg);
        assert!(mmd.starts_with("classDiagram\n"), "{p:?}");
        assert!(
            puml.starts_with("@startuml\n") && puml.ends_with("@enduml\n"),
            "{p:?}"
        );
        xml_bem_formado(&svg).unwrap_or_else(|e| panic!("{p:?}: {e}"));
        if mmd.lines().count() > 1 {
            com_classes += 1;
            despejar(&format!("{base}_classes.mmd"), &mmd);
            despejar(&format!("{base}_classes.puml"), &puml);
            despejar(&format!("{base}_classes.svg"), &svg);
        }

        let mut alvos: Vec<Option<String>> = vec![None];
        alvos.extend(funcoes(&prog).into_iter().map(Some));
        for (k, alvo) in alvos.iter().enumerate() {
            let m = fluxograma(&prog, alvo.as_deref(), Formato::Mermaid)
                .unwrap_or_else(|e| panic!("{p:?}: {e}"));
            let s = fluxograma(&prog, alvo.as_deref(), Formato::Svg)
                .unwrap_or_else(|e| panic!("{p:?}: {e}"));
            assert!(m.starts_with("flowchart TD\n"), "{p:?}");
            assert!(m.contains("([\"Fim\"])"), "{p:?} {alvo:?}");
            xml_bem_formado(&s).unwrap_or_else(|e| panic!("{p:?} {alvo:?}: {e}"));
            despejar(&format!("{base}_fluxo{k}.mmd"), &m);
            despejar(&format!("{base}_fluxo{k}.svg"), &s);
            fluxos += 1;
        }
    }
    assert!(programas >= 370, "só {programas} programas");
    assert!(com_classes >= 60, "só {com_classes} programas com classes");
    assert!(fluxos >= programas, "só {fluxos} fluxogramas");
}

#[test]
fn banco_tem_heranca_composicao_e_membros_marcados() {
    let p = exemplo("exemplos/poo/banco.gandr");
    let m = diagrama_classes(&p, Formato::Mermaid);
    for esperado in [
        "class Conta[\"Conta\"] {",
        "<<abstrata>>",
        "<<registro>>",
        "-total: inteiro$",
        "#extrato: texto[]",
        "+limiteDeSaque() Dinheiro*",
        "+reais(valor: real) Dinheiro$",
        "+operador +(o: Dinheiro) Dinheiro",
        "+obter saldo: Dinheiro",
        "class Poupanca[\"Poupança\"]",
        "Conta <|-- ContaCorrente",
        "Conta <|-- Poupanca",
        "ErroDeValor <|-- SaldoInsuficiente",
        "Comparavel_Dinheiro_ <|.. Dinheiro",
        "Conta *-- \"1\" Dinheiro : _saldo",
    ] {
        assert!(m.contains(esperado), "faltou {esperado:?} em\n{m}");
    }

    let u = diagrama_classes(&p, Formato::PlantUml);
    for esperado in [
        "abstract class \"Conta\" as Conta {",
        "{static} -total: inteiro",
        "{abstract} +limiteDeSaque(): Dinheiro",
        "class \"Dinheiro\" as Dinheiro <<registro>>",
        "interface \"Comparável<Dinheiro>\" as Comparavel_Dinheiro_",
        "Conta <|-- ContaCorrente",
    ] {
        assert!(u.contains(esperado), "faltou {esperado:?} em\n{u}");
    }

    let s = diagrama_classes(&p, Formato::Svg);
    assert!(s.contains("url(#triangulo)"));
    assert!(s.contains("url(#losango-cheio)"));
    assert!(s.contains("text-decoration=\"underline\""));
    assert!(s.contains("font-style=\"italic\""));
    assert!(s.contains("font-family=\"Onest, sans-serif\""));
    for cor in ["#161614", "#1f9e66", "#f4f2ee"] {
        assert!(s.contains(cor), "faltou a cor {cor}");
    }
}

#[test]
fn biblioteca_tem_enumeracao_interface_e_agregacao() {
    let p = exemplo("exemplos/poo/biblioteca.gandr");
    let m = diagrama_classes(&p, Formato::Mermaid);
    for esperado in [
        "<<enumeração>>",
        "<<interface>>",
        "Emprestavel <|.. Item",
        "Item <|-- Livro",
        "Item *-- \"1\" Situacao : situação",
        "Biblioteca o-- \"*\" Item : acervo",
    ] {
        assert!(m.contains(esperado), "faltou {esperado:?} em\n{m}");
    }
    let s = diagrama_classes(&p, Formato::Svg);
    assert!(s.contains("url(#losango-vazio)"));
    assert!(
        s.contains("stroke-dasharray=\"6 4\""),
        "implementação tracejada"
    );
}

#[test]
fn zoologico_tem_mescla_interfaces_e_generico() {
    let p = exemplo("exemplos/poo/zoologico.gandr");
    let m = diagrama_classes(&p, Formato::Mermaid);
    for esperado in [
        "<<mescla>>",
        "Animal ..> Registravel : «mescla»",
        "Nadador <|.. Pato",
        "Voador <|.. Pato",
        "+velocidadeNado() real*",
        "class Recinto[\"Recinto&lt;T: Animal&gt;\"]",
        "-moradores: T[]",
    ] {
        assert!(m.contains(esperado), "faltou {esperado:?} em\n{m}");
    }
    assert!(diagrama_classes(&p, Formato::Svg).contains("«mescla»"));
}

#[test]
fn padroes_de_projeto() {
    let obs = exemplo("exemplos/poo/padroes/observador.gandr");
    let m = diagrama_classes(&obs, Formato::Mermaid);
    assert!(
        m.contains("Assunto o-- \"*\" Observador : observadores"),
        "{m}"
    );
    assert!(m.contains("Observador <|.. Painel"), "{m}");

    let est = exemplo("exemplos/poo/padroes/estrategia.gandr");
    let m = diagrama_classes(&est, Formato::Mermaid);
    assert!(
        m.contains("Carrinho --> \"1\" EstrategiaDeFrete : estratégia"),
        "{m}"
    );

    let unico = exemplo("exemplos/poo/padroes/singleton.gandr");
    let m = diagrama_classes(&unico, Formato::Mermaid);
    assert!(m.contains("Configuracao --> \"0..1\" Configuracao"), "{m}");
    let s = diagrama_classes(&unico, Formato::Svg);
    xml_bem_formado(&s).unwrap();
}

#[test]
fn fluxograma_da_busca_binaria() {
    let p = exemplo("conformidade/10_algoritmos/099_busca_binaria.gandr");
    let m = fluxograma(&p, Some("buscaBinaria"), Formato::Mermaid).unwrap();
    assert!(m.contains("n0([\"Início: buscaBinaria(v, alvo)\"])"), "{m}");
    assert!(m.contains("{\"inicio #lt;= fim?\"}"), "{m}");
    assert!(m.contains("[\"retorna meio\"]"), "{m}");
    assert_eq!(m.matches("-->|\"sim\"|").count(), 3, "{m}");
    assert_eq!(m.matches("-->|\"não\"|").count(), 3, "{m}");

    // o programa principal só chama a função
    let principal = fluxograma(&p, None, Formato::Mermaid).unwrap();
    assert!(
        principal.contains("[/\"escreva(buscaBinaria(v, 13))"),
        "{principal}"
    );
    assert!(!principal.contains("inicio"), "{principal}");
}

#[test]
fn fluxogramas_de_algoritmos_em_svg() {
    for (arquivo, funcao) in [
        ("conformidade/10_algoritmos/098_bolha_com_troca.gandr", None),
        (
            "conformidade/10_algoritmos/100_crivo_de_eratostenes.gandr",
            None,
        ),
        ("conformidade/10_algoritmos/102_torre_de_hanoi.gandr", None),
    ] {
        let p = exemplo(arquivo);
        let s = fluxograma(&p, funcao, Formato::Svg).unwrap();
        xml_bem_formado(&s).unwrap_or_else(|e| panic!("{arquivo}: {e}"));
        assert!(
            s.contains("<polygon"),
            "{arquivo}: losango ou paralelogramo"
        );
        assert!(s.contains("marker-end=\"url(#seta)\""));
    }
}

#[test]
fn erros_do_fluxograma() {
    let p = exemplo("exemplos/poo/banco.gandr");
    assert!(fluxograma(&p, Some("naoExiste"), Formato::Mermaid).is_err());
    assert!(fluxograma(&p, None, Formato::PlantUml).is_err());
    // métodos também podem ser pedidos
    let m = fluxograma(&p, Some("Conta.sacar"), Formato::Mermaid).unwrap();
    assert!(m.contains(">\"falhar novo SaldoInsuficiente("), "{m}");
    assert!(m.contains("([\"Erro\"])"), "{m}");
}
