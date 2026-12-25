//! As notificações da plataforma: cada acontecimento (uma entrega, uma dica,
//! uma mensagem do professor) vira um registro por pessoa, que aparece no
//! sino e na central. O e-mail é outro canal da mesma notificação: sai pela
//! fila do servidor, e só quando a preferência da pessoa pede.
//!
//! Os canais de cada tipo são `tudo` (plataforma e e-mail), `plataforma`,
//! `resumo` (plataforma e o resumo do dia por e-mail) e `nada`. Os tipos
//! essenciais não descem para `nada`.
//!
//! O e-mail de um aviso que não é urgente espera 10 minutos: se a pessoa ler
//! na plataforma antes disso, ele não sai. No horário de descanso da pessoa,
//! o e-mail espera o fim do descanso.

use crate::banco::{erro, Banco};
use crate::json::Json;
use rusqlite::{params, OptionalExtension};

/// Quanto espera o e-mail de um aviso não urgente.
pub const ESPERA_DO_EMAIL: i64 = 10 * 60;
/// Janela em que o mesmo tipo, na mesma atividade, junta numa notificação só.
pub const JANELA_DO_GRUPO: i64 = 6 * 3600;
/// Arquivadas somem depois de 90 dias.
const VIDA_DA_ARQUIVADA: i64 = 90 * 86_400;

/// Um tipo de notificação: para quem, o nome na tela, o canal padrão, se é
/// essencial e se o e-mail sai na hora.
#[derive(Debug, Clone, Copy)]
pub struct Tipo {
    pub id: &'static str,
    pub para: &'static str,
    pub nome: &'static str,
    pub padrao: &'static str,
    pub essencial: bool,
    pub na_hora: bool,
    /// Vai para a aba "Precisa de você".
    pub precisa: bool,
    /// Por que não desliga (só nos essenciais).
    pub porque: &'static str,
}

#[allow(clippy::too_many_arguments)]
const fn t(
    id: &'static str,
    para: &'static str,
    nome: &'static str,
    padrao: &'static str,
    essencial: bool,
    na_hora: bool,
    precisa: bool,
    porque: &'static str,
) -> Tipo {
    Tipo {
        id,
        para,
        nome,
        padrao,
        essencial,
        na_hora,
        precisa,
        porque,
    }
}

pub const TIPOS: &[Tipo] = &[
    // professor
    t(
        "mensagem_aluno",
        "professor",
        "Mensagem ou resposta de aluno",
        "tudo",
        false,
        false,
        true,
        "",
    ),
    t(
        "entrega",
        "professor",
        "Entrega recebida",
        "plataforma",
        false,
        false,
        false,
        "",
    ),
    t(
        "avaliar",
        "professor",
        "Entrega para avaliar à mão",
        "plataforma",
        false,
        false,
        true,
        "",
    ),
    t(
        "erro_comum",
        "professor",
        "Vários alunos com o mesmo erro",
        "plataforma",
        false,
        false,
        true,
        "",
    ),
    t(
        "prova_alerta",
        "professor",
        "Durante a prova: saiu da janela ou colou",
        "plataforma",
        false,
        true,
        true,
        "",
    ),
    t(
        "aluno_entrou",
        "professor",
        "Aluno entrou na turma",
        "resumo",
        false,
        false,
        false,
        "",
    ),
    t(
        "envio",
        "professor",
        "Envio agendado saiu",
        "plataforma",
        false,
        false,
        false,
        "",
    ),
    t(
        "envio_falhou",
        "professor",
        "Envio falhou para algum aluno",
        "tudo",
        true,
        true,
        true,
        "Sem esse aviso, o aluno fica sem a mensagem e ninguém percebe.",
    ),
    t(
        "regra",
        "professor",
        "Mensagem automática rodou",
        "resumo",
        false,
        false,
        false,
        "",
    ),
    // aluno
    t(
        "aviso",
        "aluno",
        "Aviso do professor para a turma",
        "tudo",
        false,
        false,
        false,
        "",
    ),
    t(
        "mensagem",
        "aluno",
        "Mensagem do professor só para você",
        "tudo",
        true,
        true,
        true,
        "É o professor falando com você; pode custar nota se passar.",
    ),
    t(
        "retorno",
        "aluno",
        "Retorno e nota dada à mão",
        "tudo",
        false,
        false,
        false,
        "",
    ),
    t(
        "dica",
        "aluno",
        "Dica do professor",
        "tudo",
        false,
        false,
        false,
        "",
    ),
    t(
        "atividade",
        "aluno",
        "Atividade nova",
        "resumo",
        false,
        false,
        false,
        "",
    ),
    t(
        "prazo",
        "aluno",
        "Prazo chegando, sem entrega sua",
        "tudo",
        false,
        true,
        false,
        "",
    ),
    t(
        "prazo_mudou",
        "aluno",
        "Prazo mudou",
        "tudo",
        true,
        true,
        false,
        "Um prazo antecipado pode custar a nota.",
    ),
    t(
        "comprovante",
        "aluno",
        "Comprovante de entrega",
        "plataforma",
        true,
        false,
        false,
        "É a prova de que a entrega chegou, com data e hora.",
    ),
    t(
        "prova",
        "aluno",
        "Prova marcada ou começando",
        "tudo",
        true,
        true,
        false,
        "Perder a hora da prova custa a nota.",
    ),
];

