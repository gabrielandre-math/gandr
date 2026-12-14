//! `gandr`: a linha de comando da linguagem Gandr.

use gandr_cli::{compilar, compilar_com, desmontar, executar, nova_vm};
use gandr_diagnosticos::{
    explicacao_longa, renderizar_json, renderizar_terminal, titulo_do_codigo, Diagnostico, Estilo,
    Fonte, CODIGOS,
};
use gandr_semantica::Contexto;
use gandr_vm::{Captura, Terminal, Valor};
use std::io::{IsTerminal, Write};
use std::process::ExitCode;

const AJUDA: &str = "\
Gandr: linguagem de programação em português para o ensino de computação

Uso:
  gandr <arquivo.gandr>              executa o programa
  gandr executar <arquivo.gandr>     o mesmo, com opções:
        --entrada <arquivo>          lê a entrada de um arquivo em vez do teclado
        --passos <n>                 para o programa depois de n instruções
  gandr verificar <arquivo.gandr>    só verifica (sintaxe e tipos), sem executar
        --json                       diagnósticos em JSON, para editores
  gandr bytecode <arquivo.gandr>     mostra o bytecode que a máquina virtual executa
  gandr explicar <código>            explica um erro, por exemplo: gandr explicar E2001
  gandr explicar --todos             lista todos os códigos de erro
  gandr repl                         modo interativo (também: gandr sem argumentos)
  gandr --versão                     mostra a versão
";

fn estilo() -> Estilo {
    if std::env::var_os("NO_COLOR").is_none() && std::io::stderr().is_terminal() {
        Estilo::Colorido
    } else {
        Estilo::Simples
    }
}

fn mostrar(diags: &[Diagnostico], fonte: &Fonte) {
    let e = estilo();
    let mut err = std::io::stderr().lock();
    for d in diags {
        let _ = writeln!(err, "{}", renderizar_terminal(d, fonte, e));
    }
}

fn resumo(diags: &[Diagnostico]) {
    let erros = diags.iter().filter(|d| d.eh_erro()).count();
    if erros > 0 {
        let s = if erros == 1 {
            "1 erro encontrado".to_string()
        } else {
            format!("{erros} erros encontrados")
        };
        eprintln!("{s}; o programa não foi executado.");
    }
}

fn ler_arquivo(caminho: &str) -> Result<String, ExitCode> {
    std::fs::read_to_string(caminho).map_err(|e| {
        eprintln!("erro: não consegui abrir {caminho:?}: {e}");
        ExitCode::from(66)
    })
}

fn cmd_executar(args: &[String]) -> ExitCode {
    let mut arquivo = None;
    let mut entrada = None;
    let mut passos = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--entrada" => {
                i += 1;
                entrada = args.get(i).cloned();
            }
            "--passos" => {
                i += 1;
                passos = args.get(i).and_then(|s| s.parse::<u64>().ok());
                if passos.is_none() {
                    eprintln!("erro: --passos precisa de um número");
                    return ExitCode::from(64);
                }
            }
            a if arquivo.is_none() => arquivo = Some(a.to_string()),
            a => {
                eprintln!("erro: argumento inesperado {a:?}");
                return ExitCode::from(64);
            }
        }
        i += 1;
    }
    let Some(arquivo) = arquivo else {
        eprintln!("erro: diga qual arquivo executar, por exemplo: gandr ola.gandr");
        return ExitCode::from(64);
    };
    let texto = match ler_arquivo(&arquivo) {
        Ok(t) => t,
        Err(c) => return c,
    };
    let fonte = Fonte::new(arquivo.clone(), texto.clone());
    let c = match compilar(&texto) {
        Ok(c) => c,
        Err(d) => {
            mostrar(&d, &fonte);
            resumo(&d);
            return ExitCode::from(1);
        }
    };
    mostrar(&c.avisos, &fonte);
    let ambiente: Box<dyn gandr_vm::Ambiente> = match entrada {
        Some(caminho) => match ler_arquivo(&caminho) {
            Ok(t) => {
                let cap = Captura::com_entrada(&t);
                let saida = cap.saida.clone();
                let mut vm = nova_vm(Box::new(cap));
                vm.limite_passos = passos;
                let r = executar(&mut vm, &c);
                drop(vm);
                print!("{}", saida.borrow());
                let _ = std::io::stdout().flush();
                return terminar(r, &fonte);
            }
            Err(c) => return c,
        },
        None => Box::new(Terminal::default()),
    };
    let mut vm = nova_vm(ambiente);
    vm.limite_passos = passos;
    let r = executar(&mut vm, &c);
    drop(vm);
    terminar(r, &fonte)
}

