//! Resolução de dependências com retrocesso.
//!
//! Cada pacote entra com uma versão só no projeto inteiro. A resolução
//! escolhe, nome por nome (em ordem alfabética, para ser repetível), a versão
//! mais nova que atende a todos os pedidos já conhecidos; as dependências
//! dela viram pedidos novos. Se algum pedido não puder ser atendido, volta e
//! tenta a versão anterior. Sem saída, o erro diz quem pediu o quê.

use std::collections::{BTreeMap, HashMap};
use std::fmt;

use crate::versao::{Requisito, Versao};

/// "pedido pelo projeto" ou "pedido por cores 1.0.0".
fn pedido_por(quem: &str) -> String {
    match quem.strip_prefix("o ") {
        Some(resto) => format!("pedido pelo {resto}"),
        None => format!("pedido por {quem}"),
    }
}

/// Uma versão que pode ser escolhida, com as dependências dela.
#[derive(Debug, Clone, PartialEq)]
pub struct Candidato {
    pub versao: Versao,
    pub dependencias: Vec<(String, Requisito)>,
    /// Versões retiradas só entram se a trava já as usa.
    pub retirada: bool,
}

/// Quem fornece as versões de cada nome (o registro, ou uma dependência de
/// caminho ou do Git, que tem uma versão só).
pub trait Fonte {
    /// As versões de `nome`. `Ok(vec![])` se o pacote não existe.
    fn versoes(&mut self, nome: &str) -> Result<Vec<Candidato>, String>;
}

/// Um pedido de versão: `quem` pede `requisito` para `nome`.
#[derive(Debug, Clone, PartialEq)]
pub struct Pedido {
    pub nome: String,
    pub requisito: Requisito,
    pub quem: String,
}

/// Por que a resolução falhou.
#[derive(Debug, Clone, PartialEq)]
pub enum Falha {
    /// Nenhuma versão atende a todos os pedidos de um nome.
    Conflito {
        nome: String,
        pedidos: Vec<Pedido>,
        disponiveis: Vec<Versao>,
    },
    /// O pacote não existe no registro.
    NaoExiste { nome: String, quem: String },
    /// Erro ao ler o registro.
    Fonte(String),
    /// Combinações demais (dependências muito enroscadas).
    Longa,
}

impl fmt::Display for Falha {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Falha::Conflito {
                nome,
                pedidos,
                disponiveis,
            } => {
                writeln!(
                    f,
                    "não há versão de `{nome}` que atenda a todos os pedidos ao mesmo tempo:"
                )?;
                for p in pedidos {
                    writeln!(f, "  {} pede {nome} {}", p.quem, p.requisito)?;
                }
                if disponiveis.is_empty() {
                    write!(f, "o registro não tem nenhuma versão de `{nome}`")
                } else {
                    let v: Vec<String> = disponiveis.iter().map(Versao::to_string).collect();
                    write!(f, "versões que existem: {}", v.join(", "))
                }
            }
            Falha::NaoExiste { nome, quem } => write!(
                f,
                "o pacote `{nome}` ({}) não existe no registro; confira o nome com `gandr pacote buscar`",
                pedido_por(quem)
            ),
            Falha::Fonte(m) => f.write_str(m),
            Falha::Longa => f.write_str(
                "a resolução tentou combinações demais; fixe a versão de alguma dependência no pacote.toml",
            ),
        }
    }
}

/// O resultado: cada nome com a versão escolhida, em ordem de nome.
pub type Solucao = BTreeMap<String, Candidato>;

const LIMITE_PASSOS: usize = 100_000;

struct Resolvedor<'a> {
    fonte: &'a mut dyn Fonte,
    cache: HashMap<String, Vec<Candidato>>,
    preferidas: &'a HashMap<String, Versao>,
    escolhidos: Solucao,
    pedidos: BTreeMap<String, Vec<Pedido>>,
    passos: usize,
}

