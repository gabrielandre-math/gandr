//! LGPD: os termos de uso e a política de privacidade, o aceite de cada
//! conta, a cópia dos dados da conta e a exclusão da conta. Também o
//! registro das ações dos professores e os avisos de prazo por e-mail.

use crate::banco::{erro, Banco};
use crate::json::Json;
use crate::turmas::usuario_da_conta;
use rusqlite::params;

/// Os termos de uso que valem quando o `[privacidade]` não aponta outro arquivo.
pub const TERMOS_PADRAO: &str = "\
Termos de uso

Esta plataforma serve para turmas de programação: o professor publica
atividades, o aluno entrega pelo editor e recebe a nota.

Ao criar a conta você concorda em usar a plataforma só para as atividades
das suas turmas, não compartilhar a sua senha e não entregar código de
outra pessoa como se fosse seu. O professor pode ver o código que você
entrega, as notas, os erros de compilação e os horários em que você abriu e
entregou cada atividade.

A instituição que mantém este servidor pode suspender contas que abusem da
plataforma, por exemplo tentando derrubar o servidor com o código entregue.
";

/// A política de privacidade padrão (o que a plataforma guarda e por quê).
pub const POLITICA_PADRAO: &str = "\
Política de privacidade

O que guardamos: nome, e-mail, a senha cifrada com argon2 (ninguém consegue
lê-la), as turmas em que você está, a matrícula quando o professor informa,
o código de cada entrega com a nota e os detalhes da correção, os erros de
compilação, os horários em que você abriu e entregou cada atividade e as
dicas que o professor escreveu para você.

Para que serve: corrigir as entregas, mostrar as notas para você e para o
professor da turma e avisar por e-mail de convites, prazos e senha nova.

Quem vê: você e os professores das suas turmas. Nada é vendido nem enviado
a terceiros. O servidor faz uma cópia de segurança por dia, guardada pela
instituição que o mantém.

Seus direitos: em Minha conta você baixa todos os seus dados num arquivo e
pode excluir a conta. A exclusão apaga a conta, as entregas, as notas e o
histórico; só as cópias de segurança antigas guardam os dados até serem
substituídas.
";

/// Um aluno que ainda não entregou uma atividade que fecha em breve.
#[derive(Debug, Clone, PartialEq)]
pub struct AvisoDePrazo {
    pub atividade: i64,
    pub titulo: String,
    pub turma: String,
    pub prazo: i64,
    pub conta: i64,
    pub nome: String,
    pub email: String,
}

impl Banco {
    pub fn aceitar_termos(&self, conta: i64, versao: &str, agora: i64) -> Result<(), String> {
        self.c()
            .execute(
                "UPDATE conta SET termos_versao = ?2, termos_quando = ?3 WHERE id = ?1",
                params![conta, versao, agora],
            )
            .map(|_| ())
            .map_err(erro)
    }

    /// A versão dos termos que a conta aceitou, se aceitou alguma.
    pub fn termos_da_conta(&self, conta: i64) -> Option<String> {
        self.c()
            .query_row(
                "SELECT termos_versao FROM conta WHERE id = ?1",
                [conta],
                |r| r.get::<_, Option<String>>(0),
            )
            .ok()
            .flatten()
    }

