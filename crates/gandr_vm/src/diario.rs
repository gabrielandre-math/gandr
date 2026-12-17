//! Diário do disco e dos programas externos, para voltar no tempo.
//!
//! O depurador volta um passo reexecutando o programa do início. Sem cuidado,
//! a reexecução gravaria os arquivos de novo e leria o que a primeira
//! execução deixou no disco, e o passo mostrado não seria o que aconteceu.
//! [`Registrado`] anota a resposta de cada uso do disco e de cada programa
//! externo na primeira execução; as seguintes, com o mesmo [`Diario`],
//! recebem as mesmas respostas na mesma ordem, sem tocar no disco.

use std::cell::RefCell;
use std::rc::Rc;

use crate::{rede, Ambiente, Resultado};

/// A resposta guardada de um uso do disco ou de um programa externo.
#[derive(Debug, Clone)]
enum Resposta {
    Texto(Resultado<String>),
    Nada(Resultado<()>),
    Logico(Resultado<bool>),
    Nomes(Resultado<Vec<String>>),
    Numero(Resultado<u64>),
    Bytes(Resultado<Vec<u8>>),
    Processo(Resultado<(i64, String, String)>),
}

/// As respostas da primeira execução, na ordem em que vieram. Cada uma leva
/// a chamada que a pediu (nome e argumentos), para conferir na repetição.
#[derive(Debug, Default)]
pub struct Diario {
    respostas: Vec<(String, Resposta)>,
}

impl Diario {
    /// Diário vazio, compartilhável entre a execução e as reexecuções.
    pub fn novo() -> Rc<RefCell<Diario>> {
        Rc::new(RefCell::new(Diario::default()))
    }

    /// Quantas respostas estão guardadas.
    pub fn tamanho(&self) -> usize {
        self.respostas.len()
    }
}

/// Ambiente que guarda no diário as respostas do disco e dos programas
/// externos e as devolve iguais nas reexecuções. O resto (entrada, saída,
/// relógio, rede) passa direto para o ambiente de dentro.
pub struct Registrado<A: Ambiente> {
    pub interno: A,
    diario: Rc<RefCell<Diario>>,
    /// Próxima resposta a repetir.
    cursor: usize,
    /// Depois de uma chamada diferente da anotada, a execução já não é a
    /// mesma: daí em diante tudo vai para o ambiente de dentro.
    desviou: bool,
}

impl<A: Ambiente> Registrado<A> {
    pub fn novo(interno: A, diario: Rc<RefCell<Diario>>) -> Self {
        Registrado {
            interno,
            diario,
            cursor: 0,
            desviou: false,
        }
    }

    /// Devolve a resposta anotada para `chave`, ou chama `fazer`, anota e
    /// devolve. `tirar` reconhece o tipo de resposta.
    fn uso<T>(
        &mut self,
        chave: String,
        tirar: fn(&Resposta) -> Option<T>,
        embrulhar: fn(T) -> Resposta,
        fazer: impl FnOnce(&mut A) -> T,
    ) -> T
    where
        T: Clone,
    {
        if !self.desviou {
            let d = self.diario.borrow();
            if let Some((c, r)) = d.respostas.get(self.cursor) {
                if *c == chave {
                    if let Some(v) = tirar(r) {
                        self.cursor += 1;
                        return v;
                    }
                }
                drop(d);
                self.desviou = true;
            } else {
                drop(d);
                let v = fazer(&mut self.interno);
                self.diario
                    .borrow_mut()
                    .respostas
                    .push((chave, embrulhar(v.clone())));
                self.cursor += 1;
                return v;
            }
        }
        fazer(&mut self.interno)
    }
}

macro_rules! tipo {
    ($var:ident, $t:ty) => {
        (
            (|r: &Resposta| match r {
                Resposta::$var(v) => Some(v.clone()),
                _ => None,
            }) as fn(&Resposta) -> Option<$t>,
            (|v: $t| Resposta::$var(v)) as fn($t) -> Resposta,
        )
    };
}

