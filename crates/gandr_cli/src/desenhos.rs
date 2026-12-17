//! Desenhos das estruturas fora da máquina: o JSON que o painel Memória do
//! editor web lê e a gravação usada por `gandr desenhar` (um desenho por
//! passo em que a estrutura muda, ou por chamada de `desenhar`).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gandr_diagnosticos::Span;
use gandr_vm::desenho::cena::{self, Cena, Peca};
use gandr_vm::desenho::{self, CorNo, Desenho};
use gandr_vm::{Captura, Controle, ErroExec, Numeracao, Observador, Retrato, Vm};

use crate::json::Json;
use crate::rastreio::localizar;
use crate::{nova_vm, Projeto};

fn numeros(xs: &[usize]) -> Json {
    Json::Lista(xs.iter().map(|&i| Json::from(i)).collect())
}

/// Cor do destaque mais recente de uma peça (o mesmo critério do SVG).
fn destaque(marcas: &[usize]) -> Json {
    marcas
        .last()
        .map(|&i| Json::from(desenho::cor(i)))
        .unwrap_or(Json::Nulo)
}

fn peca_json(p: &Peca) -> Json {
    match p {
        Peca::Caixa {
            x,
            y,
            largura,
            altura,
            texto,
            marcas,
            tipo,
        } => Json::objeto()
            .com("tipo", "caixa")
            .com("papel", tipo.nome())
            .com("x", *x)
            .com("y", *y)
            .com("largura", *largura)
            .com("altura", *altura)
            .com("texto", texto)
            .com("marcas", numeros(marcas))
            .com("destaque", destaque(marcas)),
        Peca::Circulo {
            cx,
            cy,
            r,
            texto,
            marcas,
            cor,
        } => Json::objeto()
            .com("tipo", "circulo")
            .com("cx", *cx)
            .com("cy", *cy)
            .com("r", *r)
            .com("texto", texto)
            .com("marcas", numeros(marcas))
            .com("destaque", destaque(marcas))
            .com(
                "cor",
                match cor {
                    Some(CorNo::Vermelho) => Json::from("vermelho"),
                    Some(CorNo::Preto) => Json::from("preto"),
                    None => Json::Nulo,
                },
            ),
        Peca::Linha {
            pontos,
            seta,
            seta_inicio,
            marcas,
        } => Json::objeto()
            .com("tipo", "linha")
            .com(
                "pontos",
                Json::Lista(
                    pontos
                        .iter()
                        .map(|(x, y)| Json::Lista(vec![Json::from(*x), Json::from(*y)]))
                        .collect(),
                ),
            )
            .com("seta", *seta)
            .com("setaInicio", *seta_inicio)
            .com("marcas", numeros(marcas))
            .com("destaque", destaque(marcas)),
        Peca::Texto {
            x,
            y,
            texto,
            ancora,
            pequeno,
            ativo,
        } => Json::objeto()
            .com("tipo", "texto")
            .com("x", *x)
            .com("y", *y)
            .com("texto", texto)
            .com("ancora", *ancora)
            .com("pequeno", *pequeno)
            .com("ativo", *ativo),
        Peca::Moldura {
            x,
            y,
            largura,
            altura,
            abertura,
        } => Json::objeto()
            .com("tipo", "moldura")
            .com("x", *x)
            .com("y", *y)
            .com("largura", *largura)
            .com("altura", *altura)
            .com("abertura", *abertura),
    }
}

/// A cena (peças já posicionadas em pixels) em JSON.
pub fn cena_json(c: &Cena) -> Json {
    Json::objeto()
        .com("largura", c.largura)
        .com("altura", c.altura)
        .com(
            "pecas",
            Json::Lista(
                c.pecas
                    .iter()
                    .zip(&c.chaves)
                    .map(|(p, k)| {
                        let mut j = peca_json(p);
                        j.inserir("chave", k.as_str());
                        j
                    })
                    .collect(),
            ),
        )
        .com(
            "legenda",
            Json::Lista(
                c.legenda
                    .iter()
                    .map(|(r, cor)| Json::objeto().com("rotulo", r).com("cor", *cor))
                    .collect(),
            ),
        )
}

