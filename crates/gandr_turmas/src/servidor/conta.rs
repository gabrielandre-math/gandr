//! A API das contas (`/conta/api/...`), em JSON, para a tela de turmas.
//!
//! A sessão vai num cookie `HttpOnly` (`__Host-gandr` quando o endereço é
//! https). Todo `POST` exige `Content-Type: application/json` e, se o
//! navegador mandar `Origin`, a mesma origem do `endereco` do servidor; com
//! sessão aberta, o `POST` também leva o cabeçalho `X-Gandr-Csrf` com o token
//! que `GET eu` devolve.
//!
//! - `GET eu`: a conta da sessão e o token anti-CSRF (401 sem sessão);
//! - `POST entrar` `{email, senha}`; `POST sair`;
//! - `POST senha` `{atual, nova}`: troca a senha e fecha as outras sessões;
//! - `GET convite?codigo=` e `POST convite/aceitar` `{codigo, nome, email, senha}`;
//! - `GET convites` e `POST convites` `{papel}`: convites de um professor;
//! - `GET senha/link?codigo=` e `POST senha/link` `{codigo, senha}`: o link de
//!   primeiro acesso ou de senha nova, que o terminal gera;
//! - `POST senha/esqueci` `{email}`: manda por e-mail um link de senha nova
//!   (responde igual exista a conta ou não; 503 sem `[email]`);
//! - `GET servidor`: nome, se manda e-mail, versão dos termos e contato;
//! - `GET termos` e `POST termos/aceitar` `{aceito}`: termos de uso e
//!   política de privacidade;
//! - `GET dados`: tudo o que o servidor guarda da conta, em JSON;
//! - `POST excluir` `{senha}`: o aluno exclui a própria conta;
//! - `GET imagem/{id}`: uma imagem guardada (foto de conta só para quem pode
//!   ver; logo e capa de turma para todos);
//! - `POST eu/foto` `{dados}`, `POST eu/foto/apagar` e `POST eu/foto/colegas`
//!   `{ligada}`: a minha foto e se os colegas podem vê-la;
//! - `turmas`, `turma/...` e `convite/usar`: as turmas da plataforma (veja o
//!   módulo `turma`).
//!
//! Errar a senha 5 vezes com o mesmo e-mail, ou 30 vezes do mesmo endereço de
//! rede, bloqueia novas tentativas por 15 minutos (429).

use super::*;
use crate::contas::{self, Conta};

mod turma;

/// A janela das tentativas de entrar que falharam, em segundos.
pub(super) const JANELA_DE_TENTATIVAS: i64 = 15 * 60;
const FALHAS_POR_EMAIL: usize = 5;
const FALHAS_POR_ENDERECO: usize = 30;

const ERRO_DE_ENTRADA: &str = "E-mail ou senha incorretos.";
const PEDIDOS_DE_SENHA_POR_EMAIL: usize = 3;
const PEDIDOS_DE_SENHA_POR_ENDERECO: usize = 20;
pub(super) const SEM_ACEITE: &str =
    "para criar a conta, leia e aceite os termos de uso e a política de privacidade";

fn corpo(p: &Pedido) -> Result<Json, Falha> {
    Json::ler(&String::from_utf8_lossy(&p.corpo))
        .map_err(|e| falha(400, format!("JSON inválido: {e}")))
}

fn campo(j: &Json, nome: &str) -> String {
    j.obter(nome)
        .and_then(|x| x.texto())
        .unwrap_or_default()
        .to_string()
}

/// `https://host:porta` de um endereço (sem caminho).
fn origem(endereco: &str) -> String {
    let resto = endereco.find("://").map(|i| i + 3).unwrap_or(0);
    match endereco[resto..].find('/') {
        Some(i) => endereco[..resto + i].to_string(),
        None => endereco.to_string(),
    }
    .to_ascii_lowercase()
}

