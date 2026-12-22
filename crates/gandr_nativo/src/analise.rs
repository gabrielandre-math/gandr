//! Análise de tipos do bytecode: descobre, para cada posição alcançável a
//! partir da entrada, o tipo de cada valor da pilha e de cada variável.
//!
//! Só entram tipos que cabem num registrador: inteiro, real, lógico e nulo,
//! a função guardada numa global (só na pilha, para ser chamada) e, num laço,
//! o vetor guardado numa variável que o laço não troca (lido e escrito
//! posição a posição, com elementos de um tipo só). Uma
//! variável cujo tipo depende do caminho fica `Indef` e não pode ser lida.
//! Uma instrução que a compilação não cobre é uma **saída**: o código nativo
//! devolve o controle ao interpretador ali (num laço) ou a compilação desiste
//! (numa função, que precisa ser coberta inteira).

use gandr_bytecode::{Constante, Op, Proto};
use gandr_diagnosticos::numeros::Largura;
use std::collections::{BTreeSet, HashMap};

/// Tipo de um valor no código nativo.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum T {
    Int,
    Real,
    Bool,
    Nulo,
    /// A função guardada na global (só na pilha, antes de `CHAMA`).
    Func(u32),
    /// O vetor guardado na variável (número da variável na análise), com o
    /// tipo que se espera dos elementos. A variável não muda no laço; cada
    /// leitura confere o elemento e sai para o interpretador se ele for de
    /// outro tipo.
    Vet(u32, Elem),
    /// Um objeto comum (sem variante) da classe de número `u32` na lista de
    /// classes do acelerador. Só numa função: vem de um parâmetro (a porta
    /// confere a classe) ou de um campo (a leitura confere). O código guarda
    /// o endereço sem contar referência: o objeto continua vivo no
    /// interpretador enquanto a função roda, e a função não escreve em nada.
    Obj(u32),
    /// Num laço: um objeto de uma entre poucas classes (os bits da máscara
    /// são os números delas). Só para chamar um método, que escolhe a versão
    /// compilada pela classe, e para guardar numa variável.
    Mix(u32),
    /// Num laço: o vetor de objetos guardado na variável, com a máscara das
    /// classes que se espera dos elementos (conferidas a cada elemento).
    VetObj(u32, u32),
    /// Num laço: o iterador de `para cada` sobre um vetor de inteiros, reais
    /// ou lógicos, guardado numa local.
    IterVet(Elem),
    /// Num laço: o iterador sobre um vetor de objetos (máscara das classes).
    IterObj(u32),
    /// Num laço: o dicionário guardado na variável, com o tipo que se espera
    /// dos valores (cada leitura confere e sai se for outro). As chaves são
    /// inteiros ou textos.
    Dic(u32, Elem),
    /// Num laço: o vetor de textos guardado na variável.
    VetTxt(u32),
    /// Num laço: um texto emprestado (de um vetor de textos que o laço não
    /// troca, ou da própria variável na entrada), sem contar referência.
    Txt,
    /// Num laço: um caractere (o código do caractere em 64 bits).
    Car,
    /// Num laço: um texto novo, só da pilha (o código é o dono dele): sai
    /// dela para um vetor, para uma chamada que o consome ou, numa saída,
    /// para o interpretador.
    TxtNovo,
    /// Num laço: o iterador de `para cada` sobre um vetor de textos.
    IterTxt,
    /// Num laço: o iterador de `para cada` sobre um texto, já separado em
    /// caracteres pelo interpretador.
    IterCar,
    /// Numa função: um objeto comum da classe `u32` ou nulo (o endereço, ou
    /// zero). Usar como objeto confere antes que não é nulo; se for, a
    /// função desiste e o interpretador dá o erro.
    ObjN(u32),
    /// Numa função: a classe guardada na global (só na pilha, antes de
    /// `CHAMA`, que cria o objeto pelo construtor simples dela).
    Classe(u32),
    /// Tipo desconhecido ou que depende do caminho: não pode ser lido.
    Indef,
}

/// Número de variável de um [`T::Vet`] lido de um campo (só na pilha de uma
/// função; nunca vai para uma variável).
pub const VET_CAMPO: u32 = u32::MAX;

/// Tipo dos elementos de um vetor no código nativo.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Elem {
    Int = 0,
    Real = 1,
    Bool = 2,
}

impl Elem {
    pub fn tipo(self) -> T {
        match self {
            Elem::Int => T::Int,
            Elem::Real => T::Real,
            Elem::Bool => T::Bool,
        }
    }
    pub fn de(t: T) -> Option<Elem> {
        match t {
            T::Int => Some(Elem::Int),
            T::Real => Some(Elem::Real),
            T::Bool => Some(Elem::Bool),
            _ => None,
        }
    }
}

impl T {
    /// Pode ser lida de uma variável (as guardáveis e os vetores)?
    pub fn legivel(self) -> bool {
        self.guardavel()
            || matches!(
                self,
                T::Vet(..)
                    | T::Obj(_)
                    | T::ObjN(_)
                    | T::Mix(_)
                    | T::VetObj(..)
                    | T::Dic(..)
                    | T::VetTxt(_)
                    | T::Txt
            )
    }
    /// Objeto (de uma classe ou de uma entre algumas)?
    pub fn objeto(self) -> bool {
        matches!(self, T::Obj(_) | T::Mix(_))
    }
    pub fn iterador(self) -> bool {
        matches!(
            self,
            T::IterVet(_) | T::IterObj(_) | T::IterCar | T::IterTxt
        )
    }
    /// Classes possíveis de um objeto, em bits (zero se não cabe).
    pub fn mascara(self) -> u32 {
        match self {
            T::Obj(k) if k < 32 => 1 << k,
            T::Mix(m) => m,
            _ => 0,
        }
    }
    /// O objeto de uma das classes da máscara.
    pub fn de_mascara(m: u32) -> T {
        if m.count_ones() == 1 {
            T::Obj(m.trailing_zeros())
        } else {
            T::Mix(m)
        }
    }
    /// Pode ser argumento de uma função compilada?
    pub fn argumento(self) -> bool {
        matches!(
            self,
            T::Int | T::Real | T::Bool | T::Obj(_) | T::ObjN(_) | T::Nulo | T::Vet(..)
        )
    }
    /// Classe de um objeto que pode ser nulo (ou não).
    pub fn classe_ou_nulo(self) -> Option<u32> {
        match self {
            T::Obj(k) | T::ObjN(k) => Some(k),
            _ => None,
        }
    }
    pub fn numero(self) -> bool {
        matches!(self, T::Int | T::Real)
    }
    /// Pode ficar numa variável?
    pub fn guardavel(self) -> bool {
        matches!(self, T::Int | T::Real | T::Bool | T::Nulo | T::Car)
    }
}

