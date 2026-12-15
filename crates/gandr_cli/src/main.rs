//! `gandr`: a linha de comando da linguagem Gandr.

use gandr_cli::{
    compilar_com, compilar_projeto, desmontar_proto, executar, executar_projeto, ler_do_disco,
    nova_vm, renderizar_no_projeto, Modulo, Projeto,
};
use gandr_diagnosticos::{
    explicacao_longa, renderizar_json, renderizar_terminal, titulo_do_codigo, Diagnostico, Estilo,
    Fonte, CODIGOS,
};
use gandr_semantica::Contexto;
use gandr_vm::{Captura, Terminal, Valor};
use std::io::{IsTerminal, Write};
use std::path::Path;
use std::process::ExitCode;

mod ajuda;
mod comandos;

const AJUDA: &str = "\
Gandr: linguagem de programação em português para o ensino de computação

Uso:
  gandr <arquivo.gandr> [args...]    executa o programa (args vão para sistema.argumentos())
  gandr executar <arquivo.gandr>     o mesmo, com opções:
        --entrada <arquivo>          lê a entrada de um arquivo em vez do teclado
        --passos <n>                 para o programa depois de n instruções
        --passo-a-passo              anda pela execução para frente e para trás,
                                     vendo a linha, as variáveis e a memória
  gandr rastrear <arquivo>           explica cada passo da execução em texto
        --json                       o rastro completo (pilha, montão, saída) em JSON
        --entrada <arquivo>          entrada do programa
        --max-passos <n>             grava no máximo n passos (padrão 10000)
  gandr formatar <arquivos ou pastas>  formata o código no estilo padrão
        --verificar                  só diz quais arquivos precisam de formatação
        --mostrar                    escreve o resultado na tela em vez de gravar
        --largura <n>                largura máxima da linha (padrão 100)
  gandr diagrama classes <arquivo>   diagrama de classes UML
  gandr diagrama fluxo <arquivo> [função]  fluxograma do programa ou de uma função
  gandr diagrama chamadas <arquivo>  árvore de chamadas de uma execução (recursão)
        --formato <f>                mermaid (padrão), plantuml, svg ou texto
        --saida <arquivo>            grava num arquivo em vez da tela
  gandr traduzir <arquivo>           traduz VisuAlg (.alg), Portugol Studio (.por)
                                     ou outra linguagem (.compat) para Gandr
                                     (esses arquivos também rodam direto com gandr)
  gandr testar [arquivos ou pastas]  roda os testes (arquivos *.teste.gandr)
        --filtro <texto>             só os testes cujo nome contém o texto
        --formato <f>                texto (padrão), tap, junit ou json
        --saida <arquivo>            grava o resultado num arquivo
        --cobertura                  cobertura por linha (e cobertura.lcov)
        --lcov <arquivo>             grava a cobertura LCOV neste arquivo
  gandr exercicio novo <pasta>       cria um exercício de exemplo
  gandr exercicio empacotar <exercicio.toml>  gera o JSON do exercício (sem os
                                     testes ocultos) para o editor web
  gandr corrigir <exercicio.toml> <respostas/>  corrige as respostas da turma:
                                     notas.csv e um relatório por aluno
        --saida <pasta>              onde gravar (padrão: correcao/ ao lado)
        --formato <f>                também grava junit ou tap
        --similaridade[=<x>]         pares de respostas parecidas (similaridade.csv)
  gandr verificar <arquivo.gandr>    só verifica (sintaxe e tipos), sem executar
        --json                       diagnósticos em JSON, para editores
  gandr bytecode <arquivo.gandr>     mostra o bytecode que a máquina virtual executa
  gandr cst <arquivo.gandr>          mostra a árvore sintática concreta (com espaços
                                     e comentários), para depuração
  gandr explicar <código>            explica um erro, por exemplo: gandr explicar E2001
  gandr explicar --todos             lista todos os códigos de erro
  gandr ajuda <nome> [arquivo]       explica uma palavra-chave, tipo, função, método
                                     (texto.dividir), módulo ou classe do arquivo
  gandr repl                         modo interativo (também: gandr sem argumentos)
  gandr lsp                          servidor de linguagem (LSP) para editores, pela
                                     entrada e saída padrão
  gandr dap                          depurador (DAP) para editores, pela entrada e
                                     saída padrão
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
        eprintln!(
            "erro: não consegui abrir {caminho:?}: {}",
            gandr_diagnosticos::erro_sistema(&e)
        );
        ExitCode::from(66)
    })
}

