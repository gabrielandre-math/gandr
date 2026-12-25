//! As rotas das turmas da plataforma, dentro de `/conta/api/`.
//!
//! Para todos com sessão:
//!
//! - `GET turmas`: as turmas da conta;
//! - `GET turmas/{id}`: a turma, com a lista de alunos, o código, os convites
//!   e as chaves do app quando quem pede é professor dela;
//! - `GET turmas/{id}/atividades`: as atividades; para o aluno, com o que
//!   ele já fez e quantas tentativas restam;
//! - `GET turmas/{id}/minhas`: as minhas notas com a média, as minhas
//!   entregas e as dicas do professor;
//! - `GET turmas/{id}/entregas/{n}`: uma entrega minha, com o código;
//! - `GET prazos`: as atividades abertas das turmas em que sou aluno;
//! - `POST turma/entrar` `{codigo}`: entra como aluno pelo código;
//! - `POST convite/usar` `{codigo}`: usa um convite de turma já tendo conta.
//!
//! Sem sessão:
//!
//! - `GET turma/codigo?codigo=`: a turma de um código, para a tela de entrada;
//! - `POST turma/criar-conta` `{codigo, nome, email, senha}`: cria a conta de
//!   aluno pelo código, entra na turma e abre a sessão.
//!
//! Só professores da turma (com conta de professor):
//!
//! - `POST turmas` `{titulo, disciplina, periodo}`: cria a turma;
//! - `POST turmas/{id}/dados` `{titulo, disciplina, periodo}`;
//! - `POST turmas/{id}/codigo` `{dias}`: sorteia um código novo;
//! - `POST turmas/{id}/codigo/ativo` `{ativo}`: liga ou desliga o código;
//! - `POST turmas/{id}/convite-professor`: link para outro professor;
//! - `POST turmas/{id}/alunos/importar` `{csv}`: lista de alunos (nome,
//!   e-mail, matrícula); quem já tem conta de aluno entra direto, os outros
//!   ganham um convite com link;
//! - `POST turmas/{id}/alunos/remover` `{conta}`;
//! - `POST turmas/{id}/alunos/matricula` `{conta, matricula}`;
//! - `POST turmas/{id}/alunos/senha` `{conta}`: link de senha nova (1 hora);
//! - `POST turmas/{id}/arquivar` `{arquivada}`;
//! - `POST turmas/{id}/chave-app` e `POST turmas/{id}/chave-app/apagar` `{id}`;
//! - `GET turmas/{id}/catalogo`: os exercícios que a turma pode usar;
//! - `POST turmas/{id}/atividades` `{tipo, exercicio | questoes, titulo, abre,
//!   prazo, nota_maxima, peso, tentativas, aceita_atraso, desconto}`: publica uma
//!   atividade; na prova, `{questoes, inicio, fim, aleatoria,
//!   bloquear_colar}` criam a prova junto;
//! - `POST turmas/{id}/imagem` `{uso, dados}` e `imagem/apagar` `{uso}`: logo,
//!   logo para o tema escuro e capa da turma, em PNG ou JPEG (base64);
//! - `POST turmas/{id}/aparencia` `{galeria, capa_y, cor}` e
//!   `POST turmas/{id}/fotos-colegas` `{ligada}`;
//! - `POST turmas/{id}/alunos/foto` `{conta, dados}` e `alunos/foto/apagar`;
//! - `POST turmas/{id}/atividades/{n}/editar` (mesmos campos) e
//!   `POST turmas/{id}/atividades/{n}/apagar`.
//!
//! Errar o código 30 vezes do mesmo endereço de rede bloqueia novas tentativas
//! por 15 minutos (429).

use super::*;
use crate::atividades::{Alvo, Atividade};
use crate::imagens::{self, Dono, Uso};
use crate::turmas::{self as t, Importado, Turma};

const FALHAS_DE_CODIGO: usize = 30;
const CODIGO_RUIM: &str = "código inválido ou expirado. Confira com o professor";
const ARQUIVADA: &str = "a turma está arquivada. Desarquive para alterar";

fn opcional(j: &Json, nome: &str, max: usize, rotulo: &str) -> Result<Option<String>, Falha> {
    t::texto_opcional(&campo(j, nome), max, rotulo).map_err(|e| falha(400, e))
}

fn numero(j: &Json, nome: &str) -> Option<i64> {
    j.obter(nome).and_then(Json::inteiro)
}

