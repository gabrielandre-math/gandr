//! As atividades das turmas: o professor publica um exercício ou uma prova
//! para a turma, com quando abre, o prazo, a nota máxima, quantas tentativas
//! o aluno tem e se aceita entrega atrasada (com quanto de desconto).
//!
//! Cada entrega do aluno guarda a atividade e a nota final dela (a nota do
//! corretor levada à nota máxima, já com o desconto do atraso). A nota da
//! atividade é a melhor das tentativas. Na prova, é a média das questões
//! (a última entrega de cada uma) levada à nota máxima.

use crate::banco::{erro, Banco, Prova};
use crate::json::Json;
use rusqlite::{params, OptionalExtension};

/// A nota máxima mais alta que uma atividade aceita.
pub const NOTA_MAXIMA_LIMITE: f64 = 1000.0;
/// O maior número de tentativas que o professor pode dar (0 é sem limite).
pub const TENTATIVAS_LIMITE: i64 = 100;
/// O maior peso de uma atividade na média (0 é fora da média).
pub const PESO_LIMITE: f64 = 100.0;

/// O que a atividade abre.
#[derive(Debug, Clone, PartialEq)]
pub enum Alvo {
    Exercicio(String),
    Prova(i64),
}

/// Uma atividade publicada para a turma.
#[derive(Debug, Clone, PartialEq)]
pub struct Atividade {
    pub id: i64,
    pub turma: String,
    pub alvo: Alvo,
    pub titulo: String,
    /// Quando abre (sem valor: já aberta).
    pub abre: Option<i64>,
    /// O prazo (sem valor: sem prazo). Na prova, é o fim da prova.
    pub prazo: Option<i64>,
    pub nota_maxima: f64,
    /// 0 é sem limite.
    pub tentativas: i64,
    pub aceita_atraso: bool,
    /// Desconto da entrega atrasada, em porcentagem da nota.
    pub desconto: i64,
    /// O peso na média da turma (0: fica fora da média).
    pub peso: f64,
    pub criada: i64,
}

/// Como uma entrega fica diante das datas da atividade.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Momento {
    AntesDeAbrir,
    NoPrazo,
    Atrasada,
    Encerrada,
}

impl Atividade {
    pub fn tipo(&self) -> &'static str {
        match self.alvo {
            Alvo::Exercicio(_) => "exercicio",
            Alvo::Prova(_) => "prova",
        }
    }

    pub fn exercicio(&self) -> Option<&str> {
        match &self.alvo {
            Alvo::Exercicio(e) => Some(e),
            Alvo::Prova(_) => None,
        }
    }

    pub fn prova(&self) -> Option<i64> {
        match self.alvo {
            Alvo::Prova(p) => Some(p),
            Alvo::Exercicio(_) => None,
        }
    }

    /// Onde `agora` cai: antes de abrir, no prazo, atrasada (aceita com
    /// desconto) ou encerrada.
    pub fn momento(&self, agora: i64) -> Momento {
        if self.abre.is_some_and(|a| agora < a) {
            return Momento::AntesDeAbrir;
        }
        match self.prazo {
            Some(p) if agora > p => {
                if self.aceita_atraso {
                    Momento::Atrasada
                } else {
                    Momento::Encerrada
                }
            }
            _ => Momento::NoPrazo,
        }
    }

    /// A nota final de uma correção: levada à nota máxima e, atrasada, com o
    /// desconto. Arredondada em centésimos.
    pub fn nota_final(&self, nota: f64, maximo: f64, atrasada: bool) -> f64 {
        let fracao = if maximo > 0.0 {
            (nota / maximo).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let mut n = fracao * self.nota_maxima;
        if atrasada {
            n *= 1.0 - self.desconto.clamp(0, 100) as f64 / 100.0;
        }
        (n * 100.0).round() / 100.0
    }

    pub fn json(&self) -> Json {
        let opcional = |v: Option<i64>| v.map(Json::from).unwrap_or(Json::Nulo);
        let mut j = Json::objeto()
            .com("id", self.id)
            .com("tipo", self.tipo())
            .com("titulo", self.titulo.as_str())
            .com("abre", opcional(self.abre))
            .com("prazo", opcional(self.prazo))
            .com("nota_maxima", self.nota_maxima)
            .com("tentativas", self.tentativas)
            .com("aceita_atraso", self.aceita_atraso)
            .com("desconto", self.desconto)
            .com("peso", self.peso)
            .com("criada", self.criada);
        j = match &self.alvo {
            Alvo::Exercicio(e) => j.com("exercicio", e.as_str()).com("prova", Json::Nulo),
            Alvo::Prova(p) => j.com("exercicio", Json::Nulo).com("prova", *p),
        };
        j
    }
}