/// Um desenho em JSON: `{"id", "titulo", "forma", "texto", "cena"}`.
pub fn desenho_json(d: &Desenho) -> Json {
    Json::objeto()
        .com("id", d.id)
        .com("titulo", d.titulo.clone())
        .com("forma", d.forma)
        .com("inferida", d.inferida)
        .com("texto", d.em_texto())
        .com("cena", cena_json(&cena::montar(d)))
}

/// Os desenhos das estruturas marcadas com `@visualizar` de um retrato,
/// ou `None` se não há nenhuma.
pub fn desenhos_json(r: &Retrato) -> Option<Json> {
    let ds = desenho::desenhos_do_retrato(r);
    if ds.is_empty() {
        None
    } else {
        Some(Json::Lista(ds.iter().map(desenho_json).collect()))
    }
}

/// De onde veio um desenho gravado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origem {
    /// A estrutura mudou neste passo.
    Passo,
    /// O programa chamou `desenhar`.
    Chamada,
}

/// Um desenho gravado durante a execução.
#[derive(Debug, Clone)]
pub struct Gravado {
    pub origem: Origem,
    /// Número do passo (a partir de 1) em que foi feito.
    pub passo: usize,
    pub linha: usize,
    /// O trecho que ia executar.
    pub trecho: Span,
    pub desenho: Desenho,
}

/// O resultado de `gravar_desenhos`.
#[derive(Debug, Clone, Default)]
pub struct Desenhos {
    pub gravados: Vec<Gravado>,
    pub saida: String,
    pub erro: Option<ErroExec>,
    /// Passou do máximo de passos (o resto rodou sem desenhar).
    pub truncado: bool,
}

impl Desenhos {
    /// Os desenhos que valem para o comando: as chamadas de `desenhar`, se o
    /// programa fez alguma; senão, os passos em que uma estrutura mudou.
    pub fn escolhidos(&self) -> Vec<&Gravado> {
        let chamadas: Vec<&Gravado> = self
            .gravados
            .iter()
            .filter(|g| g.origem == Origem::Chamada)
            .collect();
        if chamadas.is_empty() {
            self.gravados.iter().collect()
        } else {
            chamadas
        }
    }
}

#[derive(Default)]
struct Estado {
    gravados: Vec<Gravado>,
    numeracao: Numeracao,
    /// O último texto desenhado de cada estrutura (pelo número do objeto).
    ultimo: HashMap<u64, String>,
    passos: usize,
    trecho: Span,
    truncado: bool,
}

impl Estado {
    /// Guarda o desenho das estruturas que mudaram desde a última vez.
    fn conferir(&mut self, r: &Retrato, trecho: Span) {
        let passo = self.passos;
        for d in desenho::desenhos_do_retrato(r) {
            let Some(id) = d.id else { continue };
            let texto = d.em_texto();
            if self.ultimo.get(&id) == Some(&texto) {
                continue;
            }
            self.ultimo.insert(id, texto);
            self.gravados.push(Gravado {
                origem: Origem::Passo,
                passo,
                linha: 0,
                trecho,
                desenho: d,
            });
        }
    }
}

struct Desenhista {
    estado: Rc<RefCell<Estado>>,
    maximo: usize,
}

impl Observador for Desenhista {
    fn passo(&mut self, vm: &Vm, trecho: Span) -> Controle {
        let mut e = self.estado.borrow_mut();
        e.passos += 1;
        e.trecho = trecho;
        if e.passos > self.maximo {
            e.truncado = true;
            return Controle::Continuar;
        }
        let r = vm.retrato(&mut e.numeracao);
        e.conferir(&r, trecho);
        Controle::Continuar
    }