impl Servidor {
    pub(super) fn rota_de_turma(&self, p: &Pedido, rota: &str) -> Result<Resposta, Falha> {
        let b = self.banco_das_contas()?;
        let agora = tempo::agora();
        let ok = |j: Json| Ok(Resposta::json(200, j.escrever()));
        let partes: Vec<&str> = rota.split('/').collect();
        match (p.metodo.as_str(), partes.as_slice()) {
            ("GET", ["turmas"]) => {
                let (_, conta) = self.exigir_sessao(p)?;
                ok(Json::objeto().com("turmas", b.turmas_da_conta(conta.id)))
            }
            ("POST", ["turmas"]) => {
                let (_, conta) = self.exigir_sessao(p)?;
                if !conta.professor() {
                    return Err(falha(403, "só professores criam turmas"));
                }
                let j = corpo(p)?;
                let titulo = t::validar_titulo(&campo(&j, "titulo")).map_err(|e| falha(400, e))?;
                let disciplina = opcional(&j, "disciplina", 120, "a disciplina")?;
                let periodo = opcional(&j, "periodo", 40, "o período")?;
                let turma = b
                    .criar_turma(
                        &titulo,
                        disciplina.as_deref(),
                        periodo.as_deref(),
                        &conta,
                        agora,
                    )
                    .map_err(|e| falha(500, e))?;
                ok(turma.json())
            }
            ("GET", ["turmas", id]) => {
                let (_, conta) = self.exigir_sessao(p)?;
                let (turma, papel) = self.turma_de(b, &conta, id)?;
                b.marcar_visto(id, conta.id, agora);
                ok(self.detalhes(b, &turma, &papel, &conta, agora))
            }
            ("GET", ["turmas", id, "atividades"]) => {
                let (_, conta) = self.exigir_sessao(p)?;
                let (turma, papel) = self.turma_de(b, &conta, id)?;
                ok(Json::objeto().com(
                    "atividades",
                    self.atividades_json(b, &turma, &papel, &conta, agora),
                ))
            }
            ("GET", ["turmas", id, "minhas"]) => {
                let (_, conta) = self.exigir_sessao(p)?;
                self.turma_de(b, &conta, id)?;
                ok(self.n_minhas(b, id, conta.id))
            }
            ("GET", ["turmas", id, "entregas", n]) => {
                let (_, conta) = self.exigir_sessao(p)?;
                self.turma_de(b, &conta, id)?;
                let usuario = t::usuario_da_conta(conta.id);
                n.parse::<i64>()
                    .ok()
                    .and_then(|n| b.entrega_com_codigo(id, n, Some(&usuario)))
                    .ok_or_else(|| falha(404, "entrega não encontrada"))
                    .and_then(ok)
            }
            ("GET", ["prazos"]) => {
                let (_, conta) = self.exigir_sessao(p)?;
                ok(self.n_prazos(b, conta.id))
            }
            ("GET", ["turmas", id, "catalogo"]) => {
                let (_, conta) = self.exigir_sessao(p)?;
                let turma = self.turma_do_professor(b, &conta, id)?;
                ok(Json::objeto()
                    .com("exercicios", self.exercicios_visiveis(&turma.id))
                    .com("pasta", pasta_da_turma(&turma.id)))
            }
            ("GET", ["turmas", id, "mensagens"]) => {
                let (_, conta) = self.exigir_sessao(p)?;
                let (_, papel) = self.turma_de(b, &conta, id)?;
                if papel == "professor" {
                    ok(b.mensagens_da_turma(id))
                } else {
                    ok(self.mensagens_para_o_aluno(b, id, conta.id))
                }
            }
            ("GET", ["turmas", id, "mensagens", n]) => {
                let (_, conta) = self.exigir_sessao(p)?;
                let turma = self.turma_do_professor(b, &conta, id)?;
                let msg = n
                    .parse::<i64>()
                    .ok()
                    .and_then(|x| b.mensagem(x))
                    .filter(|m| m.turma == turma.id)
                    .ok_or_else(|| falha(404, "mensagem não encontrada"))?;
                let acompanhamento = b.acompanhamento(msg.id);
                let fios: Vec<Json> = acompanhamento
                    .lista()
                    .unwrap_or(&[])
                    .iter()
                    .filter(|d| d.obter("respostas").and_then(Json::inteiro).unwrap_or(0) > 0)
                    .map(|d| {
                        let aluno = d.obter("conta").and_then(Json::inteiro).unwrap_or(0);
                        Json::objeto()
                            .com("aluno", aluno)
                            .com("nome", d.obter("nome").cloned().unwrap_or(Json::Nulo))
                            .com("fio", b.fio(msg.id, aluno))
                    })
                    .collect();
                // a conversa aberta pelo aluno: o fio é o dele
                let fios = if msg.tipo == "conversa" && fios.is_empty() {
                    let autor = b.conta(msg.autor);
                    vec![Json::objeto()
                        .com("aluno", msg.autor)
                        .com("nome", autor.map(|a| a.nome).unwrap_or_default())
                        .com("fio", b.fio(msg.id, msg.autor))]
                } else {
                    fios
                };
                ok(msg
                    .json()
                    .com("destinatarios", acompanhamento)
                    .com("fios", Json::Lista(fios)))
            }
            ("GET", ["turmas", id, "modelos"]) => {
                let (_, conta) = self.exigir_sessao(p)?;
                self.turma_do_professor(b, &conta, id)?;
                ok(b.modelos(id, conta.id).com(
                    "campos",
                    Json::Lista(
                        crate::mensagens::CAMPOS
                            .iter()
                            .map(|(c, n)| Json::objeto().com("id", *c).com("nome", *n))
                            .collect(),
                    ),
                ))
            }
            ("GET", ["turmas", id, "regras"]) => {
                let (_, conta) = self.exigir_sessao(p)?;
                self.turma_do_professor(b, &conta, id)?;
                ok(b.regras(id))
            }
            ("POST", ["turmas", id, "conversa"]) => {
                // o aluno abre uma conversa com os professores da turma
                let (_, conta) = self.exigir_sessao(p)?;
                let (turma, papel) = self.turma_de(b, &conta, id)?;
                if papel != "aluno" {
                    return Err(falha(403, "a conversa com o professor é para alunos"));
                }
                let j = corpo(p)?;
                let texto = campo(&j, "texto").trim().to_string();
                if texto.len() < 2 {
                    return Err(falha(400, "escreva a mensagem"));
                }
                let assunto = Some(campo(&j, "assunto").trim().to_string())
                    .filter(|a| !a.is_empty())
                    .unwrap_or_else(|| format!("Conversa com {}", conta.nome));
                let destino = Json::objeto().com("tipo", "professores");
                let m = Json::objeto()
                    .com("tipo", "conversa")
                    .com("assunto", assunto.as_str())
                    .com("corpo", Json::Lista(vec![]))
                    .com("destino", destino);
                let mid = b
                    .salvar_mensagem(None, id, conta.id, &m, agora)
                    .map_err(|e| falha(400, e))?;
                b.mensagem_enviada(mid, agora);
                b.responder(mid, conta.id, conta.id, &texto, agora)
                    .map_err(|e| falha(400, e))?;
                for prof in b.membros(id).into_iter().filter(|x| x.papel == "professor") {
                    b.anotar_destinatario(mid, prof.conta.id, None, None, None);
                }
                let resumo: String = texto.chars().take(200).collect();
                self.notificar_professores(b, id, None, |p| crate::avisos::Nova {
                    conta: p,
                    tipo: "mensagem_aluno",
                    turma: Some(turma.id.clone()),
                    titulo: format!("{}: {assunto}", conta.nome),
                    texto: resumo.clone(),
                    link: format!(
                        "/editor/painel.html?turma={}#parte=mensagens&mensagem={mid}&aluno={}",
                        turma.id, conta.id
                    ),
                    autor: Some(conta.nome.clone()),
                    ..Default::default()
                });
                ok(Json::objeto().com("mensagem", mid))
            }
            ("POST", ["turmas", id, resto @ ..]) => {
                let (_, conta) = self.exigir_sessao(p)?;
                let turma = self.turma_do_professor(b, &conta, id)?;
                let j = corpo(p)?;
                self.acao_do_professor(b, &turma, &conta, &resto.join("/"), &j, agora)
                    .map(|j| Resposta::json(200, j.escrever()))
            }
            ("GET", ["turma", "codigo"]) => {
                let codigo = t::normalizar_codigo(&p.parametro("codigo").unwrap_or_default());
                let (turma, professor) = self.turma_pelo_codigo(p, &codigo, agora)?;
                ok(Json::objeto()
                    .com(
                        "turma",
                        turma.json().com("aparencia", b.aparencia(&turma.id)),
                    )
                    .com("professor", professor.as_str())
                    .com(
                        "conta",
                        self.sessao_da_conta(p)
                            .map(|(_, c, _)| c.json())
                            .unwrap_or(Json::Nulo),
                    ))
            }
            ("POST", ["turma", "entrar"]) => {
                let (_, conta) = self.exigir_sessao(p)?;
                let j = corpo(p)?;
                let codigo = t::normalizar_codigo(&campo(&j, "codigo"));
                let (turma, _) = self.turma_pelo_codigo(p, &codigo, agora)?;
                if conta.professor() {
                    return Err(falha(
                        403,
                        "este código é para alunos. Para entrar como professor, peça um convite",
                    ));
                }
                let novo = b
                    .entrar_na_turma(&turma.id, &conta, "aluno", None, agora)
                    .map_err(|e| falha(500, e))?;
                if novo {
                    self.aluno_entrou(&turma.id, &conta);
                }
                ok(Json::objeto()
                    .com("turma", turma.json())
                    .com("ja_estava", !novo))
            }
            ("POST", ["turma", "criar-conta"]) => {
                let j = corpo(p)?;
                if j.obter("aceito").and_then(Json::logico) != Some(true) {
                    return Err(falha(400, super::SEM_ACEITE));
                }
                let codigo = t::normalizar_codigo(&campo(&j, "codigo"));
                let nome = contas::validar_nome(&campo(&j, "nome")).map_err(|e| falha(400, e))?;
                let email =
                    contas::normalizar_email(&campo(&j, "email")).map_err(|e| falha(400, e))?;
                let senha = campo(&j, "senha");
                contas::validar_senha(&senha, &email).map_err(|e| falha(400, e))?;
                let (turma, _) = self.turma_pelo_codigo(p, &codigo, agora)?;
                if b.conta_por_email(&email).is_some() {
                    return Err(falha(
                        409,
                        "este e-mail já tem conta. Entre com ele e use o código de novo",
                    ));
                }
                let phc = contas::cifrar_senha(&senha).map_err(|e| falha(500, e))?;
                let id = b
                    .criar_conta(&nome, &email, "aluno", Some(&phc), agora)
                    .map_err(|e| falha(409, e))?;
                b.aceitar_termos(id, self.versao_dos_termos(), agora)
                    .map_err(|e| falha(500, e))?;
                let conta = b.conta(id).ok_or_else(|| falha(500, "conta sumiu"))?;
                b.entrar_na_turma(&turma.id, &conta, "aluno", None, agora)
                    .map_err(|e| falha(500, e))?;
                self.aluno_entrou(&turma.id, &conta);
                self.abrir_sessao_de(&conta)
            }
            ("POST", ["convite", "usar"]) => {
                let (_, conta) = self.exigir_sessao(p)?;
                let j = corpo(p)?;
                let resumo = contas::resumo(&campo(&j, "codigo"));
                let turma = b
                    .usar_convite(&resumo, &conta, agora)
                    .map_err(|e| falha(409, e))?;
                ok(Json::objeto().com("turma", turma))
            }
            _ => Err(falha(404, "rota desconhecida")),
        }
    }

