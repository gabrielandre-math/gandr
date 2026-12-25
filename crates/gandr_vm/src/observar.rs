//! Observação da execução: rastreio passo a passo, retratos da memória
//! (pilha, globais e montão) e contadores de operações.
//!
//! A máquina chama o [`Observador`] no começo de cada instrução do programa
//! (cada linha que o aluno escreveu), a cada chamada de função e a cada
//! retorno. Sem observador, o único custo é um teste por instrução.

use crate::{Fina, Txt};
use std::collections::HashMap;
use std::rc::Rc;

use gandr_bytecode::{Constante, Op, Proto};
use gandr_diagnosticos::Span;

use crate::nativo::Vista;
use crate::valor::{Iterador, Valor};
use crate::{ErroExec, Vm};
use gandr_diagnosticos::visualizar::Visualizar;

/// O que a máquina faz depois de avisar o observador.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Controle {
    Continuar,
    /// Interrompe a execução com o erro E3022.
    Parar,
}

/// Quem acompanha a execução (rastreio, depurador, cobertura, diagramas).
pub trait Observador {
    /// Uma instrução do programa vai começar; `trecho` é o trecho dela no código.
    fn passo(&mut self, vm: &Vm, trecho: Span) -> Controle;
    /// Uma função do programa foi chamada (o quadro dela já está na pilha).
    fn chamada(&mut self, _vm: &Vm, _funcao: &Proto, _argumentos: &[Valor]) {}
    /// A função do quadro mais alto devolveu `valor` (o quadro já saiu da pilha).
    fn retorno(&mut self, _vm: &Vm, _valor: &Valor) {}
    /// O coletor de ciclos liberou valores que só seguravam uns aos outros.
    fn coleta(&mut self, _vm: &Vm, _coleta: &crate::Coleta) {}
    /// Valores do programa que o observador guarda entre um passo e outro
    /// (o coletor dos objetos os marca).
    fn valores(&self) -> Vec<Valor> {
        Vec::new()
    }
    /// O programa chamou `desenhar(valor)` (o desenho em texto já foi escrito).
    fn desenho(&mut self, _vm: &Vm, _desenho: &crate::desenho::Desenho) {}
    /// O programa chamou `pausar()`.
    fn pausa(&mut self, _vm: &Vm, _trecho: Span) -> Controle {
        Controle::Continuar
    }
    /// Aconteceu um erro de execução. `tratado` diz se um `tente` vai pegá-lo;
    /// os quadros de quem falhou ainda estão na pilha.
    fn erro(&mut self, _vm: &Vm, _erro: &ErroExec, _tratado: bool) {}
    /// Mudanças de variáveis a aplicar antes da instrução que vai começar. A
    /// máquina pergunta logo depois de cada [`Observador::passo`].
    fn alteracoes(&mut self) -> Vec<Alteracao> {
        Vec::new()
    }
}

/// Uma mudança de variável pedida pelo observador (o depurador muda o valor
/// de uma variável com o programa parado).
#[derive(Debug, Clone)]
pub struct Alteracao {
    /// Quadro da pilha, contado de baixo (0 é o programa principal); `None`
    /// para uma variável global.
    pub quadro: Option<usize>,
    pub nome: Txt,
    pub valor: Valor,
}

/// Contadores de operações, sempre ligados (custam uma soma por operação).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Contadores {
    /// Instruções da máquina executadas.
    pub passos: u64,
    /// Comparações (`==`, `!=`, `<`, `<=`, `>`, `>=`).
    pub comparacoes: u64,
    /// Atribuições a variáveis, posições de vetor e campos.
    pub atribuicoes: u64,
    /// Leituras e escritas em posições de vetores, textos e dicionários.
    pub acessos: u64,
    /// Chamadas de funções e métodos escritos no programa.
    pub chamadas: u64,
    /// Vetores, dicionários, conjuntos, tuplas e objetos criados.
    pub alocacoes: u64,
    /// Trocas de dois valores de um vetor (`v[i], v[j] = v[j], v[i]` ou `trocar`).
    pub trocas: u64,
}

impl Contadores {
    /// Diferença entre dois momentos (`depois - antes`).
    pub fn desde(&self, antes: &Contadores) -> Contadores {
        Contadores {
            passos: self.passos - antes.passos,
            comparacoes: self.comparacoes - antes.comparacoes,
            atribuicoes: self.atribuicoes - antes.atribuicoes,
            acessos: self.acessos - antes.acessos,
            chamadas: self.chamadas - antes.chamadas,
            alocacoes: self.alocacoes - antes.alocacoes,
            trocas: self.trocas - antes.trocas,
        }
    }
}

/// Um valor como o retrato mostra: simples (já em texto) ou uma seta para o montão.
#[derive(Debug, Clone, PartialEq)]
pub enum Visto {
    /// Texto do valor como aparece no código (`"oi"`, `3`, `verdadeiro`, `nulo`).
    Simples { texto: String, tipo: &'static str },
    /// Seta para o objeto `id` do montão.
    Ref(u64),
}

/// Uma caixa do montão.
#[derive(Debug, Clone, PartialEq)]
pub enum Caixa {
    Vetor(Vec<Visto>),
    Tupla(Vec<Visto>),
    Conjunto(Vec<Visto>),
    Dicionario(Vec<(Visto, Visto)>),
    Objeto {
        classe: Txt,
        campos: Vec<(Txt, Visto)>,
    },
    Funcao(Txt),
    /// Um valor da biblioteca com desenho próprio (uma tabela, uma imagem).
    /// Só com [`Vm::vistas`]; sem isso ele é um texto simples.
    Nativo(Rc<NativoVisto>),
}

/// O que o retrato guarda de um valor da biblioteca.
#[derive(Debug, Clone, PartialEq)]
pub struct NativoVisto {
    pub tipo: &'static str,
    pub vista: Vista,
}

impl NativoVisto {
    /// O valor em poucas palavras (`tabela de 3 linhas`, `imagem de 4 por 4`).
    pub fn curto(&self) -> String {
        let quantos = |n: usize, um: &str, varios: &str| {
            format!("{} de {n} {}", self.tipo, if n == 1 { um } else { varios })
        };
        match &self.vista {
            Vista::Campos(_) => self.tipo.to_string(),
            Vista::Tabela { total_linhas, .. } if self.tipo == "agrupamento" => {
                quantos(*total_linhas, "grupo", "grupos")
            }
            Vista::Tabela { total_linhas, .. } => quantos(*total_linhas, "linha", "linhas"),
            Vista::Valores { total, .. } => format!("{} de {total}", self.tipo),
            Vista::Imagem {
                largura, altura, ..
            } => format!("{} de {largura} por {altura}", self.tipo),
        }
    }
}

/// Uma função guardada numa variável: o que ela recebe e o que ela lembra de
/// onde foi criada.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FuncaoVista {
    pub parametros: Vec<Txt>,
    pub guarda: Vec<(Txt, Visto)>,
    /// Um trecho do corpo dela: por ele se acha a função no código.
    pub onde: Span,
}

