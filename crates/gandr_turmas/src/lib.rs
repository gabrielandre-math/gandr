//! Turmas do Gandr: a plataforma própria da faculdade, com contas de
//! professor e aluno, turmas, atividades com prazo e nota, o painel do
//! professor e o editor web.
//!
//! Feito sobre a biblioteca padrão do Rust, com o SQLite (`rusqlite`) e o
//! Argon2id das senhas (`argon2`):
//!
//! - [`contas`]: contas, sessões, convites e links de senha;
//! - [`turmas`]: turmas, código de entrada, lista de alunos;
//! - [`atividades`]: exercícios e provas publicados para a turma, com datas,
//!   nota máxima, tentativas e desconto do atraso;
//! - [`notas`]: o livro de notas, com peso por atividade, nota dada à mão
//!   com o motivo e as médias;
//! - [`email`]: a fila de e-mail, mandado por SMTP pelo `curl`;
//! - [`backup`]: a cópia diária do banco e dos exercícios;
//! - [`planilha`]: a planilha `.xlsx` e o `.zip` das exportações;
//! - [`banco`]: o SQLite com entregas, eventos, dicas e provas;
//! - [`isolamento`]: a correção num processo à parte, com limites do sistema;
//! - [`http`]: servidor HTTP/1.1 (uma linha de execução por conexão);
//! - [`config`]: o `turmas.toml`;
//! - [`servidor`]: as rotas das contas, das atividades, do painel e do
//!   editor web, com a fila de correções.
//!
//! O servidor fala HTTP puro: em produção ele fica atrás de um proxy reverso
//! (nginx ou Caddy) que cuida do HTTPS. Veja `docs/turmas.md`.

pub mod aleatorio;
pub mod atividades;
pub mod avisos;
pub mod backup;
pub mod banco;
pub mod config;
pub mod contas;
pub mod demonstracao;
pub mod email;
pub mod http;
pub mod imagens;
pub mod instituicoes;
pub mod isolamento;
pub mod json;
pub mod mensagens;
pub mod mesa;
pub mod notas;
pub mod planilha;
pub mod privacidade;
pub mod servidor;
pub mod tempo;
pub mod turmas;

pub use config::Config;
pub use servidor::{Exercicios, InfoExercicio, Nota, Servidor};
