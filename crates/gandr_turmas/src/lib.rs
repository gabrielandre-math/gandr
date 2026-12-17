//! Turmas do Gandr: a plataforma própria da faculdade, com contas de
//! professor e aluno, o painel do professor e o editor web. Até a fase 3 do
//! plano, o mesmo servidor ainda atende o LTI 1.3 (Moodle, Canvas).
//!
//! Feito sobre a biblioteca padrão do Rust, com o SQLite (`rusqlite`) e o
//! Argon2id das senhas (`argon2`):
//!
//! - [`contas`]: contas, sessões, convites e links de senha;
//! - [`turmas`]: turmas da plataforma, código de entrada, lista de alunos;
//! - [`inteiro`] e [`rsa`]: inteiros grandes, geração de chaves RSA e
//!   assinaturas RS256 (o SHA-256 vem de `gandr_pacotes::soma`);
//! - [`jwt`]: JSON Web Tokens assinados e conferidos;
//! - [`http`]: servidor HTTP/1.1 (uma linha de execução por conexão) e
//!   cliente HTTP (endereços `https://` vão pelo programa `curl` do sistema,
//!   como no módulo `rede`);
//! - [`config`]: o `turmas.toml`;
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
pub mod contas;
pub mod http;
pub mod inteiro;
pub mod json;
pub mod jwt;
pub mod rsa;
pub mod servidor;
pub mod tempo;
pub mod turmas;

pub use config::Config;
pub use servidor::{Exercicios, InfoExercicio, Nota, Servidor};
