//! O e-mail das turmas: convites, links de senha nova e avisos de prazo.
//!
//! Cada mensagem entra numa fila no banco (tabela `email`) e uma linha de
//! execução do servidor manda as que estão na vez. Quem manda é o `curl` da
//! máquina, por SMTP: a senha nunca vai na linha de comando, e sim num
//! arquivo de configuração temporário que só o dono lê, apagado em seguida.
//! No modo `arquivo`, cada mensagem vira um `.eml` numa pasta (testes e
//! servidores sem SMTP).
//!
//! Quem não recebeu continua na fila: a mesma mensagem é tentada de novo
//! depois de 1, 5, 15, 60 e 240 minutos; depois disso, fica como falha.

use crate::banco::{erro, Banco};
use crate::config::{EmailConfig, ModoEmail};
use crate::json::Json;
use crate::tempo;
use rusqlite::params;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

/// Minutos de espera antes de cada nova tentativa.
const ESPERAS: [i64; 5] = [1, 5, 15, 60, 240];

/// Uma mensagem para mandar.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Mensagem {
    pub para: String,
    pub assunto: String,
    /// O texto puro (sempre vai, como alternativa ao HTML).
    pub corpo: String,
    /// `convite`, `senha`, `prazo`, `turma`, `mensagem`, `aviso`...: para o
    /// painel de saúde e para apagar as de uma conta excluída.
    pub tipo: String,
    /// A versão em HTML, quando há.
    pub html: Option<String>,
    /// `Reply-To`, quando o professor pediu que as respostas vão para ele.
    pub responder_para: Option<String>,
    /// O endereço do descadastro de um clique (`List-Unsubscribe`), nos e-mails
    /// que não são essenciais.
    pub descadastro: Option<String>,
    /// O nome que aparece no remetente no lugar do nome do servidor
    /// ("Gabriel André, Algoritmos I").
    pub nome_remetente: Option<String>,
}

/// O que acompanha uma mensagem na fila.
#[derive(Debug, Clone, Copy, Default)]
pub struct NaFilaCom {
    /// Quando pode sair (a regra dos 10 minutos e o horário de descanso).
    pub sai: i64,
    /// A notificação da plataforma: lida antes de sair, o e-mail não vai.
    pub notificacao: Option<i64>,
    /// A mensagem do professor que gerou este e-mail.
    pub mensagem: Option<i64>,
    /// A conta de quem recebe.
    pub conta: Option<i64>,
}

