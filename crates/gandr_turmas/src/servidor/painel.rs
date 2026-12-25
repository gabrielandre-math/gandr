//! A API do painel do professor (`/painel/api/...`), em JSON.
//!
//! Quem pode: um professor da turma com a sessão da conta (o cookie da tela de
//! turmas, a turma em `?turma=` ou no cabeçalho `X-Gandr-Turma` e, num
//! `POST`, o cabeçalho `X-Gandr-Csrf`) ou o app de computador do professor,
//! com a chave que ele gerou (`Authorization: Bearer <chave>`). Quem não é
//! professor da turma recebe 403.
//!
//! - `GET inicio`: turma, professor, exercícios, provas e a IA do servidor;
//! - `GET turma`: alunos x exercícios (nota, tentativas, tempo, última atividade);
//! - `GET aluno?usuario=`: as entregas e as execuções de um aluno;
//! - `GET travas?exercicio=`: erros mais comuns, testes ocultos que mais
//!   falham, linhas com mais erros, quem travou e as dicas mandadas;
//! - `POST dica`: dica para os alunos travados (sem a resposta);
//! - `GET exercicio?id=`, `POST exercicio/validar`, `POST exercicio/salvar`;
//! - `POST ia/exercicio`: rascunho da IA do servidor, conferido pelo corretor;
//! - `GET provas`, `POST prova`, `GET prova?id=`;
//! - `GET prova/relatorio.csv?id=` e `GET prova/relatorio.pdf?id=`;
//! - `GET similaridade?exercicio=[&prova=]`;
//! - `POST chave-app`: chave para o app de computador mandar exercícios;
//! - `GET notas`, `POST nota`, `GET notas.csv|notas.xlsx|notas.pdf`,
//!   `GET backup` e `GET entrega?id=`: veja `servidor/notas.rs`;
//! - `GET detalhes`, `GET atividades`, `GET catalogo`, `POST atividades...`
//!   e `POST alunos/...`: as mesmas rotas da tela da turma (veja
//!   `servidor/conta/turma.rs`), também pela chave do app.

use super::*;
use crate::banco::Prova;
use crate::notas::{campo_csv, numero_br};

/// Quem está no painel.
struct Professor {
    turma: String,
    usuario: String,
    nome: String,
}

fn proibido(m: impl Into<String>) -> Falha {
    falha(403, m)
}

fn pedido_ruim(m: impl Into<String>) -> Falha {
    falha(400, m)
}

fn nao_achei(m: impl Into<String>) -> Falha {
    falha(404, m)
}

fn corpo_json(p: &Pedido) -> Result<Json, Falha> {
    Json::ler(&String::from_utf8_lossy(&p.corpo))
        .map_err(|e| pedido_ruim(format!("JSON inválido: {e}")))
}

