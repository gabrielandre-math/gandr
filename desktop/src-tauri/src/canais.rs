//! Os três canais do núcleo, um para cada trabalhador do editor web:
//! execução, auxiliar (verificar, formatar e desenhar enquanto o aluno digita)
//! e terminal. Cada canal é uma thread que vive o app inteiro e faz uma chamada
//! de cada vez, na ordem em que chegaram.
//!
//! Parar não mata a thread (o navegador encerra o Web Worker): o canal sobe a
//! geração, liga o sinal de parada que a máquina virtual confere a cada 1024
//! instruções e responde "fim da entrada" a um `leia` que esteja esperando. O
//! programa para com E3022 e as chamadas que estavam na fila voltam como
//! paradas. A próxima chamada da geração nova encontra o canal como um
//! trabalhador novo: o terminal começa uma sessão do zero.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use gandr_web::despachar::{chamar, despachar, Chamada};
use gandr_web::entrada_web::{Pagina, Resposta};

/// Quem mostra à página que o programa pediu uma linha: (canal, saída escrita
/// desde o último pedido).
pub type Avisar = Arc<dyn Fn(&str, &str) + Send + Sync>;

/// Resposta de uma chamada que não chegou a rodar porque o aluno parou.
pub const PARADO: &str = "parado";

struct Trabalho {
    geracao: u64,
    chamada: Chamada,
    perguntar: bool,
    responder: mpsc::Sender<Result<String, String>>,
}

pub struct Canal {
    nome: &'static str,
    fila: Mutex<mpsc::Sender<Trabalho>>,
    geracao: Arc<AtomicU64>,
    parada: Arc<AtomicBool>,
    entrada: Arc<Mutex<Option<mpsc::Sender<Resposta>>>>,
}

impl Canal {
    pub fn novo(nome: &'static str, avisar: Avisar) -> Canal {
        let (tx, rx) = mpsc::channel::<Trabalho>();
        let geracao = Arc::new(AtomicU64::new(0));
        let parada = Arc::new(AtomicBool::new(false));
        let entrada: Arc<Mutex<Option<mpsc::Sender<Resposta>>>> = Arc::new(Mutex::new(None));
        let (g, p, e) = (geracao.clone(), parada.clone(), entrada.clone());
        std::thread::Builder::new()
            .name(format!("gandr-{nome}"))
            // a máquina virtual e o compilador usam pilha funda em programas
            // recursivos; o navegador dá ao Web Worker uma pilha grande também
            .stack_size(256 * 1024 * 1024)
            .spawn(move || rodar(nome, rx, g, p, e, avisar))
            .expect("não consegui abrir a thread do canal");
        Canal {
            nome,
            fila: Mutex::new(tx),
            geracao,
            parada,
            entrada,
        }
    }

    /// Põe a chamada na fila e devolve onde a resposta vai chegar.
    pub fn enviar(
        &self,
        chamada: Chamada,
        perguntar: bool,
    ) -> mpsc::Receiver<Result<String, String>> {
        let (responder, resposta) = mpsc::channel();
        let t = Trabalho {
            geracao: self.geracao.load(Ordering::SeqCst),
            chamada,
            perguntar,
            responder,
        };
        if let Err(mpsc::SendError(t)) = self.fila.lock().unwrap().send(t) {
            let _ = t
                .responder
                .send(Err(format!("o canal {} não está mais rodando", self.nome)));
        }
        resposta
    }

    /// Para o que estiver rodando e descarta a fila.
    pub fn parar(&self) {
        self.geracao.fetch_add(1, Ordering::SeqCst);
        self.parada.store(true, Ordering::SeqCst);
        if let Some(tx) = self.entrada.lock().unwrap().take() {
            let _ = tx.send(Resposta::Fim);
        }
    }

    /// Responde ao pedido de linha do `leia` (`None`: fim da entrada).
    /// Devolve falso quando não havia pedido esperando.
    pub fn responder_entrada(&self, linha: Option<String>) -> bool {
        let tx = self.entrada.lock().unwrap().clone();
        match tx {
            Some(tx) => tx
                .send(linha.map(Resposta::Linha).unwrap_or(Resposta::Fim))
                .is_ok(),
            None => false,
        }
    }
}