/// Tipos na entrada de uma posição: a pilha de operandos e as variáveis
/// (locais primeiro, depois as globais na ordem em que apareceram), cada uma
/// com a marca de que pode ter sido escrita no trecho nativo.
#[derive(Clone, PartialEq, Debug)]
pub struct Estado {
    pub pilha: Vec<T>,
    pub vars: Vec<(T, bool)>,
}

/// O que a análise precisa saber de fora (as globais e as funções chamadas).
pub trait Contexto {
    /// Tipo atual da global (para um laço) ou `None` se não existe.
    fn tipo_global(&mut self, g: u32) -> T;
    /// Número de série da classe de número `forma`.
    fn serial(&self, forma: u32) -> u64;
    /// A global guarda uma função sem capturas? Devolve um identificador
    /// estável dela (o endereço da closure).
    fn funcao_global(&self, g: u32) -> Option<usize>;
    /// O método embutido `m` de dicionário é `obter`?
    /// `CHAMA_METODO m` num texto: 1 maiúsculo, 2 minúsculo, 3 começaCom,
    /// 4 terminaCom, 5 contém (0: nenhum destes).
    fn metodo_texto(&self, _m: u32) -> u8 {
        0
    }
    fn obter_de_dicionario(&self, _m: u32) -> bool {
        false
    }
    /// `CHAMA_METODO m` num vetor: 1 tamanho, 2 vazio, 3 adicionar, 4
    /// removerUltimo, 5 trocar (0: nenhum destes).
    fn metodo_vetor(&self, _m: u32) -> u8 {
        0
    }
    /// A global já existe (escrever nela não aumenta a lista de globais)?
    fn global_existe(&self, g: u32) -> bool;
    /// Compila a função da global `g` para estes tipos de argumentos;
    /// devolve o tipo do resultado.
    fn chamar(&mut self, g: u32, args: &[T]) -> Option<T>;
    /// O campo `nome` dos objetos da classe `classe`, quando o interpretador
    /// o lê direto (sem acessor `obter`): a posição e o tipo que se espera
    /// (inteiro, real, lógico ou objeto), que a leitura confere, e o número
    /// de série da classe do objeto esperado (zero para os outros tipos).
    fn campo(&mut self, classe: u32, nome: &str) -> Option<(u32, T, u64)>;
    /// A global guarda uma classe com construtor simples e molde (ver
    /// `gandr_vm::poo::novo_simples`)? Devolve o número dela na lista de
    /// classes e quantos argumentos o construtor recebe.
    /// O terceiro valor é o endereço da classe (viva enquanto a global a
    /// guarda, o que a entrada do código confere).
    fn classe_global(&mut self, _g: u32) -> Option<(u32, usize, usize)> {
        None
    }
    /// A última função compilada por [`Contexto::chamar`] ou
    /// [`Contexto::metodo`] muda algo fora dela?
    fn efeitos_da_ultima(&self) -> bool {
        false
    }
    /// Compila o método `nome` da classe `classe` (uma função Gandr sem
    /// capturas) para estes tipos de argumentos, com o receptor primeiro.
    /// Devolve o identificador da função (o endereço do protótipo) e o tipo
    /// do resultado.
    fn metodo(&mut self, classe: u32, nome: &str, args: &[T]) -> Option<(usize, T)>;
    /// `CHAMA_METODO m` num vetor é o `adicionar` da biblioteca?
    fn adicionar_em_vetor(&self, m: u32) -> bool;
    /// A captura `k` da função em análise: tipo, endereço do valor dentro da
    /// célula e a etiqueta dele na memória (só números e lógicos).
    fn captura(&self, k: u32) -> Option<(T, usize, u8)>;
}

/// Resultado da análise.
#[derive(Debug, Default)]
pub struct Analise {
    pub estados: Vec<Option<Estado>>,
    pub saidas: BTreeSet<usize>,
    pub inicios: BTreeSet<usize>,
    /// Global de cada variável depois das locais.
    pub globais: Vec<u32>,
    /// Tipo de cada variável na entrada.
    pub entrada: Vec<T>,
    /// Para cada `CHAMA`: global da função, tipos dos argumentos e do resultado.
    pub chamadas: HashMap<usize, (u32, Vec<T>, T)>,
    /// Para cada leitura de campo: posição do campo, tipo esperado e o
    /// número de série da classe dele quando é objeto.
    pub campos: HashMap<usize, (u32, T, u64)>,
    /// Para cada `CHAMA_METODO_NOME`: função (endereço do protótipo), tipos
    /// dos argumentos com o receptor e tipo do resultado.
    pub metodos: HashMap<usize, (usize, Vec<T>, T)>,
    /// Para cada `CHAMA_METODO_NOME` com receptor de algumas classes: a
    /// versão de cada uma (número de série da classe, função e tipos dos
    /// argumentos) e o tipo do resultado, o mesmo em todas.
    #[allow(clippy::type_complexity)]
    pub despachos: HashMap<usize, (Vec<(u64, usize, Vec<T>)>, T)>,
    /// `v.adicionar(x)` num vetor de elementos do tipo de `x`.
    pub adicoes: BTreeSet<usize>,
    /// Há textos novos na pilha em algum ponto (o código sai antes da
    /// instrução que falha, devolvendo-os ao interpretador).
    pub textos_novos: bool,
    /// `CHAMA_METODO` de texto que o código faz: o modo (ver
    /// [`Contexto::metodo_texto`]).
    pub metodos_texto: HashMap<usize, u8>,
    /// Leituras e escritas de capturas: tipo, endereço e etiqueta.
    pub capturas: HashMap<usize, (T, usize, u8)>,
    /// A função (ou uma que ela chama) escreve em capturas: desfaz as
    /// escritas quando falha.
    pub escreve: bool,
    /// Para cada escrita de campo: posição e tipo do campo.
    pub guardas: HashMap<usize, (u32, T)>,
    /// Para cada `ITER_PROXIMO`: o tipo dos elementos (0 inteiro, 1 real,
    /// 2 lógico, 3 objeto) e os números de série das classes aceitas.
    pub iters: HashMap<usize, (u32, Vec<u64>)>,
    /// Tipo devolvido (função).
    pub retorno: Option<T>,
    /// Numa função: instruções sem tradução. Se a execução chega a uma, a
    /// função desiste e o interpretador a refaz do começo.
    pub desistencias: BTreeSet<usize>,
    /// `CHAMA_METODO` de vetor numa função (ver [`Contexto::metodo_vetor`]).
    pub metodos_vetor: HashMap<usize, u8>,
    /// `E_TIPO`: o resultado quando o tipo já é sabido; `None` para um
    /// objeto que pode ser nulo (o código confere o endereço).
    pub tipos_eh: HashMap<usize, Option<bool>>,
    /// A função (ou uma que ela chama) muda algo fora dela: vetor, campo ou
    /// objeto novo. Um laço que a chama não pode ser refeito do começo.
    pub efeitos: bool,
    /// Chamadas de funções com efeito (o laço abre um marco de escritas).
    pub chamadas_com_efeito: BTreeSet<usize>,
    /// `CHAMA` de uma classe: global e tipos dos argumentos.
    pub novos: HashMap<usize, (u32, Vec<T>, usize)>,
    /// Maior altura da pilha de operandos.
    pub altura: usize,
    /// Variáveis que chegam a uma saída escritas num caminho e não noutro,
    /// ou com tipos diferentes conforme o caminho (como `t` numa troca
    /// dentro de um `se`): o código guarda o tipo da última escrita junto
    /// com o valor e a saída devolve conforme o que de fato aconteceu.
    pub mistas: BTreeSet<usize>,
    /// Variáveis escritas com algo que não é inteiro, real nem lógico (não
    /// podem ser mistas).
    pub escrita_outra: BTreeSet<usize>,
}