impl Caixa {
    pub fn tipo(&self) -> &'static str {
        match self {
            Caixa::Vetor(_) => "vetor",
            Caixa::Tupla(_) => "tupla",
            Caixa::Conjunto(_) => "conjunto",
            Caixa::Dicionario(_) => "dicionário",
            Caixa::Objeto { .. } => "objeto",
            Caixa::Funcao(_) => "função",
            Caixa::Nativo(n) => n.tipo,
        }
    }

    /// Os objetos que ela guarda.
    fn refs(&self, mut f: impl FnMut(u64)) {
        let mut ver = |v: &Visto| {
            if let Visto::Ref(id) = v {
                f(*id);
            }
        };
        match self {
            Caixa::Vetor(xs) | Caixa::Tupla(xs) | Caixa::Conjunto(xs) => xs.iter().for_each(ver),
            Caixa::Dicionario(xs) => xs.iter().for_each(|(k, v)| {
                ver(k);
                ver(v);
            }),
            Caixa::Objeto { campos, .. } => campos.iter().for_each(|(_, v)| ver(v)),
            Caixa::Funcao(_) | Caixa::Nativo(_) => {}
        }
    }

    /// Quantos valores a caixa guarda.
    pub fn casas(&self) -> usize {
        match self {
            Caixa::Vetor(xs) | Caixa::Tupla(xs) | Caixa::Conjunto(xs) => xs.len(),
            Caixa::Dicionario(xs) => 2 * xs.len(),
            Caixa::Objeto { campos, .. } => campos.len(),
            Caixa::Funcao(_) | Caixa::Nativo(_) => 0,
        }
    }
}

/// Um quadro da pilha de chamadas.
#[derive(Debug, Clone, PartialEq)]
pub struct QuadroVisto {
    pub funcao: Txt,
    /// Onde a função está agora (no quadro mais alto, a instrução atual;
    /// nos outros, a chamada que ainda não voltou).
    pub trecho: Span,
    pub variaveis: Vec<(Txt, Visto)>,
    /// O número da função que roda aqui, quando ela é um valor do montão: é
    /// por ele que se sabe por que nome ela foi chamada.
    pub valor: Option<u64>,
}

/// A memória do programa num instante.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Retrato {
    /// Do mais externo (o programa principal) ao mais interno.
    pub quadros: Vec<QuadroVisto>,
    pub globais: Vec<(Txt, Visto)>,
    /// Objetos alcançáveis pelas variáveis, em ordem de identificador.
    pub montao: Vec<(u64, Rc<Caixa>)>,
    /// Classes do montão marcadas com `@visualizar`, com a forma e os campos.
    pub visualizar: Vec<(Txt, Rc<Visualizar>)>,
    /// Destaques guardados por `destacar`: o objeto da estrutura, o rótulo e
    /// o valor destacado.
    pub destaques: Vec<(u64, Txt, Visto)>,
    /// O que o passo leu e escreveu (só na reexecução do passo a passo).
    pub usos: UsosVistos,
    /// As funções do montão, com os parâmetros e o que guardam (só com
    /// [`Vm::vistas`]).
    pub funcoes: HashMap<u64, FuncaoVista>,
    /// As classes como o código as declara (idem).
    pub classes: Rc<crate::desenho::reconhecer::Classes>,
    /// Os campos que são da classe, e não de cada objeto (idem).
    pub estaticos: Estaticos,
    /// As variáveis do bloco que a linha de antes fechou (idem).
    pub saindo: Saindo,
    /// Os objetos que só a conta de uma linha que espera segura (idem): em
    /// `juntar(ordenar(a), ordenar(b))`, o resultado de `ordenar(a)`.
    pub em_conta: EmConta,
    /// Os objetos que nenhuma variável segura ainda (idem).
    pub no_ar: NoAr,
    /// Em que ordem os objetos de classe foram criados, por identificador: o
    /// identificador só diz a ordem em que cada um foi visto.
    pub idades: Vec<(u64, u64)>,
}

/// O que uma linha pela metade tem na mão: os objetos já prontos que esperam o
/// resto dos argumentos, com a altura da chamada que os guarda, e os que a
/// chamada de dentro está montando para um campo (`g.esq = monta()`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NoAr {
    pub soltos: Vec<(u64, usize)>,
    /// O dono, o campo que espera e o objeto que a chamada de dentro monta.
    pub prometidos: Vec<(u64, Txt, u64)>,
    montao: Vec<(u64, Rc<Caixa>)>,
    idades: Vec<(u64, u64)>,
}

/// As variáveis que deixaram de existir com a última linha do bloco delas, com
/// o valor que tinham, e as caixas do montão a que só elas levam.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Saindo {
    pub variaveis: Vec<(Txt, Visto)>,
    pub montao: Vec<(u64, Rc<Caixa>)>,
    pub funcoes: HashMap<u64, FuncaoVista>,
}

/// Os objetos já calculados que esperam o resto da linha, com as caixas do
/// montão a que só eles levam.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EmConta {
    montao: Vec<(u64, Rc<Caixa>)>,
}

/// `Conta.abertas`, `Config.unica`: o nome com o da classe, o valor e as
/// caixas do montão a que só eles levam.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Estaticos {
    pub campos: Vec<(Txt, Visto)>,
    pub montao: Vec<(u64, Rc<Caixa>)>,
}

impl Retrato {
    /// Põe à vista, ao lado das variáveis de fora das funções, os campos das
    /// classes que `quais` diz (`Conta.abertas`), nessa ordem.
    pub fn com_estaticos(&mut self, quais: &[String]) {
        let e = std::mem::take(&mut self.estaticos);
        let mut algum = false;
        for q in quais {
            if let Some(x) = e.campos.iter().find(|(n, _)| **n == **q) {
                algum |= matches!(x.1, Visto::Ref(_));
                self.globais.push(x.clone());
            }
        }
        if algum {
            self.montao.extend(e.montao);
            self.montao.sort_by_key(|(id, _)| *id);
        }
    }

    /// Junta ao montão o que a conta de uma linha que espera segura.
    pub fn com_em_conta(&mut self) {
        let mut novas = std::mem::take(&mut self.em_conta.montao);
        // os nós já podem ter vindo com o desenho deles
        novas.retain(|(id, _)| self.caixa(*id).is_none());
        if !novas.is_empty() {
            self.montao.extend(novas);
            self.montao.sort_by_key(|(id, _)| *id);
        }
    }

    /// Põe de volta, na função que está rodando, as variáveis que a linha de
    /// antes ainda via. Devolve os nomes delas.
    pub fn com_saindo(&mut self) -> Vec<Txt> {
        let s = std::mem::take(&mut self.saindo);
        let nomes: Vec<Txt> = s.variaveis.iter().map(|(n, _)| n.clone()).collect();
        let Some(q) = self.quadros.last_mut().filter(|_| !nomes.is_empty()) else {
            return Vec::new();
        };
        q.variaveis.extend(s.variaveis);
        self.funcoes.extend(s.funcoes);
        if !s.montao.is_empty() {
            self.montao.extend(s.montao);
            self.montao.sort_by_key(|(id, _)| *id);
        }
        nomes
    }

    /// Põe à vista os nós prontos que a linha ainda não guardou. Os outros
    /// objetos do meio de uma conta continuam de fora.
    pub fn com_os_no_ar(&mut self) {
        let mut ar = std::mem::take(&mut self.no_ar);
        let classes = &self.classes;
        ar.soltos.retain(|(id, _)| {
            let i = ar.montao.binary_search_by_key(id, |(x, _)| *x);
            i.is_ok_and(|i| match &*ar.montao[i].1 {
                Caixa::Objeto { classe, .. } => {
                    classes.conhece(classe) && classes.tipo_da_ligacao(classe).is_some()
                }
                _ => false,
            })
        });
        let mut fila: Vec<u64> = ar.soltos.iter().map(|(id, _)| *id).collect();
        let mut chegam = std::collections::HashSet::new();
        while let Some(id) = fila.pop() {
            let Ok(i) = ar.montao.binary_search_by_key(&id, |(x, _)| *x) else {
                continue;
            };
            if chegam.insert(id) {
                ar.montao[i].1.refs(|x| fila.push(x));
            }
        }
        ar.montao.retain(|(id, _)| chegam.contains(id));
        ar.idades.retain(|(id, _)| chegam.contains(id));
        if !ar.montao.is_empty() {
            self.montao.append(&mut ar.montao);
            self.montao.sort_by_key(|(id, _)| *id);
            self.idades.append(&mut ar.idades);
            self.idades.sort_unstable();
        }
        self.no_ar = ar;
    }

