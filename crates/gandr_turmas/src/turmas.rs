//! As turmas da plataforma do Gandr: o professor cria a turma, os alunos
//! entram pelo código de 6 letras, pelo link do código ou por um convite da
//! lista de alunos, e outro professor entra por um convite de professor.
//!
//! As turmas ficam na tabela `turma` (com `plataforma = 'gandr'`; as antigas,
//! de antes das contas, ficam só para consulta), e quem está nelas na tabela
//! `pessoa`, com o usuário `conta:<id>`. O painel do professor, as entregas e
//! as provas leem as mesmas tabelas.
//!
//! O código de entrada fica guardado como está, porque o professor precisa
//! vê-lo para passar à turma; o servidor limita as tentativas de código
//! errado por endereço de rede.

use crate::banco::{erro, Banco};
use crate::contas::{conta_da_linha, Conta};
use crate::json::Json;
use rusqlite::{params, OptionalExtension, Transaction};

/// O código de entrada vale 14 dias se o professor não escolher outro prazo.
pub const DIAS_DO_CODIGO: i64 = 14;
/// O prazo mais longo que o professor pode dar ao código.
pub const DIAS_DO_CODIGO_MAXIMO: i64 = 180;
/// Um convite da lista de alunos vale 30 dias.
pub const VALIDADE_CONVITE_DA_LISTA: i64 = 30 * 86_400;
/// Linhas que uma importação aceita de uma vez.
pub const LINHAS_DA_LISTA: usize = 500;
/// As letras do código: sem I nem O, que se confundem com 1 e 0.
pub const LETRAS: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ";
/// Letras do código.
pub const TAMANHO_DO_CODIGO: usize = 6;

/// O usuário de uma conta nas tabelas `pessoa`, `entrega` e companhia.
pub fn usuario_da_conta(id: i64) -> String {
    format!("conta:{id}")
}

/// O código como o aluno digitou, em maiúsculas e sem espaço nem traço.
pub fn normalizar_codigo(t: &str) -> String {
    t.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_uppercase())
        .take(16)
        .collect()
}

/// Um código novo de 6 letras, sorteado sem viés.
pub fn novo_codigo() -> Result<String, String> {
    let limite = 256 - (256 % LETRAS.len());
    let mut codigo = String::new();
    while codigo.len() < TAMANHO_DO_CODIGO {
        for b in crate::aleatorio::bytes(16)? {
            if (b as usize) < limite && codigo.len() < TAMANHO_DO_CODIGO {
                codigo.push(LETRAS[b as usize % LETRAS.len()] as char);
            }
        }
    }
    Ok(codigo)
}

/// Um texto curto opcional (disciplina, período, matrícula): sem espaços nas
/// pontas, vazio vira nada.
pub fn texto_opcional(t: &str, max: usize, nome: &str) -> Result<Option<String>, String> {
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    if t.is_empty() {
        Ok(None)
    } else if t.chars().count() > max {
        Err(format!("{nome} passa de {max} caracteres"))
    } else {
        Ok(Some(t))
    }
}

/// O título da turma, de 2 a 120 caracteres.
pub fn validar_titulo(t: &str) -> Result<String, String> {
    match texto_opcional(t, 120, "o nome da turma")? {
        Some(t) if t.chars().count() >= 2 => Ok(t),
        _ => Err("dê um nome à turma".into()),
    }
}

/// Uma turma da plataforma.
#[derive(Debug, Clone, PartialEq)]
pub struct Turma {
    pub id: String,
    pub titulo: String,
    pub disciplina: Option<String>,
    pub periodo: Option<String>,
    pub criada: i64,
    pub arquivada: Option<i64>,
}

fn opcional(v: &Option<String>) -> Json {
    v.as_deref().map(Json::from).unwrap_or(Json::Nulo)
}

impl Turma {
    pub fn json(&self) -> Json {
        Json::objeto()
            .com("id", self.id.as_str())
            .com("titulo", self.titulo.as_str())
            .com("disciplina", opcional(&self.disciplina))
            .com("periodo", opcional(&self.periodo))
            .com("criada", self.criada)
            .com(
                "arquivada",
                self.arquivada.map(Json::from).unwrap_or(Json::Nulo),
            )
    }
}