pub fn tipo(id: &str) -> Option<&'static Tipo> {
    TIPOS.iter().find(|t| t.id == id)
}

pub const CANAIS: &[&str] = &["tudo", "plataforma", "resumo", "nada"];

/// Uma notificação para criar.
#[derive(Debug, Clone, Default)]
pub struct Nova {
    pub conta: i64,
    pub tipo: &'static str,
    pub turma: Option<String>,
    pub titulo: String,
    /// O título quando junta várias, com `{n}` no lugar da quantidade.
    pub titulo_varios: Option<String>,
    pub texto: String,
    /// O lugar exato no Gandr (caminho a partir da raiz do servidor).
    pub link: String,
    /// A chave que junta as do mesmo tipo (por exemplo `entrega:12`).
    pub grupo: Option<String>,
    pub autor: Option<String>,
}

/// As preferências gerais de uma conta.
#[derive(Debug, Clone, PartialEq)]
pub struct Geral {
    /// Minutos do dia em que começa e termina o descanso (no fuso do servidor).
    pub descanso_de: i64,
    pub descanso_ate: i64,
    pub descanso_ligado: bool,
    /// A hora do resumo do dia (0 a 23).
    pub resumo_hora: i64,
    /// Manda o e-mail sem esperar os 10 minutos.
    pub email_sempre: bool,
    pub silenciadas: Vec<String>,
    pub ultimo_resumo: i64,
    pub token: String,
}

impl Default for Geral {
    fn default() -> Self {
        Geral {
            descanso_de: 22 * 60,
            descanso_ate: 7 * 60,
            descanso_ligado: true,
            resumo_hora: 18,
            email_sempre: false,
            silenciadas: Vec::new(),
            ultimo_resumo: 0,
            token: String::new(),
        }
    }
}

impl Geral {
    pub fn json(&self) -> Json {
        Json::objeto()
            .com("descanso_de", self.descanso_de)
            .com("descanso_ate", self.descanso_ate)
            .com("descanso_ligado", self.descanso_ligado)
            .com("resumo_hora", self.resumo_hora)
            .com("email_sempre", self.email_sempre)
            .com(
                "silenciadas",
                Json::Lista(
                    self.silenciadas
                        .iter()
                        .map(|s| Json::from(s.as_str()))
                        .collect(),
                ),
            )
    }
}

/// Os segundos do horário local em que o descanso acaba, se `agora` cai nele;
/// `fuso` em minutos.
pub fn fim_do_descanso(g: &Geral, agora: i64, fuso: i64) -> Option<i64> {
    if !g.descanso_ligado || g.descanso_de == g.descanso_ate {
        return None;
    }
    let local = agora + fuso * 60;
    let minuto = local.rem_euclid(86_400) / 60;
    let dentro = if g.descanso_de < g.descanso_ate {
        minuto >= g.descanso_de && minuto < g.descanso_ate
    } else {
        minuto >= g.descanso_de || minuto < g.descanso_ate
    };
    if !dentro {
        return None;
    }
    let mut falta = g.descanso_ate - minuto;
    if falta <= 0 {
        falta += 24 * 60;
    }
    Some(agora + falta * 60 - local.rem_euclid(60))
}

/// O que a notificação faz no e-mail, decidido pelas preferências.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Destino {
    /// Não guarda (canal `nada`).
    Nada,
    /// Só na plataforma.
    Plataforma,
    /// Plataforma e o resumo do dia.
    Resumo,
    /// Plataforma e e-mail, saindo neste momento.
    Email(i64),
}

