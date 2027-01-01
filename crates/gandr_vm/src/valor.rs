//! Valores em tempo de execução.

use crate::{Fina, Lista, Resultado, Txt};
use gandr_bytecode::Proto;
use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::rc::Rc;

pub type Celula = Rc<RefCell<Valor>>;

/// Uma classe (ou interface, registro, enumeração, mescla) em tempo de execução.
pub struct ClasseRt {
    pub nome: Txt,
    pub global: u32,
    /// 0 classe, 1 interface, 2 registro, 3 enumeração, 4 mescla.
    pub tipo: u8,
    pub pai: Option<Rc<ClasseRt>>,
    /// Globais desta classe e de tudo de que ela herda (mães, interfaces, mesclas).
    pub ancestrais: Vec<u32>,
    /// Todos os campos de instância, os herdados primeiro.
    pub campos: Vec<Txt>,
    pub indice: crate::rapida::MapaRapido<Txt, usize>,
    /// Closures que dão os valores iniciais dos campos, da mãe mais distante à própria classe.
    pub iniciares: Vec<Valor>,
    /// Métodos de instância, inclusive os herdados.
    pub metodos: HashMap<Txt, Valor>,
    /// Acessores `obter` e `definir`, pelo nome do campo.
    pub obter: HashMap<Txt, Valor>,
    pub definir: HashMap<Txt, Valor>,
    pub estaticos: RefCell<HashMap<Txt, Valor>>,
    pub metodos_estaticos: HashMap<Txt, Valor>,
    pub variantes: Vec<(Txt, Vec<Txt>)>,
    /// Valores das variantes sem campos (criados uma vez).
    pub unitarias: RefCell<Vec<Option<Valor>>>,
    pub abstrata: bool,
    pub eh_erro: bool,
    pub decoradores: Vec<Txt>,
    pub decoradores_membros: Vec<(Txt, Vec<Txt>)>,
    /// Nomes dos métodos declarados na própria classe (para `refletir`).
    pub nomes_metodos: Vec<Txt>,
    pub nomes_estaticos: Vec<Txt>,
    /// Membros que não são públicos, inclusive os herdados: nome ->
    /// (global da classe dona, 1 protegido ou 2 privado).
    pub restritos: HashMap<Txt, (u32, u8)>,
    /// Campos declarados `real`, inclusive os herdados e os estáticos, e os
    /// de instância também pela posição em `campos`, um bit cada.
    pub reais: Vec<Txt>,
    pub campos_reais: u64,
    /// Número de série desta classe, único na execução e nunca repetido:
    /// é a chave dos caches inline da máquina (o endereço da classe poderia
    /// voltar a ser usado por outra depois de liberado).
    pub serial: u64,
    /// Os mesmos métodos de `metodos`, por posição, para os caches inline;
    /// `posicao_metodo` dá a posição pelo nome.
    pub vtabela: Vec<Valor>,
    pub posicao_metodo: HashMap<Txt, u32>,
    /// Os campos de um objeto novo depois dos `iniciares`, quando eles só
    /// guardam constantes (veja [`Molde`]).
    pub molde: RefCell<Molde>,
    /// O construtor, quando ele só guarda argumentos e constantes nos
    /// campos (veja `Vm::construir_com`): `None` enquanto ninguém olhou.
    pub simples: RefCell<Option<Option<Rc<ConstrutorSimples>>>>,
}

/// De onde vem o valor que um construtor simples guarda num campo.
#[derive(Debug)]
pub enum FonteCampo {
    /// Um argumento (0 é o próprio objeto).
    Local(usize),
    Valor(Valor),
}

/// Um construtor que só faz `isto.campo = argumento ou constante`.
#[derive(Debug)]
pub struct ConstrutorSimples {
    /// Quantos valores ele recebe, contando o objeto.
    pub aridade: usize,
    /// Quais deles são `real` (como em `Proto::reais`).
    pub reais: u64,
    /// O tamanho do código (as instruções que ele conta).
    pub instrucoes: u64,
    /// Cada guarda, na ordem: a fonte e a posição do campo.
    pub guardas: Vec<(FonteCampo, usize)>,
}

/// Valores iniciais dos campos já calculados. Quando todos os `iniciares` da
/// classe só guardam constantes nos campos (`isto.x = 0`), o primeiro objeto
/// roda os iniciares de verdade e guarda o resultado e o que eles somaram
/// nos contadores; os seguintes copiam os campos e somam o mesmo, sem
/// entrar em cada iniciar.
#[derive(Debug, Default)]
pub enum Molde {
    /// Ainda não se sabe (nenhum objeto criado).
    #[default]
    Desconhecido,
    /// Os iniciares fazem mais que guardar constantes.
    Nao,
    Pronto(Rc<MoldeCampos>),
}

#[derive(Debug)]
pub struct MoldeCampos {
    pub campos: Vec<Valor>,
    pub contadores: crate::observar::Contadores,
    /// Quanto os iniciares somam à conta da hora da coleta (as referências
    /// ao objeto que eles soltam).
    pub eventos: usize,
}

static SERIAL_CLASSE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

impl ClasseRt {
    /// Um número de série novo para uma classe que acaba de ser criada.
    pub fn novo_serial() -> u64 {
        SERIAL_CLASSE.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    }

    /// A tabela de métodos por posição, montada a partir de `metodos`.
    pub fn montar_vtabela(metodos: &HashMap<Txt, Valor>) -> (Vec<Valor>, HashMap<Txt, u32>) {
        let mut tabela = Vec::with_capacity(metodos.len());
        let mut posicao = HashMap::with_capacity(metodos.len());
        for (nome, f) in metodos {
            posicao.insert(nome.clone(), tabela.len() as u32);
            tabela.push(f.clone());
        }
        (tabela, posicao)
    }
}

impl std::fmt::Debug for ClasseRt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "<classe {}>", self.nome)
    }
}

impl ClasseRt {
    pub fn tipo_nome(&self) -> &'static str {
        match self.tipo {
            1 => "interface",
            2 => "registro",
            3 => "enumeração",
            4 => "mescla",
            _ => "classe",
        }
    }

    /// Método de instância pelo nome; aceita o nome com ou sem acento.
    pub fn metodo(&self, nome: &str) -> Option<&Valor> {
        self.metodos.get(nome).or_else(|| {
            // sem acentos, um nome ASCII fica igual: se ele não achou pelo
            // nome, só um nome acentuado pode ser o mesmo
            let todos_ascii = nome.is_ascii();
            let alvo = gandr_diagnosticos::sem_acentos(nome);
            self.metodos
                .iter()
                .find(|(k, _)| {
                    !(todos_ascii && k.is_ascii()) && gandr_diagnosticos::sem_acentos(k) == alvo
                })
                .map(|(_, v)| v)
        })
    }

    /// Campo estático procurado nesta classe e nas mães.
    pub fn estatico(&self, nome: &str) -> Option<Valor> {
        if let Some(v) = self.estaticos.borrow().get(nome) {
            return Some(v.clone());
        }
        self.pai.as_ref()?.estatico(nome)
    }

    /// Guarda num campo estático (da classe que o declarou).
    pub fn guardar_estatico(&self, nome: &str, v: Valor) -> bool {
        if self.estaticos.borrow().contains_key(nome) {
            self.estaticos.borrow_mut().insert(Txt::from(nome), v);
            return true;
        }
        match &self.pai {
            Some(p) => p.guardar_estatico(nome, v),
            None => false,
        }
    }

    pub fn metodo_estatico(&self, nome: &str) -> Option<Valor> {
        if let Some(v) = self.metodos_estaticos.get(nome) {
            return Some(v.clone());
        }
        self.pai.as_ref()?.metodo_estatico(nome)
    }
}