pub(super) fn resumo_da_chave(chave: &str) -> String {
    gandr_pacotes::soma::sha256_bytes(chave.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// O máximo de tentativas da IA até o gabarito passar nos testes.
const TENTATIVAS_DA_IA: usize = 3;

impl Servidor {
    pub(super) fn painel(&self, p: &Pedido) -> Resposta {
        // o app de computador chama de outra origem, só com a chave (sem
        // cookie), então a resposta libera qualquer origem sem credenciais
        let cors = |r: Resposta| {
            r.com("Access-Control-Allow-Origin", "*")
                .com(
                    "Access-Control-Allow-Headers",
                    "Authorization, Content-Type",
                )
                .com("Access-Control-Allow-Methods", "GET, POST, OPTIONS")
                .com("Cache-Control", "no-store")
        };
        if p.metodo == "OPTIONS" {
            return cors(Resposta::texto(204, ""));
        }
        let rota = p.caminho.trim_start_matches("/painel/api/");
        let r = match self.professor(p) {
            Err(f) => Err(f),
            Ok(prof) => self.rota_registrada(p, rota, &prof),
        };
        cors(match r {
            Ok(r) => r,
            Err(f) => Resposta::json(
                f.status,
                Json::objeto()
                    .com("erro", f.mensagem.as_str())
                    .com("codigo", f.codigo)
                    .escrever(),
            ),
        })
    }

    fn professor(&self, p: &Pedido) -> Result<Professor, Falha> {
        let b = self.interno.banco.as_ref().ok_or_else(|| {
            nao_achei("o painel está desligado: o servidor não abriu o banco em `dados`")
        })?;
        let auth = p
            .cabecalho("Authorization")
            .unwrap_or_default()
            .trim()
            .to_string();
        if let Some(chave) = auth.strip_prefix("Bearer ") {
            let (turma, usuario, nome) = b
                .dono_da_chave(&resumo_da_chave(chave.trim()))
                .ok_or_else(|| falha(401, "chave do app desconhecida; gere outra na turma"))?;
            if !b.chave_vale(&turma, &usuario) {
                return Err(falha(
                    401,
                    "esta chave não vale mais: a turma foi arquivada ou você saiu dela",
                ));
            }
            return Ok(Professor {
                turma,
                usuario,
                nome,
            });
        }
        // pela tela de turmas: a sessão da conta e a turma no pedido
        if p.metodo == "POST" {
            self.conferir_origem(p)?;
        }
        let (_, conta) = self.exigir_sessao(p)?;
        let turma = p
            .parametro("turma")
            .or_else(|| p.cabecalho("x-gandr-turma").map(str::to_string))
            .unwrap_or_default();
        if turma.is_empty() {
            return Err(pedido_ruim("falta a turma (`turma`)"));
        }
        let papel = b
            .papel_na_turma(&turma, conta.id)
            .ok_or_else(|| nao_achei("turma não encontrada"))?;
        if papel != "professor" || !conta.professor() {
            return Err(proibido("o painel é só para professores da turma"));
        }
        Ok(Professor {
            turma,
            usuario: crate::turmas::usuario_da_conta(conta.id),
            nome: conta.nome,
        })
    }

    fn banco(&self) -> &Banco {
        self.interno
            .banco
            .as_ref()
            .expect("conferido em professor()")
    }

    /// Atende a rota e, se for uma mudança que deu certo, anota no registro da
    /// turma. As de atividades e alunos já são anotadas pela tela de turmas.
    fn rota_registrada(&self, p: &Pedido, rota: &str, prof: &Professor) -> Result<Resposta, Falha> {
        let r = self.rota_do_painel(p, rota, prof);
        let anotar = p.metodo == "POST"
            && !matches!(rota, "exercicio/validar" | "ia/exercicio")
            && !rota.starts_with("atividades")
            && !rota.starts_with("comentarios")
            && !rota.starts_with("alunos/");
        if anotar && r.as_ref().is_ok_and(|r| r.status < 300) {
            if let Some(id) = prof
                .usuario
                .strip_prefix("conta:")
                .and_then(|n| n.parse::<i64>().ok())
            {
                let j = Json::ler(&String::from_utf8_lossy(&p.corpo)).unwrap_or(Json::Nulo);
                let detalhe = super::hospedagem::detalhe_da_acao(&j);
                let _ = self.banco().anotar_acao(
                    crate::tempo::agora(),
                    id,
                    &prof.nome,
                    Some(&prof.turma),
                    rota,
                    &detalhe,
                );
            }
        }
        r
    }

    fn rota_do_painel(&self, p: &Pedido, rota: &str, prof: &Professor) -> Result<Resposta, Falha> {
        let json = |j: Json| Ok(Resposta::json(200, j.escrever()));
        match (p.metodo.as_str(), rota) {
            ("GET", "inicio") => json(self.p_inicio(prof)?),
            ("GET", "turma") => json(self.p_turma(prof)?),
            ("GET", "mesa") => {
                let mut m = self.banco().mesa(&prof.turma, tempo::agora());
                let quem = conta_do_professor(prof).unwrap_or(-1);
                m.inserir("fotos", self.banco().fotos_da_turma(&prof.turma, quem));
                m.inserir("aparencia", self.banco().aparencia(&prof.turma));
                json(m)
            }
            ("GET", "erros") => json(self.banco().erros_da_turma(&prof.turma, tempo::agora())),
            ("GET", "correcao") => json(self.p_correcao(p, prof)?),
            ("GET", "corrigir") => {
                let id = p
                    .parametro("id")
                    .and_then(|x| x.parse::<i64>().ok())
                    .ok_or_else(|| pedido_ruim("falta a entrega (`id`)"))?;
                let e = self
                    .banco()
                    .entrega_para_corrigir(&prof.turma, id)
                    .ok_or_else(|| nao_achei("entrega não encontrada nesta turma"))?;
                json(e)
            }
            ("GET", "comentarios") => json(
                Json::objeto().com(
                    "comentarios",
                    Json::Lista(
                        self.banco()
                            .comentarios_guardados(conta_do_professor(prof)?)
                            .map_err(interno)?,
                    ),
                ),
            ),
            ("POST", "comentarios") => {
                let j = corpo_json(p)?;
                let texto = j.obter("texto").and_then(Json::texto).unwrap_or_default();
                let id = self
                    .banco()
                    .guardar_comentario(conta_do_professor(prof)?, texto, tempo::agora())
                    .map_err(pedido_ruim)?;
                json(Json::objeto().com("id", id))
            }
            ("POST", "comentarios/usar" | "comentarios/apagar") => {
                let j = corpo_json(p)?;
                let id = j
                    .obter("id")
                    .and_then(Json::inteiro)
                    .ok_or_else(|| pedido_ruim("falta o comentário (`id`)"))?;
                let conta = conta_do_professor(prof)?;
                if rota.ends_with("usar") {
                    self.banco().usar_comentario(conta, id, tempo::agora())
                } else {
                    self.banco().apagar_comentario(conta, id)
                }
                .map_err(interno)?;
                json(Json::objeto().com("ok", true))
            }
            ("GET", "aluno") => json(self.p_aluno(p, prof)?),
            ("GET", "travas") => json(self.p_travas(p, prof)?),
            ("POST", "dica") => json(self.p_dica(p, prof)?),
            ("GET", "exercicio") => json(self.p_exercicio(p, prof)?),
            ("POST", "exercicio/validar") => json(self.interno.exercicios.validar(&corpo_json(p)?)),
            ("POST", "exercicio/salvar") => json(self.p_salvar(p, prof)?),
            ("POST", "ia/exercicio") => json(self.p_ia(p)?),
            ("GET", "provas") => json(self.p_provas(prof)?),
            ("POST", "prova") => json(self.p_gravar_prova(p, prof)?),
            ("GET", "prova") => json(self.p_prova(p, prof)?),
            ("GET", "prova/relatorio.csv") => {
                let (pv, linhas) = self.linhas_do_relatorio(p, prof)?;
                Ok(
                    Resposta::nova(200, "text/csv; charset=utf-8", relatorio_csv(&pv, &linhas))
                        .com(
                            "Content-Disposition",
                            &format!("attachment; filename=\"prova-{}.csv\"", pv.id),
                        ),
                )
            }
            ("GET", "prova/relatorio.pdf") => {
                let (pv, linhas) = self.linhas_do_relatorio(p, prof)?;
                let turma = self
                    .banco()
                    .titulo_da_turma(&prof.turma)
                    .unwrap_or_default();
                Ok(
                    Resposta::nova(200, "application/pdf", relatorio_pdf(&pv, &turma, &linhas))
                        .com(
                            "Content-Disposition",
                            &format!("attachment; filename=\"prova-{}.pdf\"", pv.id),
                        ),
                )
            }
            ("GET", "registro") => {
                let acoes = self
                    .banco()
                    .acoes_da_turma(&prof.turma, 300)
                    .map_err(interno)?;
                // os nomes do que o detalhe cita por número
                let mut pessoas = Json::objeto();
                for m in self.banco().membros(&prof.turma) {
                    pessoas.inserir(&m.conta.id.to_string(), m.conta.nome.as_str());
                }
                let mut atividades = Json::objeto();
                for a in self.banco().atividades_da_turma(&prof.turma) {
                    atividades.inserir(&a.id.to_string(), a.titulo.as_str());
                }
                let mut exercicios = Json::objeto();
                for (id, t) in self.titulos() {
                    exercicios.inserir(&id, t);
                }
                json(
                    Json::objeto()
                        .com("acoes", Json::Lista(acoes))
                        .com("pessoas", pessoas)
                        .com("atividades", atividades)
                        .com("exercicios", exercicios),
                )
            }
            ("GET", "similaridade") => json(self.p_similaridade(p, prof)?),
            ("POST", "chave-app") => json(self.p_chave_app(prof)?),
            ("GET", "notas") => json(self.n_notas(self.banco(), &prof.turma)),
            ("POST", "nota") => {
                let j = corpo_json(p)?;
                let r = self.n_dar_nota(self.banco(), &prof.turma, &prof.nome, &j)?;
                self.depois_da_nota(&prof.turma, &prof.usuario, &j);
                json(r)
            }
            ("GET", "notas.csv") => Ok(self.n_exportar(self.banco(), &prof.turma, "csv")),
            ("GET", "notas.xlsx") => Ok(self.n_exportar(self.banco(), &prof.turma, "xlsx")),
            ("GET", "notas.pdf") => Ok(self.n_exportar(self.banco(), &prof.turma, "pdf")),
            ("GET", "backup") => self.n_backup(self.banco(), &prof.turma),
            ("GET", "entrega") => json(self.n_entrega(
                self.banco(),
                &prof.turma,
                &p.parametro("id").unwrap_or_default(),
            )?),
            ("GET", "detalhes" | "atividades" | "catalogo") => {
                self.turma_pelo_painel(p, rota, &prof.turma, &prof.usuario)
            }
            ("POST", r)
                if r.starts_with("atividades")
                    || r.starts_with("alunos/")
                    || r.starts_with("imagem")
                    || matches!(
                        r,
                        "dados"
                            | "codigo"
                            | "codigo/ativo"
                            | "convite-professor"
                            | "arquivar"
                            | "aparencia"
                            | "fotos-colegas"
                    ) =>
            {
                self.turma_pelo_painel(p, rota, &prof.turma, &prof.usuario)
            }
            _ => Err(nao_achei(format!(
                "rota do painel desconhecida: {} {rota}",
                p.metodo
            ))),
        }
    }

    fn p_inicio(&self, prof: &Professor) -> Result<Json, Falha> {
        let b = self.banco();
        let provas = b.provas(&prof.turma).map_err(interno)?;
        Ok(Json::objeto()
            .com(
                "turma",
                Json::objeto()
                    .com("titulo", b.titulo_da_turma(&prof.turma).unwrap_or_default())
                    .com("pasta", pasta_da_turma(&prof.turma)),
            )
            .com("professor", prof.nome.as_str())
            .com(
                "exercicios",
                Json::Lista(self.exercicios_visiveis(&prof.turma)),
            )
            .com(
                "provas",
                Json::Lista(provas.iter().map(Prova::json).collect()),
            )
            .com("ia", self.interno.exercicios.ia().unwrap_or(Json::Nulo))
            .com("agora", tempo::agora()))
    }

    fn p_turma(&self, prof: &Professor) -> Result<Json, Falha> {
        let b = self.banco();
        let titulos = self.titulos();
        let alunos = b.alunos(&prof.turma).map_err(interno)?;
        let celulas = b.celulas(&prof.turma).map_err(interno)?;
        // as notas das questões de prova ficam na aba Provas
        let so_prova = b.exercicios_so_de_prova(&prof.turma).map_err(interno)?;
        let exercicios: Vec<Json> = b
            .exercicios_da_turma(&prof.turma)
            .map_err(interno)?
            .into_iter()
            .map(|id| {
                let t = titulos.get(&id).cloned().unwrap_or_else(|| id.clone());
                Json::objeto()
                    .com("id", id.as_str())
                    .com("titulo", t)
                    .com("so_prova", so_prova.contains(&id))
            })
            .collect();
        Ok(Json::objeto()
            .com("alunos", Json::Lista(alunos))
            .com("exercicios", Json::Lista(exercicios))
            .com("celulas", Json::Lista(celulas)))
    }

    fn p_correcao(&self, p: &Pedido, prof: &Professor) -> Result<Json, Falha> {
        let b = self.banco();
        let a = p
            .parametro("atividade")
            .and_then(|x| x.parse::<i64>().ok())
            .and_then(|id| b.atividade(id))
            .filter(|a| a.turma == prof.turma)
            .ok_or_else(|| nao_achei("atividade não encontrada nesta turma"))?;
        Ok(b.fila_de_correcao(&prof.turma, &a, tempo::agora()))
    }

    fn p_aluno(&self, p: &Pedido, prof: &Professor) -> Result<Json, Falha> {
        let usuario = p
            .parametro("usuario")
            .ok_or_else(|| pedido_ruim("falta `usuario`"))?;
        let b = self.banco();
        let aluno = b
            .alunos(&prof.turma)
            .map_err(interno)?
            .into_iter()
            .find(|a| a.obter("usuario").and_then(|x| x.texto()) == Some(usuario.as_str()))
            .ok_or_else(|| nao_achei("este aluno não abriu nenhuma atividade da turma"))?;
        Ok(Json::objeto()
            .com("aluno", aluno)
            .com(
                "entregas",
                Json::Lista(
                    b.entregas_do_aluno(&prof.turma, &usuario)
                        .map_err(interno)?,
                ),
            )
            .com(
                "eventos",
                Json::Lista(b.eventos_do_aluno(&prof.turma, &usuario).map_err(interno)?),
            ))
    }

    fn p_travas(&self, p: &Pedido, prof: &Professor) -> Result<Json, Falha> {
        let ex = p
            .parametro("exercicio")
            .ok_or_else(|| pedido_ruim("falta `exercicio`"))?;
        let b = self.banco();
        let t = &prof.turma;
        let mut erros = Vec::new();
        for e in b.erros_comuns(t, &ex, 5).map_err(interno)? {
            let codigo = e
                .obter("erro")
                .and_then(|x| x.texto())
                .unwrap_or_default()
                .to_string();
            let travados = b.travados(t, &ex, &codigo).map_err(interno)?;
            erros.push(
                Json::objeto()
                    .com("codigo", codigo.as_str())
                    .com(
                        "titulo",
                        gandr_diagnosticos::titulo_do_codigo(&codigo).unwrap_or(""),
                    )
                    .com("alunos", e.obter("alunos").cloned().unwrap_or(Json::Nulo))
                    .com("vezes", e.obter("vezes").cloned().unwrap_or(Json::Nulo))
                    .com("travados", Json::Lista(travados)),
            );
        }
        // testes ocultos: em quantas das últimas entregas cada um falhou
        let mut ocultos: Vec<(String, i64, i64)> = Vec::new();
        let ultimas = b.detalhes_das_ultimas(t, &ex).map_err(interno)?;
        for d in &ultimas {
            for c in d.obter("casos").and_then(|x| x.lista()).unwrap_or_default() {
                if c.obter("oculto").and_then(|x| x.logico()) != Some(true) {
                    continue;
                }
                let nome = c
                    .obter("nome")
                    .and_then(|x| x.texto())
                    .unwrap_or("?")
                    .to_string();
                let falhou = c.obter("passou").and_then(|x| x.logico()) != Some(true);
                match ocultos.iter_mut().find(|o| o.0 == nome) {
                    Some(o) => {
                        o.2 += 1;
                        o.1 += falhou as i64;
                    }
                    None => ocultos.push((nome, falhou as i64, 1)),
                }
            }
        }
        ocultos.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        let fonte = self.interno.exercicios.fonte(&ex);
        let codigo = fonte
            .as_ref()
            .and_then(|f| {
                f.obter("arquivo_inicial")
                    .and_then(|x| x.texto())
                    .filter(|t| !t.trim().is_empty())
            })
            .unwrap_or_default()
            .to_string();
        let titulo = self
            .titulos()
            .get(&ex)
            .cloned()
            .unwrap_or_else(|| ex.clone());
        Ok(Json::objeto()
            .com(
                "exercicio",
                Json::objeto().com("id", ex.as_str()).com("titulo", titulo),
            )
            .com("erros", Json::Lista(erros))
            .com(
                "ocultos",
                Json::Lista(
                    ocultos
                        .into_iter()
                        .map(|(n, f, tot)| {
                            Json::objeto()
                                .com("nome", n)
                                .com("falharam", f)
                                .com("entregas", tot)
                        })
                        .collect(),
                ),
            )
            .com(
                "linhas",
                Json::Lista(b.linhas_com_erro(t, &ex).map_err(interno)?),
            )
            .com("codigo", codigo)
            .com(
                "dicas",
                Json::Lista(b.dicas_enviadas(t, &ex).map_err(interno)?),
            ))
    }

    fn p_dica(&self, p: &Pedido, prof: &Professor) -> Result<Json, Falha> {
        let j = corpo_json(p)?;
        let ex = texto_de(&j, "exercicio").ok_or_else(|| pedido_ruim("falta `exercicio`"))?;
        let texto = texto_de(&j, "texto").unwrap_or_default().trim();
        if texto.is_empty() || texto.chars().count() > 600 {
            return Err(pedido_ruim("a dica precisa ter de 1 a 600 letras"));
        }
        let alunos: Vec<String> = self
            .banco()
            .alunos(&prof.turma)
            .map_err(interno)?
            .iter()
            .filter_map(|a| {
                a.obter("usuario")
                    .and_then(|x| x.texto())
                    .map(str::to_string)
            })
            .collect();
        let usuarios: Vec<String> = j
            .obter("usuarios")
            .and_then(|x| x.lista())
            .unwrap_or_default()
            .iter()
            .filter_map(|u| u.texto().map(str::to_string))
            .filter(|u| alunos.contains(u))
            .collect();
        if usuarios.is_empty() {
            return Err(pedido_ruim("escolha ao menos um aluno da turma"));
        }
        let n = self
            .banco()
            .mandar_dica(
                &prof.turma,
                ex,
                &usuarios,
                texto,
                &prof.nome,
                tempo::agora(),
            )
            .map_err(interno)?;
        self.registrar(&format!(
            "dica: {} mandou uma dica em {ex} para {n} aluno(s)",
            prof.nome
        ));
        self.avisar_dica(&prof.turma, &prof.nome, ex, &usuarios, texto);
        Ok(Json::objeto().com("enviadas", n as i64))
    }

    fn p_exercicio(&self, p: &Pedido, prof: &Professor) -> Result<Json, Falha> {
        let id = p.parametro("id").ok_or_else(|| pedido_ruim("falta `id`"))?;
        let minha = pasta_da_turma(&prof.turma);
        if id.starts_with("turma-") && !id.starts_with(&format!("{minha}/")) {
            return Err(proibido("este exercício é de outra turma"));
        }
        self.interno
            .exercicios
            .fonte(&id)
            .ok_or_else(|| nao_achei(format!("o exercício {id:?} não pôde ser lido")))
    }

    fn p_salvar(&self, p: &Pedido, prof: &Professor) -> Result<Json, Falha> {
        let j = corpo_json(p)?;
        let rascunho = j.obter("rascunho").cloned().unwrap_or(j.clone());
        let minha = pasta_da_turma(&prof.turma);
        // só regrava os da própria pasta; os do servidor viram uma cópia da turma
        let id = texto_de(&j, "id").filter(|id| id.starts_with(&format!("{minha}/")));
        let conferido = self.interno.exercicios.validar(&rascunho);
        if conferido.obter("ok").and_then(|x| x.logico()) != Some(true) {
            return Ok(Json::objeto()
                .com("salvo", false)
                .com("validacao", conferido));
        }
        let novo = self
            .interno
            .exercicios
            .salvar(&minha, &rascunho, id)
            .map_err(|e| pedido_ruim(format!("não consegui salvar: {e}")))?;
        self.registrar(&format!("painel: {} salvou o exercício {novo}", prof.nome));
        Ok(Json::objeto()
            .com("salvo", true)
            .com("id", novo.as_str())
            .com("validacao", conferido))
    }

    /// Pede o rascunho à IA do servidor e confere o gabarito no corretor;
    /// se falhar, devolve o resultado à IA e pede de novo.
    fn p_ia(&self, p: &Pedido) -> Result<Json, Falha> {
        let mut pedido = corpo_json(p)?;
        let mut ultimo = Json::Nulo;
        let mut validacao = Json::Nulo;
        for tentativa in 1..=TENTATIVAS_DA_IA {
            let rascunho = self
                .interno
                .exercicios
                .ia_gerar(&pedido)
                .map_err(|e| Falha {
                    status: 502,
                    codigo: CODIGO,
                    mensagem: e,
                })?;
            validacao = self.interno.exercicios.validar(&rascunho);
            let ok = validacao.obter("ok").and_then(|x| x.logico()) == Some(true);
            ultimo = rascunho;
            if ok {
                return Ok(Json::objeto()
                    .com("rascunho", ultimo)
                    .com("validacao", validacao)
                    .com("tentativas", tentativa as i64));
            }
            pedido.inserir("anterior", ultimo.clone());
            pedido.inserir(
                "problemas",
                validacao.obter("erros").cloned().unwrap_or(Json::Nulo),
            );
        }
        Ok(Json::objeto()
            .com("rascunho", ultimo)
            .com("validacao", validacao)
            .com("tentativas", TENTATIVAS_DA_IA as i64))
    }

    fn p_provas(&self, prof: &Professor) -> Result<Json, Falha> {
        let v = self.banco().provas(&prof.turma).map_err(interno)?;
        Ok(Json::objeto().com("provas", Json::Lista(v.iter().map(Prova::json).collect())))
    }

    fn p_gravar_prova(&self, p: &Pedido, prof: &Professor) -> Result<Json, Falha> {
        let j = corpo_json(p)?;
        let titulo = texto_de(&j, "titulo")
            .unwrap_or_default()
            .trim()
            .to_string();
        let inicio = j.obter("inicio").and_then(|x| x.inteiro()).unwrap_or(0);
        let fim = j.obter("fim").and_then(|x| x.inteiro()).unwrap_or(0);
        let validos: Vec<String> = self
            .exercicios_visiveis(&prof.turma)
            .iter()
            .filter_map(|x| x.obter("id").and_then(|i| i.texto()).map(str::to_string))
            .collect();
        let exercicios: Vec<String> = j
            .obter("exercicios")
            .and_then(|x| x.lista())
            .unwrap_or_default()
            .iter()
            .filter_map(|x| x.texto().map(str::to_string))
            .collect();
        if titulo.is_empty() {
            return Err(pedido_ruim("dê um título à prova"));
        }
        if fim <= inicio {
            return Err(pedido_ruim("o fim da prova precisa vir depois do início"));
        }
        if exercicios.is_empty() {
            return Err(pedido_ruim("escolha ao menos uma questão"));
        }
        if let Some(x) = exercicios.iter().find(|x| !validos.contains(x)) {
            return Err(pedido_ruim(format!(
                "a questão {x:?} não está no banco da turma"
            )));
        }
        let mut prova = Prova {
            id: j.obter("id").and_then(|x| x.inteiro()).unwrap_or(0),
            turma: prof.turma.clone(),
            titulo,
            inicio,
            fim,
            exercicios,
            aleatoria: j
                .obter("aleatoria")
                .and_then(|x| x.logico())
                .unwrap_or(true),
            bloquear_colar: j
                .obter("bloquear_colar")
                .and_then(|x| x.logico())
                .unwrap_or(true),
        };
        let b = self.banco();
        if prova.id > 0 {
            let antiga = b.prova(prova.id).map_err(interno)?;
            if antiga.as_ref().map(|a| a.turma.as_str()) != Some(prof.turma.as_str()) {
                return Err(nao_achei("prova não encontrada nesta turma"));
            }
            b.atualizar_prova(&prova).map_err(interno)?;
            b.datas_da_prova_nas_atividades(&prova).map_err(interno)?;
        } else {
            // a prova nova já sai publicada como atividade da turma
            let agora = tempo::agora();
            let atividade = crate::atividades::Atividade {
                id: 0,
                turma: prof.turma.clone(),
                alvo: crate::atividades::Alvo::Prova(0),
                titulo: prova.titulo.clone(),
                abre: None,
                prazo: None,
                nota_maxima: 10.0,
                tentativas: 0,
                aceita_atraso: false,
                desconto: 0,
                peso: 1.0,
                criada: agora,
            };
            let criador = prof
                .usuario
                .strip_prefix("conta:")
                .and_then(|x| x.parse::<i64>().ok())
                .unwrap_or(0);
            let id = b
                .criar_prova_e_atividade(&prova, &atividade, criador, agora)
                .map_err(pedido_ruim)?;
            prova.id = b
                .atividade(id)
                .and_then(|a| a.prova())
                .ok_or_else(|| interno("a prova não foi gravada".into()))?;
        }
        self.registrar(&format!(
            "painel: {} gravou a prova {}",
            prof.nome, prova.titulo
        ));
        Ok(prova.json())
    }

    fn prova_da_turma(&self, p: &Pedido, prof: &Professor) -> Result<Prova, Falha> {
        let id = p
            .parametro("id")
            .or_else(|| p.parametro("prova"))
            .and_then(|x| x.parse::<i64>().ok())
            .ok_or_else(|| pedido_ruim("falta o `id` da prova"))?;
        self.banco()
            .prova(id)
            .map_err(interno)?
            .filter(|pv| pv.turma == prof.turma)
            .ok_or_else(|| nao_achei("prova não encontrada nesta turma"))
    }

    /// Uma linha por aluno: notas por questão, total, tempos, colagens,
    /// saídas e o par mais parecido (os casos suspeitos).
    fn linhas_da_prova(&self, pv: &Prova) -> Result<Vec<LinhaDaProva>, Falha> {
        let b = self.banco();
        let mut parecidos: HashMap<String, (f64, String)> = HashMap::new();
        for ex in &pv.exercicios {
            let respostas: Vec<(String, String, String)> = b
                .ultimas_entregas(&pv.turma, ex, Some(pv.id))
                .map_err(interno)?
                .iter()
                .map(|e| {
                    let t = |k: &str| {
                        e.obter(k)
                            .and_then(|x| x.texto())
                            .unwrap_or_default()
                            .to_string()
                    };
                    (t("usuario"), t("nome"), t("codigo"))
                })
                .collect();
            if respostas.len() < 2 {
                continue;
            }
            let sim = self.interno.exercicios.similaridade(ex, &respostas);
            for par in sim
                .obter("pares")
                .and_then(|x| x.lista())
                .unwrap_or_default()
            {
                // duas respostas que só seguem a solução de referência não são um caso para olhar
                if par.obter("como_gabarito").and_then(|x| x.logico()) == Some(true) {
                    continue;
                }
                let s = par
                    .obter("semelhanca")
                    .and_then(|x| x.numero())
                    .unwrap_or(0.0);
                let pessoa = |k: &str, campo: &str| {
                    par.obter(k)
                        .and_then(|x| x.obter(campo))
                        .and_then(|x| x.texto())
                        .unwrap_or_default()
                        .to_string()
                };
                for (eu, outro) in [("a", "b"), ("b", "a")] {
                    let u = pessoa(eu, "usuario");
                    let atual = parecidos.entry(u).or_insert((0.0, String::new()));
                    if s > atual.0 {
                        *atual = (s, pessoa(outro, "nome"));
                    }
                }
            }
        }
        let mut linhas = Vec::new();
        for a in b.alunos_da_prova(pv.id).map_err(interno)? {
            let t = |k: &str| {
                a.obter(k)
                    .and_then(|x| x.texto())
                    .unwrap_or_default()
                    .to_string()
            };
            let n = |k: &str| a.obter(k).and_then(|x| x.inteiro());
            let usuario = t("usuario");
            let notas = b.notas_da_prova(pv.id, &usuario).map_err(interno)?;
            let por_questao: Vec<Option<(f64, f64)>> = pv
                .exercicios
                .iter()
                .map(|ex| {
                    notas
                        .iter()
                        .find(|(e, _, _)| e == ex)
                        .map(|(_, n, m)| (*n, *m))
                })
                .collect();
            let soma: f64 = por_questao
                .iter()
                .flatten()
                .map(|(n, m)| if *m > 0.0 { n / m } else { 0.0 })
                .sum();
            let total = (soma / pv.exercicios.len().max(1) as f64 * 1000.0).round() / 100.0;
            let (semelhanca, parecido_com) = parecidos
                .get(&usuario)
                .cloned()
                .unwrap_or((0.0, String::new()));
            linhas.push(LinhaDaProva {
                usuario,
                nome: t("nome"),
                notas: por_questao,
                total,
                comecou: n("comecou"),
                terminou: n("terminou"),
                colagens: n("colagens").unwrap_or(0),
                saidas: n("saidas").unwrap_or(0),
                semelhanca,
                parecido_com,
            });
        }
        Ok(linhas)
    }

    fn p_prova(&self, p: &Pedido, prof: &Professor) -> Result<Json, Falha> {
        let pv = self.prova_da_turma(p, prof)?;
        let titulos = self.titulos();
        let linhas = self.linhas_da_prova(&pv)?;
        let questoes: Vec<Json> = pv
            .exercicios
            .iter()
            .map(|e| {
                Json::objeto().com("id", e.as_str()).com(
                    "titulo",
                    titulos.get(e).cloned().unwrap_or_else(|| e.clone()),
                )
            })
            .collect();
        Ok(Json::objeto()
            .com(
                "prova",
                pv.json().com("atividade", format!("prova:{}", pv.id)),
            )
            .com("questoes", Json::Lista(questoes))
            .com(
                "alunos",
                Json::Lista(linhas.iter().map(LinhaDaProva::json).collect()),
            ))
    }

    fn linhas_do_relatorio(
        &self,
        p: &Pedido,
        prof: &Professor,
    ) -> Result<(Prova, Vec<LinhaDaProva>), Falha> {
        let pv = self.prova_da_turma(p, prof)?;
        let linhas = self.linhas_da_prova(&pv)?;
        Ok((pv, linhas))
    }

    fn p_similaridade(&self, p: &Pedido, prof: &Professor) -> Result<Json, Falha> {
        let ex = p
            .parametro("exercicio")
            .ok_or_else(|| pedido_ruim("falta `exercicio`"))?;
        let prova = match p.parametro("prova") {
            Some(_) => Some(self.prova_da_turma(p, prof)?.id),
            None => None,
        };
        let respostas: Vec<(String, String, String)> = self
            .banco()
            .ultimas_entregas(&prof.turma, &ex, prova)
            .map_err(interno)?
            .iter()
            .map(|e| {
                let t = |k: &str| {
                    e.obter(k)
                        .and_then(|x| x.texto())
                        .unwrap_or_default()
                        .to_string()
                };
                (t("usuario"), t("nome"), t("codigo"))
            })
            .collect();
        let mut j = self.interno.exercicios.similaridade(&ex, &respostas);
        j.inserir("respostas", respostas.len() as i64);
        Ok(j)
    }

    fn p_chave_app(&self, prof: &Professor) -> Result<Json, Falha> {
        let chave = format!("gandr_{}", aleatorio::identificador(40).map_err(interno)?);
        self.banco()
            .guardar_chave_app(
                &resumo_da_chave(&chave),
                &prof.turma,
                &prof.usuario,
                &prof.nome,
                tempo::agora(),
            )
            .map_err(interno)?;
        Ok(Json::objeto()
            .com("chave", chave)
            .com("endereco", self.interno.config.endereco.as_str()))
    }
}

/// Uma linha do resultado da prova.
struct LinhaDaProva {
    usuario: String,
    nome: String,
    notas: Vec<Option<(f64, f64)>>,
    total: f64,
    comecou: Option<i64>,
    terminou: Option<i64>,
    colagens: i64,
    saidas: i64,
    semelhanca: f64,
    parecido_com: String,
}

/// A partir de quanto a semelhança com outra resposta entra nos suspeitos.
const SEMELHANCA_SUSPEITA: f64 = 0.8;

impl LinhaDaProva {
    fn suspeitas(&self) -> Vec<String> {
        let mut v = Vec::new();
        if self.colagens > 0 {
            v.push(match self.colagens {
                1 => "tentou colar texto de fora 1 vez".to_string(),
                n => format!("tentou colar texto de fora {n} vezes"),
            });
        }
        if self.saidas > 0 {
            v.push(match self.saidas {
                1 => "saiu da janela 1 vez".to_string(),
                n => format!("saiu da janela {n} vezes"),
            });
        }
        if self.semelhanca >= SEMELHANCA_SUSPEITA {
            v.push(format!(
                "resposta {}% parecida com a de {}",
                (self.semelhanca * 100.0).round(),
                self.parecido_com
            ));
        }
        v
    }

    fn json(&self) -> Json {
        Json::objeto()
            .com("usuario", self.usuario.as_str())
            .com("nome", self.nome.as_str())
            .com(
                "notas",
                Json::Lista(
                    self.notas
                        .iter()
                        .map(|n| match n {
                            Some((n, m)) => Json::objeto().com("nota", *n).com("maximo", *m),
                            None => Json::Nulo,
                        })
                        .collect(),
                ),
            )
            .com("total", self.total)
            .com("comecou", self.comecou)
            .com("terminou", self.terminou)
            .com("colagens", self.colagens)
            .com("saidas", self.saidas)
            .com("semelhanca", self.semelhanca)
            .com("parecido_com", self.parecido_com.as_str())
            .com(
                "suspeitas",
                Json::Lista(self.suspeitas().into_iter().map(Json::from).collect()),
            )
    }
}

fn hora(t: Option<i64>) -> String {
    t.map(|t| {
        tempo::iso8601(t)
            .replace('T', " ")
            .trim_end_matches('Z')
            .to_string()
    })
    .unwrap_or_default()
}

fn duracao(linha: &LinhaDaProva) -> String {
    match (linha.comecou, linha.terminou) {
        (Some(a), Some(b)) if b >= a => format!("{} min", (b - a + 59) / 60),
        _ => String::new(),
    }
}

/// A planilha da prova (separada por ponto e vírgula, como o Excel em pt-BR abre).
fn relatorio_csv(pv: &Prova, linhas: &[LinhaDaProva]) -> String {
    let mut s = String::from("\u{feff}aluno");
    for (i, _) in pv.exercicios.iter().enumerate() {
        s.push_str(&format!(";questão {}", i + 1));
    }
    s.push_str(";nota de 0 a 10;começou (UTC);terminou (UTC);duração;colagens;saídas da janela;semelhança;parecida com;casos suspeitos\n");
    for l in linhas {
        s.push_str(&campo_csv(&l.nome));
        for n in &l.notas {
            s.push(';');
            if let Some((n, m)) = n {
                s.push_str(&format!("{} de {}", numero_br(*n), numero_br(*m)));
            }
        }
        s.push_str(&format!(
            ";{};{};{};{};{};{};{}%;{};{}\n",
            numero_br(l.total),
            hora(l.comecou),
            hora(l.terminou),
            duracao(l),
            l.colagens,
            l.saidas,
            (l.semelhanca * 100.0).round(),
            campo_csv(&l.parecido_com),
            campo_csv(&l.suspeitas().join("; "))
        ));
    }
    s
}

// ----- PDF ----------------------------------------------------------------------------
//
// PDF 1.4 escrito à mão: Helvetica com WinAnsiEncoding (cobre os acentos do
// português), páginas A4 retratadas, uma tabela simples.

fn texto_pdf(t: &str) -> String {
    let mut s = String::new();
    for ch in t.chars() {
        let c = ch as u32;
        match ch {
            '(' | ')' | '\\' => {
                s.push('\\');
                s.push(ch);
            }
            _ if (32..127).contains(&c) => s.push(ch),
            _ if (160..256).contains(&c) => s.push_str(&format!("\\{c:03o}")),
            _ => s.push('?'),
        }
    }
    s
}

/// Largura aproximada de um texto em Helvetica (em pontos).
fn largura(t: &str, corpo: f64) -> f64 {
    t.chars()
        .map(|c| match c {
            'i' | 'l' | 'j' | '.' | ',' | ':' | ';' | '\'' | '|' | ' ' => 0.28,
            'm' | 'w' | 'M' | 'W' => 0.83,
            c if c.is_uppercase() => 0.67,
            c if c.is_ascii_digit() => 0.556,
            _ => 0.52,
        })
        .sum::<f64>()
        * corpo
}

pub(super) fn cortar(t: &str, max: f64, corpo: f64) -> String {
    if largura(t, corpo) <= max {
        return t.to_string();
    }
    let mut s = String::new();
    for c in t.chars() {
        if largura(&format!("{s}{c}..."), corpo) > max {
            break;
        }
        s.push(c);
    }
    format!("{}...", s.trim_end())
}

/// Escreve um texto na página: (página, x, y, tamanho, negrito, texto, cinza).
type Escrita<'a> = dyn FnMut(&mut String, f64, f64, f64, bool, &str, bool) + 'a;

/// Escreve um texto na página, em Helvetica (ou negrito), na cor da tinta ou
/// em cinza.
pub(super) fn escrever_pdf(
    pagina: &mut String,
    x: f64,
    y: f64,
    corpo: f64,
    negrito: bool,
    t: &str,
    cinza: bool,
) {
    let cor = if cinza {
        "0.42 0.42 0.4 rg"
    } else {
        "0.086 0.086 0.078 rg"
    };
    pagina.push_str(&format!(
        "BT {cor} /{} {corpo} Tf {x:.1} {y:.1} Td ({}) Tj ET\n",
        if negrito { "F2" } else { "F1" },
        texto_pdf(t)
    ));
}

fn relatorio_pdf(pv: &Prova, turma: &str, linhas: &[LinhaDaProva]) -> Vec<u8> {
    const ALTURA: f64 = 842.0;
    const MARGEM: f64 = 40.0;
    let mut paginas: Vec<String> = Vec::new();
    let mut atual = String::new();
    let mut y = ALTURA - MARGEM;
    let mut escrever = escrever_pdf;
    escrever(&mut atual, MARGEM, y, 18.0, true, &pv.titulo, false);
    y -= 20.0;
    let janela = format!(
        "{}  {} a {} (UTC)",
        turma,
        hora(Some(pv.inicio)),
        hora(Some(pv.fim))
    );
    escrever(&mut atual, MARGEM, y, 10.0, false, &janela, true);
    y -= 14.0;
    let media = if linhas.is_empty() {
        0.0
    } else {
        linhas.iter().map(|l| l.total).sum::<f64>() / linhas.len() as f64
    };
    let resumo = format!(
        "{} alunos, média {}, {} com casos para revisar",
        linhas.len(),
        numero_br(media),
        linhas.iter().filter(|l| !l.suspeitas().is_empty()).count()
    );
    escrever(&mut atual, MARGEM, y, 10.0, false, &resumo, true);
    y -= 26.0;
    // colunas: aluno, nota, duração, colagens, saídas, semelhança
    let colunas = [
        (MARGEM, "Aluno"),
        (250.0, "Nota"),
        (300.0, "Duracao"),
        (360.0, "Colagens"),
        (420.0, "Saídas"),
        (470.0, "Semelhança"),
    ];
    let cabecalho = |atual: &mut String, y: f64, escrever: &mut Escrita| {
        for (x, t) in colunas {
            escrever(atual, x, y, 9.0, true, t, false);
        }
        atual.push_str(&format!(
            "0.85 0.84 0.82 RG 0.6 w {MARGEM} {:.1} m {:.1} {:.1} l S\n",
            y - 5.0,
            595.0 - MARGEM,
            y - 5.0
        ));
    };
    cabecalho(&mut atual, y, &mut escrever);
    y -= 20.0;
    for l in linhas {
        let suspeitas = l.suspeitas();
        let altura = 16.0 + if suspeitas.is_empty() { 0.0 } else { 12.0 };
        if y - altura < MARGEM {
            paginas.push(std::mem::take(&mut atual));
            y = ALTURA - MARGEM;
            cabecalho(&mut atual, y, &mut escrever);
            y -= 20.0;
        }
        escrever(
            &mut atual,
            colunas[0].0,
            y,
            10.0,
            false,
            &cortar(&l.nome, 200.0, 10.0),
            false,
        );
        escrever(
            &mut atual,
            colunas[1].0,
            y,
            10.0,
            true,
            &numero_br(l.total),
            false,
        );
        escrever(&mut atual, colunas[2].0, y, 10.0, false, &duracao(l), false);
        escrever(
            &mut atual,
            colunas[3].0,
            y,
            10.0,
            false,
            &l.colagens.to_string(),
            false,
        );
        escrever(
            &mut atual,
            colunas[4].0,
            y,
            10.0,
            false,
            &l.saidas.to_string(),
            false,
        );
        let sim = if l.semelhanca > 0.0 {
            format!("{}%", (l.semelhanca * 100.0).round())
        } else {
            String::new()
        };
        escrever(&mut atual, colunas[5].0, y, 10.0, false, &sim, false);
        if !suspeitas.is_empty() {
            y -= 12.0;
            let t = cortar(
                &format!("Revisar: {}", suspeitas.join("; ")),
                595.0 - 2.0 * MARGEM - 10.0,
                8.5,
            );
            escrever(&mut atual, MARGEM + 10.0, y, 8.5, false, &t, true);
        }
        y -= 16.0;
    }
    paginas.push(atual);
    montar_pdf(&paginas, 595.0, ALTURA)
}

/// Junta as páginas num PDF com as duas fontes; `largura` e `altura` em
/// pontos (A4 em pé: 595 x 842; deitado: 842 x 595).
pub(super) fn montar_pdf(paginas: &[String], largura: f64, altura: f64) -> Vec<u8> {
    let mut objetos: Vec<String> = Vec::new();
    // 1 catálogo, 2 páginas, 3 fonte normal, 4 fonte negrito, depois (página, conteúdo) por página
    let n = paginas.len();
    let filhos: Vec<String> = (0..n).map(|i| format!("{} 0 R", 5 + 2 * i)).collect();
    objetos.push("<< /Type /Catalog /Pages 2 0 R >>".into());
    objetos.push(format!(
        "<< /Type /Pages /Kids [{}] /Count {n} >>",
        filhos.join(" ")
    ));
    objetos.push(
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".into(),
    );
    objetos.push(
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>"
            .into(),
    );
    for (i, conteudo) in paginas.iter().enumerate() {
        objetos.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {largura} {altura}] /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents {} 0 R >>",
            6 + 2 * i
        ));
        objetos.push(format!(
            "<< /Length {} >>\nstream\n{conteudo}endstream",
            conteudo.len()
        ));
    }
    let mut pdf = b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n".to_vec();
    let mut posicoes = Vec::new();
    for (i, o) in objetos.iter().enumerate() {
        posicoes.push(pdf.len());
        pdf.extend_from_slice(format!("{} 0 obj\n{o}\nendobj\n", i + 1).as_bytes());
    }
    let xref = pdf.len();
    pdf.extend_from_slice(
        format!("xref\n0 {}\n0000000000 65535 f \n", objetos.len() + 1).as_bytes(),
    );
    for p in posicoes {
        pdf.extend_from_slice(format!("{p:010} 00000 n \n").as_bytes());
    }
    pdf.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            objetos.len() + 1
        )
        .as_bytes(),
    );
    pdf
}