/// O que o aluno já fez numa atividade.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Situacao {
    pub tentativas: i64,
    /// A nota da atividade (a melhor tentativa ou a média da prova).
    pub nota: Option<f64>,
    pub ultima: Option<i64>,
    /// Só na prova: se o aluno já terminou.
    pub terminou: bool,
}

impl Situacao {
    pub fn json(&self) -> Json {
        Json::objeto()
            .com("tentativas", self.tentativas)
            .com("nota", self.nota.map(Json::from).unwrap_or(Json::Nulo))
            .com("ultima", self.ultima.map(Json::from).unwrap_or(Json::Nulo))
            .com("terminou", self.terminou)
    }
}

const ATIVIDADE: &str = "SELECT id, turma, exercicio, prova, titulo, abre, prazo, nota_maxima,
    tentativas, aceita_atraso, desconto, criada, peso FROM atividade";

fn atividade_da_linha(r: &rusqlite::Row) -> rusqlite::Result<Atividade> {
    let exercicio: Option<String> = r.get(2)?;
    let prova: Option<i64> = r.get(3)?;
    let alvo = match (exercicio, prova) {
        (_, Some(p)) => Alvo::Prova(p),
        (Some(e), None) => Alvo::Exercicio(e),
        (None, None) => Alvo::Exercicio(String::new()),
    };
    Ok(Atividade {
        id: r.get(0)?,
        turma: r.get(1)?,
        alvo,
        titulo: r.get(4)?,
        abre: r.get(5)?,
        prazo: r.get(6)?,
        nota_maxima: r.get(7)?,
        tentativas: r.get(8)?,
        aceita_atraso: r.get(9)?,
        desconto: r.get(10)?,
        criada: r.get(11)?,
        peso: r.get::<_, Option<f64>>(12)?.unwrap_or(1.0),
    })
}

/// Confere os números de uma atividade antes de gravar.
pub fn validar(a: &Atividade) -> Result<(), String> {
    if a.titulo.trim().is_empty() {
        return Err("dê um título à atividade".into());
    }
    if a.titulo.chars().count() > 120 {
        return Err("o título passa de 120 caracteres".into());
    }
    if !(a.nota_maxima > 0.0 && a.nota_maxima <= NOTA_MAXIMA_LIMITE) {
        return Err(format!(
            "a nota máxima precisa ficar entre 0 e {NOTA_MAXIMA_LIMITE}"
        ));
    }
    if !(0..=TENTATIVAS_LIMITE).contains(&a.tentativas) {
        return Err(format!(
            "as tentativas vão de 0 (sem limite) a {TENTATIVAS_LIMITE}"
        ));
    }
    if !(0..=100).contains(&a.desconto) {
        return Err("o desconto do atraso vai de 0 a 100%".into());
    }
    if !(a.peso >= 0.0 && a.peso <= PESO_LIMITE) {
        return Err(format!("o peso vai de 0 (fora da média) a {PESO_LIMITE}"));
    }
    if let (Some(abre), Some(prazo)) = (a.abre, a.prazo) {
        if prazo <= abre {
            return Err("o prazo precisa vir depois da abertura".into());
        }
    }
    if let Alvo::Exercicio(e) = &a.alvo {
        if e.trim().is_empty() {
            return Err("escolha o exercício da atividade".into());
        }
    }
    Ok(())
}