impl Resolvedor<'_> {
    fn versoes(&mut self, nome: &str) -> Result<Vec<Candidato>, Falha> {
        if let Some(v) = self.cache.get(nome) {
            return Ok(v.clone());
        }
        let mut v = self.fonte.versoes(nome).map_err(Falha::Fonte)?;
        v.sort_by(|a, b| b.versao.cmp(&a.versao));
        self.cache.insert(nome.to_string(), v.clone());
        Ok(v)
    }

    fn resolver(&mut self) -> Result<(), Falha> {
        self.passos += 1;
        if self.passos > LIMITE_PASSOS {
            return Err(Falha::Longa);
        }
        let Some(nome) = self
            .pedidos
            .keys()
            .find(|n| !self.escolhidos.contains_key(*n))
            .cloned()
        else {
            return Ok(());
        };
        let todas = self.versoes(&nome)?;
        let pedidos = self.pedidos[&nome].clone();
        if todas.is_empty() {
            return Err(Falha::NaoExiste {
                nome,
                quem: pedidos[0].quem.clone(),
            });
        }
        let preferida = self.preferidas.get(&nome);
        let mut compativeis: Vec<Candidato> = todas
            .iter()
            .filter(|c| pedidos.iter().all(|p| p.requisito.aceita(&c.versao)))
            .filter(|c| !c.retirada || Some(&c.versao) == preferida)
            .cloned()
            .collect();
        if let Some(i) = compativeis
            .iter()
            .position(|c| Some(&c.versao) == preferida)
        {
            let c = compativeis.remove(i);
            compativeis.insert(0, c);
        }
        let mut primeira_falha = None;
        if compativeis.is_empty() {
            return Err(Falha::Conflito {
                nome,
                pedidos,
                disponiveis: todas.iter().rev().map(|c| c.versao.clone()).collect(),
            });
        }
        for c in compativeis {
            let quem = format!("{nome} {}", c.versao);
            let mut acrescentados: Vec<String> = Vec::new();
            let mut falha = None;
            for (dn, req) in &c.dependencias {
                let p = Pedido {
                    nome: dn.clone(),
                    requisito: req.clone(),
                    quem: quem.clone(),
                };
                self.pedidos.entry(dn.clone()).or_default().push(p);
                acrescentados.push(dn.clone());
                if let Some(e) = self.escolhidos.get(dn) {
                    if !req.aceita(&e.versao) {
                        let disponiveis = self
                            .cache
                            .get(dn)
                            .map(|v| v.iter().rev().map(|c| c.versao.clone()).collect())
                            .unwrap_or_default();
                        falha = Some(Falha::Conflito {
                            nome: dn.clone(),
                            pedidos: self.pedidos[dn].clone(),
                            disponiveis,
                        });
                        break;
                    }
                }
            }
            if falha.is_none() {
                self.escolhidos.insert(nome.clone(), c.clone());
                match self.resolver() {
                    Ok(()) => return Ok(()),
                    Err(e @ (Falha::Fonte(_) | Falha::Longa | Falha::NaoExiste { .. })) => {
                        return Err(e)
                    }
                    Err(e) => falha = Some(e),
                }
                self.escolhidos.remove(&nome);
            }
            for dn in acrescentados.iter().rev() {
                if let Some(v) = self.pedidos.get_mut(dn) {
                    v.pop();
                    if v.is_empty() {
                        self.pedidos.remove(dn);
                    }
                }
            }
            if primeira_falha.is_none() {
                primeira_falha = falha;
            }
        }
        Err(primeira_falha.expect("houve ao menos um candidato"))
    }
}