/// A conta do professor (`conta:N`); a chave do app também é de uma conta.
fn conta_do_professor(prof: &Professor) -> Result<i64, Falha> {
    prof.usuario
        .strip_prefix("conta:")
        .and_then(|n| n.parse::<i64>().ok())
        .ok_or_else(|| falha(403, "esta sessão não é de uma conta de professor"))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn pdf_com_acentos_e_varias_paginas() {
        let pv = Prova {
            id: 3,
            turma: "t".into(),
            titulo: "Prova 1 (laços)".into(),
            inicio: 0,
            fim: 3600,
            exercicios: vec!["a".into()],
            aleatoria: true,
            bloquear_colar: true,
        };
        let linhas: Vec<LinhaDaProva> = (0..80)
            .map(|i| LinhaDaProva {
                usuario: format!("u{i}"),
                nome: format!("Érica Paiva {i}"),
                notas: vec![Some((7.5, 10.0))],
                total: 7.5,
                comecou: Some(10),
                terminou: Some(1300),
                colagens: (i % 7 == 0) as i64,
                saidas: 0,
                semelhanca: 0.0,
                parecido_com: String::new(),
            })
            .collect();
        let pdf = relatorio_pdf(&pv, "Algoritmos 1", &linhas);
        let texto = String::from_utf8_lossy(&pdf);
        assert!(texto.starts_with("%PDF-1.4"));
        assert!(texto.contains("/Count 3"));
        assert!(texto.contains("\\311rica")); // É em WinAnsi
        assert!(texto.contains("la\\347os"));
        let csv = relatorio_csv(&pv, &linhas[..2]);
        assert!(csv.contains("Érica Paiva 0;7,5 de 10;7,5;"));
        assert!(csv.contains("tentou colar texto de fora 1 vez"));
    }
}