/// Uma pessoa da turma.
#[derive(Debug, Clone, PartialEq)]
pub struct Membro {
    pub conta: Conta,
    /// `professor` ou `aluno`, na turma.
    pub papel: String,
    pub matricula: Option<String>,
    pub visto: i64,
}

impl Membro {
    pub fn json(&self) -> Json {
        Json::objeto()
            .com("conta", self.conta.id)
            .com("nome", self.conta.nome.as_str())
            .com("email", self.conta.email.as_str())
            .com("papel", self.papel.as_str())
            .com("matricula", opcional(&self.matricula))
            .com("visto", self.visto)
    }
}

/// O código de entrada da turma.
#[derive(Debug, Clone, PartialEq)]
pub struct Codigo {
    pub codigo: String,
    pub expira: i64,
    pub ativo: bool,
}

/// O que aconteceu com uma linha da lista de alunos.
#[derive(Debug, Clone, PartialEq)]
pub enum Importado {
    /// Convite novo, com o código do link.
    Convite(String),
    /// A pessoa já tinha conta de aluno e entrou direto na turma.
    Entrou,
    /// A pessoa já estava na turma (a matrícula foi atualizada).
    JaEstava,
}

/// Põe a conta na turma (dentro de uma transação). Quem já é professor da
/// turma continua professor.
pub(crate) fn por_na_turma(
    t: &Transaction,
    turma: &str,
    conta: i64,
    nome: &str,
    papel: &str,
    matricula: Option<&str>,
    agora: i64,
) -> Result<bool, String> {
    let usuario = usuario_da_conta(conta);
    // quem ainda não tem instituição passa à da turma
    t.execute(
        "UPDATE conta SET instituicao = (SELECT instituicao FROM turma WHERE id = ?2)
         WHERE id = ?1 AND instituicao IS NULL",
        params![conta, turma],
    )
    .map_err(erro)?;
    let antes: Option<String> = t
        .query_row(
            "SELECT papel FROM pessoa WHERE turma = ?1 AND usuario = ?2",
            params![turma, usuario],
            |r| r.get(0),
        )
        .optional()
        .map_err(erro)?;
    match antes {
        None => {
            t.execute(
                "INSERT INTO pessoa (turma, usuario, nome, papel, visto, matricula)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![turma, usuario, nome, papel, agora, matricula],
            )
            .map_err(erro)?;
            Ok(true)
        }
        Some(p) => {
            let papel = if p == "professor" { "professor" } else { papel };
            t.execute(
                "UPDATE pessoa SET nome = ?3, papel = ?4, matricula = COALESCE(?5, matricula)
                 WHERE turma = ?1 AND usuario = ?2",
                params![turma, usuario, nome, papel, matricula],
            )
            .map_err(erro)?;
            Ok(false)
        }
    }
}

const TURMA: &str =
    "SELECT id, titulo, disciplina, periodo, COALESCE(criada, 0), arquivada FROM turma";

fn turma_da_linha(r: &rusqlite::Row) -> rusqlite::Result<Turma> {
    Ok(Turma {
        id: r.get(0)?,
        titulo: r.get(1)?,
        disciplina: r.get(2)?,
        periodo: r.get(3)?,
        criada: r.get(4)?,
        arquivada: r.get(5)?,
    })
}

impl Banco {
    /// Cria a turma, com quem criou como professor e um código de entrada.
    pub fn criar_turma(
        &self,
        titulo: &str,
        disciplina: Option<&str>,
        periodo: Option<&str>,
        professor: &Conta,
        agora: i64,
    ) -> Result<Turma, String> {
        let id = format!("g{}", crate::aleatorio::identificador(9)?);
        {
            let mut c = self.c();
            let t = c.transaction().map_err(erro)?;
            t.execute(
                "INSERT INTO turma (id, plataforma, titulo, disciplina, periodo, criada, instituicao)
                 VALUES (?1, 'gandr', ?2, ?3, ?4, ?5, (SELECT instituicao FROM conta WHERE id = ?6))",
                params![id, titulo, disciplina, periodo, agora, professor.id],
            )
            .map_err(erro)?;
            por_na_turma(
                &t,
                &id,
                professor.id,
                &professor.nome,
                "professor",
                None,
                agora,
            )?;
            t.commit().map_err(erro)?;
        }
        self.trocar_codigo(&id, professor.id, agora, agora + DIAS_DO_CODIGO * 86_400)?;
        self.turma_gandr(&id).ok_or_else(|| "a turma sumiu".into())
    }

