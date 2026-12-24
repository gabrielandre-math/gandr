//! Os valores opacos da biblioteca padrão: expressão regular, correspondência,
//! arquivo aberto, data, duração, cronômetro e fração. Cada um implementa
//! `gandr_vm::ValorNativo` e diz o código do seu receptor, e os métodos ficam
//! nos módulos de cada assunto.

use crate::regex::{Correspondencia, Regex};
use gandr_semantica::Receptor;
use gandr_vm::nativo::Vista;
use gandr_vm::{ErroExec, Resultado, Valor, ValorNativo};
use std::any::Any;
use std::cell::RefCell;
use std::cmp::Ordering;
use std::rc::Rc;

/// O valor nativo do tipo `T` em `args[i]`, ou um erro de tipo.
pub(crate) fn nativo<T: 'static>(
    args: &[Valor],
    i: usize,
    o_que: &str,
) -> Resultado<Rc<Box<dyn ValorNativo>>> {
    match args.get(i) {
        Some(Valor::Nativo(n)) if n.como_any().is::<T>() => Ok(n.clone()),
        Some(v) => Err(ErroExec::new_tipo(format!(
            "esperava {o_que}, mas recebeu {}",
            v.nome_tipo()
        ))),
        None => Err(ErroExec::new_tipo(format!("faltou {o_que}"))),
    }
}

/// Atalho: aplica `f` ao valor nativo `T` de `args[i]`.
pub(crate) fn com<T: 'static, R>(
    args: &[Valor],
    i: usize,
    o_que: &str,
    f: impl FnOnce(&T) -> Resultado<R>,
) -> Resultado<R> {
    let n = nativo::<T>(args, i, o_que)?;
    f(n.como_any().downcast_ref::<T>().unwrap())
}

pub(crate) fn como<T: 'static>(v: &Valor) -> Option<&T> {
    match v {
        Valor::Nativo(n) => n.como_any().downcast_ref::<T>(),
        _ => None,
    }
}

/// O lógico como o programa o escreve.
pub(crate) fn logico(b: bool) -> String {
    if b { "verdadeiro" } else { "falso" }.to_string()
}

// ----- expressão regular ---------------------------------------------------------

#[derive(Debug)]
pub struct RegexV(pub Regex);

impl ValorNativo for RegexV {
    fn receptor(&self) -> u8 {
        Receptor::Regex as u8
    }
    fn nome_tipo(&self) -> &'static str {
        "regex"
    }
    fn exibir(&self) -> String {
        self.0.to_string()
    }
    fn igual(&self, outro: &dyn ValorNativo) -> bool {
        outro
            .como_any()
            .downcast_ref::<RegexV>()
            .is_some_and(|o| o.0.padrao() == self.0.padrao() && o.0.opcoes() == self.0.opcoes())
    }
    fn como_any(&self) -> &dyn Any {
        self
    }
}

/// Uma correspondência encontrada por `buscar`: o texto, as posições (em
/// grafemas) e os grupos.
#[derive(Debug)]
pub struct CorrespV {
    pub texto: String,
    pub inicio: usize,
    pub fim: usize,
    /// Grupo 0 (a correspondência) e os seguintes; `None` para grupos que não participaram.
    pub grupos: Vec<Option<String>>,
    pub nomes: Vec<(String, usize)>,
}

impl CorrespV {
    pub fn nova(
        re: &Regex,
        t: &[char],
        m: &Correspondencia,
        grafema_de: &dyn Fn(usize) -> usize,
    ) -> CorrespV {
        let pedaco = |a: usize, b: usize| t[a..b].iter().collect::<String>();
        let mut grupos = vec![Some(pedaco(m.inicio, m.fim))];
        grupos.extend(m.grupos.iter().map(|g| g.map(|(a, b)| pedaco(a, b))));
        CorrespV {
            texto: pedaco(m.inicio, m.fim),
            inicio: grafema_de(m.inicio),
            fim: grafema_de(m.fim),
            grupos,
            nomes: re.nomes().to_vec(),
        }
    }
}

