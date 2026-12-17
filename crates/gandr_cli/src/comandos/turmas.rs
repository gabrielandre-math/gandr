//! `gandr turmas`: o servidor de turmas do Gandr, com contas próprias
//! (e-mail e senha), o editor web e o painel do professor.
//!
//! - `gandr turmas exemplo`: escreve um `turmas.toml` comentado;
//! - `gandr turmas servir --config turmas.toml`: sobe o servidor;
//! - `gandr turmas professor --config turmas.toml --nome N --email E`: cria a
//!   conta de um professor e mostra o link de primeiro acesso;
//! - `gandr turmas senha --config turmas.toml --email E`: link de senha nova.

use std::net::TcpListener;
use std::path::Path;
use std::process::ExitCode;

use gandr_turmas::banco::Banco;
use gandr_turmas::{contas, tempo, Config, Servidor};

mod banco;
use banco::ExerciciosDoGandr;

use super::{posicionais, valor_de};

const AJUDA: &str = "\
Uso: gandr turmas <exemplo|servir|professor|senha> [opções]

A plataforma de turmas do Gandr: professores e alunos entram com e-mail e
senha, o professor publica atividades com prazo e nota, o aluno entrega pelo
editor web e o professor acompanha a turma pelo painel. Guia
passo a passo em docs/turmas.md.

  gandr turmas exemplo
      escreve na tela um turmas.toml comentado (gandr turmas exemplo > turmas.toml)
  gandr turmas servir --config turmas.toml [--escutar 127.0.0.1:8080]
      sobe o servidor; em produção ele fica atrás de um proxy reverso com
      HTTPS (nginx ou Caddy), no endereço público dito em `endereco`
  gandr turmas professor --config turmas.toml --nome \"Ana Lima\" --email ana@escola.br
      cria a conta de um professor e mostra o link de primeiro acesso (24 horas)
      para ele escolher a senha; os outros professores chegam por convite
  gandr turmas senha --config turmas.toml --email ana@escola.br
      mostra um link de senha nova (1 hora) para quem esqueceu a senha
";

pub fn cmd_turmas(args: &[String]) -> ExitCode {
    match args.first().map(String::as_str) {
        Some("exemplo") => {
            print!("{}", gandr_turmas::config::EXEMPLO);
            ExitCode::SUCCESS
        }
        Some("servir") => cmd_servir(&args[1..]),
        Some("professor") => cmd_professor(&args[1..]),
        Some("senha") => cmd_senha(&args[1..]),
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

fn ler_config(args: &[String], extras: &[&str]) -> Result<Config, ExitCode> {
    let mut nomes = vec!["--config"];
    nomes.extend_from_slice(extras);
    let pos = posicionais(args, &nomes);
    let Some(arquivo) = valor_de(args, &["--config"]).or_else(|| pos.first().cloned()) else {
        eprint!("{AJUDA}");
        return Err(ExitCode::from(64));
    };
    Config::ler(Path::new(&arquivo)).map_err(|m| {
        eprintln!("erro[E2200]: turmas.toml inválido: {m}\n  ajuda: gandr explicar E2200; gandr turmas exemplo mostra um turmas.toml comentado");
        ExitCode::from(1)
    })
}

fn abrir_banco(config: &Config) -> Result<Banco, ExitCode> {
    Banco::abrir_dados(&config.dados).map_err(|e| {
        eprintln!("erro: {e}");
        ExitCode::from(1)
    })
}

fn cmd_professor(args: &[String]) -> ExitCode {
    let config = match ler_config(args, &["--nome", "--email"]) {
        Ok(c) => c,
        Err(c) => return c,
    };
    let (Some(nome), Some(email)) = (valor_de(args, &["--nome"]), valor_de(args, &["--email"]))
    else {
        eprintln!("erro: diga --nome e --email do professor");
        return ExitCode::from(64);
    };
    let b = match abrir_banco(&config) {
        Ok(b) => b,
        Err(c) => return c,
    };
    match contas::criar_professor(&b, &config.endereco, &nome, &email, tempo::agora()) {
        Ok(link) => {
            println!("conta de professor criada para {}", email.trim());
            println!("link de primeiro acesso (vale 24 horas, uma vez):");
            println!("{link}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::from(1)
        }
    }
}

fn cmd_senha(args: &[String]) -> ExitCode {
    let config = match ler_config(args, &["--email"]) {
        Ok(c) => c,
        Err(c) => return c,
    };
    let Some(email) = valor_de(args, &["--email"]) else {
        eprintln!("erro: diga o --email da conta");
        return ExitCode::from(64);
    };
    let b = match abrir_banco(&config) {
        Ok(b) => b,
        Err(c) => return c,
    };
    match contas::link_de_senha_nova(&b, &config.endereco, &email, tempo::agora()) {
        Ok(link) => {
            println!("link de senha nova (vale 1 hora, uma vez; fecha as sessões abertas):");
            println!("{link}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::from(1)
        }
    }
}

fn cmd_servir(args: &[String]) -> ExitCode {
    if args.iter().any(|a| a == "--ajuda" || a == "-h") {
        print!("{AJUDA}");
        return ExitCode::SUCCESS;
    }
    let mut config = match ler_config(args, &["--escutar"]) {
        Ok(c) => c,
        Err(c) => return c,
    };
    if let Some(e) = valor_de(args, &["--escutar"]) {
        config.escutar = e;
    }
    let exercicios = match ExerciciosDoGandr::ler(&config) {
        Ok(e) => e,
        Err(m) => {
            eprintln!("{m}");
            return ExitCode::from(1);
        }
    };
    for a in &exercicios.avisos {
        eprintln!("aviso: {a}");
    }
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
        "turmas do Gandr escutando em http://{local} (endereço público {e})"
    );
    let _ = writeln!(out, "  entrar:           {e}/editor/turmas.html");
    let _ = writeln!(
        out,
        "  {} exercício(s), {} corretor(es) ao mesmo tempo; Ctrl+C para parar",
        exercicios.quantos(),
        config.corretores
    );
    let _ = out.flush();
    let temporaria = exercicios.temporaria.clone();
    Servidor::novo(config, Box::new(exercicios)).escutar(ouvinte);
    let _ = std::fs::remove_dir_all(temporaria);
    ExitCode::SUCCESS
}