    /// Uma turma da plataforma do Gandr (não as antigas, só de consulta).
    pub fn turma_gandr(&self, id: &str) -> Option<Turma> {
        self.c()
            .query_row(
                &format!("{TURMA} WHERE id = ?1 AND plataforma = 'gandr'"),
                [id],
                turma_da_linha,
            )
            .optional()
            .ok()
            .flatten()
    }

    pub fn editar_turma(
        &self,
        id: &str,
        titulo: &str,
        disciplina: Option<&str>,
        periodo: Option<&str>,
    ) -> Result<(), String> {
        self.c()
            .execute(
                "UPDATE turma SET titulo = ?2, disciplina = ?3, periodo = ?4
                 WHERE id = ?1 AND plataforma = 'gandr'",
                params![id, titulo, disciplina, periodo],
            )
            .map(|_| ())
            .map_err(erro)
    }

    /// Arquiva (com a hora) ou desarquiva a turma. Turma arquivada não aceita
    /// gente nova, mas guarda tudo.
    pub fn arquivar_turma(&self, id: &str, quando: Option<i64>) -> Result<(), String> {
        self.c()
            .execute(
                "UPDATE turma SET arquivada = ?2 WHERE id = ?1 AND plataforma = 'gandr'",
                params![id, quando],
            )
            .map(|_| ())
            .map_err(erro)
    }

    /// O papel da conta na turma, se ela estiver nela.
    pub fn papel_na_turma(&self, turma: &str, conta: i64) -> Option<String> {
        self.c()
            .query_row(
                "SELECT papel FROM pessoa WHERE turma = ?1 AND usuario = ?2",
                params![turma, usuario_da_conta(conta)],
                |r| r.get(0),
            )
            .optional()
            .ok()
            .flatten()
    }

    /// As turmas do Gandr em que a conta está, as abertas primeiro.
    pub fn turmas_da_conta(&self, conta: i64) -> Vec<Json> {
        let c = self.c();
        let Ok(mut q) = c.prepare(
            "SELECT t.id, t.titulo, t.disciplina, t.periodo, COALESCE(t.criada, 0), t.arquivada, p.papel,
                    (SELECT COUNT(*) FROM pessoa a WHERE a.turma = t.id AND a.papel = 'aluno')
             FROM pessoa p JOIN turma t ON t.id = p.turma
             WHERE p.usuario = ?1 AND t.plataforma = 'gandr'
             ORDER BY t.arquivada IS NOT NULL, COALESCE(t.periodo, '') DESC, t.titulo",
        ) else {
            return Vec::new();
        };
        let lista: Vec<Json> = q
            .query_map([usuario_da_conta(conta)], |r| {
                let mut j = turma_da_linha(r)?.json();
                j.inserir("papel", r.get::<_, String>(6)?);
                j.inserir("alunos", r.get::<_, i64>(7)?);
                Ok(j)
            })
            .map(|l| l.filter_map(Result::ok).collect())
            .unwrap_or_default();
        drop(q);
        drop(c);
        // a capa, a logo e a cor de cada turma, para os cartões
        lista
            .into_iter()
            .map(|mut j| {
                let id = j
                    .obter("id")
                    .and_then(|x| x.texto())
                    .unwrap_or_default()
                    .to_string();
                j.inserir("aparencia", self.aparencia(&id));
                j
            })
            .collect()
    }

