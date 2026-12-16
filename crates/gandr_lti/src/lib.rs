//! LTI 1.3 do Gandr: o editor web dentro do Moodle, do Canvas, do
//! Blackboard ou de qualquer plataforma LTI 1.3, com a nota de volta no
//! livro de notas.
//!
//! Tudo é feito à mão, sobre a biblioteca padrão do Rust:
//!
//! - [`inteiro`] e [`rsa`]: inteiros grandes, geração de chaves RSA e
//!   assinaturas RS256 (o SHA-256 vem de `gandr_pacotes::soma`);
//! - [`jwt`]: JSON Web Tokens assinados e conferidos;
//! - [`http`]: servidor HTTP/1.1 (uma linha de execução por conexão) e
//!   cliente HTTP (endereços `https://` vão pelo programa `curl` do sistema,
//!   como no módulo `rede`);
//! - [`config`]: o `lti.toml`;
//! - [`servidor`]: o fluxo de lançamento OIDC, a entrega do editor com o
//!   exercício, o envio da nota (Assignment and Grade Services) e o Deep
//!   Linking.
//!
//! O servidor fala HTTP puro: em produção ele fica atrás de um proxy reverso
//! (nginx ou Caddy) que cuida do HTTPS. Veja `docs/lti.md`.

pub mod aleatorio;
pub mod banco;
pub mod base64;
pub mod config;
pub mod http;
pub mod inteiro;
pub mod json;
pub mod jwt;
pub mod rsa;
pub mod servidor;
pub mod tempo;

pub use config::Config;
pub use servidor::{Exercicios, InfoExercicio, Nota, Servidor};
