//! `gandr turmas`: o servidor de turmas do Gandr, com contas próprias
//! (e-mail e senha), o editor web e o painel do professor.
//!
//! - `gandr turmas iniciar`: sobe as turmas a partir do pacote pronto, sem
//!   configurar nada (`turmas/iniciar.rs`);
//! - `gandr turmas exemplo`: escreve um `turmas.toml` comentado;
//! - `gandr turmas servir --config turmas.toml`: sobe o servidor;
//! - `gandr turmas professor --config turmas.toml --nome N --email E`: cria a
//!   conta de um professor e mostra o link de primeiro acesso;
//! - `gandr turmas senha --config turmas.toml --email E`: link de senha nova;
//! - `gandr turmas instituicao criar|listar`: as instituições do servidor;
//! - `gandr turmas conta excluir --email E`: exclui uma conta e os dados dela;
//! - `gandr turmas corrigir-um`: o processo à parte que corrige uma entrega;
//! - `gandr turmas demonstracao`: monta uma turma de demonstração cheia.

use std::net::TcpListener;
use std::path::Path;
use std::process::ExitCode;

use gandr_turmas::banco::Banco;
use gandr_turmas::{contas, tempo, Config, Servidor};

mod banco;
mod demonstracao;
mod iniciar;
use banco::ExerciciosDoGandr;

use super::{posicionais, valor_de};

const AJUDA: &str = "\
Uso: gandr turmas <iniciar|exemplo|servir|professor|senha|instituicao|conta|demonstracao> [opções]

