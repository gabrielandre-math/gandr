//! O aluno numa atividade (`/atividade/api/...`), em JSON, pelo editor web
//! aberto com `?atividade=ID`.
//!
//! Vale a sessão da conta (o cookie da tela de turmas): só quem está na turma
//! da atividade entra. Todo `POST` leva o cabeçalho `X-Gandr-Csrf` (o token
//! que `GET /conta/api/eu` devolve) e vem da mesma origem do servidor.
//!
//! - `GET info?atividade=`: a atividade, o papel, a turma e, para o aluno,
//!   o que ele já fez e quantas tentativas restam;
//! - `GET exercicio?atividade=[&questao=]`: o exercício no formato do editor;
//! - `POST entregar?atividade=[&questao=]`: corrige o código do corpo (texto)
//!   e guarda a entrega com a nota da atividade;
//! - `POST evento?atividade=[&questao=]` `{tipo, erro?, linha?}`: execução,
//!   teste, erro, colagem ou saída da janela;
//! - `GET dicas?atividade=[&questao=]`: dicas novas do professor;
//! - `GET prova?atividade=` e `POST prova/terminar?atividade=`: a prova.
//!
//! Na prova, `questao` diz qual das questões. O professor da turma pode abrir
//! tudo para testar: a correção volta, mas nada fica guardado.

use super::*;
use crate::atividades::{self, Atividade, Momento};

/// Quem está na atividade.
struct Sessao {
    atividade: Atividade,
    usuario: String,
    nome: String,
    professor: bool,
    arquivada: bool,
}

fn nome_do_momento(m: Momento) -> &'static str {
    match m {
        Momento::AntesDeAbrir => "antes",
        Momento::NoPrazo => "no_prazo",
        Momento::Atrasada => "atrasada",
        Momento::Encerrada => "encerrada",
    }
}

/// Quantas tentativas restam (sem valor: sem limite).
fn restantes(a: &Atividade, feitas: i64) -> Json {
    if a.tentativas == 0 {
        Json::Nulo
    } else {
        Json::from((a.tentativas - feitas).max(0))
    }
}

/// Tira o cabeçalho `// exercício:` e `// aluno:` que o editor põe ao baixar.
fn sem_cabecalho(codigo: String) -> String {
    codigo
        .strip_prefix("// exercício: ")
        .and_then(|r| r.split_once('\n'))
        .map(|(_, r)| r)
        .and_then(|r| r.strip_prefix("// aluno: "))
        .and_then(|r| r.split_once('\n'))
        .map(|(_, r)| r.to_string())
        .unwrap_or(codigo)
}

/// Os casos que o aluno pode ver (os ocultos só entram na contagem).
fn casos_publicos(detalhes: &Json) -> (Vec<Json>, i64, i64) {
    let mut publicos = Vec::new();
    let (mut passaram, mut total) = (0, 0);
    for c in detalhes
        .obter("casos")
        .and_then(|x| x.lista())
        .unwrap_or_default()
    {
        let passou = c.obter("passou").and_then(Json::logico).unwrap_or(false);
        if c.obter("oculto").and_then(Json::logico).unwrap_or(false) {
            total += 1;
            passaram += passou as i64;
            continue;
        }
        let mut j = Json::objeto().com("passou", passou);
        for k in ["nome", "entrada", "esperado", "obtido", "motivo"] {
            j.inserir(k, c.obter(k).cloned().unwrap_or(Json::Nulo));
        }
        publicos.push(j);
    }
    (publicos, passaram, total)
}

impl Servidor {
    pub(super) fn atividade(&self, p: &Pedido) -> Resposta {
        let rota = p.caminho.trim_start_matches("/atividade/api/");
        let r = self
            .rota_da_atividade(p, rota)
            .unwrap_or_else(|f| Self::erro_em_json(&f));
        r.com("Cache-Control", "no-store")
            .com("X-Content-Type-Options", "nosniff")
            .com("Referrer-Policy", "no-referrer")
    }