    /// Quem está na turma: professores primeiro, depois os alunos por nome.
    pub fn membros(&self, turma: &str) -> Vec<Membro> {
        let c = self.c();
        let Ok(mut q) = c.prepare(
            "SELECT c.id, c.nome, c.email, c.papel, p.papel, p.matricula, p.visto
             FROM pessoa p JOIN conta c ON p.usuario = 'conta:' || c.id
             WHERE p.turma = ?1
             ORDER BY p.papel = 'aluno', c.nome COLLATE NOCASE",
        ) else {
            return Vec::new();
        };
        q.query_map([turma], |r| {
            Ok(Membro {
                conta: conta_da_linha(r)?,
                papel: r.get(4)?,
                matricula: r.get(5)?,
                visto: r.get(6)?,
            })
        })
        .map(|l| l.filter_map(Result::ok).collect())
        .unwrap_or_default()
    }

    /// Põe a conta na turma; `true` se ela não estava.
    pub fn entrar_na_turma(
        &self,
        turma: &str,
        conta: &Conta,
        papel: &str,
        matricula: Option<&str>,
        agora: i64,
    ) -> Result<bool, String> {
        let mut c = self.c();
        let t = c.transaction().map_err(erro)?;
        let novo = por_na_turma(&t, turma, conta.id, &conta.nome, papel, matricula, agora)?;
        t.commit().map_err(erro)?;
        Ok(novo)
    }

    /// Tira o aluno da turma. As entregas dele ficam guardadas.
    pub fn remover_aluno(&self, turma: &str, conta: i64) -> Result<bool, String> {
        self.c()
            .execute(
                "DELETE FROM pessoa WHERE turma = ?1 AND usuario = ?2 AND papel = 'aluno'",
                params![turma, usuario_da_conta(conta)],
            )
            .map(|n| n > 0)
            .map_err(erro)
    }

    pub fn definir_matricula(
        &self,
        turma: &str,
        conta: i64,
        matricula: Option<&str>,
    ) -> Result<bool, String> {
        self.c()
            .execute(
                "UPDATE pessoa SET matricula = ?3 WHERE turma = ?1 AND usuario = ?2",
                params![turma, usuario_da_conta(conta), matricula],
            )
            .map(|n| n > 0)
            .map_err(erro)
    }

    /// Anota a última vez que a pessoa abriu a turma.
    pub fn marcar_visto(&self, turma: &str, conta: i64, agora: i64) {
        let _ = self.c().execute(
            "UPDATE pessoa SET visto = ?3 WHERE turma = ?1 AND usuario = ?2",
            params![turma, usuario_da_conta(conta), agora],
        );
    }

    // ----- código de entrada -------------------------------------------------------------

    /// Sorteia um código novo para a turma; o anterior deixa de valer.
    pub fn trocar_codigo(
        &self,
        turma: &str,
        criado_por: i64,
        agora: i64,
        expira: i64,
    ) -> Result<String, String> {
        for _ in 0..20 {
            let codigo = novo_codigo()?;
            let r = self.c().execute(
                "INSERT INTO codigo_turma (turma, codigo, criado_por, criado, expira, ativo)
                 VALUES (?1, ?2, ?3, ?4, ?5, 1)
                 ON CONFLICT(turma) DO UPDATE SET codigo = excluded.codigo,
                     criado_por = excluded.criado_por, criado = excluded.criado,
                     expira = excluded.expira, ativo = 1",
                params![turma, codigo, criado_por, agora, expira],
            );
            match r {
                Ok(_) => return Ok(codigo),
                // outro turma já usa este código: sorteia de novo
                Err(rusqlite::Error::SqliteFailure(e, _))
                    if e.code == rusqlite::ErrorCode::ConstraintViolation => {}
                Err(e) => return Err(erro(e)),
            }
        }
        Err("não consegui sortear um código livre; tente de novo".into())
    }

    pub fn codigo_da_turma(&self, turma: &str) -> Option<Codigo> {
        self.c()
            .query_row(
                "SELECT codigo, expira, ativo FROM codigo_turma WHERE turma = ?1",
                [turma],
                |r| {
                    Ok(Codigo {
                        codigo: r.get(0)?,
                        expira: r.get(1)?,
                        ativo: r.get::<_, i64>(2)? != 0,
                    })
                },
            )
            .optional()
            .ok()
            .flatten()
    }

