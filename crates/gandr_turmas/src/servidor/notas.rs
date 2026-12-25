//! O livro de notas no painel, a exportação da turma e a área do aluno.
//!
//! No painel (`/painel/api/`, com as mesmas regras de acesso das outras
//! rotas):
//!
//! - `GET notas`: alunos x atividades, com pesos, médias e o histórico das
//!   notas dadas à mão;
//! - `POST nota` `{atividade, conta, nota, motivo}`: dá a nota à mão (de 0 à
//!   nota máxima) ou, com `nota: null`, volta para a nota do corretor; o
//!   motivo é obrigatório e fica guardado;
//! - `GET notas.csv`, `GET notas.xlsx` e `GET notas.pdf`: o livro inteiro;
//! - `GET backup`: um `.zip` com a turma, os alunos, as atividades, as
//!   provas, as notas, as dicas, todas as entregas com o código e os
//!   exercícios que a turma usa (com testes ocultos e gabarito);
//! - `GET entrega?id=`: uma entrega da turma com o código, para abrir no
//!   teste de mesa.
//!
//! Na conta do aluno (`/conta/api/`):
//!
//! - `GET turmas/{id}/minhas`: as minhas notas e a média, as minhas entregas
//!   e as dicas que o professor mandou;
//! - `GET turmas/{id}/entregas/{n}`: uma entrega minha com o código;
//! - `GET prazos`: as atividades abertas das minhas turmas, do prazo mais
//!   perto para o mais longe.

use super::*;
use crate::atividades::{Alvo, Momento};
use crate::notas::{numero_br, Livro};
use crate::planilha;
use crate::turmas::usuario_da_conta;

impl Servidor {
    pub(super) fn n_notas(&self, b: &Banco, turma: &str) -> Json {
        let livro = b.livro_de_notas(turma, tempo::agora());
        livro.json().com(
            "alteracoes",
            Json::Lista(
                b.alteracoes_de_nota(turma)
                    .iter()
                    .map(|x| x.json())
                    .collect(),
            ),
        )
    }

    pub(super) fn n_dar_nota(
        &self,
        b: &Banco,
        turma: &str,
        autor: &str,
        j: &Json,
    ) -> Result<Json, Falha> {
        let a = j
            .obter("atividade")
            .and_then(Json::inteiro)
            .and_then(|id| b.atividade(id))
            .filter(|a| a.turma == turma)
            .ok_or_else(|| falha(404, "atividade não encontrada nesta turma"))?;
        let conta = j
            .obter("conta")
            .and_then(Json::inteiro)
            .ok_or_else(|| falha(400, "falta o aluno (`conta`)"))?;
        if b.papel_na_turma(turma, conta).as_deref() != Some("aluno") {
            return Err(falha(404, "aluno não encontrado nesta turma"));
        }
        let nota = match j.obter("nota") {
            None | Some(Json::Nulo) => None,
            Some(n) => Some(
                n.numero()
                    .ok_or_else(|| falha(400, "a nota precisa ser um número"))?,
            ),
        };
        let motivo = j.obter("motivo").and_then(Json::texto).unwrap_or_default();
        b.dar_nota(
            &a,
            &usuario_da_conta(conta),
            nota,
            motivo,
            autor,
            tempo::agora(),
        )
        .map_err(|e| falha(400, e))?;
        Ok(self.n_notas(b, turma))
    }

    pub(super) fn n_exportar(&self, b: &Banco, turma: &str, formato: &str) -> Resposta {
        let livro = b.livro_de_notas(turma, tempo::agora());
        let nome = format!("notas-{}", nome_do_arquivo_da_turma(&livro.titulo, turma));
        let (tipo, corpo): (&str, Vec<u8>) = match formato {
            "csv" => ("text/csv; charset=utf-8", livro.csv().into_bytes()),
            "xlsx" => (
                "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
                planilha::xlsx(&livro.abas(&b.alteracoes_de_nota(turma))),
            ),
            _ => ("application/pdf", livro_pdf(&livro)),
        };
        anexo(tipo, corpo, &format!("{nome}.{formato}"))
    }

