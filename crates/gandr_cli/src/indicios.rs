//! O que o código faz com cada estrutura, lido antes de o programa rodar.
//!
//! Cada variável, campo e item é um nó de uma tabela de equivalências: o que
//! é guardado, passado ou comparado com outra coisa é da mesma família que
//! ela. Assim, se o item de `viz[a]` serve de índice onde `a` também serve,
//! os dois são da mesma família e `viz` guarda ligações. O nome das variáveis
//! não conta.
//!
//! O resultado é um [`Indicios`], que o desenho do modo de assistir consulta.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use gandr_sintaxe::ast::*;
use gandr_vm::desenho::indicios::{Faixa, Indicios, Papel, Parte, Ponta, RedeNoCodigo, Rumo};

use crate::mesa::Biblioteca;
use crate::Projeto;

mod fios;
use fios::{eh_casa, Ponto};

/// `2*x + c` e `(x - c) / 2`: as contas que andam numa árvore dentro de um vetor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Conta {
    Dobro(i64),
    Metade(i64),
    /// O mesmo com três ou mais filhos: `3*x + c` e `(x - c) / 3`.
    Vezes(i64, i64),
    Parte(i64, i64),
}

/// O que uma expressão vale para a análise.
#[derive(Debug, Clone, Default)]
struct Val {
    no: usize,
    /// A conta de árvore e a variável de onde ela sai.
    conta: Option<(Conta, usize)>,
    /// Uma conta dessas somada a uma variável: `ini + 2 * p + 1`, com `ini`
    /// na frente.
    desde: Option<(usize, Conta, usize)>,
    /// A coleção de onde o valor foi lido, e em que parte do item.
    origem: Option<(usize, Parte)>,
    /// A variável, quando a expressão é só ela.
    var: Option<usize>,
    /// A função do programa que devolveu o valor.
    chamada: Option<usize>,
    /// Em `cor[c.a]`, a coleção de onde a posição saiu e que parte do item é:
    /// é o que o vetor diz de uma das pontas.
    da_ponta: Option<(usize, Parte)>,
    /// Saiu de uma conta.
    calculado: bool,
    /// Saiu de uma conta que dá a volta: `(i + 1) % n`.
    da_volta: bool,
    /// O resto de uma variável só: `v[i % n]` dá a volta quando `i` conta.
    resto_de: Option<usize>,
    /// O campo de onde veio, com a classe que o declara.
    campo: Option<(String, String)>,
    medida: Medida,
}

/// O que uma conta de área olha: `altura * (fim - ini)`.
#[derive(Debug, Clone, Copy, Default)]
struct Medida {
    /// O vetor de onde a altura saiu, ou o menor de dois itens dele.
    altura: Option<usize>,
    /// `fim - ini`: a variável do começo, se é uma, a do fim e quanto falta
    /// dela até a última casa.
    largura: Option<(Option<usize>, usize, i64)>,
    /// Saiu do menor de dois itens: é um nível entre duas paredes.
    entre: bool,
    /// O produto das duas: o número da conta em `areas`.
    area: Option<usize>,
}

/// `altura * (fim - ini)` no código.
struct Area {
    vetor: usize,
    /// A variável que segura a altura.
    altura: Option<usize>,
    ini: Option<usize>,
    fim: usize,
    falta: i64,
    entre: bool,
}

#[derive(Debug, Clone, Default)]
struct No {
    acima: usize,
    classe: Option<String>,
    /// A família das posições (ou das chaves) e a dos itens.
    indice: Option<usize>,
    item: Option<usize>,
    partes: BTreeMap<usize, usize>,
    /// Um dicionário: `x em d` pergunta pela chave.
    dicionario: bool,
}

#[derive(Debug, Clone, Default)]
struct Var {
    nome: String,
    funcao: usize,
    no: usize,
    /// Conta de um `para i de ... ate`, ou de um intervalo.
    contador: bool,
    conta: Option<(Conta, usize)>,
    origem: Option<(usize, Parte)>,
    chamada: Option<usize>,
    da_ponta: Option<(usize, Parte)>,
    calculado: bool,
    da_volta: bool,
    resto_de: Option<usize>,
    /// Num laço de contagem, a conta de onde ele para.
    conta_fim: Option<(Conta, usize)>,
    /// O programa soma um nela, a cada volta.
    conta_um: bool,
    /// Uma constante que vale `-1`, nulo (`falso`) ou zero (`verdadeiro`).
    nada: Option<bool>,
    /// Recebe outro valor depois de criada.
    muda: bool,
    medida: Medida,
    /// Nasce em `-1`, sobe e desce de um em um: diz qual é o último lugar
    /// ocupado de um vetor.
    vazia: bool,
    sobe: bool,
    desce: bool,
}

#[derive(Debug, Default)]
struct FuncaoLida {
    nome: String,
    params: Vec<usize>,
    /// O parâmetro recebe um vetor, um dicionário ou um objeto?
    de_estrutura: Vec<bool>,
    volta: usize,
    /// `retorna 2 * i + 1`: a conta e o parâmetro.
    conta: Option<(Conta, usize)>,
}

type Costura = (usize, String, String, String, String, String, bool);

/// Quem disse a posição lida.
enum Posicao {
    DaVolta,
    /// O resto da divisão desta variável.
    Resto(usize),
    Var(usize),
    Campo((String, String)),
}

/// `m[a][b]` no código.
struct Casa {
    estrutura: usize,
    linha: Val,
    coluna: Val,
    /// O valor dela, sozinho, responde a uma pergunta.
    decide: bool,
    /// Ela é a pergunta inteira: `se m[a][b]`, e não `se m[a][b] > x`.
    inteira: bool,
    /// A função que lê a casa.
    funcao: usize,
}

#[derive(Default)]
struct Leitor<'a> {
    nos: Vec<No>,
    vars: Vec<Var>,
    escopos: Vec<HashMap<String, usize>>,
    funcoes: Vec<FuncaoLida>,
    por_nome: HashMap<String, Vec<usize>>,
    construtores: HashMap<String, usize>,
    classes: HashMap<String, &'a Classe>,
    campos: BTreeMap<(String, String), usize>,
    campos_soltos: BTreeMap<String, usize>,
    classe: Option<String>,
    funcao: usize,
    /// Dentro de um `escreva`: ler para mostrar não decide nada.
    mostrando: usize,
    /// Dentro da condição de um `se` ou de um laço, fora de contas.
    decidindo: bool,
    /// Dentro de uma comparação, qualquer que seja.
    comparando: bool,

    casas: Vec<Casa>,
    /// Coleções em que o programa pergunta se a casa é zero, `-1`, nulo, um
    /// texto ou outro valor que não muda, com a variável que guarda o valor.
    testadas: Vec<(usize, Option<usize>)>,
    /// Vetores de lógicos: a casa é a pergunta inteira (`se visto[v]`).
    perguntadas: BTreeSet<usize>,
    /// Os valores que entram em conta ou em pergunta de maior e menor.
    medidos: BTreeSet<usize>,
    /// `novo[j] += velho[i] * m[i][j]`: o que está num vértice passa ao
    /// vizinho. A matriz e os dois vetores.
    propaga: Vec<(usize, usize, usize)>,
    /// `d[b] = d[a] + p`, com `a` e `b` do mesmo item: a coleção dos itens e
    /// os dois vetores.
    leva: Vec<(usize, usize, usize)>,
    /// Coleções em que o programa pergunta se as duas partes de um item são
    /// iguais.
    partes_iguais: BTreeSet<usize>,
    areas: Vec<Area>,
    /// `melhor = area`, `de = ini` e `ate = i - 1`: a variável, de quem ela
    /// recebe e quanto se soma.
    guardadas: Vec<(usize, usize, i64)>,
    /// Funções que chamam a si mesmas.
    recursivas: BTreeSet<usize>,
    /// Estruturas de duas dimensões com índice calculado ou com valor que sai
    /// de uma conta: grade, programação dinâmica, distâncias.
    calculadas: BTreeSet<usize>,
    /// Estruturas em que o programa escreve em `s[i][j]`.
    escritas_em_casa: BTreeSet<usize>,
    /// O item da coleção (ou uma parte dele) serviu de posição, de chave ou de
    /// argumento.
    usadas: BTreeSet<(usize, Parte)>,
    /// O que se fez com cada parte: para saber se as duas pontas são iguais.
    tratos: BTreeMap<(usize, Parte), BTreeSet<String>>,
    contas: Vec<(usize, Conta, usize)>,
    /// O mesmo num pedaço do vetor, com a variável que diz onde ele começa.
    deslocadas: Vec<(usize, Conta, usize, usize)>,
    /// Que variável cada chamada passa em cada parâmetro: a função que chama,
    /// a variável, e o parâmetro.
    passadas: Vec<(usize, usize, usize)>,
    /// `i = 2 * i + 1`.
    andadas: Vec<(usize, Conta)>,
    /// `2 * i + 1 < limite`: a posição de onde a conta sai, a variável do
    /// limite e se a casa com esse número ainda conta.
    limites: BTreeSet<(usize, usize, bool)>,
    comparadas_consigo: BTreeSet<usize>,
    comparadas_com_nada: BTreeSet<usize>,
    /// Só com um número negativo ou com nulo, e só com zero.
    comparadas_com_negativo: BTreeSet<usize>,
    comparadas_com_zero: BTreeSet<usize>,
    /// Vetores em que o programa soma na casa (`grau[v] += 1`).
    somadas: BTreeSet<usize>,
    /// Vetores em que ele escreve de qualquer jeito.
    escritas: BTreeSet<usize>,
    /// Coleções que ganham itens no fim, e as que ganham de outro jeito ou
    /// perdem algum.
    crescem: BTreeSet<usize>,
    /// As que ganham no fim um valor que não é o nulo de uma casa vazia.
    enfileiram: BTreeSet<usize>,
    mexidas: BTreeSet<usize>,
    /// Coleções de que o programa olha o primeiro item, e as de que olha o
    /// último.
    pelo_comeco: BTreeSet<usize>,
    pelo_fim: BTreeSet<usize>,
    /// Os campos que guardam uma conta que dá a volta, e por onde cada
    /// estrutura é lida.
    campos_da_volta: BTreeSet<(String, String)>,
    posicoes: Vec<(usize, Posicao)>,
    subidas: BTreeSet<usize>,
    /// `sala = portas[sala][k]`: quem está em `sala` passa para um da lista.
    passeios: BTreeSet<usize>,
    unidas: BTreeSet<usize>,
    /// Variáveis que subiram por um vetor até a raiz.
    raizes: BTreeSet<usize>,
    trocadas: Vec<(usize, usize)>,
    /// `v[i] = v[j]`: só é meia troca quando `v[j]` também recebe um valor.
    copiadas: Vec<(usize, usize, usize)>,
    casas_escritas: BTreeSet<usize>,
    /// Vetores em que o programa troca dois itens de lugar.
    trocam: BTreeSet<usize>,
    /// Coleções a que o programa pergunta se um item está lá.
    consultadas: BTreeSet<usize>,
    /// `viz[a].adicionar(b)` e `m[a][b] = 1`: a estrutura e as duas pontas.
    ligadas: Vec<(usize, usize, usize)>,
    /// Coleções dentro da casa de uma raiz: `grupos[achar(x)].adicionar(x)`.
    de_grupo: BTreeSet<usize>,
    /// `grupos[a].adicionar(x)`, com `x` tirado de uma lista: a lista que
    /// ganha e aquela de onde ele saiu.
    passados_adiante: Vec<(usize, usize)>,
    /// `v[i] = x`: a função, o vetor, e como a posição e o valor estão
    /// escritos.
    postas: Vec<(usize, usize, String, String)>,
    /// `prox[k] = cabeca[qual]`: a função, o vetor que recebe, `k`, aquele de
    /// onde veio e `qual`.
    casas_passadas: Vec<(usize, usize, String, usize, String)>,
    /// `pinta(l + 1, c)` e `fila.adicionar((l + 1, c))`: quem recebe a posição
    /// do lado.
    laterais: Vec<usize>,
    /// As variáveis que entram em cada tupla ou objeto, e em que parte dele.
    feitas: Vec<(usize, Parte, usize)>,
    /// Pares feitos com contadores de laço.
    contados: BTreeSet<usize>,
    /// Os campos que mudam fora do construtor (e se o valor é `falso`), e os
    /// comparados por ordem: a classe e o nome.
    mudam: BTreeMap<(String, String), bool>,
    ordenam: BTreeSet<(String, String)>,
    /// Por onde o programa anda de um objeto ao outro da mesma classe.
    andados: BTreeSet<(String, String)>,
    /// `x.campo = y`, como está escrito: a classe, o campo, `x` e `y`, por
    /// função.
    apontadas: Vec<(usize, String, String, String, String)>,
    /// `x.irmao = y.filho` e `y = x.irmao`, como estão escritos, por função: a
    /// classe, `x`, o campo dele, `y` e o de `y` (vazio no segundo).
    passadas_de_campo: Vec<(usize, String, String, String, String, String)>,
    /// `y = x.campo`: a função, a variável, `x` e o campo.
    tiradas: Vec<(usize, String, String, String)>,
    /// `var x = novo No(...)`: a função e a variável.
    novas: BTreeSet<(usize, String)>,
    /// `isto.primeiro = x.tras`: a classe, o campo e a ligação.
    pontas: Vec<(String, String, String)>,
    /// `x.prox[k] = y` ou `x.prox[k] = y.prox[k]`: a função, a classe, o
    /// campo, `k`, `x`, `y` e se o valor é a mesma casa de `y`.
    costuras: Vec<Costura>,
    /// `m & (1 << k)`: os inteiros usados como um conjunto de bits e o `k`.
    bits: BTreeMap<(String, String), BTreeSet<String>>,
    no_construtor: bool,
    /// Vetores em que o programa escreve numa casa escolhida (`v[i] = x`).
    casas_postas: BTreeSet<usize>,
    /// O que o programa compara com `-1` ou nulo (`falso`) e com zero
    /// (`verdadeiro`), para saber se há alguém ali.
    com_nada: Vec<(usize, bool)>,
    /// De que número as contagens de laço começam: 0 ou 1.
    comecos: Vec<(usize, i64)>,
    /// `custo[destino[a]]`: o vetor de onde saiu a posição, a estrutura lida e
    /// se a casa muda ali.
    indiretas: BTreeSet<(usize, usize, bool)>,
    /// `prox[a] = prox[b]`: o vetor em que uma ligação é refeita.
    religadas: BTreeSet<usize>,
    /// Parâmetro de estrutura, o que ele recebeu e com que nome.
    recebe: Vec<(usize, usize, usize, String)>,
    /// De onde veio o objeto que está em cada lugar.
    vindas: Vec<(Ponto, Ponto)>,
}

/// O que cada nome e cada campo do projeto guarda.
pub fn do_projeto(p: &Projeto) -> Indicios {
    let b = Biblioteca::do_projeto(p);
    let mut arvores: Vec<&Vec<Instr>> = Vec::new();
    for m in &p.modulos {
        let da_biblioteca = m
            .arvore
            .instrucoes
            .first()
            .is_some_and(|i| b.contem(i.span));
        if !da_biblioteca {
            arvores.push(&m.arvore.instrucoes);
        }
    }
    let mut l = Leitor::default();
    l.funcoes.push(FuncaoLida::default());
    l.funcoes[0].volta = l.novo();
    l.escopos.push(HashMap::new());
    for a in &arvores {
        l.declarar(a);
    }
    for a in &arvores {
        l.instrucoes(a);
    }
    let ninguem = crate::ninguem::achar(&arvores, &l.classes);
    let mut ind = l.concluir();
    for (classe, nome) in ninguem {
        ind.quer_dizer_ninguem(&classe, &nome);
    }
    ind
}

pub(crate) fn sem_desembrulhar(e: &Expr) -> &Expr {
    match &e.tipo {
        ExprK::Desembrulhar(x) => sem_desembrulhar(x),
        _ => e,
    }
}

/// Os parâmetros que a chamada preenche: num método, sem o `isto`.
fn parametros(f: &Funcao) -> impl Iterator<Item = &Param> {
    f.params.iter().filter(|p| p.decl.nome != "isto")
}

fn de_estrutura(t: &TipoAst) -> bool {
    match t {
        TipoAst::Vetor(..) | TipoAst::Tupla(..) => true,
        TipoAst::Opcional(t, _) => de_estrutura(t),
        TipoAst::Nome { argumentos, .. } => !argumentos.is_empty(),
        TipoAst::Funcao(..) => false,
    }
}

impl<'a> Leitor<'a> {
    // ----- a tabela ---------------------------------------------------------------

    fn novo(&mut self) -> usize {
        let i = self.nos.len();
        self.nos.push(No {
            acima: i,
            ..Default::default()
        });
        i
    }

    fn achar(&self, mut i: usize) -> usize {
        while self.nos[i].acima != i {
            i = self.nos[i].acima;
        }
        i
    }

    fn unir(&mut self, a: usize, b: usize) {
        let mut fila = vec![(a, b)];
        while let Some((a, b)) = fila.pop() {
            let (a, b) = (self.achar(a), self.achar(b));
            if a == b {
                continue;
            }
            // o mais antigo fica: a corrente até a raiz não cresce
            let (a, b) = (a.min(b), a.max(b));
            let sai = std::mem::take(&mut self.nos[b]);
            self.nos[b].acima = a;
            let no = &mut self.nos[a];
            if no.classe.is_none() {
                no.classe = sai.classe;
            }
            no.dicionario |= sai.dicionario;
            for (meu, dele) in [(&mut no.indice, sai.indice), (&mut no.item, sai.item)] {
                match (*meu, dele) {
                    (Some(x), Some(y)) => fila.push((x, y)),
                    (None, y) => *meu = y,
                    _ => {}
                }
            }
            for (k, y) in sai.partes {
                match no.partes.get(&k) {
                    Some(&x) => fila.push((x, y)),
                    None => {
                        no.partes.insert(k, y);
                    }
                }
            }
        }
    }

    fn indice(&mut self, no: usize) -> usize {
        let r = self.achar(no);
        if let Some(i) = self.nos[r].indice {
            return i;
        }
        let i = self.novo();
        self.nos[r].indice = Some(i);
        i
    }

