//! `gandr turmas iniciar`: as turmas num pacote só. Na pasta do pacote (o
//! `gandr`, o editor em `editor/` e o banco em `exercicios/`), a primeira vez
//! pergunta o nome e o e-mail do professor, escreve o `turmas.toml`, cria a
//! conta e abre a tela de escolher a senha; das outras vezes só sobe.

use std::io::{BufRead, IsTerminal, Write};
use std::net::{IpAddr, TcpListener, UdpSocket};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use gandr_turmas::banco::Banco;
use gandr_turmas::{contas, tempo, Config};

use super::super::valor_de;

const AJUDA: &str = "\
Uso: gandr turmas iniciar [--pasta PASTA] [--nome N --email E] [--porta 8080]
                          [--so-neste-computador] [--sem-abrir]

Sobe as turmas a partir do pacote pronto, sem escrever configuração. A pasta
tem o editor em `editor` e o banco de exercícios em `exercicios`; sem --pasta,
é a pasta onde está o próprio gandr. Na primeira vez ele pergunta o nome e o
e-mail do professor. Os alunos entram pelo endereço que aparece na tela, na
mesma rede.

  --porta N               escuta nessa porta (padrão 8080)
  --so-neste-computador   não aceita ligações de outros computadores
  --sem-abrir             não abre o navegador
";

const PORTA: u16 = 8080;

/// O `turmas.toml` do pacote. O endereço `localhost` quer dizer: o endereço
/// deste computador na rede, descoberto a cada vez que o servidor sobe.
const CONFIG: &str = r#"# Turmas do Gandr, escrito por `gandr turmas iniciar`.
# As outras opções estão em `gandr turmas exemplo` e em docs/turmas.md.

[servidor]
# com localhost, o endereço dos alunos é o deste computador na rede; para usar
# um endereço fixo, troque por ele (por exemplo "https://gandr.escola.edu.br")
endereco = "http://localhost:8080"
escutar = "0.0.0.0:8080"
editor = "editor"
# contas, turmas, entregas e notas: é esta pasta que vale copiar para guardar
dados = "dados"
# cópia de cada resposta entregue
entregas = "entregas"
bancos = ["exercicios"]

[backup]
pasta = "dados/copias"
"#;

fn erro(m: impl std::fmt::Display) -> ExitCode {
    eprintln!("erro: {m}");
    ExitCode::from(1)
}

/// A pasta do pacote: a de --pasta ou a do executável.
fn achar_pasta(args: &[String]) -> Result<PathBuf, String> {
    let pasta = match valor_de(args, &["--pasta"]) {
        Some(p) => PathBuf::from(p),
        None => std::env::current_exe()
            .ok()
            .and_then(|e| e.parent().map(Path::to_path_buf))
            .unwrap_or_else(|| PathBuf::from(".")),
    };
    if pasta.join("editor/index.html").is_file() || pasta.join("turmas.toml").is_file() {
        return Ok(pasta);
    }
    Err(format!(
        "não achei o editor em {}\n  ajuda: rode o gandr que vem no pacote de turmas, sem tirar ele da pasta, ou diga a pasta do pacote em --pasta",
        pasta.join("editor").display()
    ))
}

/// O endereço deste computador na rede local. Ligar um soquete UDP não manda
/// nada: só faz o sistema escolher a placa de rede da rota.
fn endereco_na_rede() -> Option<IpAddr> {
    ["10.255.255.255:9", "192.168.255.255:9", "172.31.255.255:9"]
        .iter()
        .find_map(|destino| {
            let s = UdpSocket::bind("0.0.0.0:0").ok()?;
            s.connect(destino).ok()?;
            Some(s.local_addr().ok()?.ip())
        })
        .filter(|ip| !ip.is_loopback() && !ip.is_unspecified())
}

/// A porta do fim de `0.0.0.0:8080`.
fn porta_de(escutar: &str) -> u16 {
    escutar
        .rsplit_once(':')
        .and_then(|(_, p)| p.parse().ok())
        .unwrap_or(PORTA)
}