impl Banco {
    /// As preferências gerais da conta (cria o token de descadastro na
    /// primeira vez).
    pub fn preferencias_gerais(&self, conta: i64) -> Geral {
        let lido = self
            .c()
            .query_row(
                "SELECT descanso_de, descanso_ate, descanso_ligado, resumo_hora, email_sempre,
                        silenciadas, ultimo_resumo, token
                 FROM preferencia_geral WHERE conta = ?1",
                [conta],
                |r| {
                    Ok(Geral {
                        descanso_de: r.get(0)?,
                        descanso_ate: r.get(1)?,
                        descanso_ligado: r.get::<_, i64>(2)? != 0,
                        resumo_hora: r.get(3)?,
                        email_sempre: r.get::<_, i64>(4)? != 0,
                        silenciadas: r
                            .get::<_, String>(5)?
                            .split(',')
                            .filter(|s| !s.is_empty())
                            .map(String::from)
                            .collect(),
                        ultimo_resumo: r.get(6)?,
                        token: r.get(7)?,
                    })
                },
            )
            .optional()
            .ok()
            .flatten();
        match lido {
            Some(g) => g,
            None => {
                let g = Geral {
                    token: crate::aleatorio::identificador(24).unwrap_or_default(),
                    ..Geral::default()
                };
                let _ = self.gravar_geral(conta, &g);
                g
            }
        }
    }