    fn rota_da_atividade(&self, p: &Pedido, rota: &str) -> Result<Resposta, Falha> {
        if p.metodo == "POST" {
            self.conferir_origem(p)?;
        } else if p.metodo != "GET" {
            return Err(falha(405, "método não permitido"));
        }
        let s = self.sessao_da_atividade(p)?;
        let json = |j: Json| Ok(Resposta::json(200, j.escrever()));
        match (p.metodo.as_str(), rota) {
            ("GET", "info") => json(self.a_info(&s)?),
            ("GET", "exercicio") => self.a_exercicio(p, &s),
            ("POST", "entregar") => json(self.a_entregar(p, &s)?),
            ("POST", "evento") => json(self.a_evento(p, &s)?),
            ("GET", "dicas") => json(self.a_dicas(p, &s)?),
            ("GET", "prova") => json(self.a_prova(&s)?),
            ("POST", "prova/terminar") => json(self.a_terminar(&s)?),
            _ => Err(falha(404, "rota desconhecida")),
        }
    }

    fn sessao_da_atividade(&self, p: &Pedido) -> Result<Sessao, Falha> {
        let (_, conta) = self.exigir_sessao(p)?;
        let b = self.banco_das_contas()?;
        let id = p
            .parametro("atividade")
            .and_then(|x| x.parse::<i64>().ok())
            .ok_or_else(|| falha(400, "falta o número da atividade (`atividade`)"))?;
        let atividade = b
            .atividade(id)
            .ok_or_else(|| falha(404, "atividade não encontrada"))?;
        let papel = b
            .papel_na_turma(&atividade.turma, conta.id)
            .ok_or_else(|| falha(403, "você não está na turma desta atividade"))?;
        let arquivada = b
            .turma_gandr(&atividade.turma)
            .is_some_and(|t| t.arquivada.is_some());
        Ok(Sessao {
            professor: papel == "professor" && conta.professor(),
            usuario: crate::turmas::usuario_da_conta(conta.id),
            nome: conta.nome,
            atividade,
            arquivada,
        })
    }

    fn banco_da_atividade(&self) -> Result<&Banco, Falha> {
        self.banco_das_contas()
    }

    fn prova_da_atividade(&self, s: &Sessao) -> Result<Prova, Falha> {
        let nenhuma = || falha(404, "esta atividade não abre uma prova");
        let id = s.atividade.prova().ok_or_else(nenhuma)?;
        self.banco_da_atividade()?
            .prova(id)
            .map_err(interno)?
            .ok_or_else(nenhuma)
    }

    /// O exercício que o pedido mexe: o da atividade ou, na prova, a questão
    /// pedida (que precisa ser da prova).
    fn exercicio_do_pedido(
        &self,
        s: &Sessao,
        p: &Pedido,
    ) -> Result<(String, Option<Prova>), Falha> {
        if let Some(id) = s.atividade.exercicio() {
            return Ok((id.to_string(), None));
        }
        let prova = self.prova_da_atividade(s)?;
        let questao = p.parametro("questao").unwrap_or_default();
        if !prova.exercicios.contains(&questao) {
            return Err(falha(
                404,
                format!("a questão {questao:?} não é desta prova"),
            ));
        }
        Ok((questao, Some(prova)))
    }

    fn a_info(&self, s: &Sessao) -> Result<Json, Falha> {
        let b = self.banco_da_atividade()?;
        let a = &s.atividade;
        let agora = tempo::agora();
        let titulo_do_exercicio = a
            .exercicio()
            .map(|e| {
                Json::from(
                    self.titulos()
                        .get(e)
                        .cloned()
                        .unwrap_or_else(|| e.to_string()),
                )
            })
            .unwrap_or(Json::Nulo);
        let mut j = a
            .json()
            .com("papel", if s.professor { "professor" } else { "aluno" })
            .com("nome", s.nome.as_str())
            .com(
                "turma",
                Json::objeto()
                    .com("id", a.turma.as_str())
                    .com("titulo", b.titulo_da_turma(&a.turma).unwrap_or_default())
                    .com("arquivada", s.arquivada),
            )
            .com("titulo_do_exercicio", titulo_do_exercicio)
            .com("momento", nome_do_momento(a.momento(agora)))
            .com("agora", agora);
        if !s.professor {
            let sit = b.situacao(a, &s.usuario);
            j.inserir("restantes", restantes(a, sit.tentativas));
            j.inserir("situacao", sit.json());
        }
        Ok(j)
    }

