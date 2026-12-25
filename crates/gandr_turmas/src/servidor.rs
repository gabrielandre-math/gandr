//! O servidor das turmas do Gandr.
//!
//! Rotas:
//!
//! - `GET /`: leva às turmas (`/editor/turmas.html`);
//! - `/conta/api/...`: contas, sessões, turmas e atividades (veja `conta.rs`);
//! - `/atividade/api/...`: o aluno abrindo e entregando uma atividade no
//!   editor web (veja `atividade.rs`);
//! - `/painel/api/...`: o painel do professor (veja `painel.rs`);
//! - `GET /editor/...`: o editor web (arquivos de `web/dist`);
//! - `GET /saude`: banco, fila de correções, e-mails e última cópia de
//!   segurança (veja `hospedagem.rs`).
//!
//! Tudo fica num SQLite na pasta `dados` do servidor. As correções passam por
//! uma fila com `corretores` vagas (o `[servidor]` do turmas.toml), para que
//! uma turma inteira entregando junto não tome a máquina toda.

mod atividade;
mod conta;
mod hospedagem;
mod mensageria;
mod notas;
mod painel;

pub use hospedagem::apagar_respostas;

use crate::banco::{Banco, NovaEntrega, Prova};
use crate::config::Config;
use crate::http::{self, Pedido, Resposta};
use crate::json::Json;
use crate::{aleatorio, tempo};
use std::collections::HashMap;
use std::net::TcpListener;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};

/// Um exercício do banco do servidor.
#[derive(Debug, Clone, PartialEq)]
pub struct InfoExercicio {
    pub id: String,
    pub titulo: String,
}

/// O resultado da correção de uma entrega.
#[derive(Debug, Clone, PartialEq)]
pub struct Nota {
    pub nota: f64,
    pub maximo: f64,
    /// Uma linha de resumo para o aluno e para o painel.
    pub resumo: String,
}

/// Quem sabe ler e corrigir os exercícios (a linha de comando usa o
/// corretor do Gandr; os testes usam um corretor de mentira).
pub trait Exercicios: Send + Sync {
    fn listar(&self) -> Vec<InfoExercicio>;
    /// O exercício no formato `gandr-exercicio-1` que o editor web lê.
    fn json_publico(&self, id: &str) -> Option<String>;
    fn corrigir(&self, id: &str, codigo: &str, aluno: &str) -> Result<Nota, String>;
    /// A correção com os detalhes para o painel: cada caso (nome, oculto,
    /// passou, entrada, esperado, obtido, motivo) e os diagnósticos.
    fn corrigir_detalhado(
        &self,
        id: &str,
        codigo: &str,
        aluno: &str,
    ) -> Result<(Nota, Json), String> {
        self.corrigir(id, codigo, aluno).map(|n| (n, Json::Nulo))
    }
    /// O exercício inteiro para o professor editar (com os testes ocultos e o
    /// gabarito), no formato do rascunho do painel.
    fn fonte(&self, _id: &str) -> Option<Json> {
        None
    }
    /// Confere um rascunho do painel: lê o exercício e roda o gabarito nos
    /// testes. Responde `{ok, erro?, casos, nota, maximo}`.
    fn validar(&self, _rascunho: &Json) -> Json {
        Json::objeto()
            .com("ok", false)
            .com("erro", "este servidor não cria exercícios")
    }
    /// Grava o rascunho (já validado) na pasta `pasta` do banco de exercícios
    /// e devolve o id. Com `id`, substitui um exercício do banco.
    fn salvar(&self, _pasta: &str, _rascunho: &Json, _id: Option<&str>) -> Result<String, String> {
        Err("este servidor não cria exercícios".into())
    }
    /// Agrupa respostas parecidas: cada resposta é (usuário, nome, código).
    fn similaridade(&self, _id: &str, _respostas: &[(String, String, String)]) -> Json {
        Json::Lista(Vec::new())
    }
    /// A IA do servidor para criar exercícios (`{provedor, modelo, destino}`),
    /// quando o turmas.toml tem `[ia]`.
    fn ia(&self) -> Option<Json> {
        None
    }
    /// Pede um rascunho à IA do servidor.
    fn ia_gerar(&self, _pedido: &Json) -> Result<Json, String> {
        Err("a IA não está ligada neste servidor (veja [ia] no turmas.toml)".into())
    }
}