pub struct Analisador<'a, C: Contexto> {
    pub proto: &'a Proto,
    pub ctx: &'a mut C,
    /// Função inteira (sem saídas) ou laço.
    pub funcao: bool,
    pub a: Analise,
    nlocais: usize,
    indice_global: HashMap<u32, usize>,
}

/// Só um tipo de cada lado, senão indefinido. Num laço (`mix`), objetos de
/// classes diferentes viram um objeto de uma entre elas (até quatro).
fn juntar_tipo(a: T, b: T, mix: bool) -> T {
    if a == b {
        return a;
    }
    // numa função, objeto e nulo da mesma classe viram objeto que pode ser nulo
    if !mix {
        match (a, b) {
            (T::Nulo, x) | (x, T::Nulo) if x.classe_ou_nulo().is_some() => {
                return T::ObjN(x.classe_ou_nulo().unwrap())
            }
            (x, y) if x.classe_ou_nulo().is_some() && x.classe_ou_nulo() == y.classe_ou_nulo() => {
                return T::ObjN(x.classe_ou_nulo().unwrap())
            }
            _ => {}
        }
    }
    if mix {
        let m = a.mascara() | b.mascara();
        if a.objeto() && b.objeto() && a.mascara() != 0 && b.mascara() != 0 && m.count_ones() <= 4 {
            return T::de_mascara(m);
        }
        if let (T::IterObj(x), T::IterObj(y)) = (a, b) {
            if (x | y).count_ones() <= 4 {
                return T::IterObj(x | y);
            }
        }
    }
    T::Indef
}

impl<'a, C: Contexto> Analisador<'a, C> {
    pub fn novo(proto: &'a Proto, ctx: &'a mut C, funcao: bool, locais: Vec<T>) -> Self {
        let nlocais = locais.len();
        Analisador {
            proto,
            ctx,
            funcao,
            a: Analise {
                estados: vec![None; proto.codigo.len()],
                entrada: locais,
                ..Default::default()
            },
            nlocais,
            indice_global: HashMap::new(),
        }
    }

    fn var_global(&mut self, g: u32) -> usize {
        if let Some(&i) = self.indice_global.get(&g) {
            return i;
        }
        let i = self.nlocais + self.a.globais.len();
        self.a.globais.push(g);
        let t = match self.ctx.tipo_global(g) {
            T::Vet(_, el) => T::Vet(i as u32, el),
            T::VetObj(_, m) => T::VetObj(i as u32, m),
            T::Dic(_, el) => T::Dic(i as u32, el),
            T::VetTxt(_) => T::VetTxt(i as u32),
            t => t,
        };
        self.a.entrada.push(t);
        self.indice_global.insert(g, i);
        i
    }

    /// A instrução acessa um membro de um valor `qualquer`? Aí a máquina
    /// confere a visibilidade, e o caminho fica no interpretador.
    fn dinamico(&self, ip: usize) -> bool {
        self.proto.dinamicos.binary_search(&(ip as u32)).is_ok()
    }

    fn var(&self, e: &Estado, i: usize) -> (T, bool) {
        e.vars.get(i).copied().unwrap_or((self.a.entrada[i], false))
    }

    fn por(&mut self, e: &mut Estado, i: usize, v: (T, bool)) {
        if !matches!(v.0, T::Int | T::Real | T::Bool) {
            self.a.escrita_outra.insert(i);
        }
        while e.vars.len() <= i {
            let k = e.vars.len();
            e.vars.push((self.a.entrada[k], false));
        }
        e.vars[i] = v;
    }

    /// Junta `novo` no estado da posição; devolve se mudou.
    fn juntar(&mut self, ip: usize, novo: Estado) -> Result<bool, ()> {
        let Some(slot) = self.a.estados.get(ip) else {
            return Err(());
        };
        match slot {
            None => {
                self.a.altura = self.a.altura.max(novo.pilha.len());
                self.a.estados[ip] = Some(novo);
                Ok(true)
            }
            Some(velho) => {
                if velho.pilha != novo.pilha {
                    return Err(());
                }
                let n = velho.vars.len().max(novo.vars.len());
                let mut vars = Vec::with_capacity(n);
                for i in 0..n {
                    let (t1, d1) = self.var(velho, i);
                    let (t2, d2) = self.var(&novo, i);
                    vars.push((juntar_tipo(t1, t2, !self.funcao), d1 || d2));
                }
                let mudou = vars != velho.vars;
                if mudou {
                    self.a.estados[ip].as_mut().unwrap().vars = vars;
                }
                Ok(mudou)
            }
        }
    }

