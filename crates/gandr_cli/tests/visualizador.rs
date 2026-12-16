//! O visualizador da IDE com os programas de `exemplos/estruturas/`: cada
//! passo gravado tem um fluxograma vivo coerente (a caixa acesa é a da
//! instrução do passo, as contagens só crescem e andar para trás dá os mesmos
//! números) e cada estrutura desenhada tem peças com chaves únicas, que ficam
//! as mesmas enquanto a estrutura não muda. É isso que deixa a interface
//! animar uma troca de lugar em vez de redesenhar tudo.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use gandr_cli::fluxo_vivo::{FluxoVivo, Fluxos};
use gandr_cli::json::Json;
use gandr_cli::viagem::{self, OpcoesViagem};

/// Passos olhados em cada programa (os exemplos maiores passam de 10 mil).
const PASSOS: usize = 2500;

fn exemplos() -> Vec<PathBuf> {
    let pasta = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../exemplos/estruturas");
    let mut lista: Vec<PathBuf> = fs::read_dir(&pasta)
        .expect("a pasta existe")
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("gandr"))
        .collect();
    lista.sort();
    assert_eq!(lista.len(), 12, "exemplos/estruturas mudou");
    lista
}

fn gravar(caminho: &Path) -> viagem::Viagem<Box<gandr_cli::Projeto>> {
    let nome = caminho.file_name().unwrap().to_string_lossy().to_string();
    let texto = fs::read_to_string(caminho).unwrap();
    let ler = |_: &Path| None;
    let p = gandr_cli::compilar_projeto(Path::new(&nome), &nome, &texto, &ler)
        .unwrap_or_else(|(_, d)| panic!("{nome}: {d:?}"));
    let opcoes = OpcoesViagem {
        semente: Some(7),
        ..OpcoesViagem::default()
    };
    viagem::gravar(Box::new(p), "3\n7\n8\n9\n", &opcoes)
}

fn texto<'a>(j: &'a Json, chave: &str) -> &'a str {
    j.obter(chave).and_then(Json::texto).unwrap_or_default()
}

#[test]
fn fluxograma_vivo_acompanha_cada_passo() {
    for caminho in exemplos() {
        let nome = caminho.file_name().unwrap().to_string_lossy().to_string();
        let v = gravar(&caminho);
        assert!(!v.marcos.is_empty(), "{nome}: sem passos");
        let ate = v.marcos.len().min(PASSOS);
        let p = v.projeto();
        let mut fluxos = Fluxos::default();
        let mut antes: HashMap<String, Vec<Option<u64>>> = HashMap::new();
        let mut acesos = 0;
        for k in 0..ate {
            let pos = v.marcos[k].trecho.inicio;
            let fx = fluxos
                .de(p, pos, None)
                .unwrap_or_else(|e| panic!("{nome}, passo {k}: {e}"));
            // o mesmo desenho que montar do zero
            if k % 97 == 0 {
                let solto = FluxoVivo::montar(p, pos, None).unwrap();
                assert!(
                    solto.chave == fx.chave && solto.svg == fx.svg,
                    "{nome}, passo {k}: o desenho guardado difere do novo"
                );
            }
            let c = fx.contar(&v.marcos, k);
            assert_eq!(c.nos.len(), fx.grafo.nos.len(), "{nome}, passo {k}");
            assert_eq!(c.arestas.len(), fx.grafo.arestas.len(), "{nome}, passo {k}");
            if let Some(a) = c.atual {
                acesos += 1;
                // a caixa acesa já rodou, menos o teste de um laço na
                // entrada: ele acende antes da primeira avaliação
                let teste = matches!(
                    fx.grafo.nos[a].conta,
                    gandr_diagramas::fluxo::Conta::Desvio(_)
                );
                assert!(
                    teste || c.nos[a].unwrap_or(1) >= 1,
                    "{nome}, passo {k}: a caixa acesa {:?} nunca rodou",
                    fx.grafo.nos[a].linhas
                );
            }
            // as contagens de um mesmo desenho só crescem com o tempo
            if let Some(velhas) = antes.get(&fx.chave) {
                for (i, (a, b)) in velhas.iter().zip(&c.nos).enumerate() {
                    assert!(
                        a.unwrap_or(0) <= b.unwrap_or(0),
                        "{nome}, passo {k}, caixa {i} {:?} {:?}: {a:?} > {b:?}",
                        fx.grafo.nos[i].linhas,
                        fx.grafo.nos[i].conta
                    );
                }
            }
            antes.insert(fx.chave.clone(), c.nos.clone());
            assert!(
                fx.svg.contains("data-no=\"0\""),
                "{nome}: desenho sem os grupos dos nós"
            );
        }
        // quase todo passo acende uma caixa (os de fora são declarações sem caixa)
        assert!(
            acesos * 10 >= ate * 8,
            "{nome}: só {acesos} de {ate} passos acenderam uma caixa"
        );

        // voltar no tempo dá os mesmos números que contar do zero
        let k = ate - 1;
        let fx = fluxos.de(p, v.marcos[k].trecho.inicio, None).unwrap();
        let ida = fx.contar(&v.marcos, k);
        let meio = fx.contar(&v.marcos, k / 2);
        let volta = fx.contar(&v.marcos, k);
        assert_eq!(ida, volta, "{nome}: ida e volta diferem");
        let mut novo = FluxoVivo::montar(p, v.marcos[k].trecho.inicio, Some(&fx.chave)).unwrap();
        assert_eq!(
            novo.contar(&v.marcos, k / 2),
            meio,
            "{nome}: voltar para a metade diferiu de contar do zero"
        );
    }
}

#[test]
fn estruturas_desenhadas_tem_chaves_unicas_e_estaveis() {
    let mut com_desenho = 0;
    for caminho in exemplos() {
        let nome = caminho.file_name().unwrap().to_string_lossy().to_string();
        let v = gravar(&caminho);
        let ate = v.marcos.len().min(PASSOS);
        let mut anterior: HashMap<String, (String, Vec<String>)> = HashMap::new();
        let mut viu = false;
        for k in 0..ate {
            let Some(r) = v.retrato(k) else { continue };
            let Some(Json::Lista(ds)) = gandr_cli::desenhos::desenhos_json(&r) else {
                continue;
            };
            viu = true;
            for d in &ds {
                let id = d
                    .obter("id")
                    .and_then(Json::numero)
                    .map(|n| n.to_string())
                    .expect("id");
                let cena = d.obter("cena").expect("cena");
                let pecas = cena.obter("pecas").and_then(Json::lista).unwrap_or(&[]);
                let chaves: Vec<String> = pecas
                    .iter()
                    .map(|p| texto(p, "chave").to_string())
                    .collect();
                assert!(
                    chaves.iter().all(|c| !c.is_empty()),
                    "{nome}, passo {k}: peça sem chave"
                );
                let unicas: HashSet<&String> = chaves.iter().collect();
                assert_eq!(
                    unicas.len(),
                    chaves.len(),
                    "{nome}, passo {k}: chaves repetidas em {id}"
                );
                let desenho = texto(d, "texto").to_string();
                if let Some((t, cs)) = anterior.get(&id) {
                    if *t == desenho {
                        assert_eq!(
                            cs, &chaves,
                            "{nome}, passo {k}: {id} não mudou, mas as chaves mudaram"
                        );
                    }
                }
                anterior.insert(id, (desenho, chaves));
            }
        }
        if viu {
            com_desenho += 1;
        }
    }
    // os exemplos que marcam estruturas com @visualizar desenham alguma coisa
    assert!(
        com_desenho >= 6,
        "só {com_desenho} exemplos desenharam estruturas"
    );
}
