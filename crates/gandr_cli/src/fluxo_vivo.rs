//! Fluxograma vivo: o fluxograma da função que está rodando, com quantas
//! vezes cada caixa e cada seta foram percorridas até um passo da gravação.
//!
//! A forma vem de [`gandr_diagramas::fluxograma_vivo`]; as contagens, das
//! marcas da gravação ([`crate::viagem`]) com as mesmas regras da cobertura
//! (`gandr cobertura`), para que os dois números nunca discordem.

use std::collections::HashMap;
use std::rc::Rc;

use gandr_diagramas::fluxo::{self, Conta, Grafo};
use gandr_sintaxe::ast::{CorpoFuncao, InstrK, Programa};

use crate::cobertura::{desvios_do_bloco, sem_nivel_proprio, Desvio};
use crate::viagem::Marco;
use crate::{modulo_de, Modulo, Projeto};

/// O fluxograma de uma função de um módulo e as contagens até um passo.
pub struct FluxoVivo {
    /// `"<módulo>:<função>"`, ou `"<módulo>:"` para o programa principal.
    pub chave: String,
    /// O nome do arquivo e da função, para o título do painel.
    pub titulo: String,
    /// O desenho, com um lugar vazio para cada contagem.
    pub svg: String,
    pub grafo: Grafo,
    /// Onde começa o módulo, para saber se uma posição é dele.
    base: u32,
    funcao: Option<String>,
    programa: Rc<Programa>,
    /// Em que nó começa cada instrução.
    /// Os nós de cada posição marcada (um laço `para` tem três: o começo, o
    /// teste e o passo).
    nos_da_posicao: HashMap<u32, Vec<usize>>,
    /// As contagens de quando este desenho é contado sozinho ([`FluxoVivo::contar`]).
    contador: Contador,
}

/// Quantas vezes cada posição marcada apareceu até um passo da gravação.
/// Um só contador serve a todos os desenhos de uma gravação
/// ([`FluxoVivo::contar_com`]): as marcas são as mesmas, cada desenho só
/// olha as suas.
#[derive(Default)]
pub struct Contador {
    /// Quantas vezes cada marca apareceu em `marcos[..ate]`.
    contagens: HashMap<u32, u64>,
    /// Quantas dessas marcas foram seguidas de outra no mesmo lugar: num
    /// laço `para`, é a entrada (logo depois vem o primeiro teste). Conta as
    /// entradas certas mesmo quando o laço sai por `retorna` ou `sustar`.
    repetidas: HashMap<u32, u64>,
    ate: usize,
}

/// As contagens de um passo.
#[derive(Debug, Clone, PartialEq)]
pub struct Contagem {
    /// Uma por nó; `None` nos nós sem instrução (início e fim).
    pub nos: Vec<Option<u64>>,
    /// Uma por seta; `None` quando a contagem não é conhecida.
    pub arestas: Vec<Option<u64>>,
    /// O nó da instrução que vai rodar neste passo.
    pub atual: Option<usize>,
}

/// O módulo com as mesmas regras de nível da cobertura.
fn analisar(modulo: &Modulo) -> Programa {
    let texto = sem_nivel_proprio(&modulo.fonte.texto);
    gandr_sintaxe::analisar_modulo(&texto, 0, modulo.base).programa
}

/// Os fluxogramas já montados de uma gravação, um por função: andar de uma
/// função para outra não analisa o módulo de novo, e cada desenho continua
/// as próprias contagens de onde parou.
#[derive(Default)]
pub struct Fluxos {
    programas: HashMap<u32, Rc<Programa>>,
    prontos: HashMap<String, FluxoVivo>,
}

