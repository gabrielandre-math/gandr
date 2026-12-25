//! O livro de notas da turma: uma coluna por atividade, uma linha por aluno.
//!
//! A nota de cada célula é a que o corretor deu (a melhor tentativa no
//! exercício, a média das questões na prova) ou, quando o professor muda à
//! mão, a nota dele, com o motivo guardado. Cada mudança à mão fica também no
//! histórico (`nota_alterada`), com a nota de antes, a de depois, quem mudou e
//! quando.
//!
//! A média do aluno vai de 0 a 10 e pesa cada atividade pelo peso dela:
//! soma de `peso × nota / nota máxima`, dividida pela soma dos pesos, vezes 10.
//! Entram as atividades com nota e as já encerradas sem entrega (como zero);
//! uma atividade ainda aberta sem entrega não puxa a média para baixo. Peso 0
//! deixa a atividade fora da média.

use crate::atividades::{Alvo, Atividade, Momento};
use crate::banco::{erro, Banco};
use crate::json::Json;
use crate::planilha::{Aba, Valor};
use crate::turmas::usuario_da_conta;
use rusqlite::{params, OptionalExtension};
use std::collections::HashMap;

/// O tamanho do motivo de uma nota dada à mão.
pub const MOTIVO_MINIMO: usize = 3;
pub const MOTIVO_MAXIMO: usize = 300;

/// Um aluno no livro.
#[derive(Debug, Clone, PartialEq)]
pub struct AlunoDoLivro {
    pub conta: i64,
    pub usuario: String,
    pub nome: String,
    pub email: String,
    pub matricula: Option<String>,
}

/// A nota que o professor deu à mão.
#[derive(Debug, Clone, PartialEq)]
pub struct NotaManual {
    pub nota: f64,
    pub motivo: String,
    pub autor: String,
    pub quando: i64,
}

/// O que um aluno tem numa atividade.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Celula {
    /// A nota do corretor, na escala da atividade.
    pub calculada: Option<f64>,
    pub manual: Option<NotaManual>,
    pub tentativas: i64,
    pub ultima: Option<i64>,
    /// A entrega que deu a nota (no exercício: a melhor tentativa).
    pub entrega: Option<i64>,
}

impl Celula {
    /// A nota que vale: a do professor, se ele mudou, ou a do corretor.
    pub fn nota(&self) -> Option<f64> {
        self.manual.as_ref().map(|m| m.nota).or(self.calculada)
    }

    pub fn json(&self) -> Json {
        let opcional = |v: Option<f64>| v.map(Json::from).unwrap_or(Json::Nulo);
        Json::objeto()
            .com("nota", opcional(self.nota()))
            .com("calculada", opcional(self.calculada))
            .com(
                "manual",
                match &self.manual {
                    Some(m) => Json::objeto()
                        .com("nota", m.nota)
                        .com("motivo", m.motivo.as_str())
                        .com("autor", m.autor.as_str())
                        .com("quando", m.quando),
                    None => Json::Nulo,
                },
            )
            .com("tentativas", self.tentativas)
            .com("ultima", self.ultima.map(Json::from).unwrap_or(Json::Nulo))
            .com(
                "entrega",
                self.entrega.map(Json::from).unwrap_or(Json::Nulo),
            )
    }
}

/// Por aluno numa atividade: usuário, tentativas, melhor nota, última
/// entrega e o id da entrega da melhor nota.
type ResumoDoAluno = (String, i64, Option<f64>, Option<i64>, i64);

/// Arredonda em centésimos.
fn centesimos(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}

/// Se a atividade entra na média do aluno: tem peso e o aluno já tem nota
/// nela, ou ela já encerrou (sem entrega conta zero).
pub fn conta_na_media(a: &Atividade, c: &Celula, agora: i64) -> bool {
    a.peso > 0.0 && (c.nota().is_some() || a.momento(agora) == Momento::Encerrada)
}

