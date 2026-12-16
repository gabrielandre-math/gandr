//! Cobertura por linha (`gandr testar --cobertura`).
//!
//! As linhas executáveis são as que têm marca no bytecode (`Proto::marcas`: a
//! primeira instrução de cada instrução do programa). As executadas vêm do
//! observador da máquina, chamado no começo de cada instrução do programa.
//! O resultado sai como resumo no terminal e no formato LCOV, com as linhas
//! (`DA`), as funções (`FN`/`FNDA`, contadas pelas chamadas) e os ramos
//! (`BRDA`) de `se`, `enquanto`, `para` e `escolha`. Os ramos saem das
//! contagens das linhas: o ramo "então" de um `se` foi tomado tantas vezes
//! quanto a primeira instrução do bloco executou, e o "senão" é o resto.

use crate::rastreio::localizar;
use crate::Projeto;
use gandr_bytecode::{Op, Proto};
use gandr_diagnosticos::Span;
use gandr_sintaxe::ast::{Bloco, CorpoFuncao, Instr, InstrK, MembroK};
use gandr_vm::{Controle, Observador, Valor, Vm};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

/// Conta quantas vezes cada instrução do programa começou (pela posição do
/// trecho) e quantas vezes cada função foi chamada (pelo endereço do proto).
#[derive(Default)]
pub struct ObservadorCobertura {
    pub contagens: Rc<RefCell<HashMap<u32, u64>>>,
    pub chamadas: Rc<RefCell<HashMap<usize, u64>>>,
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

    fn chamada(&mut self, _vm: &Vm, funcao: &Proto, _argumentos: &[Valor]) {
        *self
            .chamadas
            .borrow_mut()
            .entry(funcao as *const Proto as usize)
            .or_insert(0) += 1;
    }
}

/// Um desvio do programa: os ramos de um `se`, de um laço ou de um `escolha`.
/// `None` num ramo: a contagem não pôde ser deduzida (bloco vazio).
#[derive(Debug, Clone, Default)]
pub struct Desvio {
    /// Quantas vezes o desvio foi avaliado.
    pub avaliado: u64,
    pub ramos: Vec<Option<u64>>,
    /// É um laço `para` (os ramos são as voltas e as entradas)?
    pub laco: bool,
}

