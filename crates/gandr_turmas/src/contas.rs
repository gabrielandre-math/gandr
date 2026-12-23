//! As contas da plataforma de turmas: professores e alunos entram com e-mail
//! e senha, sem outra plataforma no meio.
//!
//! - a senha fica cifrada com Argon2id (os parâmetros recomendados do crate
//!   `argon2`: 19 MiB de memória, 2 passadas), no formato PHC, com sal próprio;
//! - sessões, convites e links de senha são segredos aleatórios de 32 bytes:
//!   o banco guarda só o resumo SHA-256 de cada um, então quem copiar o
//!   arquivo do banco não entra com eles;
//! - a sessão vale 30 dias sem uso; sair, trocar a senha ou usar um link de
//!   senha nova fecha as sessões abertas.

use crate::banco::Banco;
use crate::json::Json;
use argon2::password_hash::rand_core::OsRng;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use rusqlite::{params, OptionalExtension};
use std::sync::OnceLock;

/// Uma sessão sem uso por 30 dias acaba.
pub const VALIDADE_SESSAO: i64 = 30 * 86_400;
/// Um convite de professor vale 7 dias.
pub const VALIDADE_CONVITE: i64 = 7 * 86_400;
/// O link de senha nova vale 1 hora.
pub const VALIDADE_REDEFINICAO: i64 = 3_600;
/// O link de primeiro acesso (conta criada pelo terminal) vale 24 horas.
pub const VALIDADE_PRIMEIRO_ACESSO: i64 = 86_400;
/// Tamanho mínimo e máximo da senha, em caracteres.
pub const SENHA_MINIMA: usize = 8;
pub const SENHA_MAXIMA: usize = 256;

/// Uma conta (sem a senha).
#[derive(Debug, Clone, PartialEq)]
pub struct Conta {
    pub id: i64,
    pub nome: String,
    pub email: String,
    /// `professor` ou `aluno`.
    pub papel: String,
}

impl Conta {
    pub fn professor(&self) -> bool {
        self.papel == "professor"
    }

    pub fn json(&self) -> Json {
        Json::objeto()
            .com("id", self.id)
            .com("nome", self.nome.as_str())
            .com("email", self.email.as_str())
            .com("papel", self.papel.as_str())
    }
}

/// O e-mail em minúsculas, sem espaços nas pontas, se tiver cara de e-mail.
pub fn normalizar_email(email: &str) -> Result<String, String> {
    let e = email.trim().to_lowercase();
    let valido = e.len() <= 254
        && !e.chars().any(char::is_whitespace)
        && e.split('@').count() == 2
        && e.split_once('@').is_some_and(|(local, dominio)| {
            !local.is_empty()
                && dominio.contains('.')
                && !dominio.starts_with('.')
                && !dominio.ends_with('.')
        });
    if valido {
        Ok(e)
    } else {
        Err("o e-mail não parece válido".into())
    }
}

/// O nome sem espaços nas pontas, de 2 a 120 caracteres.
pub fn validar_nome(nome: &str) -> Result<String, String> {
    let n = nome.split_whitespace().collect::<Vec<_>>().join(" ");
    match n.chars().count() {
        0 | 1 => Err("escreva o nome completo".into()),
        2..=120 => Ok(n),
        _ => Err("o nome passa de 120 caracteres".into()),
    }
}

/// A senha nova: de 8 a 256 caracteres e diferente do e-mail.
pub fn validar_senha(senha: &str, email: &str) -> Result<(), String> {
    let n = senha.chars().count();
    if n < SENHA_MINIMA {
        return Err(format!(
            "a senha precisa de pelo menos {SENHA_MINIMA} caracteres"
        ));
    }
    if n > SENHA_MAXIMA {
        return Err(format!("a senha passa de {SENHA_MAXIMA} caracteres"));
    }
    if senha.trim().to_lowercase() == email.trim().to_lowercase() {
        return Err("a senha não pode ser o próprio e-mail".into());
    }
    Ok(())
}