/// A média de 0 a 10 de uma linha do livro.
pub fn media(atividades: &[Atividade], celulas: &[Celula], agora: i64) -> Option<f64> {
    let mut soma = 0.0;
    let mut pesos = 0.0;
    for (a, c) in atividades.iter().zip(celulas) {
        if !conta_na_media(a, c, agora) {
            continue;
        }
        let fracao = c
            .nota()
            .map(|n| (n / a.nota_maxima).clamp(0.0, 1.0))
            .unwrap_or(0.0);
        soma += a.peso * fracao;
        pesos += a.peso;
    }
    (pesos > 0.0).then(|| centesimos(soma / pesos * 10.0))
}

/// O livro de notas inteiro.
#[derive(Debug, Clone, PartialEq)]
pub struct Livro {
    pub titulo: String,
    pub atividades: Vec<Atividade>,
    pub alunos: Vec<AlunoDoLivro>,
    /// `celulas[aluno][atividade]`.
    pub celulas: Vec<Vec<Celula>>,
    pub agora: i64,
}

impl Livro {
    pub fn media_do_aluno(&self, i: usize) -> Option<f64> {
        media(&self.atividades, &self.celulas[i], self.agora)
    }

    /// A média da turma numa atividade, na escala dela (só quem tem nota).
    pub fn media_da_atividade(&self, k: usize) -> Option<f64> {
        let notas: Vec<f64> = self.celulas.iter().filter_map(|l| l[k].nota()).collect();
        (!notas.is_empty()).then(|| centesimos(notas.iter().sum::<f64>() / notas.len() as f64))
    }

    /// A média das médias dos alunos, de 0 a 10.
    pub fn media_da_turma(&self) -> Option<f64> {
        let v: Vec<f64> = (0..self.alunos.len())
            .filter_map(|i| self.media_do_aluno(i))
            .collect();
        (!v.is_empty()).then(|| centesimos(v.iter().sum::<f64>() / v.len() as f64))
    }

    pub fn linha_do_aluno(&self, conta: i64) -> Option<usize> {
        self.alunos.iter().position(|a| a.conta == conta)
    }

    pub fn json(&self) -> Json {
        let opcional = |v: Option<f64>| v.map(Json::from).unwrap_or(Json::Nulo);
        let atividades: Vec<Json> = self
            .atividades
            .iter()
            .enumerate()
            .map(|(k, a)| {
                a.json()
                    .com("momento", momento(a, self.agora))
                    .com("media", opcional(self.media_da_atividade(k)))
            })
            .collect();
        let alunos: Vec<Json> = self
            .alunos
            .iter()
            .enumerate()
            .map(|(i, a)| {
                Json::objeto()
                    .com("conta", a.conta)
                    .com("nome", a.nome.as_str())
                    .com("email", a.email.as_str())
                    .com(
                        "matricula",
                        a.matricula.as_deref().map(Json::from).unwrap_or(Json::Nulo),
                    )
                    .com("media", opcional(self.media_do_aluno(i)))
            })
            .collect();
        let celulas: Vec<Json> = self
            .celulas
            .iter()
            .map(|l| Json::Lista(l.iter().map(Celula::json).collect()))
            .collect();
        Json::objeto()
            .com("atividades", Json::Lista(atividades))
            .com("alunos", Json::Lista(alunos))
            .com("celulas", Json::Lista(celulas))
            .com("media", opcional(self.media_da_turma()))
            .com("agora", self.agora)
    }