impl Fluxos {
    /// O fluxograma que [`FluxoVivo::montar`] daria para `pos` e `fixo`.
    pub fn de(
        &mut self,
        p: &Projeto,
        pos: u32,
        fixo: Option<&str>,
    ) -> Result<&mut FluxoVivo, String> {
        let (modulo, escolhida) = alvo(p, pos, fixo)?;
        let programa = self
            .programas
            .entry(modulo.base)
            .or_insert_with(|| Rc::new(analisar(modulo)))
            .clone();
        let funcao = match escolhida {
            Some(f) => f,
            None => fluxo::funcao_em(&programa, pos),
        };
        let chave = format!(
            "{}:{}",
            modulo.fonte.nome,
            funcao.clone().unwrap_or_default()
        );
        if !self.prontos.contains_key(&chave) {
            let f = FluxoVivo::da_funcao(modulo, programa, funcao)?;
            self.prontos.insert(chave.clone(), f);
        }
        Ok(self.prontos.get_mut(&chave).expect("acabou de entrar"))
    }

    /// A chave do desenho da função que contém `pos` (`"<arquivo>:<função>"`),
    /// sem montar o desenho.
    pub fn chave_de(&mut self, p: &Projeto, pos: u32) -> Option<String> {
        let modulo = modulo_de(&p.modulos, pos)?;
        let programa = self
            .programas
            .entry(modulo.base)
            .or_insert_with(|| Rc::new(analisar(modulo)));
        let funcao = fluxo::funcao_em(programa, pos);
        Some(format!(
            "{}:{}",
            modulo.fonte.nome,
            funcao.unwrap_or_default()
        ))
    }

    /// As chaves das funções por onde a gravação passa, na ordem em que a
    /// execução entra em cada uma (o programa principal costuma vir antes).
    pub fn ordem(&mut self, p: &Projeto, marcos: &[Marco]) -> Vec<String> {
        let mut vistas: std::collections::HashSet<u32> = std::collections::HashSet::new();
        let mut chaves: Vec<String> = Vec::new();
        for m in marcos {
            let q = m.trecho.inicio;
            if !vistas.insert(q) {
                continue;
            }
            if let Some(c) = self.chave_de(p, q) {
                if !chaves.contains(&c) {
                    chaves.push(c);
                }
            }
        }
        chaves
    }
}

/// O módulo e a função do desenho: os de `fixo` (`"<arquivo>:<função>"`) ou,
/// sem ele, o módulo da posição e a função a descobrir (`None`).
#[allow(clippy::type_complexity)]
fn alvo<'p>(
    p: &'p Projeto,
    pos: u32,
    fixo: Option<&str>,
) -> Result<(&'p Modulo, Option<Option<String>>), String> {
    match fixo.filter(|f| !f.is_empty()) {
        Some(chave) => {
            let (arquivo, funcao) = chave.rsplit_once(':').unwrap_or((chave, ""));
            let modulo = p
                .modulos
                .iter()
                .find(|m| m.fonte.nome == arquivo)
                .ok_or_else(|| format!("o arquivo {arquivo} não está no programa"))?;
            Ok((
                modulo,
                Some(Some(funcao.to_string()).filter(|f| !f.is_empty())),
            ))
        }
        None => Ok((
            modulo_de(&p.modulos, pos).ok_or("posição fora do programa")?,
            None,
        )),
    }
}

impl Contador {
    /// Leva as contagens a `marcos[..ate]`, andando só a diferença desde o
    /// último pedido (a linha do tempo costuma andar de passo em passo).
    fn ir_ate(&mut self, marcos: &[Marco], ate: usize) {
        let ate = ate.min(marcos.len());
        let repetida = |j: usize| {
            marcos
                .get(j + 1)
                .is_some_and(|m| m.trecho.inicio == marcos[j].trecho.inicio)
        };
        let (faixa, sinal): (std::ops::Range<usize>, i64) = if ate >= self.ate {
            (self.ate..ate, 1)
        } else if ate < self.ate / 2 {
            self.contagens.clear();
            self.repetidas.clear();
            (0..ate, 1)
        } else {
            (ate..self.ate, -1)
        };
        for j in faixa {
            let q = marcos[j].trecho.inicio;
            let somar = |m: &mut HashMap<u32, u64>| {
                let c = m.entry(q).or_insert(0);
                *c = c.saturating_add_signed(sinal);
            };
            somar(&mut self.contagens);
            if repetida(j) {
                somar(&mut self.repetidas);
            }
        }
        self.ate = ate;
    }
}