impl Banco {
    pub fn criar_atividade(&self, a: &Atividade, criador: i64, agora: i64) -> Result<i64, String> {
        validar(a)?;
        let c = self.c();
        c.execute(
            "INSERT INTO atividade (turma, exercicio, prova, titulo, abre, prazo, nota_maxima,
                 tentativas, aceita_atraso, desconto, criada, criador, peso)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![
                a.turma,
                a.exercicio(),
                a.prova(),
                a.titulo.trim(),
                a.abre,
                a.prazo,
                a.nota_maxima,
                a.tentativas,
                a.aceita_atraso,
                a.desconto,
                agora,
                criador,
                a.peso
            ],
        )
        .map_err(erro)?;
        Ok(c.last_insert_rowid())
    }

    /// Cria a prova e a atividade que a abre, de uma vez.
    pub fn criar_prova_e_atividade(
        &self,
        prova: &Prova,
        a: &Atividade,
        criador: i64,
        agora: i64,
    ) -> Result<i64, String> {
        let id_prova = self.criar_prova(prova, agora)?;
        let mut a = a.clone();
        a.alvo = Alvo::Prova(id_prova);
        a.abre = Some(prova.inicio);
        a.prazo = Some(prova.fim);
        match self.criar_atividade(&a, criador, agora) {
            Ok(id) => Ok(id),
            Err(e) => {
                let _ = self
                    .c()
                    .execute("DELETE FROM prova WHERE id = ?1", [id_prova]);
                Err(e)
            }
        }
    }

    /// Muda os dados da atividade (o alvo não muda: para outro exercício,
    /// o professor cria outra atividade).
    pub fn editar_atividade(&self, a: &Atividade) -> Result<(), String> {
        validar(a)?;
        self.c()
            .execute(
                "UPDATE atividade SET titulo = ?2, abre = ?3, prazo = ?4, nota_maxima = ?5,
                     tentativas = ?6, aceita_atraso = ?7, desconto = ?8, peso = ?9
                 WHERE id = ?1",
                params![
                    a.id,
                    a.titulo.trim(),
                    a.abre,
                    a.prazo,
                    a.nota_maxima,
                    a.tentativas,
                    a.aceita_atraso,
                    a.desconto,
                    a.peso
                ],
            )
            .map_err(erro)?;
        Ok(())
    }

    /// Apaga a atividade e as notas dadas à mão nela. As entregas ficam no
    /// banco (o painel ainda as mostra por exercício); a prova de uma
    /// atividade de prova também fica.
    pub fn apagar_atividade(&self, id: i64) -> Result<bool, String> {
        let c = self.c();
        let n = c
            .execute("DELETE FROM atividade WHERE id = ?1", [id])
            .map_err(erro)?;
        c.execute(
            "UPDATE entrega SET atividade = NULL WHERE atividade = ?1",
            [id],
        )
        .map_err(erro)?;
        c.execute("DELETE FROM nota_manual WHERE atividade = ?1", [id])
            .map_err(erro)?;
        c.execute("DELETE FROM nota_alterada WHERE atividade = ?1", [id])
            .map_err(erro)?;
        Ok(n > 0)
    }

    /// Leva o início e o fim da prova às atividades que a abrem.
    pub fn datas_da_prova_nas_atividades(&self, prova: &Prova) -> Result<(), String> {
        self.c()
            .execute(
                "UPDATE atividade SET abre = ?2, prazo = ?3 WHERE prova = ?1",
                params![prova.id, prova.inicio, prova.fim],
            )
            .map_err(erro)?;
        Ok(())
    }

    pub fn atividade(&self, id: i64) -> Option<Atividade> {
        self.c()
            .query_row(
                &format!("{ATIVIDADE} WHERE id = ?1"),
                [id],
                atividade_da_linha,
            )
            .optional()
            .ok()
            .flatten()
    }

    /// As atividades da turma, das que abrem antes para as que abrem depois.
    pub fn atividades_da_turma(&self, turma: &str) -> Vec<Atividade> {
        let c = self.c();
        let Ok(mut q) = c.prepare(&format!(
            "{ATIVIDADE} WHERE turma = ?1 ORDER BY IFNULL(abre, criada), id"
        )) else {
            return Vec::new();
        };
        q.query_map([turma], atividade_da_linha)
            .map(|v| v.filter_map(Result::ok).collect())
            .unwrap_or_default()
    }

    /// As tentativas já entregues numa atividade de exercício.
    pub fn tentativas_feitas(&self, atividade: i64, usuario: &str) -> i64 {
        self.c()
            .query_row(
                "SELECT COUNT(*) FROM entrega WHERE atividade = ?1 AND usuario = ?2",
                params![atividade, usuario],
                |r| r.get(0),
            )
            .unwrap_or(0)
    }

    /// O que o aluno fez na atividade.
    pub fn situacao(&self, a: &Atividade, usuario: &str) -> Situacao {
        match &a.alvo {
            Alvo::Exercicio(_) => {
                let r: Option<(i64, Option<f64>, Option<i64>)> = self
                    .c()
                    .query_row(
                        "SELECT COUNT(*), MAX(nota_final), MAX(quando) FROM entrega
                         WHERE atividade = ?1 AND usuario = ?2",
                        params![a.id, usuario],
                        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                    )
                    .ok();
                let (tentativas, nota, ultima) = r.unwrap_or((0, None, None));
                Situacao {
                    tentativas,
                    nota,
                    ultima,
                    terminou: false,
                }
            }
            Alvo::Prova(id) => {
                let Ok(Some(prova)) = self.prova(*id) else {
                    return Situacao::default();
                };
                let notas = self.notas_da_prova(*id, usuario).unwrap_or_default();
                let ultima: Option<i64> = self
                    .c()
                    .query_row(
                        "SELECT MAX(quando) FROM entrega WHERE prova = ?1 AND usuario = ?2",
                        params![id, usuario],
                        |r| r.get(0),
                    )
                    .ok()
                    .flatten();
                let nota = (!notas.is_empty()).then(|| nota_da_prova(a, &prova, &notas));
                Situacao {
                    tentativas: notas.len() as i64,
                    nota,
                    ultima,
                    terminou: self.terminou_prova(*id, usuario),
                }
            }
        }
    }
}