    /// O que o aluno vê das próprias notas.
    pub fn json_do_aluno(&self, i: usize) -> Json {
        let opcional = |v: Option<f64>| v.map(Json::from).unwrap_or(Json::Nulo);
        let notas: Vec<Json> = self
            .atividades
            .iter()
            .zip(&self.celulas[i])
            .map(|(a, c)| {
                Json::objeto()
                    .com("atividade", a.id)
                    .com("titulo", a.titulo.as_str())
                    .com("tipo", a.tipo())
                    .com("nota_maxima", a.nota_maxima)
                    .com("peso", a.peso)
                    .com("prazo", a.prazo.map(Json::from).unwrap_or(Json::Nulo))
                    .com("momento", momento(a, self.agora))
                    .com("nota", opcional(c.nota()))
                    .com("calculada", opcional(c.calculada))
                    .com(
                        "motivo",
                        c.manual
                            .as_ref()
                            .map(|m| Json::from(m.motivo.as_str()))
                            .unwrap_or(Json::Nulo),
                    )
                    .com("tentativas", c.tentativas)
                    .com("na_media", conta_na_media(a, c, self.agora))
            })
            .collect();
        Json::objeto()
            .com("media", opcional(self.media_do_aluno(i)))
            .com("notas", Json::Lista(notas))
    }

    fn cabecalho(&self) -> Vec<String> {
        let mut v = vec!["Aluno".to_string(), "E-mail".into(), "Matrícula".into()];
        for a in &self.atividades {
            v.push(format!(
                "{} (peso {}, de {})",
                a.titulo,
                numero_br(a.peso),
                numero_br(a.nota_maxima)
            ));
        }
        v.push("Média de 0 a 10".into());
        v
    }

    /// A planilha separada por ponto e vírgula, como o Excel em pt-BR abre.
    pub fn csv(&self) -> String {
        let mut s = String::from("\u{feff}");
        s.push_str(
            &self
                .cabecalho()
                .iter()
                .map(|c| campo_csv(c))
                .collect::<Vec<_>>()
                .join(";"),
        );
        s.push('\n');
        let num = |n: Option<f64>| n.map(numero_br).unwrap_or_default();
        for (i, a) in self.alunos.iter().enumerate() {
            let mut linha = vec![
                campo_csv(&a.nome),
                campo_csv(&a.email),
                campo_csv(a.matricula.as_deref().unwrap_or("")),
            ];
            linha.extend(self.celulas[i].iter().map(|c| num(c.nota())));
            linha.push(num(self.media_do_aluno(i)));
            s.push_str(&linha.join(";"));
            s.push('\n');
        }
        let mut fim = vec!["Média da turma".to_string(), String::new(), String::new()];
        fim.extend((0..self.atividades.len()).map(|k| num(self.media_da_atividade(k))));
        fim.push(num(self.media_da_turma()));
        s.push_str(&fim.join(";"));
        s.push('\n');
        s
    }

    /// As abas da planilha `.xlsx`: as notas e as notas mudadas à mão.
    pub fn abas(&self, alteracoes: &[Alteracao]) -> Vec<Aba> {
        let mut linhas: Vec<Vec<Valor>> =
            vec![self.cabecalho().into_iter().map(Valor::Texto).collect()];
        for (i, a) in self.alunos.iter().enumerate() {
            let mut l: Vec<Valor> = vec![
                a.nome.as_str().into(),
                a.email.as_str().into(),
                a.matricula
                    .clone()
                    .map(Valor::Texto)
                    .unwrap_or(Valor::Vazio),
            ];
            l.extend(self.celulas[i].iter().map(|c| Valor::from(c.nota())));
            l.push(self.media_do_aluno(i).into());
            linhas.push(l);
        }
        let mut fim: Vec<Valor> = vec!["Média da turma".into(), Valor::Vazio, Valor::Vazio];
        fim.extend((0..self.atividades.len()).map(|k| Valor::from(self.media_da_atividade(k))));
        fim.push(self.media_da_turma().into());
        linhas.push(fim);
        let mut larguras = vec![28.0, 30.0, 14.0];
        larguras.extend(
            self.atividades
                .iter()
                .map(|a| (a.titulo.chars().count() as f64 + 16.0).clamp(14.0, 40.0)),
        );
        larguras.push(16.0);
        let mut historico: Vec<Vec<Valor>> = vec![vec![
            "Quando (UTC)".into(),
            "Aluno".into(),
            "Atividade".into(),
            "Antes".into(),
            "Depois".into(),
            "Motivo".into(),
            "Quem mudou".into(),
        ]];
        for x in alteracoes {
            historico.push(vec![
                crate::tempo::iso8601(x.quando)
                    .replace('T', " ")
                    .trim_end_matches('Z')
                    .to_string()
                    .into(),
                x.aluno.as_str().into(),
                x.titulo.as_str().into(),
                x.antes.into(),
                x.depois.into(),
                x.motivo.as_str().into(),
                x.autor.as_str().into(),
            ]);
        }
        vec![
            Aba {
                nome: "Notas".into(),
                linhas,
                larguras,
            },
            Aba {
                nome: "Notas alteradas pelo professor".into(),
                linhas: historico,
                larguras: vec![18.0, 28.0, 28.0, 10.0, 10.0, 50.0, 24.0],
            },
        ]
    }
}