#[derive(Default)]
struct Estado {
    /// Tentativas que falharam (senha ou código), por chave.
    tentativas: HashMap<String, Vec<i64>>,
    /// Quando o zelador procurou prazos para avisar pela última vez.
    ultimos_avisos: i64,
    /// O erro da última cópia de segurança, se ela falhou.
    erro_do_backup: Option<String>,
    /// Quando saiu cada e-mail do último minuto (o ritmo de envio).
    enviados: Vec<i64>,
}

impl Estado {
    fn limpar(&mut self, agora: i64) {
        self.tentativas.retain(|_, v| {
            v.retain(|t| *t + conta::JANELA_DE_TENTATIVAS > agora);
            !v.is_empty()
        });
    }
}

/// A fila das correções: no máximo `limite` ao mesmo tempo.
struct Fila {
    ocupadas: Mutex<usize>,
    livre: Condvar,
    limite: usize,
}

/// Uma vaga na fila; sai dela ao sair de escopo.
struct Vaga<'a>(&'a Fila);

impl Fila {
    fn nova(limite: usize) -> Fila {
        Fila {
            ocupadas: Mutex::new(0),
            livre: Condvar::new(),
            limite: limite.max(1),
        }
    }

    fn entrar(&self) -> Vaga<'_> {
        let mut n = self.ocupadas.lock().unwrap_or_else(|e| e.into_inner());
        while *n >= self.limite {
            n = self.livre.wait(n).unwrap_or_else(|e| e.into_inner());
        }
        *n += 1;
        Vaga(self)
    }
}

impl Drop for Vaga<'_> {
    fn drop(&mut self) {
        let mut n = self.0.ocupadas.lock().unwrap_or_else(|e| e.into_inner());
        *n = n.saturating_sub(1);
        self.0.livre.notify_one();
    }
}

struct Interno {
    config: Config,
    exercicios: Box<dyn Exercicios>,
    estado: Mutex<Estado>,
    registrar: bool,
    /// O banco (`dados/turmas.sqlite`); sem ele, sem contas nem painel.
    banco: Option<Banco>,
    fila: Fila,
    /// Quando o servidor subiu.
    inicio: i64,
}

/// O servidor (barato de clonar: as cópias dividem o estado).
#[derive(Clone)]
pub struct Servidor {
    interno: Arc<Interno>,
}

/// O código do catálogo de todo erro do servidor das turmas.
const CODIGO: &str = "E2203";

/// Um erro respondido em JSON, com código do catálogo.
struct Falha {
    status: u16,
    codigo: &'static str,
    mensagem: String,
}

fn falha(status: u16, m: impl Into<String>) -> Falha {
    Falha {
        status,
        codigo: CODIGO,
        mensagem: m.into(),
    }
}

fn interno(e: String) -> Falha {
    falha(500, e)
}

fn texto_de<'a>(j: &'a Json, chave: &str) -> Option<&'a str> {
    j.obter(chave).and_then(|x| x.texto())
}

impl Servidor {
    pub fn novo(config: Config, exercicios: Box<dyn Exercicios>) -> Servidor {
        let banco = match Banco::abrir_dados(&config.dados) {
            Ok(b) => Some(b),
            Err(e) => {
                eprintln!(
                    "aviso: as contas e o painel ficam desligados, sem o banco em {}: {e}",
                    config.dados.display()
                );
                None
            }
        };
        let fila = Fila::nova(config.corretores);
        Servidor {
            interno: Arc::new(Interno {
                config,
                exercicios,
                estado: Mutex::new(Estado::default()),
                registrar: true,
                banco,
                fila,
                inicio: tempo::agora(),
            }),
        }
    }