/// Instância de uma classe, valor de registro ou de enumeração.
pub struct Objeto {
    pub classe: Rc<ClasseRt>,
    pub id: u64,
    pub variante: Option<u16>,
    pub campos: RefCell<Vec<Valor>>,
    /// Número da última coleta que alcançou o objeto: vivo na coleta em
    /// andamento quando é o número dela. Uma coleta de outra máquina da
    /// mesma linha que passe por ele não o deixa marcado para esta.
    pub marca: std::cell::Cell<u32>,
}

impl Objeto {}

impl std::fmt::Debug for Objeto {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "<{} #{}>", self.classe.nome, self.id)
    }
}

/// Os campos saem por uma fila em vez de descer pela estrutura: uma lista
/// ligada longa não estoura a pilha do Rust ao ser liberada.
impl Drop for Objeto {
    fn drop(&mut self) {
        let campos = self.campos.get_mut();
        // outro objeto num campo não precisa de nada (é do monte)
        if campos
            .iter()
            .any(|c| !matches!(c, Valor::Objeto(_)) && c.endereco().is_some())
        {
            crate::memoria::soltar_todos_de(campos);
        }
    }
}

/// Os campos de um objeto novo (todos nulos). Os blocos pequenos de memória
/// já são guardados pelo alocador da máquina ([`crate::memoria`]), então
/// criar e soltar objetos num laço não vai ao sistema.
pub fn campos_novos(n: usize) -> Vec<Valor> {
    vec![Valor::Nulo; n]
}

/// Campos novos com os valores de `molde`.
pub fn campos_copiados(molde: &[Valor]) -> Vec<Valor> {
    molde.to_vec()
}

impl Objeto {
    /// Nomes dos campos deste objeto (os da variante, numa enumeração).
    pub fn nomes_campos(&self) -> Vec<Txt> {
        match self.variante {
            Some(v) => self.classe.variantes[v as usize].1.clone(),
            None => self.classe.campos.clone(),
        }
    }

    pub fn posicao(&self, nome: &str) -> Option<usize> {
        match self.variante {
            Some(v) => self.classe.variantes[v as usize]
                .1
                .iter()
                .position(|c| &**c == nome),
            None => self.classe.indice.get(nome).copied(),
        }
        .or_else(|| {
            let alvo = gandr_diagnosticos::sem_acentos(nome);
            let campos: &[Txt] = match self.variante {
                Some(v) => &self.classe.variantes[v as usize].1,
                None => &self.classe.campos,
            };
            campos
                .iter()
                .position(|c| gandr_diagnosticos::sem_acentos(c) == alvo)
        })
    }

    pub fn campo(&self, nome: &str) -> Option<Valor> {
        let i = self.posicao(nome)?;
        self.campos.borrow().get(i).cloned()
    }
}

/// Função com `@memorizar`: guarda os resultados já calculados.
#[derive(Debug)]
pub struct Memo {
    pub funcao: Valor,
    pub cache: RefCell<crate::rapida::MapaRapido<Chave, Valor>>,
    /// Objetos que entraram nas chaves pelo endereço: ficam vivos com a
    /// memória, para um objeto novo no mesmo lugar não achar o resultado
    /// de outro.
    pub presos: RefCell<Vec<Valor>>,
}

#[derive(Debug)]
pub struct Closure {
    pub proto: Rc<Proto>,
    pub capturas: Vec<Celula>,
}

impl Valor {
    /// Etiqueta (o primeiro byte, pelo `repr(u8)`) de `Valor::Objeto`: a
    /// posição dele na lista abaixo.
    pub const ETIQUETA_OBJETO: u8 = 15;
}

#[derive(Debug, Clone)]
#[repr(u8)]
pub enum Valor {
    Nulo,
    /// Argumento não informado (só existe durante a entrada numa função).
    Ausente,
    Logico(bool),
    Inteiro(i64),
    Real(f64),
    Caractere(char),
    Texto(Txt),
    Vetor(Rc<RefCell<Lista>>),
    Dicionario(Rc<RefCell<Dic>>),
    Tupla(Fina<Valor>),
    Funcao(Rc<Closure>),
    Nativa(u32),
    /// Início, fim e se o fim entra; numa caixa, para o `Valor` caber em
    /// 16 bytes.
    Intervalo(Rc<(i64, i64, bool)>),
    Celula(Celula),
    Iter(Rc<RefCell<Iterador>>),
    Objeto(crate::monte::Gc),
    Classe(Rc<ClasseRt>),
    /// Conjunto: um dicionário só com chaves (lembra a ordem de inserção).
    Conjunto(Rc<RefCell<Dic>>),
    Memo(Rc<Memo>),
    /// Valor opaco da biblioteca padrão (regex, arquivo aberto, data...).
    Nativo(Rc<Box<dyn crate::nativo::ValorNativo>>),
    /// Valores menos comuns (intervalo com passo, inteiro grande, decimal).
    Extra(Rc<crate::extra::Extra>),
}

#[derive(Debug)]
pub enum Iterador {
    Vetor(Rc<RefCell<Lista>>, usize),
    Lista(Vec<Valor>, usize),
    Intervalo(i64, i64, bool),
    /// Intervalo com passo e quantos números já saíram.
    Passo(crate::extra::Passo, i64),
    /// Objeto com `temPróximo()` e `próximo()`.
    Objeto(Valor),
}

impl Iterador {
    pub fn proximo(&mut self) -> Option<Valor> {
        match self {
            Iterador::Vetor(v, i) => {
                let r = v.borrow().get(*i).cloned();
                *i += 1;
                r
            }
            Iterador::Lista(v, i) => {
                let r = v.get(*i).cloned();
                *i += 1;
                r
            }
            Iterador::Intervalo(a, b, inc) => {
                let fim = if *inc { *a <= *b } else { *a < *b };
                if !fim {
                    return None;
                }
                let r = *a;
                match a.checked_add(1) {
                    Some(n) => *a = n,
                    None => {
                        *b = i64::MIN;
                        *inc = false;
                    }
                }
                Some(Valor::Inteiro(r))
            }
            Iterador::Passo(p, i) => {
                if *i >= p.tamanho() {
                    return None;
                }
                let r = p.n_esimo(*i);
                *i += 1;
                Some(Valor::Inteiro(r))
            }
            Iterador::Objeto(_) => None,
        }
    }
}