    /// Analisa a partir de `inicio`. `Err` quando a compilação desiste.
    /// `Err` quando algo no caminho não tem tradução (a região ou a função
    /// fica no interpretador).
    #[allow(clippy::result_unit_err)]
    pub fn analisar(&mut self, inicio: usize, retorno_suposto: Option<T>) -> Result<(), ()> {
        let vars = (0..self.nlocais)
            .map(|i| (self.a.entrada[i], false))
            .collect();
        self.juntar(
            inicio,
            Estado {
                pilha: vec![],
                vars,
            },
        )?;
        self.a.inicios.insert(inicio);
        let mut fila = vec![inicio];
        while let Some(ip) = fila.pop() {
            let e = self.a.estados[ip].clone().unwrap();
            match self.passo(ip, e, retorno_suposto)? {
                None => {
                    if self.funcao {
                        self.a.desistencias.insert(ip);
                    } else {
                        self.a.saidas.insert(ip);
                    }
                    self.a.inicios.insert(ip);
                }
                Some(sucessores) => {
                    let ramos = sucessores.len() > 1;
                    for (d, est) in sucessores {
                        if d != ip + 1 || ramos {
                            self.a.inicios.insert(d);
                        }
                        if self.juntar(d, est)? {
                            fila.push(d);
                        }
                    }
                }
            }
        }
        // posições que são alvo de um salto viram começo de bloco mesmo
        // quando também se chega a elas seguindo em frente
        for (ip, op) in self.proto.codigo.iter().enumerate() {
            if self.a.estados[ip].is_none() {
                continue;
            }
            if let Some(d) = alvo(op) {
                self.a.inicios.insert(d);
                self.a.inicios.insert(ip + 1);
            }
        }
        // uma variável escrita com tipo que depende do caminho não pode
        // voltar para o interpretador
        // (a não ser que seja mista: escrita só com inteiro, real ou lógico,
        // e o código guarda o tipo da última escrita)
        // Toda instrução pode sair (as saídas por erro saem antes da
        // instrução que falhou), então vale o estado de cada uma, não só o
        // das saídas do laço.
        for e in self.a.estados.iter().flatten() {
            for i in 0..self.a.entrada.len() {
                let (t, d) = self.var(e, i);
                if d && t == T::Indef {
                    if self.a.escrita_outra.contains(&i) {
                        return Err(());
                    }
                    self.a.mistas.insert(i);
                }
            }
        }
        if self.funcao && self.a.retorno.is_none() {
            return Err(());
        }
        Ok(())
    }