    /// Não escreve uma linha por entrega na saída de erros.
    pub fn silencioso(self) -> Servidor {
        let mut i = Arc::try_unwrap(self.interno)
            .unwrap_or_else(|_| panic!("silencioso() precisa vir antes de clonar o servidor"));
        i.registrar = false;
        Servidor {
            interno: Arc::new(i),
        }
    }

    pub fn config(&self) -> &Config {
        &self.interno.config
    }

    fn registrar(&self, linha: &str) {
        if self.interno.registrar {
            use std::io::Write;
            let _ = writeln!(
                std::io::stderr(),
                "[{}] {linha}",
                tempo::iso8601(tempo::agora())
            );
        }
    }

    fn estado(&self) -> std::sync::MutexGuard<'_, Estado> {
        self.interno
            .estado
            .lock()
            .unwrap_or_else(|e| e.into_inner())
    }

    /// Atende as conexões, uma linha de execução por conexão (não volta).
    pub fn escutar(&self, ouvinte: TcpListener) {
        self.ligar_zelador();
        for conexao in ouvinte.incoming() {
            let Ok(mut c) = conexao else { continue };
            let s = self.clone();
            std::thread::spawn(move || {
                let r = match http::ler_pedido(&mut c) {
                    Ok(mut p) => {
                        p.remoto = c.peer_addr().ok().map(|a| a.ip().to_string());
                        s.atender(&p)
                    }
                    Err(e) => Resposta::texto(400, format!("pedido inválido: {e}\n")),
                };
                let _ = http::escrever_resposta(&mut c, &r);
            });
        }
    }

    /// Responde um pedido (sem rede: os testes chamam direto).
    pub fn atender(&self, p: &Pedido) -> Resposta {
        let rota = p.caminho.as_str();
        match (p.metodo.as_str(), rota) {
            ("GET", "/") => Resposta::redirecionar(303, "/editor/turmas.html"),
            ("GET", "/saude") => self.saude(),
            (_, r) if r.starts_with("/conta/api/") => self.conta(p),
            (_, r) if r.starts_with("/atividade/api/") => self.atividade(p),
            (_, r) if r.starts_with("/painel/api/") => self.painel(p),
            ("GET", "/editor") => Resposta::redirecionar(301, "/editor/"),
            ("GET", _) if rota.starts_with("/editor/") => self.arquivo_do_editor(rota),
            _ => Resposta::texto(404, "página não encontrada\n"),
        }
    }

    /// Um erro em JSON, no formato `{erro, codigo}`.
    fn erro_em_json(f: &Falha) -> Resposta {
        Resposta::json(
            f.status,
            Json::objeto()
                .com("erro", f.mensagem.as_str())
                .com("codigo", f.codigo)
                .escrever(),
        )
    }

    /// Corrige pela fila: espera uma vaga se todos os corretores estão
    /// ocupados.
    fn corrigir(&self, id: &str, codigo: &str, nome: &str) -> Result<(Nota, Json), String> {
        let _vaga = self.interno.fila.entrar();
        self.interno.exercicios.corrigir_detalhado(id, codigo, nome)
    }

    /// Guarda a resposta em `entregas/<exercício>/<aluno>.gandr`, com o
    /// cabeçalho que o `gandr corrigir` e o `gandr similaridade` entendem.
    fn guardar(&self, usuario: &str, nome: &str, id: &str, codigo: &str) -> Result<(), String> {
        let Some(pasta) = &self.interno.config.entregas else {
            return Ok(());
        };
        let pasta = pasta.join(id);
        std::fs::create_dir_all(&pasta).map_err(|e| e.to_string())?;
        let titulo = self
            .interno
            .exercicios
            .listar()
            .into_iter()
            .find(|x| x.id == id)
            .map(|x| x.titulo)
            .unwrap_or_else(|| id.to_string());
        let resumo = gandr_pacotes::soma::sha256_bytes(usuario.as_bytes());
        let sufixo: String = resumo.iter().take(3).map(|b| format!("{b:02x}")).collect();
        let arquivo = pasta.join(format!("{}-{sufixo}.gandr", nome_de_arquivo(nome)));
        let limpar = |t: &str| t.replace(['\r', '\n'], " ");
        let texto = format!(
            "// exercício: {}\n// aluno: {}\n{codigo}",
            limpar(&titulo),
            limpar(nome)
        );
        std::fs::write(&arquivo, texto).map_err(|e| e.to_string())
    }

    /// Os títulos dos exercícios do banco, por id.
    fn titulos(&self) -> HashMap<String, String> {
        self.interno
            .exercicios
            .listar()
            .into_iter()
            .map(|x| (x.id, x.titulo))
            .collect()
    }

    /// Os exercícios que a turma enxerga: os do servidor e os da sua pasta
    /// (os das outras turmas ficam de fora).
    fn exercicios_visiveis(&self, turma: &str) -> Vec<Json> {
        let minha = format!("{}/", pasta_da_turma(turma));
        self.interno
            .exercicios
            .listar()
            .into_iter()
            .filter(|x| !x.id.starts_with("turma-") || x.id.starts_with(&minha))
            .map(|x| {
                Json::objeto()
                    .com("id", x.id.as_str())
                    .com("titulo", x.titulo.as_str())
                    .com("da_turma", x.id.starts_with(&minha))
            })
            .collect()
    }

    /// Se a turma enxerga o exercício.
    fn exercicio_visivel(&self, turma: &str, id: &str) -> bool {
        let minha = format!("{}/", pasta_da_turma(turma));
        (!id.starts_with("turma-") || id.starts_with(&minha))
            && self.interno.exercicios.listar().iter().any(|x| x.id == id)
    }

    fn arquivo_do_editor(&self, rota: &str) -> Resposta {
        let relativo = rota.trim_start_matches("/editor/");
        let caminho = Path::new(relativo);
        if caminho
            .components()
            .any(|c| !matches!(c, Component::Normal(_)))
        {
            return Resposta::texto(404, "página não encontrada\n");
        }
        let mut alvo: PathBuf = self.interno.config.editor.join(caminho);
        if relativo.is_empty() || alvo.is_dir() {
            alvo = alvo.join("index.html");
        }
        match std::fs::read(&alvo) {
            Ok(b) => Resposta::nova(200, tipo_de(&alvo), b),
            Err(_) if relativo.is_empty() => Resposta::texto(
                404,
                format!(
                    "o editor web não está em {}; monte-o com `sh web/montar.sh` e confira `editor` no turmas.toml\n",
                    self.interno.config.editor.display()
                ),
            ),
            Err(_) => Resposta::texto(404, "página não encontrada\n"),
        }
    }
}