    /// A caixa do montão com este número.
    pub fn caixa(&self, id: u64) -> Option<&Caixa> {
        let i = self.montao.binary_search_by_key(&id, |(x, _)| *x).ok()?;
        Some(&self.montao[i].1)
    }
}

/// As casas de uma estrutura usadas pelo passo e as que já foram usadas no
/// laço (ou na chamada) em que o programa está.
#[derive(Debug, Clone, PartialEq)]
pub struct Marcas<T> {
    pub lidas: Vec<T>,
    pub escritas: Vec<T>,
    pub passadas: Vec<T>,
}

impl<T> Default for Marcas<T> {
    fn default() -> Self {
        Marcas {
            lidas: Vec::new(),
            escritas: Vec::new(),
            passadas: Vec::new(),
        }
    }
}

impl<T> Marcas<T> {
    pub fn vazia(&self) -> bool {
        self.lidas.is_empty() && self.escritas.is_empty() && self.passadas.is_empty()
    }
}

/// Uma variável que diz uma posição da estrutura: o `i` de `v[i]`.
#[derive(Debug, Clone, PartialEq)]
pub struct Apontado {
    pub estrutura: u64,
    /// 0: posição (ou linha da matriz); 1: coluna.
    pub eixo: u8,
    pub nome: Txt,
    pub valor: i64,
}

/// O que só o modo de assistir mostra: as variáveis que dizem posição ficam à
/// vista enquanto existem, com o trecho em que o programa trabalha.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DaCena {
    pub apontados: Vec<Apontado>,
    /// Desses, os que são campo de um objeto (`topo`), e não variável.
    pub campos: Vec<(u64, Txt)>,
    /// Os que só guardam uma posição por onde outra variável passou.
    pub guardados: Vec<(u64, Txt)>,
    /// Os de fora da função que está rodando, que ela não usa.
    pub longe: Vec<(u64, Txt)>,
    /// Os campos que agora falam de outro vetor, e não do que o objeto guarda.
    pub de_outro: Vec<Txt>,
    /// As casas vazias de cada fila que dá a volta num vetor.
    pub vagas: HashMap<u64, Vec<usize>>,
    /// Os que não indexam nada: só limitam quem indexa.
    pub fracos: Vec<(u64, Txt)>,
    /// Com que índices o programa lê cada vetor, cada um pelo número dele.
    pub indices: HashMap<u64, Vec<usize>>,
    /// Os vetores que guardam uma tabela, com as casas de cada linha dela.
    pub dobras: HashMap<u64, usize>,
    /// Os vetores de textos do mesmo tamanho lidos como linha e coluna.
    pub letreiros: HashMap<u64, Letreiro>,
    /// As listas escritas no próprio `para cada`, que nenhuma variável segura.
    pub listas: Vec<ListaDaVolta>,
    /// Os limites de uma busca que não é num vetor: `a`, `b` e o meio deles.
    pub retas: Vec<Reta>,
    /// As casas que a volta de agora já percorreu (ou que uma recursão que
    /// volta atrás escolheu e ainda não desfez), de cada vetor.
    pub passadas: HashMap<u64, Vec<usize>>,
    /// O item em que está o `para cada` que percorre cada estrutura.
    pub da_vez: HashMap<u64, usize>,
    /// O trecho em uso de cada vetor (0) e das colunas de cada matriz (1);
    /// vazio quando o começo passou do fim.
    pub trechos: HashMap<(u64, u8), (i64, i64)>,
    pub letras: Vec<LetrasVistas>,
}

/// Uma grade em que cada linha é um texto: um mapa, um labirinto, um desenho.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Letreiro {
    pub lidas: Vec<(usize, usize)>,
    /// As casas que uma tabela paralela diz que já foram visitadas.
    pub passadas: Vec<(usize, usize)>,
}

/// A lista de `para cada x em [3, 1, 2]`, enquanto o laço roda.
#[derive(Debug, Clone, PartialEq)]
pub struct ListaDaVolta {
    /// O número do laço no programa.
    pub laco: usize,
    pub nome: Txt,
    pub itens: Vec<Visto>,
    pub onde: usize,
    /// A função do laço espera por outra.
    pub espera: bool,
}

/// Um intervalo de números que encolhe pela metade: os nomes e os valores do
/// começo, do fim e do meio.
#[derive(Debug, Clone, PartialEq)]
pub struct Reta {
    pub nomes: [Txt; 3],
    pub valores: [Option<Visto>; 3],
    pub espera: bool,
}

/// Um texto que a função de agora lê letra por letra.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LetrasVistas {
    /// Como o programa o chama: `t`, `isto.frase`.
    pub nome: String,
    /// Quantas letras ele tem.
    pub total: usize,
    pub marcas: Marcas<usize>,
    pub apontados: Vec<(Txt, i64)>,
    pub guardados: Vec<Txt>,
    /// Os de quem chamou, que lê o mesmo texto.
    pub longe: Vec<Txt>,
    pub trecho: Option<(i64, i64)>,
}

/// Uma variável que serve de chave ou de argumento: o `atual` de `d[atual]`,
/// de `visitados.contem(atual)` ou de `buscar(atual)`.
#[derive(Debug, Clone, PartialEq)]
pub struct Nomeada {
    /// O dicionário, conjunto, vetor ou objeto que a recebe (nenhum, numa
    /// função solta).
    pub estrutura: Option<u64>,
    pub nome: Txt,
    pub valor: Visto,
}

/// Um `para cada` aberto na função que está rodando, com o item de agora.
#[derive(Debug, Clone, PartialEq)]
pub struct Volta {
    /// A coleção percorrida, se o código a nomeia (`viz` em `para x em viz`),
    /// ou a que a deu (`d` em `para x em d[k]`, `g` em `para x em g.f(k)`).
    pub sobre: Option<u64>,
    /// O `k` de `d[k]` e de `g.f(k)`.
    pub chave: Option<Visto>,
    /// As variáveis do laço; num item desmontado (`para (v, peso) em ...`),
    /// com o lugar de cada uma nele.
    pub nomes: Vec<(Option<usize>, Txt, Visto)>,
}

/// Um texto percorrido por posição ou por `para letra em t`.
#[derive(Debug, Clone, PartialEq)]
pub struct TextoVisto {
    /// Como o programa o chama: `t`, `isto.frase`.
    pub nome: String,
    pub letras: Vec<String>,
    pub marcas: Marcas<usize>,
    /// As variáveis que dizem uma posição (`i`, `j`), com o valor de agora.
    pub apontados: Vec<(Txt, i64)>,
}

/// Os usos de um passo, com os números dos objetos do retrato.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UsosVistos {
    /// Posições dos vetores (as linhas de uma matriz são vetores).
    pub casas: HashMap<u64, Marcas<usize>>,
    /// Chaves dos dicionários e valores dos conjuntos.
    pub chaves: HashMap<u64, Marcas<Visto>>,
    /// Objetos que tiveram um campo lido ou escrito.
    pub objetos: Marcas<u64>,
    /// Os campos de cada objeto lidos (`falso`) ou escritos (`verdadeiro`)
    /// pelo passo.
    pub campos: HashMap<u64, Vec<(Txt, bool)>>,
    pub apontados: Vec<Apontado>,
    pub nomeadas: Vec<Nomeada>,
    pub voltas: Vec<Volta>,
    /// As casas lidas de cada vetor na ordem em que o passo as leu, quando
    /// foi mais de uma: o caminho de uma sondagem ou de uma busca.
    pub sequencias: HashMap<u64, Vec<usize>>,
    /// Os textos que a função percorre letra por letra.
    pub textos: Vec<TextoVisto>,
    /// A linha que rodou comparou um valor da estrutura.
    pub comparou: bool,
    /// O passo usou casas demais para mostrar todas.
    pub demais: bool,
    pub cena: DaCena,
}