/// A nota da prova: a média das questões (a última entrega de cada uma)
/// levada à nota máxima da atividade.
pub fn nota_da_prova(a: &Atividade, prova: &Prova, notas: &[(String, f64, f64)]) -> f64 {
    let soma: f64 = notas
        .iter()
        .filter(|(e, _, _)| prova.exercicios.contains(e))
        .map(|(_, n, m)| {
            if *m > 0.0 {
                (n / m).clamp(0.0, 1.0)
            } else {
                0.0
            }
        })
        .sum();
    let media = soma / prova.exercicios.len().max(1) as f64;
    (media * a.nota_maxima * 100.0).round() / 100.0
}

#[cfg(test)]
mod testes {
    use super::*;

    fn exemplo() -> Atividade {
        Atividade {
            id: 0,
            turma: "g1".into(),
            alvo: Alvo::Exercicio("soma".into()),
            titulo: "Soma".into(),
            abre: Some(100),
            prazo: Some(200),
            nota_maxima: 5.0,
            tentativas: 3,
            aceita_atraso: true,
            desconto: 20,
            peso: 1.0,
            criada: 0,
        }
    }

    #[test]
    fn momentos_e_nota_final() {
        let a = exemplo();
        assert_eq!(a.momento(50), Momento::AntesDeAbrir);
        assert_eq!(a.momento(150), Momento::NoPrazo);
        assert_eq!(a.momento(250), Momento::Atrasada);
        let mut b = a.clone();
        b.aceita_atraso = false;
        assert_eq!(b.momento(250), Momento::Encerrada);
        assert_eq!(a.nota_final(8.0, 10.0, false), 4.0);
        assert_eq!(a.nota_final(8.0, 10.0, true), 3.2);
        assert_eq!(a.nota_final(12.0, 10.0, false), 5.0);
    }

    #[test]
    fn validacao() {
        let mut a = exemplo();
        assert!(validar(&a).is_ok());
        a.prazo = Some(50);
        assert!(validar(&a).is_err());
        a.prazo = None;
        a.desconto = 120;
        assert!(validar(&a).is_err());
        a.desconto = 0;
        a.nota_maxima = 0.0;
        assert!(validar(&a).is_err());
    }

    #[test]
    fn tentativas_e_melhor_nota() {
        let b = Banco::em_memoria().unwrap();
        let mut a = exemplo();
        a.id = b.criar_atividade(&a, 1, 10).unwrap();
        let d = Json::objeto();
        for (quando, nota) in [(150, 2.0), (160, 4.5), (170, 3.0)] {
            b.gravar_entrega(&crate::banco::NovaEntrega {
                turma: "g1",
                usuario: "conta:2",
                exercicio: "soma",
                quando,
                codigo: "",
                nota,
                maximo: 5.0,
                resumo: "",
                detalhes: &d,
                prova: None,
                atividade: Some(a.id),
                nota_final: Some(nota),
            })
            .unwrap();
        }
        assert_eq!(b.tentativas_feitas(a.id, "conta:2"), 3);
        let s = b.situacao(&a, "conta:2");
        assert_eq!(s.nota, Some(4.5));
        assert_eq!(s.ultima, Some(170));
        assert!(b.apagar_atividade(a.id).unwrap());
        assert!(b.atividade(a.id).is_none());
    }
}
