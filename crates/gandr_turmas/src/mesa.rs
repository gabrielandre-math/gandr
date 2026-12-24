//! A mesa do professor: o que o painel junta para mostrar a turma de uma vez.
//!
//! - [`Banco::mesa`]: a grade aluno por atividade com a situação de cada
//!   célula (completa, parcial, a avaliar, travou, abriu, faltou...) e o que
//!   precisa do professor agora;
//! - [`Banco::erros_da_turma`]: os erros de todas as atividades, juntados pela
//!   mensagem, com quem caiu em cada um e quem ainda não resolveu;
//! - [`Banco::fila_de_correcao`]: as entregas de uma atividade, aluno por
//!   aluno, para corrigir em sequência;
//! - os comentários que o professor guarda para usar de novo.

use std::collections::HashMap;

use rusqlite::params;

use crate::atividades::{Alvo, Atividade, Momento};
use crate::banco::{erro, Banco};
use crate::json::Json;

/// O texto que o corretor põe nas observações quando falta um critério à mão.
pub const FALTA_AVALIAR: &str = "falta avaliar à mão";

/// Quantas vezes o aluno precisa errar sem entregar para contar como travado.
const ERROS_PARA_TRAVAR: i64 = 2;

/// Os comentários guardados por professor.
pub const COMENTARIOS_MAXIMO: usize = 200;
pub const COMENTARIO_TAMANHO: usize = 300;

/// Uma entrega como a mesa precisa: de quem, de qual atividade e se falta
/// avaliar algo à mão.
struct EntregaCurta {
    id: i64,
    usuario: String,
    atividade: Option<i64>,
    prova: Option<i64>,
    exercicio: String,
    quando: i64,
    falta_avaliar: bool,
}

/// Por aluno e exercício: vezes, código do último erro, linha e quando.
type ErroDoAluno = (i64, String, Option<i64>, i64);
/// Por prova e aluno: começou, terminou, colagens e saídas.
type ProvaComecada = (i64, Option<i64>, i64, i64);

impl Banco {
    fn entregas_curtas(&self, turma: &str) -> Vec<EntregaCurta> {
        let c = self.c();
        let Ok(mut q) = c.prepare(
            "SELECT id, usuario, atividade, prova, exercicio, quando,
                    instr(IFNULL(detalhes, ''), ?2) > 0
             FROM entrega WHERE turma = ?1 ORDER BY quando, id",
        ) else {
            return Vec::new();
        };
        q.query_map(params![turma, FALTA_AVALIAR], |r| {
            Ok(EntregaCurta {
                id: r.get(0)?,
                usuario: r.get(1)?,
                atividade: r.get(2)?,
                prova: r.get(3)?,
                exercicio: r.get(4)?,
                quando: r.get(5)?,
                falta_avaliar: r.get(6)?,
            })
        })
        .map(|v| v.filter_map(Result::ok).collect())
        .unwrap_or_default()
    }

