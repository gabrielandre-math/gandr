//! Cobertura por linha (`gandr testar --cobertura`).
//!
//! As linhas executáveis são as que têm marca no bytecode (`Proto::marcas`: a
//! primeira instrução de cada instrução do programa). As executadas vêm do
//! observador da máquina, chamado no começo de cada instrução do programa.
//! O resultado sai como resumo no terminal e no formato LCOV.

use crate::rastreio::localizar;
use crate::Projeto;
use gandr_bytecode::Proto;
use gandr_diagnosticos::Span;
use gandr_vm::{Controle, Observador, Vm};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

/// Conta quantas vezes cada instrução do programa começou (pela posição do trecho).
pub struct ObservadorCobertura {
    pub contagens: Rc<RefCell<HashMap<u32, u64>>>,
}

impl Observador for ObservadorCobertura {
    fn passo(&mut self, _vm: &Vm, trecho: Span) -> Controle {
        *self
            .contagens
            .borrow_mut()
            .entry(trecho.inicio)
            .or_insert(0) += 1;
        Controle::Continuar
    }
}

/// Linhas de um arquivo: linha (a partir de 1) -> vezes executada.
#[derive(Debug, Clone, Default)]
pub struct CoberturaArquivo {
    pub linhas: BTreeMap<usize, u64>,
}

impl CoberturaArquivo {
    pub fn executaveis(&self) -> usize {
        self.linhas.len()
    }

    pub fn executadas(&self) -> usize {
        self.linhas.values().filter(|&&n| n > 0).count()
    }

    /// Porcentagem de linhas executadas (100 se não há linha executável).
    pub fn porcentagem(&self) -> f64 {
        if self.linhas.is_empty() {
            100.0
        } else {
            self.executadas() as f64 * 100.0 / self.executaveis() as f64
        }
    }
}

/// Cobertura acumulada de vários arquivos de teste, pelo caminho absoluto do arquivo.
#[derive(Debug, Clone, Default)]
pub struct Cobertura {
    pub arquivos: BTreeMap<String, CoberturaArquivo>,
}

fn marcas(proto: &Proto, saida: &mut Vec<Span>) {
    saida.extend(proto.marcas.iter().flatten().copied());
    for p in &proto.protos {
        marcas(p, saida);
    }
}

impl Cobertura {
    /// Junta a execução de um projeto: `nomes` dá o caminho absoluto de cada módulo.
    pub fn acumular(&mut self, p: &Projeto, nomes: &[String], contagens: &HashMap<u32, u64>) {
        let mut trechos = Vec::new();
        for proto in &p.protos {
            marcas(proto, &mut trechos);
        }
        for s in trechos {
            let (m, linha, _) = localizar(p, s);
            if let Some(nome) = nomes.get(m) {
                self.arquivos
                    .entry(nome.clone())
                    .or_default()
                    .linhas
                    .entry(linha)
                    .or_insert(0);
            }
        }
        for (&pos, &n) in contagens {
            let (m, linha, _) = localizar(
                p,
                Span {
                    inicio: pos,
                    fim: pos,
                },
            );
            if let Some(nome) = nomes.get(m) {
                *self
                    .arquivos
                    .entry(nome.clone())
                    .or_default()
                    .linhas
                    .entry(linha)
                    .or_insert(0) += n;
            }
        }
    }

    /// Os arquivos do relatório: os que não são de teste (ou todos, se só houver testes).
    pub fn relatados(&self) -> Vec<(&String, &CoberturaArquivo)> {
        let fora: Vec<_> = self
            .arquivos
            .iter()
            .filter(|(n, _)| !n.ends_with(".teste.gandr"))
            .collect();
        if fora.is_empty() {
            self.arquivos.iter().collect()
        } else {
            fora
        }
    }

    /// Total de linhas (executadas, executáveis).
    pub fn total(&self) -> (usize, usize) {
        self.relatados().iter().fold((0, 0), |(a, b), (_, c)| {
            (a + c.executadas(), b + c.executaveis())
        })
    }

    /// Resumo para o terminal, com a porcentagem de cada arquivo.
    pub fn resumo(&self, visivel: &dyn Fn(&str) -> String) -> String {
        let linhas: Vec<(String, String, String)> = self
            .relatados()
            .iter()
            .map(|(n, c)| {
                (
                    visivel(n),
                    format!("{}/{}", c.executadas(), c.executaveis()),
                    porcentagem(c.porcentagem()),
                )
            })
            .collect();
        let (a, b) = self.total();
        let total_pct = if b == 0 {
            100.0
        } else {
            a as f64 * 100.0 / b as f64
        };
        let largura = linhas
            .iter()
            .map(|l| l.0.chars().count())
            .max()
            .unwrap_or(0)
            .max(5);
        let mut s = String::from("Cobertura por linha:\n");
        for (n, frac, pct) in &linhas {
            s.push_str(&format!(
                "  {n}{}  {frac:>9}  {pct:>6}\n",
                " ".repeat(largura - n.chars().count())
            ));
        }
        let frac = format!("{a}/{b}");
        s.push_str(&format!(
            "  total{}  {frac:>9}  {:>6}\n",
            " ".repeat(largura - 5),
            porcentagem(total_pct)
        ));
        s
    }

    /// Relatório no formato LCOV (`cobertura.lcov`).
    pub fn lcov(&self, visivel: &dyn Fn(&str) -> String) -> String {
        let mut s = String::new();
        for (n, c) in self.relatados() {
            s.push_str("TN:\n");
            s.push_str(&format!("SF:{}\n", visivel(n)));
            for (l, k) in &c.linhas {
                s.push_str(&format!("DA:{l},{k}\n"));
            }
            s.push_str(&format!(
                "LF:{}\nLH:{}\nend_of_record\n",
                c.executaveis(),
                c.executadas()
            ));
        }
        s
    }
}

/// `87,5%`.
pub fn porcentagem(p: f64) -> String {
    format!("{p:.1}%").replace('.', ",")
}
