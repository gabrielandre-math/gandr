//! Valores em tempo de execução.

use gandr_bytecode::Proto;
use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::rc::Rc;

pub type Celula = Rc<RefCell<Valor>>;

/// Uma classe (ou interface, registro, enumeração, mescla) em tempo de execução.
pub struct ClasseRt {
    pub nome: Rc<str>,
    pub global: u32,
    /// 0 classe, 1 interface, 2 registro, 3 enumeração, 4 mescla.
    pub tipo: u8,
    pub pai: Option<Rc<ClasseRt>>,
    /// Globais desta classe e de tudo de que ela herda (mães, interfaces, mesclas).
    pub ancestrais: Vec<u32>,
    /// Todos os campos de instância, os herdados primeiro.
    pub campos: Vec<Rc<str>>,
    pub indice: HashMap<Rc<str>, usize>,
    /// Closures que dão os valores iniciais dos campos, da mãe mais distante à própria classe.
    pub iniciares: Vec<Valor>,
    /// Métodos de instância, inclusive os herdados.
    pub metodos: HashMap<Rc<str>, Valor>,
    /// Acessores `obter` e `definir`, pelo nome do campo.
    pub obter: HashMap<Rc<str>, Valor>,
    pub definir: HashMap<Rc<str>, Valor>,
    pub estaticos: RefCell<HashMap<Rc<str>, Valor>>,
    pub metodos_estaticos: HashMap<Rc<str>, Valor>,
    pub variantes: Vec<(Rc<str>, Vec<Rc<str>>)>,
    /// Valores das variantes sem campos (criados uma vez).
    pub unitarias: RefCell<Vec<Option<Valor>>>,
    pub abstrata: bool,
    pub eh_erro: bool,
    pub decoradores: Vec<Rc<str>>,
    pub decoradores_membros: Vec<(Rc<str>, Vec<Rc<str>>)>,
    /// Nomes dos métodos declarados na própria classe (para `refletir`).
    pub nomes_metodos: Vec<Rc<str>>,
    pub nomes_estaticos: Vec<Rc<str>>,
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
            self.estaticos.borrow_mut().insert(Rc::from(nome), v);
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
}

impl std::fmt::Debug for Objeto {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "<{} #{}>", self.classe.nome, self.id)
    }
}

impl Objeto {
    /// Nomes dos campos deste objeto (os da variante, numa enumeração).
    pub fn nomes_campos(&self) -> Vec<Rc<str>> {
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
    pub cache: RefCell<HashMap<Chave, Valor>>,
}

#[derive(Debug)]
pub struct Closure {
    pub proto: Rc<Proto>,
    pub capturas: Vec<Celula>,
}

#[derive(Debug, Clone)]
pub enum Valor {
    Nulo,
    /// Argumento não informado (só existe durante a entrada numa função).
    Ausente,
    Logico(bool),
    Inteiro(i64),
    Real(f64),
    Caractere(char),
    Texto(Rc<str>),
    Vetor(Rc<RefCell<Vec<Valor>>>),
    Dicionario(Rc<RefCell<Dic>>),
    Tupla(Rc<[Valor]>),
    Funcao(Rc<Closure>),
    Nativa(u32),
    Intervalo(i64, i64, bool),
    Celula(Celula),
    Iter(Rc<RefCell<Iterador>>),
    Objeto(Rc<Objeto>),
    Classe(Rc<ClasseRt>),
    /// Conjunto: um dicionário só com chaves (lembra a ordem de inserção).
    Conjunto(Rc<RefCell<Dic>>),
    Memo(Rc<Memo>),
    /// Valores menos comuns (intervalo com passo).
    Extra(Rc<crate::extra::Extra>),
}

#[derive(Debug)]
pub enum Iterador {
    Vetor(Rc<RefCell<Vec<Valor>>>, usize),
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
    Texto(Rc<str>),
    Tupla(Vec<Chave>),
    /// Registro ou variante: igualdade pelo conteúdo.
    Valor(usize, Option<u16>, Vec<Chave>),
    /// Objeto comum: igualdade pela identidade.
    Identidade(usize),
}

impl Chave {
    pub fn de(v: &Valor) -> Option<Chave> {
        Some(match v {
            Valor::Nulo => Chave::Nulo,
            Valor::Logico(b) => Chave::Logico(*b),
            Valor::Inteiro(n) => Chave::Inteiro(*n),
            Valor::Caractere(c) => Chave::Caractere(*c),
            Valor::Texto(t) => Chave::Texto(t.clone()),
            Valor::Tupla(t) => Chave::Tupla(t.iter().map(Chave::de).collect::<Option<_>>()?),
            Valor::Objeto(o) if matches!(o.classe.tipo, 2 | 3) => Chave::Valor(
                Rc::as_ptr(&o.classe) as usize,
                o.variante,
                o.campos
                    .borrow()
                    .iter()
                    .map(Chave::de)
                    .collect::<Option<_>>()?,
            ),
            Valor::Objeto(o) => Chave::Identidade(Rc::as_ptr(o) as usize),
            _ => return None,
        })
    }
}

/// Dicionário que lembra a ordem de inserção.
#[derive(Debug, Default, Clone)]
pub struct Dic {
    pub entradas: Vec<(Valor, Valor)>,
    indice: HashMap<Chave, usize>,
}

impl Dic {
    pub fn obter(&self, k: &Chave) -> Option<&Valor> {
        self.indice.get(k).map(|i| &self.entradas[*i].1)
    }