    /// As rotas de turma que o painel também atende (atividades e alunos),
    /// para o professor que entrou pela sessão ou pela chave do app. `usuario`
    /// é `conta:{id}` do professor.
    pub(in crate::servidor) fn turma_pelo_painel(
        &self,
        p: &Pedido,
        rota: &str,
        turma: &str,
        usuario: &str,
    ) -> Result<Resposta, Falha> {
        let b = self.banco_das_contas()?;
        let agora = tempo::agora();
        let conta = usuario
            .strip_prefix("conta:")
            .and_then(|n| n.parse::<i64>().ok())
            .and_then(|id| b.conta(id))
            .ok_or_else(|| falha(403, "esta chave não é de uma conta de professor"))?;
        let turma = self.turma_do_professor(b, &conta, turma)?;
        let ok = |j: Json| Ok(Resposta::json(200, j.escrever()));
        match (p.metodo.as_str(), rota) {
            ("GET", "detalhes") => ok(self.detalhes(b, &turma, "professor", &conta, agora)),
            ("GET", "atividades") => ok(Json::objeto().com(
                "atividades",
                self.atividades_json(b, &turma, "professor", &conta, agora),
            )),
            ("GET", "catalogo") => ok(Json::objeto()
                .com("exercicios", self.exercicios_visiveis(&turma.id))
                .com("pasta", pasta_da_turma(&turma.id))),
            ("POST", acao)
                if acao.starts_with("atividades")
                    || acao.starts_with("alunos/")
                    || acao.starts_with("imagem")
                    || matches!(
                        acao,
                        "dados"
                            | "codigo"
                            | "codigo/ativo"
                            | "convite-professor"
                            | "arquivar"
                            | "aparencia"
                            | "fotos-colegas"
                    ) =>
            {
                let j = corpo(p)?;
                self.acao_do_professor(b, &turma, &conta, acao, &j, agora)
                    .and_then(ok)
            }
            _ => Err(falha(404, "rota do painel desconhecida")),
        }
    }

