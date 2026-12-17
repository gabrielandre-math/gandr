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
//! - `GET turmas`: as turmas da conta.
//!
//! Errar a senha 5 vezes com o mesmo e-mail, ou 30 vezes do mesmo endereço de
//! rede, bloqueia novas tentativas por 15 minutos (429).

use super::*;
use crate::contas::{self, Conta};

/// A janela das tentativas de entrar que falharam, em segundos.
pub(super) const JANELA_DE_TENTATIVAS: i64 = 15 * 60;
const FALHAS_POR_EMAIL: usize = 5;
const FALHAS_POR_ENDERECO: usize = 30;

const ERRO_DE_ENTRADA: &str = "E-mail ou senha incorretos.";

fn falha(status: u16, m: impl Into<String>) -> Falha {
    Falha {
        status,
        codigo: "E2201",
        mensagem: m.into(),
    }
}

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
    fn sessao_da_conta(&self, p: &Pedido) -> Option<(String, Conta, String)> {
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

    fn banco_das_contas(&self) -> Result<&Banco, Falha> {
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
        if p.cabecalho("sec-fetch-site") == Some("cross-site") {
            return Err(falha(403, "pedido de outro site recusado"));
        }
        if let Some(o) = p.cabecalho("origin") {
            if o.to_ascii_lowercase() != origem(&self.interno.config.endereco) {
                return Err(falha(403, "pedido de outra origem recusado"));
            }
        }
        Ok(())
    }

    /// A conta da sessão, para rotas que pedem login; num `POST`, também o
    /// token anti-CSRF.
    fn exigir_sessao(&self, p: &Pedido) -> Result<(String, Conta), Falha> {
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
                ok(Json::objeto()
                    .com("conta", conta.json())
                    .com("csrf", csrf.as_str()))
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
                ok(Json::objeto()
                    .com("papel", c.papel.as_str())
                    .com("convidado_por", c.convidado_por.as_str())
                    .com("expira", c.expira))
            }
            ("POST", "convite/aceitar") => {
                let j = corpo(p)?;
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
                b.criar_convite(&contas::resumo(&codigo), papel, conta.id, agora, expira)
                    .map_err(|e| falha(500, e))?;
                ok(Json::objeto()
                    .com("papel", papel)
                    .com("expira", expira)
                    .com(
                        "link",
                        contas::link_da_tela(&self.interno.config.endereco, "convite", &codigo),
                    ))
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
            ("GET", "turmas") => {
                self.exigir_sessao(p)?;
                ok(Json::objeto().com("turmas", Vec::<Json>::new()))
            }
            _ => Err(falha(404, "rota desconhecida")),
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