/// O endereço que vai nos links: o do arquivo, ou o da rede quando o arquivo
/// diz `localhost`.
fn endereco_dos_links(config: &str, rede: Option<IpAddr>, porta: u16) -> String {
    let maquina = config
        .split_once("://")
        .map_or(config, |(_, r)| r)
        .split([':', '/'])
        .next()
        .unwrap_or_default();
    if !matches!(maquina, "localhost" | "127.0.0.1") {
        return config.to_string();
    }
    let maquina = rede.map_or("localhost".into(), |ip| ip.to_string());
    if porta == 80 {
        format!("http://{maquina}")
    } else {
        format!("http://{maquina}:{porta}")
    }
}

fn perguntar(pergunta: &str) -> Option<String> {
    print!("{pergunta} ");
    let _ = std::io::stdout().flush();
    let mut linha = String::new();
    match std::io::stdin().lock().read_line(&mut linha) {
        Ok(n) if n > 0 => Some(linha.trim().to_string()),
        _ => None,
    }
}

/// Cria a conta do primeiro professor, perguntando o que faltar, e devolve o
/// nome e o link de escolher a senha.
fn primeiro_professor(
    b: &Banco,
    endereco: &str,
    mut nome: Option<String>,
    mut email: Option<String>,
) -> Result<(String, String), String> {
    if nome.is_none() || email.is_none() {
        println!("Primeira vez aqui. Vamos criar a conta do professor.");
    }
    loop {
        let (n, e) = (nome.take(), email.take());
        let veio_pronto = n.is_some() && e.is_some();
        let sem_resposta = || {
            "diga o professor em --nome e --email, como --nome \"Ana Lima\" --email ana@escola.br"
                .to_string()
        };
        let n = match n {
            Some(n) => n,
            None => perguntar("Seu nome:").ok_or_else(sem_resposta)?,
        };
        let e = match e {
            Some(e) => e,
            None => perguntar("Seu e-mail (é com ele que você entra):").ok_or_else(sem_resposta)?,
        };
        match contas::criar_professor(b, endereco, &n, &e, tempo::agora()) {
            Ok(link) => return Ok((n.trim().to_string(), link)),
            Err(m) if veio_pronto => return Err(m),
            Err(m) => println!("{m}. Vamos de novo."),
        }
    }
}