/// Resolve os pedidos iniciais. `preferidas` são as versões da trava (são
/// tentadas primeiro, para a trava só mudar quando precisa).
pub fn resolver(
    iniciais: Vec<Pedido>,
    fonte: &mut dyn Fonte,
    preferidas: &HashMap<String, Versao>,
) -> Result<Solucao, Falha> {
    let mut r = Resolvedor {
        fonte,
        cache: HashMap::new(),
        preferidas,
        escolhidos: BTreeMap::new(),
        pedidos: BTreeMap::new(),
        passos: 0,
    };
    for p in iniciais {
        r.pedidos.entry(p.nome.clone()).or_default().push(p);
    }
    r.resolver()?;
    Ok(r.escolhidos)
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Registro de mentira: nome -> [(versão, [(dep, req)])].
    type Versoes = Vec<(&'static str, Vec<(&'static str, &'static str)>)>;
    struct Falso(HashMap<&'static str, Versoes>);

    impl Fonte for Falso {
        fn versoes(&mut self, nome: &str) -> Result<Vec<Candidato>, String> {
            Ok(self
                .0
                .get(nome)
                .map(|v| {
                    v.iter()
                        .map(|(ver, deps)| Candidato {
                            versao: Versao::ler(ver.trim_end_matches('!')).unwrap(),
                            dependencias: deps
                                .iter()
                                .map(|(n, r)| (n.to_string(), Requisito::ler(r).unwrap()))
                                .collect(),
                            retirada: ver.ends_with('!'),
                        })
                        .collect()
                })
                .unwrap_or_default())
        }
    }

    fn pedido(nome: &str, req: &str) -> Pedido {
        Pedido {
            nome: nome.into(),
            requisito: Requisito::ler(req).unwrap(),
            quem: "o projeto".into(),
        }
    }

    fn registro() -> Falso {
        let mut m = HashMap::new();
        m.insert(
            "cores",
            vec![
                ("1.0.0", vec![("texto", "^1.0")]),
                ("1.1.0", vec![("texto", "^1.1")]),
                ("2.0.0", vec![("texto", "^2.0")]),
            ],
        );
        m.insert(
            "texto",
            vec![("1.0.0", vec![]), ("1.1.0", vec![]), ("2.0.0", vec![])],
        );
        m.insert("graf", vec![("1.0.0", vec![("texto", "~1.0")])]);
        m.insert("velho", vec![("1.0.0", vec![]), ("1.1.0!", vec![])]);
        Falso(m)
    }

    fn versoes(s: &Solucao) -> Vec<String> {
        s.iter().map(|(n, c)| format!("{n} {}", c.versao)).collect()
    }

    #[test]
    fn escolhe_as_mais_novas_compativeis() {
        let s = resolver(
            vec![pedido("cores", "^1.0")],
            &mut registro(),
            &HashMap::new(),
        )
        .unwrap();
        assert_eq!(versoes(&s), ["cores 1.1.0", "texto 1.1.0"]);
    }

    #[test]
    fn volta_atras_quando_ha_conflito() {
        // graf quer texto ~1.0 (só 1.0.x); cores 1.1 quer texto ^1.1: volta para cores 1.0
        let s = resolver(
            vec![pedido("cores", "^1.0"), pedido("graf", "*")],
            &mut registro(),
            &HashMap::new(),
        )
        .unwrap();
        assert_eq!(versoes(&s), ["cores 1.0.0", "graf 1.0.0", "texto 1.0.0"]);
    }

    #[test]
    fn conflito_diz_quem_pediu_o_que() {
        let e = resolver(
            vec![pedido("cores", "^2.0"), pedido("graf", "*")],
            &mut registro(),
            &HashMap::new(),
        )
        .unwrap_err();
        let texto = e.to_string();
        assert!(texto.contains("não há versão de `texto`"), "{texto}");
        assert!(texto.contains("cores 2.0.0 pede texto ^2.0"), "{texto}");
        assert!(texto.contains("graf 1.0.0 pede texto ~1.0"), "{texto}");
        assert!(
            texto.contains("versões que existem: 1.0.0, 1.1.0, 2.0.0"),
            "{texto}"
        );
        let e = resolver(
            vec![pedido("cores", "^3")],
            &mut registro(),
            &HashMap::new(),
        )
        .unwrap_err();
        assert!(e.to_string().contains("o projeto pede cores ^3"));
        let e = resolver(vec![pedido("nada", "^1")], &mut registro(), &HashMap::new()).unwrap_err();
        assert!(matches!(e, Falha::NaoExiste { .. }));
    }

    #[test]
    fn prefere_a_versao_da_trava_e_pula_retiradas() {
        let mut pref = HashMap::new();
        pref.insert("texto".to_string(), Versao::ler("1.0.0").unwrap());
        let s = resolver(vec![pedido("texto", "^1.0")], &mut registro(), &pref).unwrap();
        assert_eq!(versoes(&s), ["texto 1.0.0"]);
        let s = resolver(vec![pedido("velho", "*")], &mut registro(), &HashMap::new()).unwrap();
        assert_eq!(versoes(&s), ["velho 1.0.0"]);
    }
}
