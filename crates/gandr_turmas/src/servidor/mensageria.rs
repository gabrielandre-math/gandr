//! O que liga as mensagens e as notificações ao servidor: o e-mail em uso (o
//! do turmas.toml ou o configurado pela tela), a notificação com o e-mail de
//! cada pessoa, o envio das mensagens do professor, as regras automáticas e
//! o resumo do dia.
//!
//! A senha do SMTP configurada pela tela fica em `dados/segredos/smtp.senha`,
//! num arquivo que só o usuário do servidor lê (0600, pasta 0700). Ela não vai
//! para o banco, nem para a cópia de segurança (que leva o banco e os
//! exercícios), nem para o registro, e a tela nunca recebe a senha de volta:
//! só a data em que foi gravada.

use super::*;
use crate::avisos::{self, Destino, Nova};
use crate::config::{EmailConfig, ModoEmail};
use crate::email::{self, Mensagem, NaFilaCom};
use crate::mensagens::{self as m, AtividadeDaMensagem, Contexto, Destinatario, Guardada};

/// Quantos e-mails por minuto, se ninguém disse outra coisa.
pub(super) const RITMO_PADRAO: i64 = 20;

impl Servidor {
    /// A pasta dos segredos (fora do que a cópia de segurança leva).
    pub(super) fn pasta_de_segredos(&self) -> PathBuf {
        self.interno.config.dados.join("segredos")
    }

    pub(super) fn arquivo_da_senha_smtp(&self) -> PathBuf {
        self.pasta_de_segredos().join("smtp.senha")
    }

    /// O e-mail em uso: o do turmas.toml, se tiver `[email]`; senão o
    /// configurado pela tela; e o ritmo por minuto.
    pub(super) fn email_efetivo(&self) -> Option<(EmailConfig, i64)> {
        if let Some(e) = &self.interno.config.email {
            return Some((e.clone(), RITMO_PADRAO));
        }
        let b = self.interno.banco.as_ref()?;
        let t = b.email_da_tela()?;
        let modo = if t.modo == "arquivo" {
            ModoEmail::Arquivo(self.interno.config.dados.join("emails-de-teste"))
        } else {
            ModoEmail::Smtp {
                servidor: t.servidor.clone().unwrap_or_default(),
                porta: t.porta.unwrap_or(587) as u16,
                seguranca: t.seguranca.clone().unwrap_or_else(|| "starttls".into()),
                usuario: t.usuario.clone(),
                senha_ambiente: None,
                senha_arquivo: Some(self.arquivo_da_senha_smtp()),
            }
        };
        Some((
            EmailConfig {
                modo,
                remetente: t.remetente.clone(),
                aviso_de_prazo_horas: 24,
            },
            t.ritmo.max(1),
        ))
    }

    /// Quantos e-mails ainda podem sair neste minuto.
    pub(super) fn vagas_de_envio(&self, ritmo: i64, agora: i64) -> i64 {
        let mut e = self.estado();
        e.enviados.retain(|t| agora - *t < 60);
        (ritmo - e.enviados.len() as i64).max(0)
    }

    pub(super) fn anotar_envios(&self, n: usize, agora: i64) {
        let mut e = self.estado();
        for _ in 0..n {
            e.enviados.push(agora);
        }
    }

    /// O contexto de uma turma para os e-mails: nome, cor, logo e a atividade.
    pub(super) fn contexto(
        &self,
        b: &Banco,
        turma: &str,
        professor: &str,
        atividade: Option<i64>,
        nota_no_email: bool,
    ) -> Contexto {
        let c = &self.interno.config;
        let titulo = b.turma_gandr(turma).map(|t| t.titulo).unwrap_or_default();
        let ap = b.aparencia(turma);
        let endereco = c.endereco.trim_end_matches('/').to_string();
        let logo = ap
            .obter("logo")
            .and_then(Json::texto)
            .map(|l| format!("{endereco}{l}"));
        let cor = ap
            .obter("cor")
            .and_then(Json::texto)
            .unwrap_or("#1f9e66")
            .to_string();
        let atividade = atividade
            .and_then(|id| b.atividade(id))
            .filter(|a| a.turma == turma)
            .map(|a| AtividadeDaMensagem {
                id: a.id,
                titulo: a.titulo.clone(),
                prazo: a.prazo.or(a
                    .prova()
                    .and_then(|p| b.prova(p).ok().flatten())
                    .map(|p| p.inicio)),
            });
        Contexto {
            endereco,
            servidor: c.nome.clone(),
            fuso: c.fuso_minutos,
            turma_id: turma.to_string(),
            turma: titulo,
            cor,
            logo,
            professor: professor.to_string(),
            atividade,
            nota_no_email,
        }
    }

    fn link_absoluto(&self, link: &str) -> String {
        format!(
            "{}{}",
            self.interno.config.endereco.trim_end_matches('/'),
            link
        )
    }

    fn rodape(&self, ctx: &Contexto, tipo: &avisos::Tipo) -> String {
        let prefs = self.link_absoluto("/editor/turmas.html#preferencias");
        let base = if ctx.turma.is_empty() {
            format!(
                "Você recebeu este e-mail porque tem conta no Gandr de {}.",
                m::escapar(&ctx.servidor)
            )
        } else {
            format!(
                "Você recebeu este e-mail porque está na turma {} no Gandr de {}.",
                m::escapar(&ctx.turma),
                m::escapar(&ctx.servidor)
            )
        };
        if tipo.essencial {
            format!(
                "{base} Este aviso não pode ser desligado: {}",
                m::escapar(tipo.porque)
            )
        } else {
            format!(
                "{base} <a href=\"{}\" style=\"color:inherit\">Mudar o que recebo por e-mail</a>.",
                m::escapar(&prefs)
            )
        }
    }

    fn descadastro(&self, b: &Banco, conta: i64, tipo: &avisos::Tipo) -> Option<String> {
        if tipo.essencial {
            return None;
        }
        let token = b.preferencias_gerais(conta).token;
        Some(self.link_absoluto(&format!(
            "/conta/api/descadastrar?t={token}&tipo={}",
            tipo.id
        )))
    }