fn argon() -> Argon2<'static> {
    Argon2::default()
}

/// Cifra a senha com Argon2id e um sal novo (texto PHC, `$argon2id$...`).
pub fn cifrar_senha(senha: &str) -> Result<String, String> {
    let sal = SaltString::generate(&mut OsRng);
    argon()
        .hash_password(senha.as_bytes(), &sal)
        .map(|h| h.to_string())
        .map_err(|e| format!("não consegui cifrar a senha: {e}"))
}

/// Confere a senha com o texto PHC guardado.
pub fn conferir_senha(senha: &str, phc: &str) -> bool {
    PasswordHash::new(phc)
        .and_then(|h| argon().verify_password(senha.as_bytes(), &h))
        .is_ok()
}

/// Gasta o mesmo tempo de uma conferência de senha, para o e-mail que não
/// tem conta não responder mais rápido que o que tem.
pub fn conferir_sem_conta(senha: &str) {
    static FALSA: OnceLock<String> = OnceLock::new();
    let phc = FALSA.get_or_init(|| cifrar_senha("senha que não abre nada").unwrap_or_default());
    let _ = conferir_senha(senha, phc);
}

/// O resumo SHA-256 (hexadecimal) de um segredo, o que fica no banco.
pub fn resumo(segredo: &str) -> String {
    gandr_pacotes::soma::sha256_bytes(segredo.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Um segredo novo (32 bytes aleatórios, em Base64 de URL).
pub fn segredo() -> Result<String, String> {
    crate::aleatorio::identificador(32)
}

fn erro(e: rusqlite::Error) -> String {
    format!("banco das contas: {e}")
}

pub(crate) fn conta_da_linha(r: &rusqlite::Row) -> rusqlite::Result<Conta> {
    Ok(Conta {
        id: r.get(0)?,
        nome: r.get(1)?,
        email: r.get(2)?,
        papel: r.get(3)?,
    })
}

/// O que um link de senha abre: a conta e se é o primeiro acesso.
#[derive(Debug, Clone, PartialEq)]
pub struct LinkDeSenha {
    pub conta: Conta,
    /// `primeiro` (conta criada pelo terminal) ou `redefinir`.
    pub motivo: String,
    pub expira: i64,
}

/// Um convite aberto.
#[derive(Debug, Clone, PartialEq)]
pub struct Convite {
    pub papel: String,
    pub convidado_por: String,
    pub expira: i64,
    /// A turma do Gandr em que o convite põe a pessoa (convite de turma).
    pub turma: Option<String>,
    pub turma_titulo: Option<String>,
    /// O e-mail para quem o convite foi feito (lista de alunos), se houver.
    pub email: Option<String>,
    pub nome: Option<String>,
    pub matricula: Option<String>,
}

impl Convite {
    pub fn json(&self) -> Json {
        let opcional = |v: &Option<String>| v.as_deref().map(Json::from).unwrap_or(Json::Nulo);
        Json::objeto()
            .com("papel", self.papel.as_str())
            .com("convidado_por", self.convidado_por.as_str())
            .com("expira", self.expira)
            .com("turma", opcional(&self.turma))
            .com("turma_titulo", opcional(&self.turma_titulo))
            .com("email", opcional(&self.email))
            .com("nome", opcional(&self.nome))
    }
}

const CONTA: &str = "SELECT id, nome, email, papel FROM conta";

impl Banco {
    /// Cria uma conta (sem senha, ela chega pelo link de primeiro acesso).
    pub fn criar_conta(
        &self,
        nome: &str,
        email: &str,
        papel: &str,
        senha: Option<&str>,
        agora: i64,
    ) -> Result<i64, String> {
        let c = self.c();
        let r = c.execute(
            "INSERT INTO conta (nome, email, senha, papel, criada) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![nome, email, senha, papel, agora],
        );
        match r {
            Ok(_) => Ok(c.last_insert_rowid()),
            Err(rusqlite::Error::SqliteFailure(f, _))
                if f.code == rusqlite::ErrorCode::ConstraintViolation =>
            {
                Err("este e-mail já tem conta".into())
            }
            Err(e) => Err(erro(e)),
        }
    }

    pub fn conta(&self, id: i64) -> Option<Conta> {
        self.c()
            .query_row(&format!("{CONTA} WHERE id = ?1"), [id], conta_da_linha)
            .optional()
            .ok()
            .flatten()
    }

    /// A conta do e-mail e a senha cifrada (vazia antes do primeiro acesso).
    pub fn conta_por_email(&self, email: &str) -> Option<(Conta, Option<String>)> {
        self.c()
            .query_row(
                "SELECT id, nome, email, papel, senha FROM conta WHERE email = ?1",
                [email],
                |r| Ok((conta_da_linha(r)?, r.get::<_, Option<String>>(4)?)),
            )
            .optional()
            .ok()
            .flatten()
    }

    /// A senha cifrada da conta.
    pub fn senha_da_conta(&self, id: i64) -> Option<String> {
        self.c()
            .query_row("SELECT senha FROM conta WHERE id = ?1", [id], |r| r.get(0))
            .optional()
            .ok()
            .flatten()
            .flatten()
    }

    /// O professor que ainda não escolheu a senha, quando é o único do
    /// servidor.
    pub fn professor_sem_senha(&self) -> Option<Conta> {
        self.c()
            .query_row(
                "SELECT id, nome, email, papel FROM conta WHERE papel = 'professor' \
                 AND senha IS NULL AND \
                 (SELECT COUNT(*) FROM conta WHERE papel = 'professor') = 1",
                [],
                conta_da_linha,
            )
            .optional()
            .ok()
            .flatten()
    }

    pub fn quantos_professores(&self) -> i64 {
        self.c()
            .query_row(
                "SELECT COUNT(*) FROM conta WHERE papel = 'professor'",
                [],
                |r| r.get(0),
            )
            .unwrap_or(0)
    }

    /// Troca a senha e fecha as sessões da conta, menos a que pediu a troca.
    pub fn trocar_senha(
        &self,
        conta: i64,
        senha: &str,
        manter_sessao: Option<&str>,
        agora: i64,
    ) -> Result<(), String> {
        let c = self.c();
        c.execute(
            "UPDATE conta SET senha = ?2, senha_trocada = ?3 WHERE id = ?1",
            params![conta, senha, agora],
        )
        .map_err(erro)?;
        c.execute(
            "DELETE FROM sessao WHERE conta = ?1 AND resumo IS NOT ?2",
            params![conta, manter_sessao],
        )
        .map_err(erro)?;
        Ok(())
    }

    // ----- sessões ----------------------------------------------------------------------

    pub fn abrir_sessao(
        &self,
        resumo: &str,
        conta: i64,
        csrf: &str,
        agora: i64,
    ) -> Result<(), String> {
        let c = self.c();
        c.execute(
            "DELETE FROM sessao WHERE visto < ?1",
            [agora - VALIDADE_SESSAO],
        )
        .map_err(erro)?;
        c.execute(
            "INSERT INTO sessao (resumo, conta, csrf, criada, visto) VALUES (?1, ?2, ?3, ?4, ?4)",
            params![resumo, conta, csrf, agora],
        )
        .map_err(erro)?;
        Ok(())
    }

    /// A conta e o token anti-CSRF de uma sessão viva (e marca o uso, no
    /// máximo uma vez por minuto).
    pub fn sessao(&self, resumo: &str, agora: i64) -> Option<(Conta, String)> {
        let c = self.c();
        let (conta, csrf, visto): (Conta, String, i64) = c
            .query_row(
                "SELECT c.id, c.nome, c.email, c.papel, s.csrf, s.visto
                 FROM sessao s JOIN conta c ON c.id = s.conta WHERE s.resumo = ?1",
                [resumo],
                |r| Ok((conta_da_linha(r)?, r.get(4)?, r.get(5)?)),
            )
            .optional()
            .ok()
            .flatten()?;
        if visto + VALIDADE_SESSAO <= agora {
            let _ = c.execute("DELETE FROM sessao WHERE resumo = ?1", [resumo]);
            return None;
        }
        if agora - visto >= 60 {
            let _ = c.execute(
                "UPDATE sessao SET visto = ?2 WHERE resumo = ?1",
                params![resumo, agora],
            );
        }
        Some((conta, csrf))
    }

    pub fn fechar_sessao(&self, resumo: &str) -> Result<(), String> {
        self.c()
            .execute("DELETE FROM sessao WHERE resumo = ?1", [resumo])
            .map(|_| ())
            .map_err(erro)
    }

    pub fn sessoes_abertas(&self, conta: i64) -> i64 {
        self.c()
            .query_row(
                "SELECT COUNT(*) FROM sessao WHERE conta = ?1",
                [conta],
                |r| r.get(0),
            )
            .unwrap_or(0)
    }

    // ----- convites ---------------------------------------------------------------------

    pub fn criar_convite(
        &self,
        resumo: &str,
        papel: &str,
        criado_por: i64,
        agora: i64,
        expira: i64,
    ) -> Result<(), String> {
        self.c()
            .execute(
                "INSERT INTO convite (resumo, papel, criado_por, criado, expira) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![resumo, papel, criado_por, agora, expira],
            )
            .map(|_| ())
            .map_err(erro)
    }

    /// Um convite que ainda vale e não foi usado (o de turma, só se a turma
    /// não estiver arquivada).
    pub fn convite(&self, resumo: &str, agora: i64) -> Option<Convite> {
        self.c()
            .query_row(
                "SELECT v.papel, c.nome, v.expira, v.turma, t.titulo, v.email, v.nome, v.matricula
                 FROM convite v JOIN conta c ON c.id = v.criado_por
                 LEFT JOIN turma t ON t.id = v.turma
                 WHERE v.resumo = ?1 AND v.usado IS NULL AND v.expira > ?2
                   AND (v.turma IS NULL OR (t.id IS NOT NULL AND t.arquivada IS NULL))",
                params![resumo, agora],
                |r| {
                    Ok(Convite {
                        papel: r.get(0)?,
                        convidado_por: r.get(1)?,
                        expira: r.get(2)?,
                        turma: r.get(3)?,
                        turma_titulo: r.get(4)?,
                        email: r.get(5)?,
                        nome: r.get(6)?,
                        matricula: r.get(7)?,
                    })
                },
            )
            .optional()
            .ok()
            .flatten()
    }

    /// Cria a conta do convite e gasta o convite, tudo ou nada. O convite de
    /// turma já põe a conta na turma; o de lista de alunos só vale para o
    /// e-mail da lista.
    pub fn aceitar_convite(
        &self,
        resumo: &str,
        nome: &str,
        email: &str,
        senha: &str,
        agora: i64,
    ) -> Result<i64, String> {
        let convite = self
            .convite(resumo, agora)
            .ok_or("o convite expirou ou já foi usado; peça outro a quem convidou")?;
        if let Some(e) = &convite.email {
            if e != email {
                return Err(format!(
                    "este convite é para o e-mail {e}; use esse e-mail ou peça outro convite"
                ));
            }
        }
        let mut c = self.c();
        let t = c.transaction().map_err(erro)?;
        let existe: bool = t
            .query_row("SELECT 1 FROM conta WHERE email = ?1", [email], |_| Ok(()))
            .optional()
            .map_err(erro)?
            .is_some();
        if existe {
            return Err("este e-mail já tem conta; entre com ele e abra o convite de novo".into());
        }
        // a instituição vem da turma do convite ou de quem convidou
        t.execute(
            "INSERT INTO conta (nome, email, senha, papel, criada, instituicao)
             VALUES (?1, ?2, ?3, ?4, ?5, (SELECT COALESCE(
                 (SELECT x.instituicao FROM turma x WHERE x.id = v.turma),
                 (SELECT k.instituicao FROM conta k WHERE k.id = v.criado_por))
              FROM convite v WHERE v.resumo = ?6))",
            params![nome, email, senha, convite.papel, agora, resumo],
        )
        .map_err(erro)?;
        let id = t.last_insert_rowid();
        let gasto = t
            .execute(
                "UPDATE convite SET usado = ?2 WHERE resumo = ?1 AND usado IS NULL",
                params![resumo, id],
            )
            .map_err(erro)?;
        if gasto != 1 {
            return Err("o convite expirou ou já foi usado; peça outro a quem convidou".into());
        }
        if let Some(turma) = &convite.turma {
            crate::turmas::por_na_turma(
                &t,
                turma,
                id,
                nome,
                &convite.papel,
                convite.matricula.as_deref(),
                agora,
            )?;
        }
        t.commit().map_err(erro)?;
        Ok(id)
    }

    /// Os convites ainda abertos que a conta criou.
    pub fn convites_abertos(&self, criado_por: i64, agora: i64) -> Vec<Json> {
        let c = self.c();
        let Ok(mut q) = c.prepare(
            "SELECT papel, criado, expira FROM convite
             WHERE criado_por = ?1 AND turma IS NULL AND usado IS NULL AND expira > ?2
             ORDER BY criado DESC",
        ) else {
            return Vec::new();
        };
        q.query_map(params![criado_por, agora], |r| {
            Ok(Json::objeto()
                .com("papel", r.get::<_, String>(0)?)
                .com("criado", r.get::<_, i64>(1)?)
                .com("expira", r.get::<_, i64>(2)?))
        })
        .map(|l| l.filter_map(Result::ok).collect())
        .unwrap_or_default()
    }

    // ----- links de senha ---------------------------------------------------------------

    /// Um link de senha nova para a conta; os links anteriores dela deixam de valer.
    pub fn criar_link_de_senha(
        &self,
        resumo: &str,
        conta: i64,
        motivo: &str,
        agora: i64,
        expira: i64,
    ) -> Result<(), String> {
        let c = self.c();
        c.execute(
            "UPDATE link_senha SET usado = ?2 WHERE conta = ?1 AND usado IS NULL",
            params![conta, agora],
        )
        .map_err(erro)?;
        c.execute(
            "INSERT INTO link_senha (resumo, conta, motivo, criado, expira) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![resumo, conta, motivo, agora, expira],
        )
        .map_err(erro)?;
        Ok(())
    }

    pub fn link_de_senha(&self, resumo: &str, agora: i64) -> Option<LinkDeSenha> {
        self.c()
            .query_row(
                "SELECT c.id, c.nome, c.email, c.papel, l.motivo, l.expira
                 FROM link_senha l JOIN conta c ON c.id = l.conta
                 WHERE l.resumo = ?1 AND l.usado IS NULL AND l.expira > ?2",
                params![resumo, agora],
                |r| {
                    Ok(LinkDeSenha {
                        conta: conta_da_linha(r)?,
                        motivo: r.get(4)?,
                        expira: r.get(5)?,
                    })
                },
            )
            .optional()
            .ok()
            .flatten()
    }

    /// Grava a senha nova pelo link, gasta o link e fecha as sessões da conta.
    pub fn usar_link_de_senha(
        &self,
        resumo: &str,
        senha: &str,
        agora: i64,
    ) -> Result<Conta, String> {
        let mut c = self.c();
        let t = c.transaction().map_err(erro)?;
        let conta: Conta = t
            .query_row(
                "SELECT c.id, c.nome, c.email, c.papel FROM link_senha l JOIN conta c ON c.id = l.conta
                 WHERE l.resumo = ?1 AND l.usado IS NULL AND l.expira > ?2",
                params![resumo, agora],
                conta_da_linha,
            )
            .optional()
            .map_err(erro)?
            .ok_or("o link expirou ou já foi usado; peça outro")?;
        t.execute(
            "UPDATE link_senha SET usado = ?2 WHERE resumo = ?1",
            params![resumo, agora],
        )
        .map_err(erro)?;
        t.execute(
            "UPDATE conta SET senha = ?2, senha_trocada = ?3 WHERE id = ?1",
            params![conta.id, senha, agora],
        )
        .map_err(erro)?;
        t.execute("DELETE FROM sessao WHERE conta = ?1", [conta.id])
            .map_err(erro)?;
        t.commit().map_err(erro)?;
        Ok(conta)
    }
}

/// O link da tela de turmas com um código no fragmento (`#senha=...`), que o
/// navegador não manda ao servidor nem a outros sites.
pub fn link_da_tela(endereco: &str, tipo: &str, codigo: &str) -> String {
    format!(
        "{}/editor/turmas.html#{tipo}={codigo}",
        endereco.trim_end_matches('/')
    )
}

/// Cria a conta de um professor (pelo terminal, no servidor) e devolve o link
/// de primeiro acesso, que vale 24 horas, para ele escolher a senha.
pub fn criar_professor(
    b: &Banco,
    endereco: &str,
    nome: &str,
    email: &str,
    agora: i64,
) -> Result<String, String> {
    let nome = validar_nome(nome)?;
    let email = normalizar_email(email)?;
    let id = b.criar_conta(&nome, &email, "professor", None, agora)?;
    let codigo = segredo()?;
    b.criar_link_de_senha(
        &resumo(&codigo),
        id,
        "primeiro",
        agora,
        agora + VALIDADE_PRIMEIRO_ACESSO,
    )?;
    Ok(link_da_tela(endereco, "senha", &codigo))
}

/// Um link de senha nova (1 hora) para a conta do e-mail, gerado pelo
/// terminal do servidor; os links anteriores da conta deixam de valer.
pub fn link_de_senha_nova(
    b: &Banco,
    endereco: &str,
    email: &str,
    agora: i64,
) -> Result<String, String> {
    let email = normalizar_email(email)?;
    let (conta, _) = b
        .conta_por_email(&email)
        .ok_or_else(|| format!("nenhuma conta com o e-mail {email}"))?;
    let codigo = segredo()?;
    b.criar_link_de_senha(
        &resumo(&codigo),
        conta.id,
        "redefinir",
        agora,
        agora + VALIDADE_REDEFINICAO,
    )?;
    Ok(link_da_tela(endereco, "senha", &codigo))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn email_e_nome() {
        assert_eq!(
            normalizar_email("  Ana@Escola.EDU.br ").unwrap(),
            "ana@escola.edu.br"
        );
        for ruim in [
            "",
            "ana",
            "ana@",
            "@escola.br",
            "ana@escola",
            "a b@c.br",
            "a@b@c.br",
            "a@.br",
        ] {
            assert!(normalizar_email(ruim).is_err(), "{ruim}");
        }
        assert_eq!(validar_nome("  Ana   Lima ").unwrap(), "Ana Lima");
        assert!(validar_nome(" ").is_err());
        assert!(validar_nome(&"a".repeat(121)).is_err());
    }

    #[test]
    fn senha_cifrada_com_argon2id() {
        assert!(validar_senha("curta", "a@b.br").is_err());
        assert!(validar_senha("a@b.br", "A@B.BR").is_err());
        assert!(validar_senha("uma senha boa", "a@b.br").is_ok());
        let phc = cifrar_senha("uma senha boa").unwrap();
        assert!(phc.starts_with("$argon2id$"));
        assert!(conferir_senha("uma senha boa", &phc));
        assert!(!conferir_senha("uma senha ruim", &phc));
        assert!(!conferir_senha("uma senha boa", "lixo"));
        // o sal muda a cada vez
        assert_ne!(phc, cifrar_senha("uma senha boa").unwrap());
    }

    #[test]
    fn sessao_vale_trinta_dias_sem_uso() {
        let b = Banco::em_memoria().unwrap();
        let id = b
            .criar_conta("Ana Lima", "ana@escola.br", "professor", None, 0)
            .unwrap();
        assert!(b
            .criar_conta("Outra", "ana@escola.br", "aluno", None, 0)
            .is_err());
        b.abrir_sessao("r1", id, "c1", 100).unwrap();
        let (c, csrf) = b.sessao("r1", 200).unwrap();
        assert_eq!((c.nome.as_str(), csrf.as_str()), ("Ana Lima", "c1"));
        // usada no dia 20, vale até o dia 50
        assert!(b.sessao("r1", 20 * 86_400).is_some());
        assert!(b.sessao("r1", 49 * 86_400).is_some());
        assert!(b.sessao("r1", 80 * 86_400).is_none());
        assert!(b.sessao("r1", 81 * 86_400).is_none());
        b.abrir_sessao("r2", id, "c2", 0).unwrap();
        b.abrir_sessao("r3", id, "c3", 0).unwrap();
        b.trocar_senha(id, "x", Some("r2"), 10).unwrap();
        assert!(b.sessao("r2", 10).is_some());
        assert!(b.sessao("r3", 10).is_none());
    }

    #[test]
    fn convite_vale_uma_vez() {
        let b = Banco::em_memoria().unwrap();
        let prof = b
            .criar_conta("Ana Lima", "ana@escola.br", "professor", None, 0)
            .unwrap();
        b.criar_convite("v", "professor", prof, 0, 100).unwrap();
        assert_eq!(b.convite("v", 50).unwrap().convidado_por, "Ana Lima");
        assert!(b.convite("v", 100).is_none());
        let novo = b
            .aceitar_convite("v", "Bruno Reis", "bruno@escola.br", "phc", 50)
            .unwrap();
        assert_eq!(b.conta(novo).unwrap().papel, "professor");
        assert!(b.convite("v", 50).is_none());
        assert!(b
            .aceitar_convite("v", "C", "c@escola.br", "phc", 50)
            .is_err());
        b.criar_convite("w", "professor", prof, 0, 100).unwrap();
        assert!(b
            .aceitar_convite("w", "Ana 2", "ana@escola.br", "phc", 50)
            .unwrap_err()
            .contains("já tem conta"));
        // o convite não foi gasto pela tentativa que falhou
        assert!(b.convite("w", 50).is_some());
    }

    #[test]
    fn link_de_senha_fecha_as_sessoes() {
        let b = Banco::em_memoria().unwrap();
        let id = b
            .criar_conta("Ana Lima", "ana@escola.br", "professor", None, 0)
            .unwrap();
        b.abrir_sessao("s", id, "c", 0).unwrap();
        b.criar_link_de_senha("l1", id, "redefinir", 0, 3600)
            .unwrap();
        b.criar_link_de_senha("l2", id, "redefinir", 10, 3610)
            .unwrap();
        // só o último vale
        assert!(b.link_de_senha("l1", 20).is_none());
        assert_eq!(b.link_de_senha("l2", 20).unwrap().conta.id, id);
        b.usar_link_de_senha("l2", "phc", 20).unwrap();
        assert_eq!(b.senha_da_conta(id).as_deref(), Some("phc"));
        assert!(b.sessao("s", 20).is_none());
        assert!(b.usar_link_de_senha("l2", "phc", 20).is_err());
    }
}