    /// Tudo o que o servidor guarda da conta, num JSON para baixar.
    pub fn dados_da_conta(&self, conta: i64) -> Result<Json, String> {
        let u = usuario_da_conta(conta);
        let um = |sql: &str, cols: &[&str]| self.consulta(sql, &[&u], cols);
        let contas = self.consulta(
            "SELECT nome, email, papel, criada, senha_trocada, termos_versao, termos_quando
             FROM conta WHERE id = ?1",
            &[&conta],
            &[
                "nome",
                "email",
                "papel",
                "criada",
                "senha_trocada",
                "termos_versao",
                "termos_quando",
            ],
        )?;
        let conta_json = contas.into_iter().next().ok_or("conta não encontrada")?;
        let foto = self.endereco_da_imagem(
            &crate::imagens::Dono::Conta(conta),
            crate::imagens::Uso::Foto,
        );
        Ok(Json::objeto()
            .com("conta", conta_json)
            .com(
                "foto",
                Json::objeto()
                    .com("endereco", foto.map(|e| Json::from(e.as_str())).unwrap_or(Json::Nulo))
                    .com("colegas_veem", self.foto_colegas_da_conta(conta)),
            )
            .com(
                "turmas",
                um(
                    "SELECT p.turma, t.titulo, p.papel, p.matricula, p.visto
                     FROM pessoa p LEFT JOIN turma t ON t.id = p.turma WHERE p.usuario = ?1",
                    &["turma", "titulo", "papel", "matricula", "visto"],
                )?,
            )
            .com(
                "entregas",
                um(
                    "SELECT turma, exercicio, atividade, quando, nota, maximo, nota_final, resumo, codigo, detalhes
                     FROM entrega WHERE usuario = ?1 ORDER BY quando",
                    &["turma", "exercicio", "atividade", "quando", "nota", "maximo", "nota_final", "resumo", "codigo", "detalhes"],
                )?,
            )
            .com(
                "notas_do_professor",
                um(
                    "SELECT atividade, nota, motivo, quando FROM nota_manual WHERE usuario = ?1",
                    &["atividade", "nota", "motivo", "quando"],
                )?,
            )
            .com(
                "aberturas",
                um(
                    "SELECT turma, exercicio, primeira, ultima FROM abertura WHERE usuario = ?1",
                    &["turma", "exercicio", "primeira", "ultima"],
                )?,
            )
            .com(
                "eventos",
                um(
                    "SELECT turma, exercicio, quando, tipo, erro, linha
                     FROM evento WHERE usuario = ?1 ORDER BY quando",
                    &["turma", "exercicio", "quando", "tipo", "erro", "linha"],
                )?,
            )
            .com(
                "dicas",
                um(
                    "SELECT turma, exercicio, texto, autor, quando, lida
                     FROM dica WHERE usuario = ?1 ORDER BY quando",
                    &["turma", "exercicio", "texto", "autor", "quando", "lida"],
                )?,
            )
            .com(
                "eventos",
                um(
                    "SELECT turma, exercicio, quando, tipo, erro, linha FROM evento WHERE usuario = ?1 ORDER BY quando",
                    &["turma", "exercicio", "quando", "tipo", "erro", "linha"],
                )?,
            )
            .com(
                "dicas",
                um(
                    "SELECT turma, exercicio, texto, autor, quando FROM dica WHERE usuario = ?1",
                    &["turma", "exercicio", "texto", "autor", "quando"],
                )?,
            )
            .com(
                "provas",
                um(
                    "SELECT prova, comecou, terminou, colagens, saidas FROM prova_aluno WHERE usuario = ?1",
                    &["prova", "comecou", "terminou", "colagens", "saidas"],
                )?,
            )
            .com("notificacoes", self.notificacoes_da_conta(conta))
            .com("mensagens", self.mensagens_da_conta(conta)))
    }