    /// Cria a notificação e, se a preferência pedir, o e-mail. Devolve o id da
    /// notificação e o do e-mail.
    pub(super) fn notificar(&self, n: Nova) -> (Option<i64>, Option<i64>) {
        self.notificar_com(n, None)
    }

    pub(super) fn notificar_com(
        &self,
        n: Nova,
        pronto: Option<(Mensagem, i64)>,
    ) -> (Option<i64>, Option<i64>) {
        let Some(b) = self.interno.banco.as_ref() else {
            return (None, None);
        };
        let Some(tipo) = avisos::tipo(n.tipo) else {
            return (None, None);
        };
        let agora = tempo::agora();
        let destino = b.destino(
            n.conta,
            tipo,
            n.turma.as_deref(),
            agora,
            self.interno.config.fuso_minutos,
        );
        if destino == Destino::Nada {
            return (None, None);
        }
        let Ok((id, nova)) = b.guardar_notificacao(&n, destino == Destino::Resumo, agora) else {
            return (None, None);
        };
        let Destino::Email(sai) = destino else {
            return (Some(id), None);
        };
        // a mensagem que o professor mandou agora sai agora (ele já esperou o desfazer)
        let sai = if pronto.is_some() { agora } else { sai };
        if !nova || self.email_efetivo().is_none() {
            return (Some(id), None);
        }
        let Some(conta) = b.conta(n.conta) else {
            return (Some(id), None);
        };
        let (mut msg, mensagem) = match pronto {
            Some((msg, mensagem)) => (msg, Some(mensagem)),
            None => {
                let ctx = self.contexto(
                    b,
                    n.turma.as_deref().unwrap_or(""),
                    n.autor.as_deref().unwrap_or(""),
                    None,
                    false,
                );
                let link = self.link_absoluto(&n.link);
                let miolo = format!(
                    "<p style=\"margin:0 0 16px\">{}</p>",
                    m::escapar(&n.texto).replace('\n', "<br>")
                );
                let html = m::pagina_html(
                    &ctx,
                    &n.titulo,
                    &n.texto,
                    &miolo,
                    Some(("Abrir no Gandr", &link)),
                    &self.rodape(&ctx, tipo),
                    false,
                );
                let corpo = format!(
                    "{}\n\n{}\n\nAbrir no Gandr: {link}\n\n{}",
                    n.titulo,
                    n.texto,
                    texto_do_rodape(
                        &ctx,
                        tipo,
                        &self.link_absoluto("/editor/turmas.html#preferencias")
                    )
                );
                (
                    Mensagem {
                        para: conta.email.clone(),
                        assunto: n.titulo.clone(),
                        corpo,
                        tipo: n.tipo.to_string(),
                        html: Some(html),
                        nome_remetente: n
                            .autor
                            .as_ref()
                            .filter(|_| !ctx.turma.is_empty())
                            .map(|a| format!("{a}, {}", ctx.turma)),
                        ..Default::default()
                    },
                    None,
                )
            }
        };
        msg.para = conta.email.clone();
        if msg.descadastro.is_none() {
            msg.descadastro = self.descadastro(b, conta.id, tipo);
        }
        let email = b
            .enfileirar_email_com(
                &msg,
                agora,
                NaFilaCom {
                    sai,
                    notificacao: (!tipo.na_hora).then_some(id),
                    mensagem,
                    conta: Some(conta.id),
                },
            )
            .ok()
            .filter(|e| *e > 0);
        (Some(id), email)
    }

    /// Notifica todos os professores da turma (menos quem causou).
    pub(super) fn notificar_professores(
        &self,
        b: &Banco,
        turma: &str,
        exceto: Option<i64>,
        f: impl Fn(i64) -> Nova,
    ) {
        for p in b
            .membros(turma)
            .into_iter()
            .filter(|p| p.papel == "professor")
        {
            if Some(p.conta.id) != exceto {
                self.notificar(f(p.conta.id));
            }
        }
    }

    /// Notifica todos os alunos da turma.
    pub(super) fn notificar_alunos(&self, b: &Banco, turma: &str, f: impl Fn(i64) -> Nova) {
        for a in b.membros(turma).into_iter().filter(|p| p.papel == "aluno") {
            self.notificar(f(a.conta.id));
        }
    }

    /// O e-mail de uma mensagem para um aluno: assunto e corpo com os dados
    /// dele. `Err` com os campos que faltam.
    pub(super) fn email_da_mensagem(
        &self,
        b: &Banco,
        msg: &Guardada,
        ctx: &Contexto,
        d: &Destinatario,
        escuro: bool,
        agora: i64,
    ) -> Result<(String, String, String, String), Vec<String>> {
        let dados = m::dados_de(d, ctx, agora);
        let assunto_corpo = m::corpo_de_texto(&msg.assunto);
        let (_, assunto) = m::renderizar(&assunto_corpo, &dados)?;
        let (miolo, texto) = m::renderizar(&msg.corpo, &dados)?;
        let pre = if msg.pre.trim().is_empty() {
            texto
                .lines()
                .find(|l| !l.trim().is_empty())
                .unwrap_or("")
                .chars()
                .take(110)
                .collect()
        } else {
            msg.pre.clone()
        };
        let tipo = avisos::tipo(tipo_da_notificacao(msg)).unwrap();
        let link = self.link_absoluto(&link_da_mensagem(msg));
        let botao = if msg.tipo == "aviso" {
            "Abrir no Gandr"
        } else {
            "Responder no Gandr"
        };
        let html = m::pagina_html(
            ctx,
            &assunto,
            &pre,
            &miolo,
            Some((botao, &link)),
            &self.rodape(ctx, tipo),
            escuro,
        );
        let rodape = texto_do_rodape(
            ctx,
            tipo,
            &self.link_absoluto("/editor/turmas.html#preferencias"),
        );
        let corpo = format!("{texto}\n\n{botao}: {link}\n\n{rodape}");
        let _ = b;
        Ok((assunto, pre, html, corpo))
    }