    pub fn contem(&self, k: &Chave) -> bool {
        self.indice.contains_key(k)
    }

    pub fn inserir(&mut self, k: Chave, chave: Valor, valor: Valor) {
        match self.indice.get(&k) {
            Some(i) => self.entradas[*i].1 = valor,
            None => {
                self.indice.insert(k, self.entradas.len());
                self.entradas.push((chave, valor));
            }
        }
    }

    pub fn remover(&mut self, k: &Chave) -> Option<Valor> {
        let i = self.indice.remove(k)?;
        let (_, v) = self.entradas.remove(i);
        for pos in self.indice.values_mut() {
            if *pos > i {
                *pos -= 1;
            }
        }
        Some(v)
    }

    pub fn limpar(&mut self) {
        self.entradas.clear();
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
        Valor::Texto(Rc::from(s))
    }

    pub fn vetor(v: Vec<Valor>) -> Valor {
        Valor::Vetor(Rc::new(RefCell::new(v)))
    }

    pub fn tupla(v: Vec<Valor>) -> Valor {
        Valor::Tupla(Rc::from(v))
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

    /// Igualdade de valor (estrutural para coleções).
    pub fn igual(&self, outro: &Valor) -> bool {
        match (self, outro) {
            (Valor::Nulo | Valor::Ausente, Valor::Nulo | Valor::Ausente) => true,
            (Valor::Logico(a), Valor::Logico(b)) => a == b,
            (Valor::Inteiro(a), Valor::Inteiro(b)) => a == b,
            (Valor::Inteiro(_) | Valor::Real(_), Valor::Inteiro(_) | Valor::Real(_)) => {
                self.como_real() == outro.como_real()
            }
            (Valor::Caractere(a), Valor::Caractere(b)) => a == b,
            (Valor::Texto(a), Valor::Texto(b)) => a == b,
            (Valor::Vetor(a), Valor::Vetor(b)) => {
                Rc::ptr_eq(a, b) || {
                    let (a, b) = (a.borrow(), b.borrow());
                    a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| x.igual(y))
                }
            }
            (Valor::Tupla(a), Valor::Tupla(b)) => {
                a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| x.igual(y))
            }
            (Valor::Dicionario(a), Valor::Dicionario(b)) => {
                Rc::ptr_eq(a, b) || {
                    let (a, b) = (a.borrow(), b.borrow());
                    a.len() == b.len()
                        && a.entradas.iter().all(|(k, v)| {
                            Chave::de(k)
                                .and_then(|k| b.obter(&k))
                                .is_some_and(|w| v.igual(w))
                        })
                }
            }
            (Valor::Funcao(a), Valor::Funcao(b)) => Rc::ptr_eq(a, b),
            (Valor::Nativa(a), Valor::Nativa(b)) => a == b,
            (Valor::Intervalo(a, b, c), Valor::Intervalo(d, e, f)) => (a, b, c) == (d, e, f),
            (Valor::Extra(a), Valor::Extra(b))
                if matches!(
                    (&**a, &**b),
                    (crate::extra::Extra::Passo(_), crate::extra::Extra::Passo(_))
                ) =>
            {
                match (&**a, &**b) {
                    (crate::extra::Extra::Passo(x), crate::extra::Extra::Passo(y)) => x == y,
                    _ => false,
                }
            }
            (Valor::Extra(_), _) | (_, Valor::Extra(_)) => {
                crate::exatos::comparar(self, outro) == Some(Ordering::Equal)
            }
            (Valor::Objeto(a), Valor::Objeto(b)) => {
                Rc::ptr_eq(a, b)
                    || (Rc::ptr_eq(&a.classe, &b.classe)
                        && matches!(a.classe.tipo, 2 | 3)
                        && a.variante == b.variante
                        && {
                            let (x, y) = (a.campos.borrow(), b.campos.borrow());
                            x.len() == y.len() && x.iter().zip(y.iter()).all(|(p, q)| p.igual(q))
                        })
            }
            (Valor::Classe(a), Valor::Classe(b)) => Rc::ptr_eq(a, b),
            (Valor::Conjunto(a), Valor::Conjunto(b)) => {
                Rc::ptr_eq(a, b) || {
                    let (a, b) = (a.borrow(), b.borrow());
                    a.len() == b.len()
                        && a.entradas
                            .iter()
                            .all(|(k, _)| Chave::de(k).is_some_and(|k| b.contem(&k)))
                }
            }
            (Valor::Memo(a), Valor::Memo(b)) => Rc::ptr_eq(a, b),
            _ => false,
        }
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
            _ => None,
        }
    }

    /// Texto que `escreva` e `texto()` mostram.
    pub fn exibir(&self, nomes_nativas: &[&str]) -> String {
        let mut s = String::new();
        exibir_em(&mut s, self, false, nomes_nativas, 0, &mut |_| None);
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
        exibir_em(&mut s, self, literal, nomes_nativas, 0, objeto);
        s
    }

    /// Como o valor aparece dentro de uma coleção: textos com aspas, caracteres com crase.
    pub fn exibir_literal(&self, nomes_nativas: &[&str]) -> String {
        let mut s = String::new();
        exibir_em(&mut s, self, true, nomes_nativas, 0, &mut |_| None);
        s
    }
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

