//! As rotas das turmas da plataforma, dentro de `/conta/api/`.
//!
//! Para todos com sessão:
//!
//! - `GET turmas`: as turmas da conta;
//! - `GET turmas/{id}`: a turma, com a lista de alunos, o código, os convites
//!   e as chaves do app quando quem pede é professor dela;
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
//! - `POST turmas/{id}/chave-app` e `POST turmas/{id}/chave-app/apagar` `{id}`.
//!
//! Errar o código 30 vezes do mesmo endereço de rede bloqueia novas tentativas
//! por 15 minutos (429).

use super::*;
use crate::turmas::{self as t, Importado, Turma};

const FALHAS_DE_CODIGO: usize = 30;
const CODIGO_RUIM: &str = "código inválido, vencido ou desligado; confira com o professor";
const ARQUIVADA: &str = "a turma está arquivada; desarquive para mudar";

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
                    .com("turma", turma.json())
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
                        "o código é para alunos; peça a um professor da turma um convite de professor",
                    ));
                }
                let novo = b
                    .entrar_na_turma(&turma.id, &conta, "aluno", None, agora)
                    .map_err(|e| falha(500, e))?;
                ok(Json::objeto()
                    .com("turma", turma.json())
                    .com("ja_estava", !novo))
            }
            ("POST", ["turma", "criar-conta"]) => {
                let j = corpo(p)?;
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
                        "este e-mail já tem conta; entre com ele e use o código de novo",
                    ));
                }
                let phc = contas::cifrar_senha(&senha).map_err(|e| falha(500, e))?;
                let id = b
                    .criar_conta(&nome, &email, "aluno", Some(&phc), agora)
                    .map_err(|e| falha(409, e))?;
                let conta = b.conta(id).ok_or_else(|| falha(500, "conta sumiu"))?;
                b.entrar_na_turma(&turma.id, &conta, "aluno", None, agora)
                    .map_err(|e| falha(500, e))?;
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
                "muitos códigos errados; espere 15 minutos e confira o código com o professor",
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
        let mut j = turma.json().com("papel", papel);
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

    fn acao_do_professor(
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
        match acao {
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
                Ok(Json::objeto()
                    .com("expira", expira)
                    .com("link", contas::link_da_tela(endereco, "convite", &codigo)))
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
                for l in linhas {
                    match self.importar_um(b, turma, conta, &l, agora) {
                        Ok((r, link)) => {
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
                                    .com("link", link.map(Json::from).unwrap_or(Json::Nulo)),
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
                Ok(Json::objeto()
                    .com("nome", aluno.nome.as_str())
                    .com("expira", expira)
                    .com("link", contas::link_da_tela(endereco, "senha", &codigo)))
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
            _ => Err(falha(404, "rota desconhecida")),
        }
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
                    "{} é de uma conta de professor; use o convite de professor",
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
}