    /// Apaga a conta e tudo o que é dela. Devolve o e-mail que ela tinha.
    pub fn excluir_conta(&self, conta: i64) -> Result<String, String> {
        let u = usuario_da_conta(conta);
        let mut c = self.c();
        let t = c.transaction().map_err(erro)?;
        let email: String = t
            .query_row("SELECT email FROM conta WHERE id = ?1", [conta], |r| {
                r.get(0)
            })
            .map_err(|_| "conta não encontrada".to_string())?;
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
            "DELETE FROM notificacao WHERE conta = ?1",
            "DELETE FROM preferencia WHERE conta = ?1",
            "DELETE FROM preferencia_geral WHERE conta = ?1",
            "DELETE FROM mensagem_para WHERE conta = ?1",
            "DELETE FROM regra_envio WHERE conta = ?1",
            "DELETE FROM resposta WHERE aluno = ?1 OR autor = ?1",
            "DELETE FROM mensagem_para WHERE mensagem IN (SELECT id FROM mensagem WHERE autor = ?1 AND tipo = 'conversa')",
            "DELETE FROM mensagem WHERE autor = ?1 AND tipo = 'conversa'",
            "DELETE FROM modelo WHERE dono = ?1",
            "DELETE FROM sessao WHERE conta = ?1",
            "DELETE FROM link_senha WHERE conta = ?1",
            "DELETE FROM convite WHERE criado_por = ?1",
            "DELETE FROM acao WHERE conta = ?1",
            "DELETE FROM comentario_guardado WHERE conta = ?1",
            "DELETE FROM imagem WHERE dono_tipo = 'conta' AND dono = CAST(?1 AS TEXT)",
        ] {
            t.execute(sql, [conta]).map_err(erro)?;
        }
        t.execute("DELETE FROM convite WHERE email = ?1", [&email])
            .map_err(erro)?;
        t.execute("DELETE FROM email WHERE para = ?1", [&email])
            .map_err(erro)?;
        t.execute("DELETE FROM conta WHERE id = ?1", [conta])
            .map_err(erro)?;
        t.commit().map_err(erro)?;
        Ok(email)
    }

    // ----- registro das ações dos professores ----------------------------------------

    pub fn anotar_acao(
        &self,
        quando: i64,
        conta: i64,
        nome: &str,
        turma: Option<&str>,
        acao: &str,
        detalhe: &str,
    ) -> Result<(), String> {
        self.c()
            .execute(
                "INSERT INTO acao (quando, conta, nome, turma, acao, detalhe) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![quando, conta, nome, turma, acao, detalhe],
            )
            .map(|_| ())
            .map_err(erro)
    }

    /// As ações mais novas da turma, até `limite`.
    pub fn acoes_da_turma(&self, turma: &str, limite: i64) -> Result<Vec<Json>, String> {
        self.consulta(
            "SELECT quando, nome, acao, detalhe FROM acao WHERE turma = ?1
             ORDER BY quando DESC, id DESC LIMIT ?2",
            &[&turma, &limite],
            &["quando", "nome", "acao", "detalhe"],
        )
    }

    // ----- avisos de prazo -----------------------------------------------------------

    /// Os alunos sem entrega em atividades (de exercício, abertas, de turma não
    /// arquivada) com prazo entre `agora` e `ate`, ainda não avisados.
    pub fn prazos_para_avisar(&self, agora: i64, ate: i64) -> Result<Vec<AvisoDePrazo>, String> {
        let c = self.c();
        let mut q = c
            .prepare(
                "SELECT a.id, a.titulo, t.titulo, a.prazo, k.id, k.nome, k.email
                 FROM atividade a
                 JOIN turma t ON t.id = a.turma
                 JOIN pessoa p ON p.turma = a.turma AND p.papel = 'aluno'
                 JOIN conta k ON 'conta:' || k.id = p.usuario
                 WHERE a.exercicio IS NOT NULL
                   AND a.prazo > ?1 AND a.prazo <= ?2
                   AND (a.abre IS NULL OR a.abre <= ?1)
                   AND COALESCE(t.arquivada, 0) = 0
                   AND NOT EXISTS (SELECT 1 FROM entrega e WHERE e.atividade = a.id AND e.usuario = p.usuario)
                   AND NOT EXISTS (SELECT 1 FROM aviso_prazo v WHERE v.atividade = a.id AND v.usuario = p.usuario)
                 ORDER BY a.prazo, k.id",
            )
            .map_err(erro)?;
        let l = q
            .query_map(params![agora, ate], |r| {
                Ok(AvisoDePrazo {
                    atividade: r.get(0)?,
                    titulo: r.get(1)?,
                    turma: r.get(2)?,
                    prazo: r.get(3)?,
                    conta: r.get(4)?,
                    nome: r.get(5)?,
                    email: r.get(6)?,
                })
            })
            .map_err(erro)?;
        l.collect::<Result<Vec<_>, _>>().map_err(erro)
    }

    /// Marca o aviso como dado; `false` se ele já tinha sido dado.
    pub fn marcar_aviso(&self, atividade: i64, conta: i64, agora: i64) -> Result<bool, String> {
        self.c()
            .execute(
                "INSERT OR IGNORE INTO aviso_prazo (atividade, usuario, quando) VALUES (?1, ?2, ?3)",
                params![atividade, usuario_da_conta(conta), agora],
            )
            .map(|n| n == 1)
            .map_err(erro)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn dados_exclusao_e_avisos() {
        let b = Banco::em_memoria().unwrap();
        let ana = b
            .criar_conta("Ana", "ana@x.br", "professor", None, 1)
            .unwrap();
        let bia = b.criar_conta("Bia", "bia@x.br", "aluno", None, 1).unwrap();
        let turma = b
            .criar_turma("POO", None, None, &b.conta(ana).unwrap(), 1)
            .unwrap();
        b.entrar_na_turma(
            &turma.id,
            &b.conta(bia).unwrap(),
            "aluno",
            Some("2026001"),
            2,
        )
        .unwrap();
        b.aceitar_termos(bia, "1", 3).unwrap();
        assert_eq!(b.termos_da_conta(bia).as_deref(), Some("1"));
        assert_eq!(b.termos_da_conta(ana), None);
        b.c()
            .execute(
                "INSERT INTO atividade (turma, exercicio, titulo, prazo, nota_maxima, tentativas, aceita_atraso, desconto, criada, criador)
                 VALUES (?1, 'soma', 'Soma', 10000, 10, 0, 0, 0, 1, ?2)",
                params![turma.id, ana],
            )
            .unwrap();
        let avisos = b.prazos_para_avisar(5000, 5000 + 86_400).unwrap();
        assert_eq!(avisos.len(), 1);
        assert_eq!(
            (avisos[0].nome.as_str(), avisos[0].turma.as_str()),
            ("Bia", "POO")
        );
        assert!(b.prazos_para_avisar(20_000, 30_000).unwrap().is_empty());
        assert!(b.marcar_aviso(avisos[0].atividade, bia, 5001).unwrap());
        assert!(!b.marcar_aviso(avisos[0].atividade, bia, 5002).unwrap());
        assert!(b
            .prazos_para_avisar(5000, 5000 + 86_400)
            .unwrap()
            .is_empty());

        let d = b.dados_da_conta(bia).unwrap().escrever();
        assert!(
            d.contains("\"matricula\":\"2026001\"") && d.contains("bia@x.br"),
            "{d}"
        );
        b.anotar_acao(4, ana, "Ana", Some(&turma.id), "alunos/remover", "{}")
            .unwrap();
        assert_eq!(b.acoes_da_turma(&turma.id, 10).unwrap().len(), 1);
        assert_eq!(b.excluir_conta(bia).unwrap(), "bia@x.br");
        assert!(b.conta(bia).is_none());
        assert!(b.dados_da_conta(bia).is_err());
        let n: i64 = b
            .c()
            .query_row(
                "SELECT COUNT(*) FROM pessoa WHERE turma = ?1",
                [&turma.id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(n, 1);
    }
}