    fn item(&mut self, no: usize) -> usize {
        let r = self.achar(no);
        if let Some(i) = self.nos[r].item {
            return i;
        }
        let i = self.novo();
        self.nos[r].item = Some(i);
        i
    }

    fn parte(&mut self, no: usize, k: usize) -> usize {
        let r = self.achar(no);
        if let Some(&i) = self.nos[r].partes.get(&k) {
            return i;
        }
        let i = self.novo();
        self.nos[r].partes.insert(k, i);
        i
    }

    fn marcar_dicionario(&mut self, no: usize) {
        let r = self.achar(no);
        self.nos[r].dicionario = true;
    }

    fn vestir(&mut self, no: usize, t: &TipoAst) {
        match t {
            TipoAst::Vetor(t, _) => {
                let i = self.item(no);
                self.vestir(i, t);
            }
            TipoAst::Opcional(t, _) => self.vestir(no, t),
            TipoAst::Tupla(ts, _) => {
                for (k, t) in ts.iter().enumerate() {
                    let i = self.parte(no, k);
                    self.vestir(i, t);
                }
            }
            TipoAst::Nome {
                nome, argumentos, ..
            } => {
                if self.classes.contains_key(nome) {
                    let r = self.achar(no);
                    self.nos[r].classe = Some(nome.clone());
                } else if let [t] = argumentos.as_slice() {
                    let i = self.item(no);
                    self.vestir(i, t);
                } else if let [_, t] = argumentos.as_slice() {
                    self.marcar_dicionario(no);
                    let i = self.item(no);
                    self.vestir(i, t);
                }
            }
            TipoAst::Funcao(..) => {}
        }
    }

    /// A classe em que o campo foi declarado, da classe dada para cima.
    fn dona_do_campo(&self, classe: &str, campo: &str) -> Option<String> {
        let mut c = self.classes.get(classe).copied();
        for _ in 0..20 {
            let k = c?;
            let tem = k
                .membros
                .iter()
                .any(|m| matches!(m.k, MembroK::Campo { .. }) && m.nome() == campo);
            if tem {
                return Some(k.nome.nome.clone());
            }
            c = match &k.pai {
                Some(TipoAst::Nome { nome, .. }) => self.classes.get(nome).copied(),
                _ => None,
            };
        }
        None
    }

    fn dona_de(&self, objeto: usize, campo: &str) -> Option<String> {
        let classe = self.nos[self.achar(objeto)].classe.clone();
        classe
            .and_then(|c| self.dona_do_campo(&c, campo))
            .or_else(|| {
                // sem saber a classe, vale a única que tem o campo
                let mut quais = self.classes.values().filter(|c| {
                    c.membros
                        .iter()
                        .any(|m| matches!(m.k, MembroK::Campo { .. }) && m.nome() == campo)
                });
                let uma = quais.next()?;
                quais.next().is_none().then(|| uma.nome.nome.clone())
            })
    }

    /// `x.campo` ganhou outro valor.
    fn anotar_mudanca(&mut self, alvo: &'a Expr, valor: Option<&Expr>) {
        let ExprK::Membro { objeto, nome, .. } = &sem_desembrulhar(alvo).tipo else {
            return;
        };
        let isto = matches!(&objeto.tipo, ExprK::Nome(n) if n == "isto");
        if isto && self.no_construtor {
            return;
        }
        let o = self.ler(objeto).no;
        if let Some(c) = self.dona_de(o, nome) {
            let apaga = valor.is_some_and(|v| matches!(v.tipo, ExprK::Logico(false)));
            *self.mudam.entry((c, nome.clone())).or_default() |= apaga;
        }
    }

    /// `x.prox = y`: para achar depois o par `y.ant = x`.
    fn anotar_ligacao(&mut self, alvo: &'a Expr, valor: &'a Expr) {
        let ExprK::Membro { objeto, nome, .. } = &sem_desembrulhar(alvo).tipo else {
            return;
        };
        let o = self.ler(objeto).no;
        if let Some(c) = self.dona_de(o, nome) {
            self.apontadas
                .push((self.funcao, c, nome.clone(), gasto(objeto), gasto(valor)));
        }
    }

    /// `isto.primeiro = x.tras`: por onde a lista anda a partir daquela ponta.
    fn anotar_ponta(&mut self, alvo: &'a Expr, valor: &'a Expr) {
        let (
            ExprK::Membro { objeto, nome, .. },
            ExprK::Membro {
                objeto: y, nome: g, ..
            },
        ) = (&sem_desembrulhar(alvo).tipo, &sem_desembrulhar(valor).tipo)
        else {
            return;
        };
        let escritos = (gasto(objeto), gasto(y));
        let (x, y) = (self.ler(objeto).no, self.ler(y).no);
        if let (Some(a), Some(b)) = (self.dona_de(x, nome), self.dona_de(y, g)) {
            if a == b {
                self.passadas_de_campo.push((
                    self.funcao,
                    a.clone(),
                    escritos.0,
                    nome.clone(),
                    escritos.1,
                    g.clone(),
                ));
            }
            if a != b {
                self.pontas.push((a, nome.clone(), g.clone()));
            }
        }
    }