/// Dá números pequenos e estáveis aos objetos entre um retrato e outro.
///
/// Os objetos de classe guardam também o número pela ordem de criação, que
/// é o mesmo em toda reexecução do programa: com [`Numeracao::continuar`],
/// uma reexecução mostra os objetos com os mesmos números da anterior.
#[derive(Debug, Default)]
pub struct Numeracao {
    ids: HashMap<usize, u64>,
    objetos: HashMap<u64, u64>,
    /// O endereço (ou o número de criação, nos objetos de classe) de cada
    /// número dado: o caminho de volta.
    lugares: HashMap<u64, u64>,
    proximo: u64,
    /// Uma referência fraca a cada valor numerado: enquanto a numeração
    /// existir, o endereço não volta para outro valor (que herdaria o número).
    presos: Vec<Preso>,
}

/// O que segura um endereço já numerado. Tuplas e funções sem capturas não
/// passam pelo coletor, mas também não podem ceder o endereço a outro valor.
#[derive(Debug)]
#[allow(dead_code)] // os campos só seguram o endereço; ninguém os lê
enum Preso {
    Coletavel(crate::coletor::Fraca),
    Tupla(crate::fina::FinaFraca<Valor>),
    Funcao(std::rc::Weak<crate::valor::Closure>),
    Nativo(std::rc::Weak<Box<dyn crate::nativo::ValorNativo>>),
}

impl Numeracao {
    /// O número já dado ao valor neste endereço, se algum retrato o mostrou.
    pub fn numero(&self, endereco: usize) -> Option<u64> {
        self.ids.get(&endereco).copied()
    }

    /// O endereço da caixa `id` ou, se ela é um objeto de classe, o número de
    /// criação dele.
    pub fn lugar(&self, id: u64) -> Option<u64> {
        self.lugares.get(&id).copied()
    }

    /// O número do objeto de classe com este número de criação.
    pub fn do_objeto(&self, criacao: u64) -> Option<u64> {
        self.objetos.get(&criacao).copied()
    }

    /// Uma numeração para outra execução do mesmo programa: os objetos de
    /// classe já vistos mantêm os números; os endereços recomeçam.
    pub fn continuar(&self) -> Numeracao {
        Numeracao {
            ids: HashMap::new(),
            objetos: self.objetos.clone(),
            lugares: HashMap::new(),
            proximo: self.proximo,
            presos: Vec::new(),
        }
    }

    /// `criacao` é o número de criação de um objeto de classe.
    fn id(&mut self, endereco: usize, v: &Valor, criacao: Option<u64>) -> u64 {
        // Um objeto de classe é achado pelo número de criação: o monte
        // reaproveita o lugar de um objeto varrido para o próximo, e o
        // endereço passa a ser do objeto novo.
        if let Some(c) = criacao {
            if let Some(&n) = self.objetos.get(&c) {
                self.ids.insert(endereco, n);
                self.lugares.insert(n, c);
                return n;
            }
        } else if let Some(id) = self.ids.get(&endereco) {
            return *id;
        }
        let n = match criacao.and_then(|c| self.objetos.get(&c)) {
            Some(n) => *n,
            None => {
                self.proximo += 1;
                if let Some(c) = criacao {
                    self.objetos.insert(c, self.proximo);
                }
                self.proximo
            }
        };
        self.ids.insert(endereco, n);
        self.lugares.insert(n, criacao.unwrap_or(endereco as u64));
        if let Some(f) = crate::coletor::Fraca::de(v) {
            self.presos.push(Preso::Coletavel(f));
        } else if let Valor::Tupla(t) = v {
            self.presos.push(Preso::Tupla(Fina::rebaixar(t)));
        } else if let Valor::Funcao(f) = v {
            self.presos.push(Preso::Funcao(Rc::downgrade(f)));
        } else if let Valor::Nativo(n) = v {
            self.presos.push(Preso::Nativo(Rc::downgrade(n)));
        }
        n
    }
}

fn endereco<T: ?Sized>(r: &Rc<T>) -> usize {
    Rc::as_ptr(r) as *const u8 as usize
}

impl Vm {
    /// Trecho do código que está executando agora (a última chamada feita).
    pub fn trecho_atual(&self) -> Span {
        self.span_atual
    }

    /// Quantos quadros há na pilha de chamadas.
    pub fn profundidade(&self) -> usize {
        self.quadros.len()
    }

    /// Nomes das funções na pilha, da mais externa à mais interna.
    pub fn funcoes_na_pilha(&self) -> Vec<Txt> {
        self.quadros
            .iter()
            .map(|q| q.closure.proto.nome.clone())
            .collect()
    }

    /// Fotografa a memória visível agora: quadros com as variáveis que
    /// existem neste ponto do código, globais declaradas e o montão alcançável.
    /// Muda o valor de uma variável viva (local de um quadro ou global).
    pub fn alterar(&mut self, a: &Alteracao) -> Result<(), String> {
        let lugar = match a.quadro {
            Some(k) => {
                let total = self.quadros.len();
                let q = self.quadros.get(k).ok_or("esse quadro já saiu da pilha")?;
                let p = &q.closure.proto;
                let pos = if k + 1 == total {
                    q.ip
                } else {
                    q.ip.saturating_sub(1)
                } as u32;
                let slot = p
                    .nomes_locais
                    .iter()
                    .enumerate()
                    .position(|(slot, nome)| {
                        let (ini, fim) = p.vida.get(slot).copied().unwrap_or((u32::MAX, u32::MAX));
                        **nome == *a.nome && ini != u32::MAX && pos >= ini && pos < fim
                    })
                    .ok_or_else(|| format!("não há variável `{}` neste ponto", a.nome))?;
                let i = q.base + slot;
                self.pilha.get_mut(i).ok_or("posição fora da pilha")?
            }
            None => {
                let i = self
                    .nomes_globais
                    .iter()
                    .position(|n| n.as_deref() == Some(&*a.nome))
                    .ok_or_else(|| format!("não há variável global `{}`", a.nome))?;
                self.globais.get_mut(i).ok_or("global ainda não criada")?
            }
        };
        match lugar {
            Valor::Celula(c) => *c.borrow_mut() = a.valor.clone(),
            v => *v = a.valor.clone(),
        }
        Ok(())
    }