/// A pasta da turma no banco de exercícios: `turma-` e 10 dígitos do resumo.
pub fn pasta_da_turma(turma: &str) -> String {
    let r = gandr_pacotes::soma::sha256_bytes(turma.as_bytes());
    let h: String = r.iter().take(5).map(|b| format!("{b:02x}")).collect();
    format!("turma-{h}")
}

/// `Ana Lima` vira `ana-lima` (sem acentos, só letras, números e hífens).
pub fn nome_de_arquivo(nome: &str) -> String {
    let mut s = String::new();
    for c in gandr_diagnosticos::sem_acentos(nome).chars() {
        if c.is_ascii_alphanumeric() {
            s.push(c.to_ascii_lowercase());
        } else if !s.ends_with('-') && !s.is_empty() {
            s.push('-');
        }
    }
    let s = s.trim_end_matches('-').chars().take(60).collect::<String>();
    if s.is_empty() {
        "aluno".into()
    } else {
        s
    }
}

fn tipo_de(p: &Path) -> &'static str {
    match p.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" | "map" => "application/json",
        "wasm" => "application/wasm",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        "ttf" => "font/ttf",
        "gandr" | "txt" | "md" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn nomes_de_arquivo() {
        assert_eq!(nome_de_arquivo("Ana Lúcia  Lima"), "ana-lucia-lima");
        assert_eq!(nome_de_arquivo("../.."), "aluno");
        assert_eq!(nome_de_arquivo(""), "aluno");
    }
}