    /// A turma pelo código, contando as tentativas erradas por rede.
    fn turma_pelo_codigo(
        &self,
        p: &Pedido,
        codigo: &str,
        agora: i64,
    ) -> Result<(Turma, String), Falha> {
        let b = self.banco_das_contas()?;
        let chaves = [(format!("codigo:{}", Self::endereco_de(p)), FALHAS_DE_CODIGO)];
        if self.bloqueado(&chaves) {
            return Err(falha(
                429,
                "muitas tentativas erradas. Espere 15 minutos e confira o código com o professor",
            ));
        }
        if codigo.len() == t::TAMANHO_DO_CODIGO {
            if let Some(r) = b.turma_do_codigo(codigo, agora) {
                return Ok(r);
            }
        }
        self.anotar_falha(&chaves);
        Err(falha(404, CODIGO_RUIM))
    }

    /// Uma turma em que a conta está, com o papel dela.
    fn turma_de(&self, b: &Banco, conta: &Conta, id: &str) -> Result<(Turma, String), Falha> {
        let nao = || falha(404, "turma não encontrada");
        let turma = b.turma_gandr(id).ok_or_else(nao)?;
        let papel = b.papel_na_turma(id, conta.id).ok_or_else(nao)?;
        Ok((turma, papel))
    }

    /// Uma turma em que a conta é professora.
    fn turma_do_professor(&self, b: &Banco, conta: &Conta, id: &str) -> Result<Turma, Falha> {
        let (turma, papel) = self.turma_de(b, conta, id)?;
        if papel != "professor" || !conta.professor() {
            return Err(falha(403, "só professores da turma podem fazer isso"));
        }
        Ok(turma)
    }

    fn json_do_codigo(&self, b: &Banco, turma: &str) -> Json {
        match b.codigo_da_turma(turma) {
            Some(k) => Json::objeto()
                .com("codigo", k.codigo.as_str())
                .com("expira", k.expira)
                .com("ativo", k.ativo)
                .com(
                    "link",
                    contas::link_da_tela(&self.interno.config.endereco, "turma", &k.codigo),
                ),
            None => Json::Nulo,
        }
    }

    fn detalhes(&self, b: &Banco, turma: &Turma, papel: &str, conta: &Conta, agora: i64) -> Json {
        let membros = b.membros(&turma.id);
        let mut j = turma
            .json()
            .com("papel", papel)
            .com(
                "atividades",
                self.atividades_json(b, turma, papel, conta, agora),
            )
            .com("agora", agora)
            .com("aparencia", b.aparencia(&turma.id))
            .com("fotos", b.fotos_da_turma(&turma.id, conta.id))
            .com(
                "minha_foto",
                Json::objeto()
                    .com(
                        "endereco",
                        b.endereco_da_imagem(&Dono::Conta(conta.id), Uso::Foto)
                            .map(|e| Json::from(e.as_str()))
                            .unwrap_or(Json::Nulo),
                    )
                    .com("colegas_veem", b.foto_colegas_da_conta(conta.id)),
            );
        if papel == "professor" {
            j.inserir(
                "membros",
                membros.iter().map(|m| m.json()).collect::<Vec<_>>(),
            );
            j.inserir("codigo", self.json_do_codigo(b, &turma.id));
            j.inserir("convites", b.convites_da_turma(&turma.id, agora));
            j.inserir("chaves", b.chaves_da_turma(&turma.id, conta.id));
        } else {
            let professores: Vec<Json> = membros
                .iter()
                .filter(|m| m.papel == "professor")
                .map(|m| Json::from(m.conta.nome.as_str()))
                .collect();
            let eu = membros.iter().find(|m| m.conta.id == conta.id);
            j.inserir("professores", professores);
            j.inserir(
                "alunos",
                membros.iter().filter(|m| m.papel == "aluno").count() as i64,
            );
            j.inserir(
                "matricula",
                eu.and_then(|m| m.matricula.as_deref())
                    .map(Json::from)
                    .unwrap_or(Json::Nulo),
            );
        }
        j
    }

    /// Uma ação do professor na turma; as que dão certo vão para o registro.
    fn acao_do_professor(
        &self,
        b: &Banco,
        turma: &Turma,
        conta: &Conta,
        acao: &str,
        j: &Json,
        agora: i64,
    ) -> Result<Json, Falha> {
        let r = self.fazer_acao_do_professor(b, turma, conta, acao, j, agora);
        // consultas e o salvamento do rascunho não mudam a turma: fora do registro
        let so_consulta = matches!(
            acao,
            "mensagens/salvar" | "mensagens/previa" | "mensagens/destinatarios" | "regras/ensaiar"
        );
        if r.is_ok() && !so_consulta {
            self.anotar_acao(conta, Some(&turma.id), acao, j);
        }
        r
    }

