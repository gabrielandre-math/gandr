//! Ida e volta sem perdas da árvore concreta sobre todos os programas `.gandr`
//! de `conformidade/` e `exemplos/`: o texto da árvore é a fonte, byte a byte,
//! e a AST e os diagnósticos são os mesmos do parser normal.

use gandr_sintaxe::cst::{analisar_com_cst, ElementoSintaxe, TipoSintaxe};
use std::path::{Path, PathBuf};

fn arquivos(dir: &Path, saida: &mut Vec<PathBuf>) {
    let Ok(entradas) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entradas: Vec<PathBuf> = entradas.flatten().map(|e| e.path()).collect();
    entradas.sort();
    for p in entradas {
        if p.is_dir() {
            arquivos(&p, saida);
        } else if p.extension().is_some_and(|e| e == "gandr") {
            saida.push(p);
        }
    }
}

#[test]
fn ida_e_volta_em_conformidade_e_exemplos() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut lista = Vec::new();
    arquivos(&raiz.join("conformidade"), &mut lista);
    arquivos(&raiz.join("exemplos"), &mut lista);
    assert!(lista.len() >= 400, "só {} arquivos", lista.len());
    let mut com_comentario = 0;
    for p in &lista {
        // sem trocar \r\n: a árvore precisa devolver o arquivo exato
        let fonte = std::fs::read_to_string(p).unwrap();
        let (r, cst) = analisar_com_cst(&fonte);
        assert_eq!(cst.texto(), fonte, "{} perdeu texto", p.display());
        let normal = gandr_sintaxe::analisar(&fonte);
        assert_eq!(
            r.diagnosticos,
            normal.diagnosticos,
            "{}: diagnósticos diferentes",
            p.display()
        );
        assert_eq!(
            format!("{:?}", r.programa),
            format!("{:?}", normal.programa),
            "{}: AST diferente",
            p.display()
        );
        for no in cst.raiz().descendentes() {
            let s = no.intervalo();
            assert_eq!(no.texto(), &fonte[s.inicio as usize..s.fim as usize]);
            let mut pos = s.inicio;
            for f in no.filhos_e_tokens() {
                assert_eq!(f.intervalo().inicio, pos, "{}: {no:?}", p.display());
                pos = f.intervalo().fim;
                if let ElementoSintaxe::No(n) = f {
                    assert_eq!(n.pai().as_ref(), Some(&no));
                }
            }
            assert_eq!(pos, s.fim);
        }
        if cst.tokens().iter().any(|t| t.tipo().eh_comentario()) {
            com_comentario += 1;
        }
        // programas sem erro de sintaxe têm um nó por instrução do topo
        if normal.diagnosticos.iter().all(|d| !d.eh_erro()) {
            let nos = cst
                .raiz()
                .filhos()
                .into_iter()
                .filter(|n| n.tipo() != TipoSintaxe::Diretiva)
                .count();
            let instrucoes = normal
                .programa
                .instrucoes
                .iter()
                .filter(|i| match &i.tipo {
                    gandr_sintaxe::ast::InstrK::Bloco(_) => false,
                    // as classes aninhadas sobem para o topo da árvore, mas
                    // continuam dentro do nó da classe de fora
                    gandr_sintaxe::ast::InstrK::Classe(c) => c.externa.is_none(),
                    _ => true,
                })
                .count();
            assert!(
                nos >= instrucoes,
                "{}: {nos} nós para {instrucoes} instruções",
                p.display()
            );
        }
    }
    assert!(
        com_comentario > 100,
        "só {com_comentario} arquivos com comentário"
    );
}