    /// `x.prox[k] = y` e `x.prox[k] = y.prox[k]`.
    fn anotar_costura(&mut self, alvo: &'a Expr, valor: &'a Expr) {
        let casa = |e: &'a Expr| match &sem_desembrulhar(e).tipo {
            ExprK::Indice(o, i) => match &sem_desembrulhar(o).tipo {
                ExprK::Membro { objeto, nome, .. } => Some((&**objeto, nome, gasto(i))),
                _ => None,
            },
            _ => None,
        };
        let Some((x, campo, k)) = casa(alvo) else {
            return;
        };
        let o = self.ler(x).no;
        let Some(c) = self.dona_de(o, campo) else {
            return;
        };
        let (y, mesma) = match casa(valor) {
            Some((y, f, j)) if f == campo && j == k => (gasto(y), true),
            _ => (gasto(valor), false),
        };
        self.costuras
            .push((self.funcao, c, campo.clone(), k, gasto(x), y, mesma));
    }

    /// Classes cujos objetos formam uma corrente: uma ligação só, para outro
    /// da mesma classe.
    fn eh_elo(&self, classe: &str) -> bool {
        let Some(c) = self.classes.get(classe) else {
            return false;
        };
        let quantas = |t: &TipoAst| -> Option<bool> {
            // `Some(true)`: guarda um; `Some(false)`: guarda vários
            match t {
                TipoAst::Opcional(t, _) => match &**t {
                    TipoAst::Nome { nome, .. } if nome == classe => Some(true),
                    t => cita(t, classe).then_some(false),
                },
                TipoAst::Nome { nome, .. } if nome == classe => Some(true),
                t => cita(t, classe).then_some(false),
            }
        };
        let ligas: Vec<bool> = c
            .membros
            .iter()
            .filter_map(|m| match &m.k {
                MembroK::Campo { tipo: Some(t), .. } => quantas(t),
                _ => None,
            })
            .collect();
        ligas == [true]
    }

    /// `x.prox`, quando leva a outro objeto da classe de `x`: o programa andou
    /// por ali.
    fn anotar_andada(&mut self, e: &'a Expr) {
        if let ExprK::Membro { objeto, nome, .. } = &sem_desembrulhar(e).tipo {
            let o = self.ler(objeto).no;
            if let Some(c) = self.dona_de(o, nome) {
                self.andados.insert((c, nome.clone()));
            }
        }
    }

    fn campo(&mut self, objeto: usize, campo: &str) -> usize {
        let dona = self.dona_de(objeto, campo);
        let achado = match &dona {
            Some(c) => self.campos.get(&(c.clone(), campo.to_string())),
            None => self.campos_soltos.get(campo),
        };
        if let Some(&n) = achado {
            return n;
        }
        let n = self.novo();
        match dona {
            Some(c) => self.campos.insert((c, campo.to_string()), n),
            None => self.campos_soltos.insert(campo.to_string(), n),
        };
        n
    }

    // ----- nomes ------------------------------------------------------------------

    fn var(&mut self, nome: &str) -> usize {
        let no = self.novo();
        self.vars.push(Var {
            nome: nome.to_string(),
            funcao: self.funcao,
            no,
            ..Default::default()
        });
        let v = self.vars.len() - 1;
        if let Some(e) = self.escopos.last_mut() {
            e.insert(nome.to_string(), v);
        }
        v
    }

    fn achar_var(&mut self, nome: &str) -> usize {
        for e in self.escopos.iter().rev() {
            if let Some(&v) = e.get(nome) {
                return v;
            }
        }
        // uma global usada antes da linha que a cria
        let funcao = std::mem::replace(&mut self.funcao, 0);
        let v = self.var(nome);
        self.funcao = funcao;
        if let Some(e) = self.escopos.last_mut() {
            e.remove(nome);
        }
        self.escopos[0].insert(nome.to_string(), v);
        v
    }

    fn no_escopo(&mut self, f: impl FnOnce(&mut Self)) {
        self.escopos.push(HashMap::new());
        f(self);
        self.escopos.pop();
    }

    // ----- declarações ------------------------------------------------------------

    fn declarar(&mut self, instrucoes: &'a [Instr]) {
        for i in instrucoes {
            let i = match &i.tipo {
                InstrK::Exportar(x) => x,
                _ => i,
            };
            if let InstrK::Classe(c) = &i.tipo {
                self.classes.insert(c.nome.nome.clone(), c);
            }
        }
        for i in instrucoes {
            let i = match &i.tipo {
                InstrK::Exportar(x) => x,
                _ => i,
            };
            match &i.tipo {
                InstrK::Funcao(f) => {
                    self.assinar(f);
                }
                InstrK::Classe(c) => {
                    for m in &c.membros {
                        match &m.k {
                            MembroK::Campo { decl, tipo, .. } => {
                                let n = self.novo();
                                if let Some(t) = tipo {
                                    self.vestir(n, t);
                                }
                                self.campos
                                    .insert((c.nome.nome.clone(), decl.nome.clone()), n);
                            }
                            MembroK::Metodo { tipo, funcao, .. } => {
                                let k = self.assinar(funcao);
                                if *tipo == TipoMetodo::Construtor {
                                    self.construtores.insert(c.nome.nome.clone(), k);
                                }
                            }
                        }
                    }
                }
                InstrK::Var {
                    alvo: Alvo::Nome(d),
                    anotacao,
                    ..
                } => {
                    let v = self.var(&d.nome);
                    if let Some(t) = anotacao {
                        self.vestir(self.vars[v].no, t);
                    }
                }
                _ => {}
            }
        }
    }

    /// Os parâmetros e a volta de uma função, antes de ler o corpo dela.
    fn assinar(&mut self, f: &Funcao) -> usize {
        let nome = f.nome.as_ref().map_or(String::new(), |d| d.nome.clone());
        let k = self.funcoes.len();
        let volta = self.novo();
        if let Some(t) = &f.retorno {
            self.vestir(volta, t);
        }
        let mut params = Vec::new();
        for p in parametros(f) {
            let no = self.novo();
            if let Some(t) = &p.tipo {
                self.vestir(no, t);
            }
            self.vars.push(Var {
                nome: p.decl.nome.clone(),
                funcao: k,
                no,
                ..Default::default()
            });
            params.push(self.vars.len() - 1);
        }
        self.funcoes.push(FuncaoLida {
            nome: nome.clone(),
            params,
            de_estrutura: parametros(f)
                .map(|p| p.tipo.as_ref().is_some_and(de_estrutura))
                .collect(),
            volta,
            conta: None,
        });
        if !nome.is_empty() {
            self.por_nome.entry(nome).or_default().push(k);
        }
        k
    }

    fn corpo(&mut self, k: usize, f: &'a Funcao) {
        let antes = std::mem::replace(&mut self.funcao, k);
        self.escopos.push(HashMap::new());
        for v in self.funcoes[k].params.clone() {
            let nome = self.vars[v].nome.clone();
            if let Some(e) = self.escopos.last_mut() {
                e.insert(nome, v);
            }
        }
        match &f.corpo {
            CorpoFuncao::Bloco(b) => self.instrucoes(&b.instrucoes),
            CorpoFuncao::Expr(e) => self.devolver(e),
        }
        self.escopos.pop();
        self.funcao = antes;
    }

    fn devolver(&mut self, e: &'a Expr) {
        let v = self.ler(e);
        let volta = self.funcoes[self.funcao].volta;
        self.unir(volta, v.no);
        if let Some((c, de)) = v.conta {
            if let Some(p) = self.funcoes[self.funcao]
                .params
                .iter()
                .position(|p| *p == de)
            {
                self.funcoes[self.funcao].conta = Some((c, p));
            }
        }
    }

    // ----- instruções -------------------------------------------------------------

    fn instrucoes(&mut self, xs: &'a [Instr]) {
        // as funções de dentro de outra também podem ser chamadas antes
        if self.escopos.len() > 1 {
            for i in xs {
                if let InstrK::Funcao(f) = &i.tipo {
                    self.assinar(f);
                }
            }
        }
        for i in xs {
            self.instrucao(i);
        }
    }

    fn bloco(&mut self, b: &'a Bloco) {
        self.no_escopo(|l| l.instrucoes(&b.instrucoes));
    }

    fn assinada(&mut self, f: &Funcao) -> usize {
        // a de mesmo nome e mesmos parâmetros, ainda sem corpo lido
        let nome = f.nome.as_ref().map_or("", |d| &d.nome);
        let quais = self.por_nome.get(nome).cloned().unwrap_or_default();
        let igual = |k: &usize| {
            let ps = &self.funcoes[*k].params;
            ps.len() == parametros(f).count()
                && ps
                    .iter()
                    .zip(parametros(f))
                    .all(|(v, p)| self.vars[*v].nome == p.decl.nome)
        };
        match quais.into_iter().find(igual) {
            Some(k) => k,
            None => self.assinar(f),
        }
    }

    fn instrucao(&mut self, i: &'a Instr) {
        match &i.tipo {
            InstrK::Var {
                alvo,
                anotacao,
                valor,
                constante,
            } => {
                let v = valor.as_ref().map(|e| self.ler(e)).unwrap_or_else(|| Val {
                    no: self.novo(),
                    ..Default::default()
                });
                if let Some(t) = anotacao {
                    self.vestir(v.no, t);
                }
                if let (Alvo::Nome(d), Some(e)) = (alvo, valor) {
                    if let ExprK::Membro { objeto, nome, .. } = &sem_desembrulhar(e).tipo {
                        let tirada = (self.funcao, d.nome.clone(), gasto(objeto), nome.clone());
                        self.tiradas.push(tirada);
                    }
                    if matches!(e.tipo, ExprK::Novo { .. }) {
                        self.novas.insert((self.funcao, d.nome.clone()));
                    }
                }
                let nada = valor.as_ref().filter(|_| *constante);
                let nada = nada.and_then(|e| self.nada_de(e, &v));
                self.por_no_alvo(alvo, v);
                if let (Some(e), Alvo::Nome(d)) = (valor, alvo) {
                    let k = self.achar_var(&d.nome);
                    self.anotar_vinda(k, e);
                }
                if let (Some(_), Alvo::Nome(d)) = (nada, alvo) {
                    let k = self.achar_var(&d.nome);
                    self.vars[k].nada = nada;
                }
                let um = |x: &Expr| matches!(x.tipo, ExprK::Inteiro(1));
                let vazia = valor
                    .as_ref()
                    .is_some_and(|e| matches!(&e.tipo, ExprK::Unaria(OpUn::Neg, x) if um(x)));
                if let (true, Alvo::Nome(d)) = (vazia, alvo) {
                    let k = self.achar_var(&d.nome);
                    self.vars[k].vazia = true;
                }
            }
            InstrK::Funcao(f) => {
                let k = self.assinada(f);
                self.corpo(k, f);
            }
            InstrK::Expr(e) => {
                self.ler(e);
            }
            InstrK::Atribuicao {
                alvo, op, valor, ..
            } => match (&alvo.tipo, &valor.tipo) {
                (ExprK::Tupla(a), ExprK::Tupla(b)) if a.len() == b.len() => {
                    if let [x, y] = a.as_slice() {
                        self.anotar_troca(x, y);
                    }
                    for (x, y) in a.iter().zip(b) {
                        self.atribuir(x, None, y);
                    }
                }
                _ => self.atribuir(alvo, *op, valor),
            },
            InstrK::Incremento { alvo, delta } => {
                self.anotar_mudanca(alvo, None);
                if let ExprK::Nome(n) = &alvo.tipo {
                    let k = self.achar_var(n);
                    self.vars[k].conta_um = true;
                    self.vars[k].sobe |= *delta > 0;
                    self.vars[k].desce |= *delta < 0;
                }
                if let ExprK::Indice(o, _) = &sem_desembrulhar(alvo).tipo {
                    let o = self.ler(o).no;
                    self.escritas.insert(o);
                    self.somadas.insert(o);
                }
                self.ler(alvo);
            }
            InstrK::Se { cond, entao, senao } => {
                self.condicao(cond);
                self.bloco(entao);
                if let Some(s) = senao {
                    self.instrucao(s);
                }
            }
            InstrK::Enquanto { cond, corpo, .. } => {
                self.condicao(cond);
                self.bloco(corpo);
            }
            InstrK::Fazer { corpo, cond, .. } | InstrK::Repita { corpo, cond, .. } => {
                self.bloco(corpo);
                self.condicao(cond);
            }
            InstrK::ParaNumerico {
                var,
                inicio,
                fim,
                passo,
                corpo,
                ..
            } => {
                let (de, ate) = (self.ler(inicio).conta, self.ler(fim).conta);
                if let Some(p) = passo {
                    self.ler(p);
                }
                self.no_escopo(|l| {
                    let v = l.var(&var.nome);
                    l.vars[v].contador = true;
                    if let ExprK::Inteiro(n @ 0..=1) = inicio.tipo {
                        l.comecos.push((l.vars[v].no, n));
                    }
                    (l.vars[v].conta, l.vars[v].conta_fim) = (de, ate);
                    l.instrucoes(&corpo.instrucoes);
                });
            }
            InstrK::ParaCada {
                alvo,
                iteravel,
                corpo,
                ..
            } => {
                let (item, contador) = self.item_da_volta(iteravel);
                self.no_escopo(|l| {
                    l.por_no_alvo(alvo, item);
                    if contador {
                        if let Alvo::Nome(d) = alvo {
                            let v = l.achar_var(&d.nome);
                            l.vars[v].contador = true;
                        }
                    }
                    l.instrucoes(&corpo.instrucoes);
                });
            }
            InstrK::ParaC {
                inicio,
                cond,
                passo,
                corpo,
                ..
            } => self.no_escopo(|l| {
                if let Some(i) = inicio {
                    l.instrucao(i);
                    if let InstrK::Var {
                        alvo: Alvo::Nome(d),
                        ..
                    } = &i.tipo
                    {
                        let v = l.achar_var(&d.nome);
                        l.vars[v].contador = true;
                    }
                }
                if let Some(c) = cond {
                    l.condicao(c);
                }
                l.bloco(corpo);
                if let Some(p) = passo {
                    l.instrucao(p);
                }
            }),
            InstrK::Escolha {
                valor,
                casos,
                padrao,
            } => {
                self.ler(valor);
                for c in casos {
                    if let Some(g) = &c.guarda {
                        self.condicao(g);
                    }
                    self.bloco(&c.corpo);
                }
                if let Some(p) = padrao {
                    self.bloco(p);
                }
            }
            InstrK::Retorna(Some(e)) => self.devolver(e),
            InstrK::Produzir(e) | InstrK::Falhar(e) => {
                self.ler(e);
            }
            InstrK::Assercao { cond, .. } => self.condicao(cond),
            InstrK::Bloco(b) => self.bloco(b),
            InstrK::Classe(c) => {
                let antes = self.classe.replace(c.nome.nome.clone());
                for m in &c.membros {
                    match &m.k {
                        MembroK::Campo {
                            decl,
                            valor: Some(v),
                            ..
                        } => {
                            let v = self.ler(v);
                            let k = (c.nome.nome.clone(), decl.nome.clone());
                            if let Some(&n) = self.campos.get(&k) {
                                self.unir(n, v.no);
                            }
                        }
                        MembroK::Metodo { funcao, tipo, .. } => {
                            let k = self.assinada(funcao);
                            self.no_construtor = *tipo == TipoMetodo::Construtor;
                            self.corpo(k, funcao);
                            self.no_construtor = false;
                        }
                        _ => {}
                    }
                }
                self.classe = antes;
            }
            InstrK::Tente {
                corpo,
                pegues,
                senao,
                finalmente,
            } => {
                self.bloco(corpo);
                for p in pegues {
                    self.bloco(&p.corpo);
                }
                for b in [senao, finalmente].into_iter().flatten() {
                    self.bloco(b);
                }
            }
            InstrK::Tendo { valor, decl, corpo } => {
                let v = self.ler(valor);
                self.no_escopo(|l| {
                    l.por_no_alvo(&Alvo::Nome(decl.clone()), v);
                    l.instrucoes(&corpo.instrucoes);
                });
            }
            InstrK::Exportar(i) => self.instrucao(i),
            InstrK::SeVar {
                padrao,
                valor,
                entao,
                senao,
            } => {
                let v = self.ler(valor);
                self.no_escopo(|l| {
                    if let Padrao::Nome(d) = padrao {
                        l.por_no_alvo(&Alvo::Nome(d.clone()), v);
                    }
                    l.instrucoes(&entao.instrucoes);
                });
                if let Some(s) = senao {
                    self.instrucao(s);
                }
            }
            InstrK::EnquantoVar {
                padrao,
                valor,
                corpo,
                ..
            } => {
                let v = self.ler(valor);
                self.no_escopo(|l| {
                    if let Padrao::Nome(d) = padrao {
                        l.por_no_alvo(&Alvo::Nome(d.clone()), v);
                    }
                    l.instrucoes(&corpo.instrucoes);
                });
            }
            _ => {}
        }
    }

    /// As variáveis que nascem de um valor (`var (a, b) = par`, `para (v, p) em viz`).
    fn por_no_alvo(&mut self, alvo: &Alvo, v: Val) {
        match alvo {
            Alvo::Nome(d) => {
                // as de fora das funções já foram declaradas
                let global = self.escopos.len() == 1;
                let k = match self.escopos.last().and_then(|e| e.get(&d.nome)) {
                    Some(&k) if global => k,
                    _ => self.var(&d.nome),
                };
                self.unir(self.vars[k].no, v.no);
                let x = &mut self.vars[k];
                (x.conta, x.origem, x.chamada, x.calculado) =
                    (v.conta, v.origem, v.chamada, v.calculado);
                x.da_ponta = v.da_ponta;
                x.da_volta |= v.da_volta;
                x.resto_de = v.resto_de;
                x.medida = v.medida;
            }
            Alvo::Tupla(xs, _) => {
                for (k, x) in xs.iter().enumerate() {
                    let no = self.parte(v.no, k);
                    let origem = match &v.origem {
                        Some((c, Parte::Inteiro)) => Some((*c, Parte::Lugar(k))),
                        _ => None,
                    };
                    self.por_no_alvo(
                        x,
                        Val {
                            no,
                            origem,
                            ..Default::default()
                        },
                    );
                }
            }
            Alvo::Vetor { itens, .. } => {
                for x in itens {
                    let no = self.item(v.no);
                    self.por_no_alvo(
                        x,
                        Val {
                            no,
                            ..Default::default()
                        },
                    );
                }
            }
            Alvo::Registro(cs, _) => {
                for c in cs {
                    let no = self.campo(v.no, &c.campo);
                    self.por_no_alvo(
                        &c.alvo,
                        Val {
                            no,
                            ..Default::default()
                        },
                    );
                }
            }
        }
    }

    /// `a[i], a[j] = ...` com as mesmas casas dos dois lados.
    fn anotar_troca(&mut self, x: &'a Expr, y: &'a Expr) {
        let casa = |e: &'a Expr| match &sem_desembrulhar(e).tipo {
            ExprK::Indice(o, i) => Some((&**o, &**i)),
            _ => None,
        };
        if let (Some((o, i)), Some((_, j))) = (casa(x), casa(y)) {
            let (o, i, j) = (self.ler(o).no, self.ler(i).no, self.ler(j).no);
            self.trocadas.push((i, j));
            self.trocam.insert(o);
        }
    }

    /// Em `m[x][k]` e em `m[x].obter(k, 0)`, a estrutura, quando `x` é a
    /// variável `de`.
    fn linha_de(&mut self, e: &'a Expr, de: usize) -> Option<usize> {
        let linha = match &sem_desembrulhar(e).tipo {
            ExprK::Indice(linha, _) => linha,
            ExprK::Chamada { funcao, .. } => match &sem_desembrulhar(funcao).tipo {
                ExprK::Membro { objeto, nome, .. } if nome == "obter" => objeto,
                _ => return None,
            },
            _ => return None,
        };
        let ExprK::Indice(m, x) = &sem_desembrulhar(linha).tipo else {
            return None;
        };
        (self.ler(x).var == Some(de)).then(|| self.ler(m).no)
    }

    fn atribuir(&mut self, alvo: &'a Expr, op: Option<OpBin>, valor: &'a Expr) {
        let soma = op.is_some();
        let v = self.ler(valor);
        let alvo = sem_desembrulhar(alvo);
        self.anotar_mudanca(alvo, Some(valor));
        self.anotar_ligacao(alvo, valor);
        self.anotar_ponta(alvo, valor);
        self.anotar_costura(alvo, valor);
        self.anotar_guardada(alvo, valor);
        self.anotar_ligada(alvo, Some(valor));
        match &alvo.tipo {
            ExprK::Nome(n) => {
                let k = self.achar_var(n);
                self.anotar_vinda(k, valor);
                if soma {
                    self.vars[k].muda = true;
                    let um = matches!(valor.tipo, ExprK::Inteiro(1));
                    self.vars[k].conta_um |= um;
                    self.vars[k].sobe |= um && op == Some(OpBin::Soma);
                    self.vars[k].desce |= um && op == Some(OpBin::Sub);
                    return;
                }
                self.vars[k].muda = true;
                self.vars[k].da_volta |= v.da_volta || da_volta_de(valor, n);
                self.vars[k].resto_de = self.vars[k].resto_de.or(v.resto_de);
                // `x = x.prox`
                if let ExprK::Membro { objeto, nome, .. } = &sem_desembrulhar(valor).tipo {
                    let tirada = (self.funcao, n.clone(), gasto(objeto), nome.clone());
                    self.tiradas.push(tirada);
                    if gasto(objeto) == *n {
                        self.anotar_andada(valor);
                    }
                }
                if let Some((c, de)) = v.conta {
                    if de == k {
                        self.andadas.push((self.vars[k].no, c));
                        return;
                    }
                    self.vars[k].conta.get_or_insert((c, de));
                }
                // `x = pai[x]`: subiu uma ligação
                if let Some(m) = self.linha_de(valor, k) {
                    self.passeios.insert(m);
                }
                if let ExprK::Indice(o, i) = &sem_desembrulhar(valor).tipo {
                    if self.ler(i).var == Some(k) {
                        let o = self.ler(o).no;
                        self.subidas.insert(o);
                        self.raizes.insert(k);
                    }
                }
                // `onde = chega`: andou até a outra ponta
                self.usar(&v, format!("vai para {k}"));
                let (de, soma) = match &sem_desembrulhar(valor).tipo {
                    ExprK::Binaria(op @ (OpBin::Soma | OpBin::Sub), a, n) => match n.tipo {
                        ExprK::Inteiro(n) if *op == OpBin::Soma => (self.ler(a).var, n),
                        ExprK::Inteiro(n) => (self.ler(a).var, -n),
                        _ => (None, 0),
                    },
                    _ => (v.var, 0),
                };
                if de == Some(k) {
                    self.vars[k].sobe |= soma == 1;
                    self.vars[k].desce |= soma == -1;
                }
                self.guardadas.extend(de.map(|de| (k, de, soma)));
                let x = &mut self.vars[k];
                if x.medida.altura.or(x.medida.area).is_none() && x.medida.largura.is_none() {
                    x.medida = v.medida;
                }
                if x.origem.is_none() {
                    x.origem = v.origem;
                }
                if x.chamada.is_none() {
                    x.chamada = v.chamada;
                }
                x.calculado |= v.calculado;
                self.unir(self.vars[k].no, v.no);
            }
            ExprK::Tupla(xs) => {
                for (k, x) in xs.iter().enumerate() {
                    let no = self.parte(v.no, k);
                    let a = self.ler(x);
                    self.unir(a.no, no);
                }
            }
            ExprK::Indice(o, i) => {
                let a = self.ler(alvo);
                let onde = self.ler(i);
                let vetor = self.ler(o).no;
                self.escritas.insert(vetor);
                self.anotar_passagem(vetor, &onde, valor);
                if soma {
                    self.somadas.insert(vetor);
                }
                if let Some((c, Parte::Inteiro)) = onde.origem {
                    self.indiretas.insert((c, vetor, true));
                }
                if let Some(origem) = onde.origem {
                    let muda = format!("muda {vetor}");
                    let tira = match &valor.tipo {
                        ExprK::Binaria(OpBin::Sub, a, _) => op.is_none() && contem_casa(a, alvo),
                        _ => op == Some(OpBin::Sub),
                    };
                    let tratos = self.tratos.entry(origem).or_default();
                    tratos.insert(muda);
                    // `mudou[p.0] += x; mudou[p.1] -= x`: uma ponta ganha e a
                    // outra perde, e a ligação tem ida
                    if tira {
                        tratos.insert(format!("tira {vetor}"));
                    }
                }
                // `cap[u][v] = cap[u][v] + x` só muda a casa; o resto é tabela calculada
                if let ExprK::Indice(m, _) = &sem_desembrulhar(o).tipo {
                    let nome = gasto(m);
                    let m = self.ler(m).no;
                    self.escritas_em_casa.insert(m);
                    if let (false, ExprK::Indice(_, l)) = (soma, &sem_desembrulhar(o).tipo) {
                        if let (Some(a), Some(b)) = (self.ler(l).var, onde.var) {
                            self.ligadas.push((m, a, b));
                        }
                    }
                    let dela = le_estrutura(valor, &nome);
                    if v.calculado && !soma && !contem_casa(valor, alvo) || soma && dela {
                        self.calculadas.insert(m);
                    }
                }
                if soma {
                    return;
                }
                let onde_escrito = gasto(i);
                // `pai[a] = b`, com `a` e `b` achados pela subida
                let (i, o) = (self.ler(i), self.ler(o).no);
                self.casas_postas.insert(o);
                self.postas
                    .push((self.funcao, o, onde_escrito.clone(), gasto(valor)));
                self.casas_escritas.extend(i.var);
                if self.eh_raiz(&i) && self.eh_raiz(&v) {
                    self.unidas.insert(o);
                }
                if let ExprK::Indice(m, j) = &sem_desembrulhar(valor).tipo {
                    let (m, j) = (self.ler(m).no, self.ler(j));
                    if let ExprK::Indice(_, de) = &sem_desembrulhar(valor).tipo {
                        let (k, qual) = (onde_escrito.clone(), gasto(de));
                        self.casas_passadas.push((self.funcao, o, k, m, qual));
                    }
                    if self.achar(m) == self.achar(o) {
                        self.religadas.insert(o);
                    }
                    if self.achar(m) == self.achar(o) && i.var.is_some() && j.var.is_some() {
                        self.copiadas.extend(j.var.map(|k| (k, i.no, j.no)));
                        self.trocam.insert(o);
                    }
                }
                if !v.calculado {
                    self.unir(a.no, v.no);
                }
            }
            _ => {
                let a = self.ler(alvo);
                if v.da_volta {
                    self.campos_da_volta.extend(a.campo.clone());
                }
                self.unir(a.no, v.no);
            }
        }
    }

    /// `d[j] = d[i] + m[i][j]` e `novo[j] += velho[i] * m[i][j]`. As duas
    /// pontas podem ser campos do item: `d[e.chega] = d[e.sai] + e.km`.
    fn anotar_passagem(&mut self, vetor: usize, j: &Val, valor: &'a Expr) {
        let mut fila = vec![valor];
        let (mut casas, mut linhas) = (Vec::new(), Vec::new());
        while let Some(x) = fila.pop() {
            if let ExprK::Indice(o, i) = &x.tipo {
                let i = self.ler(i);
                match &sem_desembrulhar(o).tipo {
                    ExprK::Indice(m, l) => {
                        let l = self.ler(l).var;
                        casas.push((self.ler(m).no, l, i.var));
                    }
                    _ => linhas.push((self.ler(o).no, i)),
                }
            }
            crate::lsp::refatorar::filhos(x, &mut fila);
        }
        let de_onde = |l: &Self, v: &Val| {
            let da_var = v.var.and_then(|k| l.vars[k].origem.clone());
            v.origem.clone().or(da_var)
        };
        let chega = de_onde(self, j);
        for (v, i) in &linhas {
            if let (Some((c, p)), Some((d, q))) = (de_onde(self, i), &chega) {
                if p != *q && self.achar(c) == self.achar(*d) {
                    self.leva.push((c, vetor, *v));
                }
            }
        }
        let Some(j) = j.var else { return };
        for (m, a, b) in casas {
            let outro = match (a, b) {
                (Some(a), Some(b)) if a == j => b,
                (Some(a), Some(b)) if b == j => a,
                _ => continue,
            };
            let daqui = linhas
                .iter()
                .filter(|(_, i)| i.var == Some(outro) && outro != j);
            self.propaga.extend(daqui.map(|(v, _)| (m, vetor, *v)));
        }
    }

    fn eh_raiz(&self, v: &Val) -> bool {
        v.chamada.is_some()
            || v.var
                .is_some_and(|k| self.raizes.contains(&k) || self.vars[k].chamada.is_some())
    }

    fn condicao(&mut self, e: &'a Expr) {
        let antes = std::mem::replace(&mut self.decidindo, true);
        self.ler(e);
        self.decidindo = antes;
    }

    /// O que o `para cada` entrega a cada volta, e se é só uma contagem.
    fn item_da_volta(&mut self, e: &'a Expr) -> (Val, bool) {
        let e = sem_desembrulhar(e);
        if let ExprK::Intervalo {
            inicio, fim, passo, ..
        } = &e.tipo
        {
            self.ler(inicio);
            self.ler(fim);
            if let Some(p) = passo {
                self.ler(p);
            }
            let no = self.novo();
            if let ExprK::Inteiro(n @ 0..=1) = inicio.tipo {
                self.comecos.push((no, n));
            }
            return (
                Val {
                    no,
                    ..Default::default()
                },
                true,
            );
        }
        let v = self.ler(e);
        // `para cada x em ordenado(xs)`: os itens são os de `xs`
        let dono = match em_outra_ordem(e) {
            Some(x) => self.ler(x).no,
            None => v.no,
        };
        let (no, dentro) = (self.item(dono), self.item(v.no));
        self.unir(no, dentro);
        (
            Val {
                no,
                origem: Some((dono, Parte::Inteiro)),
                ..Default::default()
            },
            false,
        )
    }

    // ----- expressões -------------------------------------------------------------

    /// O valor serviu de posição, de chave ou de argumento.
    fn usar(&mut self, v: &Val, trato: String) {
        if self.mostrando > 0 {
            return;
        }
        if let Some((c, p)) = v.origem.clone() {
            self.usadas.insert((c, p.clone()));
            self.tratos.entry((c, p)).or_default().insert(trato);
        }
    }

    fn simples(&mut self) -> Val {
        Val {
            no: self.novo(),
            ..Default::default()
        }
    }

    fn ler(&mut self, e: &'a Expr) -> Val {
        match &e.tipo {
            ExprK::Nome(n) => {
                if n == "isto" {
                    let v = self.simples();
                    self.nos[v.no].classe = self.classe.clone();
                    return v;
                }
                let k = self.achar_var(n);
                let x = &self.vars[k];
                Val {
                    no: x.no,
                    desde: None,
                    conta: x.conta,
                    origem: x.origem.clone(),
                    var: Some(k),
                    chamada: x.chamada,
                    da_ponta: x.da_ponta.clone(),
                    calculado: x.calculado,
                    da_volta: x.da_volta,
                    resto_de: x.resto_de,
                    campo: None,
                    medida: x.medida,
                }
            }
            ExprK::Desembrulhar(x) => self.ler(x),
            ExprK::Vetor(xs) | ExprK::Conjunto(xs) => {
                let v = self.simples();
                for x in xs {
                    let i = self.item(v.no);
                    let x = self.ler(x);
                    self.unir(i, x.no);
                }
                v
            }
            ExprK::Tupla(xs) => {
                let v = self.simples();
                let mut contadores = 0;
                for (k, x) in xs.iter().enumerate() {
                    let i = self.parte(v.no, k);
                    let x = self.ler(x);
                    contadores += usize::from(x.var.is_some_and(|k| self.vars[k].contador));
                    self.entrar(v.no, Parte::Lugar(k), &x);
                    if x.calculado && k < 2 {
                        contadores += 2;
                    }
                    self.unir(i, x.no);
                    if do_lado(&xs[k]) {
                        self.laterais.push(i);
                    }
                }
                if contadores > 1 {
                    self.contados.insert(v.no);
                }
                v
            }
            ExprK::Dicionario(xs) => {
                let v = self.simples();
                self.marcar_dicionario(v.no);
                for (k, x) in xs {
                    let (i, j) = (self.indice(v.no), self.item(v.no));
                    let (k, x) = (self.ler(k), self.ler(x));
                    self.unir(i, k.no);
                    self.unir(j, x.no);
                }
                v
            }
            ExprK::Unaria(_, x) => {
                self.ler(x);
                self.simples()
            }
            ExprK::Binaria(op, a, b) => self.conta(*op, a, b),
            ExprK::Comparacao(a, resto) => {
                self.comparar(a, resto);
                self.simples()
            }
            ExprK::Logica(_, a, b) => {
                self.ler(a);
                self.ler(b);
                self.simples()
            }
            ExprK::Ternario(c, a, b) => {
                self.condicao(c);
                let (a, b) = (self.ler(a), self.ler(b));
                self.unir(a.no, b.no);
                Val {
                    no: a.no,
                    calculado: a.calculado || b.calculado,
                    ..Default::default()
                }
            }
            ExprK::Coalescencia(a, b) => {
                let (a, b) = (self.ler(a), self.ler(b));
                self.unir(a.no, b.no);
                a
            }
            ExprK::Membro { objeto, nome, .. } => {
                self.anotar_seguida(e, objeto);
                let o = self.ler(objeto);
                let no = self.campo(o.no, nome);
                Val {
                    no,
                    campo: self.dona_de(o.no, nome).map(|c| (c, nome.clone())),
                    origem: match o.origem {
                        Some((c, Parte::Inteiro)) => Some((c, Parte::Campo(nome.clone()))),
                        _ => None,
                    },
                    ..Default::default()
                }
            }
            ExprK::CampoTupla(x, k) => {
                let x = self.ler(x);
                let no = self.parte(x.no, *k);
                Val {
                    no,
                    origem: match x.origem {
                        Some((c, Parte::Inteiro)) => Some((c, Parte::Lugar(*k))),
                        _ => None,
                    },
                    ..Default::default()
                }
            }
            ExprK::Indice(o, i) => self.casa(o, i),
            ExprK::Fatia { objeto, .. } => {
                let o = self.ler(objeto);
                let v = self.simples();
                let (a, b) = (self.item(o.no), self.item(v.no));
                self.unir(a, b);
                v
            }
            ExprK::Chamada { funcao, args } => self.chamar(funcao, args),
            ExprK::Novo { classe, args, .. } => {
                let v = self.simples();
                if self.classes.contains_key(classe) {
                    self.nos[v.no].classe = Some(classe.clone());
                }
                self.montar(v.no, classe, args);
                v
            }
            ExprK::Intervalo { inicio, fim, .. } => {
                self.ler(inicio);
                self.ler(fim);
                self.simples()
            }
            ExprK::Compreensao(c) => {
                let v = self.simples();
                self.escopos.push(HashMap::new());
                for cl in &c.clausulas {
                    match cl {
                        Clausula::Para { alvo, iteravel } => {
                            let (item, _) = self.item_da_volta(iteravel);
                            self.por_no_alvo(alvo, item);
                        }
                        Clausula::Se(x) => self.condicao(x),
                    }
                }
                let x = self.ler(&c.elemento);
                match &c.valor {
                    Some(y) => {
                        self.marcar_dicionario(v.no);
                        let (i, j) = (self.indice(v.no), self.item(v.no));
                        self.unir(i, x.no);
                        let y = self.ler(y);
                        self.unir(j, y.no);
                    }
                    None => {
                        let i = self.item(v.no);
                        self.unir(i, x.no);
                    }
                }
                self.escopos.pop();
                v
            }
            ExprK::Lambda(f) => {
                let k = self.assinar(f);
                // um quadro sem nome no retrato
                self.funcoes[k].nome = "anônima".into();
                self.corpo(k, f);
                self.simples()
            }
            ExprK::Seguro { objeto, corpo } => {
                self.ler(objeto);
                self.ler(corpo);
                self.simples()
            }
            ExprK::Interpolacao(partes) => {
                self.mostrando += 1;
                for p in partes {
                    if let ParteInterp::Expr { expr, .. } = p {
                        self.ler(expr);
                    }
                }
                self.mostrando -= 1;
                self.simples()
            }
            ExprK::Eh { valor, .. } | ExprK::Tarefa(valor) | ExprK::Aguardar(valor) => {
                self.ler(valor);
                self.simples()
            }
            ExprK::Laco { laco, .. } => {
                self.instrucao(laco);
                self.simples()
            }
            _ => self.simples(),
        }
    }

    /// `novo No(...)` e `Estado(...)`: o que foi dado a cada campo.
    fn montar(&mut self, no: usize, classe: &str, args: &'a [Arg]) {
        let lidos: Vec<Val> = args.iter().map(|a| self.ler(&a.valor)).collect();
        if let Some(&k) = self.construtores.get(classe) {
            let params = self.funcoes[k].params.clone();
            for (p, a) in params.iter().zip(args) {
                self.anotar_vinda(*p, &a.valor);
            }
            for (p, a) in params.into_iter().zip(&lidos) {
                self.unir(self.vars[p].no, a.no);
                self.levar(a);
            }
        } else if let Some(c) = self.classes.get(classe).copied() {
            // o registro recebe os campos na ordem
            let nomes: Vec<String> = c
                .membros
                .iter()
                .filter(|m| matches!(m.k, MembroK::Campo { .. }) && !m.estatico)
                .map(|m| m.nome().to_string())
                .collect();
            for (k, a) in lidos.iter().enumerate() {
                let nome = match &args[k].nome {
                    Some((n, _)) => n.clone(),
                    None => match nomes.get(k) {
                        Some(n) => n.clone(),
                        None => continue,
                    },
                };
                let n = self.campo(no, &nome);
                self.unir(n, a.no);
                self.entrar(no, Parte::Campo(nome), a);
            }
        }
    }

    /// O valor foi posto dentro de uma tupla ou de um objeto: quem o guarda
    /// ainda pode ir até ele.
    fn levar(&mut self, v: &Val) {
        if let (0, Some(o)) = (self.mostrando, v.origem.clone()) {
            self.usadas.insert(o);
        }
    }

    fn entrar(&mut self, no: usize, parte: Parte, v: &Val) {
        self.levar(v);
        self.feitas.extend(v.var.map(|k| (no, parte, k)));
    }

    fn casa(&mut self, o: &'a Expr, i: &'a Expr) -> Val {
        let i = self.ler(i);
        if let ExprK::Indice(m, l) = &sem_desembrulhar(o).tipo {
            let m = self.ler(m);
            let l = self.ler(l);
            let linha = self.item(m.no);
            let no = self.item(linha);
            // as duas posições não se misturam: em `m[i][j] == m[j][i]`, `i` e
            // `j` continuam sendo duas contagens
            for v in [&l, &i] {
                self.usar(v, "posição".into());
            }
            if l.calculado || i.calculado {
                self.calculadas.insert(m.no);
            }
            if self.mostrando == 0 {
                self.casas.push(Casa {
                    estrutura: m.no,
                    linha: l,
                    coluna: i,
                    decide: self.decidindo,
                    inteira: self.decidindo && !self.comparando,
                    funcao: self.funcao,
                });
            }
            return Val {
                no,
                origem: Some((linha, Parte::Inteiro)),
                ..Default::default()
            };
        }
        let o = self.ler(o);
        let d = self.indice(o.no);
        if self.decidindo && !self.comparando && self.mostrando == 0 {
            self.perguntadas.insert(o.no);
        }
        self.usar(&i, format!("posição de {}", o.no));
        if let Some((c, Parte::Inteiro)) = i.origem {
            self.indiretas.insert((c, o.no, false));
        }
        self.unir(d, i.no);
        let de_onde = match (i.da_volta && i.var.is_none(), i.var, i.campo.clone()) {
            (true, ..) => Some(Posicao::DaVolta),
            (_, None, _) if i.resto_de.is_some() => i.resto_de.map(Posicao::Resto),
            (_, Some(k), _) => Some(Posicao::Var(k)),
            (_, _, Some(c)) => Some(Posicao::Campo(c)),
            _ => None,
        };
        self.posicoes.extend(de_onde.map(|p| (o.no, p)));
        let fim = i.var.and_then(|k| self.vars[k].conta_fim);
        for (c, de) in i.conta.into_iter().chain(fim) {
            self.contas.push((o.no, c, de));
        }
        if let Some((k, c, de)) = i.desde {
            self.deslocadas.push((o.no, c, de, k));
        }
        if self.eh_raiz(&i) {
            self.de_grupo.insert(o.no);
        }
        let no = self.item(o.no);
        Val {
            no,
            origem: Some((o.no, Parte::Inteiro)),
            da_ponta: i.origem.clone().filter(|(_, p)| *p != Parte::Inteiro),
            medida: Medida {
                altura: Some(o.no),
                ..Default::default()
            },
            ..Default::default()
        }
    }

    /// `i - ini`, `i - ini + 1`, `altura * largura`.
    fn medir(&mut self, op: OpBin, x: &Val, y: &Val, n: Option<i64>) -> Medida {
        let largura = match (op, x.medida.largura, n) {
            (OpBin::Soma, Some((a, b, k)), Some(n)) => Some((a, b, k + n)),
            (OpBin::Sub, Some((a, b, k)), Some(n)) => Some((a, b, k - n)),
            (OpBin::Sub, None, None) => x.var.map(|fim| (y.var, fim, -1)),
            _ => None,
        };
        let mut area = None;
        if op == OpBin::Mul {
            for (h, l) in [(x, y), (y, x)] {
                if let (Some(vetor), Some((ini, fim, falta))) = (h.medida.altura, l.medida.largura)
                {
                    area = Some(self.areas.len());
                    self.areas.push(Area {
                        vetor,
                        altura: h.var,
                        ini,
                        fim,
                        falta,
                        entre: h.medida.entre,
                    });
                }
            }
        }
        Medida {
            largura,
            area,
            ..Default::default()
        }
    }

    fn conta(&mut self, op: OpBin, a: &'a Expr, b: &'a Expr) -> Val {
        let antes = std::mem::replace(&mut self.decidindo, false);
        let v = self.conta_de(op, a, b);
        self.decidindo = antes;
        v
    }

    fn conta_de(&mut self, op: OpBin, a: &'a Expr, b: &'a Expr) -> Val {
        let numero = |e: &Expr| match &e.tipo {
            ExprK::Inteiro(n) => Some(*n),
            _ => None,
        };
        self.anotar_bits(op, a, b);
        let (x, y) = (self.ler(a), self.ler(b));
        if op != OpBin::Coalescencia && self.mostrando == 0 {
            self.medidos.extend([x.no, y.no]);
        }
        if op == OpBin::Coalescencia {
            self.unir(x.no, y.no);
            return x;
        }
        let conta = match (op, numero(a), numero(b)) {
            (OpBin::Mul, Some(2), _) => y.var.map(|v| (Conta::Dobro(0), v)),
            (OpBin::Mul, _, Some(2)) => x.var.map(|v| (Conta::Dobro(0), v)),
            (OpBin::Mul, Some(k @ 3..=8), _) => y.var.map(|v| (Conta::Vezes(k, 0), v)),
            (OpBin::Mul, _, Some(k @ 3..=8)) => x.var.map(|v| (Conta::Vezes(k, 0), v)),
            (OpBin::Div | OpBin::DivInt, _, Some(k @ 3..=8)) => match &tirar(a).tipo {
                ExprK::Binaria(OpBin::Sub, z, n) => match (numero(n), self.ler(z).var) {
                    (Some(n), Some(v)) => Some((Conta::Parte(k, n), v)),
                    _ => None,
                },
                _ => None,
            },
            (OpBin::Soma, _, Some(n)) => mais(x.conta, n),
            (OpBin::Soma, Some(n), _) => mais(y.conta, n),
            (OpBin::Sub, _, Some(n)) => mais(x.conta, -n),
            (OpBin::Div | OpBin::DivInt, _, Some(2)) => match &tirar(a).tipo {
                ExprK::Binaria(OpBin::Sub, z, n) => match (numero(n), self.ler(z).var) {
                    (Some(n), Some(v)) => Some((Conta::Metade(n), v)),
                    _ => None,
                },
                _ => x.var.map(|v| (Conta::Metade(0), v)),
            },
            _ => None,
        };
        // `ini + f`, com `f` que já saiu de um dobro, e `ini + f + 1`
        let desde = match (op, x.conta, y.conta, x.desde) {
            (OpBin::Soma, None, Some((c, de)), None) => x.var.map(|k| (k, c, de)),
            (OpBin::Soma, Some((c, de)), None, _) => y.var.map(|k| (k, c, de)),
            (OpBin::Soma, _, _, Some((k, c, de))) => numero(b)
                .and_then(|n| mais(Some((c, de)), n))
                .map(|(c, de)| (k, c, de)),
            _ => None,
        };
        let da_volta = match op {
            OpBin::Resto => da_volta(a),
            // `(i + 1) % n + base` continua dando a volta; `(i + 1) % n - x`
            // é outra conta
            _ => false,
        };
        let medida = self.medir(op, &x, &y, numero(b));
        Val {
            no: self.novo(),
            medida,
            conta,
            desde,
            calculado: true,
            da_volta,
            resto_de: x.var.filter(|_| op == OpBin::Resto),
            ..Default::default()
        }
    }

    /// `m & (1 << k)`, `m | 1 << k`, `m & ~(1 << k)` e `m >> k & 1`.
    fn anotar_bits(&mut self, op: OpBin, a: &Expr, b: &Expr) {
        if !matches!(op, OpBin::BitE | OpBin::BitOu | OpBin::BitXou) {
            return;
        }
        let nome = |e: &Expr| match &tirar(e).tipo {
            ExprK::Nome(n) => Some(n.clone()),
            _ => None,
        };
        let um = |e: &Expr| matches!(tirar(e).tipo, ExprK::Inteiro(1));
        let desloca = |e: &Expr| {
            let e = match &tirar(e).tipo {
                ExprK::Unaria(OpUn::BitNao, x) => tirar(x),
                _ => tirar(e),
            };
            match &e.tipo {
                ExprK::Binaria(OpBin::DeslEsq, u, k) if um(u) => nome(k),
                _ => None,
            }
        };
        let mut achados: Vec<(&Expr, String)> = Vec::new();
        for (x, y) in [(a, b), (b, a)] {
            if let Some(k) = desloca(y) {
                achados.push((x, k));
            }
            if let (ExprK::Binaria(OpBin::DeslDir, m, k), true) = (&tirar(x).tipo, um(y)) {
                achados.extend(nome(k).map(|k| (&**m, k)));
            }
        }
        for (m, k) in achados {
            let dono = match &tirar(m).tipo {
                ExprK::Nome(n) => Some((self.funcoes[self.funcao].nome.clone(), n.clone())),
                ExprK::Membro { objeto, nome, .. } if matches!(&tirar(objeto).tipo, ExprK::Nome(n) if n == "isto") =>
                {
                    let c = self.classe.clone().unwrap_or_default();
                    Some((format!(".{c}"), nome.clone()))
                }
                _ => None,
            };
            if let Some(d) = dono {
                self.bits.entry(d).or_default().insert(k);
            }
        }
    }

    /// O que `x em c` compara com `x`: a chave, num dicionário, ou o item.
    fn onde_procura(&mut self, colecao: usize) -> usize {
        match self.nos[self.achar(colecao)].dicionario {
            true => self.indice(colecao),
            false => self.item(colecao),
        }
    }

    /// O valor que o programa usa para dizer "ninguém": `-1` e nulo (`falso`)
    /// ou zero (`verdadeiro`).
    fn nada_de(&self, e: &Expr, v: &Val) -> Option<bool> {
        match &sem_desembrulhar(e).tipo {
            ExprK::Nulo => Some(false),
            ExprK::Inteiro(0) => Some(true),
            ExprK::Unaria(OpUn::Neg, x) if matches!(x.tipo, ExprK::Inteiro(_)) => Some(false),
            ExprK::Nome(_) => self.vars[v.var?].nada,
            _ => None,
        }
    }

    fn comparar(&mut self, a: &'a Expr, resto: &'a [(OpCmp, Expr, gandr_diagnosticos::Span)]) {
        let fora = std::mem::replace(&mut self.comparando, true);
        self.comparar_cada(a, resto);
        self.comparando = fora;
    }

    /// `grupo[a] != grupo[b]` e `a == b`, com `a` e `b` do mesmo item.
    fn anotar_partes(&mut self, a: &'a Expr, b: &'a Expr, x: &Val, y: &Val) {
        let mesmo = |l: &Self, x: &Val, y: &Val| match (&x.origem, &y.origem) {
            (Some((c, p)), Some((d, q))) if p != q && l.achar(*c) == l.achar(*d) => Some(*c),
            _ => None,
        };
        self.partes_iguais.extend(mesmo(self, x, y));
        // `var p = cor[c.a]` e `var q = cor[c.b]`, comparados depois
        if let (Some((c, p)), Some((d, q)), Some((o, _)), Some((m, _))) =
            (&x.da_ponta, &y.da_ponta, &x.origem, &y.origem)
        {
            if x.var.is_some() && p != q && self.achar(*c) == self.achar(*d) {
                self.leva.push((*c, *o, *m));
            }
        }
        let casa = |e: &'a Expr| match &sem_desembrulhar(e).tipo {
            ExprK::Indice(o, i) => Some((&**o, &**i)),
            _ => None,
        };
        if let (Some((o, i)), Some((m, j))) = (casa(a), casa(b)) {
            let (i, j) = (self.ler(i), self.ler(j));
            if let Some(c) = mesmo(self, &i, &j) {
                let (o, m) = (self.ler(o).no, self.ler(m).no);
                self.leva.push((c, o, m));
            }
        }
    }

    /// A casa lida é comparada com um valor que não muda? Se ele está numa
    /// variável, só no fim se sabe: volta ela.
    fn valor_fixo(&self, e: &Expr, v: &Val) -> Option<Option<usize>> {
        match &sem_desembrulhar(e).tipo {
            ExprK::Inteiro(_)
            | ExprK::Real(_)
            | ExprK::Logico(_)
            | ExprK::Nulo
            | ExprK::Texto(_)
            | ExprK::Caractere(_) => Some(None),
            ExprK::Unaria(OpUn::Neg, x) if matches!(x.tipo, ExprK::Inteiro(_) | ExprK::Real(_)) => {
                Some(None)
            }
            ExprK::Nome(_) => v
                .var
                .filter(|&k| !self.vars[k].contador && v.origem.is_none())
                .map(Some),
            _ => None,
        }
    }

    fn comparar_cada(&mut self, a: &'a Expr, resto: &'a [(OpCmp, Expr, gandr_diagnosticos::Span)]) {
        let mut antes = a;
        for (op, b, _) in resto {
            let (x, y) = (self.ler(antes), self.ler(b));
            if matches!(op, OpCmp::Igual | OpCmp::Diferente) {
                self.anotar_partes(antes, b, &x, &y);
            }
            if !matches!(
                op,
                OpCmp::Igual
                    | OpCmp::Diferente
                    | OpCmp::Em
                    | OpCmp::NaoEm
                    | OpCmp::Contem
                    | OpCmp::NaoContem
            ) && self.mostrando == 0
            {
                for (v, outro) in [(&x, &y), (&y, &x)] {
                    // `a < n` só pergunta se a posição existe
                    if outro.origem.is_some() || outro.var.is_some_and(|k| self.vars[k].muda) {
                        self.medidos.insert(v.no);
                    }
                }
            }
            for (v, outro, fora) in [(&x, b, &y), (&y, antes, &x)] {
                if let (Some((c, Parte::Inteiro)), Some(k)) =
                    (&v.origem, self.valor_fixo(outro, fora))
                {
                    self.testadas.push((*c, k));
                }
                if let Some(zero) = self.nada_de(outro, fora) {
                    // `r >= 0` também pergunta se há alguém
                    let serve = match op {
                        OpCmp::Igual | OpCmp::Diferente => true,
                        OpCmp::Menor | OpCmp::MaiorIgual => zero,
                        _ => false,
                    };
                    let de_sinal = !matches!(op, OpCmp::Igual | OpCmp::Diferente);
                    if serve {
                        self.com_nada.push((v.no, zero && !de_sinal));
                    }
                }
            }
            for (e, v, outro, fora) in [(antes, &x, b, &y), (b, &y, antes, &x)] {
                let ExprK::Indice(o, i) = &sem_desembrulhar(e).tipo else {
                    continue;
                };
                if matches!(op, OpCmp::Igual | OpCmp::Diferente) {
                    let i = self.ler(i).var;
                    if i.is_some() && i == fora.var {
                        let o = self.ler(o).no;
                        self.comparadas_consigo.insert(o);
                    }
                }
                let _ = v;
                let nada = matches!(&outro.tipo, ExprK::Inteiro(0) | ExprK::Nulo)
                    || matches!(&outro.tipo, ExprK::Unaria(OpUn::Neg, _));
                if nada {
                    let o = self.ler(o).no;
                    self.comparadas_com_nada.insert(o);
                    let igual = matches!(op, OpCmp::Igual | OpCmp::Diferente);
                    match outro.tipo {
                        ExprK::Inteiro(_) if igual => self.comparadas_com_zero.insert(o),
                        // `dist[v] < 0` e `dist[v] >= 0`
                        ExprK::Inteiro(_) if !matches!(op, OpCmp::Menor | OpCmp::MaiorIgual) => {
                            false
                        }
                        _ => self.comparadas_com_negativo.insert(o),
                    };
                }
            }
            if matches!(
                op,
                OpCmp::Menor | OpCmp::MenorIgual | OpCmp::Maior | OpCmp::MaiorIgual
            ) {
                for e in [antes, b] {
                    if let ExprK::Membro { objeto, nome, .. } = &sem_desembrulhar(e).tipo {
                        let o = self.ler(objeto).no;
                        if let Some(c) = self.dona_de(o, nome) {
                            self.ordenam.insert((c, nome.clone()));
                        }
                    }
                }
            }
            let (filho, limite, inclui) = match op {
                OpCmp::Menor | OpCmp::MenorIgual => (&x, &y, *op == OpCmp::MenorIgual),
                OpCmp::Maior | OpCmp::MaiorIgual => (&y, &x, *op == OpCmp::MaiorIgual),
                _ => (&x, &x, false),
            };
            let conta = |v: &Val| v.conta.or_else(|| self.vars[v.var?].conta);
            if let (Some((_, de)), Some(k), None) = (conta(filho), limite.var, conta(limite)) {
                self.limites.insert((de, k, inclui));
            }
            match op {
                OpCmp::Igual | OpCmp::Diferente => {
                    // dois contadores de laço iguais são só a diagonal
                    let conta = |l: &Self, v: &Val| {
                        v.var.is_none_or(|k| l.vars[k].contador) && v.origem.is_none()
                    };
                    if !x.calculado && !y.calculado && !(conta(self, &x) && conta(self, &y)) {
                        self.unir(x.no, y.no);
                        for v in [&x, &y] {
                            self.usar(v, "igual".into());
                        }
                    }
                }
                OpCmp::Em | OpCmp::NaoEm => {
                    self.usar(&x, "contém".into());
                    let i = self.onde_procura(y.no);
                    self.unir(i, x.no);
                }
                OpCmp::Contem | OpCmp::NaoContem => {
                    self.usar(&y, "contém".into());
                    let i = self.onde_procura(x.no);
                    self.unir(i, y.no);
                }
                _ => {}
            }
            antes = b;
        }
    }

    fn chamar(&mut self, f: &'a Expr, args: &'a [Arg]) -> Val {
        let f = sem_desembrulhar(f);
        if let ExprK::Nome(n) = &f.tipo {
            if n == "escreva" {
                self.mostrando += 1;
                for a in args {
                    self.ler(&a.valor);
                }
                self.mostrando -= 1;
                return self.simples();
            }
            if let Some(ks) = self.por_nome.get(n).cloned() {
                return self.chamar_do_programa(&ks, args);
            }
            // um registro se faz sem o `novo`
            if self.classes.contains_key(n) {
                let v = self.simples();
                self.nos[v.no].classe = Some(n.clone());
                self.montar(v.no, n, args);
                return v;
            }
            let lidos: Vec<Val> = args.iter().map(|a| self.ler(&a.valor)).collect();
            let v = self.simples();
            if n == "vetor" {
                if let Some(x) = lidos.get(1) {
                    let i = self.item(v.no);
                    self.unir(i, x.no);
                }
            }
            // `minimo(v[a], v[b])` ainda é uma altura do vetor
            let altura = lidos.first().and_then(|x| x.medida.altura);
            let altura = altura.filter(|_| matches!(n.as_str(), "minimo" | "mínimo"));
            return Val {
                calculado: lidos.iter().any(|x| x.calculado),
                medida: Medida {
                    altura,
                    entre: altura.is_some(),
                    ..Default::default()
                },
                ..v
            };
        }
        let ExprK::Membro { objeto, nome, .. } = &f.tipo else {
            self.ler(f);
            for a in args {
                self.ler(&a.valor);
            }
            return self.simples();
        };
        let o = self.ler(objeto);
        // o método de uma classe do programa
        if let Some(ks) = self.por_nome.get(nome).cloned() {
            let da_classe = self.nos[self.achar(o.no)].classe.is_some()
                || self.nos[self.achar(o.no)].item.is_none();
            if da_classe {
                if ks.contains(&self.funcao) {
                    self.anotar_andada(objeto);
                }
                return self.chamar_do_programa(&ks, args);
            }
        }
        let lidos: Vec<Val> = args.iter().map(|a| self.ler(&a.valor)).collect();
        let cheio = |a: &Arg| !matches!(sem_desembrulhar(&a.valor).tipo, ExprK::Nulo);
        if nome == "adicionar" && args.first().is_some_and(cheio) {
            self.enfileiram.insert(o.no);
        }
        match nome.as_str() {
            "adicionar" | "empilhar" | "enfileirar" => self.crescem.insert(o.no),
            "inserir" | "ordenar" | "inverter" | "limpar" => self.mexidas.insert(o.no),
            n if n.starts_with("remover") || n.starts_with("desen") || n.starts_with("desem") => {
                self.mexidas.insert(o.no)
            }
            "primeiro" => self.pelo_comeco.insert(o.no),
            "ultimo" | "último" => self.pelo_fim.insert(o.no),
            _ => false,
        };
        match (nome.as_str(), lidos.as_slice()) {
            (
                "adicionar" | "enfileirar" | "empilhar" | "contem" | "contém" | "inclui" | "tem",
                [x, ..],
            )
            | ("inserir", [_, x]) => {
                self.usar(
                    x,
                    if nome.starts_with("cont") {
                        "contém"
                    } else {
                        "guarda"
                    }
                    .into(),
                );
                // numa tabela, `contem` pergunta pela chave
                let raiz = &self.nos[self.achar(o.no)];
                let dicionario = (raiz.dicionario || raiz.indice.is_some())
                    && matches!(nome.as_str(), "contem" | "contém" | "tem");
                let i = if dicionario {
                    self.indice(o.no)
                } else {
                    self.item(o.no)
                };
                self.unir(i, x.no);
                if let (ExprK::Indice(..), Some((c, Parte::Inteiro))) =
                    (&sem_desembrulhar(objeto).tipo, &x.origem)
                {
                    self.passados_adiante.push((o.no, *c));
                }
                if nome.starts_with("cont") || nome == "tem" || nome == "inclui" {
                    self.consultadas.insert(o.no);
                } else if let (ExprK::Indice(m, a), Some(b)) =
                    (&sem_desembrulhar(objeto).tipo, ponta(args))
                {
                    let (m, a, b) = (self.ler(m).no, self.ler(a).var, self.ler(b).var);
                    if let (Some(a), Some(b)) = (a, b) {
                        self.ligadas.push((m, a, b));
                    }
                } else if let ExprK::Membro { objeto: casa, .. } = &sem_desembrulhar(objeto).tipo {
                    self.anotar_ligada(casa, ponta(args));
                }
                self.simples()
            }
            ("contemChave" | "contémChave", [x]) => {
                self.usar(x, "contém".into());
                let i = self.indice(o.no);
                self.unir(i, x.no);
                self.simples()
            }
            ("indice", [x]) => {
                let (i, j) = (self.indice(o.no), self.item(o.no));
                self.unir(j, x.no);
                Val {
                    no: i,
                    ..Default::default()
                }
            }
            ("obter", [k, ..]) => {
                self.usar(k, "posição".into());
                let (i, j) = (self.indice(o.no), self.item(o.no));
                self.unir(i, k.no);
                Val {
                    no: j,
                    origem: Some((o.no, Parte::Inteiro)),
                    ..Default::default()
                }
            }
            (
                "remover" | "removerUltimo" | "removerPrimeiro" | "removerÚltimo" | "desenfileirar"
                | "desempilhar" | "primeiro" | "ultimo" | "último" | "topo" | "frente" | "espiar",
                _,
            ) => {
                let no = self.item(o.no);
                Val {
                    no,
                    origem: Some((o.no, Parte::Inteiro)),
                    ..Default::default()
                }
            }
            ("enumerar", []) => {
                let v = self.simples();
                let i = self.item(v.no);
                let (a, b) = (self.parte(i, 0), self.parte(i, 1));
                let (c, d) = (self.indice(o.no), self.item(o.no));
                self.unir(a, c);
                self.unir(b, d);
                v
            }
            (
                "copiar" | "ordenado" | "ordenar" | "invertido" | "inverter" | "filtrar" | "tomar",
                _,
            ) => {
                let v = self.simples();
                let (a, b) = (self.item(o.no), self.item(v.no));
                self.unir(a, b);
                if nome == "copiar" {
                    self.unir(o.no, v.no);
                }
                v
            }
            ("chaves", []) => {
                let v = self.simples();
                let (a, b) = (self.indice(o.no), self.item(v.no));
                self.unir(a, b);
                v
            }
            ("itens" | "pares", []) => {
                let v = self.simples();
                let i = self.item(v.no);
                let (a, b) = (self.parte(i, 0), self.parte(i, 1));
                let (c, d) = (self.indice(o.no), self.item(o.no));
                self.unir(a, c);
                self.unir(b, d);
                v
            }
            _ => self.simples(),
        }
    }

    fn chamar_do_programa(&mut self, ks: &[usize], args: &'a [Arg]) -> Val {
        let lidos: Vec<Val> = args.iter().map(|a| self.ler(&a.valor)).collect();
        let servem: Vec<usize> = ks
            .iter()
            .copied()
            .filter(|k| self.funcoes[*k].params.len() >= args.len())
            .collect();
        let mut volta = None;
        let mut conta = None;
        for &k in &servem {
            for (i, a) in lidos.iter().enumerate() {
                let p = self.funcoes[k].params[i];
                self.anotar_vinda(p, &args[i].valor);
                self.usar(a, format!("argumento {i} de {k}"));
                if self.funcoes[k].de_estrutura[i] {
                    let nome = gasto(&args[i].valor);
                    self.recebe.push((k, p, a.no, nome));
                    continue;
                }
                self.unir(self.vars[p].no, a.no);
                if do_lado(&args[i].valor) {
                    self.laterais.push(self.vars[p].no);
                }
                self.passadas.extend(a.var.map(|v| (self.funcao, v, p)));
                // a mesma função de novo, com `2 * no` ou com `pai[x]`
                if k == self.funcao {
                    self.recursivas.insert(k);
                    self.anotar_andada(&args[i].valor);
                    if let Some((c, de)) = a.conta {
                        if de == p {
                            self.andadas.push((self.vars[p].no, c));
                        }
                    }
                    if let ExprK::Indice(o, j) = &sem_desembrulhar(&args[i].valor).tipo {
                        if self.ler(j).var == Some(p) {
                            let o = self.ler(o).no;
                            self.subidas.insert(o);
                        }
                    }
                }
            }
            if let Some((c, p)) = self.funcoes[k].conta {
                conta = lidos.get(p).and_then(|a| a.var).map(|v| (c, v));
            }
            match volta {
                None => volta = Some(self.funcoes[k].volta),
                Some(v) => self.unir(v, self.funcoes[k].volta),
            }
        }
        let no = volta.unwrap_or_else(|| self.novo());
        Val {
            no,
            conta,
            chamada: servem.first().copied(),
            calculado: conta.is_some(),
            ..Default::default()
        }
    }

    // ----- conclusão --------------------------------------------------------------

    fn concluir(mut self) -> Indicios {
        // um parâmetro que sempre recebe a mesma estrutura é ela; o de uma
        // função usada com várias só empresta o que faz com ele
        let mut links: Vec<(usize, usize)> = Vec::new();
        let recebe = std::mem::take(&mut self.recebe);
        for (k, p, no, _) in &recebe {
            let nome = &self.vars[*p].nome;
            let quais: HashSet<&String> = recebe
                .iter()
                .filter(|(k2, p2, no2, n)| {
                    k2 == k
                        && p2 == p
                        && !(n == nome && self.achar(*no2) == self.achar(self.vars[*p].no))
                })
                .map(|x| &x.3)
                .collect();
            if quais.len() <= 1 {
                self.unir(self.vars[*p].no, *no);
            } else {
                links.push((self.vars[*p].no, *no));
            }
        }
        for (k, i, j) in std::mem::take(&mut self.copiadas) {
            if self.casas_escritas.contains(&k) {
                self.trocadas.push((i, j));
            }
        }
        // numa matriz que é um grafo, as linhas e as colunas são os mesmos
        // vértices em toda parte do programa
        for n in self.colecoes() {
            if let Some((RedeNoCodigo::Matriz, vertices)) = self.vizinhanca(n) {
                let pontas = self.casas.iter().filter(|c| self.achar(c.estrutura) == n);
                let pontas: Vec<usize> = pontas.flat_map(|c| [c.linha.no, c.coluna.no]).collect();
                for x in pontas.into_iter().chain(self.nos[n].indice) {
                    self.unir(x, vertices);
                }
            }
        }
        let candidatas = self.colecoes();
        let achados: BTreeSet<usize> = self.subidas.iter().map(|n| self.achar(*n)).collect();
        let na_raiz =
            |l: &Self, xs: &BTreeSet<usize>, n: usize| xs.iter().any(|x| l.achar(*x) == n);
        let fios = self.fios();
        let mut papeis: BTreeMap<usize, Papel> = BTreeMap::new();
        for &n in &candidatas {
            let raiz = |x: Option<usize>| x.map(|x| self.achar(x));
            let mut p = Papel {
                posicoes: raiz(self.nos[n].indice),
                valores: raiz(self.nos[n].item),
                ..Default::default()
            };
            for c in self.casas.iter().filter(|c| self.achar(c.estrutura) == n) {
                for (v, onde) in [(&c.linha, &mut p.linhas), (&c.coluna, &mut p.colunas)] {
                    let f = self.achar(v.no);
                    if v.var.is_some() && !onde.contains(&f) {
                        onde.push(f);
                    }
                }
            }
            if achados.contains(&n) {
                let consigo = na_raiz(&self, &self.comparadas_consigo, n);
                let une = na_raiz(&self, &self.unidas, n);
                p.sobe = consigo || une && na_raiz(&self, &self.comparadas_com_nada, n);
            }
            (p.arvore, p.ramos) = self.arvore_no_vetor(n).unzip();
            if p.arvore.is_some() {
                let daqui = |de: &usize| Some(self.achar(self.vars[*de].no)) == p.posicoes;
                let fins = self.limites.iter().filter(|(de, ..)| daqui(de));
                p.fins = fins
                    .map(|(de, k, _)| {
                        // `filho <= n` diz que a casa `n` conta; o `filho < n`
                        // ao lado dele só pergunta pelo irmão
                        let inclui = self.limites.contains(&(*de, *k, true));
                        let v = &self.vars[*k];
                        (self.funcoes[v.funcao].nome.clone(), v.nome.clone(), inclui)
                    })
                    .collect();
            } else {
                p.pedacos = self.pedacos_em_arvore(n);
            }
            p.troca = na_raiz(&self, &self.trocam, n);
            p.consulta = na_raiz(&self, &self.consultadas, n);
            // só o vetor em que o programa escolhe a casa por uma conta: o que
            // guarda os nós um depois do outro não é de baldes
            p.anda = achados.contains(&n);
            p.espera_negativo = na_raiz(&self, &self.comparadas_com_negativo, n);
            p.espera_zero =
                na_raiz(&self, &self.comparadas_com_zero, n) && !na_raiz(&self, &self.somadas, n);
            p.escrita = na_raiz(&self, &self.escritas, n);
            p.so_ganha =
                na_raiz(&self, &self.crescem, n) && !na_raiz(&self, &self.mexidas, n) && !p.escrita;
            let conta = |k: &usize| self.vars[*k].contador || self.vars[*k].conta_um;
            p.circular = self.posicoes.iter().any(|(o, de)| {
                self.achar(*o) == n
                    && match de {
                        Posicao::DaVolta => true,
                        Posicao::Resto(k) => conta(k),
                        Posicao::Var(k) => {
                            let v = &self.vars[*k];
                            v.da_volta || v.resto_de.as_ref().is_some_and(conta)
                        }
                        Posicao::Campo(c) => self.campos_da_volta.contains(c),
                    }
            });
            p.topo = self.topo_do_vetor(n);
            (p.barras, p.faixas) = self.barras(n, p.posicoes);
            p.correntes = na_raiz(&self, &self.casas_postas, n)
                && !na_raiz(&self, &self.enfileiram, n)
                && (self.nos[n]
                    .item
                    .and_then(|i| self.nos[self.achar(i)].classe.as_ref())
                    .is_some_and(|c| self.eh_elo(c))
                    || fios.iter().any(|(.., casas)| casas.contains(&n)));
            papeis.insert(n, p);
        }
        for &n in &candidatas {
            let (rede, vertices) = self.vizinhanca(n).unzip();
            let duas_vias = rede.is_some() && self.duas_vias(n);
            if let Some(p) = papeis.get_mut(&n) {
                (p.rede, p.vertices, p.duas_vias) = (rede, vertices, duas_vias);
            }
        }
        // as listas de arestas por último: elas se apoiam nos outros
        let grupos: BTreeSet<usize> = papeis
            .values()
            .filter(|p| p.sobe)
            .filter_map(|p| p.posicoes)
            .collect();
        let redes: BTreeSet<usize> = papeis.values().filter_map(|p| p.vertices).collect();
        for &n in &candidatas {
            if papeis[&n].rede.is_none() {
                // as ligações que só enchem outra rede já aparecem nela
                let (rede, vertices) = self
                    .lista_de_arestas(n, &grupos)
                    .filter(|(_, v)| !redes.contains(v))
                    .unzip();
                if let Some(p) = papeis.get_mut(&n) {
                    (p.rede, p.vertices) = (rede, vertices);
                }
            }
        }
        self.marcar_nos(&mut papeis);
        self.marcar_pontas(&mut papeis);
        for (&n, p) in &mut papeis {
            let da_rede = |x: &usize| Some(self.achar(*x)) == p.vertices;
            let comeca = |de: i64| self.comecos.iter().any(|(x, k)| *k == de && da_rede(x));
            p.do_zero = p.rede.is_some() && comeca(0) && !comeca(1);
            // `ir[no][k] == 0`: não há para onde ir
            if matches!(
                p.rede,
                Some(RedeNoCodigo::Estados | RedeNoCodigo::Vizinhos(_))
            ) {
                let dentro = self.nos[n].item.map(|i| self.achar(i));
                let com = |xs: &BTreeSet<usize>| xs.iter().any(|x| Some(self.achar(*x)) == dentro);
                p.zero_e_ninguem =
                    com(&self.comparadas_com_zero) && !com(&self.comparadas_com_negativo);
            }
        }
        // quem ficou com quem: `dono[vaga] = quem`, com `vaga` da lista de `quem`
        for &n in &candidatas {
            let Some(dentro) = papeis[&n].valores else {
                continue;
            };
            // em `gosto[r][k]` só as casas lidas dizem de quem são as linhas
            let das_casas = || {
                let mut daqui = self.casas.iter().filter(|c| self.achar(c.estrutura) == n);
                daqui.next().map(|c| self.achar(c.linha.no))
            };
            let de = papeis[&n].posicoes.or_else(das_casas);
            let (Some(de), Some(para)) = (de, self.nos[dentro].item) else {
                continue;
            };
            let para = self.achar(para);
            let livres = |f: usize| papeis.values().all(|p| p.vertices != Some(f));
            let par = |p: &Papel| {
                p.escrita
                    && (p.posicoes == Some(para) && p.valores == Some(de)
                        || p.posicoes == Some(de) && p.valores == Some(para))
            };
            if de != para
                && livres(de)
                && livres(para)
                && papeis.values().any(par)
                && !self.em_grupos(n, dentro)
            {
                if let Some(p) = papeis.get_mut(&n) {
                    (p.rede, p.vertices) = (Some(RedeNoCodigo::DoisLados), Some(para));
                    p.posicoes = Some(de);
                }
            }
        }
        // as listas de vizinhos de dentro de cada rede
        let de_rede: BTreeSet<usize> = papeis
            .iter()
            .filter(|(_, p)| p.rede.is_some())
            .filter_map(|(n, _)| self.nos[*n].item)
            .map(|i| self.achar(i))
            .collect();
        let mut ind = Indicios::default();
        for ((dono, nome), quais) in std::mem::take(&mut self.bits) {
            ind.em_bits(&dono, &nome, quais);
        }
        let numeros: BTreeMap<usize, usize> =
            papeis.into_iter().map(|(n, p)| (n, ind.papel(p))).collect();
        let mut de: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (&n, &k) in &numeros {
            de.entry(n).or_default().push(k);
        }
        for (p, a) in &links {
            let (p, a) = (self.achar(*p), self.achar(*a));
            if let Some(&k) = numeros.get(&p) {
                let v = de.entry(a).or_default();
                if !v.contains(&k) {
                    v.push(k);
                }
            }
        }
        for v in &self.vars {
            let n = self.achar(v.no);
            for &k in de.get(&n).into_iter().flatten() {
                ind.da_variavel(&self.funcoes[v.funcao].nome, &v.nome, k);
            }
            if self.nos[n].item.is_none() && self.nos[n].classe.is_none() {
                // o contador de um laço e o vizinho que ele olha não estão lá:
                // está quem saiu da fila, quem a função recebeu
                let olha = match &v.origem {
                    Some((c, Parte::Inteiro)) => {
                        let c = self.achar(*c);
                        de_rede.contains(&c)
                    }
                    Some(_) => true,
                    None => false,
                };
                let anda = !v.contador && !olha;
                let funcao = &self.funcoes[v.funcao].nome;
                ind.da_familia(funcao, &v.nome, n, anda);
                if v.contador || v.conta_um {
                    ind.so_conta(funcao, &v.nome);
                }
            }
        }
        for c in self.classes.keys() {
            let herda = |k: &(String, String)| self.dona_do_campo(c, &k.1).as_ref() == Some(&k.0);
            for (k, apaga) in self.mudam.iter().filter(|(k, _)| herda(k)) {
                ind.campo_muda(c, &k.1, *apaga);
            }
            for k in self.ordenam.iter().filter(|k| herda(k)) {
                ind.campo_ordena(c, &k.1);
            }
            for k in self.campos_da_volta.iter().filter(|k| herda(k)) {
                ind.campo_da_volta(c, &k.1);
            }
            for k in self.andados.iter().filter(|k| herda(k)) {
                ind.campo_andado(c, &k.1);
            }
            for (dona, campo, liga) in &self.pontas {
                if herda(&(dona.clone(), campo.clone())) {
                    ind.campo_ponta(c, campo, liga);
                }
            }
            for (f, dona, campo, k, x, y, mesma) in &self.costuras {
                // `novo.prox[k] = p.prox[k]` com `p.prox[k] = novo`
                let fecha = *mesma
                    && self.costuras.iter().any(|(g, d, outro, j, z, w, m)| {
                        g == f && d == dona && outro == campo && j == k && !m && z == y && w == x
                    });
                if fecha && herda(&(dona.clone(), campo.clone())) {
                    ind.campo_em_andares(c, campo);
                }
            }
            for (f, dona, campo, x, y) in &self.apontadas {
                let volta = self.apontadas.iter().any(|(g, d, outro, z, w)| {
                    g == f && d == dona && outro != campo && z == y && w == x
                });
                if volta && herda(&(dona.clone(), campo.clone())) {
                    ind.campo_em_par(c, campo);
                }
            }
        }
        for (classe, campo, casas) in &fios {
            let postas = |n: &usize| {
                let em = |xs: &BTreeSet<usize>| xs.iter().any(|x| self.achar(*x) == *n);
                em(&self.casas_postas) && !em(&self.enfileiram)
            };
            if casas.iter().any(postas) {
                ind.em_fio(classe, campo);
            }
        }
        for (classe, campo) in self.viram() {
            ind.campo_vira(classe, campo);
        }
        for (classe, filho, irmao) in self.irmaos_em_fila() {
            ind.em_irmaos(&classe, &filho, &irmao);
        }
        for ((classe, campo), n) in &self.campos {
            let raiz = &self.nos[self.achar(*n)];
            if raiz.item.is_none() && raiz.classe.is_none() {
                for c in self.classes.keys() {
                    if self.dona_do_campo(c, campo).as_ref() == Some(classe) {
                        ind.da_familia(&format!(".{c}"), campo, self.achar(*n), true);
                    }
                }
            }
            for &k in de.get(&self.achar(*n)).into_iter().flatten() {
                // o campo também é de quem herda a classe
                for c in self.classes.keys() {
                    if self.dona_do_campo(c, campo).as_ref() == Some(classe) {
                        ind.do_campo(c, campo, k);
                    }
                }
            }
        }
        ind
    }

    /// `atual.prox = antes` e `antes = atual`, ou `x.prox.prox = x`: a lista
    /// está sendo virada. Com um `novo` no lugar do `atual`, quem chega só
    /// entra na frente.
    fn viram(&self) -> Vec<(&String, &String)> {
        let vira = |(f, _, campo, x, y): &&(usize, String, String, String, String)| {
            let segue = |(k, de, soma): &(usize, usize, i64)| {
                let (v, d) = (&self.vars[*k], &self.vars[*de]);
                *soma == 0 && v.funcao == *f && v.nome == *y && d.nome == *x
            };
            *x == format!("{y}.{campo}")
                || !self.novas.contains(&(*f, x.clone())) && self.guardadas.iter().any(segue)
        };
        let viradas = self.apontadas.iter().filter(vira);
        viradas
            .map(|(_, classe, campo, ..)| (classe, campo))
            .collect()
    }

    /// `novo.irmao = pai.filho` e depois `pai.filho = novo`: quem chega entra
    /// na frente da fila dos filhos. Ou o contrário, no fim dela: `c =
    /// pai.filho`, `c = c.irmao` e `c.irmao = novo`. Numa rotação de árvore
    /// binária o primeiro também acontece, com `y` tirado do próprio `x`.
    fn irmaos_em_fila(&self) -> Vec<(String, String, String)> {
        let mut r: Vec<(String, String, String)> = Vec::new();
        for (f, classe, x, b, y, a) in &self.passadas_de_campo {
            let aponta = |x: &str, campo: &str, y: &str| {
                let mut todas = self.apontadas.iter();
                todas.any(|(g, c, n, z, w)| g == f && c == classe && n == campo && z == x && w == y)
            };
            let gira = self
                .tiradas
                .iter()
                .any(|(g, v, dono, campo)| g == f && v == y && dono == x && campo == b);
            if a != b && aponta(y, a, x) && !gira {
                r.push((classe.clone(), a.clone(), b.clone()));
            }
        }
        for (f, c, dono, a) in &self.tiradas {
            for (g, d, de, b) in &self.tiradas {
                if f != g || c != d || c != de || dono == c || a == b {
                    continue;
                }
                // `c.irmao = novo`, com `novo` que entra só ali
                let mut todas = self.apontadas.iter();
                let novo = todas.find(|(h, _, n, x, y)| {
                    let vale = !y.contains(['.', '@']) && y != dono;
                    h == f && n == b && x == c && vale
                });
                let dela = |c: &String| self.campos.contains_key(&(c.clone(), a.clone()));
                if let Some((_, classe, ..)) = novo.filter(|x| dela(&x.1)) {
                    r.push((classe.clone(), a.clone(), b.clone()));
                }
            }
        }
        // `f = no.filho`, a mesma função para `f`, e `f = f.irmao`
        for (f, c, dono, a) in &self.tiradas {
            let anda = |(g, d, de, b): &&(usize, String, String, String)| {
                f == g && c == d && c == de && dono != c && a != b
            };
            let desce = self
                .passadas
                .iter()
                .any(|(g, v, p)| g == f && self.vars[*p].funcao == *f && self.vars[*v].nome == *c);
            for (.., b) in self.tiradas.iter().filter(anda).filter(|_| desce) {
                let tem = |classe: &String, campo: &String| {
                    let chave = (classe.clone(), campo.clone());
                    self.campos.contains_key(&chave)
                };
                let donas = self.classes.keys().filter(|k| tem(k, a) && tem(k, b));
                if let [classe] = donas.collect::<Vec<_>>().as_slice() {
                    r.push(((*classe).clone(), a.clone(), b.clone()));
                }
            }
        }
        // os dois campos trocando de papel são os lados de uma árvore
        let espelho = r.clone();
        r.retain(|(c, a, b)| !espelho.iter().any(|(d, x, y)| c == d && a == y && b == x));
        r
    }

    /// `prox[i]`, `esq[i]` e `dir[i]`: a casa `i` é um nó, e o que ela guarda é
    /// o número de outro. O programa anda por elas, pergunta se ainda há
    /// alguém e refaz as ligações.
    fn marcar_nos(&self, papeis: &mut BTreeMap<usize, Papel>) {
        let mut grupos: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (&n, p) in papeis.iter() {
            let simples = self.nos[n].item.is_some_and(|i| {
                let i = &self.nos[self.achar(i)];
                i.item.is_none() && i.classe.is_none() && i.partes.is_empty()
            });
            let livre = p.rede.is_none() && p.arvore.is_none() && !p.sobe && !p.circular;
            if let (Some(f), true) = (p.posicoes.filter(|_| p.posicoes == p.valores), livre) {
                if simples && !self.nos[n].dicionario {
                    grupos.entry(f).or_default().push(n);
                }
            }
        }
        for (f, ns) in grupos {
            let outra = |p: &Papel| {
                p.vertices == Some(f) || (p.sobe || p.arvore.is_some()) && p.posicoes == Some(f)
            };
            let andam = ns.iter().filter(|n| papeis[n].anda).count();
            let religa = self
                .religadas
                .iter()
                .any(|x| ns.contains(&self.achar(*x)) && papeis[&self.achar(*x)].anda);
            let com = |qual: bool| {
                let mut daqui = self.com_nada.iter().filter(|(x, _)| self.achar(*x) == f);
                daqui.any(|(_, zero)| *zero == qual)
            };
            // `prox[k] = cabeca[qual]` com `cabeca[qual] = k`: entra na frente
            let guarda_comecos = |h: &usize| {
                let p = &papeis[&self.achar(*h)];
                p.valores == Some(f) && p.posicoes != Some(f) && p.escrita
            };
            let empilha = self
                .casas_passadas
                .iter()
                .filter(|(_, n, _, h, _)| ns.contains(&self.achar(*n)) && guarda_comecos(h))
                .any(|(f, _, k, h, qual)| {
                    self.postas.iter().any(|(g, v, onde, valor)| {
                        g == f && self.achar(*v) == self.achar(*h) && onde == qual && valor == k
                    }) && !k.is_empty()
                        && !qual.is_empty()
                });
            let (negativo, zero) = (com(false), com(true));
            let e_lista = andam > 1 || religa || empilha;
            if papeis.values().any(outra) || !(negativo || zero) || !e_lista {
                continue;
            }
            for n in ns {
                if let Some(p) = papeis.get_mut(&n) {
                    p.em_nos = true;
                    p.zero_e_ninguem = zero && !negativo;
                }
            }
        }
    }

    /// `custo[destino[a]] = custo[origem[a]] + peso[a]`, ou as duas pontas da
    /// ligação `a` numa união: uma lista de ligações com um vetor por ponta.
    fn marcar_pontas(&self, papeis: &mut BTreeMap<usize, Papel>) {
        let redes: BTreeSet<usize> = papeis.values().filter_map(|p| p.vertices).collect();
        let florestas: BTreeSet<usize> = papeis
            .values()
            .filter(|p| p.sobe)
            .filter_map(|p| p.posicoes)
            .collect();
        let serve = |n: &usize| {
            let p = &papeis[n];
            let simples = self.nos[*n].item.is_some_and(|i| {
                let i = &self.nos[self.achar(i)];
                i.item.is_none() && i.classe.is_none() && i.partes.is_empty()
            });
            p.posicoes != p.valores && p.rede.is_none() && simples && !self.nos[*n].dicionario
        };
        let ns: Vec<usize> = papeis.keys().copied().filter(serve).collect();
        let lidas = |n: usize, muda: bool| -> BTreeSet<usize> {
            let dela = self.indiretas.iter();
            let dela = dela.filter(|(c, _, m)| self.achar(*c) == n && *m == muda);
            dela.map(|(_, x, _)| self.achar(*x)).collect()
        };
        let argumentos = |n: usize| -> BTreeSet<&String> {
            let dela = self.tratos.iter();
            let dela = dela.filter(|((c, p), _)| self.achar(*c) == n && *p == Parte::Inteiro);
            let todos = dela.flat_map(|(_, t)| t);
            todos.filter(|t| t.starts_with("argumento")).collect()
        };
        // `se de[k] == aqui { onde = para[k]; }`
        let segue = |a: usize, b: usize| {
            let tem = |n: usize, como: &str| {
                self.tratos.iter().any(|((c, p), t)| {
                    self.achar(*c) == n
                        && *p == Parte::Inteiro
                        && t.iter().any(|t| t.starts_with(como))
                })
            };
            tem(a, "igual") && tem(b, "vai para")
        };
        // os valores são casas de outra estrutura: quem já foi visitado, o
        // melhor preço até ali
        let guarda_casa = |v: usize| papeis.values().any(|p| p.posicoes == Some(v));
        let mut achadas: Vec<(usize, Ponta)> = Vec::new();
        for (k, &a) in ns.iter().enumerate() {
            for &b in &ns[k + 1..] {
                let (p, q) = (&papeis[&a], &papeis[&b]);
                let (Some(e), Some(v)) = (p.posicoes, p.valores) else {
                    continue;
                };
                if q.posicoes != Some(e) || q.valores != Some(v) || redes.contains(&v) {
                    continue;
                }
                // uma casa do que os vértices guardam muda por conta da outra
                let relaxa = |de: usize, para: usize| {
                    let (l, m) = (lidas(de, false), lidas(para, true));
                    lidas(de, true).is_empty() && l.intersection(&m).next().is_some()
                };
                let par = if relaxa(a, b) {
                    Some((a, b, true))
                } else if relaxa(b, a) {
                    Some((b, a, true))
                } else if let (true, ida, vinda) = (guarda_casa(v), segue(a, b), segue(b, a)) {
                    match (ida, vinda) {
                        (true, true) => Some((a, b, false)),
                        (true, false) => Some((a, b, true)),
                        (false, true) => Some((b, a, true)),
                        _ => None,
                    }
                } else if florestas.contains(&v)
                    && !argumentos(a).is_empty()
                    && !argumentos(b).is_empty()
                {
                    Some((a, b, false))
                } else {
                    None
                };
                if let Some((de, para, dirigida)) = par {
                    let ponta = |chegada| Ponta { chegada, dirigida };
                    achadas.extend([(de, ponta(false)), (para, ponta(true))]);
                }
            }
        }
        // só duas pontas, e não três vetores de posições
        if achadas.len() == 2 {
            for (n, ponta) in achadas {
                if let Some(p) = papeis.get_mut(&n) {
                    p.ponta = Some(ponta);
                }
            }
        }
    }

    /// A variável que diz a última casa ocupada: o programa só escreve no
    /// vetor por ela, que nasce em `-1`, sobe quando entra alguém e desce
    /// quando sai.
    fn topo_do_vetor(&self, n: usize) -> Option<(String, String)> {
        let eh_topo = |k: usize| {
            let v = &self.vars[k];
            v.vazia && v.sobe && v.desce
        };
        let mut achado = None;
        for (_, de) in self.posicoes.iter().filter(|(o, _)| self.achar(*o) == n) {
            match de {
                Posicao::Var(k) if eh_topo(*k) && achado.is_none_or(|a| a == *k) => {
                    achado = Some(*k);
                }
                Posicao::Var(k) if self.vars[*k].contador => {}
                _ => return None,
            }
        }
        let v = &self.vars[achado.filter(|_| {
            let escreve = |x: &usize| self.achar(*x) == n;
            self.escritas.iter().any(escreve) && !self.somadas.iter().any(escreve)
        })?];
        Some((self.funcoes[v.funcao].nome.clone(), v.nome.clone()))
    }

    /// O programa multiplica um item do vetor pela distância entre duas
    /// posições dele: os itens são alturas, e o trecho é um retângulo.
    fn barras(&self, n: usize, posicoes: Option<usize>) -> (bool, Vec<Faixa>) {
        let da_familia = |k: usize| Some(self.achar(self.vars[k].no)) == posicoes;
        let mut faixas: Vec<Faixa> = Vec::new();
        let mut tem = false;
        for (k, a) in self.areas.iter().enumerate() {
            if self.achar(a.vetor) != n || !da_familia(a.fim) {
                continue;
            }
            tem = true;
            let Some(ini) = a.ini else { continue };
            let nome = |v: usize| self.vars[v].nome.clone();
            let funcao = &self.funcoes[self.vars[ini].funcao].nome;
            let mut por = |ini, fim, falta, altura: Option<usize>, area: Option<usize>| {
                let f = Faixa {
                    funcao: funcao.clone(),
                    ini: nome(ini),
                    fim: nome(fim),
                    falta,
                    altura: altura.map(nome),
                    area: area.map(nome),
                    entre: a.entre,
                };
                if !faixas.contains(&f) {
                    faixas.push(f);
                }
            };
            if a.altura.is_some() {
                por(ini, a.fim, a.falta, a.altura, None);
            }
            // o melhor até agora, com o começo e o fim dele
            let area = |v: usize| self.vars[v].medida.area == Some(k);
            let recebe = |de: usize| self.guardadas.iter().filter(move |g| g.1 == de);
            let guarda = self.guardadas.iter().find(|g| area(g.1) && g.2 == 0);
            if let (Some((area, ..)), Some((i, _, 0)), Some((f, _, soma))) =
                (guarda, recebe(ini).next(), recebe(a.fim).next())
            {
                por(*i, *f, a.falta - soma, None, Some(*area));
            }
        }
        (tem, faixas)
    }

    /// As variáveis e os campos que guardam uma coleção.
    fn colecoes(&self) -> Vec<usize> {
        let campos = self.campos.values().chain(self.campos_soltos.values());
        let nos = self.vars.iter().map(|v| v.no).chain(campos.copied());
        let raizes: BTreeSet<usize> = nos.map(|n| self.achar(n)).collect();
        let com_item = |n: &usize| self.nos[*n].item.is_some();
        raizes.into_iter().filter(com_item).collect()
    }

    /// O vetor é percorrido como árvore: quem está em `i` leva a `2*i + 1`.
    fn arvore_no_vetor(&self, n: usize) -> Option<(usize, usize)> {
        let posicoes = self.achar(self.nos[n].indice?);
        let daqui = self
            .contas
            .iter()
            .filter(|(o, _, de)| self.achar(*o) == n && self.achar(self.vars[*de].no) == posicoes)
            .map(|(_, c, _)| *c);
        let andando = self
            .andadas
            .iter()
            .filter(|(v, _)| self.achar(*v) == posicoes)
            .map(|(_, c)| *c);
        let contas: BTreeSet<Conta> = daqui.chain(andando).collect();
        let tem = |c: Conta| contas.contains(&c);
        if tem(Conta::Dobro(1)) && tem(Conta::Dobro(2)) || tem(Conta::Metade(1)) {
            Some((0, 2))
        } else if tem(Conta::Dobro(0)) && tem(Conta::Dobro(1))
            || tem(Conta::Metade(0)) && (tem(Conta::Dobro(0)) || tem(Conta::Dobro(1)))
        {
            Some((1, 2))
        } else {
            // `3i + 1` até `3i + 3`, ou o pai em `(i - 1) / 3`
            (3..=8)
                .find(|&k| {
                    tem(Conta::Parte(k, 1))
                        || tem(Conta::Vezes(k, 1))
                            && (tem(Conta::Vezes(k, 2)) || tem(Conta::Vezes(k, k)))
                })
                .map(|k| (0, k as usize))
        }
    }

    /// `v[ini + 2 * p + 1]` e `v[ini + 2 * p + 2]`: a árvore de um pedaço do
    /// vetor. Vale na função que desce por ela e em quem a chama com uma
    /// variável no lugar do começo e outra no do tamanho.
    fn pedacos_em_arvore(&self, n: usize) -> Vec<(String, String, String, bool)> {
        let daqui = |c: i64| {
            let ds = self.deslocadas.iter();
            ds.filter(move |(o, x, ..)| self.achar(*o) == n && *x == Conta::Dobro(c))
        };
        let mut r = Vec::new();
        for (_, _, de, ini) in daqui(1) {
            if !daqui(2).any(|(_, _, d, i)| d == de && i == ini) {
                continue;
            }
            for (d, k, _) in &self.limites {
                if d != de || k == ini {
                    continue;
                }
                let inclui = self.limites.contains(&(*d, *k, true));
                let nome = |v: usize| self.vars[v].nome.clone();
                let mut por = |f: usize, a: usize, b: usize| {
                    let x = (self.funcoes[f].nome.clone(), nome(a), nome(b), inclui);
                    if !r.contains(&x) {
                        r.push(x);
                    }
                };
                por(self.vars[*ini].funcao, *ini, *k);
                for (f, a, p) in &self.passadas {
                    if p == ini && *f != self.vars[*ini].funcao {
                        let tamanhos = self.passadas.iter();
                        let tamanhos = tamanhos.filter(|(g, _, q)| g == f && q == k);
                        tamanhos.for_each(|(_, b, _)| por(*f, *a, *b));
                    }
                }
            }
        }
        r
    }

    fn calculada(&self, n: usize) -> bool {
        self.calculadas.iter().any(|x| self.achar(*x) == n)
    }

    /// `est = ir[(est, letra)]`: o valor guardado é onde se está depois, e
    /// volta a ser uma parte da chave do próximo passo.
    fn passos_por_chave(
        &self,
        n: usize,
        chave: usize,
        valor: usize,
    ) -> Option<(RedeNoCodigo, usize)> {
        let simples = |no: usize| {
            let no = &self.nos[self.achar(no)];
            no.item.is_none() && no.classe.is_none() && no.partes.is_empty()
        };
        if !self.nos[n].dicionario || !simples(valor) {
            return None;
        }
        let daqui = self.feitas.iter();
        let mut daqui = daqui.filter(|(no, ..)| self.achar(*no) == chave);
        let (_, parte, k) = daqui.find(|(.., k)| {
            let de = self.vars[*k].origem.as_ref();
            de.is_some_and(|(c, p)| *p == Parte::Inteiro && self.achar(*c) == n)
        })?;
        (self.achar(self.vars[*k].no) == valor)
            .then(|| (RedeNoCodigo::Passos(parte.clone()), valor))
    }

    /// As listas trocam itens entre si, e a que deu fica sem eles: são grupos
    /// (os de cada cor, os de cada time), e não quem cada um alcança.
    fn em_grupos(&self, n: usize, dentro: usize) -> bool {
        let em = |xs: &BTreeSet<usize>, c: usize| xs.iter().any(|x| self.achar(*x) == c);
        let passam = |(ganha, deu): &(usize, usize)| {
            self.achar(*ganha) == dentro && self.achar(*deu) == dentro
        };
        self.passados_adiante.iter().any(passam)
            && (em(&self.mexidas, dentro) || em(&self.casas_postas, n))
    }

    /// `viz[a]` com quem `a` alcança, ou `m[a][b]` que diz se `a` alcança `b`.
    fn vizinhanca(&self, n: usize) -> Option<(RedeNoCodigo, usize)> {
        let no = &self.nos[n];
        let linhas = no.indice.map(|i| self.achar(i));
        let dentro = self.achar(no.item?);
        if let Some(achado) = linhas.and_then(|chave| self.passos_por_chave(n, chave, dentro)) {
            return Some(achado);
        }
        if let Some(rumo) = linhas.and_then(|i| self.vizinhos_em_objetos(i, dentro)) {
            return Some((RedeNoCodigo::PorObjetos(rumo), linhas?));
        }
        let item = self.achar(self.nos[dentro].item?);
        // uma coleção guardada nela mesma
        if n == dentro || dentro == item {
            return None;
        }
        let na_lista = |l: &Self, xs: &BTreeSet<usize>| xs.iter().any(|x| l.achar(*x) == n);
        let tabela = na_lista(self, &self.escritas_em_casa);
        let em_grupo =
            self.de_grupo.iter().any(|x| self.achar(*x) == n) || self.em_grupos(n, dentro);
        // o item da lista de dentro serve de posição onde `a` também serve
        for (c, parte) in &self.usadas {
            if self.achar(*c) != dentro || em_grupo || tabela {
                continue;
            }
            let quem = match parte {
                Parte::Inteiro => Some(item),
                Parte::Lugar(k) => self.nos[item].partes.get(k).copied(),
                Parte::Campo(f) => self.no_do_campo(item, f),
            };
            if quem.is_some_and(|q| Some(self.achar(q)) == linhas) {
                // `de` e `para` no mesmo objeto: vale o que não é a própria casa
                return Some((RedeNoCodigo::Vizinhos(parte.clone()), linhas?));
            }
        }
        // o valor lido da linha de `a` vira a próxima linha
        if na_lista(self, &self.passeios) && linhas.is_none_or(|l| l == item) {
            return Some((RedeNoCodigo::Estados, item));
        }
        if self.calculada(n) {
            return None;
        }
        let pares = || self.casas.iter().filter(|c| self.achar(c.estrutura) == n);
        let ligada = pares()
            .find(|c| {
                c.linha.var != c.coluna.var && self.achar(c.linha.no) == self.achar(c.coluna.no)
            })
            .map(|c| self.achar(c.linha.no));
        // `se m[a][meio]` e `se m[meio][b]`: quem chega num sai do outro
        let seguida = pares()
            .filter(|c| c.decide && c.coluna.var.is_some())
            .find(|c| {
                pares()
                    .any(|d| d.decide && d.linha.var == c.coluna.var && d.coluna.var != c.linha.var)
            })
            .map(|c| self.achar(c.coluna.no));
        // `m[a][i]` e `m[i][a]`, com `a` que não é só a conta de um laço
        let dos_dois_lados = pares()
            .filter(|c| c.linha.var.is_some_and(|a| !self.vars[a].contador))
            .find(|c| {
                pares().any(|d| {
                    d.linha.var == c.coluna.var
                        && d.linha.var.is_some()
                        && d.coluna.var == c.linha.var
                })
            })
            .map(|c| self.achar(c.linha.no));
        // `linha = m[a]` e depois `linha[b]`
        let colunas = self.nos[dentro].indice.map(|i| self.achar(i));
        let em_linhas = linhas.filter(|_| colunas == linhas);
        let vertices = ligada.or(seguida).or(em_linhas).or(dos_dois_lados)?;
        self.casa_e_ligacao(n, vertices)
            .then_some((RedeNoCodigo::Matriz, vertices))
    }

    /// `r = ruas[u]` e depois `tempo[r.vai]`, com `u` também posição de `ruas`;
    /// ou `a = alvos[nome]` e, para cada item de `a.usa`, `alvos[item]`.
    fn vizinhos_em_objetos(&self, posicoes: usize, dentro: usize) -> Option<Rumo> {
        let classe = self.nos[dentro].classe.as_ref()?;
        let campos = |c: &String| -> Vec<&'a Membro> {
            let membros = self.classes.get(c).into_iter().flat_map(|c| &c.membros);
            let de_dados = |m: &&Membro| matches!(m.k, MembroK::Campo { .. }) && !m.estatico;
            membros.filter(de_dados).collect()
        };
        let da_familia = |x: usize| self.achar(x) == posicoes;
        // o campo simples de um objeto que diz uma posição
        let campo_que_diz = |c: &String, no: usize| -> Option<Parte> {
            let mut quais = campos(c).into_iter().filter(|m| {
                let simples = matches!(&m.k, MembroK::Campo { tipo: Some(TipoAst::Nome { nome, argumentos, .. }), .. } if argumentos.is_empty() && !self.classes.contains_key(nome));
                simples && self.no_do_campo(no, m.nome()).is_some_and(da_familia)
            });
            let um = quais.next()?;
            quais
                .next()
                .is_none()
                .then(|| Parte::Campo(um.nome().to_string()))
        };
        let elo = |c: &String| -> Option<String> {
            let liga = |m: &&'a Membro| self.liga_a(c, m.nome(), c);
            let segue = campos(c)
                .into_iter()
                .find(liga)
                .filter(|_| self.eh_elo(c))?;
            Some(segue.nome().to_string())
        };
        // `tempo[r.vai]`, `visto[u]`, a fila de quem falta: alguém mais fala
        // desses números. Só a tabela de correntes falar deles é outra coisa: a
        // célula de uma planilha rala diz a coluna, e virar a planilha a usa
        // como linha
        let simples = |no: usize| {
            let no = &self.nos[self.achar(no)];
            no.item.is_none() && no.classe.is_none() && no.partes.is_empty()
        };
        let anotam = self.nos.iter().any(|x| {
            x.item.is_some_and(da_familia)
                || x.indice.is_some_and(da_familia) && x.item.is_some_and(simples)
        });
        if let Some(segue) = elo(classe).filter(|_| anotam) {
            return Some(Rumo {
                lista: None,
                segue: Some(segue),
                ponta: campo_que_diz(classe, dentro)?,
            });
        }
        let serve = |lista: usize, parte: &Parte| {
            let daqui = |(c, p): &(usize, Parte)| self.achar(*c) == lista && p == parte;
            self.usadas.iter().any(daqui)
        };
        campos(classe).into_iter().find_map(|m| {
            let lista = self.achar(self.no_do_campo(dentro, m.nome())?);
            let nome = Some(m.nome().to_string());
            if let Some(c) = self.nos[lista].classe.as_ref().filter(|c| *c != classe) {
                if !anotam {
                    return None;
                }
                return Some(Rumo {
                    lista: nome,
                    segue: Some(elo(c)?),
                    ponta: campo_que_diz(c, lista)?,
                });
            }
            let item = self.achar(self.nos[lista].item?);
            let ponta = if da_familia(item) {
                Parte::Inteiro
            } else if let Some((k, _)) = self.nos[item].partes.iter().find(|(_, x)| da_familia(**x))
            {
                Parte::Lugar(*k)
            } else {
                campo_que_diz(self.nos[item].classe.as_ref()?, item)?
            };
            serve(lista, &ponta).then_some(Rumo {
                lista: nome,
                segue: None,
                ponta,
            })
        })
    }

    /// `gols[i][j]` também tem os mesmos times nas linhas e nas colunas e não
    /// é um grafo. É ligação quando o programa só pergunta se a casa tem algo,
    /// quando ele anda pelos vértices ou quando marca por onde passou.
    fn casa_e_ligacao(&self, n: usize, vertices: usize) -> bool {
        let Some(dentro) = self.nos[n].item.map(|i| self.achar(i)) else {
            return false;
        };
        let em = |xs: &BTreeSet<usize>, c: usize| xs.iter().any(|x| self.achar(*x) == c);
        let casas = || self.casas.iter().filter(|c| self.achar(c.estrutura) == n);
        // `m[l][c]` com `(l, c)` tirado de uma lista de posições: os dois
        // números dizem a casa juntos, ninguém foi de um para o outro
        let de_um_par = |c: &Casa| match (&c.linha.origem, &c.coluna.origem) {
            (Some((x, p)), Some((y, q))) => {
                p != q
                    && *p != Parte::Inteiro
                    && *q != Parte::Inteiro
                    && self.achar(*x) == self.achar(*y)
            }
            _ => false,
        };
        // e quem anda para a casa do lado anda num mapa
        let dois_parametros = |c: &Casa| {
            let params = &self.funcoes[c.funcao].params;
            let recebida = |k: Option<usize>| k.is_some_and(|k| params.contains(&k));
            recebida(c.linha.var) && recebida(c.coluna.var)
        };
        let de_lado = self.laterais.iter().any(|x| self.achar(*x) == vertices);
        if de_lado && casas().any(|c| de_um_par(c) || dois_parametros(c)) {
            return false;
        }
        let fixo = |k: &Option<usize>| k.is_none_or(|k| !self.vars[k].muda);
        let pergunta = casas().any(|c| c.inteira)
            || self
                .testadas
                .iter()
                .any(|(c, k)| self.achar(*c) == dentro && fixo(k));
        let passa = |(m, a, b): &(usize, usize, usize)| {
            self.achar(*m) == n && self.achar(*a) == self.achar(*b)
        };
        if self.propaga.iter().any(passa) {
            return true;
        }
        let valor = self.nos[dentro].item.map(|i| self.achar(i));
        if pergunta && valor.is_some_and(|v| !em(&self.medidos, v)) {
            return true;
        }
        let anda = casas().filter(|c| !de_um_par(c)).any(|c| {
            let pontas = [(c.linha.var, c.coluna.var), (c.coluna.var, c.linha.var)];
            pontas.into_iter().any(|(k, outra)| {
                let Some(k) = k else { return false };
                let v = &self.vars[k];
                let sai_de = v.origem.as_ref().map(|(c, _)| self.achar(*c));
                let muda = |c| {
                    let de_fora = [&self.crescem, &self.mexidas, &self.trocam, &self.escritas];
                    c != dentro && de_fora.iter().any(|xs| em(xs, c))
                };
                // `desce(vizinho)`: a outra ponta vira a posição da próxima
                // chamada; em `pinta(l + 1, c)` nenhuma vira a outra
                let desce = self.recursivas.contains(&c.funcao)
                    && self.funcoes[c.funcao].params.contains(&k)
                    && self
                        .passadas
                        .iter()
                        .any(|(f, v, p)| *f == c.funcao && *p == k && Some(*v) == outra);
                !v.contador && !v.conta_um && (sai_de.is_some_and(muda) || desce)
            })
        });
        anda || self.colecoes().into_iter().filter(|c| *c != n).any(|c| {
            let raiz = |x: Option<usize>| x.map(|x| self.achar(x));
            let (posicoes, valores) = (raiz(self.nos[c].indice), raiz(self.nos[c].item));
            let marca = em(&self.perguntadas, c)
                || em(&self.comparadas_com_negativo, c)
                || posicoes == valores && em(&self.escritas, c);
            posicoes == Some(vertices) && marca
                || valores == Some(vertices) && em(&self.consultadas, c) && em(&self.crescem, c)
        })
    }

    /// `ruas[a] = novo Rua(b, km, ruas[a])` e `alvos[a].usa.adicionar(b)`: a
    /// casa `a` ficou ligada a `b`.
    fn anotar_ligada(&mut self, casa: &'a Expr, quem: Option<&'a Expr>) {
        let (ExprK::Indice(m, a), Some(quem)) = (&sem_desembrulhar(casa).tipo, quem) else {
            return;
        };
        if eh_casa(m) {
            return;
        }
        let (m, a) = (self.ler(m).no, self.ler(a).var);
        let quais: Vec<&Expr> = match &sem_desembrulhar(quem).tipo {
            ExprK::Novo { args, .. } => args.iter().map(|x| &x.valor).collect(),
            ExprK::Nome(_) => vec![quem],
            _ => return,
        };
        for b in quais {
            if let (Some(a), Some(b)) = (a, self.ler(b).var) {
                self.ligadas.push((m, a, b));
            }
        }
    }

    /// O programa liga `a` a `b` e também `b` a `a`?
    fn duas_vias(&self, n: usize) -> bool {
        let daqui: BTreeSet<(usize, usize)> = self
            .ligadas
            .iter()
            .filter(|(m, ..)| self.achar(*m) == n)
            .map(|(_, a, b)| (*a, *b))
            .collect();
        daqui
            .iter()
            .any(|(a, b)| a != b && daqui.contains(&(*b, *a)))
    }

    fn no_do_campo(&self, objeto: usize, campo: &str) -> Option<usize> {
        let classe = self.nos[objeto].classe.as_ref();
        let dona = classe.and_then(|c| self.dona_do_campo(c, campo));
        match dona {
            Some(c) => self.campos.get(&(c, campo.to_string())).copied(),
            None => self
                .campos
                .iter()
                .find(|((_, f), _)| f == campo)
                .map(|(_, n)| *n)
                .or_else(|| self.campos_soltos.get(campo).copied()),
        }
    }

    /// `(3, 4, 5)` pode ser uma ligação ou os lados de um triângulo. É ligação
    /// quando os números dizem uma casa de outra estrutura, quando o programa
    /// marca quem já viu ou quando ele anda de uma ponta para a outra.
    fn pontas_sao_vertices(
        &self,
        n: usize,
        familia: usize,
        ta: &BTreeSet<&String>,
        tb: &BTreeSet<&String>,
    ) -> bool {
        let em = |xs: &BTreeSet<usize>, c: usize| xs.iter().any(|x| self.achar(*x) == c);
        let leva = |(c, x, y): &(usize, usize, usize)| {
            self.achar(*c) == n && self.achar(*x) == self.achar(*y)
        };
        if self.leva.iter().any(leva) {
            return true;
        }
        let medida = em(&self.medidos, familia);
        let outra = |c: usize| {
            let raiz = |x: Option<usize>| x.map(|x| self.achar(x));
            let (posicoes, valores) = (raiz(self.nos[c].indice), raiz(self.nos[c].item));
            // `preco[a] + preco[b]` só consulta uma tabela; quem marca por onde
            // passou também escreve na casa da ponta
            let muda = |t: &&String| {
                let no = t.strip_prefix("muda ").and_then(|n| n.parse().ok());
                no.is_some_and(|n: usize| self.achar(n) == c)
            };
            let marca = (em(&self.perguntadas, c) || em(&self.comparadas_com_negativo, c))
                && ta.iter().chain(tb).any(muda);
            posicoes == Some(familia) && (marca || posicoes == valores)
                || valores == Some(familia) && em(&self.consultadas, c) && em(&self.crescem, c)
        };
        if self.colecoes().into_iter().any(|c| c != n && outra(c)) {
            return true;
        }
        let tem = |t: &BTreeSet<&String>, como: &str| t.iter().any(|x| x.starts_with(como));
        let segue =
            |t, u| tem(t, "igual") && (tem(u, "vai para") || tem(u, "guarda") || tem(u, "muda"));
        // `se a == b { pares += 1; }`: os dois números são comparados entre si
        if em(&self.partes_iguais, n) {
            return false;
        }
        if !medida && (segue(ta, tb) || segue(tb, ta)) {
            return true;
        }
        // só conta quantas vezes cada ponta aparece: é o grau dela, a não ser
        // que os números também procurem um preço numa tabela
        let consulta = |c: usize| {
            self.nos[c].indice.map(|x| self.achar(x)) == Some(familia)
                && !em(&self.escritas, c)
                && self.nos[c]
                    .item
                    .is_some_and(|x| em(&self.medidos, self.achar(x)))
        };
        tem(ta, "muda") && tem(tb, "muda") && !self.colecoes().into_iter().any(consulta)
    }

    /// Cada item tem duas pontas da mesma família, e as duas são usadas.
    fn lista_de_arestas(
        &self,
        n: usize,
        vertices: &BTreeSet<usize>,
    ) -> Option<(RedeNoCodigo, usize)> {
        let item = self.achar(self.nos[n].item?);
        // objetos que já se ligam uns aos outros não precisam de um número
        // para isso; e de uma sequência em que se olham as duas pontas o que
        // vale é a ordem
        let elo = self.nos[item].classe.as_ref();
        let daqui = |xs: &BTreeSet<usize>| xs.iter().any(|x| self.achar(*x) == n);
        if elo.is_some_and(|c| self.eh_elo(c)) || daqui(&self.pelo_comeco) && daqui(&self.pelo_fim)
        {
            return None;
        }
        let mut pontas: Vec<(&Parte, usize, BTreeSet<&String>)> = Vec::new();
        for ((c, parte), tratos) in &self.tratos {
            if self.achar(*c) != n {
                continue;
            }
            let quem = match parte {
                Parte::Inteiro => None,
                Parte::Lugar(k) => self.nos[item].partes.get(k).copied(),
                Parte::Campo(f) => self.no_do_campo(item, f),
            };
            let Some(quem) = quem.map(|q| self.achar(q)) else {
                continue;
            };
            match pontas.iter_mut().find(|(p, ..)| *p == parte) {
                Some((.., t)) => t.extend(tratos),
                None => pontas.push((parte, quem, tratos.iter().collect())),
            }
        }
        // na ordem em que foram declaradas, e não na do nome
        let lugar = |p: &Parte| match p {
            Parte::Campo(f) => {
                let classe = self.nos[item].classe.as_ref();
                let c = classe.and_then(|c| self.classes.get(c));
                c.and_then(|c| c.membros.iter().position(|m| m.nome() == f))
            }
            Parte::Lugar(k) => Some(*k),
            Parte::Inteiro => None,
        };
        pontas.sort_by_key(|(p, ..)| lugar(p));
        for (i, (de, a, ta)) in pontas.iter().enumerate() {
            for (para, b, tb) in &pontas[i + 1..] {
                // dois objetos não são duas posições
                let composto = self.nos[*a].classe.is_some() || self.nos[*a].item.is_some();
                if a != b || composto {
                    continue;
                }
                let contada = self.contados.iter().any(|x| self.achar(*x) == item);
                let trocada = self
                    .trocadas
                    .iter()
                    .any(|(x, y)| self.achar(*x) == *a && self.achar(*y) == *a);
                if (contada || trocada) && !vertices.contains(a) {
                    continue;
                }
                // o que se chega a mudar é aonde a ligação leva: `dist[e.fim] = ...`
                let muda = |t: &BTreeSet<&String>| t.iter().any(|x| x.starts_with("muda"));
                let (de, para) = match muda(ta) && !muda(tb) {
                    true => (para, de),
                    false => (de, para),
                };
                if !self.pontas_sao_vertices(n, *a, ta, tb) {
                    continue;
                }
                // `unir(a, b)` junta os dois grupos: não há ida nem volta
                let juntam = vertices.contains(a) && {
                    let sem_lugar = |t: &BTreeSet<&String>| -> BTreeSet<String> {
                        let sem = |x: &&String| match x.strip_prefix("argumento ") {
                            Some(r) => r.split_once(' ').map_or("", |(_, f)| f).to_string(),
                            None => x.to_string(),
                        };
                        t.iter().map(sem).collect()
                    };
                    sem_lugar(ta) == sem_lugar(tb)
                };
                let rede = RedeNoCodigo::Arestas {
                    de: (*de).clone(),
                    para: (*para).clone(),
                    dirigida: ta != tb && !juntam,
                };
                return Some((rede, *a));
            }
        }
        None
    }
}