impl FluxoVivo {
    /// O fluxograma da função que contém a posição `pos`, ou o de `fixo`, uma
    /// chave como `"<arquivo>:<função>"` (função vazia: o programa principal
    /// do arquivo), que não muda quando a execução vai para outro lugar.
    pub fn montar(p: &Projeto, pos: u32, fixo: Option<&str>) -> Result<FluxoVivo, String> {
        let (modulo, escolhida) = alvo(p, pos, fixo)?;
        let programa = Rc::new(analisar(modulo));
        let funcao = match escolhida {
            Some(f) => f,
            None => fluxo::funcao_em(&programa, pos),
        };
        FluxoVivo::da_funcao(modulo, programa, funcao)
    }

    fn da_funcao(
        modulo: &Modulo,
        programa: Rc<Programa>,
        funcao: Option<String>,
    ) -> Result<FluxoVivo, String> {
        let (grafo, svg) = gandr_diagramas::fluxograma_vivo(&programa, funcao.as_deref())?;
        let mut nos_da_posicao: HashMap<u32, Vec<usize>> = HashMap::new();
        for (i, no) in grafo.nos.iter().enumerate() {
            for &q in &no.posicoes {
                nos_da_posicao.entry(q).or_default().push(i);
            }
            let q = match no.conta {
                Conta::Marca(q) | Conta::Desvio(q) | Conta::Ramo(q, _) => Some(q),
                Conta::Nenhuma => None,
            };
            if let Some(q) = q {
                let lista = nos_da_posicao.entry(q).or_default();
                if !lista.contains(&i) {
                    lista.push(i);
                }
            }
        }
        let nome = modulo.fonte.nome.clone();
        let titulo = match &funcao {
            Some(f) => format!("{f} em {nome}"),
            None => nome.clone(),
        };
        Ok(FluxoVivo {
            chave: format!("{nome}:{}", funcao.clone().unwrap_or_default()),
            titulo,
            svg,
            grafo,
            base: modulo.base,
            funcao,
            programa,
            nos_da_posicao,
            contador: Contador::default(),
        })
    }

    /// Este fluxograma é o que `montar(p, pos, fixo)` faria agora? Evita
    /// analisar o módulo de novo a cada passo da linha do tempo.
    pub fn serve(&self, p: &Projeto, pos: u32, fixo: Option<&str>) -> bool {
        let Ok((modulo, escolhida)) = alvo(p, pos, fixo) else {
            return false;
        };
        if modulo.base != self.base {
            return false;
        }
        let funcao = match escolhida {
            Some(f) => f,
            None => fluxo::funcao_em(&self.programa, pos),
        };
        funcao == self.funcao
    }

    /// O nó da instrução que contém a posição `pos` desta função (a chamada
    /// que ainda não voltou, num quadro de baixo da pilha).
    pub fn no_em(&self, pos: u32) -> Option<usize> {
        self.nos_da_posicao
            .iter()
            .filter(|(&q, _)| q <= pos)
            .max_by_key(|(&q, _)| q)
            .and_then(|(_, nos)| nos.first().copied())
    }

    /// É o desenho do programa principal (não de uma função)?
    pub fn principal(&self) -> bool {
        self.funcao.is_none()
    }

    /// O nó `Fim`.
    pub fn fim(&self) -> Option<usize> {
        self.grafo.nos.iter().position(|n| {
            n.forma == fluxo::Forma::Terminal && n.linhas.first().is_some_and(|l| l == "Fim")
        })
    }

