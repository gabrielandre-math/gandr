//! Os dados de demonstração que `gandr turmas demonstracao` monta: uma turma
//! com a marca no título e contas de aluno no domínio `demonstracao.invalid`,
//! que nunca recebe e-mail (o domínio `.invalid` é reservado e a fila de
//! e-mail não aceita endereços dele).
//!
//! Rodar de novo apaga só o que tem essas duas marcas e monta tudo outra vez.

use crate::banco::{erro, Banco};
use rusqlite::params;

/// O domínio das contas de aluno da demonstração.
pub const DOMINIO: &str = "demonstracao.invalid";
/// O fim do título da turma de demonstração.
pub const MARCA: &str = "(demonstração)";

/// Se o e-mail é de uma conta da demonstração.
pub fn email_de_demonstracao(email: &str) -> bool {
    email
        .trim()
        .to_lowercase()
        .ends_with(&format!("@{DOMINIO}"))
}

/// O que a limpeza apagou.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Apagado {
    pub turmas: Vec<String>,
    pub contas: usize,
}

impl Banco {
    /// As turmas de demonstração: título com a marca e pelo menos um aluno
    /// com conta da demonstração.
    pub fn turmas_de_demonstracao(&self) -> Result<Vec<String>, String> {
        let c = self.c();
        let mut q = c
            .prepare(
                "SELECT t.id FROM turma t
                 WHERE t.plataforma = 'gandr' AND t.titulo LIKE ?1
                   AND EXISTS (
                       SELECT 1 FROM pessoa p JOIN conta k ON p.usuario = 'conta:' || k.id
                       WHERE p.turma = t.id AND p.papel = 'aluno' AND k.email LIKE ?2)
                 ORDER BY t.id",
            )
            .map_err(erro)?;
        let ids = q
            .query_map(params![format!("%{MARCA}"), format!("%@{DOMINIO}")], |r| {
                r.get::<_, String>(0)
            })
            .map_err(erro)?;
        ids.collect::<Result<Vec<_>, _>>().map_err(erro)
    }

