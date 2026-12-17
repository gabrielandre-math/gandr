//! Várias instituições no mesmo servidor.
//!
//! Cada professor criado pelo terminal pode ficar numa instituição
//! (`gandr turmas professor --instituicao ID`). A partir daí tudo herda: a
//! turma fica na instituição de quem a criou, o professor convidado fica na
//! de quem convidou e o aluno fica na da turma em que entrou. Um professor
//! não entra em turma de outra instituição. Sem instituição, vale o `nome`
//! do `[servidor]`.

use crate::banco::{erro, Banco};
use crate::json::Json;
use rusqlite::{params, OptionalExtension};

/// Uma instituição, com quantas contas e turmas ela tem.
#[derive(Debug, Clone, PartialEq)]
pub struct Instituicao {
    pub id: i64,
    pub nome: String,
    pub contas: i64,
    pub turmas: i64,
}

impl Instituicao {
    pub fn json(&self) -> Json {
        Json::objeto()
            .com("id", self.id)
            .com("nome", self.nome.as_str())
            .com("contas", self.contas)
            .com("turmas", self.turmas)
    }
}

/// O nome da instituição, sem espaços nas pontas e com até 120 letras.
pub fn validar_nome(nome: &str) -> Result<String, String> {
    let n = nome.trim();
    if n.is_empty() {
        return Err("diga o nome da instituição".into());
    }
    if n.chars().count() > 120 || n.chars().any(char::is_control) {
        return Err("o nome da instituição tem até 120 letras, numa linha só".into());
    }
    Ok(n.to_string())
}

impl Banco {
    pub fn criar_instituicao(&self, nome: &str, agora: i64) -> Result<i64, String> {
        let nome = validar_nome(nome)?;
        let c = self.c();
        match c.execute(
            "INSERT INTO instituicao (nome, criada) VALUES (?1, ?2)",
            params![nome, agora],
        ) {
            Ok(_) => Ok(c.last_insert_rowid()),
            Err(rusqlite::Error::SqliteFailure(f, _))
                if f.code == rusqlite::ErrorCode::ConstraintViolation =>
            {
                Err(format!("já existe a instituição {nome:?}"))
            }
            Err(e) => Err(erro(e)),
        }
    }

    pub fn instituicoes(&self) -> Vec<Instituicao> {
        let c = self.c();
        let Ok(mut q) = c.prepare(
            "SELECT i.id, i.nome,
                    (SELECT COUNT(*) FROM conta c WHERE c.instituicao = i.id),
                    (SELECT COUNT(*) FROM turma t WHERE t.instituicao = i.id)
             FROM instituicao i ORDER BY i.nome",
        ) else {
            return Vec::new();
        };
        q.query_map([], |r| {
            Ok(Instituicao {
                id: r.get(0)?,
                nome: r.get(1)?,
                contas: r.get(2)?,
                turmas: r.get(3)?,
            })
        })
        .map(|l| l.filter_map(Result::ok).collect())
        .unwrap_or_default()
    }

    pub fn existe_instituicao(&self, id: i64) -> bool {
        self.c()
            .query_row("SELECT 1 FROM instituicao WHERE id = ?1", [id], |_| Ok(()))
            .optional()
            .ok()
            .flatten()
            .is_some()
    }

    /// A instituição da conta (`None`: nenhuma).
    pub fn instituicao_da_conta(&self, conta: i64) -> Option<i64> {
        self.c()
            .query_row(
                "SELECT instituicao FROM conta WHERE id = ?1",
                [conta],
                |r| r.get::<_, Option<i64>>(0),
            )
            .ok()
            .flatten()
    }

    pub fn instituicao_da_turma(&self, turma: &str) -> Option<i64> {
        self.c()
            .query_row(
                "SELECT instituicao FROM turma WHERE id = ?1",
                [turma],
                |r| r.get::<_, Option<i64>>(0),
            )
            .ok()
            .flatten()
    }

    /// O nome da instituição da conta, se ela tiver uma.
    pub fn nome_da_instituicao_da_conta(&self, conta: i64) -> Option<String> {
        self.c()
            .query_row(
                "SELECT i.nome FROM conta c JOIN instituicao i ON i.id = c.instituicao
                 WHERE c.id = ?1",
                [conta],
                |r| r.get(0),
            )
            .ok()
    }

    pub fn por_conta_na_instituicao(
        &self,
        conta: i64,
        instituicao: Option<i64>,
    ) -> Result<(), String> {
        self.c()
            .execute(
                "UPDATE conta SET instituicao = ?2 WHERE id = ?1",
                params![conta, instituicao],
            )
            .map(|_| ())
            .map_err(erro)
    }

    /// A conta sem instituição passa à da turma (o aluno que entrou pelo código).
    pub fn herdar_instituicao_da_turma(&self, conta: i64, turma: &str) -> Result<(), String> {
        self.c()
            .execute(
                "UPDATE conta SET instituicao = (SELECT instituicao FROM turma WHERE id = ?2)
                 WHERE id = ?1 AND instituicao IS NULL",
                params![conta, turma],
            )
            .map(|_| ())
            .map_err(erro)
    }

    /// O professor só entra em turma da instituição dele (ou quando um dos
    /// dois não tem instituição).
    pub fn professor_pode_entrar(&self, conta: i64, turma: &str) -> bool {
        match (
            self.instituicao_da_conta(conta),
            self.instituicao_da_turma(turma),
        ) {
            (Some(a), Some(b)) => a == b,
            _ => true,
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn instituicoes_e_heranca() {
        let b = Banco::em_memoria().unwrap();
        let uerj = b.criar_instituicao("  UERJ  ", 1).unwrap();
        assert!(b.criar_instituicao("UERJ", 2).is_err());
        assert!(validar_nome("").is_err());
        let ufrj = b.criar_instituicao("UFRJ", 3).unwrap();
        let ana = b
            .criar_conta("Ana", "ana@uerj.br", "professor", None, 1)
            .unwrap();
        b.por_conta_na_instituicao(ana, Some(uerj)).unwrap();
        let conta = b.conta(ana).unwrap();
        let turma = b.criar_turma("POO", None, None, &conta, 5).unwrap();
        assert_eq!(b.instituicao_da_turma(&turma.id), Some(uerj));
        let bia = b.criar_conta("Bia", "bia@x.br", "aluno", None, 1).unwrap();
        b.herdar_instituicao_da_turma(bia, &turma.id).unwrap();
        assert_eq!(b.instituicao_da_conta(bia), Some(uerj));
        let caio = b
            .criar_conta("Caio", "caio@ufrj.br", "professor", None, 1)
            .unwrap();
        b.por_conta_na_instituicao(caio, Some(ufrj)).unwrap();
        assert!(!b.professor_pode_entrar(caio, &turma.id));
        assert!(b.professor_pode_entrar(ana, &turma.id));
        let l = b.instituicoes();
        assert_eq!(l[0].nome, "UERJ");
        assert_eq!((l[0].contas, l[0].turmas), (2, 1));
        assert_eq!(b.nome_da_instituicao_da_conta(bia).as_deref(), Some("UERJ"));
    }
}