    fn fazer_acao_do_professor(
        &self,
        b: &Banco,
        turma: &Turma,
        conta: &Conta,
        acao: &str,
        j: &Json,
        agora: i64,
    ) -> Result<Json, Falha> {
        let aberta = || {
            if turma.arquivada.is_some() {
                Err(falha(409, ARQUIVADA))
            } else {
                Ok(())
            }
        };
        let endereco = &self.interno.config.endereco;
        let feito = || Ok(Json::objeto().com("ok", true));
        if let Some(r) = self.acao_de_mensagem(b, turma, conta, acao, j, agora) {
            return r;
        }
        match acao {
            "imagem" => {
                let uso = Uso::de(&campo(j, "uso"))
                    .filter(|u| *u != Uso::Foto)
                    .ok_or_else(|| falha(400, "uso da imagem: logo, logo_escuro ou capa"))?;
                let dados = imagens::de_base64(&campo(j, "dados")).map_err(|e| falha(400, e))?;
                let limpa = imagens::limpar(&dados, uso).map_err(|e| falha(400, e))?;
                let e = b
                    .guardar_imagem(&Dono::Turma(turma.id.clone()), uso, &limpa, agora)
                    .map_err(|e| falha(500, e))?;
                if uso == Uso::Logo {
                    // a versão do escuro era da logo de antes
                    b.apagar_imagem(&Dono::Turma(turma.id.clone()), Uso::LogoEscuro)
                        .map_err(|e| falha(500, e))?;
                }
                if uso == Uso::Capa {
                    // a imagem enviada passa a ser a capa
                    let ap = b.aparencia(&turma.id);
                    let y = ap.obter("capa_y").and_then(Json::numero).unwrap_or(0.5);
                    let cor = ap.obter("cor").and_then(|c| c.texto()).map(str::to_string);
                    b.definir_aparencia(&turma.id, None, y, cor.as_deref())
                        .map_err(|e| falha(500, e))?;
                }
                Ok(Json::objeto()
                    .com("endereco", e)
                    .com("aparencia", b.aparencia(&turma.id)))
            }
            "imagem/apagar" => {
                let uso = Uso::de(&campo(j, "uso"))
                    .filter(|u| *u != Uso::Foto)
                    .ok_or_else(|| falha(400, "uso da imagem: logo, logo_escuro ou capa"))?;
                b.apagar_imagem(&Dono::Turma(turma.id.clone()), uso)
                    .map_err(|e| falha(500, e))?;
                Ok(Json::objeto().com("aparencia", b.aparencia(&turma.id)))
            }
            "aparencia" => {
                let galeria = match j.obter("galeria").and_then(|g| g.texto()) {
                    Some("") | None => None,
                    Some(g) => Some(g.to_string()),
                };
                let cor = match j.obter("cor").and_then(|c| c.texto()) {
                    Some("") | None => None,
                    Some(c) => Some(imagens::validar_cor(c).map_err(|e| falha(400, e))?),
                };
                let y = j.obter("capa_y").and_then(Json::numero).unwrap_or(0.5);
                b.definir_aparencia(&turma.id, galeria.as_deref(), y, cor.as_deref())
                    .map_err(|e| falha(400, e))?;
                Ok(Json::objeto().com("aparencia", b.aparencia(&turma.id)))
            }
            "fotos-colegas" => {
                let ligada = j.obter("ligada").and_then(Json::logico).unwrap_or(false);
                b.definir_fotos_colegas_turma(&turma.id, ligada)
                    .map_err(|e| falha(500, e))?;
                Ok(Json::objeto().com("aparencia", b.aparencia(&turma.id)))
            }
            "alunos/foto" | "alunos/foto/apagar" => {
                let alvo = numero(j, "conta").ok_or_else(|| falha(400, "diga a conta"))?;
                let membro = b
                    .membros(&turma.id)
                    .into_iter()
                    .any(|m| m.conta.id == alvo && m.papel == "aluno");
                if !membro {
                    return Err(falha(404, "essa conta não é aluno da turma"));
                }
                if acao == "alunos/foto/apagar" {
                    b.apagar_imagem(&Dono::Conta(alvo), Uso::Foto)
                        .map_err(|e| falha(500, e))?;
                    return feito();
                }
                let dados = imagens::de_base64(&campo(j, "dados")).map_err(|e| falha(400, e))?;
                let limpa = imagens::limpar(&dados, Uso::Foto).map_err(|e| falha(400, e))?;
                let e = b
                    .guardar_imagem(&Dono::Conta(alvo), Uso::Foto, &limpa, agora)
                    .map_err(|e| falha(500, e))?;
                Ok(Json::objeto().com("endereco", e))
            }
            "dados" => {
                let titulo = t::validar_titulo(&campo(j, "titulo")).map_err(|e| falha(400, e))?;
                let disciplina = opcional(j, "disciplina", 120, "a disciplina")?;
                let periodo = opcional(j, "periodo", 40, "o período")?;
                b.editar_turma(
                    &turma.id,
                    &titulo,
                    disciplina.as_deref(),
                    periodo.as_deref(),
                )
                .map_err(|e| falha(500, e))?;
                feito()
            }
            "codigo" => {
                aberta()?;
                let dias = numero(j, "dias")
                    .unwrap_or(t::DIAS_DO_CODIGO)
                    .clamp(1, t::DIAS_DO_CODIGO_MAXIMO);
                b.trocar_codigo(&turma.id, conta.id, agora, agora + dias * 86_400)
                    .map_err(|e| falha(500, e))?;
                Ok(self.json_do_codigo(b, &turma.id))
            }
            "codigo/ativo" => {
                aberta()?;
                let ativo = j.obter("ativo").and_then(Json::logico).unwrap_or(false);
                b.ligar_codigo(&turma.id, ativo)
                    .map_err(|e| falha(500, e))?;
                Ok(self.json_do_codigo(b, &turma.id))
            }
            "convite-professor" => {
                aberta()?;
                let para = match campo(j, "email").trim() {
                    "" => None,
                    e => Some(contas::normalizar_email(e).map_err(|e| falha(400, e))?),
                };
                let codigo = contas::segredo().map_err(|e| falha(500, e))?;
                let expira = agora + contas::VALIDADE_CONVITE;
                b.criar_convite_de_turma(
                    &contas::resumo(&codigo),
                    &turma.id,
                    "professor",
                    conta.id,
                    None,
                    None,
                    None,
                    agora,
                    expira,
                )
                .map_err(|e| falha(500, e))?;
                let link = contas::link_da_tela(endereco, "convite", &codigo);
                let enviado = para.as_deref().is_some_and(|para| {
                    self.mandar_email(
                        para,
                        &format!("Convite para a turma {}", turma.titulo),
                        &format!(
                            "Olá.\n\n{} convidou você para ser professor da turma {}. Para aceitar, abra o link abaixo. Ele vale até {}:\n\n{link}",
                            conta.nome,
                            turma.titulo,
                            self.data(expira)
                        ),
                        "convite",
                    )
                });
                Ok(Json::objeto()
                    .com("expira", expira)
                    .com("link", link)
                    .com("enviado", enviado))
            }
            "alunos/importar" => {
                aberta()?;
                let (linhas, erros) = t::ler_lista(&campo(j, "csv"));
                if linhas.is_empty() && erros.is_empty() {
                    return Err(falha(400, "a lista está vazia"));
                }
                let mut saida = Vec::new();
                let mut erros: Vec<Json> = erros
                    .into_iter()
                    .map(|(n, e)| Json::objeto().com("linha", n as i64).com("erro", e))
                    .collect();
                let enviar = j.obter("enviar").and_then(Json::logico) == Some(true);
                for l in linhas {
                    match self.importar_um(b, turma, conta, &l, agora) {
                        Ok((r, link)) => {
                            let enviado = enviar && self.avisar_importado(turma, conta, &l, &r);
                            let situacao = match r {
                                Importado::Convite(_) => "convite",
                                Importado::Entrou => "entrou",
                                Importado::JaEstava => "ja_estava",
                            };
                            saida.push(
                                Json::objeto()
                                    .com("linha", l.linha as i64)
                                    .com("nome", l.nome.as_str())
                                    .com("email", l.email.as_str())
                                    .com("situacao", situacao)
                                    .com("link", link.map(Json::from).unwrap_or(Json::Nulo))
                                    .com("enviado", enviado),
                            );
                        }
                        Err(e) => {
                            erros.push(Json::objeto().com("linha", l.linha as i64).com("erro", e))
                        }
                    }
                }
                Ok(Json::objeto().com("pessoas", saida).com("erros", erros))
            }
            "alunos/remover" => {
                let alvo = numero(j, "conta").ok_or_else(|| falha(400, "falta a conta"))?;
                if !b
                    .remover_aluno(&turma.id, alvo)
                    .map_err(|e| falha(500, e))?
                {
                    return Err(falha(404, "esse aluno não está na turma"));
                }
                feito()
            }
            "alunos/matricula" => {
                let alvo = numero(j, "conta").ok_or_else(|| falha(400, "falta a conta"))?;
                let matricula = opcional(j, "matricula", 40, "a matrícula")?;
                if !b
                    .definir_matricula(&turma.id, alvo, matricula.as_deref())
                    .map_err(|e| falha(500, e))?
                {
                    return Err(falha(404, "essa pessoa não está na turma"));
                }
                feito()
            }
            "alunos/senha" => {
                let alvo = numero(j, "conta").ok_or_else(|| falha(400, "falta a conta"))?;
                let aluno = b
                    .conta(alvo)
                    .filter(|c| !c.professor())
                    .filter(|_| b.papel_na_turma(&turma.id, alvo).as_deref() == Some("aluno"))
                    .ok_or_else(|| falha(404, "esse aluno não está na turma"))?;
                let codigo = contas::segredo().map_err(|e| falha(500, e))?;
                let expira = agora + contas::VALIDADE_REDEFINICAO;
                b.criar_link_de_senha(
                    &contas::resumo(&codigo),
                    aluno.id,
                    "redefinir",
                    agora,
                    expira,
                )
                .map_err(|e| falha(500, e))?;
                let link = contas::link_da_tela(endereco, "senha", &codigo);
                let enviado = j.obter("enviar").and_then(Json::logico) == Some(true)
                    && self.mandar_email(
                        &aluno.email,
                        "Troca de senha",
                        &format!(
                            "Olá, {}.\n\n{}, da turma {}, gerou um link para você trocar a senha. Ele vale por 1 hora:\n\n{link}",
                            super::super::hospedagem::primeiro_nome(&aluno.nome),
                            conta.nome,
                            turma.titulo
                        ),
                        "senha",
                    );
                Ok(Json::objeto()
                    .com("nome", aluno.nome.as_str())
                    .com("expira", expira)
                    .com("link", link)
                    .com("enviado", enviado))
            }
            "arquivar" => {
                let arquivar = j.obter("arquivada").and_then(Json::logico).unwrap_or(true);
                b.arquivar_turma(&turma.id, arquivar.then_some(agora))
                    .map_err(|e| falha(500, e))?;
                feito()
            }
            "chave-app" => {
                aberta()?;
                let chave = format!(
                    "gandr_{}",
                    crate::aleatorio::identificador(40).map_err(|e| falha(500, e))?
                );
                b.guardar_chave_app(
                    &super::super::painel::resumo_da_chave(&chave),
                    &turma.id,
                    &t::usuario_da_conta(conta.id),
                    &conta.nome,
                    agora,
                )
                .map_err(|e| falha(500, e))?;
                Ok(Json::objeto()
                    .com("chave", chave)
                    .com("endereco", endereco.as_str()))
            }
            "chave-app/apagar" => {
                if !b
                    .apagar_chave(&turma.id, conta.id, &campo(j, "id"))
                    .map_err(|e| falha(500, e))?
                {
                    return Err(falha(404, "chave não encontrada"));
                }
                feito()
            }
            "atividades" => {
                aberta()?;
                self.criar_atividade(b, turma, conta, j, agora)
            }
            _ => match acao.split('/').collect::<Vec<_>>().as_slice() {
                ["atividades", n, "editar"] => {
                    aberta()?;
                    let antiga = self.atividade_da_turma(b, turma, n)?;
                    self.editar_atividade(b, turma, &antiga, j)
                }
                ["atividades", n, "apagar"] => {
                    let antiga = self.atividade_da_turma(b, turma, n)?;
                    b.apagar_atividade(antiga.id).map_err(|e| falha(500, e))?;
                    feito()
                }
                _ => Err(falha(404, "rota desconhecida")),
            },
        }
    }