    /// O arquivo de backup da turma.
    pub(super) fn n_backup(&self, b: &Banco, turma: &str) -> Result<Resposta, Falha> {
        let t = b
            .turma_gandr(turma)
            .ok_or_else(|| falha(404, "turma não encontrada"))?;
        let agora = tempo::agora();
        let livro = b.livro_de_notas(turma, agora);
        let alteracoes = b.alteracoes_de_nota(turma);
        let provas = b.provas(turma).map_err(interno)?;
        let membros: Vec<Json> = b
            .membros(turma)
            .iter()
            .map(|m| {
                Json::objeto()
                    .com("conta", m.conta.id)
                    .com("nome", m.conta.nome.as_str())
                    .com("email", m.conta.email.as_str())
                    .com("papel", m.papel.as_str())
                    .com(
                        "matricula",
                        m.matricula.as_deref().map(Json::from).unwrap_or(Json::Nulo),
                    )
            })
            .collect();
        // os exercícios que as atividades e as provas usam, mais os da pasta
        let mut ids: Vec<String> = Vec::new();
        for a in &livro.atividades {
            if let Alvo::Exercicio(e) = &a.alvo {
                ids.push(e.clone());
            }
        }
        for pv in &provas {
            ids.extend(pv.exercicios.iter().cloned());
        }
        let minha = format!("{}/", pasta_da_turma(turma));
        ids.extend(
            self.interno
                .exercicios
                .listar()
                .into_iter()
                .map(|x| x.id)
                .filter(|id| id.starts_with(&minha)),
        );
        ids.sort();
        ids.dedup();
        let mut arquivos: Vec<(String, Vec<u8>)> = Vec::new();
        let dados = Json::objeto()
            .com("formato", "gandr-turma-backup-1")
            .com("gerado", tempo::iso8601(agora))
            .com("turma", t.json())
            .com("membros", Json::Lista(membros))
            .com(
                "atividades",
                Json::Lista(livro.atividades.iter().map(|a| a.json()).collect()),
            )
            .com(
                "provas",
                Json::Lista(provas.iter().map(Prova::json).collect()),
            )
            .com("notas", livro.json())
            .com(
                "notas_mudadas_a_mao",
                Json::Lista(alteracoes.iter().map(|x| x.json()).collect()),
            )
            .com("dicas", Json::Lista(b.dicas_da_turma(turma)))
            .com(
                "exercicios",
                Json::Lista(ids.iter().map(|i| Json::from(i.as_str())).collect()),
            );
        arquivos.push(("turma.json".into(), dados.escrever().into_bytes()));
        arquivos.push((
            "entregas.json".into(),
            Json::Lista(b.entregas_da_turma(turma))
                .escrever()
                .into_bytes(),
        ));
        arquivos.push(("notas.csv".into(), livro.csv().into_bytes()));
        arquivos.push((
            "notas.xlsx".into(),
            planilha::xlsx(&livro.abas(&alteracoes)),
        ));
        for id in &ids {
            if let Some(f) = self.interno.exercicios.fonte(id) {
                arquivos.push((
                    format!("exercicios/{}.json", nome_de_arquivo(id)),
                    f.escrever().into_bytes(),
                ));
            }
        }
        arquivos.push((
            "LEIA-ME.txt".into(),
            format!(
                "Backup da turma {} ({}), gerado em {} (UTC).\r\n\r\n\
                 turma.json: a turma, quem está nela, as atividades, as provas, as notas,\r\n\
                 as notas alteradas pelo professor com o motivo e as dicas.\r\n\
                 entregas.json: todas as entregas, com o código e a correção.\r\n\
                 notas.csv e notas.xlsx: o livro de notas para abrir no Excel.\r\n\
                 exercicios/: os exercícios que a turma usa, com os testes ocultos e o gabarito.\r\n",
                t.titulo,
                t.id,
                tempo::iso8601(agora).replace('T', " ").trim_end_matches('Z')
            )
            .into_bytes(),
        ));
        let nome = format!(
            "backup-{}-{}.zip",
            nome_do_arquivo_da_turma(&t.titulo, turma),
            &tempo::iso8601(agora)[..10]
        );
        Ok(anexo("application/zip", planilha::zip(&arquivos), &nome))
    }

    pub(super) fn n_entrega(&self, b: &Banco, turma: &str, id: &str) -> Result<Json, Falha> {
        id.parse::<i64>()
            .ok()
            .and_then(|id| b.entrega_com_codigo(turma, id, None))
            .ok_or_else(|| falha(404, "entrega não encontrada nesta turma"))
    }

    /// `GET turmas/{id}/minhas`: o que o aluno vê das próprias notas.
    pub(super) fn n_minhas(&self, b: &Banco, turma: &str, conta: i64) -> Json {
        let livro = b.livro_de_notas(turma, tempo::agora());
        let usuario = usuario_da_conta(conta);
        let titulos = self.titulos();
        let notas = livro
            .linha_do_aluno(conta)
            .map(|i| livro.json_do_aluno(i))
            .unwrap_or_else(|| {
                Json::objeto()
                    .com("media", Json::Nulo)
                    .com("notas", Json::Lista(vec![]))
            });
        let entregas: Vec<Json> = b
            .minhas_entregas(turma, &usuario)
            .into_iter()
            .map(|e| {
                let ex = e
                    .obter("exercicio")
                    .and_then(Json::texto)
                    .unwrap_or_default()
                    .to_string();
                let titulo = titulos.get(&ex).cloned().unwrap_or(ex);
                e.com("titulo_do_exercicio", titulo)
            })
            .collect();
        notas
            .com("entregas", Json::Lista(entregas))
            .com("dicas", Json::Lista(b.dicas_do_aluno(turma, &usuario)))
    }