/// Cobertura de um arquivo.
#[derive(Debug, Clone, Default)]
pub struct CoberturaArquivo {
    /// Linha (a partir de 1) -> vezes executada.
    pub linhas: BTreeMap<usize, u64>,
    /// (linha, nome) -> vezes chamada.
    pub funcoes: BTreeMap<(usize, String), u64>,
    /// (linha, bloco na linha) -> desvio.
    pub desvios: BTreeMap<(usize, usize), Desvio>,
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
        self.acumular_tudo(p, nomes, contagens, &HashMap::new());
    }

    /// Como `acumular`, com as chamadas de cada função (para `FN`/`FNDA`).
    pub fn acumular_tudo(
        &mut self,
        p: &Projeto,
        nomes: &[String],
        contagens: &HashMap<u32, u64>,
        chamadas: &HashMap<usize, u64>,
    ) {
        self.acumular_linhas(p, nomes, contagens);
        // Funções: cada proto filho nasce numa instrução `Closure` do pai,
        // com o trecho da declaração.
        let mut funcoes = Vec::new();
        for proto in &p.protos {
            funcoes_de(proto, &mut funcoes);
        }
        for (trecho, nome, endereco) in funcoes {
            let (m, linha, _) = localizar(p, trecho);
            if let Some(arq) = nomes.get(m) {
                let n = chamadas.get(&endereco).copied().unwrap_or(0);
                *self
                    .arquivos
                    .entry(arq.clone())
                    .or_default()
                    .funcoes
                    .entry((linha, nome))
                    .or_insert(0) += n;
            }
        }
        // Desvios: da árvore sintática de cada arquivo.
        for (m, modulo) in p.modulos.iter().enumerate() {
            let Some(arq) = nomes.get(m) else { continue };
            let texto = sem_nivel_proprio(&modulo.fonte.texto);
            let r = gandr_sintaxe::analisar_modulo(&texto, 0, modulo.base);
            let mut achados = Vec::new();
            let conta = |pos: u32| contagens.get(&pos).copied().unwrap_or(0);
            desvios_do_bloco(&r.programa.instrucoes, &conta, &mut achados);
            let c = self.arquivos.entry(arq.clone()).or_default();
            let mut por_linha: HashMap<usize, usize> = HashMap::new();
            for (pos, d) in achados {
                let linha = modulo.fonte.posicao(pos.saturating_sub(modulo.base)).linha;
                let bloco = por_linha.entry(linha).or_insert(0);
                let chave = (linha, *bloco);
                *bloco += 1;
                let atual = c.desvios.entry(chave).or_default();
                atual.avaliado += d.avaliado;
                if atual.ramos.len() < d.ramos.len() {
                    atual.ramos.resize(d.ramos.len(), Some(0));
                }
                for (a, b) in atual.ramos.iter_mut().zip(d.ramos) {
                    *a = match (*a, b) {
                        (Some(x), Some(y)) => Some(x + y),
                        _ => None,
                    };
                }
            }
        }
    }

    fn acumular_linhas(&mut self, p: &Projeto, nomes: &[String], contagens: &HashMap<u32, u64>) {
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
            // Nomes únicos no arquivo: um nome repetido ganha a linha.
            let mut vezes: HashMap<&str, usize> = HashMap::new();
            for (_, nome) in c.funcoes.keys() {
                *vezes.entry(nome.as_str()).or_insert(0) += 1;
            }
            let nome_lcov = |linha: usize, nome: &str| {
                if vezes.get(nome).copied().unwrap_or(0) > 1 {
                    format!("{nome}@{linha}")
                } else {
                    nome.to_string()
                }
            };
            for (linha, nome) in c.funcoes.keys() {
                s.push_str(&format!("FN:{linha},{}\n", nome_lcov(*linha, nome)));
            }
            for ((linha, nome), k) in &c.funcoes {
                s.push_str(&format!("FNDA:{k},{}\n", nome_lcov(*linha, nome)));
            }
            s.push_str(&format!(
                "FNF:{}\nFNH:{}\n",
                c.funcoes.len(),
                c.funcoes.values().filter(|&&k| k > 0).count()
            ));
            let (mut achados, mut tomados) = (0, 0);
            for ((linha, bloco), d) in &c.desvios {
                for (i, r) in d.ramos.iter().enumerate() {
                    achados += 1;
                    let t = match r {
                        _ if d.avaliado == 0 => "-".to_string(),
                        Some(k) => {
                            if *k > 0 {
                                tomados += 1;
                            }
                            k.to_string()
                        }
                        None => "-".to_string(),
                    };
                    s.push_str(&format!("BRDA:{linha},{bloco},{i},{t}\n"));
                }
            }
            s.push_str(&format!("BRF:{achados}\nBRH:{tomados}\n"));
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

/// As funções de um proto e dos protos dentro dele: trecho da declaração,
/// nome e endereço do proto (o mesmo que o observador vê nas chamadas).
fn funcoes_de(proto: &Proto, saida: &mut Vec<(Span, String, usize)>) {
    for (i, filho) in proto.protos.iter().enumerate() {
        let declaracao = proto
            .codigo
            .iter()
            .position(|op| matches!(op, Op::Closure(j) if *j as usize == i))
            .and_then(|k| proto.spans.get(k).copied());
        // `Classe.iniciar` é gerado pelo compilador para os campos.
        if let Some(trecho) = declaracao.filter(|_| !filho.nome.contains('.')) {
            saida.push((
                trecho,
                filho.nome.to_string(),
                &**filho as *const Proto as usize,
            ));
        }
        funcoes_de(filho, saida);
    }
}

/// Apaga a linha `#nível nome` de um nível próprio da turma (mesmo tamanho),
/// que o analisador da linguagem não conhece.
pub(crate) fn sem_nivel_proprio(texto: &str) -> String {
    texto
        .split_inclusive('\n')
        .map(|l| {
            let t = l.trim_start();
            if t.starts_with("#nível") || t.starts_with("#nivel") {
                // Espaços no lugar de cada byte: as posições não mudam.
                l.chars()
                    .map(|c| match c {
                        '\n' | '\r' => c.to_string(),
                        _ => " ".repeat(c.len_utf8()),
                    })
                    .collect::<String>()
            } else {
                l.to_string()
            }
        })
        .collect()
}

/// Quantas vezes a primeira instrução do bloco executou.
fn primeira(b: &Bloco, conta: &dyn Fn(u32) -> u64) -> Option<u64> {
    b.instrucoes.first().map(|i| conta(inicio_marcado(i)))
}

/// Onde fica a marca de uma instrução (a das declarações exportadas e dos
/// blocos fica na instrução de dentro).
fn inicio_marcado(i: &Instr) -> u32 {
    match &i.tipo {
        InstrK::Exportar(dentro) => inicio_marcado(dentro),
        InstrK::Bloco(b) => b
            .instrucoes
            .first()
            .map(inicio_marcado)
            .unwrap_or(i.span.inicio),
        _ => i.span.inicio,
    }
}

/// Dois ramos em que um deles pode ser deduzido do total.
fn dois_ramos(total: u64, a: Option<u64>, b: Option<u64>) -> Vec<Option<u64>> {
    match (a, b) {
        (Some(x), Some(y)) => vec![Some(x), Some(y)],
        (Some(x), None) => vec![Some(x), Some(total.saturating_sub(x))],
        (None, Some(y)) => vec![Some(total.saturating_sub(y)), Some(y)],
        (None, None) => vec![None, None],
    }
}

pub(crate) fn desvios_do_bloco(
    instrucoes: &[Instr],
    conta: &dyn Fn(u32) -> u64,
    saida: &mut Vec<(u32, Desvio)>,
) {
    for i in instrucoes {
        desvios_da_instrucao(i, conta, saida);
    }
}

fn desvios_da_instrucao(i: &Instr, conta: &dyn Fn(u32) -> u64, saida: &mut Vec<(u32, Desvio)>) {
    let pos = i.span.inicio;
    match &i.tipo {
        InstrK::Se { entao, senao, .. } => {
            let avaliado = conta(pos);
            let senao_conta = senao.as_ref().and_then(|s| match &s.tipo {
                InstrK::Bloco(b) => primeira(b, conta),
                _ => Some(conta(inicio_marcado(s))),
            });
            let senao_conta = match senao {
                None => None,
                Some(_) => senao_conta,
            };
            let ramos = dois_ramos(avaliado, primeira(entao, conta), senao_conta);
            saida.push((
                pos,
                Desvio {
                    avaliado,
                    ramos,
                    laco: false,
                },
            ));
            desvios_do_bloco(&entao.instrucoes, conta, saida);
            if let Some(s) = senao {
                desvios_da_instrucao(s, conta, saida);
            }
        }
        InstrK::Enquanto { corpo, .. } => {
            // A marca do `enquanto` está no teste: uma vez por avaliação.
            let avaliado = conta(pos);
            let ramos = dois_ramos(avaliado, primeira(corpo, conta), None);
            saida.push((
                pos,
                Desvio {
                    avaliado,
                    ramos,
                    laco: false,
                },
            ));
            desvios_do_bloco(&corpo.instrucoes, conta, saida);
        }
        InstrK::ParaNumerico { corpo, .. } | InstrK::ParaCada { corpo, .. } => {
            // A marca do `para` conta a entrada e cada teste: entradas +
            // voltas + saídas, com uma saída por entrada.
            let marcas = conta(pos);
            let voltas = primeira(corpo, conta);
            // Arredondado para cima: uma entrada sem saída marcada (o laço
            // ainda rodando, ou saindo por `sustar` ou `retorna`) conta.
            let entradas = voltas.map(|v| marcas.saturating_sub(v).div_ceil(2));
            let ramos = match (voltas, entradas) {
                (Some(v), Some(e)) => vec![Some(v), Some(e)],
                _ => vec![None, None],
            };
            let avaliado = match entradas {
                Some(e) => marcas.saturating_sub(e),
                None => marcas,
            };
            saida.push((
                pos,
                Desvio {
                    avaliado,
                    ramos,
                    laco: true,
                },
            ));
            desvios_do_bloco(&corpo.instrucoes, conta, saida);
        }
        InstrK::ParaC {
            inicio,
            cond,
            passo,
            corpo,
            ..
        } => {
            if let Some(c) = cond {
                let avaliado = conta(c.span.inicio);
                let ramos = dois_ramos(avaliado, primeira(corpo, conta), None);
                saida.push((
                    pos,
                    Desvio {
                        avaliado,
                        ramos,
                        laco: false,
                    },
                ));
            }
            for x in [inicio, passo].into_iter().flatten() {
                desvios_da_instrucao(x, conta, saida);
            }
            desvios_do_bloco(&corpo.instrucoes, conta, saida);
        }
        InstrK::Escolha { casos, padrao, .. } => {
            let avaliado = conta(pos);
            let mut ramos: Vec<Option<u64>> =
                casos.iter().map(|c| primeira(&c.corpo, conta)).collect();
            let resto = match padrao {
                Some(b) => primeira(b, conta),
                None => None,
            };
            let conhecidos: Option<u64> = ramos.iter().copied().sum();
            ramos.push(resto.or_else(|| conhecidos.map(|k| avaliado.saturating_sub(k))));
            saida.push((
                pos,
                Desvio {
                    avaliado,
                    ramos,
                    laco: false,
                },
            ));
            for c in casos {
                desvios_do_bloco(&c.corpo.instrucoes, conta, saida);
            }
            if let Some(b) = padrao {
                desvios_do_bloco(&b.instrucoes, conta, saida);
            }
        }
        InstrK::Fazer { corpo, .. } | InstrK::Repita { corpo, .. } => {
            desvios_do_bloco(&corpo.instrucoes, conta, saida);
        }
        InstrK::Bloco(b) | InstrK::Tendo { corpo: b, .. } => {
            desvios_do_bloco(&b.instrucoes, conta, saida);
        }
        InstrK::Tente {
            corpo,
            pegues,
            senao,
            finalmente,
        } => {
            desvios_do_bloco(&corpo.instrucoes, conta, saida);
            for p in pegues {
                desvios_do_bloco(&p.corpo.instrucoes, conta, saida);
            }
            for b in [senao, finalmente].into_iter().flatten() {
                desvios_do_bloco(&b.instrucoes, conta, saida);
            }
        }
        InstrK::Funcao(f) => {
            if let CorpoFuncao::Bloco(b) = &f.corpo {
                desvios_do_bloco(&b.instrucoes, conta, saida);
            }
        }
        InstrK::Classe(c) => {
            for m in &c.membros {
                if let MembroK::Metodo { funcao, .. } = &m.k {
                    if let CorpoFuncao::Bloco(b) = &funcao.corpo {
                        desvios_do_bloco(&b.instrucoes, conta, saida);
                    }
                }
            }
        }
        InstrK::Exportar(dentro) => desvios_da_instrucao(dentro, conta, saida),
        _ => {}
    }
}

/// `87,5%`.
pub fn porcentagem(p: f64) -> String {
    format!("{p:.1}%").replace('.', ",")
}