    /// As atividades da turma; para o aluno, com o que ele já fez.
    fn atividades_json(
        &self,
        b: &Banco,
        turma: &Turma,
        papel: &str,
        conta: &Conta,
        agora: i64,
    ) -> Vec<Json> {
        let titulos = self.titulos();
        let usuario = t::usuario_da_conta(conta.id);
        b.atividades_da_turma(&turma.id)
            .iter()
            .map(|a| {
                let mut j = a.json().com("momento", crate::notas::momento(a, agora));
                if let Some(e) = a.exercicio() {
                    j.inserir(
                        "titulo_do_exercicio",
                        titulos.get(e).cloned().unwrap_or_else(|| e.to_string()),
                    );
                }
                if let Some(pv) = a.prova().and_then(|id| b.prova(id).ok().flatten()) {
                    j.inserir("questoes", pv.exercicios.len() as i64);
                }
                if papel != "professor" {
                    let sit = b.situacao(a, &usuario);
                    j.inserir(
                        "restantes",
                        if a.tentativas == 0 {
                            Json::Nulo
                        } else {
                            Json::from((a.tentativas - sit.tentativas).max(0))
                        },
                    );
                    j.inserir("situacao", sit.json());
                }
                j
            })
            .collect()
    }

    fn atividade_da_turma(&self, b: &Banco, turma: &Turma, n: &str) -> Result<Atividade, Falha> {
        n.parse::<i64>()
            .ok()
            .and_then(|id| b.atividade(id))
            .filter(|a| a.turma == turma.id)
            .ok_or_else(|| falha(404, "atividade não encontrada nesta turma"))
    }