/// Como a atividade está agora, no nome que a tela usa.
pub fn momento(a: &Atividade, agora: i64) -> &'static str {
    match a.momento(agora) {
        Momento::AntesDeAbrir => "antes",
        Momento::NoPrazo => "no_prazo",
        Momento::Atrasada => "atrasada",
        Momento::Encerrada => "encerrada",
    }
}

/// Uma mudança de nota à mão, no histórico.
#[derive(Debug, Clone, PartialEq)]
pub struct Alteracao {
    pub atividade: i64,
    pub titulo: String,
    pub usuario: String,
    pub aluno: String,
    /// Sem valor: a nota do corretor (ou nenhuma).
    pub antes: Option<f64>,
    /// Sem valor: voltou para a nota do corretor.
    pub depois: Option<f64>,
    pub motivo: String,
    pub autor: String,
    pub quando: i64,
}

impl Alteracao {
    pub fn json(&self) -> Json {
        let opcional = |v: Option<f64>| v.map(Json::from).unwrap_or(Json::Nulo);
        Json::objeto()
            .com("atividade", self.atividade)
            .com("titulo", self.titulo.as_str())
            .com("usuario", self.usuario.as_str())
            .com("aluno", self.aluno.as_str())
            .com("antes", opcional(self.antes))
            .com("depois", opcional(self.depois))
            .com("motivo", self.motivo.as_str())
            .com("autor", self.autor.as_str())
            .com("quando", self.quando)
    }
}

/// Um número com vírgula e no máximo duas casas: `7,5`, `10`.
pub fn numero_br(x: f64) -> String {
    let t = format!("{:.2}", x);
    let t = t.trim_end_matches('0').trim_end_matches('.');
    t.replace('.', ",")
}

pub fn campo_csv(t: &str) -> String {
    if t.contains([';', '"', '\n']) {
        format!("\"{}\"", t.replace('"', "\"\""))
    } else {
        t.to_string()
    }
}

/// Confere o motivo de uma nota dada à mão.
pub fn validar_motivo(motivo: &str) -> Result<String, String> {
    let m = motivo.trim();
    let n = m.chars().count();
    if n < MOTIVO_MINIMO {
        return Err("escreva o motivo da mudança (fica guardado com a nota)".into());
    }
    if n > MOTIVO_MAXIMO {
        return Err(format!("o motivo passa de {MOTIVO_MAXIMO} caracteres"));
    }
    Ok(m.to_string())
}