impl ValorNativo for CorrespV {
    fn receptor(&self) -> u8 {
        Receptor::Correspondencia as u8
    }
    fn nome_tipo(&self) -> &'static str {
        "correspondência"
    }
    fn exibir(&self) -> String {
        format!(
            "<correspondência {:?} em {}..{}>",
            self.texto, self.inicio, self.fim
        )
    }
    fn tem_vista(&self) -> bool {
        true
    }
    fn vista(&self) -> Option<Vista> {
        let mut campos = vec![
            ("texto", format!("{:?}", self.texto)),
            ("inicio", self.inicio.to_string()),
            ("fim", self.fim.to_string()),
        ];
        if self.grupos.len() > 1 {
            let grupos: Vec<String> = self.grupos[1..]
                .iter()
                .map(|g| g.as_ref().map_or("nulo".into(), |t| format!("{t:?}")))
                .collect();
            campos.push(("grupos", grupos.join(", ")));
        }
        Some(Vista::Campos(campos))
    }
    fn como_any(&self) -> &dyn Any {
        self
    }
}

// ----- arquivo aberto ---------------------------------------------------------------

#[derive(Debug)]
pub struct EstadoArquivo {
    pub caminho: String,
    /// "l" (ler), "e" (escrever) ou "a" (acrescentar).
    pub modo: char,
    /// No modo de leitura: o conteúdo todo e quanto já foi lido (em bytes).
    pub conteudo: String,
    pub pos: usize,
    /// Nos modos de escrita: o texto vai para o arquivo pelo ambiente da
    /// máquina (no corretor isolado, só em memória).
    pub escreve: bool,
    pub aberto: bool,
}

#[derive(Debug)]
pub struct ArquivoV(pub RefCell<EstadoArquivo>);

impl ValorNativo for ArquivoV {
    fn receptor(&self) -> u8 {
        Receptor::Arquivo as u8
    }
    fn nome_tipo(&self) -> &'static str {
        "arquivo"
    }
    fn exibir(&self) -> String {
        let e = self.0.borrow();
        format!(
            "<arquivo \"{}\"{}>",
            e.caminho,
            if e.aberto { "" } else { " fechado" }
        )
    }
    fn tem_vista(&self) -> bool {
        true
    }
    fn vista(&self) -> Option<Vista> {
        let e = self.0.borrow();
        let modo = match e.modo {
            'l' => "ler",
            'e' => "escrever",
            _ => "acrescentar",
        };
        let mut campos = vec![
            ("nome", format!("{:?}", e.caminho)),
            ("modo", modo.to_string()),
        ];
        if !e.escreve {
            // fechado, o conteúdo já foi solto
            let lido = e.conteudo.get(..e.pos).unwrap_or_default();
            if e.aberto {
                let linhas = |t: &str| t.lines().count();
                campos.push((
                    "linhas lidas",
                    format!("{} de {}", linhas(lido), linhas(&e.conteudo)),
                ));
            }
        }
        campos.push(("aberto", logico(e.aberto)));
        Some(Vista::Campos(campos))
    }
    fn como_any(&self) -> &dyn Any {
        self
    }
}

// ----- data e duração --------------------------------------------------------------

/// Um instante (milissegundos desde 1/1/1970 em UTC) visto num fuso (minutos a leste de UTC).
#[derive(Debug, Clone, Copy)]
pub struct DataV {
    pub ms: i64,
    pub fuso_min: i32,
}

impl ValorNativo for DataV {
    fn receptor(&self) -> u8 {
        Receptor::Data as u8
    }
    fn nome_tipo(&self) -> &'static str {
        "data"
    }
    fn exibir(&self) -> String {
        crate::tempo::formatar_data(self, "dd/mm/aaaa hh:mi:ss")
    }
    fn igual(&self, outro: &dyn ValorNativo) -> bool {
        outro
            .como_any()
            .downcast_ref::<DataV>()
            .is_some_and(|o| o.ms == self.ms)
    }
    fn comparar(&self, outro: &dyn ValorNativo) -> Option<Ordering> {
        outro
            .como_any()
            .downcast_ref::<DataV>()
            .map(|o| self.ms.cmp(&o.ms))
    }
    fn como_any(&self) -> &dyn Any {
        self
    }
}