/// Chave de dicionário: só valores com igualdade exata.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Chave {
    Nulo,
    Logico(bool),
    Inteiro(i64),
    Caractere(char),
    Texto(Txt),
    Tupla(Vec<Chave>),
    /// Registro ou variante: igualdade pelo conteúdo.
    Valor(usize, Option<u16>, Vec<Chave>),
    /// Objeto comum: igualdade pela identidade.
    Identidade(usize),
    /// Objeto de classe com `==` e `dispersão()`: o valor da dispersão e a
    /// vaga entre os objetos diferentes com a mesma dispersão. Só a máquina
    /// cria esta chave (`Vm::chave_em`), porque precisa chamar o `==`.
    Dispersao(i64, u32),
}

/// Registros aninhados mais fundo do que isto não viram chave (um registro
/// que contém a si mesmo não trava o programa).
const CHAVE_PROFUNDIDADE: usize = 64;

impl Chave {
    pub fn de(v: &Valor) -> Option<Chave> {
        Chave::de_em(v, 0)
    }

    fn de_em(v: &Valor, nivel: usize) -> Option<Chave> {
        if nivel > CHAVE_PROFUNDIDADE {
            return None;
        }
        Some(match v {
            Valor::Nulo => Chave::Nulo,
            Valor::Logico(b) => Chave::Logico(*b),
            Valor::Inteiro(n) => Chave::Inteiro(*n),
            Valor::Caractere(c) => Chave::Caractere(*c),
            Valor::Texto(t) => Chave::Texto(t.clone()),
            Valor::Tupla(t) => Chave::Tupla(
                t.iter()
                    .map(|x| Chave::de_em(x, nivel + 1))
                    .collect::<Option<_>>()?,
            ),
            Valor::Objeto(o) if matches!(o.classe.tipo, 2 | 3) => Chave::Valor(
                Rc::as_ptr(&o.classe) as usize,
                o.variante,
                o.campos
                    .try_borrow()
                    .ok()?
                    .iter()
                    .map(|x| Chave::de_em(x, nivel + 1))
                    .collect::<Option<_>>()?,
            ),
            Valor::Objeto(o) => Chave::Identidade(crate::monte::Gc::as_ptr(o) as usize),
            _ => return None,
        })
    }
}

/// Dicionário que lembra a ordem de inserção.
///
/// As entradas ficam num vetor, na ordem; os índices só apontam a posição.
/// Chaves inteiras e de texto (as mais comuns) têm índices próprios, com
/// vagas menores e uma dispersão mais curta que a da chave geral.
#[derive(Debug, Default, Clone)]
pub struct Dic {
    pub entradas: Vec<(Valor, Valor)>,
    inteiros: crate::rapida::MapaRapido<i64, usize>,
    textos: crate::rapida::MapaRapido<Txt, usize>,
    indice: crate::rapida::MapaRapido<Chave, usize>,
}

impl Dic {
    #[inline]
    fn achar(&self, k: &Chave) -> Option<usize> {
        match k {
            Chave::Inteiro(n) => self.inteiros.get(n).copied(),
            Chave::Texto(t) => self.textos.get(t).copied(),
            k => self.indice.get(k).copied(),
        }
    }

    pub fn obter(&self, k: &Chave) -> Option<&Valor> {
        self.achar(k).map(|i| &self.entradas[i].1)
    }

    /// `d[n]` com chave inteira, sem montar a chave.
    #[inline]
    pub fn obter_inteiro(&self, n: i64) -> Option<&Valor> {
        self.inteiros.get(&n).map(|i| &self.entradas[*i].1)
    }

    pub fn contem(&self, k: &Chave) -> bool {
        self.achar(k).is_some()
    }

    /// A posição da entrada da chave `k` em `entradas`.
    pub fn posicao(&self, k: &Chave) -> Option<usize> {
        self.achar(k)
    }

    /// O lugar do valor da chave `k`, para trocar sem montar outra chave.
    pub fn valor_mut(&mut self, k: &Chave) -> Option<&mut Valor> {
        self.achar(k).map(|i| &mut self.entradas[i].1)
    }

    pub fn inserir(&mut self, k: Chave, chave: Valor, valor: Valor) {
        let pos = self.entradas.len();
        let novo = match k {
            Chave::Inteiro(n) => match self.inteiros.entry(n) {
                std::collections::hash_map::Entry::Occupied(e) => Err(*e.get()),
                std::collections::hash_map::Entry::Vacant(e) => Ok(*e.insert(pos)),
            },
            Chave::Texto(t) => match self.textos.entry(t) {
                std::collections::hash_map::Entry::Occupied(e) => Err(*e.get()),
                std::collections::hash_map::Entry::Vacant(e) => Ok(*e.insert(pos)),
            },
            k => match self.indice.entry(k) {
                std::collections::hash_map::Entry::Occupied(e) => Err(*e.get()),
                std::collections::hash_map::Entry::Vacant(e) => Ok(*e.insert(pos)),
            },
        };
        match novo {
            Ok(_) => self.entradas.push((chave, valor)),
            Err(i) => self.entradas[i].1 = valor,
        }
    }

    /// `d[n] = valor` com chave inteira (uma busca só).
    #[inline]
    pub fn guardar_inteiro(&mut self, n: i64, valor: Valor) {
        let pos = self.entradas.len();
        match self.inteiros.entry(n) {
            std::collections::hash_map::Entry::Occupied(e) => self.entradas[*e.get()].1 = valor,
            std::collections::hash_map::Entry::Vacant(e) => {
                e.insert(pos);
                self.entradas.push((Valor::Inteiro(n), valor));
            }
        }
    }

    /// O valor guardado como chave em `k` (o objeto original, por exemplo).
    pub fn chave_guardada(&self, k: &Chave) -> Option<&Valor> {
        self.achar(k).map(|i| &self.entradas[i].0)
    }

    pub fn remover(&mut self, k: &Chave) -> Option<Valor> {
        let i = match k {
            Chave::Inteiro(n) => self.inteiros.remove(n)?,
            Chave::Texto(t) => self.textos.remove(t)?,
            k => self.indice.remove(k)?,
        };
        // as vagas de uma dispersão ficam seguidas: a última ocupa a que saiu
        if let Chave::Dispersao(h, vaga) = k {
            let mut ultima = *vaga;
            while self.indice.contains_key(&Chave::Dispersao(*h, ultima + 1)) {
                ultima += 1;
            }
            if ultima > *vaga {
                if let Some(pos) = self.indice.remove(&Chave::Dispersao(*h, ultima)) {
                    self.indice.insert(Chave::Dispersao(*h, *vaga), pos);
                }
            }
        }
        let (_, v) = self.entradas.remove(i);
        for pos in self
            .indice
            .values_mut()
            .chain(self.inteiros.values_mut())
            .chain(self.textos.values_mut())
        {
            if *pos > i {
                *pos -= 1;
            }
        }
        Some(v)
    }

    pub fn limpar(&mut self) {
        self.entradas.clear();
        self.inteiros.clear();
        self.textos.clear();
        self.indice.clear();
    }

    pub fn len(&self) -> usize {
        self.entradas.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entradas.is_empty()
    }
}

impl Valor {
    pub fn texto(s: &str) -> Valor {
        Valor::Texto(Txt::from(s))
    }

    /// `a` seguido de `b`, copiando cada um uma vez só, direto para o texto
    /// novo (sem passar por um `String` intermediário).
    pub fn texto_concatenado(a: &str, b: &str) -> Valor {
        Valor::Texto(Txt::de_partes(&[a, b]))
    }