    /// As contagens até o passo `k`, inclusive (a instrução que vai rodar
    /// em `k` já chegou à sua caixa).
    pub fn contar(&mut self, marcos: &[Marco], k: usize) -> Contagem {
        let mut c = std::mem::take(&mut self.contador);
        let r = self.contar_com(&mut c, marcos, k);
        self.contador = c;
        r
    }

    /// Como [`FluxoVivo::contar`], com um contador dividido entre os
    /// desenhos da mesma gravação (andar no tempo conta cada passo uma vez,
    /// e não uma vez por desenho).
    pub fn contar_com(&self, cont: &mut Contador, marcos: &[Marco], k: usize) -> Contagem {
        // Quando a posição do passo tem mais de um nó (o começo, o teste e o
        // passo de um `para`), acende o nó que este passo fez contar.
        let candidatos = marcos
            .get(k)
            .and_then(|m| self.nos_da_posicao.get(&m.trecho.inicio))
            .cloned()
            .unwrap_or_default();
        let antes = if candidatos.len() > 1 {
            cont.ir_ate(marcos, k);
            Some(self.valores_dos_nos(cont, &self.desvios(cont)))
        } else {
            None
        };
        cont.ir_ate(marcos, k.saturating_add(1));
        let desvios = self.desvios(cont);
        let nos = self.valores_dos_nos(cont, &desvios);
        let mut saidas = vec![0usize; self.grafo.nos.len()];
        for a in &self.grafo.arestas {
            saidas[a.de] += 1;
        }
        let arestas = self
            .grafo
            .arestas
            .iter()
            .map(|a| match a.ramo {
                Some((q, n)) => desvios
                    .get(&q)
                    .and_then(|d| d.ramos.get(n).copied().flatten()),
                None if saidas[a.de] == 1 => nos[a.de],
                None => None,
            })
            .collect();
        let atual = match &antes {
            Some(antes) => candidatos
                .iter()
                .copied()
                .find(|&i| nos[i].unwrap_or(0) > antes[i].unwrap_or(0))
                .or_else(|| {
                    candidatos
                        .iter()
                        .copied()
                        .find(|&i| nos[i].unwrap_or(0) > 0)
                })
                .or(candidatos.first().copied()),
            None => candidatos.first().copied(),
        };
        Contagem {
            nos,
            arestas,
            atual,
        }
    }

    fn desvios(&self, cont: &Contador) -> HashMap<u32, Desvio> {
        let contagens = &cont.contagens;
        let conta = |q: u32| contagens.get(&q).copied().unwrap_or(0);
        let mut achados: Vec<(u32, Desvio)> = Vec::new();
        // só o corpo desenhado: andar o módulo inteiro a cada passo pesa
        // nos arquivos grandes
        match &self.funcao {
            None => {
                for i in &self.programa.instrucoes {
                    let declaracao = match &i.tipo {
                        InstrK::Funcao(_) | InstrK::Classe(_) => true,
                        InstrK::Exportar(d) => {
                            matches!(d.tipo, InstrK::Funcao(_) | InstrK::Classe(_))
                        }
                        _ => false,
                    };
                    if !declaracao {
                        desvios_do_bloco(std::slice::from_ref(i), &conta, &mut achados);
                    }
                }
            }
            Some(nome) => {
                if let Some((_, f)) = fluxo::achar_funcao(&self.programa, nome) {
                    if let CorpoFuncao::Bloco(b) = &f.corpo {
                        desvios_do_bloco(&b.instrucoes, &conta, &mut achados);
                    }
                }
            }
        }
        // nos laços `para`, as entradas contadas pela sequência dos passos
        for (q, d) in &mut achados {
            if let (true, Some(Some(_))) = (d.laco, d.ramos.first()) {
                let e = cont.repetidas.get(q).copied().unwrap_or(0);
                d.ramos[1] = Some(e);
                d.avaliado = conta(*q).saturating_sub(e);
            }
        }
        achados.into_iter().collect()
    }