    fn a_exercicio(&self, p: &Pedido, s: &Sessao) -> Result<Resposta, Falha> {
        let (id, prova) = self.exercicio_do_pedido(s, p)?;
        let agora = tempo::agora();
        if !s.professor {
            match &prova {
                Some(pv) if agora < pv.inicio => {
                    return Err(falha(403, "a prova ainda não começou"));
                }
                None if s.atividade.momento(agora) == Momento::AntesDeAbrir => {
                    return Err(falha(403, "a atividade ainda não abriu"));
                }
                _ => {}
            }
        }
        let j = self
            .interno
            .exercicios
            .json_publico(&id)
            .ok_or_else(|| falha(404, format!("o exercício {id:?} não pôde ser lido")))?;
        if !s.professor {
            let b = self.banco_da_atividade()?;
            if let Err(e) = b.registrar_abertura(&s.atividade.turma, &s.usuario, &id, agora) {
                self.registrar(&format!("aviso: abertura não registrada: {e}"));
            }
        }
        Ok(Resposta::json(200, j))
    }

    /// Recusa a entrega do aluno fora das regras da atividade.
    fn conferir_entrega(&self, s: &Sessao, prova: Option<&Prova>, agora: i64) -> Result<(), Falha> {
        if s.professor {
            return Ok(());
        }
        let b = self.banco_da_atividade()?;
        if s.arquivada {
            return Err(falha(
                409,
                "a turma está arquivada; a resposta não foi aceita",
            ));
        }
        if let Some(pv) = prova {
            // um minuto de folga para a entrega automática do fim da prova
            if agora < pv.inicio || agora > pv.fim + 60 {
                return Err(falha(
                    403,
                    "a prova não está aberta agora; a resposta não foi aceita",
                ));
            }
            if b.terminou_prova(pv.id, &s.usuario) {
                return Err(falha(
                    403,
                    "você já terminou esta prova; a resposta não foi aceita",
                ));
            }
            return Ok(());
        }
        let a = &s.atividade;
        match a.momento(agora) {
            Momento::AntesDeAbrir => {
                return Err(falha(
                    403,
                    "a atividade ainda não abriu; a resposta não foi aceita",
                ))
            }
            Momento::Encerrada => {
                return Err(falha(
                    403,
                    "o prazo acabou e a atividade não aceita entrega atrasada; a resposta não foi aceita",
                ))
            }
            Momento::NoPrazo | Momento::Atrasada => {}
        }
        if a.tentativas > 0 && b.tentativas_feitas(a.id, &s.usuario) >= a.tentativas {
            return Err(falha(
                403,
                match a.tentativas {
                    1 => "você já usou a única tentativa desta atividade".to_string(),
                    n => format!("você já usou as {n} tentativas desta atividade"),
                },
            ));
        }
        Ok(())
    }