    /// Os campos comuns da atividade, lidos do corpo.
    fn dados_da_atividade(&self, j: &Json, base: Atividade) -> Atividade {
        let data = |nome: &str, antiga: Option<i64>| match j.obter(nome) {
            Some(Json::Nulo) => None,
            Some(x) => x.inteiro().or(antiga),
            None => antiga,
        };
        Atividade {
            titulo: j
                .obter("titulo")
                .and_then(Json::texto)
                .map(|x| x.trim().to_string())
                .unwrap_or(base.titulo.clone()),
            abre: data("abre", base.abre),
            prazo: data("prazo", base.prazo),
            nota_maxima: j
                .obter("nota_maxima")
                .and_then(Json::numero)
                .unwrap_or(base.nota_maxima),
            tentativas: numero(j, "tentativas").unwrap_or(base.tentativas),
            aceita_atraso: j
                .obter("aceita_atraso")
                .and_then(Json::logico)
                .unwrap_or(base.aceita_atraso),
            desconto: numero(j, "desconto").unwrap_or(base.desconto),
            peso: j.obter("peso").and_then(Json::numero).unwrap_or(base.peso),
            ..base
        }
    }

    /// A prova descrita no corpo (questões do catálogo da turma).
    fn prova_do_corpo(
        &self,
        turma: &Turma,
        j: &Json,
        titulo: &str,
        base: Option<&Prova>,
    ) -> Result<Prova, Falha> {
        let inteiro = |nome: &str, antigo: Option<i64>| {
            numero(j, nome)
                .or(antigo)
                .ok_or_else(|| falha(400, format!("falta `{nome}` da prova")))
        };
        let logico =
            |nome: &str, antigo: bool| j.obter(nome).and_then(Json::logico).unwrap_or(antigo);
        let questoes: Vec<String> = match j.obter("questoes").and_then(Json::lista) {
            Some(v) => v
                .iter()
                .filter_map(|x| x.texto().map(str::to_string))
                .collect(),
            None => base.map(|p| p.exercicios.clone()).unwrap_or_default(),
        };
        let prova = Prova {
            id: base.map(|p| p.id).unwrap_or(0),
            turma: turma.id.clone(),
            titulo: titulo.to_string(),
            inicio: inteiro("inicio", base.map(|p| p.inicio))?,
            fim: inteiro("fim", base.map(|p| p.fim))?,
            exercicios: questoes,
            aleatoria: logico("aleatoria", base.map(|p| p.aleatoria).unwrap_or(true)),
            bloquear_colar: logico(
                "bloquear_colar",
                base.map(|p| p.bloquear_colar).unwrap_or(true),
            ),
        };
        if prova.fim <= prova.inicio {
            return Err(falha(400, "o fim da prova precisa ser depois do início"));
        }
        if prova.exercicios.is_empty() {
            return Err(falha(400, "escolha ao menos uma questão"));
        }
        if let Some(x) = prova
            .exercicios
            .iter()
            .find(|x| !self.exercicio_visivel(&turma.id, x))
        {
            return Err(falha(
                400,
                format!("a questão {x:?} não está no banco da turma"),
            ));
        }
        Ok(prova)
    }