fn rodar(
    nome: &'static str,
    fila: mpsc::Receiver<Trabalho>,
    geracao: Arc<AtomicU64>,
    parada: Arc<AtomicBool>,
    entrada: Arc<Mutex<Option<mpsc::Sender<Resposta>>>>,
    avisar: Avisar,
) {
    gandr_vm::definir_parada(Some(parada.clone()));
    let mut ultima = 0u64;
    for t in fila {
        // Primeiro desliga o sinal, depois confere a geração: um Parar que
        // chegue entre os dois passos sobe a geração antes de ligar o sinal,
        // e então ou a conferência pega a geração nova ou o sinal fica ligado.
        parada.store(false, Ordering::SeqCst);
        let g = geracao.load(Ordering::SeqCst);
        if t.geracao != g {
            let _ = t.responder.send(Err(PARADO.into()));
            continue;
        }
        if g != ultima {
            despachar("repl_reiniciar", &[], &[]);
            ultima = g;
        }
        let pagina: Option<Pagina> = if t.perguntar {
            let (tx, rx) = mpsc::channel::<Resposta>();
            let (entrada, parada, avisar) = (entrada.clone(), parada.clone(), avisar.clone());
            Some(Box::new(move |novo: &str| {
                *entrada.lock().unwrap() = Some(tx.clone());
                avisar(nome, novo);
                let r = loop {
                    match rx.recv_timeout(Duration::from_millis(100)) {
                        Ok(r) => break r,
                        Err(RecvTimeoutError::Timeout) if !parada.load(Ordering::SeqCst) => {}
                        Err(_) => break Resposta::Fim,
                    }
                };
                *entrada.lock().unwrap() = None;
                r
            }))
        } else {
            None
        };
        let r = chamar(&t.chamada, pagina);
        let _ = t.responder.send(Ok(r));
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::time::Instant;

    fn chamada(nome: &str, textos: &[&str], numeros: &[f64]) -> Chamada {
        Chamada {
            nome: nome.into(),
            textos: textos.iter().map(|t| t.to_string()).collect(),
            numeros: numeros.to_vec(),
            semente: None,
        }
    }

    fn sem_aviso() -> Avisar {
        Arc::new(|_, _| {})
    }

    #[test]
    fn faz_as_chamadas_na_ordem() {
        let c = Canal::novo("teste", sem_aviso());
        let a = c.enviar(chamada("executar", &["escreva(1)\n", ""], &[0.0]), false);
        let b = c.enviar(chamada("executar", &["escreva(2)\n", ""], &[0.0]), false);
        assert!(a.recv().unwrap().unwrap().contains("\"saida\":\"1\\n\""));
        assert!(b.recv().unwrap().unwrap().contains("\"saida\":\"2\\n\""));
    }

    #[test]
    fn parar_interrompe_e_descarta_a_fila() {
        let c = Canal::novo("teste", sem_aviso());
        let laco = c.enviar(
            chamada("executar", &["enquanto verdadeiro {\n}\n", ""], &[1e15]),
            false,
        );
        let depois = c.enviar(chamada("executar", &["escreva(1)\n", ""], &[0.0]), false);
        std::thread::sleep(Duration::from_millis(100));
        let inicio = Instant::now();
        c.parar();
        let r = laco.recv().unwrap().unwrap();
        assert!(r.contains("E3022"), "{r}");
        assert!(inicio.elapsed() < Duration::from_secs(2));
        assert_eq!(depois.recv().unwrap(), Err(PARADO.to_string()));
        // a geração nova roda normalmente
        let nova = c.enviar(chamada("executar", &["escreva(3)\n", ""], &[0.0]), false);
        assert!(nova.recv().unwrap().unwrap().contains("\"saida\":\"3\\n\""));
    }

    #[test]
    fn parar_recomeca_o_terminal() {
        let c = Canal::novo("terminal", sem_aviso());
        c.enviar(chamada("repl_avaliar", &["var x = 7"], &[0.0]), false)
            .recv()
            .unwrap()
            .unwrap();
        let antes = c
            .enviar(chamada("repl_avaliar", &["x"], &[0.0]), false)
            .recv()
            .unwrap()
            .unwrap();
        assert!(antes.contains('7'), "{antes}");
        c.parar();
        let depois = c
            .enviar(chamada("repl_avaliar", &["x"], &[0.0]), false)
            .recv()
            .unwrap()
            .unwrap();
        assert!(!depois.contains("\"7"), "{depois}");
        assert!(depois.contains("E2"), "{depois}");
    }

    #[test]
    fn leia_espera_a_resposta_da_pagina() {
        let pedidos = Arc::new(Mutex::new(Vec::<String>::new()));
        let p = pedidos.clone();
        let c = Arc::new(Canal::novo(
            "execução",
            Arc::new(move |canal: &str, saida: &str| {
                p.lock().unwrap().push(format!("{canal}:{saida}"))
            }),
        ));
        let projeto =
            r#"{"arquivos":{"p.gandr":"var a = leia(\"nome? \")\nescreva(\"oi, ${a}\")\n"}}"#;
        let r = c.enviar(
            chamada("executar_interativo", &[projeto, "", "[]"], &[1.0, 0.0]),
            true,
        );
        let inicio = Instant::now();
        while !c.responder_entrada(Some("Ana".into())) {
            assert!(
                inicio.elapsed() < Duration::from_secs(5),
                "o leia não pediu"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
        let r = r.recv().unwrap().unwrap();
        assert!(r.contains("oi, Ana"), "{r}");
        assert_eq!(
            *pedidos.lock().unwrap(),
            vec!["execução:nome? ".to_string()]
        );
    }

    #[test]
    fn parar_destrava_um_leia_esperando() {
        let c = Arc::new(Canal::novo("execução", sem_aviso()));
        let projeto = r#"{"arquivos":{"p.gandr":"var a = leia()\nescreva(a)\n"}}"#;
        let r = c.enviar(
            chamada("executar_interativo", &[projeto, "", "[]"], &[1.0, 0.0]),
            true,
        );
        std::thread::sleep(Duration::from_millis(100));
        c.parar();
        let r = r.recv_timeout(Duration::from_secs(5)).unwrap().unwrap();
        assert!(r.contains("E3030") || r.contains("E3022"), "{r}");
    }
}