    fn a_entregar(&self, p: &Pedido, s: &Sessao) -> Result<Json, Falha> {
        let (id, prova) = self.exercicio_do_pedido(s, p)?;
        let agora = tempo::agora();
        self.conferir_entrega(s, prova.as_ref(), agora)?;
        let codigo = String::from_utf8(p.corpo.clone())
            .map_err(|_| falha(400, "a resposta não é um texto UTF-8"))?;
        let codigo = sem_cabecalho(codigo);
        let (nota, detalhes) = self
            .corrigir(&id, &codigo, &s.nome)
            .map_err(|e| falha(500, format!("não consegui corrigir a resposta: {e}")))?;
        let a = &s.atividade;
        let atrasada = prova.is_none() && a.momento(agora) == Momento::Atrasada;
        let final_ = a.nota_final(nota.nota, nota.maximo, atrasada);
        let (casos, ocultos_ok, ocultos) = casos_publicos(&detalhes);
        let mut j = Json::objeto()
            .com("resumo", nota.resumo.as_str())
            .com("casos", casos)
            .com(
                "ocultos",
                Json::objeto()
                    .com("passaram", ocultos_ok)
                    .com("total", ocultos),
            )
            .com(
                "correcao",
                Json::objeto()
                    .com("nota", nota.nota)
                    .com("maximo", nota.maximo),
            );
        if prova.is_some() {
            j.inserir("nota", nota.nota);
            j.inserir("maximo", nota.maximo);
        } else {
            j.inserir("nota", final_);
            j.inserir("maximo", a.nota_maxima);
            j.inserir("atrasada", atrasada);
            j.inserir("desconto", if atrasada { a.desconto } else { 0 });
        }
        if s.professor {
            self.registrar(&format!(
                "teste do professor: {} em {id}, nota {} de {}",
                s.nome, nota.nota, nota.maximo
            ));
            return Ok(j.com("guardada", false).com(
                "mensagem",
                "você abriu como professor: a nota não fica guardada",
            ));
        }
        let b = self.banco_da_atividade()?;
        let t = a.turma.as_str();
        b.gravar_entrega(&NovaEntrega {
            turma: t,
            usuario: &s.usuario,
            exercicio: &id,
            quando: agora,
            codigo: &codigo,
            nota: nota.nota,
            maximo: nota.maximo,
            resumo: &nota.resumo,
            detalhes: &detalhes,
            prova: prova.as_ref().map(|p| p.id),
            atividade: Some(a.id),
            nota_final: prova.is_none().then_some(final_),
        })
        .map_err(|e| interno(format!("a entrega não foi guardada: {e}")))?;
        // os erros da correção contam em "onde a turma trava"
        for e in detalhes
            .obter("erros")
            .and_then(|x| x.lista())
            .unwrap_or_default()
        {
            if let Some(c) = e.obter("codigo").and_then(|x| x.texto()) {
                let linha = e.obter("linha").and_then(|x| x.inteiro());
                let _ = b.gravar_evento(t, &s.usuario, &id, agora, "entrega", Some(c), linha);
            }
        }
        if let Err(e) = self.guardar(&s.usuario, &s.nome, &id, &codigo) {
            j.inserir(
                "aviso",
                format!("a cópia da resposta não foi guardada: {e}"),
            );
        }
        let sit = b.situacao(a, &s.usuario);
        let mensagem = match &prova {
            Some(pv) => {
                let notas = b.notas_da_prova(pv.id, &s.usuario).map_err(interno)?;
                j.inserir("total", atividades::nota_da_prova(a, pv, &notas));
                j.inserir("total_maximo", a.nota_maxima);
                j.inserir("questoes_entregues", notas.len() as i64);
                j.inserir("questoes", pv.exercicios.len() as i64);
                "resposta guardada; vale a última entrega de cada questão".to_string()
            }
            None => {
                j.inserir("restantes", restantes(a, sit.tentativas));
                j.inserir("melhor", sit.nota.map(Json::from).unwrap_or(Json::Nulo));
                if atrasada && a.desconto > 0 {
                    format!("nota guardada, com {}% de desconto pelo atraso", a.desconto)
                } else {
                    "nota guardada".to_string()
                }
            }
        };
        self.registrar(&format!(
            "entrega: {} em {id} (atividade {}), nota {} de {}",
            s.nome, a.id, nota.nota, nota.maximo
        ));
        self.avisar_entrega(a, &s.usuario, &s.nome, final_, agora, atrasada, &detalhes);
        Ok(j.com("guardada", true).com("mensagem", mensagem))
    }

    /// Execução, erro, colagem ou saída da janela, mandados pelo editor.
    fn a_evento(&self, p: &Pedido, s: &Sessao) -> Result<Json, Falha> {
        let (id, prova) = self.exercicio_do_pedido(s, p)?;
        let corpo = Json::ler(&String::from_utf8_lossy(&p.corpo))
            .map_err(|e| falha(400, format!("evento inválido: {e}")))?;
        let tipo = texto_de(&corpo, "tipo").unwrap_or("execucao");
        if !matches!(tipo, "execucao" | "teste" | "erro" | "colagem" | "saida") {
            return Err(falha(400, format!("tipo de evento desconhecido: {tipo:?}")));
        }
        if s.professor {
            return Ok(Json::objeto().com("gravado", false));
        }
        let b = self.banco_da_atividade()?;
        if matches!(tipo, "colagem" | "saida") {
            if let Some(pv) = &prova {
                b.marcar_prova(pv.id, &s.usuario, tipo).map_err(interno)?;
            }
        }
        let erro = texto_de(&corpo, "erro").filter(|e| {
            e.len() <= 8 && e.starts_with('E') && e[1..].chars().all(|c| c.is_ascii_digit())
        });
        let linha = corpo
            .obter("linha")
            .and_then(|x| x.inteiro())
            .filter(|l| *l > 0);
        b.gravar_evento(
            &s.atividade.turma,
            &s.usuario,
            &id,
            tempo::agora(),
            tipo,
            erro,
            linha,
        )
        .map_err(interno)?;
        Ok(Json::objeto().com("gravado", true))
    }