fn exibir_em(
    s: &mut String,
    v: &Valor,
    dentro: bool,
    nn: &[&str],
    profundidade: usize,
    ob: Objetos,
) {
    if profundidade > 64 {
        s.push_str("...");
        return;
    }
    match v {
        Valor::Nulo | Valor::Ausente => s.push_str("nulo"),
        Valor::Logico(b) => s.push_str(if *b { "verdadeiro" } else { "falso" }),
        Valor::Inteiro(n) => {
            let _ = write!(s, "{n}");
        }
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
                exibir_em(s, x, true, nn, profundidade + 1, ob);
            }
            s.push(']');
        }
        Valor::Tupla(t) => {
            s.push('(');
            for (i, x) in t.iter().enumerate() {
                if i > 0 {
                    s.push_str(", ");
                }
                exibir_em(s, x, true, nn, profundidade + 1, ob);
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
                exibir_em(s, k, true, nn, profundidade + 1, ob);
                s.push_str(": ");
                exibir_em(s, x, true, nn, profundidade + 1, ob);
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
        Valor::Intervalo(a, b, inc) => {
            let _ = write!(s, "{a}..{}{b}", if *inc { "=" } else { "" });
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
        Valor::Celula(c) => exibir_em(s, &c.borrow(), dentro, nn, profundidade + 1, ob),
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
            if eh_embutida(c, "Regex") {
                if let [Valor::Texto(p), Valor::Texto(op)] = &o.campos.borrow()[..] {
                    let _ = write!(s, "r/{}/{op}", p.replace('/', "\\/"));
                    return;
                }
            }
            let (nome, nomes): (Rc<str>, Vec<Rc<str>>) = match (c.tipo, o.variante) {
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
                exibir_em(s, x, true, nn, profundidade + 1, ob);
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
                exibir_em(s, x, true, nn, profundidade + 1, ob);
            }
            s.push('}');
        }
        Valor::Memo(m) => exibir_em(s, &m.funcao, dentro, nn, profundidade + 1, ob),
    }
}

/// Número com `casas` decimais e vírgula, como se escreve no Brasil.
/// O registro embutido `Medição` (resultado de `medir { }`).
pub fn eh_medicao(c: &ClasseRt) -> bool {
    let k = gandr_diagnosticos::CLASSES_EXTRAS
        .iter()
        .position(|n| *n == "Medição")
        .unwrap_or(usize::MAX);
    c.tipo == 2
        && c.global as usize == gandr_diagnosticos::CLASSES_ERRO.len() + k
        && &*c.nome == "Medição"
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
        ("comparação", "comparações"),
        ("troca", "trocas"),
        ("atribuição", "atribuições"),
        ("acesso", "acessos"),
        ("chamada", "chamadas"),
        ("alocação", "alocações"),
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

pub fn formatar_numero(x: f64, casas: usize) -> String {
    format!("{x:.casas$}").replace('.', ",")
}