    /// Efeito de uma instrução: os sucessores com seus estados, `None` se a
    /// instrução não é coberta, `Err` se a compilação deve desistir.
    #[allow(clippy::type_complexity)]
    fn passo(
        &mut self,
        ip: usize,
        mut e: Estado,
        retorno_suposto: Option<T>,
    ) -> Result<Option<Vec<(usize, Estado)>>, ()> {
        let op = self.proto.codigo[ip];
        let prox = ip + 1;
        macro_rules! nao {
            () => {{
                if std::env::var_os("GANDR_NATIVO_DEPURAR").is_some() {
                    eprintln!(
                        "nativo: {} posição {ip}: {:?} sem tradução com {:?}",
                        self.proto.nome, op, e.pilha
                    );
                }
                return Ok(None);
            }};
        }
        macro_rules! segue {
            () => {
                return Ok(Some(vec![(prox, e)]))
            };
        }
        let topo = |e: &Estado, k: usize| -> T { e.pilha[e.pilha.len() - 1 - k] };
        match op {
            Op::Const(k) => {
                let t = match self.proto.constantes.get(k as usize) {
                    Some(Constante::Inteiro(_)) => T::Int,
                    Some(Constante::Real(_)) => T::Real,
                    Some(Constante::Texto(_)) => T::Txt,
                    _ => nao!(),
                };
                e.pilha.push(t);
                segue!()
            }
            Op::Verdadeiro | Op::Falso => {
                e.pilha.push(T::Bool);
                segue!()
            }
            Op::Nulo => {
                e.pilha.push(T::Nulo);
                segue!()
            }
            Op::CarregaCaptura(k) if self.funcao => {
                let Some(c) = self.ctx.captura(k as u32) else {
                    nao!()
                };
                e.pilha.push(c.0);
                self.a.capturas.insert(ip, c);
                segue!()
            }
            Op::GuardaCaptura(k) if self.funcao => {
                let Some(c) = self.ctx.captura(k as u32) else {
                    nao!()
                };
                if topo(&e, 0) != c.0 {
                    nao!();
                }
                e.pilha.pop();
                self.a.capturas.insert(ip, c);
                self.a.escreve = true;
                segue!()
            }
            Op::CarregaLocal(i) => {
                let (t, _) = self.var(&e, i as usize);
                if !t.legivel() {
                    nao!();
                }
                e.pilha.push(t);
                segue!()
            }
            Op::GuardaLocal(i) => {
                let t = topo(&e, 0);
                let vt = self.var(&e, i as usize).0;
                // num laço, um objeto pode trocar por outro numa local que já
                // guarda objeto (o código anota o que sai, para o coletor)
                let objeto =
                    !self.funcao && (t.objeto() && vt.objeto() || t == T::Txt && vt == T::Txt);
                // numa função, uma local (não parâmetro) que guarda objeto ou
                // nulo de uma classe só
                let mesma = |x: T| x == T::Nulo || x.classe_ou_nulo().is_some();
                let cls = t.classe_ou_nulo().or(vt.classe_ou_nulo());
                let objeto_funcao = self.funcao
                    && i as usize >= self.proto.aridade as usize
                    && (i as usize) < self.nlocais
                    && mesma(t)
                    && mesma(vt)
                    && (t != T::Nulo || vt != T::Nulo)
                    && t.classe_ou_nulo().is_none_or(|k| Some(k) == cls)
                    && vt.classe_ou_nulo().is_none_or(|k| Some(k) == cls);
                if objeto_funcao {
                    e.pilha.pop();
                    self.por(&mut e, i as usize, (t, true));
                    segue!()
                }
                if !(t.guardavel() || objeto) || i as usize >= self.nlocais {
                    nao!();
                }
                // o vetor de uma variável não troca dentro do código nativo;
                // o objeto de um parâmetro também não (ele é solto na volta)
                if !objeto && (vt.legivel() && !vt.guardavel() || vt.iterador()) {
                    nao!();
                }
                e.pilha.pop();
                self.por(&mut e, i as usize, (t, true));
                segue!()
            }
            Op::CarregaGlobal(g) => {
                if self.ctx.funcao_global(g).is_some() {
                    e.pilha.push(T::Func(g));
                    segue!()
                }
                if self.ctx.classe_global(g).is_some() {
                    e.pilha.push(T::Classe(g));
                    segue!()
                }
                if self.funcao {
                    nao!();
                }
                let i = self.var_global(g);
                let (t, _) = self.var(&e, i);
                if !t.legivel() {
                    nao!();
                }
                e.pilha.push(t);
                segue!()
            }
            Op::GuardaGlobal(g) => {
                let t = topo(&e, 0);
                if self.funcao || !t.guardavel() || self.ctx.funcao_global(g).is_some() {
                    nao!();
                }
                if !self.ctx.global_existe(g) {
                    nao!();
                }
                let i = self.var_global(g);
                let vt = self.var(&e, i).0;
                if vt.legivel() && !vt.guardavel() || vt.iterador() {
                    nao!();
                }
                e.pilha.pop();
                self.por(&mut e, i, (t, true));
                segue!()
            }
            Op::Pop => {
                // descartar um objeto conta para o coletor no interpretador
                let t = topo(&e, 0);
                if t.objeto() || matches!(t, T::VetObj(..) | T::TxtNovo) {
                    nao!();
                }
                e.pilha.pop();
                segue!()
            }
            Op::ObtemNome(c) => {
                let classe = match topo(&e, 0) {
                    T::Obj(k) | T::ObjN(k) => k,
                    _ => nao!(),
                };
                if self.dinamico(ip) {
                    nao!();
                }
                let Some(Constante::Texto(nome)) = self.proto.constantes.get(c as usize) else {
                    nao!()
                };
                let Some((k, t, serial)) = self.ctx.campo(classe, nome) else {
                    nao!()
                };
                // vetor, texto e nulo de campo: só numa função (que não troca
                // o campo, então o vetor e o texto ficam emprestados)
                if matches!(t, T::Vet(..) | T::Txt) && !self.funcao {
                    nao!();
                }
                // numa função, um campo de objeto pode estar nulo; um campo que
                // estava nulo guarda, se algo, objeto da mesma classe
                let (t, serial) = match t {
                    T::Obj(o) if self.funcao => (T::ObjN(o), serial),
                    T::Nulo => (T::ObjN(classe), self.ctx.serial(classe)),
                    t => (t, serial),
                };
                let n = e.pilha.len();
                e.pilha[n - 1] = t;
                self.a.campos.insert(ip, (k, t, serial));
                segue!()
            }
            Op::ChamaMetodoNome(c, n)
                if matches!(
                    e.pilha
                        .len()
                        .checked_sub(n as usize + 1)
                        .map(|k| e.pilha[k]),
                    Some(T::Mix(_))
                ) =>
            {
                // receptor de algumas classes: a versão de cada uma
                let n = n as usize;
                let T::Mix(m) = topo(&e, n) else { nao!() };
                if self.dinamico(ip) {
                    nao!();
                }
                let mut args: Vec<T> = e.pilha[e.pilha.len() - n - 1..].to_vec();
                if !args[1..].iter().all(|t| t.argumento()) {
                    nao!();
                }
                let Some(Constante::Texto(nome)) = self.proto.constantes.get(c as usize) else {
                    nao!()
                };
                let mut alvos = Vec::new();
                let mut r = None;
                for k in 0..32 {
                    if m & (1 << k) == 0 {
                        continue;
                    }
                    args[0] = T::Obj(k);
                    let Some((f, rk)) = self.ctx.metodo(k, nome, &args) else {
                        nao!()
                    };
                    if self.ctx.efeitos_da_ultima() {
                        self.a.chamadas_com_efeito.insert(ip);
                    }
                    if r.is_some_and(|r| r != rk) {
                        nao!();
                    }
                    r = Some(rk);
                    alvos.push((self.ctx.serial(k), f, args.clone()));
                }
                let Some(r) = r else { nao!() };
                e.pilha.truncate(e.pilha.len() - n - 1);
                e.pilha.push(r);
                self.a.despachos.insert(ip, (alvos, r));
                segue!()
            }
            Op::GuardaNome(c) if self.funcao => {
                // numa função: qualquer número, lógico, objeto ou nulo, com o
                // valor velho anotado (para desfazer se a função desistir)
                let Some(classe) = topo(&e, 1).classe_ou_nulo() else {
                    nao!()
                };
                let t = topo(&e, 0);
                let ok = matches!(t, T::Int | T::Real | T::Bool | T::Nulo)
                    || t.classe_ou_nulo().is_some();
                if self.dinamico(ip) || !ok {
                    nao!();
                }
                let Some(Constante::Texto(nome)) = self.proto.constantes.get(c as usize) else {
                    nao!()
                };
                let Some((k, _, _)) = self.ctx.campo(classe, nome) else {
                    nao!()
                };
                e.pilha.truncate(e.pilha.len() - 2);
                self.a.guardas.insert(ip, (k, t));
                self.a.efeitos = true;
                segue!()
            }
            Op::GuardaNome(c)
                if !self.funcao
                    && e.pilha.len() >= 2
                    && matches!(topo(&e, 1), T::Obj(_))
                    && (topo(&e, 0).objeto() || topo(&e, 0) == T::Nulo) =>
            {
                // num laço, objeto ou nulo num campo: o valor velho fica vivo
                // até o fim do laço (o código pode ainda ter o endereço dele)
                let T::Obj(classe) = topo(&e, 1) else { nao!() };
                let t = topo(&e, 0);
                if matches!(t, T::Mix(_)) || self.dinamico(ip) {
                    nao!();
                }
                let Some(Constante::Texto(nome)) = self.proto.constantes.get(c as usize) else {
                    nao!()
                };
                let Some((k, _, _)) = self.ctx.campo(classe, nome) else {
                    nao!()
                };
                e.pilha.truncate(e.pilha.len() - 2);
                self.a.guardas.insert(ip, (k, t));
                self.a.efeitos = true;
                segue!()
            }
            Op::GuardaNome(c) => {
                // só um inteiro, real ou lógico num campo do mesmo tipo: o
                // valor velho sai sem efeito para o coletor
                let T::Obj(classe) = topo(&e, 1) else { nao!() };
                let t = topo(&e, 0);
                if self.funcao || self.dinamico(ip) || !matches!(t, T::Int | T::Real | T::Bool) {
                    nao!();
                }
                let Some(Constante::Texto(nome)) = self.proto.constantes.get(c as usize) else {
                    nao!()
                };
                let Some((k, tc, _)) = self.ctx.campo(classe, nome) else {
                    nao!()
                };
                if tc != t {
                    nao!();
                }
                e.pilha.truncate(e.pilha.len() - 2);
                self.a.guardas.insert(ip, (k, t));
                segue!()
            }
            Op::Desembrulhar if topo(&e, 0).classe_ou_nulo().is_some() => {
                let k = topo(&e, 0).classe_ou_nulo().unwrap();
                let n = e.pilha.len();
                e.pilha[n - 1] = T::Obj(k);
                segue!()
            }
            Op::EhTipo(k) => {
                let r = match (topo(&e, 0), k) {
                    (T::Int, _) => k == 0,
                    (T::Real, _) => k == 1,
                    (T::Txt, _) => k == 2,
                    (T::Bool, _) => k == 3,
                    (T::Car, _) => k == 4,
                    (T::Vet(..), _) => k == 5,
                    (T::Nulo, _) => k == 9,
                    (T::Obj(_), _) => false,
                    (T::ObjN(_), 9) => {
                        e.pilha.pop();
                        e.pilha.push(T::Bool);
                        self.a.tipos_eh.insert(ip, None);
                        segue!()
                    }
                    (T::ObjN(_), _) => false,
                    _ => nao!(),
                };
                e.pilha.pop();
                e.pilha.push(T::Bool);
                self.a.tipos_eh.insert(ip, Some(r));
                segue!()
            }
            Op::ChamaMetodo(m, n)
                if self.funcao
                    && e.pilha.len() > n as usize
                    && matches!(topo(&e, n as usize), T::Vet(..))
                    && self.ctx.metodo_vetor(m) != 0 =>
            {
                let codigo = self.ctx.metodo_vetor(m);
                let T::Vet(_, el) = topo(&e, n as usize) else {
                    nao!()
                };
                let r = match (codigo, n) {
                    (1, 0) => T::Int,
                    (2, 0) => T::Bool,
                    (3, 1) if Elem::de(topo(&e, 0)) == Some(el) => topo(&e, 1),
                    (4 | 6, 0) => el.tipo(),
                    (5, 2) if topo(&e, 0) == T::Int && topo(&e, 1) == T::Int => T::Nulo,
                    _ => nao!(),
                };
                e.pilha.truncate(e.pilha.len() - n as usize - 1);
                e.pilha.push(r);
                self.a.efeitos |= codigo >= 3;
                self.a.metodos_vetor.insert(ip, codigo);
                segue!()
            }
            Op::Interpolar(n)
                if !self.funcao
                    && e.pilha.len() >= n as usize
                    && (0..n as usize)
                        .all(|k| matches!(topo(&e, k), T::Int | T::Car | T::Txt | T::TxtNovo)) =>
            {
                e.pilha.truncate(e.pilha.len() - n as usize);
                e.pilha.push(T::TxtNovo);
                self.a.textos_novos = true;
                segue!()
            }
            Op::ChamaMetodo(m, 0)
                if !self.funcao
                    && matches!(topo(&e, 0), T::Txt | T::TxtNovo)
                    && matches!(self.ctx.metodo_texto(m), 1 | 2) =>
            {
                e.pilha.pop();
                e.pilha.push(T::TxtNovo);
                self.a.textos_novos = true;
                self.a.metodos_texto.insert(ip, self.ctx.metodo_texto(m));
                segue!()
            }
            Op::ChamaMetodo(m, 1)
                if !self.funcao
                    && e.pilha.len() >= 2
                    && matches!(topo(&e, 1), T::Txt | T::TxtNovo)
                    && matches!(topo(&e, 0), T::Txt | T::TxtNovo)
                    && matches!(self.ctx.metodo_texto(m), 3..=5) =>
            {
                e.pilha.truncate(e.pilha.len() - 2);
                e.pilha.push(T::Bool);
                self.a.metodos_texto.insert(ip, self.ctx.metodo_texto(m));
                segue!()
            }
            Op::ChamaMetodo(m, 1)
                if !self.funcao
                    && e.pilha.len() >= 2
                    && matches!(topo(&e, 1), T::VetTxt(_))
                    && matches!(topo(&e, 0), T::Txt | T::TxtNovo)
                    && self.ctx.adicionar_em_vetor(m) =>
            {
                e.pilha.pop();
                self.a.adicoes.insert(ip);
                segue!()
            }
            Op::Em if e.pilha.len() >= 2 && topo(&e, 1) == T::Car && topo(&e, 0) == T::Txt => {
                e.pilha.truncate(e.pilha.len() - 2);
                e.pilha.push(T::Bool);
                segue!()
            }
            Op::IterInicio(slot) => {
                let s = slot as usize;
                let novo = match topo(&e, 0) {
                    T::Vet(_, el) => T::IterVet(el),
                    T::VetTxt(_) => T::IterTxt,
                    T::VetObj(_, m) => T::IterObj(m),
                    _ => nao!(),
                };
                let velho = self.var(&e, s).0;
                if self.funcao || s >= self.nlocais || !(velho.iterador() || velho == T::Nulo) {
                    nao!();
                }
                e.pilha.pop();
                self.por(&mut e, s, (novo, true));
                segue!()
            }
            Op::IterProximo(slot, d) => {
                if self.funcao {
                    nao!();
                }
                let (el, tipo, seriais) = match self.var(&e, slot as usize).0 {
                    T::IterVet(el) => (el.tipo(), el as u32, vec![]),
                    T::IterCar => (T::Car, 4, vec![]),
                    T::IterTxt => (T::Txt, 5, vec![]),
                    T::IterObj(m) => {
                        let seriais = (0..32)
                            .filter(|k| m & (1 << k) != 0)
                            .map(|k| self.ctx.serial(k))
                            .collect();
                        (T::de_mascara(m), 3, seriais)
                    }
                    _ => nao!(),
                };
                self.a.iters.insert(ip, (tipo, seriais));
                let fim = e.clone();
                e.pilha.push(el);
                Ok(Some(vec![(d as usize, fim), (prox, e)]))
            }
            Op::ChamaMetodo(m, 1)
                if !self.funcao
                    && e.pilha.len() >= 2
                    && matches!(topo(&e, 1), T::Vet(..))
                    && self.ctx.adicionar_em_vetor(m) =>
            {
                let T::Vet(_, el) = topo(&e, 1) else { nao!() };
                if Elem::de(topo(&e, 0)) != Some(el) {
                    nao!();
                }
                e.pilha.pop();
                self.a.adicoes.insert(ip);
                segue!()
            }
            Op::ChamaMetodo(m, 2)
                if !self.funcao
                    && e.pilha.len() >= 3
                    && matches!(topo(&e, 2), T::Dic(..))
                    && self.ctx.obter_de_dicionario(m) =>
            {
                // `d.obter(k, padrao)`: o padrão tem o tipo dos valores
                let T::Dic(_, el) = topo(&e, 2) else { nao!() };
                if !matches!(topo(&e, 1), T::Int | T::Txt) || Elem::de(topo(&e, 0)) != Some(el) {
                    nao!();
                }
                e.pilha.truncate(e.pilha.len() - 3);
                e.pilha.push(el.tipo());
                segue!()
            }
            Op::ChamaMetodoNome(c, 1)
                if !self.funcao
                    && e.pilha.len() >= 2
                    && matches!(topo(&e, 1), T::Vet(..))
                    && matches!(
                        self.proto.constantes.get(c as usize),
                        Some(Constante::Texto(nome)) if &**nome == "adicionar"
                    ) =>
            {
                // `v.adicionar(x)` devolve o próprio vetor
                let T::Vet(_, el) = topo(&e, 1) else { nao!() };
                if Elem::de(topo(&e, 0)) != Some(el) {
                    nao!();
                }
                e.pilha.pop();
                self.a.adicoes.insert(ip);
                segue!()
            }
            Op::ChamaMetodoNome(c, n) => {
                let n = n as usize;
                if e.pilha.len() < n + 1 || self.dinamico(ip) {
                    nao!();
                }
                let classe = match topo(&e, n) {
                    T::Obj(k) => k,
                    // o código confere que não é nulo antes de chamar
                    T::ObjN(k) if self.funcao => k,
                    _ => nao!(),
                };
                let mut args: Vec<T> = e.pilha[e.pilha.len() - n - 1..].to_vec();
                args[0] = T::Obj(classe);
                if !args.iter().all(|t| t.argumento()) {
                    nao!();
                }
                let Some(Constante::Texto(nome)) = self.proto.constantes.get(c as usize) else {
                    nao!()
                };
                let Some((f, r)) = self.ctx.metodo(classe, nome, &args) else {
                    nao!()
                };
                if self.ctx.efeitos_da_ultima() {
                    self.a.chamadas_com_efeito.insert(ip);
                }
                e.pilha.truncate(e.pilha.len() - n - 1);
                e.pilha.push(r);
                self.a.metodos.insert(ip, (f, args, r));
                segue!()
            }
            Op::Dup => {
                let t = topo(&e, 0);
                if t == T::TxtNovo {
                    nao!();
                }
                e.pilha.push(t);
                segue!()
            }
            Op::Dup2 => {
                let (a, b) = (topo(&e, 1), topo(&e, 0));
                if a == T::TxtNovo || b == T::TxtNovo {
                    nao!();
                }
                e.pilha.push(a);
                e.pilha.push(b);
                segue!()
            }
            Op::Indice => {
                let r = match (topo(&e, 1), topo(&e, 0)) {
                    (T::Vet(_, el), T::Int) => el.tipo(),
                    (T::VetTxt(_), T::Int) => T::Txt,
                    (T::Dic(_, el), T::Int | T::Txt) => el.tipo(),
                    _ => nao!(),
                };
                e.pilha.truncate(e.pilha.len() - 2);
                e.pilha.push(r);
                segue!()
            }
            Op::GuardaIndice => {
                if !matches!(
                    (topo(&e, 2), topo(&e, 1)),
                    (T::Vet(..), T::Int) | (T::Dic(..), T::Int | T::Txt)
                ) {
                    nao!()
                }
                if Elem::de(topo(&e, 0)).is_none() {
                    nao!();
                }
                self.a.efeitos |= self.funcao;
                e.pilha.truncate(e.pilha.len() - 3);
                segue!()
            }
            Op::Soma | Op::Sub | Op::Mul => {
                let (a, b) = (topo(&e, 1), topo(&e, 0));
                let r = match (a, b) {
                    (T::Int, T::Int) => T::Int,
                    (x, y) if x.numero() && y.numero() => T::Real,
                    _ => nao!(),
                };
                e.pilha.truncate(e.pilha.len() - 2);
                e.pilha.push(r);
                segue!()
            }
            Op::Div => {
                // `/` entre dois inteiros é a divisão inteira, como em C# e Java
                let (a, b) = (topo(&e, 1), topo(&e, 0));
                let r = match (a, b) {
                    (T::Int, T::Int) => T::Int,
                    (x, y) if x.numero() && y.numero() => T::Real,
                    _ => nao!(),
                };
                e.pilha.truncate(e.pilha.len() - 2);
                e.pilha.push(r);
                segue!()
            }
            Op::DivInt | Op::Resto | Op::BitE | Op::BitOu | Op::BitXou => {
                if (topo(&e, 1), topo(&e, 0)) != (T::Int, T::Int) {
                    nao!();
                }
                e.pilha.pop();
                segue!()
            }
            Op::Neg => {
                if !topo(&e, 0).numero() {
                    nao!();
                }
                segue!()
            }
            Op::Nao => {
                if topo(&e, 0) != T::Bool {
                    nao!();
                }
                segue!()
            }
            Op::Igual | Op::Diferente => {
                let (a, b) = (topo(&e, 1), topo(&e, 0));
                // um objeto no código nunca é nulo: `o == nulo` é falso
                let nulo = (a.objeto() && b == T::Nulo)
                    || (a == T::Nulo && b.objeto())
                    || (matches!(a, T::ObjN(_)) && b == T::Nulo)
                    || (a == T::Nulo && matches!(b, T::ObjN(_)));
                let ok = (a.numero() && b.numero())
                    || (a == T::Bool && b == T::Bool)
                    || nulo
                    || (a == T::Txt && b == T::Txt);
                if !ok {
                    nao!();
                }
                e.pilha.truncate(e.pilha.len() - 2);
                e.pilha.push(T::Bool);
                segue!()
            }
            Op::Menor | Op::MenorIgual | Op::Maior | Op::MaiorIgual => {
                let (a, b) = (topo(&e, 1), topo(&e, 0));
                if !(a.numero() && b.numero()) {
                    nao!();
                }
                e.pilha.truncate(e.pilha.len() - 2);
                e.pilha.push(T::Bool);
                segue!()
            }
            Op::Pulo(d) => Ok(Some(vec![(d as usize, e)])),
            Op::PuloSeFalso(d) | Op::PuloSeVerdadeiro(d) => {
                if topo(&e, 0) != T::Bool {
                    nao!();
                }
                e.pilha.pop();
                Ok(Some(vec![(d as usize, e.clone()), (prox, e)]))
            }
            Op::PuloSeFalsoMantem(d) | Op::PuloSeVerdadeiroMantem(d) => {
                if topo(&e, 0) != T::Bool {
                    nao!();
                }
                let salta = e.clone();
                e.pilha.pop();
                Ok(Some(vec![(d as usize, salta), (prox, e)]))
            }
            Op::Chama(n) => {
                let n = n as usize;
                if e.pilha.len() < n + 1 {
                    nao!();
                }
                if let T::Classe(g) = topo(&e, n) {
                    let args: Vec<T> = e.pilha[e.pilha.len() - n..].to_vec();
                    let Some((k, aridade, ptr)) = self.ctx.classe_global(g) else {
                        nao!()
                    };
                    let ok = |t: &T| {
                        matches!(t, T::Int | T::Real | T::Bool | T::Nulo)
                            || t.classe_ou_nulo().is_some()
                    };
                    if aridade != n || !args.iter().all(ok) {
                        nao!();
                    }
                    e.pilha.truncate(e.pilha.len() - n - 1);
                    e.pilha.push(T::Obj(k));
                    self.a.novos.insert(ip, (g, args, ptr));
                    self.a.efeitos = true;
                    segue!()
                }
                let T::Func(g) = topo(&e, n) else { nao!() };
                let args: Vec<T> = e.pilha[e.pilha.len() - n..].to_vec();
                if !args.iter().all(|t| t.argumento()) {
                    nao!();
                }
                let Some(r) = self.ctx.chamar(g, &args) else {
                    nao!()
                };
                if self.ctx.efeitos_da_ultima() {
                    self.a.chamadas_com_efeito.insert(ip);
                }
                e.pilha.truncate(e.pilha.len() - n - 1);
                e.pilha.push(r);
                self.a.chamadas.insert(ip, (g, args, r));
                segue!()
            }
            Op::Retorna | Op::RetornaNulo => {
                if !self.funcao {
                    nao!();
                }
                let t = if op == Op::Retorna {
                    topo(&e, 0)
                } else {
                    T::Nulo
                };
                // um objeto que pode ser nulo aceita objeto e nulo da classe
                let cabe = match retorno_suposto {
                    Some(T::ObjN(k)) => t == T::Nulo || t.classe_ou_nulo() == Some(k),
                    r => t.guardavel() && Some(t) == r,
                };
                if !cabe {
                    return Err(());
                }
                self.a.retorno = retorno_suposto;
                Ok(Some(vec![]))
            }
            Op::SePadrao(slot, d) => {
                // os argumentos sempre chegam: o padrão nunca é calculado
                let (t, _) = self.var(&e, slot as usize);
                if !t.guardavel() && !matches!(t, T::Obj(_)) {
                    nao!();
                }
                Ok(Some(vec![(d as usize, e)]))
            }
            Op::ParaInicio(s, _) => {
                if self.var(&e, s as usize + 2).0 != T::Int {
                    nao!();
                }
                segue!()
            }
            Op::ParaTesta(s, d) => {
                let s = s as usize;
                if (0..3).any(|k| self.var(&e, s + k).0 != T::Int) {
                    nao!();
                }
                Ok(Some(vec![(d as usize, e.clone()), (prox, e)]))
            }
            Op::ParaIncr(s) => {
                let s = s as usize;
                if self.var(&e, s).0 != T::Int || self.var(&e, s + 2).0 != T::Int {
                    nao!();
                }
                self.por(&mut e, s, (T::Int, true));
                segue!()
            }
            Op::ParaReal => {
                match topo(&e, 0) {
                    T::Int => {
                        let n = e.pilha.len();
                        e.pilha[n - 1] = T::Real;
                    }
                    T::Real => {}
                    _ => nao!(),
                }
                segue!()
            }
            Op::ConfereFaixa(l, p) => {
                // Só a conferência de um número solto; vetores ficam com o
                // interpretador.
                let Some(l) = Largura::do_codigo(l) else {
                    nao!()
                };
                match (topo(&e, 0), l.eh_real()) {
                    (T::Int, false) | (T::Real, true) if p == 0 => {}
                    _ => nao!(),
                }
                segue!()
            }
            _ => nao!(),
        }
    }
}