#[derive(Debug, Clone, Copy)]
pub struct DuracaoV(pub i64);

impl ValorNativo for DuracaoV {
    fn receptor(&self) -> u8 {
        Receptor::Duracao as u8
    }
    fn nome_tipo(&self) -> &'static str {
        "duração"
    }
    fn exibir(&self) -> String {
        crate::tempo::duracao_por_extenso(self.0)
    }
    fn igual(&self, outro: &dyn ValorNativo) -> bool {
        outro
            .como_any()
            .downcast_ref::<DuracaoV>()
            .is_some_and(|o| o.0 == self.0)
    }
    fn comparar(&self, outro: &dyn ValorNativo) -> Option<Ordering> {
        outro
            .como_any()
            .downcast_ref::<DuracaoV>()
            .map(|o| self.0.cmp(&o.0))
    }
    fn como_any(&self) -> &dyn Any {
        self
    }
}

#[derive(Debug)]
pub struct EstadoCronometro {
    pub inicio: Option<gandr_vm::relogio::Instante>,
    /// Tempo acumulado antes da última parada, em microssegundos.
    pub acumulado_us: u128,
}

#[derive(Debug)]
pub struct CronometroV(pub RefCell<EstadoCronometro>);

impl CronometroV {
    pub fn decorrido_us(&self) -> u128 {
        let e = self.0.borrow();
        e.acumulado_us + e.inicio.map(|i| i.elapsed().as_micros()).unwrap_or(0)
    }
}

impl ValorNativo for CronometroV {
    fn receptor(&self) -> u8 {
        Receptor::Cronometro as u8
    }
    fn nome_tipo(&self) -> &'static str {
        "cronômetro"
    }
    fn exibir(&self) -> String {
        let rodando = self.0.borrow().inicio.is_some();
        format!(
            "<cronômetro {}{}>",
            crate::tempo::duracao_por_extenso((self.decorrido_us() / 1000) as i64),
            if rodando { ", rodando" } else { ", parado" }
        )
    }
    fn tem_vista(&self) -> bool {
        true
    }
    fn vista(&self) -> Option<Vista> {
        let rodando = self.0.borrow().inicio.is_some();
        // rodando, o tempo muda a cada olhada: só o parado tem um número certo
        let tempo = crate::tempo::duracao_por_extenso((self.decorrido_us() / 1000) as i64);
        Some(Vista::Campos(if rodando {
            vec![("rodando", logico(true))]
        } else {
            vec![("rodando", logico(false)), ("tempo", tempo)]
        }))
    }
    fn como_any(&self) -> &dyn Any {
        self
    }
}

// ----- fração ---------------------------------------------------------------------

/// Fração sempre simplificada, com o sinal no numerador.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FracaoV {
    pub num: i64,
    pub den: i64,
}

impl ValorNativo for FracaoV {
    fn receptor(&self) -> u8 {
        Receptor::Fracao as u8
    }
    fn nome_tipo(&self) -> &'static str {
        "fração"
    }
    fn exibir(&self) -> String {
        if self.den == 1 {
            self.num.to_string()
        } else {
            format!("{}/{}", self.num, self.den)
        }
    }
    fn igual(&self, outro: &dyn ValorNativo) -> bool {
        outro
            .como_any()
            .downcast_ref::<FracaoV>()
            .is_some_and(|o| o == self)
    }
    fn comparar(&self, outro: &dyn ValorNativo) -> Option<Ordering> {
        let o = outro.como_any().downcast_ref::<FracaoV>()?;
        Some((self.num as i128 * o.den as i128).cmp(&(o.num as i128 * self.den as i128)))
    }
    fn como_any(&self) -> &dyn Any {
        self
    }
}

pub(crate) fn valor<T: ValorNativo + 'static>(x: T) -> Valor {
    Valor::nativo(x)
}