    /// Manda a mensagem agora: calcula quem recebe, cria a notificação de cada
    /// um e põe o e-mail na fila. Devolve quantos receberam e quantos ficaram
    /// de fora por falta de dado.
    pub(super) fn enviar_mensagem(&self, id: i64, agora: i64) -> (usize, usize) {
        let Some(b) = self.interno.banco.as_ref() else {
            return (0, 0);
        };
        let Some(msg) = b.mensagem(id) else {
            return (0, 0);
        };
        let ctx = self.contexto(
            b,
            &msg.turma,
            &msg.autor_nome,
            msg.atividade,
            msg.nota_no_email,
        );
        let lista = b.destinatarios(&msg.turma, &msg.destino, msg.atividade, agora);
        let professor = b.conta(msg.autor);
        let tipo = tipo_da_notificacao(&msg);
        let (mut foram, mut faltaram) = (0, 0);
        for d in &lista {
            match self.email_da_mensagem(b, &msg, &ctx, d, false, agora) {
                Err(faltam) => {
                    faltaram += 1;
                    b.anotar_destinatario(id, d.conta, None, None, Some(&faltam.join(", ")));
                }
                Ok((assunto, _pre, html, corpo)) => {
                    let pronto = Mensagem {
                        para: d.email.clone(),
                        assunto: assunto.clone(),
                        corpo,
                        tipo: tipo.into(),
                        html: Some(html),
                        responder_para: msg
                            .responder
                            .then(|| professor.as_ref().map(|p| p.email.clone()))
                            .flatten(),
                        nome_remetente: Some(format!("{}, {}", msg.autor_nome, ctx.turma)),
                        descadastro: None,
                    };
                    let resumo = m::renderizar(&msg.corpo, &m::dados_de(d, &ctx, agora))
                        .map(|(_, t)| t.split_whitespace().collect::<Vec<_>>().join(" "))
                        .unwrap_or_else(|_| m::resumo_do_corpo(&msg.corpo));
                    let n = Nova {
                        conta: d.conta,
                        tipo,
                        turma: Some(msg.turma.clone()),
                        titulo: assunto,
                        titulo_varios: None,
                        texto: resumo.chars().take(240).collect(),
                        link: link_da_mensagem(&msg),
                        grupo: None,
                        autor: Some(msg.autor_nome.clone()),
                    };
                    let (notificacao, email) = self.notificar_com(n, Some((pronto, id)));
                    b.anotar_destinatario(id, d.conta, notificacao, email, None);
                    foram += 1;
                }
            }
        }
        b.mensagem_enviada(id, agora);
        if msg.sai.is_some_and(|s| s - msg.atualizada > 60) {
            self.notificar(Nova {
                conta: msg.autor,
                tipo: "envio",
                turma: Some(msg.turma.clone()),
                titulo: format!("Mensagem agendada enviada: \"{}\"", msg.assunto),
                texto: format!(
                    "{foram} {} receberam{}.",
                    if foram == 1 { "aluno" } else { "alunos" },
                    if faltaram > 0 {
                        format!(". {faltaram} não receberam por falta de um dado do aluno")
                    } else {
                        String::new()
                    }
                ),
                link: format!(
                    "/editor/painel.html?turma={}#parte=mensagens&mensagem={id}",
                    msg.turma
                ),
                ..Default::default()
            });
        }
        self.registrar(&format!(
            "mensagem {id} da turma {}: {foram} receberam, {faltaram} sem dado",
            msg.turma
        ));
        (foram, faltaram)
    }