/// Base64 padrão (RFC 4648), com `=` no fim.
pub fn base64(dados: &[u8]) -> String {
    const LETRAS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(dados.len().div_ceil(3) * 4);
    for bloco in dados.chunks(3) {
        let b = [
            bloco[0],
            bloco.get(1).copied().unwrap_or(0),
            bloco.get(2).copied().unwrap_or(0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for i in 0..4 {
            if i <= bloco.len() {
                s.push(LETRAS[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                s.push('=');
            }
        }
    }
    s
}

/// Um cabeçalho com acentos vira `=?UTF-8?B?...?=` (RFC 2047); só ASCII
/// fica como está.
pub fn cabecalho(texto: &str) -> String {
    let limpo: String = texto.chars().filter(|c| !c.is_control()).collect();
    if limpo.is_ascii() {
        limpo
    } else {
        format!("=?UTF-8?B?{}?=", base64(limpo.as_bytes()))
    }
}

/// O endereço de `Nome <a@b.br>` (ou o texto todo, se não tiver `<`).
pub fn endereco(remetente: &str) -> &str {
    match (remetente.rfind('<'), remetente.rfind('>')) {
        (Some(a), Some(b)) if a < b => remetente[a + 1..b].trim(),
        _ => remetente.trim(),
    }
}

/// `Turmas do Gandr <t@x.br>` com o nome em RFC 2047 se tiver acento.
fn remetente_codificado(remetente: &str) -> String {
    match remetente.rfind('<') {
        Some(i) if i > 0 => {
            let nome = remetente[..i].trim().trim_matches('"');
            format!("{} <{}>", cabecalho(nome), endereco(remetente))
        }
        _ => endereco(remetente).to_string(),
    }
}

/// O texto em Base64, quebrado em linhas de 76.
fn em_linhas_base64(texto: &str) -> Vec<String> {
    let b = base64(texto.replace("\r\n", "\n").replace('\n', "\r\n").as_bytes());
    (0..b.len())
        .step_by(76)
        .map(|i| b[i..(i + 76).min(b.len())].to_string())
        .collect()
}

/// A mensagem inteira no formato de e-mail (RFC 5322), com o corpo em UTF-8
/// e Base64. Com HTML, vai `multipart/alternative` com o texto puro antes.
pub fn montar(remetente: &str, m: &Mensagem, quando: i64, id: &str) -> String {
    let dominio = endereco(remetente)
        .rsplit('@')
        .next()
        .unwrap_or("gandr.local")
        .to_string();
    let de = match &m.nome_remetente {
        Some(n) if !n.trim().is_empty() => {
            format!("{} <{}>", cabecalho(n.trim()), endereco(remetente))
        }
        _ => remetente_codificado(remetente),
    };
    let mut linhas: Vec<String> = vec![
        format!("From: {de}"),
        format!("To: {}", m.para),
        format!("Subject: {}", cabecalho(&m.assunto)),
        format!("Date: {}", tempo::rfc2822(quando)),
        format!("Message-ID: <{id}@{dominio}>"),
        "MIME-Version: 1.0".into(),
        "Auto-Submitted: auto-generated".into(),
    ];
    if let Some(r) = &m.responder_para {
        let r: String = r.chars().filter(|c| !c.is_control()).collect();
        linhas.push(format!("Reply-To: {r}"));
    }
    if let Some(u) = &m.descadastro {
        let u: String = u.chars().filter(|c| !c.is_control() && *c != '>').collect();
        linhas.push(format!("List-Unsubscribe: <{u}>"));
        linhas.push("List-Unsubscribe-Post: List-Unsubscribe=One-Click".into());
    }
    match &m.html {
        None => {
            linhas.push("Content-Type: text/plain; charset=utf-8".into());
            linhas.push("Content-Transfer-Encoding: base64".into());
            linhas.push(String::new());
            linhas.extend(em_linhas_base64(&m.corpo));
        }
        Some(html) => {
            let fronteira = format!("=_gandr_{id}");
            linhas.push(format!(
                "Content-Type: multipart/alternative; boundary=\"{fronteira}\""
            ));
            linhas.push(String::new());
            for (tipo, conteudo) in [
                ("text/plain", m.corpo.as_str()),
                ("text/html", html.as_str()),
            ] {
                linhas.push(format!("--{fronteira}"));
                linhas.push(format!("Content-Type: {tipo}; charset=utf-8"));
                linhas.push("Content-Transfer-Encoding: base64".into());
                linhas.push(String::new());
                linhas.extend(em_linhas_base64(conteudo));
            }
            linhas.push(format!("--{fronteira}--"));
        }
    }
    linhas.join("\r\n") + "\r\n"
}

/// Uma linha da configuração do curl, com aspas e barras escapadas.
fn opcao(nome: &str, valor: &str) -> String {
    let v = valor
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace(['\r', '\n'], "");
    format!("{nome} = \"{v}\"\n")
}

/// A configuração do curl para mandar uma mensagem (sem a mensagem).
pub fn configuracao_do_curl(c: &EmailConfig, para: &str, senha: Option<&str>) -> String {
    let ModoEmail::Smtp {
        servidor,
        porta,
        seguranca,
        usuario,
        ..
    } = &c.modo
    else {
        return String::new();
    };
    let usuario = usuario.as_ref().filter(|u| !u.is_empty());
    let esquema = if seguranca == "tls" { "smtps" } else { "smtp" };
    let mut s = opcao("url", &format!("{esquema}://{servidor}:{porta}"));
    s += &opcao("mail-from", endereco(&c.remetente));
    s += &opcao("mail-rcpt", para);
    if seguranca == "starttls" {
        s += "ssl-reqd\n";
    }
    if let Some(u) = usuario {
        s += &opcao("user", &format!("{u}:{}", senha.unwrap_or("")));
    }
    s += "upload-file = \"-\"\nsilent\nshow-error\nconnect-timeout = 20\nmax-time = 60\n";
    s
}

/// Manda uma mensagem já montada pelo modo do turmas.toml.
pub fn enviar(c: &EmailConfig, para: &str, texto: &str, id: &str) -> Result<(), String> {
    match &c.modo {
        ModoEmail::Arquivo(pasta) => {
            std::fs::create_dir_all(pasta)
                .map_err(|e| format!("não consegui criar {}: {e}", pasta.display()))?;
            let arquivo = pasta.join(format!("{id}.eml"));
            std::fs::write(&arquivo, texto)
                .map_err(|e| format!("não consegui gravar {}: {e}", arquivo.display()))
        }
        ModoEmail::Smtp { .. } => {
            let senha = senha_do_smtp(c)?;
            let conf = configuracao_do_curl(c, para, senha.as_deref());
            let arquivo = std::env::temp_dir().join(format!("gandr-smtp-{id}.conf"));
            gravar_privado(&arquivo, &conf)?;
            let r = rodar_curl(&arquivo, Some(texto));
            let _ = std::fs::remove_file(&arquivo);
            r
        }
    }
}

/// A senha do SMTP: da variável de ambiente do turmas.toml ou do arquivo
/// que a tela grava (fora do banco e da cópia de segurança). Nunca vai para
/// o registro nem para a tela.
pub fn senha_do_smtp(c: &EmailConfig) -> Result<Option<String>, String> {
    let ModoEmail::Smtp {
        senha_ambiente,
        senha_arquivo,
        ..
    } = &c.modo
    else {
        return Ok(None);
    };
    if let Some(v) = senha_ambiente {
        return std::env::var(v)
            .map(Some)
            .map_err(|_| format!("a variável de ambiente {v} (senha do SMTP) não está definida"));
    }
    if let Some(a) = senha_arquivo {
        return match std::fs::read_to_string(a) {
            Ok(s) => Ok(Some(s.trim_end_matches(['\r', '\n']).to_string())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(_) => Err("não consegui ler o arquivo da senha do SMTP".into()),
        };
    }
    Ok(None)
}

/// Conecta, negocia a conexão segura e entra com usuário e senha, sem mandar
/// nada (o comando NOOP). O erro vem em português claro.
pub fn testar_conexao(c: &EmailConfig) -> Result<(), String> {
    match &c.modo {
        ModoEmail::Arquivo(pasta) => std::fs::create_dir_all(pasta)
            .map_err(|e| format!("Não consegui criar a pasta {}: {e}", pasta.display())),
        ModoEmail::Smtp { .. } => {
            let senha = senha_do_smtp(c).map_err(|e| traduzir_erro_smtp(&e))?;
            let mut conf = configuracao_do_curl(c, "", senha.as_deref());
            conf = conf
                .lines()
                .filter(|l| !l.starts_with("mail-rcpt") && !l.starts_with("upload-file"))
                .collect::<Vec<_>>()
                .join("\n")
                + "\nrequest = \"NOOP\"\n";
            let id = format!("teste-{}", std::process::id());
            let arquivo =
                std::env::temp_dir().join(format!("gandr-smtp-{id}-{}.conf", tempo::agora()));
            gravar_privado(&arquivo, &conf)?;
            let r = rodar_curl(&arquivo, None);
            let _ = std::fs::remove_file(&arquivo);
            r.map_err(|e| traduzir_erro_smtp(&e))
        }
    }
}

/// O erro do curl ou do servidor de e-mail em português claro, com o que
/// fazer. O texto original fica no fim, entre parênteses, para quem quiser.
pub fn traduzir_erro_smtp(erro: &str) -> String {
    let e = erro.to_lowercase();
    let claro = if e.contains("could not resolve") || e.contains("resolve host") {
        "Não encontrei esse servidor. Confira o endereço do servidor de e-mail."
    } else if e.contains("connection refused")
        || e.contains("failed to connect")
        || e.contains("couldn't connect")
    {
        "Não foi possível conectar ao servidor. Confira o endereço e a porta."
    } else if e.contains("timed out") || e.contains("timeout") {
        "O servidor não respondeu a tempo. Confira a porta e se a rede da faculdade libera a saída."
    } else if e.contains("smtpclientauthentication")
        || e.contains("smtp auth") && e.contains("disabled")
    {
        "O Microsoft 365 está com o envio por senha desligado nesta caixa. Peça à TI para ligar o \"Authenticated SMTP\"."
    } else if e.contains("application-specific password") || e.contains("534") {
        "O Gmail pede uma senha de app. Crie uma em Conta Google, Segurança, Senhas de app, e use no lugar da senha."
    } else if e.contains("login denied")
        || e.contains("535")
        || e.contains("authentication")
        || e.contains("auth") && e.contains("fail")
    {
        "Usuário ou senha recusados. No Gmail use uma senha de app; no Microsoft 365, confira se o envio por senha está ligado."
    } else if e.contains("ssl")
        || e.contains("tls")
        || e.contains("certificate")
        || e.contains("handshake")
    {
        "A conexão segura falhou. Na porta 587 use STARTTLS; na 465, TLS."
    } else if e.contains("550")
        || e.contains("553")
        || e.contains("sender")
        || e.contains("not owned")
        || e.contains("send as")
    {
        "O servidor recusou o remetente. Esta conta não pode enviar como esse endereço."
    } else if e.contains("552") || e.contains("mailbox full") || e.contains("quota") {
        "A caixa de quem recebe está cheia."
    } else if e.contains("421")
        || e.contains("451")
        || e.contains("try again")
        || e.contains("rate")
    {
        "O servidor pediu para esperar. O Gandr tenta de novo sozinho."
    } else if e.contains("variável de ambiente") || e.contains("arquivo da senha") {
        "A senha do servidor de e-mail não está disponível. Grave a senha de novo na tela de e-mail."
    } else if e.contains("curl") && e.contains("instalado") {
        "O programa curl não está instalado no computador do servidor."
    } else {
        "O servidor de e-mail recusou o envio."
    };
    let original: String = erro.chars().take(160).collect();
    format!("{claro} ({original})")
}

/// Grava um arquivo que só o dono lê (0600 no Unix).
fn gravar_privado(arquivo: &Path, texto: &str) -> Result<(), String> {
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600);
    }
    let mut f = o
        .open(arquivo)
        .map_err(|e| format!("não consegui criar {}: {e}", arquivo.display()))?;
    f.write_all(texto.as_bytes()).map_err(|e| e.to_string())
}

fn rodar_curl(configuracao: &Path, mensagem: Option<&str>) -> Result<(), String> {
    let mut filho = Command::new("curl")
        .arg("-K")
        .arg(configuracao)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("não consegui rodar o curl (ele está instalado?): {e}"))?;
    if let Some(mut entrada) = filho.stdin.take() {
        if let Some(m) = mensagem {
            entrada
                .write_all(m.as_bytes())
                .map_err(|e| format!("o curl fechou a entrada: {e}"))?;
        }
    }
    let saida = filho.wait_with_output().map_err(|e| e.to_string())?;
    if saida.status.success() {
        Ok(())
    } else {
        let erro = String::from_utf8_lossy(&saida.stderr).trim().to_string();
        Err(if erro.is_empty() {
            format!("o curl terminou com {}", saida.status)
        } else {
            erro.chars().take(300).collect()
        })
    }
}

/// Uma mensagem da fila, pronta para mandar.
#[derive(Debug, Clone)]
pub struct NaFila {
    pub id: i64,
    pub mensagem: Mensagem,
    pub criado: i64,
    pub tentativas: i64,
}

impl Banco {
    /// Põe uma mensagem na fila. Endereços de domínio `.invalid` (como as
    /// contas da demonstração) não entram: devolve 0.
    pub fn enfileirar_email(&self, m: &Mensagem, agora: i64) -> Result<i64, String> {
        self.enfileirar_email_com(
            m,
            agora,
            NaFilaCom {
                sai: agora,
                ..Default::default()
            },
        )
    }

    /// Põe na fila com hora de sair, a notificação, a mensagem e a conta.
    pub fn enfileirar_email_com(
        &self,
        m: &Mensagem,
        agora: i64,
        f: NaFilaCom,
    ) -> Result<i64, String> {
        if m.para.trim().to_lowercase().ends_with(".invalid") {
            return Ok(0);
        }
        let c = self.c();
        c.execute(
            "INSERT INTO email (para, assunto, corpo, tipo, criado, tentativas, proxima, html,
                                responder_para, descadastro, nome_remetente, notificacao, mensagem, conta)
             VALUES (?1, ?2, ?3, ?4, ?5, 0, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![
                m.para,
                m.assunto,
                m.corpo,
                m.tipo,
                agora,
                f.sai.max(agora),
                m.html,
                m.responder_para,
                m.descadastro,
                m.nome_remetente,
                f.notificacao,
                f.mensagem,
                f.conta
            ],
        )
        .map_err(erro)?;
        Ok(c.last_insert_rowid())
    }

    /// As mensagens na vez (no máximo `limite`). As que esperavam a leitura
    /// na plataforma e já foram lidas saem da fila sem mandar.
    pub fn emails_na_vez(&self, agora: i64, limite: i64) -> Result<Vec<NaFila>, String> {
        let c = self.c();
        let _ = c.execute(
            "UPDATE email SET pulado = ?1, proxima = NULL
             WHERE enviado IS NULL AND proxima IS NOT NULL AND proxima <= ?1 AND notificacao IS NOT NULL
               AND EXISTS (SELECT 1 FROM notificacao n WHERE n.id = email.notificacao AND n.lida IS NOT NULL)",
            [agora],
        );
        let mut q = c
            .prepare(
                "SELECT id, para, assunto, corpo, tipo, criado, tentativas, html, responder_para,
                        descadastro, nome_remetente FROM email
                 WHERE enviado IS NULL AND proxima IS NOT NULL AND proxima <= ?1
                 ORDER BY proxima, id LIMIT ?2",
            )
            .map_err(erro)?;
        let linhas = q
            .query_map(params![agora, limite], |r| {
                Ok(NaFila {
                    id: r.get(0)?,
                    mensagem: Mensagem {
                        para: r.get(1)?,
                        assunto: r.get(2)?,
                        corpo: r.get(3)?,
                        tipo: r.get(4)?,
                        html: r.get(7)?,
                        responder_para: r.get(8)?,
                        descadastro: r.get(9)?,
                        nome_remetente: r.get(10)?,
                    },
                    criado: r.get(5)?,
                    tentativas: r.get(6)?,
                })
            })
            .map_err(erro)?;
        linhas.collect::<Result<_, _>>().map_err(erro)
    }

    pub fn email_enviado(&self, id: i64, agora: i64) -> Result<(), String> {
        self.c()
            .execute(
                "UPDATE email SET enviado = ?2, tentativas = tentativas + 1, erro = NULL, proxima = NULL WHERE id = ?1",
                params![id, agora],
            )
            .map(|_| ())
            .map_err(erro)
    }

    /// Anota a falha e marca a próxima tentativa (ou desiste).
    pub fn email_falhou(
        &self,
        id: i64,
        tentativas: i64,
        motivo: &str,
        agora: i64,
    ) -> Result<(), String> {
        let proxima = ESPERAS
            .get(tentativas as usize)
            .map(|minutos| agora + minutos * 60);
        self.c()
            .execute(
                "UPDATE email SET tentativas = tentativas + 1, erro = ?2, proxima = ?3 WHERE id = ?1",
                params![id, motivo, proxima],
            )
            .map(|_| ())
            .map_err(erro)
    }

    /// Quantas estão na fila, quantas desistiram e o último erro.
    pub fn situacao_dos_emails(&self) -> Json {
        let c = self.c();
        let conta = |sql: &str| -> i64 { c.query_row(sql, [], |r| r.get(0)).unwrap_or(0) };
        let pendentes =
            conta("SELECT COUNT(*) FROM email WHERE enviado IS NULL AND proxima IS NOT NULL");
        let falhas = conta(
            "SELECT COUNT(*) FROM email WHERE enviado IS NULL AND proxima IS NULL AND pulado IS NULL",
        );
        let enviados = conta("SELECT COUNT(*) FROM email WHERE enviado IS NOT NULL");
        let ultimo: Option<String> = c
            .query_row(
                "SELECT erro FROM email WHERE erro IS NOT NULL AND enviado IS NULL ORDER BY id DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .ok();
        Json::objeto()
            .com("pendentes", pendentes)
            .com("falhas", falhas)
            .com("enviados", enviados)
            .com("ultimo_erro", ultimo.map(Json::from).unwrap_or(Json::Nulo))
    }

    /// Apaga as mensagens ainda não mandadas para um endereço.
    pub fn apagar_emails_de(&self, para: &str) -> Result<(), String> {
        self.c()
            .execute(
                "DELETE FROM email WHERE para = ?1 AND enviado IS NULL",
                [para],
            )
            .map(|_| ())
            .map_err(erro)
    }

    /// Apaga as mensagens já mandadas há mais de 90 dias (o texto tem links
    /// que já não valem, mas também nomes e endereços).
    pub fn limpar_emails(&self, agora: i64) {
        let _ = self.c().execute(
            "DELETE FROM email WHERE (enviado IS NOT NULL AND enviado < ?1) OR (proxima IS NULL AND criado < ?1)",
            [agora - 90 * 86_400],
        );
    }
}

/// Manda as mensagens na vez (no máximo `limite`, o ritmo do servidor).
/// Devolve quantas foram e quantas falharam.
pub fn enviar_da_fila(b: &Banco, c: &EmailConfig, agora: i64, limite: i64) -> (usize, usize) {
    if limite <= 0 {
        return (0, 0);
    }
    let Ok(lista) = b.emails_na_vez(agora, limite) else {
        return (0, 0);
    };
    let (mut foram, mut falharam) = (0, 0);
    for m in lista {
        let id = format!("gandr-{}-{}", m.criado, m.id);
        let texto = montar(&c.remetente, &m.mensagem, agora, &id);
        match enviar(c, &m.mensagem.para, &texto, &id) {
            Ok(()) => {
                let _ = b.email_enviado(m.id, agora);
                foram += 1;
            }
            Err(e) => {
                let _ = b.email_falhou(m.id, m.tentativas, &e, agora);
                falharam += 1;
            }
        }
    }
    (foram, falharam)
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::path::PathBuf;

    fn decodificar64(s: &str) -> Vec<u8> {
        let mut bits = 0u32;
        let mut n = 0;
        let mut saida = Vec::new();
        for c in s.bytes().filter(|c| !c.is_ascii_whitespace() && *c != b'=') {
            let v = match c {
                b'A'..=b'Z' => c - b'A',
                b'a'..=b'z' => c - b'a' + 26,
                b'0'..=b'9' => c - b'0' + 52,
                b'+' => 62,
                _ => 63,
            };
            bits = (bits << 6) | u32::from(v);
            n += 6;
            if n >= 8 {
                n -= 8;
                saida.push((bits >> n) as u8);
            }
        }
        saida
    }

    #[test]
    fn base64_da_rfc() {
        for (de, para) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64(de.as_bytes()), para);
        }
        assert_eq!(decodificar64(&base64("ação".as_bytes())), "ação".as_bytes());
    }

    #[test]
    fn cabecalhos_com_acento() {
        assert_eq!(cabecalho("Turma ok"), "Turma ok");
        assert_eq!(
            cabecalho("Ação"),
            format!("=?UTF-8?B?{}?=", base64("Ação".as_bytes()))
        );
        // quebra de linha não entra no cabeçalho
        assert_eq!(cabecalho("a\r\nBcc: x@y.br"), "aBcc: x@y.br");
        assert_eq!(endereco("Turmas <t@x.br>"), "t@x.br");
        assert_eq!(endereco("t@x.br"), "t@x.br");
        assert_eq!(remetente_codificado("Turmas <t@x.br>"), "Turmas <t@x.br>");
        assert!(remetente_codificado("Faculdade São <t@x.br>").starts_with("=?UTF-8?B?"));
    }

    #[test]
    fn mensagem_montada() {
        let m = Mensagem {
            para: "ana@escola.br".into(),
            assunto: "Convite para a turma Algoritmos".into(),
            corpo: "Olá, Ana.\nLinha dois com acentuação.".into(),
            tipo: "convite".into(),
            ..Default::default()
        };
        let t = montar("Turmas <turmas@escola.br>", &m, 0, "gandr-0-1");
        assert!(t.starts_with("From: Turmas <turmas@escola.br>\r\nTo: ana@escola.br\r\n"));
        assert!(t.contains("Message-ID: <gandr-0-1@escola.br>\r\n"));
        assert!(t.contains("Date: Thu, 01 Jan 1970 00:00:00 +0000\r\n"));
        let corpo = t.split("\r\n\r\n").nth(1).unwrap();
        assert!(corpo.lines().all(|l| l.len() <= 76));
        assert_eq!(
            String::from_utf8(decodificar64(corpo)).unwrap(),
            "Olá, Ana.\r\nLinha dois com acentuação."
        );
    }

    #[test]
    fn curl_sem_senha_na_linha_de_comando() {
        let c = EmailConfig {
            modo: ModoEmail::Smtp {
                servidor: "smtp.escola.br".into(),
                porta: 587,
                seguranca: "starttls".into(),
                usuario: Some("turmas".into()),
                senha_ambiente: Some("X".into()),
                senha_arquivo: None,
            },
            remetente: "Turmas <turmas@escola.br>".into(),
            aviso_de_prazo_horas: 24,
        };
        let conf = configuracao_do_curl(&c, "ana@escola.br", Some("se\"nh\\a"));
        assert!(conf.contains("url = \"smtp://smtp.escola.br:587\"\n"));
        assert!(conf.contains("mail-from = \"turmas@escola.br\"\n"));
        assert!(conf.contains("mail-rcpt = \"ana@escola.br\"\n"));
        assert!(conf.contains("ssl-reqd\n"));
        assert!(conf.contains("user = \"turmas:se\\\"nh\\\\a\"\n"));
        let mut tls = c.clone();
        if let ModoEmail::Smtp {
            seguranca, porta, ..
        } = &mut tls.modo
        {
            *seguranca = "tls".into();
            *porta = 465;
        }
        let conf = configuracao_do_curl(&tls, "ana@escola.br", None);
        assert!(conf.contains("smtps://smtp.escola.br:465"));
        assert!(!conf.contains("ssl-reqd"));
    }

    #[test]
    fn dominio_invalid_nao_entra_na_fila() {
        let b = Banco::em_memoria().unwrap();
        let m = Mensagem {
            para: "ana.souza@demonstracao.invalid".into(),
            assunto: "a".into(),
            corpo: "b".into(),
            tipo: "prazo".into(),
            ..Default::default()
        };
        assert_eq!(b.enfileirar_email(&m, 100).unwrap(), 0);
        assert!(b.emails_na_vez(100, 10).unwrap().is_empty());
    }

    #[test]
    fn fila_tenta_de_novo_e_desiste() {
        let b = Banco::em_memoria().unwrap();
        let pasta: PathBuf = std::env::temp_dir().join(format!(
            "gandr-email-{}",
            crate::aleatorio::identificador(6).unwrap()
        ));
        let c = EmailConfig {
            modo: ModoEmail::Arquivo(pasta.clone()),
            remetente: "t@x.br".into(),
            aviso_de_prazo_horas: 24,
        };
        let m = Mensagem {
            para: "ana@escola.br".into(),
            assunto: "a".into(),
            corpo: "b".into(),
            tipo: "senha".into(),
            ..Default::default()
        };
        b.enfileirar_email(&m, 100).unwrap();
        assert_eq!(enviar_da_fila(&b, &c, 100, 50), (1, 0));
        assert_eq!(std::fs::read_dir(&pasta).unwrap().count(), 1);
        assert_eq!(enviar_da_fila(&b, &c, 200, 50), (0, 0));
        // uma que falha: tenta 6 vezes e desiste
        let id = b.enfileirar_email(&m, 100).unwrap();
        let mut agora = 100;
        for t in 0..6 {
            let na_vez = b.emails_na_vez(agora, 10).unwrap();
            assert_eq!(na_vez.len(), 1, "tentativa {t}");
            b.email_falhou(id, na_vez[0].tentativas, "recusado", agora)
                .unwrap();
            agora += 300 * 60;
        }
        assert!(b.emails_na_vez(agora, 10).unwrap().is_empty());
        let s = b.situacao_dos_emails();
        assert_eq!(s.obter("falhas").and_then(Json::inteiro), Some(1));
        assert_eq!(s.obter("enviados").and_then(Json::inteiro), Some(1));
        assert_eq!(
            s.obter("ultimo_erro").and_then(Json::texto),
            Some("recusado")
        );
        let _ = std::fs::remove_dir_all(&pasta);
    }
}