    pub fn retrato(&self, numeracao: &mut Numeracao) -> Retrato {
        let mut r = Retrato::default();
        let mut pendentes: Vec<(u64, Valor)> = Vec::new();
        let mut classes: Vec<Rc<crate::valor::ClasseRt>> = Vec::new();
        let total = self.quadros.len();
        for (k, q) in self.quadros.iter().enumerate() {
            let p = &q.closure.proto;
            // No quadro mais alto, `ip` é a próxima instrução; nos outros, a
            // instrução depois da chamada.
            let pos = if k + 1 == total {
                q.ip
            } else {
                q.ip.saturating_sub(1)
            } as u32;
            let trecho = p
                .spans
                .get(if k + 1 == total {
                    q.ip
                } else {
                    q.ip.saturating_sub(1)
                })
                .copied()
                .unwrap_or_default();
            let mut variaveis = Vec::new();
            for (slot, nome) in p.nomes_locais.iter().enumerate() {
                if nome.is_empty() || nome.starts_with('(') {
                    continue;
                }
                let (ini, fim) = p.vida.get(slot).copied().unwrap_or((u32::MAX, u32::MAX));
                if ini == u32::MAX || pos < ini || pos >= fim {
                    continue;
                }
                let Some(v) = self.pilha.get(q.base + slot) else {
                    continue;
                };
                let v = desembrulhar(v);
                if matches!(v, Valor::Ausente) {
                    continue;
                }
                let visto = self.ver(&v, numeracao, &mut pendentes);
                variaveis.push((nome.clone(), visto));
            }
            r.quadros.push(QuadroVisto {
                funcao: p.nome.clone(),
                trecho,
                variaveis,
                valor: None,
            });
        }
        for (i, nome) in self.nomes_globais.iter().enumerate() {
            let Some(nome) = nome else { continue };
            let Some(v) = self.globais.get(i) else {
                continue;
            };
            let v = desembrulhar(v);
            if let (true, Valor::Classe(c)) = (self.vistas, &v) {
                classes.push(c.clone());
            }
            // as funções e classes que o programa declara não são variáveis;
            // as que ele guardou numa (`var f = dobro`), sim
            if matches!(v, Valor::Funcao(_) | Valor::Classe(_) | Valor::Nativa(_))
                && !self.variaveis_globais.contains(nome)
            {
                continue;
            }
            if matches!(v, Valor::Ausente) {
                continue;
            }
            let visto = self.ver(&v, numeracao, &mut pendentes);
            r.globais.push((nome.clone(), visto));
        }
        if self.vistas {
            self.funcoes_vistas(&mut pendentes, numeracao, &mut r.funcoes);
        }
        r.montao = self.caixas(pendentes, numeracao, &mut r.visualizar);
        let objetos = r.montao.iter();
        let objetos = objetos.filter(|(_, c)| matches!(**c, Caixa::Objeto { .. }));
        let com_idade = objetos.filter_map(|(id, _)| Some((*id, numeracao.lugar(*id)?)));
        r.idades = com_idade.collect();
        for (visto, q) in r.quadros.iter_mut().zip(&self.quadros) {
            visto.valor = numeracao.numero(endereco(&q.closure));
        }
        r.destaques = self.destaques_vistos(numeracao);
        if self.vistas {
            r.em_conta = self.em_conta(&r.montao, numeracao, &mut r.visualizar);
            r.no_ar = self.no_ar(&r.montao, numeracao, &mut r.visualizar);
        }
        if classes.iter().any(|c| !c.estaticos.borrow().is_empty()) {
            r.estaticos = self.estaticos(&classes, &r.montao, numeracao, &mut r.visualizar);
        }
        r
    }

    /// O que a linha de cada chamada que espera já calculou e ainda não usou:
    /// está na pilha, depois das variáveis dela.
    fn em_conta(
        &self,
        montao: &[(u64, Rc<Caixa>)],
        numeracao: &mut Numeracao,
        visualizar: &mut Vec<(Txt, Rc<Visualizar>)>,
    ) -> EmConta {
        /// Uma recursão funda guarda muitos; bastam os de perto.
        const DE_PERTO: usize = 24;
        let mut pendentes = Vec::new();
        for q in self.quadros.windows(2).rev().take(DE_PERTO) {
            let de = q[0].base + q[0].closure.proto.nlocais as usize;
            let conta = self.pilha.get(de..q[1].base).unwrap_or_default();
            for v in conta {
                if matches!(v, Valor::Objeto(_)) {
                    self.ver(v, numeracao, &mut pendentes);
                }
            }
        }
        // o gerador que um `para cada` percorre sem nenhum nome: parado, é a função que espera
        for (k, q) in self.quadros.iter().enumerate() {
            let ate = self.quadros.get(k + 1).map_or(self.pilha.len(), |p| p.base);
            for v in self.pilha.get(q.base..ate).unwrap_or_default() {
                let Valor::Iter(it) = v else { continue };
                // o que está rodando agora já tem o quadro dele
                let Ok(it) = it.try_borrow() else { continue };
                if let Iterador::Objeto(x @ Valor::Objeto(o)) = &*it {
                    if self.guarda_do_gerador(o).is_some() {
                        self.ver(x, numeracao, &mut pendentes);
                    }
                }
            }
        }
        let mut novas = self.caixas(pendentes, numeracao, visualizar);
        novas.retain(|(id, _)| montao.binary_search_by_key(id, |(x, _)| *x).is_err());
        EmConta { montao: novas }
    }

    /// Os objetos que só a conta de uma linha segura: ficam na pilha depois das
    /// variáveis da função, até a linha usar todos.
    fn no_ar(
        &self,
        montao: &[(u64, Rc<Caixa>)],
        numeracao: &mut Numeracao,
        visualizar: &mut Vec<(Txt, Rc<Visualizar>)>,
    ) -> NoAr {
        let mut ar = NoAr::default();
        let mut pendentes = Vec::new();
        let total = self.quadros.len();
        for (k, q) in self.quadros.iter().enumerate() {
            let p = &q.closure.proto;
            let de = q.base + (p.nlocais as usize).max(p.aridade as usize);
            let dentro = self.quadros.get(k + 1);
            // o que vem depois é da chamada de dentro, com ela mesma antes
            let ate = dentro.map_or(self.pilha.len(), |d| d.base.saturating_sub(1));
            for v in self.pilha.get(de..ate).into_iter().flatten() {
                if !matches!(v, Valor::Objeto(o) if o.variante.is_none()) {
                    continue;
                }
                if let Visto::Ref(id) = self.ver(v, numeracao, &mut pendentes) {
                    if montao.binary_search_by_key(&id, |(x, _)| *x).is_err()
                        && !ar.soltos.iter().any(|(x, _)| *x == id)
                    {
                        ar.soltos.push((id, k));
                    }
                }
            }
            let (Some(d), Some(Op::GuardaNome(c)), Some(Valor::Objeto(dono))) = (
                dentro,
                p.codigo.get(q.ip),
                self.pilha.get(ate.wrapping_sub(1)),
            ) else {
                continue;
            };
            let Some(Constante::Texto(campo)) = p.constantes.get(*c as usize) else {
                continue;
            };
            // a variável da chamada de dentro que guarda o que ela monta
            let pd = &d.closure.proto;
            let pos = if k + 2 == total {
                d.ip
            } else {
                d.ip.saturating_sub(1)
            } as u32;
            let mut dela = pd.nomes_locais.iter().enumerate().filter_map(|(i, nome)| {
                let (ini, fim) = pd.vida.get(i).copied().unwrap_or((u32::MAX, u32::MAX));
                if i < pd.aridade as usize || nome.is_empty() || pos < ini || pos >= fim {
                    return None;
                }
                match desembrulhar(self.pilha.get(d.base + i)?) {
                    v @ Valor::Objeto(_) => Some(v),
                    _ => None,
                }
            });
            // no construtor, o que se monta é o próprio objeto
            let achado = match &d.construcao {
                Some(v) => Some(v.clone()),
                None => dela.next().filter(|_| dela.next().is_none()),
            };
            if let Some(v) = achado {
                let dono = self.ver(&Valor::Objeto(dono.clone()), numeracao, &mut Vec::new());
                let monta = self.ver(&v, numeracao, &mut Vec::new());
                if let (Visto::Ref(a), Visto::Ref(b)) = (dono, monta) {
                    ar.prometidos.push((a, Txt::from(&**campo), b));
                }
            }
        }
        if !ar.soltos.is_empty() {
            ar.montao = self.caixas(pendentes, numeracao, visualizar);
            ar.montao
                .retain(|(id, _)| montao.binary_search_by_key(id, |(x, _)| *x).is_err());
            let ids = ar.montao.iter().map(|(id, _)| *id);
            ar.idades = ids
                .filter_map(|id| Some((id, numeracao.lugar(id)?)))
                .collect();
        }
        ar
    }