A plataforma de turmas do Gandr: professores e alunos entram com e-mail e
senha, o professor publica atividades com prazo e nota, o aluno entrega pelo
editor web e o professor acompanha a turma pelo painel. Guia
passo a passo em docs/turmas.md.

  gandr turmas iniciar
      sobe as turmas a partir do pacote pronto: pergunta o nome e o e-mail do
      professor na primeira vez e mostra o endereço dos alunos
  gandr turmas exemplo [--endereco http://localhost:8080]
      escreve na tela um turmas.toml comentado (gandr turmas exemplo > turmas.toml);
      com --endereco, já sai com esse endereço público (e, para localhost,
      escutando na mesma porta), bom para testar no próprio computador
  gandr turmas servir --config turmas.toml [--escutar 127.0.0.1:8080]
      sobe o servidor; em produção ele fica atrás de um proxy reverso com
      HTTPS (nginx ou Caddy), no endereço público dito em `endereco`
  gandr turmas professor --config turmas.toml --nome \"Ana Lima\" --email ana@escola.br
      cria a conta de um professor e mostra o link de primeiro acesso (24 horas)
      para ele escolher a senha; os outros professores chegam por convite
  gandr turmas senha --config turmas.toml --email ana@escola.br
      mostra um link de senha nova (1 hora) para quem esqueceu a senha
  gandr turmas instituicao criar --config turmas.toml --nome \"UERJ\"
      cria uma instituição; turmas e contas ficam separadas por instituição
  gandr turmas instituicao listar --config turmas.toml
      lista as instituições com o número de contas e de turmas
  gandr turmas professor ... --instituicao 2
      põe o professor (novo ou já existente) na instituição de número 2
  gandr turmas conta excluir --config turmas.toml --email aluno@escola.br
      exclui a conta, as entregas, as notas e as respostas guardadas (LGPD)
  gandr turmas demonstracao --config turmas.toml --professor ana@escola.br
      monta uma turma de demonstração com 16 alunos fictícios, atividades,
      entregas corrigidas, notas à mão e dicas, para ver as telas cheias;
      rodar de novo troca pela nova; --apagar só apaga
  gandr turmas corrigir-um <exercicio.toml> <resposta.gandr>
      corrige uma resposta e escreve a nota em JSON; é o processo à parte que
      o servidor abre para cada entrega quando `[correcao] isolar = true`
";

pub fn cmd_turmas(args: &[String]) -> ExitCode {
    match args.first().map(String::as_str) {
        Some("exemplo") => match valor_de(&args[1..], &["--endereco"]) {
            None => {
                print!("{}", gandr_turmas::config::EXEMPLO);
                ExitCode::SUCCESS
            }
            Some(e) => match exemplo_com_endereco(&e) {
                Ok(texto) => {
                    print!("{texto}");
                    ExitCode::SUCCESS
                }
                Err(m) => {
                    eprintln!("erro: {m}");
                    ExitCode::from(64)
                }
            },
        },
        Some("iniciar") => iniciar::cmd_iniciar(&args[1..]),
        Some("servir") => cmd_servir(&args[1..]),
        Some("professor") => cmd_professor(&args[1..]),
        Some("senha") => cmd_senha(&args[1..]),
        Some("corrigir-um") => cmd_corrigir_um(&args[1..]),
        Some("instituicao") => cmd_instituicao(&args[1..]),
        Some("conta") => cmd_conta(&args[1..]),
        Some("demonstracao") => demonstracao::cmd_demonstracao(&args[1..]),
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
    let config = match ler_config(args, &["--nome", "--email", "--instituicao"]) {
        Ok(c) => c,
        Err(c) => return c,
    };
    let instituicao = match valor_de(args, &["--instituicao"]) {
        None => None,
        Some(t) => match t.trim().parse::<i64>() {
            Ok(n) => Some(n),
            Err(_) => {
                eprintln!("erro: --instituicao leva o número da instituição (veja `gandr turmas instituicao listar`)");
                return ExitCode::from(64);
            }
        },
    };
    let Some(email) = valor_de(args, &["--email"]) else {
        eprintln!("erro: diga --nome e --email do professor");
        return ExitCode::from(64);
    };
    let nome = valor_de(args, &["--nome"]);
    let b = match abrir_banco(&config) {
        Ok(b) => b,
        Err(c) => return c,
    };
    if let Some(i) = instituicao {
        if !b.existe_instituicao(i) {
            eprintln!("erro: não existe instituição de número {i} (veja `gandr turmas instituicao listar`)");
            return ExitCode::from(1);
        }
    }
    let existente = b.conta_por_email(email.trim()).map(|(c, _)| c);
    match (existente, nome) {
        // professor que já tem conta: só a instituição muda
        (Some(c), _) if instituicao.is_some() => {
            if !c.professor() {
                eprintln!("erro: {} é conta de aluno", c.email);
                return ExitCode::from(1);
            }
            match b.por_conta_na_instituicao(c.id, instituicao) {
                Ok(()) => {
                    println!(
                        "{} agora é da instituição {}",
                        c.email,
                        instituicao.unwrap_or_default()
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("erro: {e}");
                    ExitCode::from(1)
                }
            }
        }
        (_, None) => {
            eprintln!("erro: diga --nome e --email do professor");
            ExitCode::from(64)
        }
        (_, Some(nome)) => {
            match contas::criar_professor(&b, &config.endereco, &nome, &email, tempo::agora()) {
                Ok(link) => {
                    if let Some(i) = instituicao {
                        if let Some((c, _)) = b.conta_por_email(email.trim()) {
                            if let Err(e) = b.por_conta_na_instituicao(c.id, Some(i)) {
                                eprintln!("erro: {e}");
                                return ExitCode::from(1);
                            }
                        }
                    }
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
    }
}

fn cmd_instituicao(args: &[String]) -> ExitCode {
    let resto = args.get(1..).unwrap_or_default();
    match args.first().map(String::as_str) {
        Some("criar") => {
            let config = match ler_config(resto, &["--nome"]) {
                Ok(c) => c,
                Err(c) => return c,
            };
            let Some(nome) = valor_de(resto, &["--nome"]) else {
                eprintln!("erro: diga o --nome da instituição");
                return ExitCode::from(64);
            };
            let b = match abrir_banco(&config) {
                Ok(b) => b,
                Err(c) => return c,
            };
            match b.criar_instituicao(&nome, tempo::agora()) {
                Ok(id) => {
                    println!("instituição {id} criada: {}", nome.trim());
                    println!("ponha professores nela com `gandr turmas professor ... --instituicao {id}`");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("erro: {e}");
                    ExitCode::from(1)
                }
            }
        }
        Some("listar") => {
            let config = match ler_config(resto, &[]) {
                Ok(c) => c,
                Err(c) => return c,
            };
            let b = match abrir_banco(&config) {
                Ok(b) => b,
                Err(c) => return c,
            };
            let lista = b.instituicoes();
            if lista.is_empty() {
                println!("nenhuma instituição; todas as contas estão no servidor sem divisão");
            }
            for i in lista {
                println!(
                    "{:>4}  {}  ({} contas, {} turmas)",
                    i.id, i.nome, i.contas, i.turmas
                );
            }
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("uso: gandr turmas instituicao <criar --nome N|listar> --config turmas.toml");
            ExitCode::from(64)
        }
    }
}

fn cmd_conta(args: &[String]) -> ExitCode {
    let resto = args.get(1..).unwrap_or_default();
    if args.first().map(String::as_str) != Some("excluir") {
        eprintln!("uso: gandr turmas conta excluir --config turmas.toml --email E");
        return ExitCode::from(64);
    }
    let config = match ler_config(resto, &["--email"]) {
        Ok(c) => c,
        Err(c) => return c,
    };
    let Some(email) = valor_de(resto, &["--email"]) else {
        eprintln!("erro: diga o --email da conta");
        return ExitCode::from(64);
    };
    let b = match abrir_banco(&config) {
        Ok(b) => b,
        Err(c) => return c,
    };
    let Some((conta, _)) = b.conta_por_email(email.trim()) else {
        eprintln!("erro: não há conta com o e-mail {}", email.trim());
        return ExitCode::from(1);
    };
    if let Err(e) = b.excluir_conta(conta.id) {
        eprintln!("erro: {e}");
        return ExitCode::from(1);
    }
    let respostas = config.entregas.as_ref().map_or(0, |pasta| {
        gandr_turmas::servidor::apagar_respostas(
            pasta,
            &gandr_turmas::turmas::usuario_da_conta(conta.id),
            &conta.nome,
        )
    });
    println!(
        "conta de {} excluída, com as entregas, as notas e {respostas} resposta(s) guardada(s)",
        conta.email
    );
    ExitCode::SUCCESS
}

/// O `turmas.toml` de exemplo com outro endereço público. Num endereço do
/// próprio computador (`localhost` ou `127.0.0.1`), o servidor escuta na
/// mesma porta, para o link que ele mostra abrir sem proxy no meio.
fn exemplo_com_endereco(endereco: &str) -> Result<String, String> {
    let endereco = endereco.trim().trim_end_matches('/');
    let resto = endereco
        .strip_prefix("http://")
        .or_else(|| endereco.strip_prefix("https://"))
        .ok_or_else(|| format!("o --endereco começa com http:// ou https://, como http://localhost:8080, não {endereco:?}"))?;
    if resto.is_empty() || resto.contains(['/', '"', ' ', '\\']) {
        return Err(format!(
            "o --endereco é só o começo do link, como http://localhost:8080, não {endereco:?}"
        ));
    }
    let mut texto = gandr_turmas::config::EXEMPLO.replacen(
        "endereco = \"https://gandr.escola.edu.br\"",
        &format!("endereco = \"{endereco}\""),
        1,
    );
    if let Some((maquina, porta)) = resto.rsplit_once(':') {
        if matches!(maquina, "localhost" | "127.0.0.1") && porta.parse::<u16>().is_ok() {
            texto = texto.replacen(
                "escutar = \"127.0.0.1:8080\"",
                &format!("escutar = \"127.0.0.1:{porta}\""),
                1,
            );
        }
    }
    Ok(texto)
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

/// `gandr turmas corrigir-um <exercicio.toml> <resposta.gandr>`: o processo
/// à parte que o servidor abre para corrigir uma entrega. Escreve na saída
/// um JSON com nota, máximo, resumo e detalhes.
fn cmd_corrigir_um(args: &[String]) -> ExitCode {
    let pos = posicionais(args, &[]);
    let [toml, resposta] = pos.as_slice() else {
        eprintln!("uso: gandr turmas corrigir-um <exercicio.toml> <resposta.gandr>");
        return ExitCode::from(64);
    };
    match banco::corrigir_arquivo(Path::new(toml), Path::new(resposta)) {
        Ok((nota, detalhes)) => {
            let j = gandr_turmas::json::Json::objeto()
                .com("nota", nota.nota)
                .com("maximo", nota.maximo)
                .com("resumo", nota.resumo)
                .com("detalhes", detalhes);
            println!("{}", j.escrever());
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
    let e = config.endereco.clone();
    let corretores = config.corretores;
    let local = ouvinte
        .local_addr()
        .map(|a| a.to_string())
        .unwrap_or(config.escutar.clone());
    subir(config, ouvinte, move |quantos| {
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
            quantos, corretores
        );
        let _ = out.flush();
    })
}

/// Lê os exercícios, chama `pronto` com quantos são e atende até o fim.
fn subir(config: Config, ouvinte: TcpListener, pronto: impl FnOnce(usize)) -> ExitCode {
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
    pronto(exercicios.quantos());
    let temporaria = exercicios.temporaria.clone();
    let mut exercicios = exercicios;
    if config.correcao.isolar {
        match std::env::current_exe() {
            Ok(programa) => exercicios.isolar(programa, config.correcao.clone()),
            Err(e) => {
                eprintln!("aviso: a correção fica no mesmo processo (não achei o gandr: {e})")
            }
        }
    }
    Servidor::novo(config, Box::new(exercicios)).escutar(ouvinte);
    let _ = std::fs::remove_dir_all(temporaria);
    ExitCode::SUCCESS
}