/// `l + 1`, `c - 1`: a posição do lado.
fn do_lado(e: &Expr) -> bool {
    match &sem_desembrulhar(e).tipo {
        ExprK::Binaria(OpBin::Soma | OpBin::Sub, a, b) => {
            matches!(a.tipo, ExprK::Nome(_)) && matches!(b.tipo, ExprK::Inteiro(_))
        }
        _ => false,
    }
}

/// `i + 1`, `inicio + k`, `i - 1 + n`: um passo dado a partir de uma posição.
/// Com uma multiplicação no meio é o espalhamento de uma chave.
fn da_volta(e: &Expr) -> bool {
    fn so_soma(e: &Expr) -> bool {
        match &tirar(e).tipo {
            ExprK::Binaria(OpBin::Soma | OpBin::Sub, a, b) => so_soma(a) && so_soma(b),
            ExprK::Binaria(OpBin::Resto, a, _) => so_soma(a),
            ExprK::Binaria(..) => false,
            // o código de uma letra é um espalhamento; o tamanho, uma volta
            ExprK::Chamada { funcao, args } => {
                args.is_empty()
                    || matches!(&funcao.tipo, ExprK::Nome(n) if n == "tamanho" || n == "comprimento")
            }
            _ => true,
        }
    }
    matches!(&tirar(e).tipo, ExprK::Binaria(OpBin::Soma | OpBin::Sub, ..)) && so_soma(e)
}