    /// O que uma função guarda também tem caixa no montão.
    fn funcoes_vistas(
        &self,
        pendentes: &mut Vec<(u64, Valor)>,
        numeracao: &mut Numeracao,
        funcoes: &mut HashMap<u64, FuncaoVista>,
    ) {
        let mut k = 0;
        let mut vistas = std::collections::HashSet::new();
        // a que está rodando sem estar guardada em lugar nenhum, `compor(f, g)(10)`,
        // não tem caixa, mas o que ela lembra continua valendo
        for q in &self.quadros {
            if &*q.closure.proto.nome != "anônima" || q.closure.capturas.is_empty() {
                continue;
            }
            let v = Valor::Funcao(q.closure.clone());
            let id = numeracao.id(endereco(&q.closure), &v, None);
            if vistas.insert(id) {
                let vista = self.funcao_vista(&q.closure, numeracao, pendentes);
                funcoes.insert(id, vista);
            }
        }
        while k < pendentes.len() {
            let (id, v) = pendentes[k].clone();
            k += 1;
            // e as que moram numa lista, num dicionário ou num campo
            let mut guardadas: Vec<Valor> = Vec::new();
            let mut olhar = |e: &Valor| {
                if closure_de(e).is_some() {
                    guardadas.push(e.clone());
                }
            };
            match &v {
                Valor::Vetor(x) => x.borrow().iter().take(FUNCOES).for_each(&mut olhar),
                Valor::Dicionario(x) => {
                    let d = x.borrow();
                    d.entradas.iter().take(FUNCOES).for_each(|(_, e)| olhar(e));
                }
                Valor::Objeto(x) => x.campos.borrow().iter().for_each(&mut olhar),
                _ => {}
            }
            for e in &guardadas {
                self.ver(e, numeracao, pendentes);
            }
            let Some(f) = closure_de(&v) else { continue };
            if vistas.insert(id) {
                let vista = self.funcao_vista(&f, numeracao, pendentes);
                funcoes.insert(id, vista);
            }
        }
    }

    /// A instrução em que a função que está rodando parou.
    pub fn instrucao(&self) -> u32 {
        self.quadros.last().map_or(0, |q| q.ip as u32)
    }

    /// As variáveis da função que está rodando que existiam na instrução
    /// `antes` e já não existem, do bloco de fora para o de dentro. O lugar
    /// delas na pilha só é usado de novo quando o bloco recomeça.
    pub fn saindo(&self, antes: u32) -> Vec<(Txt, Valor)> {
        let Some(q) = self.quadros.last() else {
            return Vec::new();
        };
        let p = &q.closure.proto;
        let agora = q.ip as u32;
        let vive = |slot: usize, pos: u32| {
            let (ini, fim) = p.vida.get(slot).copied().unwrap_or((u32::MAX, u32::MAX));
            ini != u32::MAX && pos >= ini && pos < fim
        };
        let mut saem: Vec<(Txt, Valor)> = Vec::new();
        for (slot, nome) in p.nomes_locais.iter().enumerate() {
            if nome.is_empty() || nome.starts_with('(') || !vive(slot, antes) || vive(slot, agora) {
                continue;
            }
            // uma variável de fora com o mesmo nome voltou a valer
            let outra = |(k, n): (usize, &Txt)| n == nome && vive(k, agora);
            if p.nomes_locais.iter().enumerate().any(outra) {
                continue;
            }
            match self.pilha.get(q.base + slot).map(desembrulhar) {
                None | Some(Valor::Ausente) => {}
                Some(v) => {
                    saem.retain(|(n, _)| n != nome);
                    saem.push((nome.clone(), v));
                }
            }
        }
        saem
    }

    /// Guarda no retrato as variáveis de [`Vm::saindo`].
    pub fn com_as_que_saem(
        &self,
        saem: &[(Txt, Valor)],
        r: &mut Retrato,
        numeracao: &mut Numeracao,
    ) {
        let mut pendentes = Vec::new();
        let ver = |(n, v): &(Txt, Valor)| (n.clone(), self.ver(v, numeracao, &mut pendentes));
        r.saindo.variaveis = saem.iter().map(ver).collect();
        self.funcoes_vistas(&mut pendentes, numeracao, &mut r.saindo.funcoes);
        let mut novas = self.caixas(pendentes, numeracao, &mut r.visualizar);
        novas.retain(|(id, _)| r.montao.binary_search_by_key(id, |(x, _)| *x).is_err());
        r.saindo.montao = novas;
    }

    fn estaticos(
        &self,
        classes: &[Rc<crate::valor::ClasseRt>],
        montao: &[(u64, Rc<Caixa>)],
        numeracao: &mut Numeracao,
        visualizar: &mut Vec<(Txt, Rc<Visualizar>)>,
    ) -> Estaticos {
        let mut pendentes = Vec::new();
        let mut campos = Vec::new();
        for c in classes {
            let valores = c.estaticos.borrow();
            let mut nomes: Vec<&Txt> = valores.keys().collect();
            nomes.sort_unstable();
            for n in nomes {
                let v = desembrulhar(&valores[n]);
                if !matches!(v, Valor::Ausente | Valor::Funcao(_) | Valor::Nativa(_)) {
                    let visto = self.ver(&v, numeracao, &mut pendentes);
                    campos.push((Txt::from(format!("{}.{n}", c.nome)), visto));
                }
            }
        }
        // o gerador que um `para cada` percorre sem nenhum nome: parado, é a função que espera
        for (k, q) in self.quadros.iter().enumerate() {
            let ate = self.quadros.get(k + 1).map_or(self.pilha.len(), |p| p.base);
            for v in self.pilha.get(q.base..ate).unwrap_or_default() {
                let Valor::Iter(it) = v else { continue };
                // o que está rodando agora já tem o quadro dele
                let Ok(it) = it.try_borrow() else { continue };
                if let Iterador::Objeto(x @ Valor::Objeto(o)) = &*it {
                    if self.guarda_do_gerador(o).is_some() {
                        self.ver(x, numeracao, &mut pendentes);
                    }
                }
            }
        }
        let mut novas = self.caixas(pendentes, numeracao, visualizar);
        novas.retain(|(id, _)| montao.binary_search_by_key(id, |(x, _)| *x).is_err());
        Estaticos {
            campos,
            montao: novas,
        }
    }