    pub fn ligar_codigo(&self, turma: &str, ativo: bool) -> Result<bool, String> {
        self.c()
            .execute(
                "UPDATE codigo_turma SET ativo = ?2 WHERE turma = ?1",
                params![turma, ativo as i64],
            )
            .map(|n| n > 0)
            .map_err(erro)
    }

    /// A turma de um código que vale agora: ligado, no prazo e com a turma
    /// aberta.
    pub fn turma_do_codigo(&self, codigo: &str, agora: i64) -> Option<(Turma, String)> {
        self.c()
            .query_row(
                "SELECT t.id, t.titulo, t.disciplina, t.periodo, COALESCE(t.criada, 0), t.arquivada, c.nome
                 FROM codigo_turma k JOIN turma t ON t.id = k.turma
                 JOIN conta c ON c.id = k.criado_por
                 WHERE k.codigo = ?1 AND k.ativo = 1 AND k.expira > ?2
                   AND t.arquivada IS NULL AND t.plataforma = 'gandr'",
                params![codigo, agora],
                |r| Ok((turma_da_linha(r)?, r.get(6)?)),
            )
            .optional()
            .ok()
            .flatten()
    }

    // ----- convites da turma ---------------------------------------------------------------

    /// Um convite para a turma: de professor (sem e-mail) ou da lista de
    /// alunos (com nome, e-mail e matrícula). Um convite aberto anterior para o
    /// mesmo e-mail na mesma turma deixa de valer.
    #[allow(clippy::too_many_arguments)]
    pub fn criar_convite_de_turma(
        &self,
        resumo: &str,
        turma: &str,
        papel: &str,
        criado_por: i64,
        email: Option<&str>,
        nome: Option<&str>,
        matricula: Option<&str>,
        agora: i64,
        expira: i64,
    ) -> Result<(), String> {
        let c = self.c();
        if let Some(e) = email {
            c.execute(
                "UPDATE convite SET expira = ?3 WHERE turma = ?1 AND email = ?2 AND usado IS NULL",
                params![turma, e, agora],
            )
            .map_err(erro)?;
        }
        c.execute(
            "INSERT INTO convite (resumo, papel, criado_por, criado, expira, turma, email, nome, matricula)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![resumo, papel, criado_por, agora, expira, turma, email, nome, matricula],
        )
        .map(|_| ())
        .map_err(erro)
    }

    /// Os convites da turma ainda abertos.
    pub fn convites_da_turma(&self, turma: &str, agora: i64) -> Vec<Json> {
        let c = self.c();
        let Ok(mut q) = c.prepare(
            "SELECT papel, email, nome, matricula, criado, expira FROM convite
             WHERE turma = ?1 AND usado IS NULL AND expira > ?2
             ORDER BY papel, nome COLLATE NOCASE, criado DESC",
        ) else {
            return Vec::new();
        };
        q.query_map(params![turma, agora], |r| {
            let texto = |i: usize| -> rusqlite::Result<Json> {
                Ok(r.get::<_, Option<String>>(i)?
                    .map(Json::from)
                    .unwrap_or(Json::Nulo))
            };
            Ok(Json::objeto()
                .com("papel", r.get::<_, String>(0)?)
                .com("email", texto(1)?)
                .com("nome", texto(2)?)
                .com("matricula", texto(3)?)
                .com("criado", r.get::<_, i64>(4)?)
                .com("expira", r.get::<_, i64>(5)?))
        })
        .map(|l| l.filter_map(Result::ok).collect())
        .unwrap_or_default()
    }