    pub fn vetor(v: Vec<Valor>) -> Valor {
        Valor::Vetor(Rc::new(RefCell::new(Lista::from(v))))
    }

    pub fn tupla(v: Vec<Valor>) -> Valor {
        Valor::Tupla(Fina::from(v))
    }

    pub fn intervalo(inicio: i64, fim: i64, inclusivo: bool) -> Valor {
        Valor::Intervalo(Rc::new((inicio, fim, inclusivo)))
    }

    /// Um valor opaco da biblioteca padrão.
    pub fn nativo(n: impl crate::nativo::ValorNativo + 'static) -> Valor {
        Valor::Nativo(Rc::new(Box::new(n)))
    }

    pub fn nome_tipo(&self) -> &'static str {
        match self {
            Valor::Nulo | Valor::Ausente => "nulo",
            Valor::Logico(_) => "lógico",
            Valor::Inteiro(_) => "inteiro",
            Valor::Real(_) => "real",
            Valor::Caractere(_) => "caractere",
            Valor::Texto(_) => "texto",
            Valor::Vetor(_) => "vetor",
            Valor::Dicionario(_) => "dicionário",
            Valor::Tupla(_) => "tupla",
            Valor::Funcao(_) | Valor::Nativa(_) => "função",
            Valor::Intervalo(..) => "intervalo",
            Valor::Extra(e) => match &**e {
                crate::extra::Extra::Passo(_) => "intervalo",
                crate::extra::Extra::Grande(_) => "inteiroGrande",
                crate::extra::Extra::Decimal(_) => "decimal",
            },
            Valor::Celula(_) | Valor::Iter(_) => "interno",
            Valor::Objeto(_) => "objeto",
            Valor::Classe(_) => "classe",
            Valor::Conjunto(_) => "conjunto",
            Valor::Memo(_) => "função",
            Valor::Nativo(n) => n.nome_tipo(),
        }
    }

    /// Nome do tipo para mensagens: o nome da classe, para objetos.
    pub fn descrever_tipo(&self) -> String {
        match self {
            Valor::Objeto(o) => o.classe.nome.to_string(),
            Valor::Classe(c) => format!("a classe {}", c.nome),
            v => v.nome_tipo().to_string(),
        }
    }

    pub fn como_real(&self) -> Option<f64> {
        match self {
            Valor::Inteiro(n) => Some(*n as f64),
            Valor::Real(r) => Some(*r),
            _ => None,
        }
    }

    /// Igualdade de valor (estrutural para coleções). Estruturas cíclicas e
    /// muito aninhadas não usam a pilha do Rust: a comparação percorre uma
    /// lista de pares pendentes e lembra os pares de coleções já comparados
    /// (um par que reaparece num ciclo conta como igual).
    pub fn igual(&self, outro: &Valor) -> bool {
        match igual_raso(self, outro) {
            Raso::Sim => true,
            Raso::Nao => false,
            Raso::Fundo => igual_fundo(self, outro, &mut |_, _| Ok(None)).unwrap_or(false),
        }
    }

    /// A igualdade em que `objetos` decide os pares de objetos, os de dentro das
    /// coleções também: a máquina chama ali o `operador ==` da classe.
    pub(crate) fn igual_com(
        &self,
        outro: &Valor,
        objetos: &mut dyn FnMut(&Valor, &Valor) -> Resultado<Option<bool>>,
    ) -> Resultado<bool> {
        match (self, outro) {
            (Valor::Objeto(_), Valor::Objeto(_)) => igual_fundo(self, outro, objetos),
            _ => match igual_raso(self, outro) {
                Raso::Sim => Ok(true),
                Raso::Nao => Ok(false),
                Raso::Fundo => igual_fundo(self, outro, objetos),
            },
        }
    }

    /// Endereço do conteúdo compartilhado de uma coleção, objeto ou função
    /// (identifica o valor no montão, para detectar ciclos).
    /// Pode participar de um ciclo (coleção, objeto, célula ou função com
    /// capturas)? Funções sem capturas e valores simples não podem.
    #[inline]
    pub fn pode_ter_ciclo(&self) -> bool {
        match self {
            Valor::Funcao(f) => !f.capturas.is_empty(),
            Valor::Vetor(_)
            | Valor::Dicionario(_)
            | Valor::Conjunto(_)
            | Valor::Objeto(_)
            | Valor::Celula(_)
            | Valor::Tupla(_)
            | Valor::Iter(_)
            | Valor::Memo(_) => true,
            _ => false,
        }
    }

    pub fn endereco(&self) -> Option<usize> {
        fn e<T: ?Sized>(r: &Rc<T>) -> usize {
            Rc::as_ptr(r) as *const u8 as usize
        }
        Some(match self {
            Valor::Vetor(x) => e(x),
            Valor::Dicionario(x) | Valor::Conjunto(x) => e(x),
            Valor::Tupla(x) => Fina::endereco(x),
            Valor::Objeto(x) => crate::monte::Gc::as_ptr(x) as usize,
            Valor::Funcao(x) => e(x),
            Valor::Celula(x) => e(x),
            Valor::Iter(x) => e(x),
            Valor::Memo(x) => e(x),
            _ => return None,
        })
    }

    /// Cópia profunda: vetores, dicionários, conjuntos e tuplas novos em todos
    /// os níveis (objetos e funções continuam compartilhados). Uma coleção
    /// que aparece duas vezes, ou num ciclo, é copiada uma vez só, e a cópia
    /// tem o mesmo desenho (o ciclo continua ciclo, entre as cópias).
    pub fn clonar_profundo(&self) -> Valor {
        clonar_profundo(self)
    }

    /// Ordem entre números, textos e caracteres.
    pub fn comparar(&self, outro: &Valor) -> Option<Ordering> {
        match (self, outro) {
            (Valor::Inteiro(a), Valor::Inteiro(b)) => Some(a.cmp(b)),
            (Valor::Inteiro(_) | Valor::Real(_), Valor::Inteiro(_) | Valor::Real(_)) => {
                self.como_real()?.partial_cmp(&outro.como_real()?)
            }
            (Valor::Texto(a), Valor::Texto(b)) => Some(a.cmp(b)),
            (Valor::Caractere(a), Valor::Caractere(b)) => Some(a.cmp(b)),
            (Valor::Logico(a), Valor::Logico(b)) => Some(a.cmp(b)),
            (Valor::Extra(_), _) | (_, Valor::Extra(_)) => crate::exatos::comparar(self, outro),
            (Valor::Tupla(a), Valor::Tupla(b)) => {
                for (x, y) in a.iter().zip(b.iter()) {
                    match x.comparar(y)? {
                        Ordering::Equal => continue,
                        o => return Some(o),
                    }
                }
                Some(a.len().cmp(&b.len()))
            }
            (Valor::Nativo(a), Valor::Nativo(b)) => a.comparar(&***b),
            _ => None,
        }
    }

    /// Texto que `escreva` e `texto()` mostram.
    pub fn exibir(&self, nomes_nativas: &[&str]) -> String {
        let mut s = String::new();
        exibir_em(
            &mut s,
            self,
            false,
            nomes_nativas,
            &mut Vec::new(),
            &mut |_| None,
        );
        s
    }

    /// Como `exibir`, mas `objeto` pode dar o texto de um objeto (o `paraTexto` dele).
    pub fn exibir_com(
        &self,
        nomes_nativas: &[&str],
        literal: bool,
        objeto: &mut dyn FnMut(&Valor) -> Option<String>,
    ) -> String {
        let mut s = String::new();
        exibir_em(
            &mut s,
            self,
            literal,
            nomes_nativas,
            &mut Vec::new(),
            objeto,
        );
        s
    }

    /// Como o valor aparece dentro de uma coleção: textos com aspas, caracteres com crase.
    pub fn exibir_literal(&self, nomes_nativas: &[&str]) -> String {
        let mut s = String::new();
        exibir_em(
            &mut s,
            self,
            true,
            nomes_nativas,
            &mut Vec::new(),
            &mut |_| None,
        );
        s
    }
}