/// Alvo de um salto (para marcar começos de bloco).
pub fn alvo(op: &Op) -> Option<usize> {
    match *op {
        Op::Pulo(d)
        | Op::PuloSeFalso(d)
        | Op::PuloSeVerdadeiro(d)
        | Op::PuloSeFalsoMantem(d)
        | Op::PuloSeVerdadeiroMantem(d)
        | Op::ParaTesta(_, d)
        | Op::SePadrao(_, d)
        | Op::IterProximo(_, d) => Some(d as usize),
        _ => None,
    }
}

/// Quanto cada instrução soma aos contadores (passos, comparações,
/// atribuições, chamadas, acessos), exatamente como o interpretador. As
/// chamadas são contadas pela função chamada.
pub fn custo(op: &Op) -> [u64; 5] {
    match op {
        Op::Igual | Op::Diferente | Op::Menor | Op::MenorIgual | Op::Maior | Op::MaiorIgual => {
            [1, 1, 0, 0, 0]
        }
        Op::GuardaLocal(_) | Op::GuardaGlobal(_) | Op::GuardaNome(_) | Op::GuardaCaptura(_) => {
            [1, 0, 1, 0, 0]
        }
        Op::Indice => [1, 0, 0, 0, 1],
        Op::GuardaIndice => [1, 0, 1, 0, 1],
        _ => [1, 0, 0, 0, 0],
    }
}
