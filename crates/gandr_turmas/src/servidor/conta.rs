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
            _ => self.rota_de_turma(p, rota),
        }
    }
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