    /// As dicas que o professor mandou e o aluno ainda não viu.
    fn a_dicas(&self, p: &Pedido, s: &Sessao) -> Result<Json, Falha> {
        let (id, _) = self.exercicio_do_pedido(s, p)?;
        let lista = if s.professor {
            Vec::new()
        } else {
            self.banco_da_atividade()?
                .dicas_novas(&s.atividade.turma, &id, &s.usuario)
                .map_err(interno)?
                .into_iter()
                .map(|d| {
                    let mut j = Json::objeto();
                    for k in ["texto", "autor", "quando"] {
                        j.inserir(k, d.obter(k).cloned().unwrap_or(Json::Nulo));
                    }
                    j
                })
                .collect()
        };
        Ok(Json::objeto().com("dicas", Json::Lista(lista)))
    }

    /// A prova do aluno: janela, ordem das questões (sorteada na primeira
    /// vez) e se já terminou. Sem IA nem Aprender durante a prova.
    fn a_prova(&self, s: &Sessao) -> Result<Json, Falha> {
        let pv = self.prova_da_atividade(s)?;
        let b = self.banco_da_atividade()?;
        let agora = tempo::agora();
        let titulos = self.titulos();
        let j = Json::objeto()
            .com("titulo", s.atividade.titulo.as_str())
            .com("inicio", pv.inicio)
            .com("fim", pv.fim)
            .com("agora", agora)
            .com("bloquear_colar", pv.bloquear_colar)
            .com("ia", false)
            .com("aprender", false);
        if agora < pv.inicio {
            return Ok(j
                .com("aberta", false)
                .com("terminou", false)
                .com("questoes", Json::Lista(Vec::new())));
        }
        let ordem = if s.professor {
            pv.exercicios.clone()
        } else {
            let semente =
                gandr_pacotes::soma::sha256_bytes(format!("{}|{}", pv.id, s.usuario).as_bytes())
                    .iter()
                    .take(8)
                    .fold(0u64, |a, x| (a << 8) | *x as u64);
            b.comecar_prova(&pv, &s.usuario, agora, semente)
                .map_err(interno)?
        };
        let questoes = ordem
            .iter()
            .map(|q| {
                Json::objeto().com("id", q.as_str()).com(
                    "titulo",
                    titulos.get(q).cloned().unwrap_or_else(|| q.clone()),
                )
            })
            .collect();
        let terminou = !s.professor && b.terminou_prova(pv.id, &s.usuario);
        Ok(j.com("aberta", agora <= pv.fim && !terminou)
            .com("terminou", terminou)
            .com("questoes", Json::Lista(questoes)))
    }

    fn a_terminar(&self, s: &Sessao) -> Result<Json, Falha> {
        let pv = self.prova_da_atividade(s)?;
        if !s.professor {
            self.banco_da_atividade()?
                .terminar_prova(pv.id, &s.usuario, tempo::agora())
                .map_err(interno)?;
        }
        self.registrar(&format!("prova: {} terminou {}", s.nome, pv.titulo));
        Ok(Json::objeto().com("terminou", true))
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn cabecalho_do_editor_sai() {
        let c = "// exercício: Soma\n// aluno: Ana\nescreva(1);\n".to_string();
        assert_eq!(sem_cabecalho(c), "escreva(1);\n");
        assert_eq!(sem_cabecalho("escreva(2);".into()), "escreva(2);");
    }

    #[test]
    fn ocultos_so_na_contagem() {
        let d = Json::ler(
            r#"{"casos":[{"nome":"a","oculto":false,"passou":true,"entrada":"1"},
            {"nome":"b","oculto":true,"passou":true,"entrada":"segredo"},
            {"nome":"c","oculto":true,"passou":false}]}"#,
        )
        .unwrap();
        let (v, ok, total) = casos_publicos(&d);
        assert_eq!((v.len(), ok, total), (1, 1, 2));
        assert!(!Json::Lista(v).escrever().contains("segredo"));
    }
}
