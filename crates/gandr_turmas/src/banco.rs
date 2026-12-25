//! Os dados da plataforma de turmas, num arquivo SQLite no servidor da
//! faculdade (`dados/turmas.sqlite`). Nada sai da máquina.
//!
//! - `turma`: uma turma da plataforma do Gandr (as antigas, de antes das
//!   contas, continuam no arquivo, só para consulta);
//! - `pessoa`: quem está na turma, com o papel (aluno ou professor); nas
//!   turmas do Gandr o usuário é `conta:<id>`;
//! - `abertura`: a primeira e a última vez que cada aluno abriu cada exercício;
//! - `entrega`: cada resposta entregue, com o código, a nota e os testes;
//! - `evento`: cada execução no editor, com o código do erro e a linha;
//! - `dica`: o recado que o professor mandou para quem está travado;
//! - `prova` e `prova_aluno`: a janela, as regras e o que cada aluno fez;
//! - `atividade`: o exercício ou a prova publicada para a turma, com as
//!   datas, a nota máxima e as tentativas (ver o módulo `atividades`);
//! - `conta`, `sessao`, `convite` e `link_senha`: as contas da plataforma
//!   (ver o módulo `contas`);
//! - `codigo_turma`: o código de entrada de cada turma da plataforma (as
//!   turmas e quem está nelas ficam em `turma` e `pessoa`; ver o módulo
//!   `turmas`);
//! - `email`: a fila das mensagens (ver o módulo `email`) e `aviso_prazo`,
//!   quem já recebeu o aviso de cada atividade;
//! - `instituicao`: as faculdades que dividem o servidor; contas e turmas
//!   sem instituição são da principal (o `nome` do turmas.toml);
//! - `acao`: o registro do que cada professor fez nas turmas;
//! - `chave_app`: as chaves que ligam o app de computador do professor ao
//!   painel (só o resumo SHA-256 fica guardado).

use crate::json::Json;
use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;
use std::sync::Mutex;

