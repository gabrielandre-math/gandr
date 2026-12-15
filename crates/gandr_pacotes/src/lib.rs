//! Pacotes do Gandr: o manifesto `pacote.toml` (seções `[pacote]`,
//! `[dependencias]` e `[dependencias-dev]`), a trava `pacote.trava`, as
//! versões semânticas, a resolução de dependências com retrocesso, o
//! registro de pacotes (um índice em pasta ou em repositório Git) e o
//! formato de arquivo dos pacotes (`.tar.gz` escrito à mão).
//!
//! Nada aqui depende de outras bibliotecas: o TOML, o SHA-256, o tar e o
//! gzip são escritos do zero. O Git é o comando `git` do sistema, chamado
//! como processo só para dependências do GitHub e para registros remotos.

pub mod arquivo;
pub mod git;
pub mod manifesto;
pub mod projeto;
pub mod registro;
pub mod resolver;
pub mod soma;
pub mod toml;
pub mod trava;
pub mod versao;