    /// Uma mensagem só para um aluno, já enviada (o retorno da nota, as
    /// automáticas, a resposta que abre conversa).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn mensagem_para_um(
        &self,
        b: &Banco,
        turma: &str,
        autor: i64,
        conta: i64,
        assunto: &str,
        corpo: Json,
        atividade: Option<i64>,
        entrega: Option<i64>,
        agora: i64,
    ) -> Option<i64> {
        let j = Json::objeto()
            .com("entrega", entrega.map(Json::from).unwrap_or(Json::Nulo))
            .com("tipo", "mensagem")
            .com("assunto", assunto)
            .com("corpo", corpo)
            .com(
                "destino",
                Json::objeto()
                    .com("tipo", "escolhidos")
                    .com("contas", Json::Lista(vec![Json::from(conta)])),
            )
            .com("atividade", atividade.map(Json::from).unwrap_or(Json::Nulo));
        let id = b.salvar_mensagem(None, turma, autor, &j, agora).ok()?;
        self.enviar_mensagem(id, agora);
        Some(id)
    }

    /// Depois de uma nota à mão com retorno: o retorno vira uma conversa
    /// com o aluno, que pode responder.
    pub(super) fn depois_da_nota(&self, turma: &str, autor_usuario: &str, j: &Json) {
        let Some(b) = self.interno.banco.as_ref() else {
            return;
        };
        let motivo = j
            .obter("motivo")
            .and_then(Json::texto)
            .unwrap_or("")
            .trim()
            .to_string();
        let (Some(conta), Some(atividade)) = (
            j.obter("conta").and_then(Json::inteiro),
            j.obter("atividade").and_then(Json::inteiro),
        ) else {
            return;
        };
        if motivo.len() < 3 || j.obter("nota").is_none_or(Json::eh_nulo) {
            return;
        }
        let Some(autor) = autor_usuario
            .strip_prefix("conta:")
            .and_then(|x| x.parse::<i64>().ok())
        else {
            return;
        };
        let Some(a) = b.atividade(atividade) else {
            return;
        };
        // a conversa fica ligada à entrega do aluno nesta atividade
        let entrega = a.id;
        let corpo = Json::Lista(vec![Json::objeto().com("t", "p").com(
            "c",
            Json::Lista(vec![Json::objeto()
                .com("t", "texto")
                .com("v", motivo.as_str())]),
        )]);
        self.mensagem_para_um(
            b,
            turma,
            autor,
            conta,
            &format!("Comentário na {}", a.titulo),
            corpo,
            Some(atividade),
            Some(entrega),
            tempo::agora(),
        );
    }

    /// As regras automáticas ligadas (a cada 10 minutos). Devolve quantas
    /// mensagens saíram.
    pub(super) fn rodar_regras(&self, agora: i64) -> usize {
        let Some(b) = self.interno.banco.as_ref() else {
            return 0;
        };
        let mut n = 0;
        for (turma, tipo, assunto, corpo, desde) in b.regras_ligadas() {
            for (conta, atividade) in self.quem_a_regra_pega(b, &turma, &tipo, desde, agora) {
                if b.automaticas_do_dia(conta, agora) >= m::TETO_DE_AUTOMATICAS {
                    continue;
                }
                if self
                    .mandar_automatica(b, &turma, &tipo, &assunto, &corpo, conta, atividade, agora)
                {
                    n += 1;
                }
            }
        }
        n
    }

    /// Para quem a regra mandaria agora: (conta, atividade). Serve ao
    /// "Ensaiar", que não manda nada.
    pub(super) fn quem_a_regra_pega(
        &self,
        b: &Banco,
        turma: &str,
        tipo: &str,
        desde: i64,
        agora: i64,
    ) -> Vec<(i64, i64)> {
        let mut v = Vec::new();
        match tipo {
            "lembrete" | "prazo_passou" => {
                for a in b.atividades_da_turma(turma) {
                    let Some(prazo) = a.prazo else { continue };
                    if a.prova().is_some() || a.abre.is_some_and(|x| x > agora) {
                        continue;
                    }
                    let na_vez = if tipo == "lembrete" {
                        prazo > agora && prazo <= agora + 86_400
                    } else {
                        a.aceita_atraso
                            && prazo <= agora
                            && prazo > agora - 7 * 86_400
                            && prazo >= desde
                    };
                    if !na_vez {
                        continue;
                    }
                    for d in b.destinatarios(
                        turma,
                        &Json::objeto().com("tipo", "nao_entregou"),
                        Some(a.id),
                        agora,
                    ) {
                        if !b.regra_ja_mandou(turma, tipo, d.conta, a.id) {
                            v.push((d.conta, a.id));
                        }
                    }
                }
            }
            "sumido" => {
                for d in b.destinatarios(
                    turma,
                    &Json::objeto().com("tipo", "sem_abrir").com("valor", 7),
                    None,
                    agora,
                ) {
                    if d.visto.is_some() && !b.regra_ja_mandou(turma, tipo, d.conta, 0) {
                        v.push((d.conta, 0));
                    }
                }
            }
            _ => {}
        }
        v
    }

    #[allow(clippy::too_many_arguments)]
    fn mandar_automatica(
        &self,
        b: &Banco,
        turma: &str,
        tipo: &str,
        assunto: &Option<String>,
        corpo: &Option<String>,
        conta: i64,
        atividade: i64,
        agora: i64,
    ) -> bool {
        let (_, _, _, modelo) = m::REGRAS
            .iter()
            .find(|r| r.0 == tipo)
            .copied()
            .unwrap_or(("", "", "", "lembrete"));
        let pronto = m::MODELOS_PRONTOS.iter().find(|x| x.0 == modelo).unwrap();
        let assunto = assunto.clone().unwrap_or_else(|| pronto.2.to_string());
        let corpo = corpo
            .as_deref()
            .and_then(|c| Json::ler(c).ok())
            .unwrap_or_else(|| m::corpo_de_texto(pronto.3));
        let Some(autor) = b
            .membros(turma)
            .into_iter()
            .find(|p| p.papel == "professor")
            .map(|p| p.conta.id)
        else {
            return false;
        };
        b.anotar_regra(turma, tipo, conta, atividade, agora);
        self.mensagem_para_um(
            b,
            turma,
            autor,
            conta,
            &assunto,
            corpo,
            (atividade > 0).then_some(atividade),
            None,
            agora,
        )
        .is_some()
    }

    /// Quando um aluno entra na turma: o professor fica sabendo (no resumo) e
    /// a boas-vindas sai, se estiver ligada.
    pub(super) fn aluno_entrou(&self, turma: &str, conta: &crate::contas::Conta) {
        let Some(b) = self.interno.banco.as_ref() else {
            return;
        };
        let titulo = b.turma_gandr(turma).map(|t| t.titulo).unwrap_or_default();
        self.notificar_professores(b, turma, None, |p| Nova {
            conta: p,
            tipo: "aluno_entrou",
            turma: Some(turma.to_string()),
            titulo: format!("{} entrou em {titulo}", conta.nome),
            titulo_varios: Some(format!("{{n}} alunos entraram em {titulo}")),
            texto: conta.nome.clone(),
            link: format!("/editor/painel.html?turma={turma}#parte=alunos"),
            grupo: Some(format!("entrou:{turma}")),
            autor: None,
        });
        if let Some((_, _, assunto, corpo, _)) = b
            .regras_ligadas()
            .into_iter()
            .find(|r| r.0 == turma && r.1 == "boas_vindas")
        {
            let agora = tempo::agora();
            if !b.regra_ja_mandou(turma, "boas_vindas", conta.id, 0) {
                self.mandar_automatica(
                    b,
                    turma,
                    "boas_vindas",
                    &assunto,
                    &corpo,
                    conta.id,
                    0,
                    agora,
                );
            }
        }
    }

    /// Avisa os e-mails de mensagens que falharam de vez, uma vez por
    /// mensagem, ao professor que mandou.
    pub(super) fn avisar_falhas(&self, agora: i64) {
        let Some(b) = self.interno.banco.as_ref() else {
            return;
        };
        for (mensagem, n) in b.falhas_novas_de_mensagens() {
            let Some(msg) = b.mensagem(mensagem) else {
                continue;
            };
            self.notificar(Nova {
                conta: msg.autor,
                tipo: "envio_falhou",
                turma: Some(msg.turma.clone()),
                titulo: format!(
                    "O e-mail \"{}\" não chegou para {n} {}",
                    msg.assunto,
                    if n == 1 { "aluno" } else { "alunos" }
                ),
                texto: "Eles veem a mensagem no Gandr. Dá para reenviar só para eles.".into(),
                link: format!(
                    "/editor/painel.html?turma={}#parte=mensagens&mensagem={mensagem}",
                    msg.turma
                ),
                grupo: Some(format!("falhou:{mensagem}")),
                ..Default::default()
            });
        }
        let _ = agora;
    }

    /// O resumo do dia, para quem tem tipos no canal `resumo`.
    pub(super) fn mandar_resumos(&self, agora: i64) -> usize {
        let Some(b) = self.interno.banco.as_ref() else {
            return 0;
        };
        if self.email_efetivo().is_none() {
            return 0;
        }
        let fuso = self.interno.config.fuso_minutos;
        let mut n = 0;
        for (conta, itens) in b.resumos_na_hora(agora, fuso) {
            let Some(c) = b.conta(conta) else { continue };
            let ctx = Contexto {
                endereco: self.interno.config.endereco.clone(),
                servidor: self.interno.config.nome.clone(),
                cor: "#1f9e66".into(),
                ..Default::default()
            };
            let titulo = format!(
                "Resumo do dia: {} {}",
                itens.len(),
                if itens.len() == 1 {
                    "novidade"
                } else {
                    "novidades"
                }
            );
            let mut miolo = String::from("<ul style=\"margin:0 0 16px;padding-left:20px\">");
            let mut texto = String::new();
            for (t, x, turma) in &itens {
                miolo += &format!("<li style=\"margin:0 0 10px\"><strong>{}</strong><br><span class=\"g-mudo\" style=\"color:#6f6a60\">{}{}</span></li>", m::escapar(t), if turma.is_empty() { String::new() } else { format!("{}: ", m::escapar(turma)) }, m::escapar(x));
                texto += &format!(
                    "- {t}\n  {}{x}\n",
                    if turma.is_empty() {
                        String::new()
                    } else {
                        format!("{turma}: ")
                    }
                );
            }
            miolo += "</ul>";
            let link = self.link_absoluto("/editor/turmas.html#notificacoes");
            let prefs = self.link_absoluto("/editor/turmas.html#preferencias");
            let rodape = format!(
                "<a href=\"{}\" style=\"color:inherit\">Mudar o que recebo por e-mail</a>.",
                m::escapar(&prefs)
            );
            let html = m::pagina_html(
                &ctx,
                &titulo,
                &texto,
                &miolo,
                Some(("Abrir as notificações", &link)),
                &rodape,
                false,
            );
            let msg = Mensagem {
                para: c.email.clone(),
                assunto: titulo.clone(),
                corpo: format!("{titulo}\n\n{texto}\nAbrir as notificações: {link}\n\nMudar o que recebo por e-mail: {prefs}"),
                tipo: "resumo".into(),
                html: Some(html),
                descadastro: None,
                ..Default::default()
            };
            if b.enfileirar_email_com(
                &msg,
                agora,
                NaFilaCom {
                    sai: agora,
                    conta: Some(conta),
                    ..Default::default()
                },
            )
            .is_ok()
            {
                n += 1;
            }
        }
        n
    }
}

