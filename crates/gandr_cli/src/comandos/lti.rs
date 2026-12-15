//! `gandr lti`: a ferramenta LTI 1.3 (Moodle, Canvas, Blackboard...).
//!
//! - `gandr lti chaves`: gera o par de chaves RSA da ferramenta;
//! - `gandr lti exemplo`: escreve um `lti.toml` comentado;
//! - `gandr lti servir --config lti.toml`: sobe o servidor.

use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use gandr_cli::corretor;
use gandr_cli::exercicio::Exercicio;
use gandr_lti::json::Json;
use gandr_lti::rsa::ChavePrivada;
use gandr_lti::{Config, Exercicios, InfoExercicio, Nota, Servidor};

use super::{posicionais, valor_de};

const AJUDA: &str = "\
Uso: gandr lti <chaves|exemplo|servir> [opções]

O editor web do Gandr dentro do Moodle, do Canvas, do Blackboard ou de outra
plataforma LTI 1.3: o aluno abre a atividade, resolve o exercício, entrega,
e a nota do corretor vai para o livro de notas. Guia passo a passo em
docs/lti.md.

  gandr lti chaves [--saida chaves] [--bits 2048] [--substituir]
      gera a chave privada da ferramenta (ferramenta.json, guarde em segredo)
      e a chave pública (ferramenta.pem e jwks.json) para a plataforma
  gandr lti exemplo
      escreve na tela um lti.toml comentado (gandr lti exemplo > lti.toml)
  gandr lti servir --config lti.toml [--escutar 127.0.0.1:8080]
      sobe o servidor; em produção ele fica atrás de um proxy reverso com
      HTTPS (nginx ou Caddy), no endereço público dito em `endereco`
";

pub fn cmd_lti(args: &[String]) -> ExitCode {
    match args.first().map(String::as_str) {
        Some("chaves") => cmd_chaves(&args[1..]),
        Some("exemplo") => {
            print!("{}", gandr_lti::config::EXEMPLO);
            ExitCode::SUCCESS
        }
        Some("servir") => cmd_servir(&args[1..]),
        Some("--ajuda" | "-h" | "ajuda") => {
            print!("{AJUDA}");
            ExitCode::SUCCESS
        }
        _ => {
            eprint!("{AJUDA}");
            ExitCode::from(64)
        }
    }
}

fn gravar_privado(caminho: &Path, texto: &str) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(caminho)?;
        f.write_all(texto.as_bytes())
    }
    #[cfg(not(unix))]
    {
        std::fs::write(caminho, texto)
    }
}

fn cmd_chaves(args: &[String]) -> ExitCode {
    let pasta = PathBuf::from(valor_de(args, &["--saida", "--saída"]).unwrap_or("chaves".into()));
    let bits = match valor_de(args, &["--bits"]).map(|b| b.parse::<usize>()) {
        None => 2048,
        Some(Ok(b)) => b,
        Some(Err(_)) => {
            eprintln!("erro: --bits precisa de um número, como 2048");
            return ExitCode::from(64);
        }
    };
    if bits < 2048 && !args.iter().any(|a| a == "--teste") {
        eprintln!("erro: chaves com menos de 2048 bits não são seguras (use --bits 2048 ou mais)");
        return ExitCode::from(64);
    }
    let privada = pasta.join("ferramenta.json");
    if privada.exists() && !args.iter().any(|a| a == "--substituir") {
        eprintln!(
            "erro: {} já existe; trocar a chave obriga a cadastrar a nova na plataforma (use --substituir se é isso mesmo)",
            privada.display()
        );
        return ExitCode::from(1);
    }
    if let Err(e) = std::fs::create_dir_all(&pasta) {
        eprintln!(
            "erro: não consegui criar {}: {}",
            pasta.display(),
            gandr_diagnosticos::erro_sistema(&e)
        );
        return ExitCode::from(73);
    }
    let kid = match gandr_lti::aleatorio::identificador(10) {
        Ok(k) => format!("gandr-{k}"),
        Err(e) => {
            eprintln!("erro: {e}");
            return ExitCode::from(1);
        }
    };
    eprintln!("gerando uma chave RSA de {bits} bits (alguns segundos)...");
    let chave = match ChavePrivada::gerar(bits, &kid) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("erro: {e}");
            return ExitCode::from(1);
        }
    };
    let jwks = Json::objeto()
        .com("keys", vec![chave.publica.jwk()])
        .escrever();
    let gravado = gravar_privado(&privada, &format!("{}\n", chave.jwk().escrever()))
        .and_then(|_| std::fs::write(pasta.join("ferramenta.pem"), chave.publica.pem()))
        .and_then(|_| std::fs::write(pasta.join("jwks.json"), format!("{jwks}\n")));
    if let Err(e) = gravado {
        eprintln!(
            "erro: não consegui gravar as chaves: {}",
            gandr_diagnosticos::erro_sistema(&e)
        );
        return ExitCode::from(73);
    }
    println!(
        "chave privada: {} (guarde em segredo; o lti.toml aponta para ela)",
        privada.display()
    );
    println!(
        "chave pública: {} (para colar na plataforma)",
        pasta.join("ferramenta.pem").display()
    );
    println!(
        "JWKS:          {} (o servidor também publica em /.well-known/jwks.json)",
        pasta.join("jwks.json").display()
    );
    println!("kid:           {kid}");
    ExitCode::SUCCESS
}