    /// Usa um convite de turma com uma conta que já existe (a pessoa abriu o
    /// link já tendo entrado). Devolve a turma.
    pub fn usar_convite(&self, resumo: &str, conta: &Conta, agora: i64) -> Result<String, String> {
        let convite = self
            .convite(resumo, agora)
            .ok_or("o convite expirou ou já foi usado; peça outro a quem convidou")?;
        let turma = convite
            .turma
            .clone()
            .ok_or("este convite cria uma conta nova; saia da sua conta para usá-lo")?;
        if let Some(e) = &convite.email {
            if *e != conta.email {
                return Err(format!(
                    "este convite é para o e-mail {e}, e você entrou com {}",
                    conta.email
                ));
            }
        }
        if conta.professor() && !self.professor_pode_entrar(conta.id, &turma) {
            return Err("esta turma é de outra instituição".into());
        }
        if convite.papel != conta.papel {
            return Err(if conta.professor() {
                "este convite é para aluno, e a sua conta é de professor".to_string()
            } else {
                "este convite é para professor, e a sua conta é de aluno".to_string()
            });
        }
        let mut c = self.c();
        let t = c.transaction().map_err(erro)?;
        let gasto = t
            .execute(
                "UPDATE convite SET usado = ?2 WHERE resumo = ?1 AND usado IS NULL",
                params![resumo, conta.id],
            )
            .map_err(erro)?;
        if gasto != 1 {
            return Err("o convite expirou ou já foi usado; peça outro a quem convidou".into());
        }
        por_na_turma(
            &t,
            &turma,
            conta.id,
            &conta.nome,
            &convite.papel,
            convite.matricula.as_deref(),
            agora,
        )?;
        t.commit().map_err(erro)?;
        Ok(turma)
    }

    // ----- chaves do app ----------------------------------------------------------------

    /// As chaves do app que a conta gerou para a turma (o id é o começo do
    /// resumo, que não abre nada).
    pub fn chaves_da_turma(&self, turma: &str, conta: i64) -> Vec<Json> {
        let c = self.c();
        let Ok(mut q) = c.prepare(
            "SELECT substr(resumo, 1, 12), criada FROM chave_app
             WHERE turma = ?1 AND usuario = ?2 ORDER BY criada DESC",
        ) else {
            return Vec::new();
        };
        q.query_map(params![turma, usuario_da_conta(conta)], |r| {
            Ok(Json::objeto()
                .com("id", r.get::<_, String>(0)?)
                .com("criada", r.get::<_, i64>(1)?))
        })
        .map(|l| l.filter_map(Result::ok).collect())
        .unwrap_or_default()
    }

    pub fn apagar_chave(&self, turma: &str, conta: i64, id: &str) -> Result<bool, String> {
        if id.len() != 12 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Ok(false);
        }
        self.c()
            .execute(
                "DELETE FROM chave_app WHERE turma = ?1 AND usuario = ?2 AND substr(resumo, 1, 12) = ?3",
                params![turma, usuario_da_conta(conta), id],
            )
            .map(|n| n > 0)
            .map_err(erro)
    }

    /// A chave do app de uma conta do Gandr só vale enquanto a conta for
    /// professora da turma e a turma estiver aberta.
    pub fn chave_vale(&self, turma: &str, usuario: &str) -> bool {
        if !usuario.starts_with("conta:") {
            return true;
        }
        self.c()
            .query_row(
                "SELECT 1 FROM pessoa p JOIN turma t ON t.id = p.turma
                 WHERE p.turma = ?1 AND p.usuario = ?2 AND p.papel = 'professor' AND t.arquivada IS NULL",
                params![turma, usuario],
                |_| Ok(()),
            )
            .optional()
            .ok()
            .flatten()
            .is_some()
    }
}

// ----- lista de alunos em CSV ------------------------------------------------------------

/// Uma linha da lista de alunos.
#[derive(Debug, Clone, PartialEq)]
pub struct LinhaDaLista {
    /// O número da linha no arquivo (começa em 1).
    pub linha: usize,
    pub nome: String,
    pub email: String,
    pub matricula: Option<String>,
}

/// Separa uma linha de CSV com vírgula ou ponto e vírgula, com aspas.
fn campos(linha: &str, sep: char) -> Vec<String> {
    let mut v = Vec::new();
    let mut atual = String::new();
    let mut aspas = false;
    let mut it = linha.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '"' if aspas && it.peek() == Some(&'"') => {
                atual.push('"');
                it.next();
            }
            '"' => aspas = !aspas,
            c if c == sep && !aspas => v.push(std::mem::take(&mut atual)),
            c => atual.push(c),
        }
    }
    v.push(atual);
    v.into_iter().map(|c| c.trim().to_string()).collect()
}