/// `vez = (vez + sentido * passo) % n`: a variável anda a partir dela mesma.
fn da_volta_de(e: &Expr, nome: &str) -> bool {
    fn soma_com(e: &Expr, nome: &str) -> bool {
        match &tirar(e).tipo {
            ExprK::Binaria(OpBin::Soma | OpBin::Sub, a, b) => {
                soma_com(a, nome) || soma_com(b, nome)
            }
            ExprK::Nome(n) => n == nome,
            _ => false,
        }
    }
    matches!(&tirar(e).tipo, ExprK::Binaria(OpBin::Resto, a, _)
        if matches!(tirar(a).tipo, ExprK::Binaria(..)) && soma_com(a, nome) && !cita_codigo(a))
}

/// A conta usa o código de uma letra?
fn cita_codigo(e: &Expr) -> bool {
    match &tirar(e).tipo {
        ExprK::Binaria(_, a, b) => cita_codigo(a) || cita_codigo(b),
        ExprK::Chamada { funcao, args } => {
            !args.is_empty() && !matches!(&funcao.tipo, ExprK::Nome(n) if n == "tamanho")
        }
        _ => false,
    }
}

/// O vetor de `ordenado(xs)`, `xs.ordenado()` e `xs.invertido()`.
fn em_outra_ordem(e: &Expr) -> Option<&Expr> {
    let ExprK::Chamada { funcao, args } = &sem_desembrulhar(e).tipo else {
        return None;
    };
    let muda = |n: &str| matches!(n, "ordenado" | "invertido" | "copiar");
    match &sem_desembrulhar(funcao).tipo {
        ExprK::Nome(n) if muda(n) => args.first().map(|a| &a.valor),
        ExprK::Membro { objeto, nome, .. } if muda(nome) => Some(objeto),
        _ => None,
    }
}