    /// Por aluno e exercício: os erros ao rodar (quantos, o último código, a
    /// linha e quando).
    fn erros_por_aluno(&self, turma: &str) -> HashMap<(String, String), ErroDoAluno> {
        let c = self.c();
        let mut m = HashMap::new();
        let Ok(mut q) = c.prepare(
            "SELECT usuario, exercicio, erro, linha, quando FROM evento
             WHERE turma = ?1 AND erro IS NOT NULL ORDER BY quando, id",
        ) else {
            return m;
        };
        let linhas = q.query_map([turma], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, Option<i64>>(3)?,
                r.get::<_, i64>(4)?,
            ))
        });
        if let Ok(linhas) = linhas {
            for (u, ex, codigo, linha, quando) in linhas.flatten() {
                let e = m.entry((u, ex)).or_insert((0, String::new(), None, 0));
                e.0 += 1;
                e.1 = codigo;
                e.2 = linha;
                e.3 = quando;
            }
        }
        m
    }

    fn aberturas(&self, turma: &str) -> HashMap<(String, String), i64> {
        let c = self.c();
        let Ok(mut q) =
            c.prepare("SELECT usuario, exercicio, ultima FROM abertura WHERE turma = ?1")
        else {
            return HashMap::new();
        };
        q.query_map([turma], |r| Ok(((r.get(0)?, r.get(1)?), r.get(2)?)))
            .map(|v| v.filter_map(Result::ok).collect())
            .unwrap_or_default()
    }

    /// Quem começou e quem terminou cada prova: (prova, usuario) → terminou.
    fn provas_comecadas(&self, turma: &str) -> HashMap<(i64, String), ProvaComecada> {
        let c = self.c();
        let Ok(mut q) = c.prepare(
            "SELECT a.prova, a.usuario, a.comecou, a.terminou, a.colagens, a.saidas
             FROM prova_aluno a JOIN prova p ON p.id = a.prova WHERE p.turma = ?1",
        ) else {
            return HashMap::new();
        };
        q.query_map([turma], |r| {
            Ok((
                (r.get(0)?, r.get(1)?),
                (r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?),
            ))
        })
        .map(|v| v.filter_map(Result::ok).collect())
        .unwrap_or_default()
    }

    fn vistos(&self, turma: &str) -> HashMap<String, i64> {
        let c = self.c();
        let Ok(mut q) =
            c.prepare("SELECT usuario, visto FROM pessoa WHERE turma = ?1 AND visto IS NOT NULL")
        else {
            return HashMap::new();
        };
        q.query_map([turma], |r| Ok((r.get(0)?, r.get(1)?)))
            .map(|v| v.filter_map(Result::ok).collect())
            .unwrap_or_default()
    }

    /// A mesa da turma: o livro de notas com a situação de cada célula e o
    /// que espera pelo professor.
    pub fn mesa(&self, turma: &str, agora: i64) -> Json {
        let livro = self.livro_de_notas(turma, agora);
        let entregas = self.entregas_curtas(turma);
        let erros = self.erros_por_aluno(turma);
        let aberturas = self.aberturas(turma);
        let provas = self.provas_comecadas(turma);
        let vistos = self.vistos(turma);
        let mut fim_da_prova: HashMap<i64, (i64, i64)> = HashMap::new();
        for a in &livro.atividades {
            if let Alvo::Prova(id) = a.alvo {
                if let Ok(Some(p)) = self.prova(id) {
                    fim_da_prova.insert(id, (p.inicio, p.fim));
                }
            }
        }
        // as entregas que ainda esperam o critério à mão, por atividade e aluno
        let mut a_avaliar: HashMap<(i64, String), &EntregaCurta> = HashMap::new();
        for e in &entregas {
            let Some(k) = e.atividade.or_else(|| {
                e.prova.and_then(|p| {
                    livro
                        .atividades
                        .iter()
                        .find(|a| a.alvo == Alvo::Prova(p))
                        .map(|a| a.id)
                })
            }) else {
                continue;
            };
            if e.falta_avaliar {
                a_avaliar.insert((k, e.usuario.clone()), e);
            }
        }
        let mut estados = Vec::with_capacity(livro.alunos.len());
        let mut pend_avaliar = Vec::new();
        let mut pend_travados = Vec::new();
        for (i, al) in livro.alunos.iter().enumerate() {
            let mut linha = Vec::with_capacity(livro.atividades.len());
            for (k, a) in livro.atividades.iter().enumerate() {
                let c = &livro.celulas[i][k];
                let nota = c.manual.as_ref().map(|m| m.nota).or(c.calculada);
                let completa = nota.is_some_and(|n| n + 1e-9 >= a.nota_maxima);
                let avaliar =
                    c.manual.is_none() && a_avaliar.contains_key(&(a.id, al.usuario.clone()));
                let mut erro_json = Json::Nulo;
                let estado: &str = match &a.alvo {
                    Alvo::Exercicio(ex) => {
                        let errou = erros.get(&(al.usuario.clone(), ex.clone()));
                        if let Some((vezes, codigo, linha_erro, quando)) = errou {
                            erro_json = Json::objeto()
                                .com("codigo", codigo.as_str())
                                .com(
                                    "titulo",
                                    gandr_diagnosticos::titulo_do_codigo(codigo).unwrap_or(""),
                                )
                                .com("vezes", *vezes)
                                .com("linha", linha_erro.map(Json::from).unwrap_or(Json::Nulo))
                                .com("quando", *quando);
                        }
                        if c.tentativas > 0 {
                            if avaliar {
                                "avaliar"
                            } else if completa {
                                "completa"
                            } else {
                                "parcial"
                            }
                        } else if errou.is_some_and(|e| e.0 >= ERROS_PARA_TRAVAR) {
                            "travou"
                        } else if aberturas.contains_key(&(al.usuario.clone(), ex.clone())) {
                            "abriu"
                        } else {
                            match a.momento(agora) {
                                Momento::AntesDeAbrir => "fechada",
                                Momento::Encerrada | Momento::Atrasada => "faltou",
                                Momento::NoPrazo => "nao_abriu",
                            }
                        }
                    }
                    Alvo::Prova(id) => {
                        let comecou = provas.get(&(*id, al.usuario.clone()));
                        let (inicio, fim) = fim_da_prova.get(id).copied().unwrap_or((0, 0));
                        if let Some((_, _, colagens, saidas)) = comecou {
                            if colagens + saidas > 0 {
                                erro_json = Json::objeto()
                                    .com("colagens", *colagens)
                                    .com("saidas", *saidas);
                            }
                        }
                        if c.tentativas > 0 || comecou.is_some_and(|x| x.1.is_some()) {
                            if avaliar {
                                "avaliar"
                            } else if completa {
                                "completa"
                            } else {
                                "parcial"
                            }
                        } else if comecou.is_some() && agora < fim {
                            "fazendo"
                        } else if agora >= fim && fim > 0 {
                            "faltou"
                        } else if agora < inicio {
                            "fechada"
                        } else {
                            "nao_abriu"
                        }
                    }
                };
                let atrasada = matches!(a.alvo, Alvo::Exercicio(_))
                    && a.prazo.is_some_and(|p| c.ultima.is_some_and(|u| u > p));
                if estado == "avaliar" {
                    if let Some(e) = a_avaliar.get(&(a.id, al.usuario.clone())) {
                        pend_avaliar.push((
                            e.quando,
                            Json::objeto()
                                .com("atividade", a.id)
                                .com("usuario", al.usuario.as_str())
                                .com("conta", al.conta)
                                .com("nome", al.nome.as_str())
                                .com("entrega", e.id)
                                .com("quando", e.quando),
                        ));
                    }
                }
                if estado == "travou" {
                    pend_travados.push(
                        Json::objeto()
                            .com("atividade", a.id)
                            .com("usuario", al.usuario.as_str())
                            .com("nome", al.nome.as_str())
                            .com("erro", erro_json.clone()),
                    );
                }
                linha.push(
                    Json::objeto()
                        .com("estado", estado)
                        .com("atrasada", atrasada)
                        .com("erro", erro_json),
                );
            }
            estados.push(Json::Lista(linha));
        }
        pend_avaliar.sort_by_key(|(q, _)| *q);

        // prazos dos próximos sete dias e provas acontecendo agora
        let mut prazos = Vec::new();
        let mut agora_em_prova = Vec::new();
        for (k, a) in livro.atividades.iter().enumerate() {
            let sem_entrega = (0..livro.alunos.len())
                .filter(|&i| livro.celulas[i][k].tentativas == 0)
                .count();
            match a.alvo {
                Alvo::Exercicio(_) => {
                    if let Some(p) = a.prazo {
                        if p > agora && p <= agora + 7 * 86_400 {
                            prazos.push(
                                Json::objeto()
                                    .com("atividade", a.id)
                                    .com("prazo", p)
                                    .com("sem_entrega", sem_entrega as i64),
                            );
                        }
                    }
                }
                Alvo::Prova(id) => {
                    let (inicio, fim) = fim_da_prova.get(&id).copied().unwrap_or((0, 0));
                    if inicio <= agora && agora < fim {
                        let comecaram = provas.keys().filter(|(p, _)| *p == id).count();
                        let terminaram = provas
                            .iter()
                            .filter(|((p, _), v)| *p == id && v.1.is_some())
                            .count();
                        agora_em_prova.push(
                            Json::objeto()
                                .com("atividade", a.id)
                                .com("prova", id)
                                .com("fim", fim)
                                .com("comecaram", comecaram as i64)
                                .com("terminaram", terminaram as i64),
                        );
                    }
                }
            }
        }

        let mut vis = Json::objeto();
        for (u, v) in &vistos {
            vis.inserir(u, *v);
        }
        livro
            .json()
            .com("estados", Json::Lista(estados))
            .com("vistos", vis)
            .com(
                "pendencias",
                Json::objeto()
                    .com(
                        "avaliar",
                        Json::Lista(pend_avaliar.into_iter().map(|(_, j)| j).collect()),
                    )
                    .com("travados", Json::Lista(pend_travados))
                    .com("prazos", Json::Lista(prazos))
                    .com("provas", Json::Lista(agora_em_prova)),
            )
    }

    /// Os erros de todas as atividades de exercício da turma, juntados pelo
    /// código: em quais atividades apareceram, quem teve cada um e quem ainda
    /// não resolveu (resolver é tirar a nota cheia na atividade onde errou).
    pub fn erros_da_turma(&self, turma: &str, agora: i64) -> Json {
        let livro = self.livro_de_notas(turma, agora);
        let nomes: HashMap<&str, (&str, i64)> = livro
            .alunos
            .iter()
            .map(|a| (a.usuario.as_str(), (a.nome.as_str(), a.conta)))
            .collect();
        let linha_do: HashMap<&str, usize> = livro
            .alunos
            .iter()
            .enumerate()
            .map(|(i, a)| (a.usuario.as_str(), i))
            .collect();
        struct AlunoNoErro {
            usuario: String,
            vezes: i64,
            quando: i64,
            linha: Option<i64>,
            /// (atividade, exercicio, resolveu)
            onde: Vec<(i64, String, bool)>,
        }
        struct Grupo {
            codigo: String,
            vezes: i64,
            quando: i64,
            atividades: Vec<(i64, String, String, usize)>,
            alunos: Vec<AlunoNoErro>,
        }
        let mut grupos: Vec<Grupo> = Vec::new();
        for (k, a) in livro.atividades.iter().enumerate() {
            let Alvo::Exercicio(ex) = &a.alvo else {
                continue;
            };
            let linhas: Vec<(String, String, i64, i64, Option<i64>)> = {
                let c = self.c();
                let Ok(mut q) = c.prepare(
                    "SELECT erro, usuario, COUNT(*), MAX(quando), MAX(linha) FROM evento
                     WHERE turma = ?1 AND exercicio = ?2 AND erro IS NOT NULL
                     GROUP BY erro, usuario",
                ) else {
                    continue;
                };
                q.query_map(params![turma, ex], |r| {
                    Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
                })
                .map(|v| v.filter_map(Result::ok).collect())
                .unwrap_or_default()
            };
            for (codigo, usuario, vezes, quando, linha) in linhas {
                if !nomes.contains_key(usuario.as_str()) {
                    continue;
                }
                let resolveu = linha_do.get(usuario.as_str()).is_some_and(|&i| {
                    let c = &livro.celulas[i][k];
                    c.manual
                        .as_ref()
                        .map(|m| m.nota)
                        .or(c.calculada)
                        .is_some_and(|n| n + 1e-9 >= a.nota_maxima)
                });
                let g = match grupos.iter().position(|g| g.codigo == codigo) {
                    Some(i) => &mut grupos[i],
                    None => {
                        grupos.push(Grupo {
                            codigo: codigo.clone(),
                            vezes: 0,
                            quando: 0,
                            atividades: Vec::new(),
                            alunos: Vec::new(),
                        });
                        grupos.last_mut().unwrap()
                    }
                };
                g.vezes += vezes;
                g.quando = g.quando.max(quando);
                match g.atividades.iter_mut().find(|x| x.0 == a.id) {
                    Some(x) => x.3 += 1,
                    None => g.atividades.push((a.id, a.titulo.clone(), ex.clone(), 1)),
                }
                match g.alunos.iter_mut().find(|x| x.usuario == usuario) {
                    Some(x) => {
                        x.vezes += vezes;
                        x.quando = x.quando.max(quando);
                        x.linha = x.linha.or(linha);
                        x.onde.push((a.id, ex.clone(), resolveu));
                    }
                    None => g.alunos.push(AlunoNoErro {
                        usuario,
                        vezes,
                        quando,
                        linha,
                        onde: vec![(a.id, ex.clone(), resolveu)],
                    }),
                }
            }
        }
        let mut saida: Vec<(usize, usize, Json)> = grupos
            .into_iter()
            .map(|g| {
                let sem_resolver = g
                    .alunos
                    .iter()
                    .filter(|a| a.onde.iter().any(|o| !o.2))
                    .count();
                let total = g.alunos.len();
                let alunos: Vec<Json> = g
                    .alunos
                    .iter()
                    .map(|a| {
                        let (nome, conta) = nomes[a.usuario.as_str()];
                        Json::objeto()
                            .com("usuario", a.usuario.as_str())
                            .com("conta", conta)
                            .com("nome", nome)
                            .com("vezes", a.vezes)
                            .com("quando", a.quando)
                            .com("linha", a.linha.map(Json::from).unwrap_or(Json::Nulo))
                            .com("resolveu", a.onde.iter().all(|o| o.2))
                            .com(
                                "onde",
                                Json::Lista(
                                    a.onde
                                        .iter()
                                        .map(|(id, ex, r)| {
                                            Json::objeto()
                                                .com("atividade", *id)
                                                .com("exercicio", ex.as_str())
                                                .com("resolveu", *r)
                                        })
                                        .collect(),
                                ),
                            )
                    })
                    .collect();
                let atividades: Vec<Json> = g
                    .atividades
                    .iter()
                    .map(|(id, titulo, ex, n)| {
                        Json::objeto()
                            .com("atividade", *id)
                            .com("titulo", titulo.as_str())
                            .com("exercicio", ex.as_str())
                            .com("alunos", *n as i64)
                    })
                    .collect();
                (
                    sem_resolver,
                    total,
                    Json::objeto()
                        .com("codigo", g.codigo.as_str())
                        .com(
                            "titulo",
                            gandr_diagnosticos::titulo_do_codigo(&g.codigo).unwrap_or(""),
                        )
                        .com("vezes", g.vezes)
                        .com("quando", g.quando)
                        .com("sem_resolver", sem_resolver as i64)
                        .com("atividades", Json::Lista(atividades))
                        .com("alunos", Json::Lista(alunos)),
                )
            })
            .collect();
        saida.sort_by(|a, b| b.1.cmp(&a.1).then(b.0.cmp(&a.0)));
        Json::objeto().com("alunos", livro.alunos.len() as i64).com(
            "erros",
            Json::Lista(saida.into_iter().map(|(_, _, j)| j).collect()),
        )
    }

    /// As entregas de uma atividade, por aluno, da mais nova para a mais
    /// antiga, com a nota que vale e o que falta avaliar.
    pub fn fila_de_correcao(&self, turma: &str, atividade: &Atividade, agora: i64) -> Json {
        let livro = self.livro_de_notas(turma, agora);
        let Some(k) = livro.atividades.iter().position(|a| a.id == atividade.id) else {
            return Json::objeto().com("alunos", Json::Lista(vec![]));
        };
        let prova = match atividade.alvo {
            Alvo::Prova(id) => Some(id),
            Alvo::Exercicio(_) => None,
        };
        let entregas: Vec<EntregaCurta> = self
            .entregas_curtas(turma)
            .into_iter()
            .filter(|e| match prova {
                Some(p) => e.prova == Some(p),
                None => e.atividade == Some(atividade.id),
            })
            .collect();
        let mut alunos = Vec::new();
        for (i, al) in livro.alunos.iter().enumerate() {
            let c = &livro.celulas[i][k];
            let minhas: Vec<&EntregaCurta> = entregas
                .iter()
                .rev()
                .filter(|e| e.usuario == al.usuario)
                .collect();
            let falta = c.manual.is_none() && minhas.iter().any(|e| e.falta_avaliar);
            let tentativas: Vec<Json> = minhas
                .iter()
                .map(|e| {
                    Json::objeto()
                        .com("id", e.id)
                        .com("quando", e.quando)
                        .com("exercicio", e.exercicio.as_str())
                        .com("falta_avaliar", e.falta_avaliar)
                })
                .collect();
            let manual = c
                .manual
                .as_ref()
                .map(|m| {
                    Json::objeto()
                        .com("nota", m.nota)
                        .com("motivo", m.motivo.as_str())
                        .com("autor", m.autor.as_str())
                        .com("quando", m.quando)
                })
                .unwrap_or(Json::Nulo);
            alunos.push(
                Json::objeto()
                    .com("usuario", al.usuario.as_str())
                    .com("conta", al.conta)
                    .com("nome", al.nome.as_str())
                    .com(
                        "matricula",
                        al.matricula
                            .as_deref()
                            .map(Json::from)
                            .unwrap_or(Json::Nulo),
                    )
                    .com(
                        "calculada",
                        c.calculada.map(Json::from).unwrap_or(Json::Nulo),
                    )
                    .com("manual", manual)
                    .com("falta_avaliar", falta)
                    .com("melhor", c.entrega.map(Json::from).unwrap_or(Json::Nulo))
                    .com("entregas", Json::Lista(tentativas)),
            );
        }
        Json::objeto()
            .com("atividade", atividade.id)
            .com("nota_maxima", atividade.nota_maxima)
            .com("alunos", Json::Lista(alunos))
    }

    /// Uma entrega com o código e a correção inteira (os testes, os erros e
    /// as observações), para a tela de correção.
    pub fn entrega_para_corrigir(&self, turma: &str, id: i64) -> Option<Json> {
        let c = self.c();
        c.query_row(
            "SELECT id, usuario, exercicio, quando, codigo, nota, maximo, resumo, detalhes,
                    prova, atividade, nota_final
             FROM entrega WHERE turma = ?1 AND id = ?2",
            params![turma, id],
            |r| {
                let detalhes: Option<String> = r.get(8)?;
                let opcional_f = |v: Option<f64>| v.map(Json::from).unwrap_or(Json::Nulo);
                let opcional_i = |v: Option<i64>| v.map(Json::from).unwrap_or(Json::Nulo);
                Ok(Json::objeto()
                    .com("id", r.get::<_, i64>(0)?)
                    .com("usuario", r.get::<_, String>(1)?)
                    .com("exercicio", r.get::<_, String>(2)?)
                    .com("quando", r.get::<_, i64>(3)?)
                    .com("codigo", r.get::<_, String>(4)?)
                    .com("nota", opcional_f(r.get(5)?))
                    .com("maximo", opcional_f(r.get(6)?))
                    .com(
                        "resumo",
                        r.get::<_, Option<String>>(7)?
                            .map(Json::from)
                            .unwrap_or(Json::Nulo),
                    )
                    .com(
                        "detalhes",
                        detalhes
                            .and_then(|d| Json::ler(&d).ok())
                            .unwrap_or(Json::Nulo),
                    )
                    .com("prova", opcional_i(r.get(9)?))
                    .com("atividade", opcional_i(r.get(10)?))
                    .com("nota_final", opcional_f(r.get(11)?)))
            },
        )
        .ok()
    }

    // ----- comentários guardados -------------------------------------------------------

    /// Os comentários guardados do professor, os mais usados primeiro.
    pub fn comentarios_guardados(&self, conta: i64) -> Result<Vec<Json>, String> {
        self.consulta(
            "SELECT id, texto, usos, usado FROM comentario_guardado WHERE conta = ?1
             ORDER BY usos DESC, IFNULL(usado, criado) DESC LIMIT 200",
            &[&conta],
            &["id", "texto", "usos", "usado"],
        )
    }

    /// Guarda um comentário (ou conta mais um uso, se o mesmo texto já está lá).
    pub fn guardar_comentario(&self, conta: i64, texto: &str, agora: i64) -> Result<i64, String> {
        let t = texto.trim();
        if t.chars().count() < 3 {
            return Err("escreva o comentário".into());
        }
        if t.chars().count() > COMENTARIO_TAMANHO {
            return Err(format!(
                "o comentário passa de {COMENTARIO_TAMANHO} caracteres"
            ));
        }
        let c = self.c();
        let existente: Option<i64> = c
            .query_row(
                "SELECT id FROM comentario_guardado WHERE conta = ?1 AND texto = ?2",
                params![conta, t],
                |r| r.get(0),
            )
            .ok();
        if let Some(id) = existente {
            return Ok(id);
        }
        let quantos: i64 = c
            .query_row(
                "SELECT COUNT(*) FROM comentario_guardado WHERE conta = ?1",
                [conta],
                |r| r.get(0),
            )
            .map_err(erro)?;
        if quantos as usize >= COMENTARIOS_MAXIMO {
            return Err(format!(
                "já são {COMENTARIOS_MAXIMO} comentários guardados; apague algum antes"
            ));
        }
        c.execute(
            "INSERT INTO comentario_guardado (conta, texto, criado) VALUES (?1, ?2, ?3)",
            params![conta, t, agora],
        )
        .map_err(erro)?;
        Ok(c.last_insert_rowid())
    }

    /// Conta um uso do comentário (os mais usados aparecem primeiro).
    pub fn usar_comentario(&self, conta: i64, id: i64, agora: i64) -> Result<(), String> {
        self.c()
            .execute(
                "UPDATE comentario_guardado SET usos = usos + 1, usado = ?3 WHERE conta = ?1 AND id = ?2",
                params![conta, id, agora],
            )
            .map_err(erro)?;
        Ok(())
    }

    pub fn apagar_comentario(&self, conta: i64, id: i64) -> Result<(), String> {
        self.c()
            .execute(
                "DELETE FROM comentario_guardado WHERE conta = ?1 AND id = ?2",
                params![conta, id],
            )
            .map_err(erro)?;
        Ok(())
    }
}