/// Resultado da comparação que não precisa olhar dentro das coleções.
enum Raso {
    Sim,
    Nao,
    /// São coleções (ou registros) diferentes: comparar o conteúdo.
    Fundo,
}

fn igual_raso(a: &Valor, b: &Valor) -> Raso {
    let r = |x: bool| if x { Raso::Sim } else { Raso::Nao };
    match (a, b) {
        (Valor::Nulo | Valor::Ausente, Valor::Nulo | Valor::Ausente) => Raso::Sim,
        (Valor::Logico(x), Valor::Logico(y)) => r(x == y),
        (Valor::Inteiro(x), Valor::Inteiro(y)) => r(x == y),
        (Valor::Inteiro(_) | Valor::Real(_), Valor::Inteiro(_) | Valor::Real(_)) => {
            r(a.como_real() == b.como_real())
        }
        (Valor::Caractere(x), Valor::Caractere(y)) => r(x == y),
        (Valor::Texto(x), Valor::Texto(y)) => r(x == y),
        (Valor::Vetor(x), Valor::Vetor(y)) => {
            if Rc::ptr_eq(x, y) {
                Raso::Sim
            } else {
                Raso::Fundo
            }
        }
        (Valor::Tupla(x), Valor::Tupla(y)) => {
            if Fina::ptr_eq(x, y) {
                Raso::Sim
            } else if x.len() != y.len() {
                Raso::Nao
            } else {
                Raso::Fundo
            }
        }
        (Valor::Dicionario(x), Valor::Dicionario(y)) | (Valor::Conjunto(x), Valor::Conjunto(y)) => {
            if Rc::ptr_eq(x, y) {
                Raso::Sim
            } else {
                Raso::Fundo
            }
        }
        (Valor::Funcao(x), Valor::Funcao(y)) => r(Rc::ptr_eq(x, y)),
        (Valor::Nativa(x), Valor::Nativa(y)) => r(x == y),
        (Valor::Intervalo(x), Valor::Intervalo(y)) => r(x == y),
        (Valor::Objeto(x), Valor::Objeto(y)) => {
            if crate::monte::Gc::ptr_eq(x, y) {
                Raso::Sim
            } else if Rc::ptr_eq(&x.classe, &y.classe)
                && matches!(x.classe.tipo, 2 | 3)
                && x.variante == y.variante
            {
                Raso::Fundo
            } else {
                Raso::Nao
            }
        }
        (Valor::Classe(x), Valor::Classe(y)) => r(Rc::ptr_eq(x, y)),
        (Valor::Memo(x), Valor::Memo(y)) => r(Rc::ptr_eq(x, y)),
        (Valor::Nativo(x), Valor::Nativo(y)) => r(Rc::ptr_eq(x, y) || x.igual(&***y)),
        (Valor::Extra(x), Valor::Extra(y))
            if matches!(
                (&**x, &**y),
                (crate::extra::Extra::Passo(_), crate::extra::Extra::Passo(_))
            ) =>
        {
            match (&**x, &**y) {
                (crate::extra::Extra::Passo(p), crate::extra::Extra::Passo(q)) => r(p == q),
                _ => Raso::Nao,
            }
        }
        // inteiro grande e decimal comparam com os outros números pelo valor
        (Valor::Extra(_), _) | (_, Valor::Extra(_)) => {
            r(crate::exatos::comparar(a, b) == Some(Ordering::Equal))
        }
        _ => Raso::Nao,
    }
}

/// Compara as partes de `a` e `b`. `objetos` decide antes cada par de objetos;
/// com `None`, vale a igualdade de sempre.
fn igual_fundo(
    a: &Valor,
    b: &Valor,
    objetos: &mut dyn FnMut(&Valor, &Valor) -> Resultado<Option<bool>>,
) -> Resultado<bool> {
    let mut pendentes: Vec<(Valor, Valor)> = vec![(a.clone(), b.clone())];
    let mut vistos: HashSet<(usize, usize)> = HashSet::new();
    while let Some((x, y)) = pendentes.pop() {
        if let (Valor::Objeto(_), Valor::Objeto(_)) = (&x, &y) {
            match objetos(&x, &y)? {
                Some(true) => continue,
                Some(false) => return Ok(false),
                None => {}
            }
        }
        match igual_raso(&x, &y) {
            Raso::Sim => continue,
            Raso::Nao => return Ok(false),
            Raso::Fundo => {}
        }
        let par = (x.endereco().unwrap_or(0), y.endereco().unwrap_or(0));
        if !vistos.insert(par) {
            continue;
        }
        match (&x, &y) {
            (Valor::Vetor(p), Valor::Vetor(q)) => {
                let (p, q) = (p.borrow(), q.borrow());
                if p.len() != q.len() {
                    return Ok(false);
                }
                pendentes.extend(p.iter().cloned().zip(q.iter().cloned()));
            }
            (Valor::Tupla(p), Valor::Tupla(q)) => {
                pendentes.extend(p.iter().cloned().zip(q.iter().cloned()));
            }
            (Valor::Dicionario(p), Valor::Dicionario(q)) => {
                let (p, q) = (p.borrow(), q.borrow());
                if p.len() != q.len() {
                    return Ok(false);
                }
                for (k, v) in &p.entradas {
                    match Chave::de(k).and_then(|k| q.obter(&k)) {
                        Some(w) => pendentes.push((v.clone(), w.clone())),
                        None => return Ok(false),
                    }
                }
            }
            (Valor::Conjunto(p), Valor::Conjunto(q)) => {
                let (p, q) = (p.borrow(), q.borrow());
                if p.len() != q.len()
                    || !p
                        .entradas
                        .iter()
                        .all(|(k, _)| Chave::de(k).is_some_and(|k| q.contem(&k)))
                {
                    return Ok(false);
                }
            }
            (Valor::Objeto(p), Valor::Objeto(q)) => {
                let (p, q) = (p.campos.borrow(), q.campos.borrow());
                if p.len() != q.len() {
                    return Ok(false);
                }
                pendentes.extend(p.iter().cloned().zip(q.iter().cloned()));
            }
            _ => return Ok(false),
        }
    }
    Ok(true)
}