    /// Dá a cada valor o número que ele tinha em `antes`, o retrato deste
    /// mesmo instante numa execução anterior do programa. Os objetos de classe
    /// já se acham pela ordem de criação; um vetor, só pelo caminho que leva
    /// a ele. Vale chamar antes do primeiro retrato com esta `numeracao`.
    pub fn renumerar(&self, antes: &Retrato, numeracao: &mut Numeracao) {
        let mut desta = numeracao.continuar();
        let agora = self.retrato(&mut desta);
        let mut pares: Vec<(u64, u64)> = Vec::new();
        let mut feitos: HashMap<u64, u64> = HashMap::new();
        let mut dados = std::collections::HashSet::new();
        fn par(pares: &mut Vec<(u64, u64)>, a: &Visto, b: &Visto) {
            if let (Visto::Ref(a), Visto::Ref(b)) = (a, b) {
                pares.push((*a, *b));
            }
        }
        fn nomeados(pares: &mut Vec<(u64, u64)>, a: &[(Txt, Visto)], b: &[(Txt, Visto)]) {
            for ((m, x), (n, y)) in a.iter().zip(b) {
                if m == n {
                    par(pares, x, y);
                }
            }
        }
        for (a, b) in agora.quadros.iter().zip(&antes.quadros) {
            nomeados(&mut pares, &a.variaveis, &b.variaveis);
        }
        nomeados(&mut pares, &agora.globais, &antes.globais);
        while let Some((novo, velho)) = pares.pop() {
            if feitos.contains_key(&novo) || !dados.insert(velho) {
                continue;
            }
            feitos.insert(novo, velho);
            if let (Some(a), Some(b)) = (agora.funcoes.get(&novo), antes.funcoes.get(&velho)) {
                nomeados(&mut pares, &a.guarda, &b.guarda);
            }
            match (agora.caixa(novo), antes.caixa(velho)) {
                (Some(Caixa::Vetor(a)), Some(Caixa::Vetor(b)))
                | (Some(Caixa::Tupla(a)), Some(Caixa::Tupla(b)))
                | (Some(Caixa::Conjunto(a)), Some(Caixa::Conjunto(b))) => {
                    for (x, y) in a.iter().zip(b) {
                        par(&mut pares, x, y);
                    }
                }
                (Some(Caixa::Dicionario(a)), Some(Caixa::Dicionario(b))) => {
                    for ((c, x), (d, y)) in a.iter().zip(b) {
                        par(&mut pares, c, d);
                        par(&mut pares, x, y);
                    }
                }
                (Some(Caixa::Objeto { campos: a, .. }), Some(Caixa::Objeto { campos: b, .. })) => {
                    nomeados(&mut pares, a, b)
                }
                _ => {}
            }
        }
        // os objetos de classe têm o número pela ordem de criação
        let de_classe: std::collections::HashSet<u64> = desta.objetos.values().copied().collect();
        for (endereco, novo) in &desta.ids {
            if let Some(velho) = feitos.get(novo).filter(|_| !de_classe.contains(novo)) {
                numeracao.ids.insert(*endereco, *velho);
                numeracao.lugares.insert(*velho, *endereco as u64);
            }
        }
        numeracao.presos.append(&mut desta.presos);
    }

    /// Os parâmetros da função e as variáveis de fora que ela guarda.
    fn funcao_vista(
        &self,
        f: &crate::valor::Closure,
        numeracao: &mut Numeracao,
        pendentes: &mut Vec<(u64, Valor)>,
    ) -> FuncaoVista {
        let p = &f.proto;
        let parametros = p.nomes_locais.iter().take(p.aridade as usize);
        let nomes = self.nomes_das_capturas(p);
        FuncaoVista {
            parametros: parametros
                .filter(|n| !n.is_empty() && !n.starts_with('('))
                .cloned()
                .collect(),
            guarda: f
                .capturas
                .iter()
                .zip(nomes)
                .filter(|(_, n)| !n.is_empty() && !n.starts_with('('))
                .map(|(c, n)| {
                    let v = c.borrow().clone();
                    (n, self.ver(&v, numeracao, pendentes))
                })
                .collect(),
            // (o corpo que começa num `se` abre com instruções sem lugar no código)
            onde: p
                .spans
                .iter()
                .find(|s| s.fim > s.inicio)
                .copied()
                .unwrap_or_default(),
        }
    }

    /// Os nomes das variáveis de fora que a função usa. O bytecode só guarda
    /// a posição delas em quem criou a função, então a busca é por quem a tem
    /// entre as de dentro, a partir do que está na pilha.
    fn nomes_das_capturas(&self, p: &Rc<Proto>) -> Vec<Txt> {
        fn achar(q: &Rc<Proto>, p: &Rc<Proto>, acima: &[Txt]) -> Option<Vec<Txt>> {
            for f in &q.protos {
                let nomes: Vec<Txt> = f
                    .capturas
                    .iter()
                    .map(|c| {
                        let de = if c.local { &q.nomes_locais[..] } else { acima };
                        de.get(c.indice as usize).cloned().unwrap_or_default()
                    })
                    .collect();
                if Rc::ptr_eq(f, p) {
                    return Some(nomes);
                }
                if let Some(r) = achar(f, p, &nomes) {
                    return Some(r);
                }
            }
            None
        }
        if p.capturas.is_empty() {
            return Vec::new();
        }
        self.quadros
            .iter()
            .find_map(|q| achar(&q.closure.proto, p, &[]))
            .unwrap_or_default()
    }

    /// As caixas do montão alcançáveis a partir dos `pendentes`, em ordem de
    /// identificador. Guarda em `visualizar` a forma de cada classe marcada
    /// com `@visualizar` que aparecer.
    pub(crate) fn caixas(
        &self,
        mut pendentes: Vec<(u64, Valor)>,
        numeracao: &mut Numeracao,
        visualizar: &mut Vec<(Txt, Rc<Visualizar>)>,
    ) -> Vec<(u64, Rc<Caixa>)> {
        let mut montao = Vec::new();
        let mut vistos: HashMap<u64, ()> = HashMap::new();
        while let Some((id, v)) = pendentes.pop() {
            if vistos.insert(id, ()).is_some() {
                continue;
            }
            let caixa = match &v {
                Valor::Vetor(x) => Caixa::Vetor(
                    x.borrow()
                        .iter()
                        .map(|e| self.ver(e, numeracao, &mut pendentes))
                        .collect(),
                ),
                Valor::Tupla(x) => Caixa::Tupla(
                    x.iter()
                        .map(|e| self.ver(e, numeracao, &mut pendentes))
                        .collect(),
                ),
                Valor::Conjunto(d) => Caixa::Conjunto(
                    d.borrow()
                        .entradas
                        .iter()
                        .map(|(k, _)| self.ver(k, numeracao, &mut pendentes))
                        .collect(),
                ),
                Valor::Dicionario(d) => Caixa::Dicionario(
                    d.borrow()
                        .entradas
                        .iter()
                        .map(|(k, e)| {
                            (
                                self.ver(k, numeracao, &mut pendentes),
                                self.ver(e, numeracao, &mut pendentes),
                            )
                        })
                        .collect(),
                ),
                // parado, o gerador é a função que espera para continuar
                Valor::Objeto(o) if self.vistas && self.gerador_de(o).is_some() => {
                    let (nome, campos) = self.guarda_do_gerador(o).unwrap_or_default();
                    let ver = |(n, v): (Txt, Valor)| (n, self.ver(&v, numeracao, &mut pendentes));
                    Caixa::Objeto {
                        classe: match nome.is_empty() {
                            true => o.classe.nome.clone(),
                            false => Txt::from(format!("{nome}()")),
                        },
                        campos: campos.into_iter().map(ver).collect(),
                    }
                }
                Valor::Objeto(o) => {
                    crate::desenho::anotar_forma(&o.classe, visualizar);
                    let campos = o.campos.borrow();
                    let nomes: Vec<Txt> = match o.variante {
                        Some(i) => o
                            .classe
                            .variantes
                            .get(i as usize)
                            .map(|(_, n)| n.clone())
                            .unwrap_or_default(),
                        None => o.classe.campos.clone(),
                    };
                    let classe = match o.variante {
                        Some(i) => match o.classe.variantes.get(i as usize) {
                            Some((n, _)) => Txt::from(format!("{}.{}", o.classe.nome, n)),
                            None => o.classe.nome.clone(),
                        },
                        None => o.classe.nome.clone(),
                    };
                    Caixa::Objeto {
                        classe,
                        campos: campos
                            .iter()
                            .enumerate()
                            .map(|(i, e)| {
                                let nome = nomes
                                    .get(i)
                                    .cloned()
                                    .unwrap_or_else(|| Txt::from(i.to_string()));
                                (nome, self.ver(e, numeracao, &mut pendentes))
                            })
                            .collect(),
                    }
                }
                Valor::Funcao(c) => Caixa::Funcao(c.proto.nome.clone()),
                Valor::Memo(m) => match &m.funcao {
                    Valor::Funcao(c) => Caixa::Funcao(c.proto.nome.clone()),
                    _ => Caixa::Funcao(Txt::from("função")),
                },
                Valor::Nativo(n) => match n.vista() {
                    Some(vista) => Caixa::Nativo(Rc::new(NativoVisto {
                        tipo: n.nome_tipo(),
                        vista,
                    })),
                    None => continue,
                },
                _ => continue,
            };
            montao.push((id, Rc::new(caixa)));
        }
        montao.sort_by_key(|(id, _)| *id);
        montao
    }