/// Os alunos sem nenhuma célula resolvida (para os testes).
#[cfg(test)]
fn sem_nada(livro: &crate::notas::Livro) -> std::collections::HashSet<String> {
    livro
        .alunos
        .iter()
        .enumerate()
        .filter(|(i, _)| livro.celulas[*i].iter().all(|c| c.tentativas == 0))
        .map(|(_, a)| a.usuario.clone())
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::banco::NovaEntrega;
    use crate::contas::Conta;

    fn banco() -> (Banco, String, Conta, Vec<Conta>) {
        let b = Banco::em_memoria().unwrap();
        let pid = b
            .criar_conta("Ana Prof", "ana@escola.br", "professor", None, 1)
            .unwrap();
        let prof = b.conta(pid).unwrap();
        let t = b.criar_turma("Algoritmos", None, None, &prof, 1).unwrap();
        let mut alunos = Vec::new();
        for (n, e) in [
            ("Bia", "bia@x.br"),
            ("Caio", "caio@x.br"),
            ("Duda", "duda@x.br"),
        ] {
            let id = b.criar_conta(n, e, "aluno", None, 1).unwrap();
            let c = b.conta(id).unwrap();
            b.entrar_na_turma(&t.id, &c, "aluno", None, 1).unwrap();
            alunos.push(c);
        }
        (b, t.id, prof, alunos)
    }

    #[test]
    fn mesa_marca_situacao_e_pendencias() {
        let (b, t, prof, alunos) = banco();
        let a = Atividade {
            id: 0,
            turma: t.clone(),
            alvo: Alvo::Exercicio("soma".into()),
            titulo: "Lista 1".into(),
            abre: Some(100),
            prazo: Some(10_000),
            nota_maxima: 10.0,
            tentativas: 0,
            aceita_atraso: false,
            desconto: 0,
            peso: 1.0,
            criada: 50,
        };
        let id = b.criar_atividade(&a, prof.id, 50).unwrap();
        let a = b.atividade(id).unwrap();
        let u = |c: &Conta| crate::turmas::usuario_da_conta(c.id);
        let detalhes_ok = Json::objeto();
        let detalhes_mao = Json::ler(r#"{"observacoes":["falta avaliar à mão: Nomes"]}"#).unwrap();
        for (c, nota, d) in [
            (&alunos[0], 10.0, &detalhes_ok),
            (&alunos[1], 8.0, &detalhes_mao),
        ] {
            b.gravar_entrega(&NovaEntrega {
                turma: &t,
                usuario: &u(c),
                exercicio: "soma",
                quando: 500,
                codigo: "escreva(1);",
                nota,
                maximo: 10.0,
                resumo: "",
                detalhes: d,
                prova: None,
                atividade: Some(a.id),
                nota_final: Some(nota),
            })
            .unwrap();
        }
        for q in [600, 610, 620] {
            b.gravar_evento(
                &t,
                &u(&alunos[2]),
                "soma",
                q,
                "execucao",
                Some("E2101"),
                Some(3),
            )
            .unwrap();
        }
        let m = b.mesa(&t, 1_000);
        let estados: Vec<String> = m
            .obter("estados")
            .and_then(Json::lista)
            .unwrap()
            .iter()
            .map(|l| {
                l.lista().unwrap()[0]
                    .obter("estado")
                    .and_then(Json::texto)
                    .unwrap()
                    .to_string()
            })
            .collect();
        assert_eq!(estados, ["completa", "avaliar", "travou"]);
        let p = m.obter("pendencias").unwrap();
        assert_eq!(p.obter("avaliar").and_then(Json::lista).unwrap().len(), 1);
        assert_eq!(p.obter("travados").and_then(Json::lista).unwrap().len(), 1);
        assert_eq!(p.obter("prazos").and_then(Json::lista).unwrap().len(), 1);

        // a nota à mão tira da fila de correção
        b.dar_nota(
            &a,
            &u(&alunos[1]),
            Some(9.0),
            "nomes bons",
            "Ana Prof",
            1_100,
        )
        .unwrap();
        let m = b.mesa(&t, 1_200);
        let p = m.obter("pendencias").unwrap();
        assert!(p.obter("avaliar").and_then(Json::lista).unwrap().is_empty());

        let fila = b.fila_de_correcao(&t, &a, 1_200);
        let fila = fila.obter("alunos").and_then(Json::lista).unwrap();
        assert_eq!(fila.len(), 3);
        assert_eq!(
            fila[1]
                .obter("entregas")
                .and_then(Json::lista)
                .unwrap()
                .len(),
            1
        );

        let erros = b.erros_da_turma(&t, 1_200);
        let g = &erros.obter("erros").and_then(Json::lista).unwrap()[0];
        assert_eq!(g.obter("codigo").and_then(Json::texto), Some("E2101"));
        assert_eq!(g.obter("sem_resolver").and_then(Json::inteiro), Some(1));
        assert_eq!(sem_nada(&b.livro_de_notas(&t, 1_200)).len(), 1);
    }

    #[test]
    fn comentarios_guardados_sem_repetir() {
        let (b, _, prof, _) = banco();
        let a = b
            .guardar_comentario(prof.id, "Confira o nome da variável.", 1)
            .unwrap();
        let c = b
            .guardar_comentario(prof.id, "  Confira o nome da variável.  ", 2)
            .unwrap();
        assert_eq!(a, c);
        b.guardar_comentario(prof.id, "Boa solução, bem legível.", 3)
            .unwrap();
        b.usar_comentario(prof.id, c, 4).unwrap();
        let l = b.comentarios_guardados(prof.id).unwrap();
        assert_eq!(l.len(), 2);
        assert_eq!(l[0].obter("usos").and_then(Json::inteiro), Some(1));
        assert!(b.guardar_comentario(prof.id, "x", 5).is_err());
        b.apagar_comentario(prof.id, c).unwrap();
        assert_eq!(b.comentarios_guardados(prof.id).unwrap().len(), 1);
    }
}