/// Os exercícios do `lti.toml`, corrigidos pelo corretor do Gandr.
struct ExerciciosDoGandr {
    lista: Vec<(String, Exercicio)>,
    temporaria: PathBuf,
}

impl ExerciciosDoGandr {
    fn ler(config: &Config) -> Result<ExerciciosDoGandr, String> {
        let mut lista = Vec::new();
        for e in &config.exercicios {
            let ex = Exercicio::ler(&e.arquivo).map_err(|m| {
                format!(
                    "erro E2133: exercício {:?} ({}): {m}",
                    e.id,
                    e.arquivo.display()
                )
            })?;
            lista.push((e.id.clone(), ex));
        }
        let temporaria = std::env::temp_dir().join(format!("gandr-lti-{}", std::process::id()));
        Ok(ExerciciosDoGandr { lista, temporaria })
    }

    fn achar(&self, id: &str) -> Option<&Exercicio> {
        self.lista.iter().find(|(i, _)| i == id).map(|(_, e)| e)
    }
}

impl Exercicios for ExerciciosDoGandr {
    fn listar(&self) -> Vec<InfoExercicio> {
        self.lista
            .iter()
            .map(|(id, e)| InfoExercicio {
                id: id.clone(),
                titulo: e.titulo.clone(),
            })
            .collect()
    }

    fn json_publico(&self, id: &str) -> Option<String> {
        self.achar(id).map(|e| e.json_publico().escrever())
    }

    fn corrigir(&self, id: &str, codigo: &str, aluno: &str) -> Result<Nota, String> {
        let ex = self
            .achar(id)
            .ok_or_else(|| format!("exercício {id:?} desconhecido"))?;
        std::fs::create_dir_all(&self.temporaria).map_err(|e| e.to_string())?;
        let nome = format!(
            "{}-{}.gandr",
            gandr_lti::servidor::nome_de_arquivo(aluno),
            gandr_lti::aleatorio::identificador(12)?
        );
        let arquivo = self.temporaria.join(nome);
        let limpo = aluno.replace(['\r', '\n'], " ");
        std::fs::write(&arquivo, format!("// aluno: {limpo}\n{codigo}"))
            .map_err(|e| e.to_string())?;
        let correcao = std::thread::scope(|s| {
            std::thread::Builder::new()
                .stack_size(64 * 1024 * 1024)
                .spawn_scoped(s, || corretor::corrigir_resposta(ex, &arquivo))
                .map_err(|e| e.to_string())?
                .join()
                .map_err(|_| "erro interno ao corrigir a resposta".to_string())
        });
        let _ = std::fs::remove_file(&arquivo);
        let c = correcao?;
        Ok(Nota {
            nota: c.nota,
            maximo: 10.0,
            resumo: resumo(&c),
        })
    }
}

/// "Passou em 3 de 4 testes. ..." para o aluno e para o livro de notas.
fn resumo(c: &corretor::Correcao) -> String {
    let mut partes = Vec::new();
    if c.total() > 0 {
        partes.push(format!(
            "Passou em {} de {} {}.",
            c.passados(),
            c.total(),
            if c.total() == 1 { "teste" } else { "testes" }
        ));
    }
    for o in c.observacoes.iter().take(3) {
        partes.push(format!("{}.", o.trim_end_matches('.')));
    }
    if partes.is_empty() {
        partes.push(format!("Nota {}.", corretor::numero_br(c.nota)));
    }
    partes.join(" ")
}