impl Banco {
    /// O livro de notas da turma, com os alunos de hoje.
    pub fn livro_de_notas(&self, turma: &str, agora: i64) -> Livro {
        let atividades = self.atividades_da_turma(turma);
        let alunos: Vec<AlunoDoLivro> = self
            .membros(turma)
            .into_iter()
            .filter(|m| m.papel == "aluno")
            .map(|m| AlunoDoLivro {
                usuario: usuario_da_conta(m.conta.id),
                conta: m.conta.id,
                nome: m.conta.nome,
                email: m.conta.email,
                matricula: m.matricula,
            })
            .collect();
        let linha: HashMap<&str, usize> = alunos
            .iter()
            .enumerate()
            .map(|(i, a)| (a.usuario.as_str(), i))
            .collect();
        let mut celulas = vec![vec![Celula::default(); atividades.len()]; alunos.len()];
        for (k, a) in atividades.iter().enumerate() {
            match &a.alvo {
                Alvo::Exercicio(_) => {
                    for (usuario, tentativas, nota, ultima, entrega) in self.resumo_por_aluno(a.id)
                    {
                        if let Some(&i) = linha.get(usuario.as_str()) {
                            let c = &mut celulas[i][k];
                            c.tentativas = tentativas;
                            c.calculada = nota;
                            c.ultima = ultima;
                            c.entrega = Some(entrega);
                        }
                    }
                }
                Alvo::Prova(_) => {
                    for (i, al) in alunos.iter().enumerate() {
                        let s = self.situacao(a, &al.usuario);
                        let c = &mut celulas[i][k];
                        c.tentativas = s.tentativas;
                        c.calculada = s.nota;
                        c.ultima = s.ultima;
                    }
                }
            }
            for (usuario, manual) in self.notas_manuais(a.id) {
                if let Some(&i) = linha.get(usuario.as_str()) {
                    celulas[i][k].manual = Some(manual);
                }
            }
        }
        Livro {
            titulo: self.titulo_da_turma(turma).unwrap_or_default(),
            atividades,
            alunos,
            celulas,
            agora,
        }
    }