/// Endereço das coleções que a cópia profunda refaz.
fn copiavel(v: &Valor) -> Option<usize> {
    match v {
        Valor::Vetor(_) | Valor::Dicionario(_) | Valor::Conjunto(_) | Valor::Tupla(_) => {
            v.endereco()
        }
        _ => None,
    }
}

fn clonar_profundo(v: &Valor) -> Valor {
    let Some(raiz) = copiavel(v) else {
        return v.clone();
    };
    enum Tarefa {
        Visitar(Valor),
        Montar(Valor),
    }
    // Vetores, dicionários e conjuntos ganham a cópia (vazia) ao serem
    // visitados, então um ciclo já encontra a cópia pronta. Tuplas são
    // imutáveis: a cópia nasce depois dos filhos.
    let mut copias: HashMap<usize, Valor> = HashMap::new();
    let mut em_andamento: HashSet<usize> = HashSet::new();
    let mut tarefas = vec![Tarefa::Visitar(v.clone())];
    while let Some(t) = tarefas.pop() {
        match t {
            Tarefa::Visitar(x) => {
                let Some(e) = copiavel(&x) else { continue };
                if copias.contains_key(&e) || !em_andamento.insert(e) {
                    continue;
                }
                let filhos: Vec<Valor> = match &x {
                    Valor::Vetor(a) => {
                        copias.insert(e, Valor::vetor(Vec::new()));
                        a.borrow().to_vec()
                    }
                    Valor::Dicionario(d) => {
                        copias.insert(e, Valor::Dicionario(Rc::default()));
                        d.borrow().entradas.iter().map(|(_, x)| x.clone()).collect()
                    }
                    Valor::Conjunto(_) => {
                        copias.insert(e, Valor::Conjunto(Rc::default()));
                        Vec::new()
                    }
                    Valor::Tupla(t) => t.to_vec(),
                    _ => Vec::new(),
                };
                tarefas.push(Tarefa::Montar(x));
                tarefas.extend(filhos.into_iter().map(Tarefa::Visitar));
            }
            Tarefa::Montar(x) => {
                let Some(e) = copiavel(&x) else { continue };
                let mapear = |f: &Valor| match copiavel(f).and_then(|ef| copias.get(&ef)) {
                    Some(c) => c.clone(),
                    None => f.clone(),
                };
                match &x {
                    Valor::Vetor(a) => {
                        let itens: Vec<Valor> = a.borrow().iter().map(mapear).collect();
                        if let Some(Valor::Vetor(n)) = copias.get(&e) {
                            *n.borrow_mut() = itens.into();
                        }
                    }
                    Valor::Dicionario(d) => {
                        let mut n = Dic::default();
                        for (k, x) in &d.borrow().entradas {
                            if let Some(c) = Chave::de(k) {
                                n.inserir(c, k.clone(), mapear(x));
                            }
                        }
                        if let Some(Valor::Dicionario(alvo)) = copias.get(&e) {
                            *alvo.borrow_mut() = n;
                        }
                    }
                    Valor::Conjunto(d) => {
                        let n = d.borrow().clone();
                        if let Some(Valor::Conjunto(alvo)) = copias.get(&e) {
                            *alvo.borrow_mut() = n;
                        }
                    }
                    Valor::Tupla(t) => {
                        let n = Valor::tupla(t.iter().map(mapear).collect());
                        copias.insert(e, n);
                    }
                    _ => {}
                }
            }
        }
    }
    copias.remove(&raiz).unwrap_or_else(|| v.clone())
}

pub fn exibir_real(r: f64) -> String {
    if r.is_nan() {
        "NaN".into()
    } else if r.is_infinite() {
        if r > 0.0 {
            "infinito".into()
        } else {
            "-infinito".into()
        }
    } else if r.fract() == 0.0 && r.abs() < 1e16 {
        format!("{r:.1}")
    } else {
        let s = format!("{r}");
        if s.contains('e') {
            s
        } else if s.len() < 24 {
            if s.contains('.') {
                s
            } else {
                s + ".0"
            }
        } else {
            format!("{r:e}")
        }
    }
}

type Objetos<'a> = &'a mut dyn FnMut(&Valor) -> Option<String>;

/// Escreve `v` em `s`. `caminho` guarda as coleções que estão sendo
/// escritas agora (da mais externa à atual): uma coleção que contém a si
/// mesma aparece como `[...]`, `{...}`, `#{...}`, `(...)` ou `Nome(...)`.
fn exibir_em(
    s: &mut String,
    v: &Valor,
    dentro: bool,
    nn: &[&str],
    caminho: &mut Vec<usize>,
    ob: Objetos,
) {
    if caminho.len() > 64 {
        s.push_str("...");
        return;
    }
    let ciclo = v.endereco().is_some_and(|e| caminho.contains(&e));
    if ciclo {
        match v {
            Valor::Vetor(_) => return s.push_str("[...]"),
            Valor::Dicionario(_) => return s.push_str("{...}"),
            Valor::Conjunto(_) => return s.push_str("#{...}"),
            Valor::Tupla(_) => return s.push_str("(...)"),
            Valor::Objeto(o) => {
                if let Some(t) = ob(v) {
                    s.push_str(&t);
                    return;
                }
                let nome = match o.variante {
                    Some(i) => o.classe.variantes[i as usize].0.clone(),
                    None => o.classe.nome.clone(),
                };
                let _ = write!(s, "{nome}(...)");
                return;
            }
            _ => {}
        }
    }
    let empilhou = match v {
        Valor::Vetor(_)
        | Valor::Dicionario(_)
        | Valor::Conjunto(_)
        | Valor::Tupla(_)
        | Valor::Objeto(_) => {
            caminho.push(v.endereco().unwrap_or(0));
            true
        }
        _ => false,
    };
    exibir_dentro(s, v, dentro, nn, caminho, ob);
    if empilhou {
        caminho.pop();
    }
}

/// Escreve em `s` um valor simples (nulo, lógico, número, caractere ou
/// texto) como `exibir` o mostraria, sem alocar nada além de `s`. Devolve
/// `false`, sem escrever, para os outros valores.
pub fn exibir_simples_em(s: &mut String, v: &Valor) -> bool {
    match v {
        Valor::Texto(t) => {
            s.push_str(t);
            true
        }
        Valor::Inteiro(n) => {
            escrever_inteiro(s, *n);
            true
        }
        Valor::Caractere(c) => {
            s.push(*c);
            true
        }
        Valor::Nulo | Valor::Ausente | Valor::Logico(_) | Valor::Real(_) => {
            exibir_dentro(s, v, false, &[], &mut Vec::new(), &mut |_| None);
            true
        }
        _ => false,
    }
}

/// Os algarismos de `n` no fim de `s`, sem passar pela formatação do Rust
/// (o mesmo texto que `{n}`).
#[inline]
pub fn escrever_inteiro(s: &mut String, n: i64) {
    let mut b = [0u8; 20];
    let mut i = b.len();
    let mut m = n.unsigned_abs();
    loop {
        i -= 1;
        b[i] = b'0' + (m % 10) as u8;
        m /= 10;
        if m == 0 {
            break;
        }
    }
    if n < 0 {
        s.push('-');
    }
    // SAFETY: só algarismos ASCII.
    s.push_str(unsafe { std::str::from_utf8_unchecked(&b[i..]) });
}