    /// `GET prazos`: as atividades que ainda aceitam entrega, nas turmas em
    /// que a conta é aluna.
    pub(super) fn n_prazos(&self, b: &Banco, conta: i64) -> Json {
        let agora = tempo::agora();
        let usuario = usuario_da_conta(conta);
        let mut itens: Vec<(i64, Json)> = Vec::new();
        for t in b.turmas_da_conta(conta) {
            if t.obter("papel").and_then(Json::texto) != Some("aluno")
                || !matches!(t.obter("arquivada"), None | Some(Json::Nulo))
            {
                continue;
            }
            let id = t
                .obter("id")
                .and_then(Json::texto)
                .unwrap_or_default()
                .to_string();
            let titulo = t
                .obter("titulo")
                .and_then(Json::texto)
                .unwrap_or_default()
                .to_string();
            for a in b.atividades_da_turma(&id) {
                let m = a.momento(agora);
                if !matches!(
                    m,
                    Momento::NoPrazo | Momento::Atrasada | Momento::AntesDeAbrir
                ) {
                    continue;
                }
                let sit = b.situacao(&a, &usuario);
                let restantes = if a.tentativas == 0 {
                    Json::Nulo
                } else {
                    Json::from((a.tentativas - sit.tentativas).max(0))
                };
                let chave = a.prazo.unwrap_or(i64::MAX);
                itens.push((
                    chave,
                    a.json()
                        .com("turma", id.as_str())
                        .com("turma_titulo", titulo.as_str())
                        .com("momento", crate::notas::momento(&a, agora))
                        .com("restantes", restantes)
                        .com("situacao", sit.json()),
                ));
            }
        }
        itens.sort_by_key(|(k, _)| *k);
        Json::objeto()
            .com(
                "prazos",
                Json::Lista(itens.into_iter().map(|(_, j)| j).collect()),
            )
            .com("agora", agora)
    }
}

fn anexo(tipo: &str, corpo: Vec<u8>, nome: &str) -> Resposta {
    Resposta::nova(200, tipo, corpo)
        .com(
            "Content-Disposition",
            &format!("attachment; filename=\"{nome}\""),
        )
        .com("Cache-Control", "no-store")
}

fn nome_do_arquivo_da_turma(titulo: &str, turma: &str) -> String {
    let n = nome_de_arquivo(titulo);
    if n.is_empty() {
        turma.to_string()
    } else {
        n
    }
}