    fn desenho(&mut self, _vm: &Vm, d: &Desenho) {
        let mut e = self.estado.borrow_mut();
        let (passo, trecho) = (e.passos, e.trecho);
        e.gravados.push(Gravado {
            origem: Origem::Chamada,
            passo,
            linha: 0,
            trecho,
            desenho: d.clone(),
        });
    }
}

/// Executa o projeto guardando os desenhos: um a cada passo em que uma
/// estrutura marcada muda e um a cada chamada de `desenhar`.
pub fn gravar_desenhos(
    p: &Projeto,
    entrada: &str,
    maximo_passos: usize,
    limite_instrucoes: Option<u64>,
) -> Desenhos {
    let captura = Captura::com_entrada(entrada);
    let saida = captura.saida.clone();
    let estado = Rc::new(RefCell::new(Estado::default()));
    let mut vm = nova_vm(Box::new(captura));
    vm.limite_passos = limite_instrucoes;
    vm.nomes_globais = p.nomes_globais.clone();
    vm.observador = Some(Box::new(Desenhista {
        estado: estado.clone(),
        maximo: maximo_passos,
    }));
    let r = crate::executar_projeto(&mut vm, p);
    vm.observador = None;
    let mut e = estado.borrow_mut();
    // O efeito da última linha só aparece depois que o programa termina.
    if !e.truncado {
        let retrato = vm.retrato(&mut e.numeracao);
        let trecho = e.trecho;
        e.conferir(&retrato, trecho);
    }
    drop(vm);
    let saida = saida.borrow().clone();
    let mut gravados = std::mem::take(&mut e.gravados);
    for g in &mut gravados {
        g.linha = localizar(p, g.trecho).1;
    }
    Desenhos {
        gravados,
        saida,
        erro: r.err().filter(|e| e.codigo != "E0000"),
        truncado: e.truncado,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn projeto(codigo: &str) -> Projeto {
        crate::compilar_projeto(
            std::path::Path::new("t.gandr"),
            "t.gandr",
            codigo,
            &crate::ler_do_disco,
        )
        .unwrap_or_else(|_| panic!("não compilou"))
    }

    const PILHA: &str = "@visualizar(como: \"pilha\")
classe Pilha {
    itens: inteiro[] = [];
    empilhar(x: inteiro) { isto.itens.adicionar(x); }
}
var p = novo Pilha();
p.empilhar(1);
p.empilhar(2);
p.empilhar(2 + 1);
";

    #[test]
    fn um_desenho_por_mudanca() {
        let p = projeto(PILHA);
        let d = gravar_desenhos(&p, "", 10_000, None);
        assert!(d.erro.is_none());
        let textos: Vec<String> = d
            .escolhidos()
            .iter()
            .map(|g| g.desenho.em_texto())
            .collect();
        // Vazia, com 1, com 2 e com 3 itens; passos repetidos não contam.
        assert_eq!(textos.len(), 4, "{textos:?}");
        assert!(textos[3].contains("← topo"), "{}", textos[3]);
    }

    #[test]
    fn chamadas_de_desenhar_tem_prioridade() {
        let p = projeto(&format!("{PILHA}desenhar(p);\n"));
        let d = gravar_desenhos(&p, "", 10_000, None);
        let e = d.escolhidos();
        assert_eq!(e.len(), 1);
        assert_eq!(e[0].origem, Origem::Chamada);
        assert_eq!(e[0].linha, 10);
    }

    #[test]
    fn json_do_desenho() {
        let p = projeto(&format!("{PILHA}desenhar(p);\n"));
        let d = gravar_desenhos(&p, "", 10_000, None);
        let j = desenho_json(&d.escolhidos()[0].desenho);
        assert_eq!(j.obter("forma").and_then(Json::texto), Some("pilha"));
        let cena = j.obter("cena").unwrap();
        assert!(cena.obter("largura").and_then(Json::numero).unwrap() > 0.0);
        match cena.obter("pecas") {
            Some(Json::Lista(ps)) => assert!(ps
                .iter()
                .any(|p| p.obter("texto").and_then(Json::texto) == Some("3"))),
            _ => panic!("sem peças"),
        }
    }
}