fn exibir_dentro(
    s: &mut String,
    v: &Valor,
    dentro: bool,
    nn: &[&str],
    caminho: &mut Vec<usize>,
    ob: Objetos,
) {
    match v {
        Valor::Nulo | Valor::Ausente => s.push_str("nulo"),
        Valor::Logico(b) => s.push_str(if *b { "verdadeiro" } else { "falso" }),
        Valor::Inteiro(n) => escrever_inteiro(s, *n),
        Valor::Real(r) => s.push_str(&exibir_real(*r)),
        Valor::Caractere(c) => {
            if dentro {
                let _ = write!(s, "`{c}`");
            } else {
                s.push(*c);
            }
        }
        Valor::Texto(t) => {
            if dentro {
                let _ = write!(s, "{t:?}");
            } else {
                s.push_str(t);
            }
        }
        Valor::Vetor(v) => {
            s.push('[');
            for (i, x) in v.borrow().iter().enumerate() {
                if i > 0 {
                    s.push_str(", ");
                }
                exibir_em(s, x, true, nn, caminho, ob);
            }
            s.push(']');
        }
        Valor::Tupla(t) => {
            s.push('(');
            for (i, x) in t.iter().enumerate() {
                if i > 0 {
                    s.push_str(", ");
                }
                exibir_em(s, x, true, nn, caminho, ob);
            }
            if t.len() == 1 {
                s.push(',');
            }
            s.push(')');
        }
        Valor::Dicionario(d) => {
            let d = d.borrow();
            if d.is_empty() {
                s.push_str("{:}");
                return;
            }
            s.push('{');
            for (i, (k, x)) in d.entradas.iter().enumerate() {
                if i > 0 {
                    s.push_str(", ");
                }
                exibir_em(s, k, true, nn, caminho, ob);
                s.push_str(": ");
                exibir_em(s, x, true, nn, caminho, ob);
            }
            s.push('}');
        }
        Valor::Funcao(c) => {
            let _ = write!(s, "<função {}>", c.proto.nome);
        }
        Valor::Nativa(i) => {
            let _ = write!(
                s,
                "<função {}>",
                nn.get(*i as usize).copied().unwrap_or("nativa")
            );
        }
        Valor::Intervalo(f) => {
            let (a, b, inc) = **f;
            let _ = write!(s, "{a}..{}{b}", if inc { "=" } else { "" });
        }
        Valor::Extra(e) => match &**e {
            crate::extra::Extra::Passo(p) => s.push_str(&p.exibir()),
            crate::extra::Extra::Grande(g) => {
                let _ = write!(s, "{g}");
            }
            crate::extra::Extra::Decimal(d) => {
                let _ = write!(s, "{d}");
            }
        },
        Valor::Celula(c) => exibir_em(s, &c.borrow(), dentro, nn, caminho, ob),
        Valor::Iter(_) => s.push_str("<iterador>"),
        Valor::Objeto(o) => {
            if let Some(t) = ob(v) {
                s.push_str(&t);
                return;
            }
            let c = &o.classe;
            if c.eh_erro {
                let msg = o.campo("mensagem").unwrap_or(Valor::Nulo);
                let _ = write!(s, "{}", c.nome);
                if let Valor::Texto(m) = &msg {
                    if !m.is_empty() {
                        let _ = write!(s, ": {m}");
                    }
                }
                return;
            }
            if eh_medicao(c) {
                s.push_str(&texto_medicao(&o.campos.borrow()));
                return;
            }
            let (nome, nomes): (Txt, Vec<Txt>) = match (c.tipo, o.variante) {
                (3, Some(i)) => (
                    c.variantes[i as usize].0.clone(),
                    c.variantes[i as usize].1.clone(),
                ),
                (2, _) => (c.nome.clone(), c.campos.clone()),
                _ => {
                    let _ = write!(s, "<{} #{}>", c.nome, o.id);
                    return;
                }
            };
            s.push_str(&nome);
            if c.tipo == 3 && nomes.is_empty() {
                return;
            }
            s.push('(');
            let campos = o.campos.borrow().clone();
            for (i, (n, x)) in nomes.iter().zip(campos.iter()).enumerate() {
                if i > 0 {
                    s.push_str(", ");
                }
                let _ = write!(s, "{n}: ");
                exibir_em(s, x, true, nn, caminho, ob);
            }
            s.push(')');
        }
        Valor::Classe(c) => {
            let _ = write!(s, "<{} {}>", c.tipo_nome(), c.nome);
        }
        Valor::Conjunto(d) => {
            let itens: Vec<Valor> = d.borrow().entradas.iter().map(|(k, _)| k.clone()).collect();
            s.push_str("#{");
            for (i, x) in itens.iter().enumerate() {
                if i > 0 {
                    s.push_str(", ");
                }
                exibir_em(s, x, true, nn, caminho, ob);
            }
            s.push('}');
        }
        Valor::Memo(m) => exibir_em(s, &m.funcao, dentro, nn, caminho, ob),
        Valor::Nativo(n) => s.push_str(&n.exibir()),
    }
}

/// Número com `casas` decimais e vírgula, como se escreve no Brasil.
/// O registro embutido `Medição` (resultado de `medir { }`).
pub fn eh_medicao(c: &ClasseRt) -> bool {
    let k = gandr_diagnosticos::CLASSES_EXTRAS
        .iter()
        .position(|n| *n == "Medicao")
        .unwrap_or(usize::MAX);
    c.tipo == 2
        && c.global as usize == gandr_diagnosticos::CLASSES_ERRO.len() + k
        && &*c.nome == "Medicao"
}

/// Um dos registros embutidos de `CLASSES_EXTRAS`, pelo nome.
pub fn eh_embutida(c: &ClasseRt, nome: &str) -> bool {
    let k = gandr_diagnosticos::CLASSES_EXTRAS
        .iter()
        .position(|n| *n == nome)
        .unwrap_or(usize::MAX);
    c.global as usize == gandr_diagnosticos::CLASSES_ERRO.len().wrapping_add(k) && &*c.nome == nome
}

/// Texto de uma medição: "Medição: 3 comparações, 1 troca, ..., 0,012 ms".
pub fn texto_medicao(campos: &[Valor]) -> String {
    const NOMES: [(&str, &str); 7] = [
        ("comparação", "comparacoes"),
        ("troca", "trocas"),
        ("atribuição", "atribuicoes"),
        ("acesso", "acessos"),
        ("chamada", "chamadas"),
        ("alocação", "alocacoes"),
        ("passo", "passos"),
    ];
    let mut partes = Vec::new();
    for (i, (um, varios)) in NOMES.iter().enumerate() {
        let n = match campos.get(i) {
            Some(Valor::Inteiro(n)) => *n,
            _ => 0,
        };
        partes.push(format!("{n} {}", if n == 1 { um } else { varios }));
    }
    let ms = match campos.get(7) {
        Some(Valor::Real(x)) => *x,
        Some(Valor::Inteiro(n)) => *n as f64,
        _ => 0.0,
    };
    // Ponto decimal, como os outros reais que o programa escreve.
    format!("Medição: {}, {ms:.3} ms", partes.join(", "))
}