fn cmd_servir(args: &[String]) -> ExitCode {
    if args.iter().any(|a| a == "--ajuda" || a == "-h") {
        print!("{AJUDA}");
        return ExitCode::SUCCESS;
    }
    let pos = posicionais(args, &["--config", "--escutar"]);
    let Some(arquivo) = valor_de(args, &["--config"]).or_else(|| pos.first().cloned()) else {
        eprint!("{AJUDA}");
        return ExitCode::from(64);
    };
    let mut config = match Config::ler(Path::new(&arquivo)) {
        Ok(c) => c,
        Err(m) => {
            eprintln!("erro[E2200]: lti.toml inválido: {m}\n  ajuda: gandr explicar E2200; gandr lti exemplo mostra um lti.toml comentado");
            return ExitCode::from(1);
        }
    };
    if let Some(e) = valor_de(args, &["--escutar"]) {
        config.escutar = e;
    }
    let chave = std::fs::read_to_string(&config.chave)
        .map_err(|e| {
            format!(
                "não consegui ler a chave da ferramenta {}: {} (gere com `gandr lti chaves`)",
                config.chave.display(),
                gandr_diagnosticos::erro_sistema(&e)
            )
        })
        .and_then(|t| {
            Json::ler(&t).map_err(|e| format!("a chave {} não é JSON: {e}", config.chave.display()))
        })
        .and_then(|j| ChavePrivada::de_jwk(&j));
    let chave = match chave {
        Ok(c) => c,
        Err(m) => {
            eprintln!("erro[E2200]: lti.toml inválido: {m}");
            return ExitCode::from(1);
        }
    };
    let exercicios = match ExerciciosDoGandr::ler(&config) {
        Ok(e) => e,
        Err(m) => {
            eprintln!("{m}");
            return ExitCode::from(1);
        }
    };
    if !config.editor.join("index.html").is_file() {
        eprintln!(
            "aviso: o editor web não está em {} (monte com `sh web/montar.sh`)",
            config.editor.display()
        );
    }
    let ouvinte = match TcpListener::bind(&config.escutar) {
        Ok(o) => o,
        Err(e) => {
            eprintln!(
                "erro: não consegui escutar em {}: {}",
                config.escutar,
                gandr_diagnosticos::erro_sistema(&e)
            );
            return ExitCode::from(1);
        }
    };
    let local = ouvinte
        .local_addr()
        .map(|a| a.to_string())
        .unwrap_or(config.escutar.clone());
    let e = config.endereco.clone();
    // a saída pode estar fechada (servidor em segundo plano): nada de pânico
    use std::io::Write;
    let mut out = std::io::stdout();
    let _ = writeln!(
        out,
        "ferramenta LTI 1.3 escutando em http://{local} (endereço público {e})"
    );
    let _ = writeln!(out, "  login OIDC:       {e}/lti/login");
    let _ = writeln!(out, "  lançamento:       {e}/lti/lancar");
    let _ = writeln!(out, "  chaves públicas:  {e}/.well-known/jwks.json");
    let _ = writeln!(out, "  Canvas:           {e}/lti/canvas.json");
    let _ = writeln!(
        out,
        "  {} exercício(s), {} plataforma(s); Ctrl+C para parar",
        config.exercicios.len(),
        config.plataformas.len()
    );
    let _ = out.flush();
    let temporaria = exercicios.temporaria.clone();
    Servidor::novo(config, chave, Box::new(exercicios)).escutar(ouvinte);
    let _ = std::fs::remove_dir_all(temporaria);
    ExitCode::SUCCESS
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn corrige_com_o_corretor_do_gandr() {
        let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let toml = format!(
            "[ferramenta]\nendereco = \"https://gandr.exemplo.edu\"\n\n[[plataforma]]\nemissor = \"https://moodle.exemplo.edu\"\ncliente = \"c\"\nautorizacao = \"https://moodle.exemplo.edu/a\"\ntoken = \"https://moodle.exemplo.edu/t\"\njwks = \"https://moodle.exemplo.edu/j\"\n\n[[exercicio]]\nid = \"soma\"\narquivo = \"{}\"\n",
            raiz.join("exemplos/exercicios/soma/exercicio.toml").display()
        );
        let config = Config::de_texto(&toml, &raiz).unwrap();
        let ex = ExerciciosDoGandr::ler(&config).unwrap();
        assert_eq!(ex.listar()[0].titulo, "Soma de uma lista de números");
        assert!(ex
            .json_publico("soma")
            .unwrap()
            .contains("gandr-exercicio-1"));
        assert!(ex.json_publico("outro").is_none());
        let certa = "var n = leia.inteiro()\nvar soma = 0\npara i de 1 até n {\n    soma += leia.inteiro()\n}\nescreva(soma)\n";
        let n = ex.corrigir("soma", certa, "Ana Lima").unwrap();
        assert_eq!(n.nota, 10.0, "{}", n.resumo);
        assert!(n.resumo.starts_with("Passou em"), "{}", n.resumo);
        let errada = ex.corrigir("soma", "escreva(0)\n", "Bruno").unwrap();
        assert!(errada.nota < 5.0);
        let proibida = ex
            .corrigir("soma", "var n = leia.inteiro()\nvar v: inteiro[] = []\npara i de 1 até n { v.adicionar(leia.inteiro()) }\nescreva(somar(v))\n", "Carla")
            .unwrap();
        assert!(proibida.resumo.contains("somar"), "{}", proibida.resumo);
    }
}