impl Servidor {
    fn cookie_de_sessao(&self) -> &'static str {
        if self.seguro() {
            "__Host-gandr"
        } else {
            "gandr_sessao"
        }
    }

    fn seguro(&self) -> bool {
        self.interno.config.endereco.starts_with("https://")
    }

    fn cookie(&self, valor: &str, idade: i64) -> String {
        format!(
            "{}={valor}; Path=/; HttpOnly; SameSite=Lax; Max-Age={idade}{}",
            self.cookie_de_sessao(),
            if self.seguro() { "; Secure" } else { "" }
        )
    }

    /// O endereço de rede de quem pediu. Atrás de um proxy na mesma máquina
    /// (o pedido chega de 127.0.0.1 ou ::1), vale o último `X-Forwarded-For`.
    fn endereco_de(p: &Pedido) -> String {
        let remoto = p.remoto.clone().unwrap_or_default();
        let local = remoto == "127.0.0.1" || remoto == "::1";
        if local {
            if let Some(x) = p.cabecalho("x-forwarded-for") {
                if let Some(ultimo) = x.rsplit(',').next().map(str::trim) {
                    if !ultimo.is_empty() {
                        return ultimo.to_string();
                    }
                }
            }
        }
        remoto
    }

    fn bloqueado(&self, chaves: &[(String, usize)]) -> bool {
        let agora = tempo::agora();
        let e = self.estado();
        chaves.iter().any(|(k, limite)| {
            e.tentativas
                .get(k)
                .map(|v| {
                    v.iter()
                        .filter(|t| **t + JANELA_DE_TENTATIVAS > agora)
                        .count()
                        >= *limite
                })
                .unwrap_or(false)
        })
    }

    fn anotar_falha(&self, chaves: &[(String, usize)]) {
        let agora = tempo::agora();
        let mut e = self.estado();
        e.limpar(agora);
        for (k, _) in chaves {
            e.tentativas.entry(k.clone()).or_default().push(agora);
        }
    }

    pub(super) fn conta(&self, p: &Pedido) -> Resposta {
        let rota = p.caminho.trim_start_matches("/conta/api/");
        let r = self.rota_da_conta(p, rota);
        let r = match r {
            Ok(r) => r,
            Err(f) => Resposta::json(
                f.status,
                Json::objeto()
                    .com("erro", f.mensagem.as_str())
                    .com("codigo", f.codigo)
                    .escrever(),
            ),
        };
        r.com("Cache-Control", "no-store")
            .com("X-Content-Type-Options", "nosniff")
            .com("X-Frame-Options", "DENY")
            .com("Referrer-Policy", "no-referrer")
    }

    /// A sessão do cookie: o resumo, a conta e o token anti-CSRF.
    pub(super) fn sessao_da_conta(&self, p: &Pedido) -> Option<(String, Conta, String)> {
        let b = self.interno.banco.as_ref()?;
        let valor = p.cookie(self.cookie_de_sessao())?;
        if valor.is_empty() || valor.len() > 128 {
            return None;
        }
        let resumo = contas::resumo(&valor);
        let (conta, csrf) = b.sessao(&resumo, tempo::agora())?;
        Some((resumo, conta, csrf))
    }

    /// Abre uma sessão e devolve a resposta com o cookie.
    fn abrir_sessao_de(&self, conta: &Conta) -> Result<Resposta, Falha> {
        let b = self.banco_das_contas()?;
        let valor = contas::segredo().map_err(|e| falha(500, e))?;
        let csrf = contas::segredo().map_err(|e| falha(500, e))?;
        b.abrir_sessao(&contas::resumo(&valor), conta.id, &csrf, tempo::agora())
            .map_err(|e| falha(500, e))?;
        Ok(Resposta::json(
            200,
            Json::objeto()
                .com("conta", conta.json())
                .com("csrf", csrf.as_str())
                .escrever(),
        )
        .com("Set-Cookie", &self.cookie(&valor, contas::VALIDADE_SESSAO)))
    }

    pub(super) fn banco_das_contas(&self) -> Result<&Banco, Falha> {
        self.interno
            .banco
            .as_ref()
            .ok_or_else(|| falha(503, "o servidor não abriu o banco em `dados`"))
    }

    /// Um `POST` só vale em JSON e da mesma origem do servidor.
    fn conferir_post(&self, p: &Pedido) -> Result<(), Falha> {
        let tipo = p.cabecalho("content-type").unwrap_or_default();
        if !tipo.to_ascii_lowercase().starts_with("application/json") {
            return Err(falha(415, "mande o corpo em JSON (application/json)"));
        }
        self.conferir_origem(p)
    }

    /// O próprio computador do servidor, sem HTTPS: quem sobe as turmas para a
    /// rede da sala também abre por `localhost`.
    fn origem_local(&self, p: &Pedido, origem: &str) -> bool {
        let Some(maquina) = origem.strip_prefix("http://") else {
            return false;
        };
        let nome = maquina.split(':').next().unwrap_or_default();
        self.interno.config.endereco.starts_with("http://")
            && matches!(nome, "localhost" | "127.0.0.1")
            && p.cabecalho("host") == Some(maquina)
    }

    /// Recusa pedidos de outro site ou de outra origem.
    pub(super) fn conferir_origem(&self, p: &Pedido) -> Result<(), Falha> {
        if p.cabecalho("sec-fetch-site") == Some("cross-site") {
            return Err(falha(403, "pedido de outro site recusado"));
        }
        if let Some(o) = p.cabecalho("origin") {
            let o = o.to_ascii_lowercase();
            if o != origem(&self.interno.config.endereco) && !self.origem_local(p, &o) {
                return Err(falha(403, "pedido de outra origem recusado"));
            }
        }
        Ok(())
    }

    /// A conta da sessão, para rotas que pedem login; num `POST`, também o
    /// token anti-CSRF.
    pub(super) fn exigir_sessao(&self, p: &Pedido) -> Result<(String, Conta), Falha> {
        let (resumo, conta, csrf) = self
            .sessao_da_conta(p)
            .ok_or_else(|| falha(401, "entre com sua conta"))?;
        if p.metodo == "POST" {
            let veio = p.cabecalho("x-gandr-csrf").unwrap_or_default();
            if !iguais(veio.as_bytes(), csrf.as_bytes()) {
                return Err(falha(
                    403,
                    "token anti-CSRF ausente ou errado; recarregue a página",
                ));
            }
        }
        Ok((resumo, conta))
    }

    fn rota_da_conta(&self, p: &Pedido, rota: &str) -> Result<Resposta, Falha> {
        let b = self.banco_das_contas()?;
        let agora = tempo::agora();
        // o descadastro de um clique vem do programa de e-mail, sem sessão e
        // sem JSON (RFC 8058); vale o token da conta
        if p.metodo == "POST" && rota == "descadastrar" {
            let r = b.descadastrar(
                &p.parametro("t").unwrap_or_default(),
                &p.parametro("tipo").unwrap_or_default(),
            );
            return Ok(match r {
                Ok(nome) => Resposta::texto(
                    200,
                    format!(
                        "Pronto: \"{nome}\" não chega mais por e-mail. Continua na plataforma.\n"
                    ),
                ),
                Err(e) => Resposta::texto(400, format!("{e}\n")),
            });
        }
        if p.metodo == "POST" {
            self.conferir_post(p)?;
        } else if p.metodo != "GET" {
            return Err(falha(405, "método não permitido"));
        }
        let ok = |j: Json| Ok(Resposta::json(200, j.escrever()));
        match (p.metodo.as_str(), rota) {
            ("GET", "eu") => {
                let (_, conta, csrf) = self
                    .sessao_da_conta(p)
                    .ok_or_else(|| falha(401, "entre com sua conta"))?;
                let versao = self.versao_dos_termos();
                let aceitos = b.termos_da_conta(conta.id);
                let pendentes = aceitos.as_deref() != Some(versao);
                let instituicao = b
                    .nome_da_instituicao_da_conta(conta.id)
                    .unwrap_or_else(|| self.interno.config.nome.clone());
                let foto = b.endereco_da_imagem(
                    &crate::imagens::Dono::Conta(conta.id),
                    crate::imagens::Uso::Foto,
                );
                ok(Json::objeto()
                    .com("conta", conta.json())
                    .com(
                        "foto",
                        foto.map(|e| Json::from(e.as_str())).unwrap_or(Json::Nulo),
                    )
                    .com("foto_colegas", b.foto_colegas_da_conta(conta.id))
                    .com("csrf", csrf.as_str())
                    .com("instituicao", instituicao)
                    .com("termos_pendentes", pendentes)
                    .com("termos_nunca", aceitos.is_none()))
            }
            ("GET", "servidor") => {
                let pv = &self.interno.config.privacidade;
                ok(Json::objeto()
                    .com("nome", self.interno.config.nome.as_str())
                    .com("email", self.email_ligado())
                    .com("termos_versao", pv.versao.as_str())
                    .com(
                        "contato",
                        pv.contato.as_deref().map(Json::from).unwrap_or(Json::Nulo),
                    ))
            }
            ("GET", "termos") => {
                let pv = &self.interno.config.privacidade;
                let (termos, politica) = self.textos_de_privacidade();
                ok(Json::objeto()
                    .com("versao", pv.versao.as_str())
                    .com("termos", termos)
                    .com("politica", politica)
                    .com(
                        "contato",
                        pv.contato.as_deref().map(Json::from).unwrap_or(Json::Nulo),
                    ))
            }
            ("POST", "termos/aceitar") => {
                let (_, conta) = self.exigir_sessao(p)?;
                let j = corpo(p)?;
                if j.obter("aceito").and_then(Json::logico) != Some(true) {
                    return Err(falha(400, "marque que leu e aceita os termos"));
                }
                b.aceitar_termos(conta.id, self.versao_dos_termos(), agora)
                    .map_err(|e| falha(500, e))?;
                ok(Json::objeto().com("ok", true))
            }
            ("POST", "senha/esqueci") => {
                if !self.email_ligado() {
                    return Err(falha(
                        503,
                        "este servidor não manda e-mail; peça um link de senha nova ao professor ou a quem cuida do servidor",
                    ));
                }
                let j = corpo(p)?;
                let Ok(email) = contas::normalizar_email(&campo(&j, "email")) else {
                    return Err(falha(400, "confira o e-mail"));
                };
                let chaves = [
                    (format!("esqueci:{email}"), PEDIDOS_DE_SENHA_POR_EMAIL),
                    (
                        format!("esqueci-rede:{}", Self::endereco_de(p)),
                        PEDIDOS_DE_SENHA_POR_ENDERECO,
                    ),
                ];
                if self.bloqueado(&chaves) {
                    return Err(falha(
                        429,
                        "muitos pedidos de senha nova; espere 15 minutos e confira a caixa de entrada e o spam",
                    ));
                }
                self.anotar_falha(&chaves);
                if let Some((conta, _)) = b.conta_por_email(&email) {
                    let codigo = contas::segredo().map_err(|e| falha(500, e))?;
                    b.criar_link_de_senha(
                        &contas::resumo(&codigo),
                        conta.id,
                        "redefinir",
                        agora,
                        agora + contas::VALIDADE_REDEFINICAO,
                    )
                    .map_err(|e| falha(500, e))?;
                    let link =
                        contas::link_da_tela(&self.interno.config.endereco, "senha", &codigo);
                    self.mandar_email(
                        &conta.email,
                        "Senha nova",
                        &format!(
                            "Olá, {}.\n\nAlguém pediu uma senha nova para a sua conta. Para escolher a senha, abra o link abaixo. Ele vale por 1 hora e funciona uma vez só:\n\n{link}\n\nSe não foi você, ignore esta mensagem: a senha atual continua valendo.",
                            hospedagem::primeiro_nome(&conta.nome)
                        ),
                        "senha",
                    );
                }
                ok(Json::objeto().com("ok", true))
            }
            ("GET", "dados") => {
                let (_, conta) = self.exigir_sessao(p)?;
                let d = b.dados_da_conta(conta.id).map_err(|e| falha(500, e))?;
                let d = Json::objeto()
                    .com("servidor", self.interno.config.endereco.as_str())
                    .com("gerado", tempo::iso8601(agora))
                    .com("dados", d);
                Ok(Resposta::json(200, d.escrever()).com(
                    "Content-Disposition",
                    "attachment; filename=\"meus-dados.json\"",
                ))
            }
            ("POST", "excluir") => {
                let (_, conta) = self.exigir_sessao(p)?;
                if conta.professor() {
                    return Err(falha(
                        403,
                        "a conta de professor é excluída por quem cuida do servidor (gandr turmas conta excluir)",
                    ));
                }
                let j = corpo(p)?;
                let phc = b.senha_da_conta(conta.id).unwrap_or_default();
                if !contas::conferir_senha(&campo(&j, "senha"), &phc) {
                    return Err(falha(400, "a senha não confere"));
                }
                self.excluir_conta(&conta).map_err(|e| falha(500, e))?;
                Ok(
                    Resposta::json(200, Json::objeto().com("ok", true).escrever())
                        .com("Set-Cookie", &self.cookie("", 0)),
                )
            }
            ("POST", "entrar") => {
                let j = corpo(p)?;
                let senha = campo(&j, "senha");
                let email = contas::normalizar_email(&campo(&j, "email"))
                    .map_err(|_| falha(401, ERRO_DE_ENTRADA))?;
                let chaves = [
                    (format!("email:{email}"), FALHAS_POR_EMAIL),
                    (
                        format!("rede:{}", Self::endereco_de(p)),
                        FALHAS_POR_ENDERECO,
                    ),
                ];
                if self.bloqueado(&chaves) {
                    return Err(falha(
                        429,
                        "muitas tentativas erradas; espere 15 minutos ou peça um link de senha nova",
                    ));
                }
                let conta = match b.conta_por_email(&email) {
                    Some((conta, Some(phc))) if contas::conferir_senha(&senha, &phc) => conta,
                    Some((_, Some(_))) => {
                        self.anotar_falha(&chaves);
                        return Err(falha(401, ERRO_DE_ENTRADA));
                    }
                    _ => {
                        contas::conferir_sem_conta(&senha);
                        self.anotar_falha(&chaves);
                        return Err(falha(401, ERRO_DE_ENTRADA));
                    }
                };
                self.estado().tentativas.remove(&chaves[0].0);
                self.abrir_sessao_de(&conta)
            }
            ("POST", "sair") => {
                if let Some((resumo, _, csrf)) = self.sessao_da_conta(p) {
                    let veio = p.cabecalho("x-gandr-csrf").unwrap_or_default();
                    if !iguais(veio.as_bytes(), csrf.as_bytes()) {
                        return Err(falha(403, "token anti-CSRF ausente ou errado"));
                    }
                    b.fechar_sessao(&resumo).map_err(|e| falha(500, e))?;
                }
                Ok(
                    Resposta::json(200, Json::objeto().com("ok", true).escrever())
                        .com("Set-Cookie", &self.cookie("", 0)),
                )
            }
            ("POST", "senha") => {
                let (resumo, conta) = self.exigir_sessao(p)?;
                let j = corpo(p)?;
                let atual = campo(&j, "atual");
                let nova = campo(&j, "nova");
                let phc = b.senha_da_conta(conta.id).unwrap_or_default();
                if !contas::conferir_senha(&atual, &phc) {
                    return Err(falha(400, "a senha atual não confere"));
                }
                contas::validar_senha(&nova, &conta.email).map_err(|e| falha(400, e))?;
                let phc = contas::cifrar_senha(&nova).map_err(|e| falha(500, e))?;
                b.trocar_senha(conta.id, &phc, Some(&resumo), agora)
                    .map_err(|e| falha(500, e))?;
                ok(Json::objeto().com("ok", true))
            }
            ("GET", "convite") => {
                let codigo = p.parametro("codigo").unwrap_or_default();
                let c = b.convite(&contas::resumo(&codigo), agora).ok_or_else(|| {
                    falha(
                        404,
                        "o convite expirou ou já foi usado; peça outro a quem convidou",
                    )
                })?;
                ok(c.json())
            }
            ("POST", "convite/aceitar") => {
                let j = corpo(p)?;
                if j.obter("aceito").and_then(Json::logico) != Some(true) {
                    return Err(falha(400, SEM_ACEITE));
                }
                let nome = contas::validar_nome(&campo(&j, "nome")).map_err(|e| falha(400, e))?;
                let email =
                    contas::normalizar_email(&campo(&j, "email")).map_err(|e| falha(400, e))?;
                let senha = campo(&j, "senha");
                contas::validar_senha(&senha, &email).map_err(|e| falha(400, e))?;
                let resumo = contas::resumo(&campo(&j, "codigo"));
                if b.convite(&resumo, agora).is_none() {
                    return Err(falha(
                        404,
                        "o convite expirou ou já foi usado; peça outro a quem convidou",
                    ));
                }
                let phc = contas::cifrar_senha(&senha).map_err(|e| falha(500, e))?;
                let id = b
                    .aceitar_convite(&resumo, &nome, &email, &phc, agora)
                    .map_err(|e| falha(409, e))?;
                b.aceitar_termos(id, self.versao_dos_termos(), agora)
                    .map_err(|e| falha(500, e))?;
                let conta = b.conta(id).ok_or_else(|| falha(500, "conta sumiu"))?;
                self.abrir_sessao_de(&conta)
            }
            ("GET", "convites") => {
                let (_, conta) = self.exigir_sessao(p)?;
                if !conta.professor() {
                    return Err(falha(403, "só professores convidam"));
                }
                ok(Json::objeto().com("convites", b.convites_abertos(conta.id, agora)))
            }
            ("POST", "convites") => {
                let (_, conta) = self.exigir_sessao(p)?;
                if !conta.professor() {
                    return Err(falha(403, "só professores convidam"));
                }
                let j = corpo(p)?;
                let papel = match campo(&j, "papel").as_str() {
                    "" | "professor" => "professor",
                    "aluno" => "aluno",
                    outro => return Err(falha(400, format!("papel desconhecido: {outro}"))),
                };
                let codigo = contas::segredo().map_err(|e| falha(500, e))?;
                let expira = agora + contas::VALIDADE_CONVITE;
                let para = match campo(&j, "email").trim() {
                    "" => None,
                    e => Some(contas::normalizar_email(e).map_err(|e| falha(400, e))?),
                };
                b.criar_convite(&contas::resumo(&codigo), papel, conta.id, agora, expira)
                    .map_err(|e| falha(500, e))?;
                let link = contas::link_da_tela(&self.interno.config.endereco, "convite", &codigo);
                let enviado = para.as_deref().is_some_and(|para| {
                    self.mandar_email(
                        para,
                        &format!("Convite de {}", conta.nome),
                        &format!(
                            "Olá.\n\n{} convidou você para criar uma conta de {papel} em {}. Para criar a conta, abra o link abaixo. Ele vale até {}:\n\n{link}",
                            conta.nome,
                            self.interno.config.nome,
                            self.data(expira)
                        ),
                        "convite",
                    )
                });
                ok(Json::objeto()
                    .com("papel", papel)
                    .com("expira", expira)
                    .com("link", link)
                    .com("enviado", enviado))
            }
            ("GET", "senha/link") => {
                let codigo = p.parametro("codigo").unwrap_or_default();
                let l = b
                    .link_de_senha(&contas::resumo(&codigo), agora)
                    .ok_or_else(|| falha(404, "o link expirou ou já foi usado; peça outro"))?;
                ok(Json::objeto()
                    .com("nome", l.conta.nome.as_str())
                    .com("email", l.conta.email.as_str())
                    .com("motivo", l.motivo.as_str())
                    .com("expira", l.expira))
            }
            ("POST", "senha/link") => {
                let j = corpo(p)?;
                let resumo = contas::resumo(&campo(&j, "codigo"));
                let l = b
                    .link_de_senha(&resumo, agora)
                    .ok_or_else(|| falha(404, "o link expirou ou já foi usado; peça outro"))?;
                let senha = campo(&j, "senha");
                contas::validar_senha(&senha, &l.conta.email).map_err(|e| falha(400, e))?;
                let phc = contas::cifrar_senha(&senha).map_err(|e| falha(500, e))?;
                let conta = b
                    .usar_link_de_senha(&resumo, &phc, agora)
                    .map_err(|e| falha(404, e))?;
                self.estado()
                    .tentativas
                    .remove(&format!("email:{}", conta.email));
                self.abrir_sessao_de(&conta)
            }
            ("GET", r) if r.starts_with("imagem/") => {
                let id: i64 = r["imagem/".len()..]
                    .parse()
                    .map_err(|_| falha(404, "imagem não encontrada"))?;
                let (tipo, dados, dono_tipo, dono, _) = b
                    .imagem(id)
                    .ok_or_else(|| falha(404, "imagem não encontrada"))?;
                // foto de conta só para quem pode ver; logo e capa de turma são públicas
                if dono_tipo == "conta" {
                    let (_, quem) = self.exigir_sessao(p)?;
                    let dono: i64 = dono.parse().unwrap_or(-1);
                    if !b.pode_ver_foto(quem.id, dono) {
                        return Err(falha(404, "imagem não encontrada"));
                    }
                }
                let cache = if dono_tipo == "conta" {
                    "private, max-age=31536000, immutable"
                } else {
                    "public, max-age=31536000, immutable"
                };
                Ok(Resposta::nova(200, &tipo, dados)
                    .com("Cache-Control", cache)
                    .com("X-Content-Type-Options", "nosniff")
                    .com("Content-Security-Policy", "default-src 'none'"))
            }
            ("POST", "eu/foto") => {
                let (_, conta) = self.exigir_sessao(p)?;
                let j = corpo(p)?;
                let dados =
                    crate::imagens::de_base64(&campo(&j, "dados")).map_err(|e| falha(400, e))?;
                let limpa = crate::imagens::limpar(&dados, crate::imagens::Uso::Foto)
                    .map_err(|e| falha(400, e))?;
                let e = b
                    .guardar_imagem(
                        &crate::imagens::Dono::Conta(conta.id),
                        crate::imagens::Uso::Foto,
                        &limpa,
                        agora,
                    )
                    .map_err(|e| falha(500, e))?;
                ok(Json::objeto().com("endereco", e))
            }
            ("POST", "eu/foto/apagar") => {
                let (_, conta) = self.exigir_sessao(p)?;
                b.apagar_imagem(
                    &crate::imagens::Dono::Conta(conta.id),
                    crate::imagens::Uso::Foto,
                )
                .map_err(|e| falha(500, e))?;
                ok(Json::objeto().com("ok", true))
            }
            ("POST", "eu/foto/colegas") => {
                let (_, conta) = self.exigir_sessao(p)?;
                let j = corpo(p)?;
                let ligada = j.obter("ligada").and_then(Json::logico).unwrap_or(false);
                b.definir_foto_colegas_conta(conta.id, ligada)
                    .map_err(|e| falha(500, e))?;
                ok(Json::objeto().com("ok", true))
            }
            ("GET", "notificacoes") => {
                let (_, conta) = self.exigir_sessao(p)?;
                let aba = p.parametro("aba").unwrap_or_else(|| "tudo".into());
                let turma = p.parametro("turma").filter(|t| !t.is_empty());
                let tipo = p.parametro("tipo").filter(|t| !t.is_empty());
                let so = p.parametro("nao_lidas").as_deref() == Some("1");
                ok(b.notificacoes(conta.id, &aba, turma.as_deref(), tipo.as_deref(), so, agora))
            }
            ("GET", "notificacoes/esperar") => {
                // espera até 25 segundos por uma novidade (a página fica de
                // ouvido aberto sem recarregar)
                let (_, conta) = self.exigir_sessao(p)?;
                let ultima: i64 = p
                    .parametro("ultima")
                    .and_then(|x| x.parse().ok())
                    .unwrap_or(-1);
                let segundos: u64 = p
                    .parametro("segundos")
                    .and_then(|x| x.parse().ok())
                    .unwrap_or(25)
                    .min(25);
                for _ in 0..segundos {
                    if b.ultima_notificacao(conta.id) != ultima {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_secs(1));
                }
                let (n, precisa) = b.contagem_de_notificacoes(conta.id, tempo::agora());
                ok(Json::objeto()
                    .com("ultima", b.ultima_notificacao(conta.id))
                    .com("nao_lidas", n)
                    .com("precisa", precisa))
            }
            ("POST", "notificacoes/ler") => {
                let (_, conta) = self.exigir_sessao(p)?;
                let j = corpo(p)?;
                let lida = j.obter("lida").and_then(Json::logico).unwrap_or(true);
                let n = b
                    .ler_notificacoes(conta.id, &ids(&j), lida, agora)
                    .map_err(|e| falha(500, e))?;
                ok(Json::objeto().com("mudaram", n as i64))
            }
            ("POST", "notificacoes/arquivar") => {
                let (_, conta) = self.exigir_sessao(p)?;
                let j = corpo(p)?;
                let arquivada = j.obter("arquivada").and_then(Json::logico).unwrap_or(true);
                let lidas = j.obter("lidas").and_then(Json::logico).unwrap_or(false);
                let feitas = b
                    .arquivar_notificacoes(conta.id, &ids(&j), arquivada, lidas, agora)
                    .map_err(|e| falha(500, e))?;
                ok(Json::objeto().com(
                    "ids",
                    Json::Lista(feitas.into_iter().map(Json::from).collect()),
                ))
            }
            ("GET", "preferencias") => {
                let (_, conta) = self.exigir_sessao(p)?;
                let turmas: Vec<Json> = b
                    .turmas_da_conta(conta.id)
                    .into_iter()
                    .map(|t| {
                        Json::objeto()
                            .com("id", t.obter("id").cloned().unwrap_or(Json::Nulo))
                            .com("titulo", t.obter("titulo").cloned().unwrap_or(Json::Nulo))
                    })
                    .collect();
                let papel = if conta.professor() {
                    "professor"
                } else {
                    "aluno"
                };
                ok(b.preferencias_json(conta.id, papel)
                    .com("turmas", Json::Lista(turmas))
                    .com("email_ligado", self.email_ligado()))
            }
            ("POST", "preferencias") => {
                let (_, conta) = self.exigir_sessao(p)?;
                let j = corpo(p)?;
                let turma = campo(&j, "turma");
                let canal = j.obter("canal").and_then(Json::texto);
                b.mudar_canal(conta.id, &campo(&j, "tipo"), &turma, canal)
                    .map_err(|e| falha(400, e))?;
                ok(Json::objeto().com("ok", true))
            }
            ("POST", "preferencias/geral") => {
                let (_, conta) = self.exigir_sessao(p)?;
                let g = b
                    .mudar_preferencias_gerais(conta.id, &corpo(p)?)
                    .map_err(|e| falha(400, e))?;
                ok(g.json())
            }
            ("POST", "preferencias/silenciar") => {
                let (_, conta) = self.exigir_sessao(p)?;
                let j = corpo(p)?;
                let turma = campo(&j, "turma");
                if b.papel_na_turma(&turma, conta.id).is_none() {
                    return Err(falha(404, "turma não encontrada"));
                }
                let silenciada = j.obter("silenciada").and_then(Json::logico).unwrap_or(true);
                ok(b.silenciar_turma(conta.id, &turma, silenciada)
                    .map_err(|e| falha(500, e))?
                    .json())
            }
            ("GET", "servidor/email") => {
                let (_, conta) = self.exigir_sessao(p)?;
                self.exigir_professor(&conta)?;
                ok(self.email_para_a_tela())
            }
            ("POST", "servidor/email") => {
                let (_, conta) = self.exigir_sessao(p)?;
                self.exigir_professor(&conta)?;
                let j = corpo(p)?;
                self.gravar_email_pela_tela(&conta, &j)
                    .map_err(|e| falha(400, e))?;
                self.anotar_acao(&conta, None, "servidor/email", &j);
                ok(self.email_para_a_tela())
            }
            ("POST", "servidor/email/apagar") => {
                let (_, conta) = self.exigir_sessao(p)?;
                self.exigir_professor(&conta)?;
                b.apagar_email_da_tela().map_err(|e| falha(500, e))?;
                let _ = std::fs::remove_file(self.arquivo_da_senha_smtp());
                self.anotar_acao(&conta, None, "servidor/email/apagar", &Json::objeto());
                ok(self.email_para_a_tela())
            }
            ("POST", "servidor/email/testar") => {
                let (_, conta) = self.exigir_sessao(p)?;
                self.exigir_professor(&conta)?;
                let (e, _) = self
                    .email_efetivo()
                    .ok_or_else(|| falha(409, "configure o e-mail antes de testar"))?;
                match crate::email::testar_conexao(&e) {
                    Ok(()) => ok(Json::objeto().com("ok", true).com("texto", "Conectou, a conexão segura funcionou e o servidor aceitou o usuário e a senha.")),
                    Err(e) => ok(Json::objeto().com("ok", false).com("texto", e)),
                }
            }
            ("POST", "servidor/email/teste") => {
                let (_, conta) = self.exigir_sessao(p)?;
                self.exigir_professor(&conta)?;
                let j = corpo(p)?;
                let para =
                    contas::normalizar_email(&campo(&j, "para")).map_err(|e| falha(400, e))?;
                let (e, _) = self
                    .email_efetivo()
                    .ok_or_else(|| falha(409, "configure o e-mail antes de testar"))?;
                let m = crate::email::Mensagem {
                    para: para.clone(),
                    assunto: format!("Teste de e-mail do Gandr de {}", self.interno.config.nome),
                    corpo: format!("Este é um teste mandado por {} na tela de e-mail do servidor. Se chegou, os avisos das turmas vão chegar também.", conta.nome),
                    tipo: "teste".into(),
                    ..Default::default()
                };
                let id = format!("gandr-teste-{agora}");
                let texto = crate::email::montar(&e.remetente, &m, agora, &id);
                match crate::email::enviar(&e, &para, &texto, &id) {
                    Ok(()) => ok(Json::objeto().com("ok", true).com("texto", format!("O servidor aceitou o e-mail para {para}. Confira a caixa de entrada e a de spam."))),
                    Err(x) => ok(Json::objeto().com("ok", false).com("texto", crate::email::traduzir_erro_smtp(&x))),
                }
            }
            _ => match rota.split('/').collect::<Vec<_>>().as_slice() {
                ["mensagens", n] if p.metodo == "GET" => {
                    let (_, conta) = self.exigir_sessao(p)?;
                    let msg = self.mensagem_visivel(b, n, conta.id)?;
                    let professor =
                        b.papel_na_turma(&msg.turma, conta.id).as_deref() == Some("professor");
                    let aluno = if professor {
                        p.parametro("aluno")
                            .and_then(|x| x.parse().ok())
                            .unwrap_or(0)
                    } else {
                        conta.id
                    };
                    if !professor {
                        b.ler_mensagem(msg.id, conta.id, agora);
                    }
                    ok(msg
                        .json()
                        .com("fio", b.fio(msg.id, aluno))
                        .com("aluno", aluno))
                }
                ["mensagens", n, "responder"] if p.metodo == "POST" => {
                    let (_, conta) = self.exigir_sessao(p)?;
                    let msg = self.mensagem_visivel(b, n, conta.id)?;
                    let j = corpo(p)?;
                    self.responder_mensagem(b, &msg, &conta, &j, agora)
                        .map(|r| Resposta::json(200, r.escrever()))
                }
                _ => self.rota_de_turma(p, rota),
            },
        }
    }

    fn exigir_professor(&self, conta: &Conta) -> Result<(), Falha> {
        if conta.professor() {
            Ok(())
        } else {
            Err(falha(403, "só professores configuram o e-mail do servidor"))
        }
    }

    fn mensagem_visivel(
        &self,
        b: &Banco,
        n: &str,
        conta: i64,
    ) -> Result<crate::mensagens::Guardada, Falha> {
        n.parse::<i64>()
            .ok()
            .and_then(|id| b.mensagem(id))
            .filter(|m| m.estado == "enviada" || m.autor == conta)
            .filter(|m| b.pode_ver_mensagem(m, conta))
            .ok_or_else(|| falha(404, "mensagem não encontrada"))
    }

    /// Uma resposta no fio: o aluno responde no próprio fio; o professor
    /// responde no fio do aluno que escolher. Avisa o outro lado.
    fn responder_mensagem(
        &self,
        b: &Banco,
        msg: &crate::mensagens::Guardada,
        conta: &Conta,
        j: &Json,
        agora: i64,
    ) -> Result<Json, Falha> {
        let professor = b.papel_na_turma(&msg.turma, conta.id).as_deref() == Some("professor");
        if msg.tipo == "aviso" && !professor {
            return Err(falha(
                403,
                "o aviso da turma não recebe resposta; mande uma mensagem ao professor",
            ));
        }
        let aluno = if professor {
            j.obter("aluno")
                .and_then(Json::inteiro)
                .filter(|a| b.papel_na_turma(&msg.turma, *a).as_deref() == Some("aluno"))
                .ok_or_else(|| falha(400, "escolha o aluno da conversa"))?
        } else {
            conta.id
        };
        let texto = campo(j, "texto");
        b.responder(msg.id, aluno, conta.id, &texto, agora)
            .map_err(|e| falha(400, e))?;
        let titulo_turma = b
            .turma_gandr(&msg.turma)
            .map(|t| t.titulo)
            .unwrap_or_default();
        let resumo: String = texto.trim().chars().take(200).collect();
        if professor {
            self.notificar(crate::avisos::Nova {
                conta: aluno,
                tipo: "mensagem",
                turma: Some(msg.turma.clone()),
                titulo: format!("{} respondeu: {}", conta.nome, msg.assunto),
                texto: resumo,
                link: format!(
                    "/editor/turmas.html#abrir={}&mensagem={}",
                    msg.turma, msg.id
                ),
                autor: Some(conta.nome.clone()),
                ..Default::default()
            });
        } else {
            self.notificar_professores(b, &msg.turma, None, |p| crate::avisos::Nova {
                conta: p,
                tipo: "mensagem_aluno",
                turma: Some(msg.turma.clone()),
                titulo: format!("{} respondeu em {titulo_turma}", conta.nome),
                titulo_varios: Some(format!("{{n}} respostas em \"{}\"", msg.assunto)),
                texto: resumo.clone(),
                link: format!(
                    "/editor/painel.html?turma={}#parte=mensagens&mensagem={}&aluno={}",
                    msg.turma, msg.id, conta.id
                ),
                grupo: Some(format!("resposta:{}:{}", msg.id, conta.id)),
                autor: Some(conta.nome.clone()),
            });
        }
        Ok(Json::objeto().com("fio", b.fio(msg.id, aluno)))
    }

    /// O e-mail do servidor para a tela, sem a senha.
    fn email_para_a_tela(&self) -> Json {
        let b = self.interno.banco.as_ref();
        let toml = self.interno.config.email.as_ref();
        let tela = b.and_then(|b| b.email_da_tela());
        let o = |v: Option<String>| v.map(Json::from).unwrap_or(Json::Nulo);
        let mut j = Json::objeto()
            .com(
                "origem",
                if toml.is_some() {
                    "toml"
                } else if tela.is_some() {
                    "tela"
                } else {
                    "nenhum"
                },
            )
            .com("ligado", self.email_efetivo().is_some())
            .com(
                "pasta_de_teste",
                self.interno
                    .config
                    .dados
                    .join("emails-de-teste")
                    .display()
                    .to_string(),
            )
            .com(
                "situacao",
                b.map(|b| b.situacao_dos_emails()).unwrap_or(Json::Nulo),
            );
        if let Some(e) = toml {
            let (modo, servidor, porta, seguranca) = match &e.modo {
                crate::config::ModoEmail::Smtp {
                    servidor,
                    porta,
                    seguranca,
                    ..
                } => (
                    "smtp",
                    Some(servidor.clone()),
                    Some(*porta as i64),
                    Some(seguranca.clone()),
                ),
                crate::config::ModoEmail::Arquivo(_) => ("arquivo", None, None, None),
            };
            j.inserir("modo", modo);
            j.inserir("servidor", o(servidor));
            j.inserir("porta", porta.map(Json::from).unwrap_or(Json::Nulo));
            j.inserir("seguranca", o(seguranca));
            j.inserir("remetente", e.remetente.as_str());
        } else if let Some(t) = tela {
            j.inserir("modo", t.modo.as_str());
            j.inserir("servidor", o(t.servidor));
            j.inserir("porta", t.porta.map(Json::from).unwrap_or(Json::Nulo));
            j.inserir("seguranca", o(t.seguranca));
            j.inserir("usuario", o(t.usuario));
            j.inserir("remetente", t.remetente.as_str());
            j.inserir("responder_para", o(t.responder_para));
            j.inserir("ritmo", t.ritmo);
            j.inserir(
                "senha_gravada",
                t.senha_quando.map(Json::from).unwrap_or(Json::Nulo),
            );
            j.inserir("atualizado", t.atualizado);
            j.inserir("por", t.por.as_str());
        }
        j
    }

    /// Grava o e-mail que veio da tela. A senha, quando vem, vai para o
    /// arquivo dos segredos e não volta.
    fn gravar_email_pela_tela(&self, conta: &Conta, j: &Json) -> Result<(), String> {
        if self.interno.config.email.is_some() {
            return Err("o e-mail deste servidor está no turmas.toml; mude por lá".into());
        }
        let b = self.interno.banco.as_ref().ok_or("sem banco")?;
        let antes = b.email_da_tela();
        let modo = match campo(j, "modo").as_str() {
            "arquivo" => "arquivo",
            _ => "smtp",
        };
        let remetente = campo(j, "remetente").trim().to_string();
        let endereco = crate::email::endereco(&remetente).to_string();
        contas::normalizar_email(&endereco).map_err(|_| {
            "o remetente precisa de um e-mail, como Turmas <turmas@faculdade.br>".to_string()
        })?;
        let servidor = campo(j, "servidor").trim().to_lowercase();
        if modo == "smtp"
            && (servidor.is_empty()
                || !servidor
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-'))
        {
            return Err("o servidor é só o nome da máquina, como smtp.gmail.com".into());
        }
        let seguranca = match campo(j, "seguranca").as_str() {
            "tls" => "tls",
            "nenhuma" => "nenhuma",
            _ => "starttls",
        };
        let porta = j
            .obter("porta")
            .and_then(Json::inteiro)
            .filter(|p| (1..=65535).contains(p))
            .unwrap_or(if seguranca == "tls" { 465 } else { 587 });
        let ritmo = j
            .obter("ritmo")
            .and_then(Json::inteiro)
            .filter(|r| (1..=600).contains(r))
            .unwrap_or(super::mensageria::RITMO_PADRAO);
        let responder =
            Some(campo(j, "responder_para").trim().to_string()).filter(|s| !s.is_empty());
        if let Some(r) = &responder {
            contas::normalizar_email(r)
                .map_err(|_| "o endereço de resposta não parece um e-mail".to_string())?;
        }
        let mut senha_quando = antes.as_ref().and_then(|a| a.senha_quando);
        if let Some(senha) = j
            .obter("senha")
            .and_then(Json::texto)
            .filter(|s| !s.is_empty())
        {
            self.gravar_senha_smtp(senha)?;
            senha_quando = Some(tempo::agora());
        }
        let usuario = Some(campo(j, "usuario").trim().to_string()).filter(|s| !s.is_empty());
        b.gravar_email_da_tela(&crate::mensagens::EmailDaTela {
            modo: modo.into(),
            servidor: Some(servidor).filter(|s| !s.is_empty()),
            porta: Some(porta),
            seguranca: Some(seguranca.into()),
            usuario,
            remetente,
            responder_para: responder,
            ritmo,
            senha_quando,
            atualizado: tempo::agora(),
            por: conta.nome.clone(),
        })
    }

    /// A senha do SMTP num arquivo 0600, numa pasta 0700, trocada de uma vez
    /// (grava ao lado e renomeia).
    fn gravar_senha_smtp(&self, senha: &str) -> Result<(), String> {
        if senha.len() > 512 || senha.contains(['\r', '\n']) {
            return Err("a senha tem um formato que o servidor não aceita".into());
        }
        let pasta = self.pasta_de_segredos();
        std::fs::create_dir_all(&pasta)
            .map_err(|e| format!("não consegui criar a pasta dos segredos: {e}"))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&pasta, std::fs::Permissions::from_mode(0o700));
        }
        let final_ = self.arquivo_da_senha_smtp();
        let temporario = pasta.join(format!(".smtp-{}", tempo::agora()));
        let mut o = std::fs::OpenOptions::new();
        o.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            o.mode(0o600);
        }
        {
            use std::io::Write;
            let mut f = o
                .open(&temporario)
                .map_err(|e| format!("não consegui gravar a senha: {e}"))?;
            f.write_all(senha.as_bytes())
                .map_err(|e| format!("não consegui gravar a senha: {e}"))?;
        }
        std::fs::rename(&temporario, &final_)
            .map_err(|e| format!("não consegui gravar a senha: {e}"))
    }
}

/// Os números de `ids` no JSON.
fn ids(j: &Json) -> Vec<i64> {
    j.obter("ids")
        .and_then(Json::lista)
        .unwrap_or(&[])
        .iter()
        .filter_map(Json::inteiro)
        .collect()
}

/// Compara sem parar no primeiro byte diferente.
fn iguais(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn origem_sem_caminho() {
        assert_eq!(
            origem("https://turmas.exemplo.br/gandr"),
            "https://turmas.exemplo.br"
        );
        assert_eq!(origem("http://127.0.0.1:8080"), "http://127.0.0.1:8080");
    }

    #[test]
    fn iguais_compara_tudo() {
        assert!(iguais(b"abc", b"abc"));
        assert!(!iguais(b"abc", b"abd"));
        assert!(!iguais(b"abc", b"ab"));
    }
}