/// Se `x` cai no meio entre dois números de `casas` casas: 6.25 com uma, 2.5 com
/// nenhuma.
///
/// Valem 15 algarismos, como nas planilhas: na base 2 a média de 2.3 e 2.4 é
/// 2.3499999999999996, e na conta do papel é 2.35. Um número que precisa de mais
/// algarismos que isso vale como o Gandr o escreve.
fn no_meio(x: f64, casas: usize) -> bool {
    let unidades = x.abs() * 10f64.powi(casas as i32);
    // longe do meio, nem precisa escrever o número
    if !x.is_finite() || (unidades.fract() - 0.5).abs() > unidades * 1e-14 {
        return false;
    }
    let algarismos = |s: String| {
        let (m, e) = s.split_once('e').unwrap_or((&s, "0"));
        let d = m.replace('.', "").trim_end_matches('0').to_string();
        (d, e.parse::<i64>().unwrap_or(0))
    };
    let seguinte = casas as i64 + 1;
    let (mut d, mut e) = algarismos(format!("{:.14e}", x.abs()));
    if e + seguinte > 14 {
        (d, e) = algarismos(format!("{:e}", x.abs()));
    }
    d.ends_with('5') && d.len() as i64 - 1 - e == seguinte
}

/// `x` com `casas` casas e ponto. O 5 sobe, como na conta do papel: 6.25 com uma
/// casa é 6.3, e -2.5 sem nenhuma é -3.
pub fn casas_fixas(x: f64, casas: usize) -> String {
    if !x.is_finite() {
        return exibir_real(x);
    }
    let meia = 0.5 / 10f64.powi(casas as i32);
    let x = if no_meio(x, casas) {
        x + meia.copysign(x)
    } else {
        x
    };
    format!("{x:.casas$}")
}

/// `x` arredondado, com a mesma conta de [`casas_fixas`]. Casas negativas
/// arredondam para dezenas, centenas...
pub fn arredondar(x: f64, casas: i32) -> f64 {
    let f = 10f64.powi(casas);
    let y = x * f;
    if casas < 0 || (y.abs() < 1e14 && !no_meio(x, casas as usize)) {
        return y.round() / f;
    }
    casas_fixas(x, casas as usize).parse().unwrap_or(x)
}

pub fn formatar_numero(x: f64, casas: usize) -> String {
    casas_fixas(x, casas).replace('.', ",")
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_cinco_sobe_como_no_papel() {
        for (x, casas, certo) in [
            (6.25, 1, "6.3"),
            (-6.25, 1, "-6.3"),
            (2.5, 0, "3"),
            (0.5, 0, "1"),
            (0.15, 1, "0.2"),
            (1.275, 2, "1.28"),
            (9.995, 2, "10.00"),
            (2.34, 1, "2.3"),
            (2.349, 1, "2.3"),
            (0.004, 1, "0.0"),
            (-0.04, 1, "-0.0"),
            (0.0, 2, "0.00"),
            (1e300, 0, format!("{:.0}", 1e300).as_str()),
            (f64::MAX, 15, format!("{:.15}", f64::MAX).as_str()),
            // a soma que a base 2 deixa um pouco abaixo do meio
            (1.005 * 1000.0, 0, "1005"),
            (1.1 * 1.15, 2, "1.27"),
            // mais de 15 algarismos: vale o número inteiro
            (100000000000000.5, 0, "100000000000001"),
            (123456789012345.67, 1, "123456789012345.7"),
            (2251799813685246.5, 0, "2251799813685247"),
        ] {
            assert_eq!(casas_fixas(x, casas), certo, "{x} com {casas}");
            let r: f64 = certo.parse().unwrap();
            assert_eq!(arredondar(x, casas as i32), r, "{x} com {casas}");
        }
        // os algarismos do número na base 2 continuam à vista
        assert_eq!(casas_fixas(0.1, 20), "0.10000000000000000555");
        assert_eq!(casas_fixas(f64::NEG_INFINITY, 2), "-infinito");
        assert_eq!(arredondar(f64::INFINITY, 2), f64::INFINITY);
        assert!(arredondar(f64::NAN, 2).is_nan());
        assert_eq!(arredondar(1250.0, -2), 1300.0);
        assert_eq!(arredondar(-1249.0, -2), -1200.0);
    }

    /// Médias de notas com uma casa, conferidas com a conta em inteiros.
    #[test]
    fn a_media_das_notas_arredonda_como_no_papel() {
        let conferir = |media: f64, soma: i64, quantas: i64, casas: usize| {
            // `soma` está em décimos; o resultado, em unidades da última casa
            let unidades = soma * 10i64.pow(casas as u32) / 10 * 2 / quantas;
            let certo = (unidades + 1) / 2;
            let base = 10i64.pow(casas as u32);
            let texto = format!("{}.{:0casas$}", certo / base, certo % base);
            assert_eq!(casas_fixas(media, casas), texto, "{media}");
            assert_eq!(arredondar(media, casas as i32), certo as f64 / base as f64);
        };
        let nota = |n: i64| n as f64 / 10.0;
        for a in 0..=100 {
            for b in 0..=100 {
                conferir((nota(a) + nota(b)) / 2.0, a + b, 2, 1);
                conferir((nota(a) + nota(b)) / 2.0, a + b, 2, 2);
            }
        }
        for n in (0..101i64.pow(4)).step_by(1009) {
            let v = [n % 101, n / 101 % 101, n / 10201 % 101, n / 1030301];
            let soma: f64 = v.iter().map(|&n| nota(n)).sum();
            conferir(soma / 4.0, v.iter().sum(), 4, 2);
        }
    }

    #[test]
    fn texto_concatenado_igual_a_juntar_os_dois() {
        let casos = [
            ("", ""),
            ("", "a"),
            ("a", ""),
            ("pão ", "de queijo"),
            ("👩‍💻", "ção"),
        ];
        for (a, b) in casos {
            let Valor::Texto(t) = Valor::texto_concatenado(a, b) else {
                panic!("não é texto");
            };
            assert_eq!(&*t, format!("{a}{b}"));
        }
    }

    #[test]
    fn exibir_simples_igual_a_exibir() {
        let valores = [
            Valor::Nulo,
            Valor::Logico(true),
            Valor::Inteiro(-42),
            Valor::Real(2.5),
            Valor::Real(f64::NAN),
            Valor::Caractere('ç'),
            Valor::texto("olá"),
        ];
        for v in valores {
            let mut s = String::new();
            assert!(exibir_simples_em(&mut s, &v));
            assert_eq!(s, v.exibir(&[]));
        }
        let mut s = String::new();
        assert!(!exibir_simples_em(
            &mut s,
            &Valor::vetor(vec![Valor::Inteiro(1)])
        ));
        assert!(s.is_empty());
    }
}

#[cfg(test)]
mod testes_tamanho {
    use super::*;

    /// Dois valores por linha de cache: a pilha, os vetores e as tuplas
    /// copiam um terço a menos que com 24 bytes.
    #[test]
    fn o_valor_cabe_em_16_bytes() {
        assert_eq!(std::mem::size_of::<Valor>(), 16);
        assert_eq!(std::mem::size_of::<Option<Valor>>(), 16);
    }
}