impl Servidor {
    /// As ações do professor sobre mensagens, modelos e regras (as rotas
    /// `POST turmas/{id}/mensagens/...`). `None`: não é uma delas.
    #[allow(clippy::redundant_closure_call)]
    pub(super) fn acao_de_mensagem(
        &self,
        b: &Banco,
        turma: &crate::turmas::Turma,
        conta: &crate::contas::Conta,
        acao: &str,
        j: &Json,
        agora: i64,
    ) -> Option<Result<Json, Falha>> {
        let id = || {
            j.obter("id")
                .and_then(Json::inteiro)
                .ok_or_else(|| falha(400, "falta a mensagem (`id`)"))
        };
        let da_turma = |id: i64| {
            b.mensagem(id)
                .filter(|m| m.turma == turma.id)
                .ok_or_else(|| falha(404, "mensagem não encontrada"))
        };
        let r = match acao {
            "mensagens/salvar" => (|| {
                let existente = j.obter("id").and_then(Json::inteiro);
                let id = b
                    .salvar_mensagem(existente, &turma.id, conta.id, j, agora)
                    .map_err(|e| falha(400, e))?;
                Ok(Json::objeto().com("id", id).com("salva", agora))
            })(),
            "mensagens/destinatarios" => {
                let destino = j.obter("destino").cloned().unwrap_or(Json::objeto());
                let atividade = j.obter("atividade").and_then(Json::inteiro);
                let lista = b.destinatarios(&turma.id, &destino, atividade, agora);
                let todos: Vec<Json> = b
                    .alunos_para_mensagem(&turma.id, None, agora)
                    .into_iter()
                    .map(|(d, _)| d.json())
                    .collect();
                Ok(Json::objeto()
                    .com(
                        "destinatarios",
                        Json::Lista(lista.iter().map(Destinatario::json).collect()),
                    )
                    .com("alunos", Json::Lista(todos)))
            }
            "mensagens/previa" => (|| {
                let msg = self.mensagem_do_pedido(b, &turma.id, conta, j, agora)?;
                let ctx =
                    self.contexto(b, &turma.id, &conta.nome, msg.atividade, msg.nota_no_email);
                let alunos = b.destinatarios(&turma.id, &msg.destino, msg.atividade, agora);
                let quem = j.obter("conta").and_then(Json::inteiro);
                let d = quem
                    .and_then(|c| alunos.iter().find(|a| a.conta == c).cloned())
                    .or_else(|| alunos.first().cloned())
                    .unwrap_or(Destinatario {
                        conta: 0,
                        nome: "Ana Souza".into(),
                        email: "aluno@exemplo.test".into(),
                        nota: Some(8.5),
                        maximo: 10.0,
                        tentativas: 1,
                        visto: Some(agora - 3 * 86_400),
                        ultimo_erro: Some("E3002".into()),
                    });
                let escuro = j.obter("escuro").and_then(Json::logico).unwrap_or(false);
                // quem fica sem dado, para a tela avisar antes de enviar
                let faltam: Vec<Json> = alunos
                    .iter()
                    .filter_map(|a| {
                        self.email_da_mensagem(b, &msg, &ctx, a, false, agora)
                            .err()
                            .map(|f| {
                                Json::objeto()
                                    .com("conta", a.conta)
                                    .com("nome", a.nome.as_str())
                                    .com("campos", f.join(", "))
                            })
                    })
                    .collect();
                let base = Json::objeto()
                    .com("aluno", d.json())
                    .com("total", alunos.len() as i64)
                    .com("faltam", Json::Lista(faltam))
                    .com("remetente", format!("{}, {}", conta.nome, ctx.turma))
                    .com(
                        "endereco_remetente",
                        self.email_efetivo()
                            .map(|(e, _)| email::endereco(&e.remetente).to_string())
                            .unwrap_or_default(),
                    );
                Ok(
                    match self.email_da_mensagem(b, &msg, &ctx, &d, escuro, agora) {
                        Ok((assunto, pre, html, texto)) => base
                            .com("assunto", assunto)
                            .com("pre", pre)
                            .com("html", html)
                            .com("texto", texto),
                        Err(f) => base.com("falta", f.join(", ")),
                    },
                )
            })(),
            "mensagens/teste" => (|| {
                let msg = self.mensagem_do_pedido(b, &turma.id, conta, j, agora)?;
                let (e, _) = self
                    .email_efetivo()
                    .ok_or_else(|| falha(409, "o e-mail do servidor não está configurado"))?;
                let ctx =
                    self.contexto(b, &turma.id, &conta.nome, msg.atividade, msg.nota_no_email);
                let alunos = b.destinatarios(&turma.id, &msg.destino, msg.atividade, agora);
                let quem = j.obter("conta").and_then(Json::inteiro);
                let d = quem
                    .and_then(|c| alunos.iter().find(|a| a.conta == c).cloned())
                    .or_else(|| alunos.first().cloned())
                    .ok_or_else(|| falha(409, "escolha ao menos um aluno para a prévia"))?;
                let (assunto, _, html, texto) = self
                    .email_da_mensagem(b, &msg, &ctx, &d, false, agora)
                    .map_err(|f| {
                        falha(409, format!("falta o dado de {}: {}", d.nome, f.join(", ")))
                    })?;
                let m = Mensagem {
                    para: conta.email.clone(),
                    assunto: format!("[Teste] {assunto}"),
                    corpo: texto,
                    tipo: "teste".into(),
                    html: Some(html),
                    nome_remetente: Some(format!("{}, {}", conta.nome, ctx.turma)),
                    ..Default::default()
                };
                let id = format!("gandr-teste-{agora}-{}", conta.id);
                let pronto = email::montar(&e.remetente, &m, agora, &id);
                email::enviar(&e, &conta.email, &pronto, &id)
                    .map_err(|x| falha(502, email::traduzir_erro_smtp(&x)))?;
                Ok(Json::objeto()
                    .com("ok", true)
                    .com("para", conta.email.as_str()))
            })(),
            "mensagens/enviar" => (|| {
                let id = id()?;
                let msg = da_turma(id)?;
                if msg.assunto.trim().is_empty() {
                    return Err(falha(400, "falta o assunto"));
                }
                if m::resumo_do_corpo(&msg.corpo).trim().is_empty() {
                    return Err(falha(400, "falta o texto da mensagem"));
                }
                let lista = b.destinatarios(&turma.id, &msg.destino, msg.atividade, agora);
                if lista.is_empty() {
                    return Err(falha(
                        400,
                        "nenhum aluno nessa situação. Mude a situação ou escolha os alunos",
                    ));
                }
                let sai = match j.obter("quando").and_then(Json::inteiro) {
                    Some(q) if q > agora + 30 => q,
                    _ => {
                        agora
                            + j.obter("desfazer")
                                .and_then(Json::inteiro)
                                .unwrap_or(10)
                                .clamp(0, 30)
                    }
                };
                b.agendar_mensagem(id, &turma.id, sai, agora)
                    .map_err(|e| falha(409, e))?;
                Ok(Json::objeto()
                    .com("id", id)
                    .com("sai", sai)
                    .com("para", lista.len() as i64))
            })(),
            "mensagens/cancelar" => (|| {
                let id = id()?;
                b.cancelar_mensagem(id, &turma.id, agora)
                    .map_err(|e| falha(409, e))?;
                Ok(Json::objeto().com("id", id).com("estado", "rascunho"))
            })(),
            "mensagens/apagar" => (|| {
                b.apagar_rascunho(id()?, &turma.id)
                    .map_err(|e| falha(409, e))?;
                Ok(Json::objeto().com("ok", true))
            })(),
            "mensagens/reenviar" => (|| {
                let id = id()?;
                da_turma(id)?;
                let n = b.reenviar_falhas(id, agora).map_err(|e| falha(500, e))?;
                Ok(Json::objeto().com("voltaram", n as i64))
            })(),
            "modelos/salvar" => (|| {
                let corpo = j.obter("corpo").cloned().unwrap_or(Json::Lista(vec![]));
                let id = b
                    .salvar_modelo(
                        &turma.id,
                        conta.id,
                        j.obter("nome").and_then(Json::texto).unwrap_or(""),
                        j.obter("assunto").and_then(Json::texto).unwrap_or(""),
                        &corpo,
                        j.obter("da_turma").and_then(Json::logico).unwrap_or(true),
                        agora,
                    )
                    .map_err(|e| falha(400, e))?;
                Ok(Json::objeto().com("id", id))
            })(),
            "modelos/apagar" => (|| {
                b.apagar_modelo(&turma.id, conta.id, id()?)
                    .map_err(|e| falha(400, e))?;
                Ok(Json::objeto().com("ok", true))
            })(),
            "regras/salvar" => (|| {
                b.salvar_regra(
                    &turma.id,
                    j.obter("tipo").and_then(Json::texto).unwrap_or(""),
                    j,
                    agora,
                )
                .map_err(|e| falha(400, e))?;
                Ok(b.regras(&turma.id))
            })(),
            "regras/ensaiar" => (|| {
                let tipo = j.obter("tipo").and_then(Json::texto).unwrap_or("");
                let nomes: HashMap<i64, String> = b
                    .membros(&turma.id)
                    .into_iter()
                    .map(|p| (p.conta.id, p.conta.nome))
                    .collect();
                let titulos: HashMap<i64, String> = b
                    .atividades_da_turma(&turma.id)
                    .into_iter()
                    .map(|a| (a.id, a.titulo))
                    .collect();
                let lista: Vec<Json> = self
                    .quem_a_regra_pega(b, &turma.id, tipo, 0, agora)
                    .into_iter()
                    .map(|(c, a)| {
                        Json::objeto()
                            .com("conta", c)
                            .com("nome", nomes.get(&c).cloned().unwrap_or_default())
                            .com(
                                "atividade",
                                titulos
                                    .get(&a)
                                    .cloned()
                                    .map(Json::from)
                                    .unwrap_or(Json::Nulo),
                            )
                            .com(
                                "teto",
                                b.automaticas_do_dia(c, agora) >= m::TETO_DE_AUTOMATICAS,
                            )
                    })
                    .collect();
                Ok(Json::objeto().com("receberiam", Json::Lista(lista)))
            })(),
            _ => return None,
        };
        Some(r)
    }