/// Abre o endereço no navegador; se não der, o link já está na tela.
fn abrir_no_navegador(url: &str) {
    let mut c = if cfg!(windows) {
        let mut c = Command::new("rundll32");
        c.args(["url.dll,FileProtocolHandler", url]);
        c
    } else {
        let mut c = Command::new(if cfg!(target_os = "macos") {
            "open"
        } else {
            "xdg-open"
        });
        c.arg(url);
        c
    };
    let _ = c
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

pub fn cmd_iniciar(args: &[String]) -> ExitCode {
    if args.iter().any(|a| a == "--ajuda" || a == "-h") {
        print!("{AJUDA}");
        return ExitCode::SUCCESS;
    }
    let porta = match valor_de(args, &["--porta"]) {
        None => None,
        Some(p) => match p.trim().parse::<u16>() {
            Ok(p) if p > 0 => Some(p),
            _ => {
                eprintln!("erro: --porta é um número de 1 a 65535, não {p:?}");
                return ExitCode::from(64);
            }
        },
    };
    let pasta = match achar_pasta(args) {
        Ok(p) => p,
        Err(m) => return erro(m),
    };
    let arquivo = pasta.join("turmas.toml");
    if !arquivo.is_file() {
        if let Err(e) = std::fs::write(&arquivo, CONFIG) {
            return erro(format!(
                "não consegui escrever em {}: {}\n  ajuda: tire o pacote de dentro do arquivo compactado e ponha numa pasta sua, como Documentos",
                pasta.display(),
                gandr_diagnosticos::erro_sistema(&e)
            ));
        }
    }
    let mut config = match Config::ler(&arquivo) {
        Ok(c) => c,
        Err(m) => return erro(format!("turmas.toml inválido: {m}")),
    };
    let porta = porta.unwrap_or_else(|| porta_de(&config.escutar));
    let so_aqui = args.iter().any(|a| a == "--so-neste-computador");
    let maquina = config
        .escutar
        .rsplit_once(':')
        .map_or("0.0.0.0".to_string(), |(m, _)| m.to_string());
    let maquina = if so_aqui { "127.0.0.1".into() } else { maquina };
    config.escutar = format!("{maquina}:{porta}");
    let so_aqui = maquina == "127.0.0.1";
    let rede = if so_aqui { None } else { endereco_na_rede() };
    config.endereco = endereco_dos_links(&config.endereco, rede, porta);

    // a porta antes da conta: com o servidor já aberto noutra janela, não
    // adianta criar nada
    let ouvinte = match TcpListener::bind(&config.escutar) {
        Ok(o) => o,
        Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => {
            return erro(format!(
                "a porta {porta} já está em uso\n  ajuda: as turmas podem já estar abertas noutra janela; se for outro programa, use --porta {}",
                porta.checked_add(10).unwrap_or(8090)
            ))
        }
        Err(e) => {
            return erro(format!(
                "não consegui escutar em {}: {}",
                config.escutar,
                gandr_diagnosticos::erro_sistema(&e)
            ))
        }
    };
    let b = match super::abrir_banco(&config) {
        Ok(b) => b,
        Err(c) => return c,
    };
    let acesso = if b.quantos_professores() == 0 {
        match primeiro_professor(
            &b,
            &config.endereco,
            valor_de(args, &["--nome"]),
            valor_de(args, &["--email"]),
        ) {
            Ok(a) => Some(a),
            Err(m) => return erro(m),
        }
    } else {
        // fechou a janela antes de escolher a senha: sai um link novo
        b.professor_sem_senha().and_then(|c| {
            contas::link_de_senha_nova(&b, &config.endereco, &c.email, tempo::agora())
                .ok()
                .map(|link| (c.nome, link))
        })
    };
    drop(b);

    let e = config.endereco.clone();
    let mut aviso = format!("\nTurmas do Gandr no ar.\n\n  Endereço dos alunos: {e}\n");
    if rede.is_none() && !so_aqui && e.contains("//localhost") {
        aviso.push_str("  (este computador está sem rede: por enquanto só ele entra)\n");
    }
    if let Some((nome, link)) = &acesso {
        aviso.push_str(&format!("  Escolher a senha de {nome}: {link}\n"));
    }
    aviso.push_str("\nDeixe esta janela aberta durante a aula. Para parar, aperte Ctrl+C.\n");
    let abrir = (!args.iter().any(|a| a == "--sem-abrir") && std::io::stdout().is_terminal())
        .then(|| acesso.map_or(e, |(_, link)| link));
    super::subir(config, ouvinte, move |_| {
        // a saída pode estar fechada: nada de pânico
        let mut out = std::io::stdout();
        let _ = writeln!(out, "{aviso}");
        let _ = out.flush();
        if let Some(url) = abrir {
            abrir_no_navegador(&url);
        }
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_configuracao_do_pacote_vale() {
        let c = Config::de_texto(CONFIG, Path::new("/p")).unwrap();
        assert_eq!(c.editor, PathBuf::from("/p/editor"));
        assert_eq!(c.bancos, [PathBuf::from("/p/exercicios")]);
        assert_eq!(porta_de(&c.escutar), PORTA);
        assert!(c.backup.is_some());
    }

    #[test]
    fn o_endereco_segue_a_rede_so_quando_o_arquivo_diz_localhost() {
        let ip = Some("192.168.0.7".parse().unwrap());
        let f = endereco_dos_links;
        assert_eq!(
            f("http://localhost:8080", ip, 8080),
            "http://192.168.0.7:8080"
        );
        assert_eq!(f("http://localhost:8080", ip, 80), "http://192.168.0.7");
        assert_eq!(
            f("http://localhost:8080", None, 8090),
            "http://localhost:8090"
        );
        assert_eq!(
            f("https://gandr.escola.br", ip, 8080),
            "https://gandr.escola.br"
        );
    }
}