    /// Apaga as turmas de demonstração (com atividades, provas, entregas,
    /// notas e dicas) e as contas da demonstração. Não apaga uma turma de
    /// demonstração que tenha um aluno de verdade: avisa e para antes.
    pub fn apagar_demonstracao(&self) -> Result<Apagado, String> {
        let turmas = self.turmas_de_demonstracao()?;
        let mut c = self.c();
        let t = c.transaction().map_err(erro)?;
        for turma in &turmas {
            let de_verdade: i64 = t
                .query_row(
                    "SELECT COUNT(*) FROM pessoa p LEFT JOIN conta k ON p.usuario = 'conta:' || k.id
                     WHERE p.turma = ?1 AND p.papel = 'aluno'
                       AND (k.email IS NULL OR k.email NOT LIKE ?2)",
                    params![turma, format!("%@{DOMINIO}")],
                    |r| r.get(0),
                )
                .map_err(erro)?;
            if de_verdade > 0 {
                return Err(format!(
                    "a turma de demonstração {turma} tem {de_verdade} aluno(s) de verdade; \
                     não apaguei nada (tire esses alunos da turma ou mude o título dela)"
                ));
            }
        }
        for turma in &turmas {
            for sql in [
                "DELETE FROM nota_manual WHERE atividade IN (SELECT id FROM atividade WHERE turma = ?1)",
                "DELETE FROM nota_alterada WHERE atividade IN (SELECT id FROM atividade WHERE turma = ?1)",
                "DELETE FROM aviso_prazo WHERE atividade IN (SELECT id FROM atividade WHERE turma = ?1)",
                "DELETE FROM prova_aluno WHERE prova IN (SELECT id FROM prova WHERE turma = ?1)",
                "DELETE FROM resposta WHERE mensagem IN (SELECT id FROM mensagem WHERE turma = ?1)",
                "DELETE FROM mensagem_para WHERE mensagem IN (SELECT id FROM mensagem WHERE turma = ?1)",
                "DELETE FROM mensagem WHERE turma = ?1",
                "DELETE FROM modelo WHERE turma = ?1",
                "DELETE FROM regra WHERE turma = ?1",
                "DELETE FROM regra_envio WHERE turma = ?1",
                "DELETE FROM notificacao WHERE turma = ?1",
                "DELETE FROM preferencia WHERE turma = ?1",
                "DELETE FROM entrega WHERE turma = ?1",
                "DELETE FROM evento WHERE turma = ?1",
                "DELETE FROM abertura WHERE turma = ?1",
                "DELETE FROM dica WHERE turma = ?1",
                "DELETE FROM atividade WHERE turma = ?1",
                "DELETE FROM prova WHERE turma = ?1",
                "DELETE FROM codigo_turma WHERE turma = ?1",
                "DELETE FROM convite WHERE turma = ?1",
                "DELETE FROM chave_app WHERE turma = ?1",
                "DELETE FROM acao WHERE turma = ?1",
                "DELETE FROM pessoa WHERE turma = ?1",
                "DELETE FROM imagem WHERE dono_tipo = 'turma' AND dono = ?1",
                "DELETE FROM turma WHERE id = ?1",
            ] {
                t.execute(sql, [turma]).map_err(erro)?;
            }
        }
        let contas: Vec<(i64, String)> = {
            let mut q = t
                .prepare("SELECT id, email FROM conta WHERE email LIKE ?1")
                .map_err(erro)?;
            let v = q
                .query_map([format!("%@{DOMINIO}")], |r| Ok((r.get(0)?, r.get(1)?)))
                .map_err(erro)?
                .collect::<Result<Vec<_>, _>>()
                .map_err(erro)?;
            v
        };
        for (id, email) in &contas {
            let u = crate::turmas::usuario_da_conta(*id);
            for sql in [
                "DELETE FROM pessoa WHERE usuario = ?1",
                "DELETE FROM entrega WHERE usuario = ?1",
                "DELETE FROM evento WHERE usuario = ?1",
                "DELETE FROM abertura WHERE usuario = ?1",
                "DELETE FROM dica WHERE usuario = ?1",
                "DELETE FROM prova_aluno WHERE usuario = ?1",
                "DELETE FROM nota_manual WHERE usuario = ?1",
                "DELETE FROM nota_alterada WHERE usuario = ?1",
                "DELETE FROM chave_app WHERE usuario = ?1",
                "DELETE FROM aviso_prazo WHERE usuario = ?1",
            ] {
                t.execute(sql, [&u]).map_err(erro)?;
            }
            for sql in [
                "DELETE FROM imagem WHERE dono_tipo = 'conta' AND dono = CAST(?1 AS TEXT)",
                "DELETE FROM notificacao WHERE conta = ?1",
                "DELETE FROM preferencia WHERE conta = ?1",
                "DELETE FROM preferencia_geral WHERE conta = ?1",
                "DELETE FROM sessao WHERE conta = ?1",
                "DELETE FROM link_senha WHERE conta = ?1",
                "DELETE FROM conta WHERE id = ?1",
            ] {
                t.execute(sql, [id]).map_err(erro)?;
            }
            t.execute("DELETE FROM email WHERE para = ?1", [email])
                .map_err(erro)?;
        }
        t.commit().map_err(erro)?;
        Ok(Apagado {
            turmas,
            contas: contas.len(),
        })
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn reconhece_o_email_da_demonstracao() {
        assert!(email_de_demonstracao("Ana.Souza@Demonstracao.Invalid"));
        assert!(!email_de_demonstracao("ana@escola.br"));
        assert!(!email_de_demonstracao("ana@demonstracao.invalid.com.br"));
    }

    #[test]
    fn apaga_so_a_turma_marcada_e_recusa_aluno_de_verdade() {
        let b = Banco::em_memoria().unwrap();
        let prof = b
            .criar_conta("Gabriel André", "gab@teste.br", "professor", None, 1)
            .unwrap();
        let prof = b.conta(prof).unwrap();
        let real = b
            .criar_turma("Turma de verdade (demonstração)", None, None, &prof, 1)
            .unwrap();
        let demo = b
            .criar_turma("Algoritmos I (demonstração)", None, None, &prof, 1)
            .unwrap();
        let outra = b.criar_turma("Algoritmos I", None, None, &prof, 1).unwrap();
        let aluno = b
            .criar_conta("Ana Souza", &format!("ana@{DOMINIO}"), "aluno", None, 1)
            .unwrap();
        let aluno = b.conta(aluno).unwrap();
        b.entrar_na_turma(&demo.id, &aluno, "aluno", None, 1)
            .unwrap();
        b.entrar_na_turma(&outra.id, &aluno, "aluno", None, 1)
            .unwrap();
        assert_eq!(b.turmas_de_demonstracao().unwrap(), vec![demo.id.clone()]);

        let gente = b
            .criar_conta("Bia Lima", "bia@escola.br", "aluno", None, 1)
            .unwrap();
        let gente = b.conta(gente).unwrap();
        b.entrar_na_turma(&demo.id, &gente, "aluno", None, 1)
            .unwrap();
        assert!(b.apagar_demonstracao().unwrap_err().contains("de verdade"));
        assert!(b.turma_gandr(&demo.id).is_some());

        b.remover_aluno(&demo.id, gente.id).unwrap();
        let apagado = b.apagar_demonstracao().unwrap();
        assert_eq!(apagado.turmas, vec![demo.id.clone()]);
        assert_eq!(apagado.contas, 1);
        assert!(b.turma_gandr(&demo.id).is_none());
        assert!(b.turma_gandr(&real.id).is_some());
        assert!(b.turma_gandr(&outra.id).is_some());
        assert!(b.membros(&outra.id).iter().all(|m| m.conta.id != aluno.id));
        assert!(b.conta_por_email("bia@escola.br").is_some());
        assert!(b.conta_por_email("gab@teste.br").is_some());
    }
}