/// O livro de notas em PDF, A4 deitado. Muitas atividades viram blocos de
/// colunas, cada um com todos os alunos; o cabeçalho numera as atividades e a
/// legenda dá o nome, o peso e a nota máxima de cada uma.
pub(super) fn livro_pdf(livro: &Livro) -> Vec<u8> {
    use super::painel::{cortar, escrever_pdf, montar_pdf};
    const LARGURA: f64 = 842.0;
    const ALTURA: f64 = 595.0;
    const MARGEM: f64 = 36.0;
    const NOME: f64 = 190.0;
    const COLUNA: f64 = 46.0;
    const MEDIA: f64 = 54.0;
    let por_bloco = (((LARGURA - 2.0 * MARGEM - NOME - MEDIA) / COLUNA) as usize).max(1);
    let mut paginas: Vec<String> = Vec::new();
    let mut atual = String::new();
    let mut y = ALTURA - MARGEM;
    let nova_pagina = |paginas: &mut Vec<String>, atual: &mut String, y: &mut f64| {
        paginas.push(std::mem::take(atual));
        *y = ALTURA - MARGEM;
    };
    escrever_pdf(
        &mut atual,
        MARGEM,
        y,
        18.0,
        true,
        &format!("Notas de {}", livro.titulo),
        false,
    );
    y -= 20.0;
    let resumo = format!(
        "{} alunos, {} atividades, média da turma {}, gerado em {} (UTC)",
        livro.alunos.len(),
        livro.atividades.len(),
        livro
            .media_da_turma()
            .map(numero_br)
            .unwrap_or_else(|| "sem notas".into()),
        tempo::iso8601(livro.agora)
            .replace('T', " ")
            .trim_end_matches('Z')
    );
    escrever_pdf(&mut atual, MARGEM, y, 10.0, false, &resumo, true);
    y -= 22.0;
    // legenda
    for (k, a) in livro.atividades.iter().enumerate() {
        if y < MARGEM + 12.0 {
            nova_pagina(&mut paginas, &mut atual, &mut y);
        }
        let t = format!(
            "{}. {} (peso {}, de {}{})",
            k + 1,
            a.titulo,
            numero_br(a.peso),
            numero_br(a.nota_maxima),
            match a.prazo {
                Some(p) => format!(
                    ", prazo {}",
                    tempo::iso8601(p).replace('T', " ").trim_end_matches(":00Z")
                ),
                None => String::new(),
            }
        );
        escrever_pdf(
            &mut atual,
            MARGEM,
            y,
            9.0,
            false,
            &cortar(&t, LARGURA - 2.0 * MARGEM, 9.0),
            true,
        );
        y -= 12.0;
    }
    y -= 12.0;
    let blocos: Vec<std::ops::Range<usize>> = if livro.atividades.is_empty() {
        std::iter::once(0..0).collect()
    } else {
        (0..livro.atividades.len())
            .step_by(por_bloco)
            .map(|i| i..(i + por_bloco).min(livro.atividades.len()))
            .collect()
    };
    let ultimo = blocos.len() - 1;
    for (nb, bloco) in blocos.into_iter().enumerate() {
        let com_media = nb == ultimo;
        let cabecalho = |atual: &mut String, y: f64| {
            escrever_pdf(atual, MARGEM, y, 9.0, true, "Aluno", false);
            for (i, k) in bloco.clone().enumerate() {
                let x = MARGEM + NOME + i as f64 * COLUNA;
                escrever_pdf(atual, x, y, 9.0, true, &(k + 1).to_string(), false);
            }
            if com_media {
                let x = MARGEM + NOME + bloco.len() as f64 * COLUNA;
                escrever_pdf(atual, x, y, 9.0, true, "Média", false);
            }
            atual.push_str(&format!(
                "0.85 0.84 0.82 RG 0.6 w {MARGEM} {:.1} m {:.1} {:.1} l S\n",
                y - 5.0,
                LARGURA - MARGEM,
                y - 5.0
            ));
        };
        if y - 40.0 < MARGEM {
            nova_pagina(&mut paginas, &mut atual, &mut y);
        }
        cabecalho(&mut atual, y);
        y -= 18.0;
        let linhas = livro.alunos.len() + 1;
        for i in 0..linhas {
            if y < MARGEM {
                nova_pagina(&mut paginas, &mut atual, &mut y);
                cabecalho(&mut atual, y);
                y -= 18.0;
            }
            let fim = i == livro.alunos.len();
            let nome = if fim {
                "Média da turma".to_string()
            } else {
                livro.alunos[i].nome.clone()
            };
            escrever_pdf(
                &mut atual,
                MARGEM,
                y,
                9.5,
                fim,
                &cortar(&nome, NOME - 10.0, 9.5),
                false,
            );
            for (j, k) in bloco.clone().enumerate() {
                let x = MARGEM + NOME + j as f64 * COLUNA;
                let (texto, cinza) = if fim {
                    (
                        livro
                            .media_da_atividade(k)
                            .map(numero_br)
                            .unwrap_or_default(),
                        false,
                    )
                } else {
                    let c = &livro.celulas[i][k];
                    match c.nota() {
                        Some(n) => (
                            format!(
                                "{}{}",
                                numero_br(n),
                                if c.manual.is_some() { "*" } else { "" }
                            ),
                            false,
                        ),
                        None => ("-".into(), true),
                    }
                };
                escrever_pdf(&mut atual, x, y, 9.5, fim, &texto, cinza);
            }
            if com_media {
                let x = MARGEM + NOME + bloco.len() as f64 * COLUNA;
                let m = if fim {
                    livro.media_da_turma()
                } else {
                    livro.media_do_aluno(i)
                };
                escrever_pdf(
                    &mut atual,
                    x,
                    y,
                    9.5,
                    true,
                    &m.map(numero_br).unwrap_or_default(),
                    false,
                );
            }
            y -= 14.0;
        }
        y -= 16.0;
    }
    if y < MARGEM + 12.0 {
        nova_pagina(&mut paginas, &mut atual, &mut y);
    }
    escrever_pdf(
        &mut atual,
        MARGEM,
        y,
        8.5,
        false,
        "* nota alterada pelo professor (o motivo está na planilha .xlsx). Média de 0 a 10, ponderada pelo peso de cada atividade.",
        true,
    );
    paginas.push(atual);
    montar_pdf(&paginas, LARGURA, ALTURA)
}