    fn criar_atividade(
        &self,
        b: &Banco,
        turma: &Turma,
        conta: &Conta,
        j: &Json,
        agora: i64,
    ) -> Result<Json, Falha> {
        let tipo = campo(j, "tipo");
        let alvo = match tipo.as_str() {
            "prova" => Alvo::Prova(0),
            "exercicio" | "" => {
                let e = campo(j, "exercicio");
                if !self.exercicio_visivel(&turma.id, &e) {
                    return Err(falha(
                        400,
                        format!("o exercício {e:?} não está no banco da turma"),
                    ));
                }
                Alvo::Exercicio(e)
            }
            outro => {
                return Err(falha(
                    400,
                    format!("tipo de atividade desconhecido: {outro:?}"),
                ))
            }
        };
        let titulo_padrao = match &alvo {
            Alvo::Exercicio(e) => self.titulos().get(e).cloned().unwrap_or_default(),
            Alvo::Prova(_) => String::new(),
        };
        let base = Atividade {
            id: 0,
            turma: turma.id.clone(),
            alvo,
            titulo: titulo_padrao,
            abre: None,
            prazo: None,
            nota_maxima: 10.0,
            tentativas: 0,
            aceita_atraso: false,
            desconto: 0,
            peso: 1.0,
            criada: agora,
        };
        let a = self.dados_da_atividade(j, base);
        let id = if matches!(a.alvo, Alvo::Prova(_)) {
            crate::atividades::validar(&Atividade {
                alvo: Alvo::Exercicio("prova".into()),
                abre: None,
                prazo: None,
                ..a.clone()
            })
            .map_err(|e| falha(400, e))?;
            let prova = self.prova_do_corpo(turma, j, &a.titulo, None)?;
            b.criar_prova_e_atividade(&prova, &a, conta.id, agora)
        } else {
            b.criar_atividade(&a, conta.id, agora)
        }
        .map_err(|e| falha(400, e))?;
        self.registrar(&format!(
            "turma {}: {} publicou a atividade {}",
            turma.id, conta.nome, a.titulo
        ));
        let criada = b
            .atividade(id)
            .ok_or_else(|| falha(500, "atividade sumiu"))?;
        self.avisar_atividade_nova(b, turma, conta, &criada);
        Ok(criada.json())
    }

    fn editar_atividade(
        &self,
        b: &Banco,
        turma: &Turma,
        antiga: &Atividade,
        j: &Json,
    ) -> Result<Json, Falha> {
        let mut a = self.dados_da_atividade(j, antiga.clone());
        if let Some(id) = antiga.prova() {
            let base = b.prova(id).map_err(|e| falha(500, e))?;
            crate::atividades::validar(&Atividade {
                alvo: Alvo::Exercicio("prova".into()),
                abre: None,
                prazo: None,
                ..a.clone()
            })
            .map_err(|e| falha(400, e))?;
            let prova = self.prova_do_corpo(turma, j, &a.titulo, base.as_ref())?;
            a.abre = Some(prova.inicio);
            a.prazo = Some(prova.fim);
            b.atualizar_prova(&prova).map_err(|e| falha(500, e))?;
        }
        b.editar_atividade(&a).map_err(|e| falha(400, e))?;
        let nova = b
            .atividade(a.id)
            .ok_or_else(|| falha(500, "atividade sumiu"))?;
        if nova.prazo != antiga.prazo {
            self.avisar_prazo_mudou(b, turma, &nova);
        }
        Ok(nova.json())
    }

    /// Uma pessoa da lista: entra direto se já tem conta de aluno, senão ganha
    /// um convite. Devolve o link do convite, quando há.
    fn importar_um(
        &self,
        b: &Banco,
        turma: &Turma,
        professor: &Conta,
        l: &t::LinhaDaLista,
        agora: i64,
    ) -> Result<(Importado, Option<String>), String> {
        if let Some((existente, _)) = b.conta_por_email(&l.email) {
            if existente.professor() {
                return Err(format!(
                    "{} é uma conta de professor. Use o convite de professor",
                    l.email
                ));
            }
            let novo = b.entrar_na_turma(
                &turma.id,
                &existente,
                "aluno",
                l.matricula.as_deref(),
                agora,
            )?;
            return Ok((
                if novo {
                    Importado::Entrou
                } else {
                    Importado::JaEstava
                },
                None,
            ));
        }
        let codigo = contas::segredo()?;
        b.criar_convite_de_turma(
            &contas::resumo(&codigo),
            &turma.id,
            "aluno",
            professor.id,
            Some(&l.email),
            Some(&l.nome),
            l.matricula.as_deref(),
            agora,
            agora + t::VALIDADE_CONVITE_DA_LISTA,
        )?;
        let link = contas::link_da_tela(&self.interno.config.endereco, "convite", &codigo);
        Ok((Importado::Convite(link.clone()), Some(link)))
    }

    /// O e-mail para quem veio na lista: o convite, ou o aviso de que entrou.
    fn avisar_importado(
        &self,
        turma: &Turma,
        professor: &Conta,
        l: &t::LinhaDaLista,
        r: &Importado,
    ) -> bool {
        let ola = super::super::hospedagem::primeiro_nome(&l.nome);
        let endereco = &self.interno.config.endereco;
        match r {
            Importado::Convite(link) => self.mandar_email(
                &l.email,
                &format!("Convite para a turma {}", turma.titulo),
                &format!(
                    "Olá, {ola}.\n\n{} adicionou você à turma {}. Para criar a sua conta e entrar na turma, abra o link abaixo. Ele vale por 30 dias:\n\n{link}",
                    professor.nome, turma.titulo
                ),
                "convite",
            ),
            Importado::Entrou => self.mandar_email(
                &l.email,
                &format!("Você entrou na turma {}", turma.titulo),
                &format!(
                    "Olá, {ola}.\n\n{} adicionou você à turma {}. Para ver a turma, entre com a sua conta em {endereco}/editor/turmas.html.",
                    professor.nome, turma.titulo
                ),
                "turma",
            ),
            Importado::JaEstava => false,
        }
    }
}