    /// Por aluno, numa atividade de exercício: tentativas, melhor nota, a
    /// última entrega e o id da entrega que deu a melhor nota.
    fn resumo_por_aluno(&self, atividade: i64) -> Vec<ResumoDoAluno> {
        let c = self.c();
        let Ok(mut q) = c.prepare(
            "SELECT usuario, n, melhor, ultima, id FROM (
                 SELECT usuario, id,
                        COUNT(*) OVER w AS n,
                        MAX(nota_final) OVER w AS melhor,
                        MAX(quando) OVER w AS ultima,
                        ROW_NUMBER() OVER (PARTITION BY usuario
                            ORDER BY nota_final DESC, quando DESC, id DESC) AS ordem
                 FROM entrega WHERE atividade = ?1
                 WINDOW w AS (PARTITION BY usuario))
             WHERE ordem = 1",
        ) else {
            return Vec::new();
        };
        q.query_map([atividade], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
        })
        .map(|v| v.filter_map(Result::ok).collect())
        .unwrap_or_default()
    }

    fn notas_manuais(&self, atividade: i64) -> Vec<(String, NotaManual)> {
        let c = self.c();
        let Ok(mut q) = c.prepare(
            "SELECT usuario, nota, motivo, autor, quando FROM nota_manual WHERE atividade = ?1",
        ) else {
            return Vec::new();
        };
        q.query_map([atividade], |r| {
            Ok((
                r.get(0)?,
                NotaManual {
                    nota: r.get(1)?,
                    motivo: r.get(2)?,
                    autor: r.get(3)?,
                    quando: r.get(4)?,
                },
            ))
        })
        .map(|v| v.filter_map(Result::ok).collect())
        .unwrap_or_default()
    }

    /// Dá a nota à mão (`Some`) ou volta para a nota do corretor (`None`),
    /// guardando o motivo e a mudança no histórico.
    pub fn dar_nota(
        &self,
        a: &Atividade,
        usuario: &str,
        nota: Option<f64>,
        motivo: &str,
        autor: &str,
        agora: i64,
    ) -> Result<(), String> {
        let motivo = validar_motivo(motivo)?;
        if let Some(n) = nota {
            if !(n.is_finite() && (0.0..=a.nota_maxima).contains(&n)) {
                return Err(format!(
                    "a nota vai de 0 a {} nesta atividade",
                    numero_br(a.nota_maxima)
                ));
            }
        }
        let nota = nota.map(centesimos);
        let antes: Option<f64> = self
            .c()
            .query_row(
                "SELECT nota FROM nota_manual WHERE atividade = ?1 AND usuario = ?2",
                params![a.id, usuario],
                |r| r.get(0),
            )
            .optional()
            .map_err(erro)?;
        let antes = antes.or_else(|| self.situacao(a, usuario).nota);
        let mut c = self.c();
        let t = c.transaction().map_err(erro)?;
        match nota {
            Some(n) => t.execute(
                "INSERT INTO nota_manual (atividade, usuario, nota, motivo, autor, quando)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT (atividade, usuario) DO UPDATE SET
                     nota = excluded.nota, motivo = excluded.motivo,
                     autor = excluded.autor, quando = excluded.quando",
                params![a.id, usuario, n, motivo, autor, agora],
            ),
            None => t.execute(
                "DELETE FROM nota_manual WHERE atividade = ?1 AND usuario = ?2",
                params![a.id, usuario],
            ),
        }
        .map_err(erro)?;
        t.execute(
            "INSERT INTO nota_alterada (atividade, usuario, antes, depois, motivo, autor, quando)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![a.id, usuario, antes, nota, motivo, autor, agora],
        )
        .map_err(erro)?;
        t.commit().map_err(erro)
    }

    /// As mudanças de nota à mão na turma, das mais novas para as mais velhas.
    pub fn alteracoes_de_nota(&self, turma: &str) -> Vec<Alteracao> {
        let c = self.c();
        let Ok(mut q) = c.prepare(
            "SELECT x.atividade, a.titulo, x.usuario, IFNULL(c.nome, x.usuario), x.antes,
                    x.depois, x.motivo, x.autor, x.quando
             FROM nota_alterada x JOIN atividade a ON a.id = x.atividade
             LEFT JOIN conta c ON x.usuario = 'conta:' || c.id
             WHERE a.turma = ?1 ORDER BY x.quando DESC, x.id DESC",
        ) else {
            return Vec::new();
        };
        q.query_map([turma], |r| {
            Ok(Alteracao {
                atividade: r.get(0)?,
                titulo: r.get(1)?,
                usuario: r.get(2)?,
                aluno: r.get(3)?,
                antes: r.get(4)?,
                depois: r.get(5)?,
                motivo: r.get(6)?,
                autor: r.get(7)?,
                quando: r.get(8)?,
            })
        })
        .map(|v| v.filter_map(Result::ok).collect())
        .unwrap_or_default()
    }

    /// As entregas do aluno na turma, sem o código (para a lista).
    pub fn minhas_entregas(&self, turma: &str, usuario: &str) -> Vec<Json> {
        self.consulta(
            "SELECT e.id, e.exercicio, e.quando, e.nota, e.maximo, e.resumo, e.atividade,
                    e.nota_final, a.titulo, a.nota_maxima, e.prova
             FROM entrega e LEFT JOIN atividade a ON a.id = e.atividade
             WHERE e.turma = ?1 AND e.usuario = ?2 ORDER BY e.quando DESC, e.id DESC",
            &[&turma, &usuario],
            &[
                "id",
                "exercicio",
                "quando",
                "nota",
                "maximo",
                "resumo",
                "atividade",
                "nota_final",
                "titulo",
                "nota_maxima",
                "prova",
            ],
        )
        .unwrap_or_default()
    }

    /// Uma entrega com o código, só se for da turma (e do aluno, quando dado).
    pub fn entrega_com_codigo(&self, turma: &str, id: i64, usuario: Option<&str>) -> Option<Json> {
        let mut v = self
            .consulta(
                "SELECT id, usuario, exercicio, quando, codigo, nota, maximo, resumo, atividade
                 FROM entrega WHERE turma = ?1 AND id = ?2",
                &[&turma, &id],
                &[
                    "id",
                    "usuario",
                    "exercicio",
                    "quando",
                    "codigo",
                    "nota",
                    "maximo",
                    "resumo",
                    "atividade",
                ],
            )
            .ok()?;
        let e = v.pop()?;
        match usuario {
            Some(u) if e.obter("usuario").and_then(Json::texto) != Some(u) => None,
            _ => Some(e),
        }
    }

    /// Todas as entregas da turma, com o código e a correção (para o backup).
    pub fn entregas_da_turma(&self, turma: &str) -> Vec<Json> {
        self.consulta(
            "SELECT id, usuario, exercicio, quando, codigo, nota, maximo, resumo, detalhes,
                    prova, atividade, nota_final
             FROM entrega WHERE turma = ?1 ORDER BY id",
            &[&turma],
            &[
                "id",
                "usuario",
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
        )
        .unwrap_or_default()
    }

    /// Todas as dicas da turma (para o backup).
    pub fn dicas_da_turma(&self, turma: &str) -> Vec<Json> {
        self.consulta(
            "SELECT id, exercicio, usuario, texto, autor, quando, lida FROM dica
             WHERE turma = ?1 ORDER BY id",
            &[&turma],
            &[
                "id",
                "exercicio",
                "usuario",
                "texto",
                "autor",
                "quando",
                "lida",
            ],
        )
        .unwrap_or_default()
    }

    /// Todas as dicas que o professor mandou ao aluno na turma, lidas ou não.
    pub fn dicas_do_aluno(&self, turma: &str, usuario: &str) -> Vec<Json> {
        self.consulta(
            "SELECT id, exercicio, texto, autor, quando, lida FROM dica
             WHERE turma = ?1 AND usuario = ?2 ORDER BY quando DESC, id DESC",
            &[&turma, &usuario],
            &["id", "exercicio", "texto", "autor", "quando", "lida"],
        )
        .unwrap_or_default()
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::banco::NovaEntrega;

    fn atividade(turma: &str, exercicio: &str, peso: f64, prazo: Option<i64>) -> Atividade {
        Atividade {
            id: 0,
            turma: turma.into(),
            alvo: Alvo::Exercicio(exercicio.into()),
            titulo: exercicio.into(),
            abre: None,
            prazo,
            nota_maxima: 10.0,
            tentativas: 0,
            aceita_atraso: false,
            desconto: 0,
            peso,
            criada: 0,
        }
    }

    #[test]
    fn media_pesa_e_conta_zero_so_no_encerrado() {
        let ativs = vec![
            atividade("t", "a", 2.0, Some(100)),
            atividade("t", "b", 1.0, Some(100)),
            atividade("t", "c", 1.0, Some(1000)),
            atividade("t", "d", 0.0, Some(100)),
        ];
        let com = |n: f64| Celula {
            calculada: Some(n),
            ..Celula::default()
        };
        // a = 8 (peso 2), b sem entrega e encerrada (0, peso 1), c aberta sem
        // entrega (fora), d com peso 0 (fora)
        let linha = vec![com(8.0), Celula::default(), Celula::default(), com(10.0)];
        assert_eq!(media(&ativs, &linha, 500), Some(5.33));
        // a nota à mão vale mais que a do corretor
        let b = Celula {
            manual: Some(NotaManual {
                nota: 5.0,
                motivo: "revisão".into(),
                autor: "Prof".into(),
                quando: 1,
            }),
            ..Celula::default()
        };
        let linha = vec![com(8.0), b, Celula::default(), Celula::default()];
        assert_eq!(media(&ativs, &linha, 500), Some(7.0));
        // nada que conte: sem média
        assert_eq!(media(&ativs[2..3], &[Celula::default()], 500), None);
    }

    #[test]
    fn livro_com_nota_a_mao_e_historico() {
        let b = Banco::em_memoria().unwrap();
        let conta = |nome: &str, email: &str, papel: &str| {
            let id = b.criar_conta(nome, email, papel, None, 1).unwrap();
            b.conta(id).unwrap()
        };
        let prof = conta("Prof", "p@x.br", "professor");
        let turma = b.criar_turma("Algoritmos", None, None, &prof, 1).unwrap();
        let ana = conta("Ana", "ana@x.br", "aluno");
        let bia = conta("Bia", "bia@x.br", "aluno");
        b.entrar_na_turma(&turma.id, &ana, "aluno", None, 1)
            .unwrap();
        b.entrar_na_turma(&turma.id, &bia, "aluno", None, 1)
            .unwrap();
        let mut a = atividade(&turma.id, "soma", 1.0, None);
        a.id = b.criar_atividade(&a, prof.id, 1).unwrap();
        let d = Json::objeto();
        let ua = usuario_da_conta(ana.id);
        for (quando, nota) in [(10, 4.0), (20, 9.0), (30, 6.0)] {
            b.gravar_entrega(&NovaEntrega {
                turma: &turma.id,
                usuario: &ua,
                exercicio: "soma",
                quando,
                codigo: "escreva(1);",
                nota,
                maximo: 10.0,
                resumo: "",
                detalhes: &d,
                prova: None,
                atividade: Some(a.id),
                nota_final: Some(nota),
            })
            .unwrap();
        }
        let livro = b.livro_de_notas(&turma.id, 100);
        assert_eq!(livro.alunos.len(), 2);
        let i = livro.linha_do_aluno(ana.id).unwrap();
        let c = &livro.celulas[i][0];
        assert_eq!(
            (c.tentativas, c.calculada, c.ultima),
            (3, Some(9.0), Some(30))
        );
        let melhor = b
            .entrega_com_codigo(&turma.id, c.entrega.unwrap(), Some(&ua))
            .unwrap();
        assert_eq!(melhor.obter("nota").and_then(Json::numero), Some(9.0));
        assert!(b
            .entrega_com_codigo(&turma.id, c.entrega.unwrap(), Some("conta:999"))
            .is_none());
        assert_eq!(livro.media_do_aluno(i), Some(9.0));
        assert_eq!(livro.media_da_atividade(0), Some(9.0));

        assert!(b.dar_nota(&a, &ua, Some(7.0), "", "Prof", 200).is_err());
        assert!(b
            .dar_nota(&a, &ua, Some(11.0), "revisão", "Prof", 200)
            .is_err());
        b.dar_nota(&a, &ua, Some(7.5), "copiou o colega", "Prof", 200)
            .unwrap();
        let livro = b.livro_de_notas(&turma.id, 300);
        let c = &livro.celulas[i][0];
        assert_eq!(c.nota(), Some(7.5));
        assert_eq!(c.calculada, Some(9.0));
        assert_eq!(c.manual.as_ref().unwrap().motivo, "copiou o colega");
        b.dar_nota(&a, &ua, None, "revisei de novo", "Prof", 400)
            .unwrap();
        let h = b.alteracoes_de_nota(&turma.id);
        assert_eq!(h.len(), 2);
        assert_eq!((h[0].antes, h[0].depois), (Some(7.5), None));
        assert_eq!((h[1].antes, h[1].depois), (Some(9.0), Some(7.5)));
        assert_eq!(h[1].aluno, "Ana");
        assert_eq!(
            b.livro_de_notas(&turma.id, 500).celulas[i][0].nota(),
            Some(9.0)
        );

        let csv = b.livro_de_notas(&turma.id, 500).csv();
        assert!(csv.contains("soma (peso 1, de 10)"), "{csv}");
        assert!(csv.contains("Ana;ana@x.br;;9;9"), "{csv}");
        assert!(csv.contains("Bia;bia@x.br;;;"), "{csv}");
        assert!(csv.trim_end().ends_with("Média da turma;;;9;9"), "{csv}");

        let entregas = b.minhas_entregas(&turma.id, &ua);
        assert_eq!(entregas.len(), 3);
        assert!(entregas[0].obter("codigo").is_none());
    }
}