fn mostrar_projeto(diags: &[Diagnostico], modulos: &[Modulo]) {
    let e = estilo();
    let mut err = std::io::stderr().lock();
    for d in diags {
        let _ = writeln!(err, "{}", renderizar_no_projeto(d, modulos, e));
    }
}

/// Lê, verifica e compila o arquivo e o que ele importa.
fn carregar(arquivo: &str) -> Result<Projeto, ExitCode> {
    let texto = ler_arquivo(arquivo)?.replace("\r\n", "\n");
    let texto = comandos::texto_gandr(arquivo, texto)?;
    match compilar_projeto(Path::new(arquivo), arquivo, &texto, &ler_do_disco) {
        Ok(p) => Ok(p),
        Err((modulos, d)) => {
            mostrar_projeto(&d, &modulos);
            resumo(&d);
            Err(ExitCode::from(1))
        }
    }
}

fn cmd_executar(args: &[String]) -> ExitCode {
    let mut arquivo = None;
    let mut entrada = None;
    let mut passos = None;
    let mut passo_a_passo = false;
    let mut argumentos = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--entrada" if arquivo.is_none() || argumentos.is_empty() => {
                i += 1;
                entrada = args.get(i).cloned();
            }
            "--passos" if arquivo.is_none() || argumentos.is_empty() => {
                i += 1;
                passos = args.get(i).and_then(|s| s.parse::<u64>().ok());
                if passos.is_none() {
                    eprintln!("erro: --passos precisa de um número");
                    return ExitCode::from(64);
                }
            }
            "--passo-a-passo" if arquivo.is_none() || argumentos.is_empty() => {
                passo_a_passo = true;
            }
            a if arquivo.is_none() => arquivo = Some(a.to_string()),
            a => argumentos.push(a.to_string()),
        }
        i += 1;
    }
    let Some(arquivo) = arquivo else {
        eprintln!("erro: diga qual arquivo executar, por exemplo: gandr ola.gandr");
        return ExitCode::from(64);
    };
    if passo_a_passo {
        return comandos::passo_a_passo(&arquivo, args);
    }
    let p = match carregar(&arquivo) {
        Ok(p) => p,
        Err(c) => return c,
    };
    mostrar_projeto(&p.avisos, &p.modulos);
    let ambiente: Box<dyn gandr_vm::Ambiente> = match entrada {
        Some(caminho) => match ler_arquivo(&caminho) {
            Ok(t) => {
                let cap = Captura::com_entrada(&t);
                let saida = cap.saida.clone();
                let mut vm = nova_vm(Box::new(cap));
                vm.limite_passos = passos;
                vm.argumentos = argumentos;
                let r = executar_projeto(&mut vm, &p);
                drop(vm);
                print!("{}", saida.borrow());
                let _ = std::io::stdout().flush();
                return terminar(r, &p.modulos);
            }
            Err(c) => return c,
        },
        None => Box::new(Terminal::default()),
    };
    let mut vm = nova_vm(ambiente);
    vm.limite_passos = passos;
    vm.argumentos = argumentos;
    let r = executar_projeto(&mut vm, &p);
    drop(vm);
    terminar(r, &p.modulos)
}