/// Lê a lista de alunos (nome, e-mail e matrícula opcional, uma pessoa por
/// linha). Aceita vírgula ou ponto e vírgula, aspas e uma linha de cabeçalho.
/// Devolve as linhas boas e os erros, com o número da linha.
pub fn ler_lista(texto: &str) -> (Vec<LinhaDaLista>, Vec<(usize, String)>) {
    let texto = texto.trim_start_matches('\u{feff}');
    let sep = texto
        .lines()
        .find(|l| !l.trim().is_empty())
        .map(|l| {
            if l.matches(';').count() > l.matches(',').count() {
                ';'
            } else {
                ','
            }
        })
        .unwrap_or(',');
    let mut boas = Vec::new();
    let mut erros = Vec::new();
    let mut vistos = std::collections::HashSet::new();
    let mut primeira = true;
    for (i, linha) in texto.lines().enumerate() {
        let n = i + 1;
        if linha.trim().is_empty() {
            continue;
        }
        let c = campos(linha, sep);
        if primeira {
            primeira = false;
            let cabecalho = c.iter().any(|x| {
                let x = x.to_lowercase();
                x == "email" || x == "e-mail" || x == "nome"
            });
            if cabecalho {
                continue;
            }
        }
        if boas.len() + erros.len() >= LINHAS_DA_LISTA {
            erros.push((
                n,
                format!("a lista passa de {LINHAS_DA_LISTA} pessoas; mande o resto depois"),
            ));
            break;
        }
        let nome = c.first().cloned().unwrap_or_default();
        let email = c.get(1).cloned().unwrap_or_default();
        let matricula = c.get(2).cloned().unwrap_or_default();
        let r = (|| {
            let nome = crate::contas::validar_nome(&nome)?;
            let email = crate::contas::normalizar_email(&email)
                .map_err(|_| format!("e-mail inválido: {email}"))?;
            let matricula = texto_opcional(&matricula, 40, "a matrícula")?;
            if !vistos.insert(email.clone()) {
                return Err(format!("{email} aparece mais de uma vez"));
            }
            Ok(LinhaDaLista {
                linha: n,
                nome,
                email,
                matricula,
            })
        })();
        match r {
            Ok(l) => boas.push(l),
            Err(e) => erros.push((n, e)),
        }
    }
    (boas, erros)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn professor(b: &Banco, email: &str) -> Conta {
        let id = b
            .criar_conta("Ana Souza", email, "professor", None, 0)
            .unwrap();
        b.conta(id).unwrap()
    }

    #[test]
    fn codigo_de_seis_letras_sem_i_nem_o() {
        for _ in 0..200 {
            let c = novo_codigo().unwrap();
            assert_eq!(c.len(), 6);
            assert!(c.bytes().all(|b| LETRAS.contains(&b)), "{c}");
        }
        assert_eq!(normalizar_codigo(" kq7-x2 m "), "KQ7X2M");
    }

    #[test]
    fn turma_codigo_e_arquivo() {
        let b = Banco::em_memoria().unwrap();
        let ana = professor(&b, "ana@escola.br");
        let t = b
            .criar_turma(
                "Algoritmos 1",
                Some("Algoritmos"),
                Some("2027.1"),
                &ana,
                100,
            )
            .unwrap();
        assert!(t.id.starts_with('g'));
        assert_eq!(
            b.papel_na_turma(&t.id, ana.id).as_deref(),
            Some("professor")
        );
        let k = b.codigo_da_turma(&t.id).unwrap();
        assert!(k.ativo);
        assert_eq!(k.expira, 100 + DIAS_DO_CODIGO * 86_400);
        assert_eq!(b.turma_do_codigo(&k.codigo, 200).unwrap().0.id, t.id);
        // desligado, vencido ou arquivado não vale
        b.ligar_codigo(&t.id, false).unwrap();
        assert!(b.turma_do_codigo(&k.codigo, 200).is_none());
        b.ligar_codigo(&t.id, true).unwrap();
        assert!(b.turma_do_codigo(&k.codigo, k.expira).is_none());
        b.arquivar_turma(&t.id, Some(300)).unwrap();
        assert!(b.turma_do_codigo(&k.codigo, 200).is_none());
        b.arquivar_turma(&t.id, None).unwrap();
        // trocar o código apaga o anterior
        let novo = b.trocar_codigo(&t.id, ana.id, 400, 10_000).unwrap();
        assert!(b.turma_do_codigo(&k.codigo, 500).is_none() || novo == k.codigo);
        assert_eq!(b.turma_do_codigo(&novo, 500).unwrap().0.id, t.id);
        let lista = b.turmas_da_conta(ana.id);
        assert_eq!(lista.len(), 1);
        assert_eq!(
            lista[0].obter("papel").and_then(Json::texto),
            Some("professor")
        );
    }

    #[test]
    fn aluno_entra_sai_e_professor_nao_vira_aluno() {
        let b = Banco::em_memoria().unwrap();
        let ana = professor(&b, "ana@escola.br");
        let t = b.criar_turma("POO", None, None, &ana, 0).unwrap();
        let id = b
            .criar_conta("Bruno Lima", "bruno@aluno.br", "aluno", None, 0)
            .unwrap();
        let bruno = b.conta(id).unwrap();
        assert!(b
            .entrar_na_turma(&t.id, &bruno, "aluno", Some("2027001"), 5)
            .unwrap());
        assert!(!b.entrar_na_turma(&t.id, &bruno, "aluno", None, 6).unwrap());
        let m = b.membros(&t.id);
        assert_eq!(m.len(), 2);
        assert_eq!(m[0].papel, "professor");
        assert_eq!(m[1].matricula.as_deref(), Some("2027001"));
        // o professor da turma continua professor
        assert!(!b.entrar_na_turma(&t.id, &ana, "aluno", None, 7).unwrap());
        assert_eq!(
            b.papel_na_turma(&t.id, ana.id).as_deref(),
            Some("professor")
        );
        assert!(!b.remover_aluno(&t.id, ana.id).unwrap());
        assert!(b.remover_aluno(&t.id, bruno.id).unwrap());
        assert_eq!(b.membros(&t.id).len(), 1);
    }

    #[test]
    fn chave_so_vale_para_professor_da_turma_aberta() {
        let b = Banco::em_memoria().unwrap();
        let ana = professor(&b, "ana@escola.br");
        let t = b.criar_turma("POO", None, None, &ana, 0).unwrap();
        let u = usuario_da_conta(ana.id);
        b.guardar_chave_app("ab12cd34ef56ff", &t.id, &u, "Ana Souza", 1)
            .unwrap();
        assert!(b.chave_vale(&t.id, &u));
        assert_eq!(b.chaves_da_turma(&t.id, ana.id).len(), 1);
        b.arquivar_turma(&t.id, Some(2)).unwrap();
        assert!(!b.chave_vale(&t.id, &u));
        assert!(b.chave_vale(&t.id, "chave-errada-123"));
        assert!(b.apagar_chave(&t.id, ana.id, "ab12cd34ef56").unwrap());
        assert!(b.chaves_da_turma(&t.id, ana.id).is_empty());
    }

    #[test]
    fn lista_com_cabecalho_aspas_e_erros() {
        let (boas, erros) = ler_lista(
            "\u{feff}Nome;E-mail;Matrícula\n\
             \"Souza, Carla\";Carla@Aluno.br;2027001\n\
             Davi Rocha;davi@aluno.br;\n\
             \n\
             Eva;eva-sem-arroba;3\n\
             Fábio Neves;carla@aluno.br;4\n",
        );
        assert_eq!(boas.len(), 2);
        assert_eq!(boas[0].nome, "Souza, Carla");
        assert_eq!(boas[0].email, "carla@aluno.br");
        assert_eq!(boas[0].matricula.as_deref(), Some("2027001"));
        assert_eq!(boas[1].matricula, None);
        assert_eq!(boas[1].linha, 3);
        assert_eq!(erros.len(), 2);
        assert_eq!(erros[0].0, 5);
        assert!(erros[1].1.contains("mais de uma vez"));
        let (boas, _) = ler_lista("Gil Prado,gil@aluno.br\n");
        assert_eq!(boas[0].email, "gil@aluno.br");
    }
}