    /// As contagens dos nós com as marcas somadas até agora (`ir_ate`).
    fn valores_dos_nos(&self, cont: &Contador, desvios: &HashMap<u32, Desvio>) -> Vec<Option<u64>> {
        let conta = |q: u32| cont.contagens.get(&q).copied().unwrap_or(0);
        self.grafo
            .nos
            .iter()
            .map(|no| match no.conta {
                Conta::Nenhuma => None,
                Conta::Marca(q) => Some(conta(q)),
                Conta::Desvio(q) => Some(desvios.get(&q).map_or(conta(q), |d| d.avaliado)),
                Conta::Ramo(q, n) => desvios
                    .get(&q)
                    .and_then(|d| d.ramos.get(n).copied().flatten()),
            })
            .collect()
    }
}

#[cfg(test)]
mod testes {
    use std::path::Path;

    use super::*;
    use crate::viagem::{self, OpcoesViagem};

    fn gravar(texto: &str) -> viagem::Viagem<Box<Projeto>> {
        let ler = |_: &Path| None;
        let p = match crate::compilar_projeto(Path::new("p.gandr"), "p.gandr", texto, &ler) {
            Ok(p) => p,
            Err((_, d)) => panic!("{d:?}"),
        };
        viagem::gravar(Box::new(p), "", &OpcoesViagem::default())
    }

    /// A contagem do nó cuja primeira linha começa com `texto`.
    fn no(f: &FluxoVivo, c: &Contagem, texto: &str) -> Option<u64> {
        let i = f
            .grafo
            .nos
            .iter()
            .position(|n| n.linhas.first().is_some_and(|l| l.starts_with(texto)))
            .unwrap_or_else(|| panic!("sem nó '{texto}': {:?}", f.grafo.nos));
        c.nos[i]
    }

    /// A contagem da seta de `de` com o rótulo dado.
    fn seta(f: &FluxoVivo, c: &Contagem, de: &str, rotulo: &str) -> Option<u64> {
        let i = f
            .grafo
            .nos
            .iter()
            .position(|n| n.linhas.first().is_some_and(|l| l.starts_with(de)))
            .unwrap();
        let k = f
            .grafo
            .arestas
            .iter()
            .position(|a| a.de == i && a.rotulo.as_deref() == Some(rotulo))
            .unwrap_or_else(|| panic!("sem seta '{rotulo}' de '{de}'"));
        c.arestas[k]
    }

    const SOMA: &str = "função soma(n: inteiro): inteiro {\n    var t = 0;\n    para i de 1 até n {\n        se i % 2 == 0 { t += i; }\n    }\n    retorna t;\n}\nescreva(soma(4));\n";

    #[test]
    fn conta_caixas_e_setas_como_a_cobertura() {
        let v = gravar(SOMA);
        let ultimo = v.marcos.len() - 1;
        let pos = v.marcos[ultimo].trecho.inicio;
        let mut f = FluxoVivo::montar(v.projeto(), pos, None).unwrap();
        assert_eq!(f.chave, "p.gandr:soma");
        let c = f.contar(&v.marcos, ultimo);
        assert_eq!(no(&f, &c, "var t = 0"), Some(1));
        assert_eq!(no(&f, &c, "i % 2 == 0?"), Some(4));
        assert_eq!(no(&f, &c, "t += i"), Some(2));
        assert_eq!(no(&f, &c, "retorna t"), Some(1));
        assert_eq!(seta(&f, &c, "i % 2 == 0?", "sim"), Some(2));
        assert_eq!(seta(&f, &c, "i % 2 == 0?", "não"), Some(2));
        assert_eq!(no(&f, &c, "Início"), None);
        // a instrução que vai rodar é a caixa atual
        assert_eq!(
            c.atual.map(|i| f.grafo.nos[i].linhas[0].clone()),
            Some("retorna t".to_string())
        );
        let svg = &f.svg;
        assert!(svg.contains("data-no=\"0\"") && svg.contains("data-conta-aresta"));
    }