impl<A: Ambiente> Ambiente for Registrado<A> {
    fn escrever(&mut self, texto: &str) {
        self.interno.escrever(texto)
    }
    fn ler_linha(&mut self) -> Option<String> {
        self.interno.ler_linha()
    }
    fn descarregar(&mut self) {
        self.interno.descarregar()
    }
    fn periodico(&mut self) {
        self.interno.periodico()
    }
    fn escrever_erro(&mut self, texto: &str) {
        self.interno.escrever_erro(texto)
    }
    fn nucleos_permitidos(&self) -> bool {
        self.interno.nucleos_permitidos()
    }
    fn interativo(&self) -> bool {
        self.interno.interativo()
    }
    fn figura(&mut self, tipo: &str, conteudo: &dyn Fn() -> String, texto: &str) {
        self.interno.figura(tipo, conteudo, texto)
    }
    fn dormir(&mut self, ms: u64) {
        self.interno.dormir(ms)
    }
    fn agora_segundos(&self) -> f64 {
        self.interno.agora_segundos()
    }
    fn semente(&mut self) -> u64 {
        self.interno.semente()
    }
    fn ler_arquivo(&mut self, caminho: &str) -> Resultado<String> {
        let (t, e) = tipo!(Texto, Resultado<String>);
        self.uso(format!("ler {caminho}"), t, e, |a| a.ler_arquivo(caminho))
    }
    fn gravar_arquivo(&mut self, caminho: &str, texto: &str, acrescentar: bool) -> Resultado<()> {
        let (t, e) = tipo!(Nada, Resultado<()>);
        let chave = format!("gravar {acrescentar} {caminho} {}", texto.len());
        self.uso(chave, t, e, |a| {
            a.gravar_arquivo(caminho, texto, acrescentar)
        })
    }
    fn ler_bytes(&mut self, caminho: &str) -> Resultado<Vec<u8>> {
        let (t, e) = tipo!(Bytes, Resultado<Vec<u8>>);
        self.uso(format!("bytes {caminho}"), t, e, |a| a.ler_bytes(caminho))
    }
    fn gravar_bytes(&mut self, caminho: &str, bytes: &[u8]) -> Resultado<()> {
        let (t, e) = tipo!(Nada, Resultado<()>);
        let chave = format!("gravar bytes {caminho} {}", bytes.len());
        self.uso(chave, t, e, |a| a.gravar_bytes(caminho, bytes))
    }
    fn existe_arquivo(&mut self, caminho: &str) -> Resultado<bool> {
        let (t, e) = tipo!(Logico, Resultado<bool>);
        self.uso(format!("existe {caminho}"), t, e, |a| {
            a.existe_arquivo(caminho)
        })
    }
    fn remover_arquivo(&mut self, caminho: &str) -> Resultado<()> {
        let (t, e) = tipo!(Nada, Resultado<()>);
        self.uso(format!("remover {caminho}"), t, e, |a| {
            a.remover_arquivo(caminho)
        })
    }
    fn listar_pasta(&mut self, pasta: &str) -> Resultado<Vec<String>> {
        let (t, e) = tipo!(Nomes, Resultado<Vec<String>>);
        self.uso(format!("listar {pasta}"), t, e, |a| a.listar_pasta(pasta))
    }
    fn apagar_caminho(&mut self, caminho: &str) -> Resultado<()> {
        let (t, e) = tipo!(Nada, Resultado<()>);
        self.uso(format!("apagar {caminho}"), t, e, |a| {
            a.apagar_caminho(caminho)
        })
    }
    fn e_pasta(&mut self, caminho: &str) -> Resultado<bool> {
        let (t, e) = tipo!(Logico, Resultado<bool>);
        self.uso(format!("pasta? {caminho}"), t, e, |a| a.e_pasta(caminho))
    }
    fn e_arquivo(&mut self, caminho: &str) -> Resultado<bool> {
        let (t, e) = tipo!(Logico, Resultado<bool>);
        self.uso(format!("arquivo? {caminho}"), t, e, |a| {
            a.e_arquivo(caminho)
        })
    }
    fn criar_pasta(&mut self, caminho: &str) -> Resultado<()> {
        let (t, e) = tipo!(Nada, Resultado<()>);
        self.uso(format!("criar {caminho}"), t, e, |a| a.criar_pasta(caminho))
    }
    fn tamanho_arquivo(&mut self, caminho: &str) -> Resultado<u64> {
        let (t, e) = tipo!(Numero, Resultado<u64>);
        self.uso(format!("tamanho {caminho}"), t, e, |a| {
            a.tamanho_arquivo(caminho)
        })
    }
    fn copiar_arquivo(&mut self, de: &str, para: &str) -> Resultado<()> {
        let (t, e) = tipo!(Nada, Resultado<()>);
        self.uso(format!("copiar {de} {para}"), t, e, |a| {
            a.copiar_arquivo(de, para)
        })
    }
    fn mover_arquivo(&mut self, de: &str, para: &str) -> Resultado<()> {
        let (t, e) = tipo!(Nada, Resultado<()>);
        self.uso(format!("mover {de} {para}"), t, e, |a| {
            a.mover_arquivo(de, para)
        })
    }
    fn pasta_atual(&mut self) -> Resultado<String> {
        self.interno.pasta_atual()
    }
    fn executar_processo(
        &mut self,
        programa: &str,
        args: &[String],
    ) -> Resultado<(i64, String, String)> {
        let (t, e) = tipo!(Processo, Resultado<(i64, String, String)>);
        let chave = format!("executar {programa} {args:?}");
        self.uso(chave, t, e, |a| a.executar_processo(programa, args))
    }
    fn variavel(&self, nome: &str) -> Option<String> {
        self.interno.variavel(nome)
    }
    fn variaveis(&self) -> Vec<(String, String)> {
        self.interno.variaveis()
    }
    fn rede_permitida(&self) -> bool {
        self.interno.rede_permitida()
    }
    fn ffi_permitida(&self) -> bool {
        self.interno.ffi_permitida()
    }
    fn conectar_tcp(
        &mut self,
        host: &str,
        porta: u16,
        tempo_ms: Option<u64>,
    ) -> Resultado<Box<dyn rede::ConexaoTcp>> {
        self.interno.conectar_tcp(host, porta, tempo_ms)
    }
    fn ouvir_tcp(&mut self, endereco: &str, porta: u16) -> Resultado<Box<dyn rede::ServidorTcp>> {
        self.interno.ouvir_tcp(endereco, porta)
    }
    fn bytes_aleatorios(&mut self, n: usize) -> Vec<u8> {
        self.interno.bytes_aleatorios(n)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::Captura;

    #[test]
    fn a_reexecucao_repete_o_disco_sem_tocar_nele() {
        let pasta = std::env::temp_dir().join(format!("gandr_diario_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&pasta);
        std::fs::create_dir_all(&pasta).unwrap();
        let arq = pasta.join("a.txt").to_string_lossy().into_owned();
        let diario = Diario::novo();

        let mut primeira = Registrado::novo(Captura::default(), diario.clone());
        assert!(!primeira.existe_arquivo(&arq).unwrap());
        primeira.gravar_arquivo(&arq, "um", false).unwrap();
        assert_eq!(primeira.ler_arquivo(&arq).unwrap(), "um");
        assert_eq!(diario.borrow().tamanho(), 3);

        // O disco mudou depois da primeira execução: a repetição não vê.
        std::fs::write(&arq, "outro").unwrap();
        let mut segunda = Registrado::novo(Captura::default(), diario.clone());
        assert!(!segunda.existe_arquivo(&arq).unwrap());
        segunda.gravar_arquivo(&arq, "um", false).unwrap();
        assert_eq!(segunda.ler_arquivo(&arq).unwrap(), "um");
        assert_eq!(std::fs::read_to_string(&arq).unwrap(), "outro");
        assert_eq!(diario.borrow().tamanho(), 3);

        // Uma chamada diferente desvia: dali em diante vai ao disco.
        let mut terceira = Registrado::novo(Captura::default(), diario.clone());
        assert!(!terceira.existe_arquivo(&arq).unwrap());
        assert_eq!(terceira.ler_arquivo(&arq).unwrap(), "outro");
        let _ = std::fs::remove_dir_all(&pasta);
    }
}