    /// Os destaques de `destacar` cujas estruturas aparecem no retrato.
    fn destaques_vistos(&self, numeracao: &Numeracao) -> Vec<(u64, Txt, Visto)> {
        let mut r = Vec::new();
        for (estrutura, rotulo, valor) in &self.destaques {
            let Some(id) = numero_de(estrutura, numeracao) else {
                continue;
            };
            r.push((id, rotulo.clone(), self.visto_sem_seguir(valor, numeracao)));
        }
        r
    }

    /// O valor como o retrato o mostraria, sem acrescentar caixas: uma seta
    /// se ele já tem número, senão o texto.
    pub fn visto_sem_seguir(&self, v: &Valor, numeracao: &Numeracao) -> Visto {
        let v = desembrulhar(v);
        match numero_de(&v, numeracao) {
            Some(id) => Visto::Ref(id),
            None => self.visto_por_extenso(&v),
        }
    }

    /// O valor escrito inteiro, como o programa o escreveria.
    pub fn visto_por_extenso(&self, v: &Valor) -> Visto {
        Visto::Simples {
            texto: v.exibir_literal(&self.nomes_nativas),
            tipo: v.nome_tipo(),
        }
    }

    pub(crate) fn ver(
        &self,
        v: &Valor,
        numeracao: &mut Numeracao,
        pendentes: &mut Vec<(u64, Valor)>,
    ) -> Visto {
        let v = desembrulhar(v);
        let end = match &v {
            Valor::Vetor(x) => Some(endereco(x)),
            Valor::Tupla(x) => Some(Fina::endereco(x)),
            Valor::Conjunto(x) => Some(endereco(x)),
            Valor::Dicionario(x) => Some(endereco(x)),
            Valor::Objeto(x) => Some(crate::monte::Gc::as_ptr(x) as usize),
            Valor::Funcao(x) => Some(endereco(x)),
            Valor::Memo(x) => Some(endereco(x)),
            Valor::Nativo(x) if self.vistas && x.tem_vista() => Some(endereco(x)),
            _ => None,
        };
        match end {
            Some(e) => {
                let criacao = match &v {
                    Valor::Objeto(o) => Some(o.id),
                    _ => None,
                };
                let id = numeracao.id(e, &v, criacao);
                pendentes.push((id, v));
                Visto::Ref(id)
            }
            None => Visto::Simples {
                texto: match &v {
                    Valor::Classe(c) => c.nome.to_string(),
                    Valor::Nativa(i) if self.vistas => {
                        let nome = self.nomes_nativas.get(*i as usize);
                        format!("função {}", nome.unwrap_or(&"da biblioteca"))
                    }
                    _ => v.exibir_literal(&self.nomes_nativas),
                },
                tipo: v.nome_tipo(),
            },
        }
    }
}

/// O endereço de um valor do montão (vetor, objeto...), se for um.
pub(crate) fn endereco_de(v: &Valor) -> Option<usize> {
    match v {
        Valor::Vetor(x) => Some(endereco(x)),
        Valor::Tupla(x) => Some(Fina::endereco(x)),
        Valor::Conjunto(x) => Some(endereco(x)),
        Valor::Dicionario(x) => Some(endereco(x)),
        Valor::Objeto(x) => Some(crate::monte::Gc::as_ptr(x) as usize),
        Valor::Funcao(x) => Some(endereco(x)),
        Valor::Memo(x) => Some(endereco(x)),
        _ => None,
    }
}

/// Quantos itens de uma coleção são olhados atrás de funções guardadas nela.
const FUNCOES: usize = 64;

fn closure_de(v: &Valor) -> Option<Rc<crate::valor::Closure>> {
    match v {
        Valor::Funcao(f) => Some(f.clone()),
        Valor::Memo(m) => closure_de(&m.funcao),
        _ => None,
    }
}

fn numero_de(v: &Valor, numeracao: &Numeracao) -> Option<u64> {
    numeracao.numero(endereco_de(&desembrulhar(v))?)
}

pub(crate) fn desembrulhar(v: &Valor) -> Valor {
    match v {
        Valor::Celula(c) => c.borrow().clone(),
        v => v.clone(),
    }
}

impl Retrato {
    /// O retrato em texto, como `memória()` e o passo a passo do terminal mostram.
    pub fn em_texto(&self) -> String {
        let mut s = String::new();
        let mostrar = |v: &Visto| match v {
            Visto::Simples { texto, .. } => texto.clone(),
            Visto::Ref(id) => format!("→ #{id}"),
        };
        s.push_str("Pilha\n");
        for (k, q) in self.quadros.iter().enumerate().rev() {
            let nome = if k == 0 {
                "programa principal".to_string()
            } else {
                q.funcao.to_string()
            };
            s.push_str(&format!("  {nome}\n"));
            if q.variaveis.is_empty() {
                s.push_str("    (sem variáveis)\n");
            }
            for (n, v) in &q.variaveis {
                s.push_str(&format!("    {n} = {}\n", mostrar(v)));
            }
        }
        if !self.globais.is_empty() {
            s.push_str("Globais\n");
            for (n, v) in &self.globais {
                s.push_str(&format!("  {n} = {}\n", mostrar(v)));
            }
        }
        if !self.montao.is_empty() {
            s.push_str("Montão\n");
            for (id, c) in &self.montao {
                let corpo = match &**c {
                    Caixa::Vetor(xs) => format!(
                        "vetor [{}]",
                        xs.iter().map(&mostrar).collect::<Vec<_>>().join(", ")
                    ),
                    Caixa::Tupla(xs) => format!(
                        "tupla ({})",
                        xs.iter().map(&mostrar).collect::<Vec<_>>().join(", ")
                    ),
                    Caixa::Conjunto(xs) => format!(
                        "conjunto {{{}}}",
                        xs.iter().map(&mostrar).collect::<Vec<_>>().join(", ")
                    ),
                    Caixa::Dicionario(xs) => format!(
                        "dicionário {{{}}}",
                        xs.iter()
                            .map(|(k, v)| format!("{}: {}", mostrar(k), mostrar(v)))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                    Caixa::Objeto { classe, campos } => format!(
                        "{classe} {{{}}}",
                        campos
                            .iter()
                            .map(|(k, v)| format!("{k}: {}", mostrar(v)))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                    Caixa::Funcao(n) => format!("função {n}"),
                    Caixa::Nativo(n) => n.curto(),
                };
                s.push_str(&format!("  #{id} {corpo}\n"));
            }
        }
        let desenhos = crate::desenho::desenhos_do_retrato(self);
        if !desenhos.is_empty() {
            s.push_str("Desenhos\n");
            for d in desenhos {
                s.push_str(&format!("  {}\n", d.titulo));
                for linha in d.em_texto().lines() {
                    if linha.is_empty() {
                        s.push('\n');
                    } else {
                        s.push_str(&format!("    {linha}\n"));
                    }
                }
            }
        }
        s
    }
}