    /// A mensagem do pedido: a guardada (se veio `id`) com o que a tela mudou
    /// por cima, sem gravar.
    fn mensagem_do_pedido(
        &self,
        b: &Banco,
        turma: &str,
        conta: &crate::contas::Conta,
        j: &Json,
        agora: i64,
    ) -> Result<Guardada, Falha> {
        let base = j
            .obter("id")
            .and_then(Json::inteiro)
            .and_then(|i| b.mensagem(i))
            .filter(|g| g.turma == turma);
        let corpo = m::validar_corpo(j.obter("corpo").unwrap_or(&Json::Lista(vec![])))
            .map_err(|e| falha(400, e))?;
        Ok(Guardada {
            id: base.as_ref().map(|g| g.id).unwrap_or(0),
            turma: turma.to_string(),
            autor: conta.id,
            autor_nome: conta.nome.clone(),
            tipo: j
                .obter("tipo")
                .and_then(Json::texto)
                .unwrap_or("mensagem")
                .to_string(),
            assunto: j
                .obter("assunto")
                .and_then(Json::texto)
                .unwrap_or("")
                .to_string(),
            pre: j
                .obter("pre")
                .and_then(Json::texto)
                .unwrap_or("")
                .to_string(),
            corpo,
            destino: j
                .obter("destino")
                .cloned()
                .unwrap_or(Json::objeto().com("tipo", "turma")),
            atividade: j.obter("atividade").and_then(Json::inteiro),
            estado: "rascunho".into(),
            sai: None,
            criada: agora,
            atualizada: agora,
            enviada: None,
            fixada: false,
            entrega: None,
            nota_no_email: j
                .obter("nota_no_email")
                .and_then(Json::logico)
                .unwrap_or(false),
            responder: j.obter("responder").and_then(Json::logico).unwrap_or(false),
        })
    }
}