    fn gravar_geral(&self, conta: i64, g: &Geral) -> Result<(), String> {
        self.c()
            .execute(
                "INSERT INTO preferencia_geral (conta, descanso_de, descanso_ate, descanso_ligado, resumo_hora,
                     email_sempre, silenciadas, ultimo_resumo, token)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
                 ON CONFLICT (conta) DO UPDATE SET descanso_de = ?2, descanso_ate = ?3, descanso_ligado = ?4,
                     resumo_hora = ?5, email_sempre = ?6, silenciadas = ?7, ultimo_resumo = ?8, token = ?9",
                params![
                    conta,
                    g.descanso_de,
                    g.descanso_ate,
                    g.descanso_ligado as i64,
                    g.resumo_hora,
                    g.email_sempre as i64,
                    g.silenciadas.join(","),
                    g.ultimo_resumo,
                    g.token
                ],
            )
            .map(|_| ())
            .map_err(erro)
    }

    /// Muda as preferências gerais com o que vier no JSON.
    pub fn mudar_preferencias_gerais(&self, conta: i64, j: &Json) -> Result<Geral, String> {
        let mut g = self.preferencias_gerais(conta);
        let minuto = |n: &str| {
            j.obter(n)
                .and_then(Json::inteiro)
                .filter(|m| (0..24 * 60).contains(m))
        };
        if let Some(m) = minuto("descanso_de") {
            g.descanso_de = m;
        }
        if let Some(m) = minuto("descanso_ate") {
            g.descanso_ate = m;
        }
        if let Some(v) = j.obter("descanso_ligado").and_then(Json::logico) {
            g.descanso_ligado = v;
        }
        if let Some(h) = j
            .obter("resumo_hora")
            .and_then(Json::inteiro)
            .filter(|h| (0..24).contains(h))
        {
            g.resumo_hora = h;
        }
        if let Some(v) = j.obter("email_sempre").and_then(Json::logico) {
            g.email_sempre = v;
        }
        self.gravar_geral(conta, &g)?;
        Ok(g)
    }

    /// Silencia ou volta a ouvir uma turma (os essenciais continuam).
    pub fn silenciar_turma(
        &self,
        conta: i64,
        turma: &str,
        silenciada: bool,
    ) -> Result<Geral, String> {
        let mut g = self.preferencias_gerais(conta);
        g.silenciadas.retain(|t| t != turma);
        if silenciada {
            g.silenciadas.push(turma.to_string());
        }
        self.gravar_geral(conta, &g)?;
        Ok(g)
    }

    /// O canal de um tipo para a conta: o da turma, o geral ou o padrão.
    pub fn canal(&self, conta: i64, tipo: &Tipo, turma: Option<&str>) -> String {
        let c = self.c();
        let busca = |t: &str| -> Option<String> {
            c.query_row(
                "SELECT canal FROM preferencia WHERE conta = ?1 AND tipo = ?2 AND turma = ?3",
                params![conta, tipo.id, t],
                |r| r.get(0),
            )
            .optional()
            .ok()
            .flatten()
        };
        let canal = turma
            .and_then(busca)
            .or_else(|| busca(""))
            .unwrap_or_else(|| tipo.padrao.to_string());
        if tipo.essencial && canal == "nada" {
            "plataforma".into()
        } else {
            canal
        }
    }

    /// Grava o canal de um tipo (geral, com `turma` vazia, ou de uma turma).
    /// `None` apaga a da turma e volta para a geral.
    pub fn mudar_canal(
        &self,
        conta: i64,
        tipo: &str,
        turma: &str,
        canal: Option<&str>,
    ) -> Result<(), String> {
        let t = self::tipo(tipo).ok_or("tipo de notificação desconhecido")?;
        let c = self.c();
        match canal {
            None => c
                .execute(
                    "DELETE FROM preferencia WHERE conta = ?1 AND tipo = ?2 AND turma = ?3",
                    params![conta, tipo, turma],
                )
                .map(|_| ())
                .map_err(erro),
            Some(canal) => {
                if !CANAIS.contains(&canal) {
                    return Err("canal: tudo, plataforma, resumo ou nada".into());
                }
                if t.essencial && canal == "nada" {
                    return Err(format!(
                        "{} é essencial e não desliga. {}",
                        t.nome, t.porque
                    ));
                }
                c.execute(
                    "INSERT INTO preferencia (conta, tipo, turma, canal) VALUES (?1, ?2, ?3, ?4)
                     ON CONFLICT (conta, tipo, turma) DO UPDATE SET canal = ?4",
                    params![conta, tipo, turma, canal],
                )
                .map(|_| ())
                .map_err(erro)
            }
        }
    }

    /// As preferências da conta para a tela: os tipos do papel, o canal geral
    /// de cada um e o que muda por turma.
    pub fn preferencias_json(&self, conta: i64, papel: &str) -> Json {
        let g = self.preferencias_gerais(conta);
        let mut por_turma = Json::objeto();
        let linhas: Vec<(String, String, String)> = {
            let c = self.c();
            let r = c
                .prepare(
                    "SELECT tipo, turma, canal FROM preferencia WHERE conta = ?1 AND turma <> ''",
                )
                .and_then(|mut q| {
                    q.query_map([conta], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
                        .map(|l| l.filter_map(Result::ok).collect())
                })
                .unwrap_or_default();
            r
        };
        for (tipo, turma, canal) in linhas {
            por_turma.inserir(&format!("{turma}:{tipo}"), canal);
        }
        let tipos: Vec<Json> = TIPOS
            .iter()
            .filter(|t| t.para == papel)
            .map(|t| {
                Json::objeto()
                    .com("id", t.id)
                    .com("nome", t.nome)
                    .com("padrao", t.padrao)
                    .com("canal", self.canal(conta, t, None))
                    .com("essencial", t.essencial)
                    .com("porque", t.porque)
            })
            .collect();
        g.json()
            .com("tipos", Json::Lista(tipos))
            .com("por_turma", por_turma)
    }

    /// Desliga o e-mail de um tipo pelo link do rodapé (sem login: vale o
    /// token da conta). Devolve o nome do tipo.
    pub fn descadastrar(&self, token: &str, tipo: &str) -> Result<&'static str, String> {
        if token.len() < 16 {
            return Err("link inválido".into());
        }
        let conta: i64 = self
            .c()
            .query_row(
                "SELECT conta FROM preferencia_geral WHERE token = ?1",
                [token],
                |r| r.get(0),
            )
            .optional()
            .map_err(erro)?
            .ok_or("link inválido")?;
        let t = self::tipo(tipo).ok_or("link inválido")?;
        if t.essencial {
            return Err(format!(
                "{} é essencial e continua chegando. {}",
                t.nome, t.porque
            ));
        }
        self.mudar_canal(conta, t.id, "", Some("plataforma"))?;
        Ok(t.nome)
    }

    /// Decide o que a notificação vira: nada, só plataforma, resumo ou
    /// e-mail (e quando sai).
    pub fn destino(
        &self,
        conta: i64,
        tipo: &Tipo,
        turma: Option<&str>,
        agora: i64,
        fuso: i64,
    ) -> Destino {
        let g = self.preferencias_gerais(conta);
        let silenciada = turma.is_some_and(|t| g.silenciadas.iter().any(|s| s == t));
        let canal = self.canal(conta, tipo, turma);
        let canal = if silenciada && !tipo.essencial {
            "plataforma".to_string()
        } else {
            canal
        };
        match canal.as_str() {
            "nada" => Destino::Nada,
            "plataforma" => Destino::Plataforma,
            "resumo" => Destino::Resumo,
            _ => {
                let mut sai = if tipo.na_hora || g.email_sempre {
                    agora
                } else {
                    agora + ESPERA_DO_EMAIL
                };
                // prazo e prova não esperam o horário de descanso: chegam a tempo
                let urgente = matches!(tipo.id, "prazo" | "prova" | "prazo_mudou");
                if !urgente {
                    if let Some(fim) = fim_do_descanso(&g, sai, fuso) {
                        sai = fim;
                    }
                }
                Destino::Email(sai)
            }
        }
    }

    /// Guarda a notificação (ou junta com a do mesmo grupo, ainda não lida).
    /// Devolve o id e se foi nova.
    pub fn guardar_notificacao(
        &self,
        n: &Nova,
        resumo: bool,
        agora: i64,
    ) -> Result<(i64, bool), String> {
        let t = tipo(n.tipo).ok_or("tipo de notificação desconhecido")?;
        let c = self.c();
        if let Some(g) = &n.grupo {
            let junta: Option<(i64, i64)> = c
                .query_row(
                    "SELECT id, quantos FROM notificacao
                     WHERE conta = ?1 AND grupo = ?2 AND lida IS NULL AND arquivada IS NULL AND criada >= ?3
                     ORDER BY id DESC LIMIT 1",
                    params![n.conta, g, agora - JANELA_DO_GRUPO],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()
                .map_err(erro)?;
            if let Some((id, quantos)) = junta {
                let q = quantos + 1;
                let titulo = n
                    .titulo_varios
                    .as_deref()
                    .map(|v| v.replace("{n}", &q.to_string()))
                    .unwrap_or_else(|| n.titulo.clone());
                c.execute(
                    "UPDATE notificacao SET quantos = ?2, titulo = ?3, texto = ?4, criada = ?5, autor = ?6, link = ?7 WHERE id = ?1",
                    params![id, q, titulo, n.texto, agora, n.autor, n.link],
                )
                .map_err(erro)?;
                return Ok((id, false));
            }
        }
        c.execute(
            "INSERT INTO notificacao (conta, tipo, turma, titulo, texto, link, grupo, autor, criada, quantos,
                                      essencial, precisa, resumo)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 1, ?10, ?11, ?12)",
            params![
                n.conta,
                n.tipo,
                n.turma,
                n.titulo,
                n.texto,
                n.link,
                n.grupo,
                n.autor,
                agora,
                t.essencial as i64,
                t.precisa as i64,
                resumo as i64
            ],
        )
        .map_err(erro)?;
        Ok((c.last_insert_rowid(), true))
    }

    /// Se a conta está fazendo uma prova agora (aberta, começada e não
    /// terminada): a central mostra só o que é da prova.
    pub fn em_prova(&self, conta: i64, agora: i64) -> bool {
        self.c()
            .query_row(
                "SELECT 1 FROM prova_aluno a JOIN prova p ON p.id = a.prova
                 WHERE a.usuario = ?1 AND a.terminou IS NULL AND p.inicio <= ?2 AND ?2 < p.fim LIMIT 1",
                params![crate::turmas::usuario_da_conta(conta), agora],
                |_| Ok(()),
            )
            .optional()
            .ok()
            .flatten()
            .is_some()
    }

    /// As notificações da conta. `aba`: `precisa`, `tudo` ou `arquivadas`.
    pub fn notificacoes(
        &self,
        conta: i64,
        aba: &str,
        turma: Option<&str>,
        tipo: Option<&str>,
        nao_lidas: bool,
        agora: i64,
    ) -> Json {
        let so_prova = self.em_prova(conta, agora);
        let mut sql = String::from(
            "SELECT n.id, n.tipo, n.turma, n.titulo, n.texto, n.link, n.autor, n.criada, n.lida, n.arquivada,
                    n.quantos, n.essencial, n.precisa, COALESCE(t.titulo, '')
             FROM notificacao n LEFT JOIN turma t ON t.id = n.turma WHERE n.conta = ?1",
        );
        match aba {
            "arquivadas" => sql += " AND n.arquivada IS NOT NULL",
            "precisa" => sql += " AND n.arquivada IS NULL AND n.precisa = 1",
            _ => sql += " AND n.arquivada IS NULL",
        }
        if nao_lidas {
            sql += " AND n.lida IS NULL";
        }
        if so_prova {
            sql += " AND n.tipo = 'prova'";
        }
        sql += " AND (?2 = '' OR n.turma = ?2) AND (?3 = '' OR n.tipo = ?3) ORDER BY n.criada DESC, n.id DESC LIMIT 300";
        let c = self.c();
        let itens: Vec<Json> = c
            .prepare(&sql)
            .and_then(|mut q| {
                q.query_map(
                    params![conta, turma.unwrap_or(""), tipo.unwrap_or("")],
                    |r| {
                        Ok(Json::objeto()
                            .com("id", r.get::<_, i64>(0)?)
                            .com("tipo", r.get::<_, String>(1)?)
                            .com(
                                "turma",
                                r.get::<_, Option<String>>(2)?
                                    .map(Json::from)
                                    .unwrap_or(Json::Nulo),
                            )
                            .com("titulo", r.get::<_, String>(3)?)
                            .com("texto", r.get::<_, String>(4)?)
                            .com("link", r.get::<_, String>(5)?)
                            .com(
                                "autor",
                                r.get::<_, Option<String>>(6)?
                                    .map(Json::from)
                                    .unwrap_or(Json::Nulo),
                            )
                            .com("criada", r.get::<_, i64>(7)?)
                            .com(
                                "lida",
                                r.get::<_, Option<i64>>(8)?
                                    .map(Json::from)
                                    .unwrap_or(Json::Nulo),
                            )
                            .com(
                                "arquivada",
                                r.get::<_, Option<i64>>(9)?
                                    .map(Json::from)
                                    .unwrap_or(Json::Nulo),
                            )
                            .com("quantos", r.get::<_, i64>(10)?)
                            .com("essencial", r.get::<_, i64>(11)? != 0)
                            .com("precisa", r.get::<_, i64>(12)? != 0)
                            .com("turma_titulo", r.get::<_, String>(13)?))
                    },
                )
                .map(|l| l.filter_map(Result::ok).collect())
            })
            .unwrap_or_default();
        drop(c);
        let (nao_lidas_n, precisa_n) = self.contagem_de_notificacoes(conta, agora);
        Json::objeto()
            .com("itens", Json::Lista(itens))
            .com("nao_lidas", nao_lidas_n)
            .com("precisa", precisa_n)
            .com("em_prova", so_prova)
            .com("ultima", self.ultima_notificacao(conta))
    }

    /// Quantas não lidas (no sino) e quantas na aba "Precisa de você".
    pub fn contagem_de_notificacoes(&self, conta: i64, agora: i64) -> (i64, i64) {
        let so_prova = self.em_prova(conta, agora);
        let filtro = if so_prova { " AND tipo = 'prova'" } else { "" };
        let c = self.c();
        let n = |extra: &str| -> i64 {
            c.query_row(
                &format!("SELECT COUNT(*) FROM notificacao WHERE conta = ?1 AND lida IS NULL AND arquivada IS NULL{filtro}{extra}"),
                [conta],
                |r| r.get(0),
            )
            .unwrap_or(0)
        };
        (n(""), n(" AND precisa = 1"))
    }

    /// O id da notificação mais nova da conta (a central pergunta se mudou).
    pub fn ultima_notificacao(&self, conta: i64) -> i64 {
        self.c()
            .query_row(
                "SELECT COALESCE(MAX(id), 0) + COALESCE(MAX(criada), 0) FROM notificacao WHERE conta = ?1",
                [conta],
                |r| r.get(0),
            )
            .unwrap_or(0)
    }

    /// Marca como lidas (ou não lidas) as notificações da conta. Lista vazia:
    /// todas.
    pub fn ler_notificacoes(
        &self,
        conta: i64,
        ids: &[i64],
        lida: bool,
        agora: i64,
    ) -> Result<usize, String> {
        let valor = lida.then_some(agora);
        let c = self.c();
        if ids.is_empty() {
            return c
                .execute(
                    "UPDATE notificacao SET lida = ?2 WHERE conta = ?1 AND arquivada IS NULL AND (lida IS NULL) = ?3",
                    params![conta, valor, lida],
                )
                .map_err(erro);
        }
        let mut n = 0;
        for id in ids {
            n += c
                .execute(
                    "UPDATE notificacao SET lida = ?3 WHERE conta = ?1 AND id = ?2",
                    params![conta, id, valor],
                )
                .map_err(erro)?;
        }
        Ok(n)
    }

    /// Arquiva (ou volta) as notificações; arquivar também marca como lida.
    /// `lidas`: arquiva todas as lidas.
    pub fn arquivar_notificacoes(
        &self,
        conta: i64,
        ids: &[i64],
        arquivada: bool,
        lidas: bool,
        agora: i64,
    ) -> Result<Vec<i64>, String> {
        let c = self.c();
        let alvo: Vec<i64> = if lidas {
            c.prepare("SELECT id FROM notificacao WHERE conta = ?1 AND arquivada IS NULL AND lida IS NOT NULL")
                .and_then(|mut q| q.query_map([conta], |r| r.get(0)).map(|l| l.filter_map(Result::ok).collect()))
                .map_err(erro)?
        } else {
            ids.to_vec()
        };
        for id in &alvo {
            if arquivada {
                c.execute(
                    "UPDATE notificacao SET arquivada = ?3, lida = COALESCE(lida, ?3) WHERE conta = ?1 AND id = ?2",
                    params![conta, id, agora],
                )
                .map_err(erro)?;
            } else {
                c.execute(
                    "UPDATE notificacao SET arquivada = NULL WHERE conta = ?1 AND id = ?2",
                    params![conta, id],
                )
                .map_err(erro)?;
            }
        }
        Ok(alvo)
    }

    /// Apaga as arquivadas há mais de 90 dias.
    pub fn limpar_notificacoes(&self, agora: i64) {
        let _ = self.c().execute(
            "DELETE FROM notificacao WHERE arquivada IS NOT NULL AND arquivada < ?1",
            [agora - VIDA_DA_ARQUIVADA],
        );
    }

    /// As contas com resumo pendente cuja hora do resumo chegou hoje e que
    /// ainda não receberam o de hoje, com os itens.
    #[allow(clippy::type_complexity)]
    pub fn resumos_na_hora(
        &self,
        agora: i64,
        fuso: i64,
    ) -> Vec<(i64, Vec<(String, String, String)>)> {
        let contas: Vec<i64> = {
            let c = self.c();
            c.prepare("SELECT DISTINCT conta FROM notificacao WHERE resumo = 1 AND lida IS NULL AND arquivada IS NULL")
                .and_then(|mut q| q.query_map([], |r| r.get(0)).map(|l| l.filter_map(Result::ok).collect()))
                .unwrap_or_default()
        };
        let local = agora + fuso * 60;
        let hoje = local.div_euclid(86_400);
        let hora = local.rem_euclid(86_400) / 3600;
        let mut saida = Vec::new();
        for conta in contas {
            let mut g = self.preferencias_gerais(conta);
            let dia_do_ultimo = (g.ultimo_resumo + fuso * 60).div_euclid(86_400);
            if hora != g.resumo_hora || (g.ultimo_resumo > 0 && dia_do_ultimo >= hoje) {
                continue;
            }
            if fim_do_descanso(&g, agora, fuso).is_some() {
                continue;
            }
            let itens: Vec<(String, String, String)> = {
                let c = self.c();
                c.prepare(
                    "SELECT n.titulo, n.texto, COALESCE(t.titulo, '') FROM notificacao n LEFT JOIN turma t ON t.id = n.turma
                     WHERE n.conta = ?1 AND n.resumo = 1 AND n.lida IS NULL AND n.arquivada IS NULL ORDER BY n.criada",
                )
                .and_then(|mut q| q.query_map([conta], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).map(|l| l.filter_map(Result::ok).collect()))
                .unwrap_or_default()
            };
            let _ = self.c().execute(
                "UPDATE notificacao SET resumo = 2 WHERE conta = ?1 AND resumo = 1",
                [conta],
            );
            g.ultimo_resumo = agora;
            let _ = self.gravar_geral(conta, &g);
            if !itens.is_empty() {
                saida.push((conta, itens));
            }
        }
        saida
    }

    /// Tudo da conta, para "meus dados".
    pub fn notificacoes_da_conta(&self, conta: i64) -> Json {
        let c = self.c();
        let itens: Vec<Json> = c
            .prepare("SELECT tipo, turma, titulo, texto, criada, lida FROM notificacao WHERE conta = ?1 ORDER BY id")
            .and_then(|mut q| {
                q.query_map([conta], |r| {
                    Ok(Json::objeto()
                        .com("tipo", r.get::<_, String>(0)?)
                        .com("turma", r.get::<_, Option<String>>(1)?.map(Json::from).unwrap_or(Json::Nulo))
                        .com("titulo", r.get::<_, String>(2)?)
                        .com("texto", r.get::<_, String>(3)?)
                        .com("criada", r.get::<_, i64>(4)?)
                        .com("lida", r.get::<_, Option<i64>>(5)?.map(Json::from).unwrap_or(Json::Nulo)))
                })
                .map(|l| l.filter_map(Result::ok).collect())
            })
            .unwrap_or_default();
        Json::Lista(itens)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn nova(conta: i64, tipo: &'static str, grupo: Option<&str>) -> Nova {
        Nova {
            conta,
            tipo,
            turma: Some("t1".into()),
            titulo: "1 entrega na Lista 2".into(),
            titulo_varios: Some("{n} entregas na Lista 2".into()),
            texto: "Ana Souza".into(),
            link: "/x".into(),
            grupo: grupo.map(String::from),
            autor: None,
        }
    }

    #[test]
    fn junta_o_mesmo_grupo_e_separa_depois_de_lida() {
        let b = Banco::em_memoria().unwrap();
        let (a, nova1) = b
            .guardar_notificacao(&nova(1, "entrega", Some("entrega:2")), false, 100)
            .unwrap();
        let (a2, nova2) = b
            .guardar_notificacao(&nova(1, "entrega", Some("entrega:2")), false, 200)
            .unwrap();
        assert!(nova1 && !nova2 && a == a2);
        let j = b.notificacoes(1, "tudo", None, None, false, 300);
        let itens = j.obter("itens").unwrap().lista().unwrap();
        assert_eq!(itens.len(), 1);
        assert_eq!(
            itens[0].obter("titulo").unwrap().texto(),
            Some("2 entregas na Lista 2")
        );
        b.ler_notificacoes(1, &[a], true, 300).unwrap();
        let (c, nova3) = b
            .guardar_notificacao(&nova(1, "entrega", Some("entrega:2")), false, 400)
            .unwrap();
        assert!(nova3 && c != a);
        assert_eq!(b.contagem_de_notificacoes(1, 400), (1, 0));
    }

    #[test]
    fn arquivar_desfazer_e_marcar_todas() {
        let b = Banco::em_memoria().unwrap();
        let (a, _) = b
            .guardar_notificacao(&nova(1, "mensagem_aluno", None), false, 100)
            .unwrap();
        let (_, _) = b
            .guardar_notificacao(&nova(1, "dica", None), false, 100)
            .unwrap();
        assert_eq!(b.contagem_de_notificacoes(1, 100), (2, 1));
        b.arquivar_notificacoes(1, &[a], true, false, 150).unwrap();
        assert_eq!(b.contagem_de_notificacoes(1, 150), (1, 0));
        b.arquivar_notificacoes(1, &[a], false, false, 160).unwrap();
        b.ler_notificacoes(1, &[], true, 170).unwrap();
        assert_eq!(b.contagem_de_notificacoes(1, 170), (0, 0));
        // outra conta não mexe
        assert_eq!(b.ler_notificacoes(2, &[a], false, 180).unwrap(), 0);
    }

    #[test]
    fn essencial_nao_desliga_e_turma_silenciada_nao_manda_email() {
        let b = Banco::em_memoria().unwrap();
        assert!(b.mudar_canal(5, "prova", "", Some("nada")).is_err());
        b.mudar_canal(5, "dica", "", Some("nada")).unwrap();
        assert_eq!(
            b.destino(5, tipo("dica").unwrap(), Some("t1"), 0, 0),
            Destino::Nada
        );
        b.mudar_canal(5, "dica", "t1", Some("tudo")).unwrap();
        assert!(matches!(
            b.destino(5, tipo("dica").unwrap(), Some("t1"), 12 * 3600, 0),
            Destino::Email(_)
        ));
        b.silenciar_turma(5, "t1", true).unwrap();
        assert_eq!(
            b.destino(5, tipo("dica").unwrap(), Some("t1"), 12 * 3600, 0),
            Destino::Plataforma
        );
        assert!(matches!(
            b.destino(5, tipo("prova").unwrap(), Some("t1"), 12 * 3600, 0),
            Destino::Email(_)
        ));
    }

    #[test]
    fn descanso_segura_o_email_ate_de_manha() {
        let g = Geral::default();
        // 23h do dia 0, fuso 0: espera até 7h do dia 1
        assert_eq!(fim_do_descanso(&g, 23 * 3600, 0), Some(86_400 + 7 * 3600));
        assert_eq!(fim_do_descanso(&g, 6 * 3600 + 30 * 60, 0), Some(7 * 3600));
        assert_eq!(fim_do_descanso(&g, 12 * 3600, 0), None);
        // no fuso de Brasília (-180), 23h local é 2h UTC do dia seguinte
        assert_eq!(
            fim_do_descanso(&g, 86_400 + 2 * 3600, -180),
            Some(86_400 + 10 * 3600)
        );
    }

    #[test]
    fn descadastro_pelo_token() {
        let b = Banco::em_memoria().unwrap();
        let g = b.preferencias_gerais(9);
        assert!(g.token.len() >= 16);
        assert_eq!(
            b.descadastrar(&g.token, "aviso").unwrap(),
            "Aviso do professor para a turma"
        );
        assert_eq!(b.canal(9, tipo("aviso").unwrap(), None), "plataforma");
        assert!(b.descadastrar(&g.token, "prova").is_err());
        assert!(b.descadastrar("x", "aviso").is_err());
    }
}