    #[test]
    fn andar_para_tras_e_para_frente_da_o_mesmo_numero() {
        let v = gravar(SOMA);
        let ultimo = v.marcos.len() - 1;
        let pos = v.marcos[ultimo].trecho.inicio;
        let mut f = FluxoVivo::montar(v.projeto(), pos, None).unwrap();
        let mut todos = Vec::new();
        for k in 0..=ultimo {
            todos.push(f.contar(&v.marcos, k));
        }
        for k in (0..=ultimo).rev() {
            assert_eq!(f.contar(&v.marcos, k), todos[k], "passo {k}");
        }
        // um salto grande recomeça a conta e chega ao mesmo lugar
        assert_eq!(f.contar(&v.marcos, 1), todos[1]);
        assert_eq!(f.contar(&v.marcos, ultimo), todos[ultimo]);
        // as contagens só crescem
        for k in 1..=ultimo {
            for (a, b) in todos[k - 1].nos.iter().zip(&todos[k].nos) {
                assert!(a.unwrap_or(0) <= b.unwrap_or(0), "passo {k}");
            }
        }
    }

    #[test]
    fn o_programa_principal_e_a_funcao_trocam_de_desenho() {
        let v = gravar(SOMA);
        let p = v.projeto();
        let f = FluxoVivo::montar(p, v.marcos[0].trecho.inicio, None).unwrap();
        assert_eq!(f.chave, "p.gandr:");
        let dentro = v
            .marcos
            .iter()
            .position(|m| !f.serve(p, m.trecho.inicio, None))
            .expect("algum passo dentro de soma");
        let g = FluxoVivo::montar(p, v.marcos[dentro].trecho.inicio, None).unwrap();
        assert_eq!(g.chave, "p.gandr:soma");
        assert!(g.serve(p, v.marcos[dentro].trecho.inicio, None));
        // o desenho fixo (pela chave) vale de qualquer passo
        let h = FluxoVivo::montar(p, v.marcos[0].trecho.inicio, Some("p.gandr:soma")).unwrap();
        assert_eq!(h.chave, "p.gandr:soma");
        assert!(h.serve(p, v.marcos[0].trecho.inicio, Some("p.gandr:soma")));
        assert!(!h.serve(p, v.marcos[0].trecho.inicio, None));
        let principal =
            FluxoVivo::montar(p, v.marcos[dentro].trecho.inicio, Some("p.gandr:")).unwrap();
        assert!(principal.principal());
        assert!(FluxoVivo::montar(p, 0, Some("p.gandr:nenhuma")).is_err());
        assert!(FluxoVivo::montar(p, 0, Some("outro.gandr:")).is_err());
    }

    #[test]
    fn laco_numerico_conta_entradas_voltas_e_saidas() {
        let v = gravar("var t = 0;\npara i de 1 até 3 {\n    t += i;\n}\nescreva(t);\n");
        let ultimo = v.marcos.len() - 1;
        let mut f = FluxoVivo::montar(v.projeto(), v.marcos[0].trecho.inicio, None).unwrap();
        let c = f.contar(&v.marcos, ultimo);
        assert_eq!(no(&f, &c, "t += i"), Some(3));
        assert_eq!(no(&f, &c, "escreva(t)"), Some(1));
        let d = f
            .grafo
            .nos
            .iter()
            .position(|n| matches!(n.conta, Conta::Desvio(_)))
            .unwrap();
        // três voltas e uma saída: o teste rodou 4 vezes
        assert_eq!(c.nos[d], Some(4));
        // no meio do laço a entrada já conta
        let meio = v
            .marcos
            .iter()
            .position(|m| {
                f.grafo
                    .nos
                    .iter()
                    .any(|n| n.linhas[0] == "t += i" && n.posicoes.contains(&m.trecho.inicio))
            })
            .unwrap();
        let c = f.contar(&v.marcos, meio);
        assert_eq!(no(&f, &c, "t += i"), Some(1));
        assert!(c.nos.iter().all(|x| x.unwrap_or(0) <= 4));
    }
}