impl Servidor {
    /// As mensagens que o aluno recebeu, cada uma com os valores dos campos
    /// dele (o nome, a nota, o prazo), para a tela montar o texto.
    pub(super) fn mensagens_para_o_aluno(&self, b: &Banco, turma: &str, conta: i64) -> Json {
        let agora = tempo::agora();
        let lista = b.mensagens_do_aluno(turma, conta);
        let itens: Vec<Json> = lista
            .obter("mensagens")
            .and_then(Json::lista)
            .unwrap_or(&[])
            .iter()
            .map(|msg| {
                let atividade = msg.obter("atividade").and_then(Json::inteiro);
                let autor = msg.obter("autor_nome").and_then(Json::texto).unwrap_or("");
                let nota = msg
                    .obter("nota_no_email")
                    .and_then(Json::logico)
                    .unwrap_or(false);
                let ctx = self.contexto(b, turma, autor, atividade, nota);
                let d = b
                    .alunos_para_mensagem(turma, atividade, agora)
                    .into_iter()
                    .map(|(d, _)| d)
                    .find(|d| d.conta == conta);
                let mut campos = Json::objeto();
                if let Some(d) = d {
                    for (k, v) in m::dados_de(&d, &ctx, agora) {
                        campos.inserir(k, v);
                    }
                }
                msg.clone().com("campos", campos)
            })
            .collect();
        Json::objeto().com("mensagens", Json::Lista(itens))
    }

    /// Atividade nova: os alunos ficam sabendo (a prova, como prova marcada).
    pub(super) fn avisar_atividade_nova(
        &self,
        b: &Banco,
        turma: &crate::turmas::Turma,
        conta: &crate::contas::Conta,
        a: &crate::atividades::Atividade,
    ) {
        let prova = a.prova().is_some();
        let quando = a
            .prazo
            .map(|p| m::prazo_por_extenso(p, self.interno.config.fuso_minutos));
        let inicio = a
            .abre
            .map(|p| m::prazo_por_extenso(p, self.interno.config.fuso_minutos));
        self.notificar_alunos(b, &turma.id, |aluno| Nova {
            conta: aluno,
            tipo: if prova { "prova" } else { "atividade" },
            turma: Some(turma.id.clone()),
            titulo: if prova {
                format!("Prova marcada: {}", a.titulo)
            } else {
                format!("Atividade nova: {}", a.titulo)
            },
            titulo_varios: None,
            texto: match (prova, &inicio, &quando) {
                (true, Some(i), _) => format!("Abre {i}."),
                (false, _, Some(q)) => format!("O prazo é {q}."),
                _ => "Sem prazo.".into(),
            },
            link: format!("/editor/turmas.html#abrir={}", turma.id),
            grupo: None,
            autor: Some(conta.nome.clone()),
        });
    }