const ESQUEMA: &str = r#"
PRAGMA journal_mode = WAL;
PRAGMA foreign_keys = ON;
CREATE TABLE IF NOT EXISTS turma (
    id TEXT PRIMARY KEY,
    plataforma TEXT NOT NULL,
    titulo TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS pessoa (
    turma TEXT NOT NULL,
    usuario TEXT NOT NULL,
    nome TEXT NOT NULL,
    papel TEXT NOT NULL,
    visto INTEGER NOT NULL,
    PRIMARY KEY (turma, usuario)
);
CREATE TABLE IF NOT EXISTS abertura (
    turma TEXT NOT NULL,
    usuario TEXT NOT NULL,
    exercicio TEXT NOT NULL,
    primeira INTEGER NOT NULL,
    ultima INTEGER NOT NULL,
    PRIMARY KEY (turma, usuario, exercicio)
);
CREATE TABLE IF NOT EXISTS entrega (
    id INTEGER PRIMARY KEY,
    turma TEXT NOT NULL,
    usuario TEXT NOT NULL,
    exercicio TEXT NOT NULL,
    quando INTEGER NOT NULL,
    codigo TEXT NOT NULL,
    nota REAL NOT NULL,
    maximo REAL NOT NULL,
    resumo TEXT NOT NULL,
    detalhes TEXT NOT NULL,
    prova INTEGER,
    atividade INTEGER,
    nota_final REAL
);
CREATE INDEX IF NOT EXISTS entrega_turma ON entrega (turma, exercicio, usuario);
CREATE TABLE IF NOT EXISTS evento (
    id INTEGER PRIMARY KEY,
    turma TEXT NOT NULL,
    usuario TEXT NOT NULL,
    exercicio TEXT NOT NULL,
    quando INTEGER NOT NULL,
    tipo TEXT NOT NULL,
    erro TEXT,
    linha INTEGER
);
CREATE INDEX IF NOT EXISTS evento_turma ON evento (turma, exercicio);
CREATE TABLE IF NOT EXISTS dica (
    id INTEGER PRIMARY KEY,
    turma TEXT NOT NULL,
    exercicio TEXT NOT NULL,
    usuario TEXT NOT NULL,
    texto TEXT NOT NULL,
    autor TEXT NOT NULL,
    quando INTEGER NOT NULL,
    lida INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS prova (
    id INTEGER PRIMARY KEY,
    turma TEXT NOT NULL,
    titulo TEXT NOT NULL,
    inicio INTEGER NOT NULL,
    fim INTEGER NOT NULL,
    exercicios TEXT NOT NULL,
    aleatoria INTEGER NOT NULL,
    bloquear_colar INTEGER NOT NULL,
    criada INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS prova_aluno (
    prova INTEGER NOT NULL,
    usuario TEXT NOT NULL,
    ordem TEXT NOT NULL,
    comecou INTEGER NOT NULL,
    terminou INTEGER,
    colagens INTEGER NOT NULL DEFAULT 0,
    saidas INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (prova, usuario)
);
CREATE TABLE IF NOT EXISTS conta (
    id INTEGER PRIMARY KEY,
    nome TEXT NOT NULL,
    email TEXT NOT NULL UNIQUE,
    senha TEXT,
    papel TEXT NOT NULL,
    criada INTEGER NOT NULL,
    senha_trocada INTEGER
);
CREATE TABLE IF NOT EXISTS sessao (
    resumo TEXT PRIMARY KEY,
    conta INTEGER NOT NULL REFERENCES conta (id) ON DELETE CASCADE,
    csrf TEXT NOT NULL,
    criada INTEGER NOT NULL,
    visto INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS sessao_conta ON sessao (conta);
CREATE TABLE IF NOT EXISTS convite (
    resumo TEXT PRIMARY KEY,
    papel TEXT NOT NULL,
    criado_por INTEGER NOT NULL REFERENCES conta (id) ON DELETE CASCADE,
    criado INTEGER NOT NULL,
    expira INTEGER NOT NULL,
    usado INTEGER
);
CREATE TABLE IF NOT EXISTS link_senha (
    resumo TEXT PRIMARY KEY,
    conta INTEGER NOT NULL REFERENCES conta (id) ON DELETE CASCADE,
    motivo TEXT NOT NULL,
    criado INTEGER NOT NULL,
    expira INTEGER NOT NULL,
    usado INTEGER
);
CREATE TABLE IF NOT EXISTS codigo_turma (
    turma TEXT PRIMARY KEY,
    codigo TEXT NOT NULL UNIQUE,
    criado_por INTEGER NOT NULL,
    criado INTEGER NOT NULL,
    expira INTEGER NOT NULL,
    ativo INTEGER NOT NULL DEFAULT 1
);
CREATE TABLE IF NOT EXISTS atividade (
    id INTEGER PRIMARY KEY,
    turma TEXT NOT NULL,
    exercicio TEXT,
    prova INTEGER,
    titulo TEXT NOT NULL,
    abre INTEGER,
    prazo INTEGER,
    nota_maxima REAL NOT NULL,
    tentativas INTEGER NOT NULL,
    aceita_atraso INTEGER NOT NULL,
    desconto INTEGER NOT NULL,
    criada INTEGER NOT NULL,
    criador INTEGER NOT NULL,
    peso REAL NOT NULL DEFAULT 1
);
CREATE INDEX IF NOT EXISTS atividade_turma ON atividade (turma);
CREATE TABLE IF NOT EXISTS nota_manual (
    atividade INTEGER NOT NULL,
    usuario TEXT NOT NULL,
    nota REAL NOT NULL,
    motivo TEXT NOT NULL,
    autor TEXT NOT NULL,
    quando INTEGER NOT NULL,
    PRIMARY KEY (atividade, usuario)
);
CREATE TABLE IF NOT EXISTS nota_alterada (
    id INTEGER PRIMARY KEY,
    atividade INTEGER NOT NULL,
    usuario TEXT NOT NULL,
    antes REAL,
    depois REAL,
    motivo TEXT NOT NULL,
    autor TEXT NOT NULL,
    quando INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS nota_alterada_atividade ON nota_alterada (atividade);
CREATE TABLE IF NOT EXISTS email (
    id INTEGER PRIMARY KEY,
    para TEXT NOT NULL,
    assunto TEXT NOT NULL,
    corpo TEXT NOT NULL,
    tipo TEXT NOT NULL,
    criado INTEGER NOT NULL,
    enviado INTEGER,
    tentativas INTEGER NOT NULL DEFAULT 0,
    erro TEXT,
    proxima INTEGER
);
CREATE INDEX IF NOT EXISTS email_vez ON email (enviado, proxima);
CREATE TABLE IF NOT EXISTS aviso_prazo (
    atividade INTEGER NOT NULL,
    usuario TEXT NOT NULL,
    quando INTEGER NOT NULL,
    PRIMARY KEY (atividade, usuario)
);
CREATE TABLE IF NOT EXISTS instituicao (
    id INTEGER PRIMARY KEY,
    nome TEXT NOT NULL UNIQUE,
    criada INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS acao (
    id INTEGER PRIMARY KEY,
    quando INTEGER NOT NULL,
    conta INTEGER NOT NULL,
    nome TEXT NOT NULL,
    turma TEXT,
    acao TEXT NOT NULL,
    detalhe TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS acao_turma ON acao (turma, quando);
CREATE TABLE IF NOT EXISTS chave_app (
    resumo TEXT PRIMARY KEY,
    turma TEXT NOT NULL,
    usuario TEXT NOT NULL,
    nome TEXT NOT NULL,
    criada INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS imagem (
    id INTEGER PRIMARY KEY,
    dono_tipo TEXT NOT NULL,
    dono TEXT NOT NULL,
    uso TEXT NOT NULL,
    tipo TEXT NOT NULL,
    dados BLOB NOT NULL,
    largura INTEGER NOT NULL,
    altura INTEGER NOT NULL,
    chave TEXT NOT NULL,
    criada INTEGER NOT NULL,
    UNIQUE (dono_tipo, dono, uso)
);
CREATE TABLE IF NOT EXISTS comentario_guardado (
    id INTEGER PRIMARY KEY,
    conta INTEGER NOT NULL,
    texto TEXT NOT NULL,
    usos INTEGER NOT NULL DEFAULT 0,
    criado INTEGER NOT NULL,
    usado INTEGER
);
CREATE INDEX IF NOT EXISTS comentario_por_conta ON comentario_guardado (conta, usado);
CREATE TABLE IF NOT EXISTS notificacao (
    id INTEGER PRIMARY KEY,
    conta INTEGER NOT NULL,
    tipo TEXT NOT NULL,
    turma TEXT,
    titulo TEXT NOT NULL,
    texto TEXT NOT NULL DEFAULT '',
    link TEXT NOT NULL DEFAULT '',
    grupo TEXT,
    autor TEXT,
    criada INTEGER NOT NULL,
    lida INTEGER,
    arquivada INTEGER,
    quantos INTEGER NOT NULL DEFAULT 1,
    essencial INTEGER NOT NULL DEFAULT 0,
    precisa INTEGER NOT NULL DEFAULT 0,
    resumo INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS notificacao_da_conta ON notificacao (conta, arquivada, criada);
CREATE TABLE IF NOT EXISTS preferencia (
    conta INTEGER NOT NULL,
    tipo TEXT NOT NULL,
    turma TEXT NOT NULL DEFAULT '',
    canal TEXT NOT NULL,
    PRIMARY KEY (conta, tipo, turma)
);
CREATE TABLE IF NOT EXISTS preferencia_geral (
    conta INTEGER PRIMARY KEY,
    descanso_de INTEGER NOT NULL,
    descanso_ate INTEGER NOT NULL,
    descanso_ligado INTEGER NOT NULL,
    resumo_hora INTEGER NOT NULL,
    email_sempre INTEGER NOT NULL,
    silenciadas TEXT NOT NULL DEFAULT '',
    ultimo_resumo INTEGER NOT NULL DEFAULT 0,
    token TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS mensagem (
    id INTEGER PRIMARY KEY,
    turma TEXT NOT NULL,
    autor INTEGER NOT NULL,
    tipo TEXT NOT NULL,
    assunto TEXT NOT NULL,
    pre TEXT NOT NULL DEFAULT '',
    corpo TEXT NOT NULL,
    destino TEXT NOT NULL,
    atividade INTEGER,
    estado TEXT NOT NULL,
    sai INTEGER,
    criada INTEGER NOT NULL,
    atualizada INTEGER NOT NULL,
    enviada INTEGER,
    fixada INTEGER NOT NULL DEFAULT 0,
    entrega INTEGER,
    nota_no_email INTEGER NOT NULL DEFAULT 0,
    responder INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS mensagem_da_turma ON mensagem (turma, estado);
CREATE TABLE IF NOT EXISTS mensagem_para (
    mensagem INTEGER NOT NULL,
    conta INTEGER NOT NULL,
    notificacao INTEGER,
    email INTEGER,
    falta TEXT,
    lida INTEGER,
    PRIMARY KEY (mensagem, conta)
);
CREATE INDEX IF NOT EXISTS mensagem_para_conta ON mensagem_para (conta);
CREATE TABLE IF NOT EXISTS resposta (
    id INTEGER PRIMARY KEY,
    mensagem INTEGER NOT NULL,
    aluno INTEGER NOT NULL,
    autor INTEGER NOT NULL,
    texto TEXT NOT NULL,
    criada INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS resposta_da_mensagem ON resposta (mensagem, aluno);
CREATE TABLE IF NOT EXISTS modelo (
    id INTEGER PRIMARY KEY,
    dono INTEGER,
    turma TEXT,
    nome TEXT NOT NULL,
    assunto TEXT NOT NULL,
    corpo TEXT NOT NULL,
    criado INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS regra (
    turma TEXT NOT NULL,
    tipo TEXT NOT NULL,
    ligada INTEGER NOT NULL DEFAULT 0,
    assunto TEXT,
    corpo TEXT,
    desde INTEGER NOT NULL,
    PRIMARY KEY (turma, tipo)
);
CREATE TABLE IF NOT EXISTS regra_envio (
    turma TEXT NOT NULL,
    tipo TEXT NOT NULL,
    conta INTEGER NOT NULL,
    atividade INTEGER NOT NULL,
    quando INTEGER NOT NULL,
    PRIMARY KEY (turma, tipo, conta, atividade)
);
CREATE TABLE IF NOT EXISTS email_tela (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    modo TEXT NOT NULL,
    servidor TEXT,
    porta INTEGER,
    seguranca TEXT,
    usuario TEXT,
    remetente TEXT NOT NULL,
    responder_para TEXT,
    ritmo INTEGER NOT NULL DEFAULT 20,
    senha_quando INTEGER,
    atualizado INTEGER NOT NULL,
    por TEXT NOT NULL
);
"#;

/// Uma entrega para gravar.
#[derive(Debug, Clone)]
pub struct NovaEntrega<'a> {
    pub turma: &'a str,
    pub usuario: &'a str,
    pub exercicio: &'a str,
    pub quando: i64,
    pub codigo: &'a str,
    pub nota: f64,
    pub maximo: f64,
    pub resumo: &'a str,
    pub detalhes: &'a Json,
    pub prova: Option<i64>,
    /// A atividade da entrega (as de versões antigas não têm).
    pub atividade: Option<i64>,
    /// A nota na escala da atividade, com o desconto do atraso.
    pub nota_final: Option<f64>,
}

/// Uma prova.
#[derive(Debug, Clone, PartialEq)]
pub struct Prova {
    pub id: i64,
    pub turma: String,
    pub titulo: String,
    pub inicio: i64,
    pub fim: i64,
    pub exercicios: Vec<String>,
    pub aleatoria: bool,
    pub bloquear_colar: bool,
}

impl Prova {
    pub fn json(&self) -> Json {
        Json::objeto()
            .com("id", self.id)
            .com("titulo", self.titulo.as_str())
            .com("inicio", self.inicio)
            .com("fim", self.fim)
            .com(
                "exercicios",
                Json::Lista(
                    self.exercicios
                        .iter()
                        .map(|e| Json::from(e.as_str()))
                        .collect(),
                ),
            )
            .com("aleatoria", self.aleatoria)
            .com("bloquear_colar", self.bloquear_colar)
    }
}

/// A linha de uma tabela, como JSON (os nomes são os das colunas).
fn linha_json(r: &rusqlite::Row, colunas: &[&str]) -> rusqlite::Result<Json> {
    let mut j = Json::objeto();
    for (i, c) in colunas.iter().enumerate() {
        let v: rusqlite::types::Value = r.get(i)?;
        let valor = match v {
            rusqlite::types::Value::Null => Json::Nulo,
            rusqlite::types::Value::Integer(n) => Json::from(n),
            rusqlite::types::Value::Real(x) => Json::from(x),
            rusqlite::types::Value::Text(t) => Json::from(t),
            rusqlite::types::Value::Blob(_) => Json::Nulo,
        };
        j.inserir(c, valor);
    }
    Ok(j)
}

/// Colunas que entraram depois da primeira versão do banco: quem já tinha o
/// arquivo ganha as colunas na primeira vez que o servidor abre.
const COLUNAS_NOVAS: &[(&str, &str, &str)] = &[
    ("turma", "disciplina", "TEXT"),
    ("turma", "periodo", "TEXT"),
    ("turma", "criada", "INTEGER"),
    ("turma", "arquivada", "INTEGER"),
    ("pessoa", "matricula", "TEXT"),
    ("convite", "turma", "TEXT"),
    ("convite", "email", "TEXT"),
    ("convite", "nome", "TEXT"),
    ("convite", "matricula", "TEXT"),
    ("entrega", "atividade", "INTEGER"),
    ("entrega", "nota_final", "REAL"),
    ("atividade", "peso", "REAL NOT NULL DEFAULT 1"),
    ("conta", "instituicao", "INTEGER"),
    ("conta", "termos_versao", "TEXT"),
    ("conta", "termos_quando", "INTEGER"),
    ("turma", "instituicao", "INTEGER"),
    ("turma", "capa_galeria", "TEXT"),
    ("turma", "capa_y", "REAL"),
    ("turma", "cor", "TEXT"),
    ("turma", "fotos_colegas", "INTEGER"),
    ("conta", "foto_colegas", "INTEGER"),
    ("instituicao", "cor", "TEXT"),
    ("email", "html", "TEXT"),
    ("email", "responder_para", "TEXT"),
    ("email", "descadastro", "TEXT"),
    ("email", "nome_remetente", "TEXT"),
    ("email", "notificacao", "INTEGER"),
    ("email", "mensagem", "INTEGER"),
    ("email", "conta", "INTEGER"),
    ("email", "pulado", "INTEGER"),
    ("email", "avisado", "INTEGER"),
];

/// Colunas que saíram: a `enviada` da entrega dizia se a nota tinha ido ao
/// livro de notas de uma plataforma de fora.
const COLUNAS_QUE_SAIRAM: &[(&str, &str)] = &[("entrega", "enviada")];

fn tem_coluna(c: &Connection, tabela: &str, coluna: &str) -> Result<bool, String> {
    c.prepare(&format!("PRAGMA table_info({tabela})"))
        .and_then(|mut q| {
            let nomes = q.query_map([], |r| r.get::<_, String>(1))?;
            Ok(nomes.filter_map(Result::ok).any(|n| n == coluna))
        })
        .map_err(erro)
}

fn migrar(c: &Connection) -> Result<(), String> {
    for (tabela, coluna, tipo) in COLUNAS_NOVAS {
        if !tem_coluna(c, tabela, coluna)? {
            c.execute_batch(&format!("ALTER TABLE {tabela} ADD COLUMN {coluna} {tipo}"))
                .map_err(erro)?;
        }
    }
    for (tabela, coluna) in COLUNAS_QUE_SAIRAM {
        if tem_coluna(c, tabela, coluna)? {
            c.execute_batch(&format!("ALTER TABLE {tabela} DROP COLUMN {coluna}"))
                .map_err(erro)?;
        }
    }
    Ok(())
}

pub(crate) fn erro(e: rusqlite::Error) -> String {
    format!("banco do painel: {e}")
}

pub struct Banco {
    conexao: Mutex<Connection>,
}

impl Banco {
    /// Abre (ou cria) o arquivo do banco.
    pub fn abrir(arquivo: &Path) -> Result<Banco, String> {
        if let Some(p) = arquivo.parent() {
            std::fs::create_dir_all(p)
                .map_err(|e| format!("não consegui criar {}: {e}", p.display()))?;
        }
        let c = Connection::open(arquivo)
            .map_err(|e| format!("não consegui abrir {}: {e}", arquivo.display()))?;
        Banco::preparar(c)
    }

    /// O banco da pasta `dados` do servidor (`turmas.sqlite`). O
    /// `painel.sqlite` de versões antigas muda de nome na primeira vez.
    pub fn abrir_dados(pasta: &Path) -> Result<Banco, String> {
        let novo = pasta.join("turmas.sqlite");
        let velho = pasta.join("painel.sqlite");
        if !novo.exists() && velho.exists() {
            for fim in ["", "-wal", "-shm"] {
                let de = pasta.join(format!("painel.sqlite{fim}"));
                if de.exists() {
                    std::fs::rename(&de, pasta.join(format!("turmas.sqlite{fim}"))).map_err(
                        |e| {
                            format!(
                                "não consegui renomear {} para turmas.sqlite: {e}",
                                de.display()
                            )
                        },
                    )?;
                }
            }
        }
        Banco::abrir(&novo)
    }

    /// Um banco só na memória (testes).
    pub fn em_memoria() -> Result<Banco, String> {
        Banco::preparar(Connection::open_in_memory().map_err(erro)?)
    }

    fn preparar(c: Connection) -> Result<Banco, String> {
        c.busy_timeout(std::time::Duration::from_secs(5))
            .map_err(erro)?;
        c.execute_batch(ESQUEMA).map_err(erro)?;
        migrar(&c)?;
        Ok(Banco {
            conexao: Mutex::new(c),
        })
    }

    pub(crate) fn c(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conexao.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub(crate) fn consulta(
        &self,
        sql: &str,
        parametros: &[&dyn rusqlite::ToSql],
        colunas: &[&str],
    ) -> Result<Vec<Json>, String> {
        let c = self.c();
        let mut q = c.prepare(sql).map_err(erro)?;
        let linhas = q
            .query_map(parametros, |r| linha_json(r, colunas))
            .map_err(erro)?;
        linhas.collect::<Result<Vec<_>, _>>().map_err(erro)
    }

    // ----- pessoas e aberturas -----------------------------------------------------------

    /// A primeira e a última vez que o aluno abriu o exercício.
    pub fn registrar_abertura(
        &self,
        turma: &str,
        usuario: &str,
        exercicio: &str,
        agora: i64,
    ) -> Result<(), String> {
        self.c()
            .execute(
                "INSERT INTO abertura (turma, usuario, exercicio, primeira, ultima) VALUES (?1, ?2, ?3, ?4, ?4)
                 ON CONFLICT(turma, usuario, exercicio) DO UPDATE SET ultima = excluded.ultima",
                params![turma, usuario, exercicio, agora],
            )
            .map_err(erro)?;
        Ok(())
    }

    /// Registra a turma, a pessoa e (para alunos) a abertura do exercício.
    #[allow(clippy::too_many_arguments)]
    pub fn registrar_pessoa(
        &self,
        turma: &str,
        plataforma: &str,
        titulo_turma: &str,
        usuario: &str,
        nome: &str,
        papel: &str,
        exercicio: Option<&str>,
        agora: i64,
    ) -> Result<(), String> {
        let c = self.c();
        c.execute(
            "INSERT INTO turma (id, plataforma, titulo) VALUES (?1, ?2, ?3)
             ON CONFLICT(id) DO UPDATE SET titulo = excluded.titulo",
            params![turma, plataforma, titulo_turma],
        )
        .map_err(erro)?;
        c.execute(
            "INSERT INTO pessoa (turma, usuario, nome, papel, visto) VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(turma, usuario) DO UPDATE SET nome = excluded.nome, papel = excluded.papel, visto = excluded.visto",
            params![turma, usuario, nome, papel, agora],
        )
        .map_err(erro)?;
        if let Some(ex) = exercicio {
            c.execute(
                "INSERT INTO abertura (turma, usuario, exercicio, primeira, ultima) VALUES (?1, ?2, ?3, ?4, ?4)
                 ON CONFLICT(turma, usuario, exercicio) DO UPDATE SET ultima = excluded.ultima",
                params![turma, usuario, ex, agora],
            )
            .map_err(erro)?;
        }
        Ok(())
    }

    pub fn titulo_da_turma(&self, turma: &str) -> Option<String> {
        self.c()
            .query_row("SELECT titulo FROM turma WHERE id = ?1", [turma], |r| {
                r.get(0)
            })
            .optional()
            .ok()
            .flatten()
    }

    // ----- entregas e eventos -----------------------------------------------------------

    pub fn gravar_entrega(&self, e: &NovaEntrega) -> Result<i64, String> {
        let c = self.c();
        c.execute(
            "INSERT INTO entrega (turma, usuario, exercicio, quando, codigo, nota, maximo, resumo, detalhes, prova, atividade, nota_final)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                e.turma,
                e.usuario,
                e.exercicio,
                e.quando,
                e.codigo,
                e.nota,
                e.maximo,
                e.resumo,
                e.detalhes.escrever(),
                e.prova,
                e.atividade,
                e.nota_final
            ],
        )
        .map_err(erro)?;
        Ok(c.last_insert_rowid())
    }

    /// Uma execução no editor: `tipo` é `executar` ou `testar`; `erro` é o
    /// código do catálogo (E3007...) e `linha`, onde parou.
    #[allow(clippy::too_many_arguments)]
    pub fn gravar_evento(
        &self,
        turma: &str,
        usuario: &str,
        exercicio: &str,
        quando: i64,
        tipo: &str,
        erro_: Option<&str>,
        linha: Option<i64>,
    ) -> Result<(), String> {
        self.c()
            .execute(
                "INSERT INTO evento (turma, usuario, exercicio, quando, tipo, erro, linha) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![turma, usuario, exercicio, quando, tipo, erro_, linha],
            )
            .map_err(erro)?;
        Ok(())
    }

    // ----- visão da turma ---------------------------------------------------------------

    pub fn turmas(&self) -> Result<Vec<Json>, String> {
        self.consulta(
            "SELECT t.id, t.titulo, t.plataforma,
                    (SELECT COUNT(*) FROM pessoa p WHERE p.turma = t.id AND p.papel = 'aluno') AS alunos
             FROM turma t ORDER BY t.titulo",
            &[],
            &["id", "titulo", "plataforma", "alunos"],
        )
    }

    pub fn alunos(&self, turma: &str) -> Result<Vec<Json>, String> {
        self.consulta(
            "SELECT usuario, nome, visto FROM pessoa WHERE turma = ?1 AND papel = 'aluno' ORDER BY nome",
            &[&turma],
            &["usuario", "nome", "visto"],
        )
    }

    /// Exercícios com alguma atividade na turma (aberto ou entregue).
    pub fn exercicios_da_turma(&self, turma: &str) -> Result<Vec<String>, String> {
        let c = self.c();
        let mut q = c
            .prepare(
                "SELECT exercicio FROM abertura WHERE turma = ?1
                 UNION SELECT exercicio FROM entrega WHERE turma = ?1 AND prova IS NULL ORDER BY 1",
            )
            .map_err(erro)?;
        let v = q
            .query_map([turma], |r| r.get::<_, String>(0))
            .map_err(erro)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(erro)?;
        Ok(v)
    }

    /// Exercícios da turma que só apareceram como questão de prova: nenhuma
    /// atividade publicada com eles e nenhuma entrega fora de prova.
    pub fn exercicios_so_de_prova(&self, turma: &str) -> Result<Vec<String>, String> {
        let c = self.c();
        let mut q = c
            .prepare(
                "SELECT DISTINCT q.value FROM prova p, json_each(p.exercicios) q
                 WHERE p.turma = ?1
                   AND NOT EXISTS (SELECT 1 FROM atividade a WHERE a.turma = p.turma AND a.exercicio = q.value)
                   AND NOT EXISTS (SELECT 1 FROM entrega e WHERE e.turma = p.turma AND e.exercicio = q.value AND e.prova IS NULL)",
            )
            .map_err(erro)?;
        let v = q
            .query_map([turma], |r| r.get::<_, String>(0))
            .map_err(erro)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(erro)?;
        Ok(v)
    }

    /// Uma célula por aluno e exercício: a nota da última entrega,
    /// tentativas, tempo até a primeira entrega (segundos desde a primeira
    /// abertura) e última atividade. As entregas feitas dentro de uma prova
    /// ficam fora: a prova tem a sua própria tela no painel.
    pub fn celulas(&self, turma: &str) -> Result<Vec<Json>, String> {
        self.consulta(
            "SELECT a.usuario, a.exercicio,
                    (SELECT e.nota FROM entrega e WHERE e.turma = a.turma AND e.usuario = a.usuario AND e.exercicio = a.exercicio AND e.prova IS NULL ORDER BY e.quando DESC, e.id DESC LIMIT 1) AS nota,
                    (SELECT e.maximo FROM entrega e WHERE e.turma = a.turma AND e.usuario = a.usuario AND e.exercicio = a.exercicio AND e.prova IS NULL ORDER BY e.quando DESC, e.id DESC LIMIT 1) AS maximo,
                    (SELECT COUNT(*) FROM entrega e WHERE e.turma = a.turma AND e.usuario = a.usuario AND e.exercicio = a.exercicio AND e.prova IS NULL) AS tentativas,
                    (SELECT MIN(e.quando) FROM entrega e WHERE e.turma = a.turma AND e.usuario = a.usuario AND e.exercicio = a.exercicio AND e.prova IS NULL) - a.primeira AS ate_entregar,
                    MAX(a.ultima, IFNULL((SELECT MAX(v.quando) FROM evento v WHERE v.turma = a.turma AND v.usuario = a.usuario AND v.exercicio = a.exercicio), 0),
                        IFNULL((SELECT MAX(e.quando) FROM entrega e WHERE e.turma = a.turma AND e.usuario = a.usuario AND e.exercicio = a.exercicio), 0)) AS ultima,
                    (SELECT COUNT(*) FROM evento v WHERE v.turma = a.turma AND v.usuario = a.usuario AND v.exercicio = a.exercicio) AS execucoes
             FROM abertura a WHERE a.turma = ?1",
            &[&turma],
            &["usuario", "exercicio", "nota", "maximo", "tentativas", "ate_entregar", "ultima", "execucoes"],
        )
    }

    pub fn entregas_do_aluno(&self, turma: &str, usuario: &str) -> Result<Vec<Json>, String> {
        let mut v = self.consulta(
            "SELECT id, exercicio, quando, codigo, nota, maximo, resumo, detalhes, prova, atividade, nota_final
             FROM entrega WHERE turma = ?1 AND usuario = ?2 ORDER BY quando DESC",
            &[&turma, &usuario],
            &[
                "id",
                "exercicio",
                "quando",
                "codigo",
                "nota",
                "maximo",
                "resumo",
                "detalhes",
                "prova",
                "atividade",
                "nota_final",
            ],
        )?;
        for e in &mut v {
            let d = e
                .obter("detalhes")
                .and_then(|x| x.texto())
                .and_then(|t| Json::ler(t).ok())
                .unwrap_or(Json::Nulo);
            e.inserir("detalhes", d);
        }
        Ok(v)
    }

    pub fn eventos_do_aluno(&self, turma: &str, usuario: &str) -> Result<Vec<Json>, String> {
        self.consulta(
            "SELECT exercicio, quando, tipo, erro, linha FROM evento WHERE turma = ?1 AND usuario = ?2 ORDER BY quando",
            &[&turma, &usuario],
            &["exercicio", "quando", "tipo", "erro", "linha"],
        )
    }

    /// As últimas entregas de cada aluno num exercício (para o similaridade).
    pub fn ultimas_entregas(
        &self,
        turma: &str,
        exercicio: &str,
        prova: Option<i64>,
    ) -> Result<Vec<Json>, String> {
        self.consulta(
            "SELECT e.usuario, p.nome, e.codigo, e.nota, e.maximo, e.quando
             FROM entrega e JOIN pessoa p ON p.turma = e.turma AND p.usuario = e.usuario
             WHERE e.turma = ?1 AND e.exercicio = ?2 AND (?3 IS NULL OR e.prova = ?3)
               AND e.id = (SELECT MAX(x.id) FROM entrega x WHERE x.turma = e.turma AND x.usuario = e.usuario AND x.exercicio = e.exercicio AND (?3 IS NULL OR x.prova = ?3))
             ORDER BY p.nome",
            &[&turma, &exercicio, &prova],
            &["usuario", "nome", "codigo", "nota", "maximo", "quando"],
        )
    }

    // ----- onde a turma trava -----------------------------------------------------------

    /// Os erros mais comuns do exercício: código, quantos alunos e quantas vezes.
    pub fn erros_comuns(
        &self,
        turma: &str,
        exercicio: &str,
        quantos: i64,
    ) -> Result<Vec<Json>, String> {
        self.consulta(
            "SELECT erro, COUNT(DISTINCT usuario) AS alunos, COUNT(*) AS vezes
             FROM evento WHERE turma = ?1 AND exercicio = ?2 AND erro IS NOT NULL
             GROUP BY erro ORDER BY alunos DESC, vezes DESC LIMIT ?3",
            &[&turma, &exercicio, &quantos],
            &["erro", "alunos", "vezes"],
        )
    }

    /// Por linha do código: quantos alunos pararam ali com erro.
    pub fn linhas_com_erro(&self, turma: &str, exercicio: &str) -> Result<Vec<Json>, String> {
        self.consulta(
            "SELECT linha, COUNT(DISTINCT usuario) AS alunos, COUNT(*) AS vezes
             FROM evento WHERE turma = ?1 AND exercicio = ?2 AND linha IS NOT NULL AND erro IS NOT NULL
             GROUP BY linha ORDER BY linha",
            &[&turma, &exercicio],
            &["linha", "alunos", "vezes"],
        )
    }

    /// Quem bateu num erro e ainda não tirou a nota máxima.
    pub fn travados(
        &self,
        turma: &str,
        exercicio: &str,
        codigo_erro: &str,
    ) -> Result<Vec<Json>, String> {
        self.consulta(
            "SELECT DISTINCT p.usuario, p.nome FROM evento v JOIN pessoa p ON p.turma = v.turma AND p.usuario = v.usuario
             WHERE v.turma = ?1 AND v.exercicio = ?2 AND v.erro = ?3
               AND NOT EXISTS (SELECT 1 FROM entrega e WHERE e.turma = v.turma AND e.usuario = v.usuario AND e.exercicio = v.exercicio AND e.nota >= e.maximo)
             ORDER BY p.nome",
            &[&turma, &exercicio, &codigo_erro],
            &["usuario", "nome"],
        )
    }

    /// Os detalhes da última entrega de cada aluno (para contar os testes que falham).
    pub fn detalhes_das_ultimas(&self, turma: &str, exercicio: &str) -> Result<Vec<Json>, String> {
        Ok(self
            .consulta(
                "SELECT e.detalhes FROM entrega e
                 WHERE e.turma = ?1 AND e.exercicio = ?2
                   AND e.id = (SELECT MAX(x.id) FROM entrega x WHERE x.turma = e.turma AND x.usuario = e.usuario AND x.exercicio = e.exercicio)",
                &[&turma, &exercicio],
                &["detalhes"],
            )?
            .into_iter()
            .filter_map(|j| j.obter("detalhes").and_then(|t| t.texto()).and_then(|t| Json::ler(t).ok()))
            .collect())
    }

    // ----- dicas ------------------------------------------------------------------------

    pub fn mandar_dica(
        &self,
        turma: &str,
        exercicio: &str,
        usuarios: &[String],
        texto: &str,
        autor: &str,
        agora: i64,
    ) -> Result<usize, String> {
        let c = self.c();
        let mut n = 0;
        for u in usuarios {
            n += c
                .execute(
                    "INSERT INTO dica (turma, exercicio, usuario, texto, autor, quando) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![turma, exercicio, u, texto, autor, agora],
                )
                .map_err(erro)?;
        }
        Ok(n)
    }

    /// As dicas não lidas do aluno nesse exercício; ficam marcadas como lidas.
    pub fn dicas_novas(
        &self,
        turma: &str,
        exercicio: &str,
        usuario: &str,
    ) -> Result<Vec<Json>, String> {
        let v = self.consulta(
            "SELECT id, texto, autor, quando FROM dica WHERE turma = ?1 AND exercicio = ?2 AND usuario = ?3 AND lida = 0 ORDER BY quando",
            &[&turma, &exercicio, &usuario],
            &["id", "texto", "autor", "quando"],
        )?;
        if !v.is_empty() {
            self.c()
                .execute(
                    "UPDATE dica SET lida = 1 WHERE turma = ?1 AND exercicio = ?2 AND usuario = ?3",
                    params![turma, exercicio, usuario],
                )
                .map_err(erro)?;
        }
        Ok(v)
    }

    pub fn dicas_enviadas(&self, turma: &str, exercicio: &str) -> Result<Vec<Json>, String> {
        self.consulta(
            "SELECT d.texto, d.quando, COUNT(*) AS alunos, SUM(d.lida) AS lidas
             FROM dica d WHERE d.turma = ?1 AND d.exercicio = ?2 GROUP BY d.texto, d.quando ORDER BY d.quando DESC",
            &[&turma, &exercicio],
            &["texto", "quando", "alunos", "lidas"],
        )
    }

    // ----- provas -----------------------------------------------------------------------

    pub fn criar_prova(&self, p: &Prova, agora: i64) -> Result<i64, String> {
        let c = self.c();
        let lista = Json::Lista(
            p.exercicios
                .iter()
                .map(|e| Json::from(e.as_str()))
                .collect(),
        )
        .escrever();
        c.execute(
            "INSERT INTO prova (turma, titulo, inicio, fim, exercicios, aleatoria, bloquear_colar, criada)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![p.turma, p.titulo, p.inicio, p.fim, lista, p.aleatoria, p.bloquear_colar, agora],
        )
        .map_err(erro)?;
        Ok(c.last_insert_rowid())
    }

    pub fn atualizar_prova(&self, p: &Prova) -> Result<(), String> {
        let lista = Json::Lista(
            p.exercicios
                .iter()
                .map(|e| Json::from(e.as_str()))
                .collect(),
        )
        .escrever();
        self.c()
            .execute(
                "UPDATE prova SET titulo = ?2, inicio = ?3, fim = ?4, exercicios = ?5, aleatoria = ?6, bloquear_colar = ?7 WHERE id = ?1",
                params![p.id, p.titulo, p.inicio, p.fim, lista, p.aleatoria, p.bloquear_colar],
            )
            .map_err(erro)?;
        Ok(())
    }

    fn prova_de(r: &rusqlite::Row) -> rusqlite::Result<Prova> {
        let lista: String = r.get(5)?;
        let exercicios = Json::ler(&lista)
            .ok()
            .and_then(|j| {
                j.lista().map(|v| {
                    v.iter()
                        .filter_map(|x| x.texto().map(str::to_string))
                        .collect()
                })
            })
            .unwrap_or_default();
        Ok(Prova {
            id: r.get(0)?,
            turma: r.get(1)?,
            titulo: r.get(2)?,
            inicio: r.get(3)?,
            fim: r.get(4)?,
            exercicios,
            aleatoria: r.get(6)?,
            bloquear_colar: r.get(7)?,
        })
    }

    pub fn prova(&self, id: i64) -> Result<Option<Prova>, String> {
        self.c()
            .query_row(
                "SELECT id, turma, titulo, inicio, fim, exercicios, aleatoria, bloquear_colar FROM prova WHERE id = ?1",
                [id],
                Banco::prova_de,
            )
            .optional()
            .map_err(erro)
    }

    pub fn provas(&self, turma: &str) -> Result<Vec<Prova>, String> {
        let c = self.c();
        let mut q = c
            .prepare("SELECT id, turma, titulo, inicio, fim, exercicios, aleatoria, bloquear_colar FROM prova WHERE turma = ?1 ORDER BY inicio DESC")
            .map_err(erro)?;
        let v = q
            .query_map([turma], Banco::prova_de)
            .map_err(erro)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(erro)?;
        Ok(v)
    }

    /// A ordem das questões do aluno: sorteada na primeira vez e guardada.
    pub fn comecar_prova(
        &self,
        prova: &Prova,
        usuario: &str,
        agora: i64,
        semente: u64,
    ) -> Result<Vec<String>, String> {
        let c = self.c();
        let existente: Option<String> = c
            .query_row(
                "SELECT ordem FROM prova_aluno WHERE prova = ?1 AND usuario = ?2",
                params![prova.id, usuario],
                |r| r.get(0),
            )
            .optional()
            .map_err(erro)?;
        if let Some(o) = existente {
            return Ok(Json::ler(&o)
                .ok()
                .and_then(|j| {
                    j.lista().map(|v| {
                        v.iter()
                            .filter_map(|x| x.texto().map(str::to_string))
                            .collect()
                    })
                })
                .unwrap_or_else(|| prova.exercicios.clone()));
        }
        let mut ordem = prova.exercicios.clone();
        if prova.aleatoria {
            embaralhar(&mut ordem, semente);
        }
        let texto = Json::Lista(ordem.iter().map(|e| Json::from(e.as_str())).collect()).escrever();
        c.execute(
            "INSERT INTO prova_aluno (prova, usuario, ordem, comecou) VALUES (?1, ?2, ?3, ?4)",
            params![prova.id, usuario, texto, agora],
        )
        .map_err(erro)?;
        Ok(ordem)
    }

    /// Conta uma colagem recusada ou uma saída da janela durante a prova.
    pub fn marcar_prova(&self, prova: i64, usuario: &str, coluna: &str) -> Result<(), String> {
        let sql = match coluna {
            "colagem" => {
                "UPDATE prova_aluno SET colagens = colagens + 1 WHERE prova = ?1 AND usuario = ?2"
            }
            "saida" => {
                "UPDATE prova_aluno SET saidas = saidas + 1 WHERE prova = ?1 AND usuario = ?2"
            }
            _ => return Err(format!("marca de prova desconhecida: {coluna}")),
        };
        self.c()
            .execute(sql, params![prova, usuario])
            .map_err(erro)?;
        Ok(())
    }

    pub fn terminar_prova(&self, prova: i64, usuario: &str, agora: i64) -> Result<(), String> {
        self.c()
            .execute(
                "UPDATE prova_aluno SET terminou = ?3 WHERE prova = ?1 AND usuario = ?2 AND terminou IS NULL",
                params![prova, usuario, agora],
            )
            .map_err(erro)?;
        Ok(())
    }

    pub fn terminou_prova(&self, prova: i64, usuario: &str) -> bool {
        self.c()
            .query_row(
                "SELECT terminou FROM prova_aluno WHERE prova = ?1 AND usuario = ?2",
                params![prova, usuario],
                |r| r.get::<_, Option<i64>>(0),
            )
            .ok()
            .flatten()
            .is_some()
    }

    /// Uma linha por aluno: começou, terminou, colagens, saídas.
    pub fn alunos_da_prova(&self, prova: i64) -> Result<Vec<Json>, String> {
        self.consulta(
            "SELECT a.usuario, p.nome, a.ordem, a.comecou, a.terminou, a.colagens, a.saidas
             FROM prova_aluno a JOIN prova v ON v.id = a.prova
             LEFT JOIN pessoa p ON p.turma = v.turma AND p.usuario = a.usuario
             WHERE a.prova = ?1 ORDER BY p.nome",
            &[&prova],
            &[
                "usuario", "nome", "ordem", "comecou", "terminou", "colagens", "saidas",
            ],
        )
    }

    /// A última nota do aluno em cada questão da prova: (exercício, nota, máximo).
    pub fn notas_da_prova(
        &self,
        prova: i64,
        usuario: &str,
    ) -> Result<Vec<(String, f64, f64)>, String> {
        let c = self.c();
        let mut q = c
            .prepare(
                "SELECT e.exercicio, e.nota, e.maximo FROM entrega e
                 WHERE e.prova = ?1 AND e.usuario = ?2
                   AND e.id = (SELECT MAX(x.id) FROM entrega x WHERE x.prova = e.prova AND x.usuario = e.usuario AND x.exercicio = e.exercicio)
                 GROUP BY e.exercicio",
            )
            .map_err(erro)?;
        let v = q
            .query_map(params![prova, usuario], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?))
            })
            .map_err(erro)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(erro)?;
        Ok(v)
    }

    // ----- chaves do app ----------------------------------------------------------------

    pub fn guardar_chave_app(
        &self,
        resumo: &str,
        turma: &str,
        usuario: &str,
        nome: &str,
        agora: i64,
    ) -> Result<(), String> {
        self.c()
            .execute(
                "INSERT INTO chave_app (resumo, turma, usuario, nome, criada) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![resumo, turma, usuario, nome, agora],
            )
            .map_err(erro)?;
        Ok(())
    }

    /// (turma, usuário, nome) da chave do app, pelo resumo.
    pub fn dono_da_chave(&self, resumo: &str) -> Option<(String, String, String)> {
        self.c()
            .query_row(
                "SELECT turma, usuario, nome FROM chave_app WHERE resumo = ?1",
                [resumo],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()
            .ok()
            .flatten()
    }
}

/// Fisher-Yates com um gerador xorshift (a semente vem do aluno e da prova,
/// então a ordem é a mesma se o banco for recriado).
pub fn embaralhar<T>(v: &mut [T], semente: u64) {
    let mut x = semente | 1;
    for i in (1..v.len()).rev() {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        let j = (x % (i as u64 + 1)) as usize;
        v.swap(i, j);
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn turma_entregas_erros_e_dicas() {
        let b = Banco::em_memoria().unwrap();
        b.registrar_pessoa(
            "t",
            "Moodle",
            "Algoritmos 1",
            "u1",
            "Ana",
            "aluno",
            Some("soma"),
            100,
        )
        .unwrap();
        b.registrar_pessoa(
            "t",
            "Moodle",
            "Algoritmos 1",
            "u2",
            "Bruno",
            "aluno",
            Some("soma"),
            110,
        )
        .unwrap();
        b.gravar_evento("t", "u1", "soma", 120, "executar", Some("E3007"), Some(4))
            .unwrap();
        b.gravar_evento("t", "u2", "soma", 130, "executar", Some("E3007"), Some(4))
            .unwrap();
        b.gravar_evento("t", "u2", "soma", 131, "executar", Some("E1002"), Some(2))
            .unwrap();
        let det = Json::objeto();
        b.gravar_entrega(&NovaEntrega {
            turma: "t",
            usuario: "u1",
            exercicio: "soma",
            quando: 160,
            codigo: "escreva(1);",
            nota: 10.0,
            maximo: 10.0,
            resumo: "ok",
            detalhes: &det,
            prova: None,
            atividade: None,
            nota_final: None,
        })
        .unwrap();
        let erros = b.erros_comuns("t", "soma", 5).unwrap();
        assert_eq!(erros[0].obter("erro").unwrap().texto(), Some("E3007"));
        assert_eq!(erros[0].obter("alunos").unwrap().inteiro(), Some(2));
        // Ana já tirou 10: só Bruno está travado no E3007
        let t = b.travados("t", "soma", "E3007").unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!(t[0].obter("nome").unwrap().texto(), Some("Bruno"));
        let cel = b.celulas("t").unwrap();
        let ana = cel
            .iter()
            .find(|c| c.obter("usuario").unwrap().texto() == Some("u1"))
            .unwrap();
        assert_eq!(ana.obter("ate_entregar").unwrap().inteiro(), Some(60));
        assert_eq!(ana.obter("tentativas").unwrap().inteiro(), Some(1));
        b.mandar_dica(
            "t",
            "soma",
            &["u2".into()],
            "Confira o tipo da variável",
            "Prof",
            200,
        )
        .unwrap();
        assert_eq!(b.dicas_novas("t", "soma", "u2").unwrap().len(), 1);
        assert!(b.dicas_novas("t", "soma", "u2").unwrap().is_empty());
    }

    #[test]
    fn prova_sorteia_uma_vez_por_aluno() {
        let b = Banco::em_memoria().unwrap();
        let mut p = Prova {
            id: 0,
            turma: "t".into(),
            titulo: "P1".into(),
            inicio: 0,
            fim: 100,
            exercicios: vec!["a".into(), "b".into(), "c".into(), "d".into()],
            aleatoria: true,
            bloquear_colar: true,
        };
        p.id = b.criar_prova(&p, 0).unwrap();
        let o1 = b.comecar_prova(&p, "u1", 1, 42).unwrap();
        let o2 = b.comecar_prova(&p, "u1", 2, 7).unwrap();
        assert_eq!(o1, o2);
        let mut ordenada = o1.clone();
        ordenada.sort();
        assert_eq!(ordenada, vec!["a", "b", "c", "d"]);
        b.marcar_prova(p.id, "u1", "colagem").unwrap();
        b.terminar_prova(p.id, "u1", 50).unwrap();
        assert!(b.terminou_prova(p.id, "u1"));
        let a = b.alunos_da_prova(p.id).unwrap();
        assert_eq!(a[0].obter("colagens").unwrap().inteiro(), Some(1));
    }

    #[test]
    fn banco_antigo_ganha_as_colunas_novas() {
        let arquivo =
            std::env::temp_dir().join(format!("gandr-migrar-{}.sqlite", std::process::id()));
        let _ = std::fs::remove_file(&arquivo);
        {
            let c = Connection::open(&arquivo).unwrap();
            c.execute_batch(
                "CREATE TABLE turma (id TEXT PRIMARY KEY, plataforma TEXT NOT NULL, titulo TEXT NOT NULL);
                 CREATE TABLE pessoa (turma TEXT NOT NULL, usuario TEXT NOT NULL, nome TEXT NOT NULL,
                     papel TEXT NOT NULL, visto INTEGER NOT NULL, PRIMARY KEY (turma, usuario));
                 CREATE TABLE entrega (id INTEGER PRIMARY KEY, turma TEXT NOT NULL, usuario TEXT NOT NULL,
                     exercicio TEXT NOT NULL, quando INTEGER NOT NULL, codigo TEXT NOT NULL, nota REAL NOT NULL,
                     maximo REAL NOT NULL, resumo TEXT NOT NULL, detalhes TEXT NOT NULL,
                     enviada INTEGER NOT NULL, prova INTEGER);
                 INSERT INTO turma VALUES ('t1', 'moodle', 'Turma antiga');
                 INSERT INTO entrega VALUES (1, 't1', 'u', 'soma', 1, '', 5, 10, '', '{}', 1, NULL);",
            )
            .unwrap();
        }
        let b = Banco::abrir(&arquivo).unwrap();
        assert_eq!(b.titulo_da_turma("t1").as_deref(), Some("Turma antiga"));
        let colunas: Vec<String> = b
            .c()
            .prepare("PRAGMA table_info(pessoa)")
            .unwrap()
            .query_map([], |r| r.get(1))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        assert!(colunas.contains(&"matricula".to_string()));
        let c = b.c();
        assert!(tem_coluna(&c, "entrega", "nota_final").unwrap());
        assert!(!tem_coluna(&c, "entrega", "enviada").unwrap());
        drop(c);
        assert_eq!(b.entregas_do_aluno("t1", "u").unwrap().len(), 1);
        drop(b);
        // abrir de novo não tenta criar as colunas outra vez
        Banco::abrir(&arquivo).unwrap();
        let _ = std::fs::remove_file(&arquivo);
    }
}