/// `conta + n`, quando a conta é um dobro.
fn mais(c: Option<(Conta, usize)>, n: i64) -> Option<(Conta, usize)> {
    match c {
        Some((Conta::Dobro(k), v)) => Some((Conta::Dobro(k + n), v)),
        Some((Conta::Vezes(k, m), v)) => Some((Conta::Vezes(k, m + n), v)),
        _ => None,
    }
}

/// O tipo fala da classe em algum lugar?
pub(crate) fn cita(t: &TipoAst, classe: &str) -> bool {
    match t {
        TipoAst::Vetor(t, _) | TipoAst::Opcional(t, _) => cita(t, classe),
        TipoAst::Tupla(ts, _) => ts.iter().any(|t| cita(t, classe)),
        TipoAst::Nome {
            nome, argumentos, ..
        } => nome == classe || argumentos.iter().any(|t| cita(t, classe)),
        TipoAst::Funcao(..) => false,
    }
}

fn tirar(e: &Expr) -> &Expr {
    sem_desembrulhar(e)
}

/// O vizinho de `adicionar(b)` e de `adicionar((b, peso))`.
fn ponta(args: &[Arg]) -> Option<&Expr> {
    let e = sem_desembrulhar(&args.last()?.valor);
    match &e.tipo {
        ExprK::Tupla(xs) => xs.first(),
        _ => Some(e),
    }
}