    /// O prazo mudou: aviso essencial para os alunos.
    pub(super) fn avisar_prazo_mudou(
        &self,
        b: &Banco,
        turma: &crate::turmas::Turma,
        a: &crate::atividades::Atividade,
    ) {
        let quando = a
            .prazo
            .map(|p| m::prazo_por_extenso(p, self.interno.config.fuso_minutos))
            .unwrap_or_else(|| "sem prazo".into());
        self.notificar_alunos(b, &turma.id, |aluno| Nova {
            conta: aluno,
            tipo: "prazo_mudou",
            turma: Some(turma.id.clone()),
            titulo: format!("O prazo da {} mudou", a.titulo),
            titulo_varios: None,
            texto: format!("O prazo agora é {quando}."),
            link: format!("/editor/turmas.html#abrir={}", turma.id),
            grupo: Some(format!("prazo:{}", a.id)),
            autor: None,
        });
    }

    /// Dica do professor para alguns alunos.
    pub(super) fn avisar_dica(
        &self,
        turma: &str,
        professor: &str,
        exercicio: &str,
        usuarios: &[String],
        texto: &str,
    ) {
        let titulo = self
            .titulos()
            .get(exercicio)
            .cloned()
            .unwrap_or_else(|| exercicio.to_string());
        for u in usuarios {
            let Some(conta) = u.strip_prefix("conta:").and_then(|x| x.parse::<i64>().ok()) else {
                continue;
            };
            self.notificar(Nova {
                conta,
                tipo: "dica",
                turma: Some(turma.to_string()),
                titulo: format!("Dica de {professor} em {titulo}"),
                titulo_varios: None,
                texto: texto.chars().take(400).collect(),
                link: format!("/editor/turmas.html#abrir={turma}"),
                grupo: None,
                autor: Some(professor.to_string()),
            });
        }
    }

    /// Uma entrega: o professor vê junto por atividade, e o aluno recebe o
    /// comprovante com data e hora.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn avisar_entrega(
        &self,
        a: &crate::atividades::Atividade,
        usuario: &str,
        nome: &str,
        nota: f64,
        agora: i64,
        atrasada: bool,
        detalhes: &Json,
    ) {
        let Some(b) = self.interno.banco.as_ref() else {
            return;
        };
        let Some(conta) = usuario
            .strip_prefix("conta:")
            .and_then(|x| x.parse::<i64>().ok())
        else {
            return;
        };
        let falta_avaliar = detalhes
            .obter("observacoes")
            .and_then(Json::lista)
            .unwrap_or(&[])
            .iter()
            .any(|o| {
                o.texto()
                    .is_some_and(|t| t.starts_with("falta avaliar à mão"))
            });
        let n = |x: f64| {
            let t = format!("{x:.1}");
            t.trim_end_matches(".0").replace('.', ",")
        };
        self.notificar_professores(b, &a.turma, Some(conta), |p| Nova {
            conta: p,
            tipo: if falta_avaliar { "avaliar" } else { "entrega" },
            turma: Some(a.turma.clone()),
            titulo: if falta_avaliar {
                format!("{nome} entregou a {}: falta corrigir", a.titulo)
            } else {
                format!("{nome} entregou a {}", a.titulo)
            },
            titulo_varios: Some(if falta_avaliar {
                format!("{{n}} entregas da {} para corrigir", a.titulo)
            } else {
                format!("{{n}} entregas na {}", a.titulo)
            }),
            texto: format!(
                "{nome}, nota {} de {}{}",
                n(nota),
                n(a.nota_maxima),
                if atrasada { ", atrasada" } else { "" }
            ),
            link: format!(
                "/editor/painel.html?turma={}#parte=corrigir&atividade={}&conta={conta}",
                a.turma, a.id
            ),
            grupo: Some(format!(
                "{}:{}",
                if falta_avaliar { "avaliar" } else { "entrega" },
                a.id
            )),
            autor: Some(nome.to_string()),
        });
        self.notificar(Nova {
            conta,
            tipo: "comprovante",
            turma: Some(a.turma.clone()),
            titulo: format!("Entrega da {} recebida", a.titulo),
            titulo_varios: None,
            texto: format!(
                "Recebida em {}, nota {} de {}{}.",
                self.data(agora),
                n(nota),
                n(a.nota_maxima),
                if atrasada {
                    ", com desconto por atraso"
                } else {
                    ""
                }
            ),
            link: format!("/editor/turmas.html#abrir={}", a.turma),
            grupo: None,
            autor: None,
        });
    }
}

/// O tipo da notificação de uma mensagem.
pub(super) fn tipo_da_notificacao(msg: &Guardada) -> &'static str {
    if msg.tipo == "aviso" {
        "aviso"
    } else if msg.entrega.is_some() {
        "retorno"
    } else {
        "mensagem"
    }
}

/// Onde a mensagem abre no Gandr, para o aluno.
pub(super) fn link_da_mensagem(msg: &Guardada) -> String {
    format!(
        "/editor/turmas.html#abrir={}&mensagem={}",
        msg.turma, msg.id
    )
}

fn texto_do_rodape(ctx: &Contexto, tipo: &avisos::Tipo, prefs: &str) -> String {
    let base = if ctx.turma.is_empty() {
        format!(
            "Você recebeu este e-mail porque tem conta no Gandr de {}.",
            ctx.servidor
        )
    } else {
        format!(
            "Você recebeu este e-mail porque está na turma {} no Gandr de {}.",
            ctx.turma, ctx.servidor
        )
    };
    if tipo.essencial {
        format!("{base} Este aviso não pode ser desligado: {}", tipo.porque)
    } else {
        format!("{base} Mudar o que recebo por e-mail: {prefs}")
    }
}