fn terminar(r: Result<(), gandr_vm::ErroExec>, modulos: &[Modulo]) -> ExitCode {
    let _ = std::io::stdout().flush();
    match r {
        Ok(_) => ExitCode::SUCCESS,
        // sistema.sair(código)
        Err(e) if e.codigo == "E0000" => {
            ExitCode::from(e.mensagem.parse::<i64>().unwrap_or(0).clamp(0, 255) as u8)
        }
        Err(e) => {
            mostrar_projeto(&[e.para_diagnostico()], modulos);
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
        Ok(t) => t.replace("\r\n", "\n"),
        Err(c) => return c,
    };
    let fonte = Fonte::new(arquivo.clone(), texto.clone());
    let (diags, modulos, ok) =
        match compilar_projeto(Path::new(arquivo), arquivo, &texto, &ler_do_disco) {
            Ok(p) => (p.avisos, p.modulos, true),
            Err((m, d)) => (d, m, false),
        };
    if json {
        println!("{}", renderizar_json(&diags, &fonte));
    } else {
        mostrar_projeto(&diags, &modulos);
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
    let p = match carregar(arquivo) {
        Ok(p) => p,
        Err(c) => return c,
    };
    for (m, proto) in p.modulos.iter().zip(&p.protos) {
        if p.modulos.len() > 1 {
            println!("== {} ==", m.fonte.nome);
        }
        print!("{}", desmontar_proto(proto));
    }
    ExitCode::SUCCESS
}

fn cmd_cst(args: &[String]) -> ExitCode {
    let Some(arquivo) = args.first() else {
        eprintln!("erro: diga qual arquivo mostrar");
        return ExitCode::from(64);
    };
    let texto = match ler_arquivo(arquivo) {
        Ok(t) => t,
        Err(c) => return c,
    };
    let (cst, diags) = gandr_sintaxe::analisar_cst(&texto);
    print!("{}", cst.despejar());
    mostrar(&diags, &Fonte::new(arquivo.as_str(), texto.as_str()));
    if diags.iter().any(|d| d.eh_erro()) {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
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

/// Pilha da linha que executa os comandos: grande para que funções da
/// biblioteca que chamam de volta funções do programa (`mapear`, `ordenar`,
/// `paraTexto`) possam se aninhar até o limite de chamadas da linguagem. O
/// sistema só reserva de verdade a parte usada.
const PILHA_PRINCIPAL: usize = 512 * 1024 * 1024;

fn main() -> ExitCode {
    gandr_cli::panico::instalar();
    let linha = std::thread::Builder::new()
        .name("gandr".into())
        .stack_size(PILHA_PRINCIPAL)
        .spawn(|| {
            gandr_vm::memoria::definir_orcamento_pilha(PILHA_PRINCIPAL - 16 * 1024 * 1024);
            principal()
        });
    match linha {
        Ok(l) => l.join().unwrap_or(ExitCode::from(70)),
        // Sem memória para a linha grande: segue na principal, com o orçamento padrão.
        Err(_) => principal(),
    }
}

fn principal() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None | Some("repl") => cmd_repl(),
        Some("executar") => cmd_executar(&args[1..]),
        // Comando interno, sem documentação: provoca um defeito para os testes
        // conferirem a mensagem do E3099 e o código de saída.
        Some("--interno-defeito") => panic!("defeito provocado de propósito"),
        Some("verificar") => cmd_verificar(&args[1..]),
        Some("bytecode") | Some("ver-bytecode") => cmd_bytecode(&args[1..]),
        Some("cst") => cmd_cst(&args[1..]),
        Some("explicar") => cmd_explicar(&args[1..]),
        Some("traduzir") => comandos::cmd_traduzir(&args[1..]),
        Some("formatar") => comandos::cmd_formatar(&args[1..]),
        Some("diagrama") => comandos::cmd_diagrama(&args[1..]),
        Some("rastrear") => comandos::cmd_rastrear(&args[1..]),
        Some("testar") => comandos::cmd_testar(&args[1..]),
        Some("exercicio") | Some("exercício") => comandos::cmd_exercicio(&args[1..]),
        Some("corrigir") => comandos::cmd_corrigir(&args[1..]),
        Some("lsp") => comandos::lsp::cmd_lsp(&args[1..]),
        Some("dap") => comandos::dap::cmd_dap(&args[1..]),
        Some("--versão") | Some("--versao") | Some("-V") => {
            println!("gandr {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Some("ajuda") if args.len() > 1 => ajuda::cmd_ajuda(&args[1..]),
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