/// Como o argumento está escrito: `ruas`, `g.viz`.
fn gasto(e: &Expr) -> String {
    match &sem_desembrulhar(e).tipo {
        ExprK::Nome(n) => n.clone(),
        ExprK::Membro { objeto, nome, .. } => format!("{}.{nome}", gasto(objeto)),
        _ => format!("@{}", e.span.inicio),
    }
}

/// A expressão lê alguma casa da estrutura escrita assim no código?
fn le_estrutura(e: &Expr, nome: &str) -> bool {
    let mut fila = vec![e];
    while let Some(x) = fila.pop() {
        if matches!(x.tipo, ExprK::Nome(_) | ExprK::Membro { .. }) && gasto(x) == nome {
            return true;
        }
        crate::lsp::refatorar::filhos(x, &mut fila);
    }
    false
}

/// A expressão lê a mesma casa que o alvo escreve?
fn contem_casa(e: &Expr, alvo: &Expr) -> bool {
    let texto = |e: &Expr| -> Option<String> {
        fn escrever(e: &Expr, s: &mut String) -> Option<()> {
            match &e.tipo {
                ExprK::Nome(n) => s.push_str(n),
                ExprK::Inteiro(n) => s.push_str(&n.to_string()),
                ExprK::Membro { objeto, nome, .. } => {
                    escrever(objeto, s)?;
                    s.push('.');
                    s.push_str(nome);
                }
                ExprK::CampoTupla(objeto, k) => {
                    escrever(objeto, s)?;
                    s.push_str(&format!(".{k}"));
                }
                ExprK::Indice(o, i) => {
                    escrever(o, s)?;
                    s.push('[');
                    escrever(i, s)?;
                    s.push(']');
                }
                ExprK::Desembrulhar(x) => escrever(x, s)?,
                _ => return None,
            }
            Some(())
        }
        let mut s = String::new();
        escrever(e, &mut s).map(|_| s)
    };
    let Some(alvo) = texto(alvo) else {
        return false;
    };
    let mut fila = vec![e];
    while let Some(x) = fila.pop() {
        if texto(x).as_deref() == Some(&alvo) {
            return true;
        }
        crate::lsp::refatorar::filhos(x, &mut fila);
    }
    false
}