fn terminar(r: Result<Valor, gandr_vm::ErroExec>, fonte: &Fonte) -> ExitCode {
    match r {
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => {
            let _ = std::io::stdout().flush();
            mostrar(&[e.para_diagnostico()], fonte);
            ExitCode::from(2)
        }
    }
}

fn cmd_verificar(args: &[String]) -> ExitCode {
    let json = args.iter().any(|a| a == "--json");
    let Some(arquivo) = args.iter().find(|a| !a.starts_with("--")) else {
        eprintln!("erro: diga qual arquivo verificar");
        return ExitCode::from(64);
    };
    let texto = match ler_arquivo(arquivo) {
        Ok(t) => t,
        Err(c) => return c,
    };
    let fonte = Fonte::new(arquivo.clone(), texto.clone());
    let (diags, ok) = match compilar(&texto) {
        Ok(c) => (c.avisos, true),
        Err(d) => (d, false),
    };
    if json {
        println!("{}", renderizar_json(&diags, &fonte));
    } else {
        mostrar(&diags, &fonte);
        if ok {
            let avisos = diags.len();
            if avisos == 0 {
                eprintln!("{arquivo}: nenhum problema encontrado.");
            } else {
                eprintln!(
                    "{arquivo}: sem erros ({avisos} {}).",
                    if avisos == 1 { "aviso" } else { "avisos" }
                );
            }
        } else {
            resumo(&diags);
        }
    }
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

fn cmd_bytecode(args: &[String]) -> ExitCode {
    let Some(arquivo) = args.first() else {
        eprintln!("erro: diga qual arquivo mostrar");
        return ExitCode::from(64);
    };
    let texto = match ler_arquivo(arquivo) {
        Ok(t) => t,
        Err(c) => return c,
    };
    match compilar(&texto) {
        Ok(c) => {
            print!("{}", desmontar(&c));
            ExitCode::SUCCESS
        }
        Err(d) => {
            mostrar(&d, &Fonte::new(arquivo.clone(), texto));
            resumo(&d);
            ExitCode::from(1)
        }
    }
}

fn cmd_explicar(args: &[String]) -> ExitCode {
    match args.first().map(String::as_str) {
        None | Some("--todos") => {
            for (codigo, titulo) in CODIGOS.iter().map(|e| (e.codigo, e.titulo)) {
                println!("{codigo}  {titulo}");
            }
            ExitCode::SUCCESS
        }
        Some(c) => {
            let c = c.to_uppercase();
            match (titulo_do_codigo(&c), explicacao_longa(&c)) {
                (Some(t), Some(e)) => {
                    println!("{c}: {t}\n\n{e}");
                    ExitCode::SUCCESS
                }
                _ => {
                    eprintln!(
                        "erro: não conheço o código {c}. Veja a lista com: gandr explicar --todos"
                    );
                    ExitCode::from(64)
                }
            }
        }
    }
}

/// Conta chaves e parênteses abertos, ignorando textos e comentários.
fn aberturas(t: &str) -> i32 {
    let mut n = 0;
    let mut chars = t.chars().peekable();
    let mut em_texto: Option<char> = None;
    while let Some(c) = chars.next() {
        if let Some(q) = em_texto {
            if c == '\\' {
                chars.next();
            } else if c == q {
                em_texto = None;
            }
            continue;
        }
        match c {
            '"' | '\'' => em_texto = Some(c),
            '/' if chars.peek() == Some(&'/') => {
                for c in chars.by_ref() {
                    if c == '\n' {
                        break;
                    }
                }
            }
            '{' | '(' | '[' => n += 1,
            '}' | ')' | ']' => n -= 1,
            _ => {}
        }
    }
    n
}

fn exibir_repl(v: &Valor, vm: &gandr_vm::Vm) -> String {
    match v {
        Valor::Texto(t) => format!("{:?}", &**t),
        Valor::Caractere(c) => format!("'{c}'"),
        v => vm.exibir(v),
    }
}

fn cmd_repl() -> ExitCode {
    println!(
        "Gandr {} (modo interativo). Digite :ajuda para os comandos, :sair para sair.",
        env!("CARGO_PKG_VERSION")
    );
    let mut ctx = Contexto::new();
    ctx.modo_repl = true;
    let mut vm = nova_vm(Box::new(Terminal::default()));
    let mut proximo_id = 0u32;
    let stdin = std::io::stdin();
    let ler = || {
        let mut l = String::new();
        match stdin.read_line(&mut l) {
            Ok(0) | Err(_) => None,
            Ok(_) => Some(l.trim_end_matches(['\n', '\r']).to_string()),
        }
    };
    loop {
        print!(">> ");
        let _ = std::io::stdout().flush();
        let Some(mut texto) = ler() else { break };
        while aberturas(&texto) > 0 {
            print!(".. ");
            let _ = std::io::stdout().flush();
            match ler() {
                Some(l) => {
                    texto.push('\n');
                    texto.push_str(&l);
                }
                _ => break,
            }
        }
        match texto.trim() {
            "" => continue,
            ":sair" | ":q" => break,
            ":ajuda" => {
                println!("Escreva declarações e expressões; o valor de uma expressão aparece logo abaixo.");
                println!("Blocos com {{ continuam na linha seguinte até fechar.");
                println!(":sair   sai do modo interativo");
                println!(":limpar esquece tudo o que foi declarado");
                continue;
            }
            ":limpar" => {
                ctx = Contexto::new();
                ctx.modo_repl = true;
                vm = nova_vm(Box::new(Terminal::default()));
                continue;
            }
            _ => {}
        }
        let fonte = Fonte::new("<repl>", texto.clone());
        match compilar_com(&texto, &mut ctx, proximo_id, true) {
            Err(d) => {
                proximo_id += 1_000_000;
                mostrar(&d, &fonte);
            }
            Ok((c, prox)) => {
                proximo_id = prox;
                mostrar(&c.avisos, &fonte);
                match executar(&mut vm, &c) {
                    Ok(Valor::Nulo) => vm.ambiente.descarregar(),
                    Ok(v) => {
                        let s = exibir_repl(&v, &vm);
                        vm.escrever(&format!("{s}\n"));
                        vm.ambiente.descarregar();
                    }
                    Err(e) => {
                        vm.ambiente.descarregar();
                        mostrar(&[e.para_diagnostico()], &fonte);
                    }
                }
            }
        }
    }
    println!();
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None | Some("repl") => cmd_repl(),
        Some("executar") => cmd_executar(&args[1..]),
        Some("verificar") => cmd_verificar(&args[1..]),
        Some("bytecode") | Some("ver-bytecode") => cmd_bytecode(&args[1..]),
        Some("explicar") => cmd_explicar(&args[1..]),
        Some("--versão") | Some("--versao") | Some("-V") => {
            println!("gandr {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Some("ajuda") | Some("--ajuda") | Some("-h") | Some("--help") => {
            print!("{AJUDA}");
            ExitCode::SUCCESS
        }
        Some(a) if a.starts_with('-') => {
            eprintln!("erro: opção desconhecida {a:?}\n");
            eprint!("{AJUDA}");
            ExitCode::from(64)
        }
        Some(_) => cmd_executar(&args),
    }
}
