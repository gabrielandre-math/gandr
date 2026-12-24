//! Comandos da fase 3: traduzir, formatar, diagrama, rastrear e passo a passo.

pub mod compilar;
mod compilar_c;
pub mod dap;
pub mod depurar;
pub mod desenhar;
pub mod documentar;
pub mod livro;
pub mod lsp;
pub mod migrar;
pub mod novo;
pub mod pacotes;
pub mod similaridade;
mod traduzir;
pub mod turmas;

use std::io::{BufRead, IsTerminal, Write};
use std::path::Path;
use std::process::ExitCode;

use gandr_cli::chamadas::arvore_de_chamadas;
use gandr_cli::dialeto::Dialetal;
use gandr_cli::rastreio::{localizar, rastrear, rastro_json, OpcoesRastreio};
use gandr_cli::viagem::{gravar, OpcoesViagem, Viagem};
use gandr_cli::Projeto;
use gandr_diagnosticos::{renderizar_terminal, Diagnostico, Fonte};
use gandr_dialetos::{dialeto_do_arquivo, traduzir, Dialeto};

use crate::{carregar, estilo, ler_arquivo, resumo};

mod ensino;
pub use ensino::{cmd_corrigir, cmd_exercicio, cmd_testar};

thread_local! {
    /// O programa de dialeto carregado por este comando, para mostrar os erros
    /// dele no arquivo original.
    static DIALETO: std::cell::RefCell<Option<Dialetal>> = const { std::cell::RefCell::new(None) };
}

/// Um diagnóstico do programa de dialeto carregado, mostrado no arquivo
/// original (`None` se não há dialeto ou o erro é de outro arquivo).
pub fn no_dialeto(d: &Diagnostico, e: gandr_diagnosticos::Estilo) -> Option<String> {
    DIALETO.with(|x| {
        let x = x.borrow();
        let dt = x.as_ref()?;
        let s = d.span_principal()?;
        dt.contem(s).then(|| dt.renderizar(d, e))
    })
}

/// Os diagnósticos levados para o arquivo original, se o programa é de dialeto.
pub fn para_o_original(diags: &[Diagnostico]) -> Option<(Vec<Diagnostico>, Fonte)> {
    DIALETO.with(|x| {
        let x = x.borrow();
        let dt = x.as_ref()?;
        Some((
            diags.iter().map(|d| dt.no_original(d)).collect(),
            Fonte::new(dt.nome.as_str(), dt.original.as_str()),
        ))
    })
}

/// Se o arquivo é de um dialeto (pela diretiva `#dialeto` ou pela extensão:
/// `.alg`, `.por`, `.delegua`, `.pitu`, `.poti`...), devolve o código Gandr
/// traduzido; senão, o próprio texto. Erros de tradução são
/// mostrados no arquivo original, e os erros seguintes (de tipos e de
/// execução) também, por [`no_dialeto`].
pub fn texto_gandr(arquivo: &str, texto: String) -> Result<String, ExitCode> {
    texto_gandr_no(arquivo, texto, None)
}

/// Como [`texto_gandr`], com o dialeto escolhido (`--de`) valendo mais que o
/// arquivo.
pub fn texto_gandr_no(
    arquivo: &str,
    texto: String,
    escolhido: Option<Dialeto>,
) -> Result<String, ExitCode> {
    let diretiva_ruim = gandr_dialetos::erro_da_diretiva(&texto);
    let Some(d) = escolhido
        .or_else(|| dialeto_do_arquivo(arquivo, &texto))
        .or(diretiva_ruim.as_ref().map(|_| Dialeto::Delegua))
    else {
        return Ok(texto);
    };
    let t = traduzir(d, arquivo, &texto);
    DIALETO.with(|x| *x.borrow_mut() = Some(Dialetal::de(arquivo, &texto, &t)));
    if !t.diagnosticos.is_empty() {
        let fonte = Fonte::new(arquivo, texto.as_str());
        let e = estilo();
        let mut err = std::io::stderr().lock();
        for diag in &t.diagnosticos {
            let _ = writeln!(err, "{}", renderizar_terminal(diag, &fonte, e));
        }
    }
    if t.tem_erros() {
        resumo(&t.diagnosticos);
        return Err(ExitCode::from(1));
    }
    Ok(t.codigo)
}

pub fn cmd_traduzir(args: &[String]) -> ExitCode {
    if args.iter().any(|a| a == "--para") {
        return traduzir::cmd_traduzir_para(args);
    }
    let mut arquivo = None;
    let mut escolhido = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--de" => {
                i += 1;
                let Some(nome) = args.get(i) else {
                    eprintln!(
                        "erro: --de precisa do nome do dialeto: {}",
                        Dialeto::TODOS.map(|d| d.chave()).join(", ")
                    );
                    return ExitCode::from(64);
                };
                match Dialeto::pelo_nome(nome) {
                    Some(d) => escolhido = Some(d),
                    None => {
                        eprintln!(
                            "erro: o dialeto {nome:?} não existe; os dialetos são: {}",
                            Dialeto::TODOS.map(|d| d.chave()).join(", ")
                        );
                        return ExitCode::from(64);
                    }
                }
            }
            "--saida" | "--saída" => i += 1,
            a if a.starts_with("--") => {}
            a => {
                if arquivo.is_none() {
                    arquivo = Some(a.to_string());
                }
            }
        }
        i += 1;
    }
    let Some(arquivo) = arquivo else {
        eprintln!("erro: diga qual arquivo traduzir, por exemplo: gandr traduzir programa.alg");
        return ExitCode::from(64);
    };
    let texto = match ler_arquivo(&arquivo) {
        Ok(t) => t.replace("\r\n", "\n"),
        Err(c) => return c,
    };
    if escolhido.is_none()
        && dialeto_do_arquivo(&arquivo, &texto).is_none()
        && gandr_dialetos::erro_da_diretiva(&texto).is_none()
    {
        eprintln!(
            "erro: {arquivo:?} não é de um dialeto conhecido; use --de <dialeto>, a diretiva #dialeto no topo do arquivo ou uma destas extensões: {}",
            Dialeto::lista_para_ajuda()
        );
        return ExitCode::from(64);
    }
    let codigo = match texto_gandr_no(&arquivo, texto, escolhido) {
        Ok(c) => c,
        Err(c) => return c,
    };
    match args.iter().position(|a| a == "--saida" || a == "--saída") {
        Some(i) => {
            let Some(destino) = args.get(i + 1) else {
                eprintln!("erro: --saida precisa de um caminho");
                return ExitCode::from(64);
            };
            if let Err(e) = std::fs::write(destino, &codigo) {
                eprintln!(
                    "erro: não consegui gravar {destino:?}: {}",
                    gandr_diagnosticos::erro_sistema(&e)
                );
                return ExitCode::from(73);
            }
            eprintln!("traduzido para {destino}");
        }
        None => print!("{codigo}"),
    }
    ExitCode::SUCCESS
}

pub fn cmd_formatar(args: &[String]) -> ExitCode {
    let verificar = args.iter().any(|a| a == "--verificar");
    let para_saida = args.iter().any(|a| a == "--mostrar" || a == "-");
    let mut largura = 100;
    let mut arquivos = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--largura" => {
                i += 1;
                match args.get(i).and_then(|s| s.parse::<usize>().ok()) {
                    Some(n) => largura = n,
                    None => {
                        eprintln!("erro: --largura precisa de um número");
                        return ExitCode::from(64);
                    }
                }
            }
            a if a.starts_with('-') => {}
            a => arquivos.push(a.to_string()),
        }
        i += 1;
    }
    if arquivos.is_empty() {
        eprintln!("erro: diga quais arquivos formatar, por exemplo: gandr formatar programa.gandr");
        return ExitCode::from(64);
    }
    let mut lista = Vec::new();
    for a in &arquivos {
        coletar(Path::new(a), &mut lista);
    }
    let opcoes = gandr_formatador::Opcoes {
        largura,
        ..Default::default()
    };
    let mut fora = 0;
    let mut erros = 0;
    for caminho in &lista {
        let nome = caminho.to_string_lossy().to_string();
        let texto = match ler_arquivo(&nome) {
            Ok(t) => t,
            Err(c) => return c,
        };
        match gandr_formatador::formatar_com(&texto, &opcoes) {
            Err(diags) => {
                erros += 1;
                let fonte = Fonte::new(nome.as_str(), texto.as_str());
                for d in &diags {
                    eprintln!("{}", renderizar_terminal(d, &fonte, estilo()));
                }
            }
            Ok(novo) => {
                if para_saida {
                    print!("{novo}");
                } else if novo != texto.replace("\r\n", "\n") {
                    fora += 1;
                    if verificar {
                        println!("precisa formatar: {nome}");
                    } else if let Err(e) = std::fs::write(caminho, &novo) {
                        eprintln!(
                            "erro: não consegui gravar {nome:?}: {}",
                            gandr_diagnosticos::erro_sistema(&e)
                        );
                        return ExitCode::from(73);
                    } else {
                        println!("formatado: {nome}");
                    }
                }
            }
        }
    }
    if erros > 0 {
        return ExitCode::from(1);
    }
    if verificar && fora > 0 {
        println!(
            "{fora} arquivo{} precisa{} de formatação (rode gandr formatar sem --verificar)",
            if fora == 1 { "" } else { "s" },
            if fora == 1 { "" } else { "m" }
        );
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}

fn coletar(p: &Path, saida: &mut Vec<std::path::PathBuf>) {
    if p.is_dir() {
        let mut filhos: Vec<_> = std::fs::read_dir(p)
            .map(|r| r.flatten().map(|e| e.path()).collect())
            .unwrap_or_default();
        filhos.sort();
        for f in filhos {
            if f.is_dir() || f.extension().is_some_and(|e| e == "gandr") {
                coletar(&f, saida);
            }
        }
    } else {
        saida.push(p.to_path_buf());
    }
}

pub(crate) fn valor_de(args: &[String], nomes: &[&str]) -> Option<String> {
    args.iter()
        .position(|a| nomes.contains(&a.as_str()))
        .and_then(|i| args.get(i + 1).cloned())
}

/// Argumentos que não são opções nem valores de opções.
pub(crate) fn posicionais(args: &[String], com_valor: &[&str]) -> Vec<String> {
    let mut v = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        if com_valor.contains(&a) {
            i += 2;
            continue;
        }
        if !a.starts_with("--") {
            v.push(a.to_string());
        }
        i += 1;
    }
    v
}

pub fn cmd_diagrama(args: &[String]) -> ExitCode {
    const USO: &str = "uso: gandr diagrama <tipo> <arquivo> [foco] [--formato mermaid|plantuml|svg|json|texto] [--saida arquivo] [--entrada arquivo]\n\ntipos: classes, fluxo, chamadas e os 14 da UML 2.5 (objetos, pacotes, componentes, estrutura, implantacao, perfil, casos_de_uso, atividade, estados, sequencia, comunicacao, visao_geral, tempo)";
    let com_valor = ["--formato", "--saida", "--saída", "--entrada"];
    let pos = posicionais(args, &com_valor);
    let (Some(tipo), Some(arquivo)) = (pos.first(), pos.get(1)) else {
        eprintln!("{USO}");
        return ExitCode::from(64);
    };
    // Os diagramas da UML que não têm Mermaid saem em SVG quando ninguém pede formato.
    let padrao = match gandr_diagramas::uml::Tipo::de_id(tipo) {
        Some(
            gandr_diagramas::uml::Tipo::Classes
            | gandr_diagramas::uml::Tipo::Sequencia
            | gandr_diagramas::uml::Tipo::Estados,
        )
        | None => "mermaid",
        Some(_) if tipo == "fluxo" => "mermaid",
        Some(_) => "svg",
    };
    let formato = valor_de(args, &["--formato"]).unwrap_or_else(|| padrao.into());
    let texto = match ler_arquivo(arquivo) {
        Ok(t) => t.replace("\r\n", "\n"),
        Err(c) => return c,
    };
    let texto = match texto_gandr(arquivo, texto) {
        Ok(t) => t,
        Err(c) => return c,
    };
    let uml = gandr_diagramas::uml::Tipo::de_id(tipo).filter(|t| {
        *t != gandr_diagramas::uml::Tipo::Classes || formato == "json" || formato == "svg"
    });
    let saida = match tipo.as_str() {
        _ if uml.is_some() && tipo != "fluxo" => {
            let p = match carregar_texto(arquivo, &texto) {
                Ok(p) => p,
                Err(c) => return c,
            };
            let entrada = match valor_de(args, &["--entrada"]) {
                Some(c) => match ler_arquivo(&c) {
                    Ok(t) => t,
                    Err(e) => return e,
                },
                None => String::new(),
            };
            let pedido = gandr_cli::uml::Pedido {
                foco: pos.get(2).cloned(),
                entrada,
                maximo: 0,
            };
            let tipo_uml = uml.unwrap();
            let d = match gandr_cli::uml::gerar(&p, tipo_uml, &pedido) {
                Ok(d) => d,
                Err(e) => {
                    eprintln!("erro: {e}");
                    return ExitCode::from(1);
                }
            };
            for a in &d.avisos {
                eprintln!("aviso: {a}");
            }
            match formato.as_str() {
                "json" => d.json(),
                "svg" => gandr_diagramas::uml::desenhar(&d, true),
                "mermaid" if tipo_uml == gandr_diagramas::uml::Tipo::Sequencia => {
                    gandr_cli::uml::sequencia_mermaid(&d)
                }
                "mermaid" if tipo_uml == gandr_diagramas::uml::Tipo::Estados => {
                    gandr_cli::uml::estados_mermaid(&d)
                }
                f => {
                    eprintln!(
                        "erro: o {} sai em svg ou json{}, não {f:?}",
                        tipo_uml.nome().to_lowercase(),
                        if matches!(
                            tipo_uml,
                            gandr_diagramas::uml::Tipo::Sequencia
                                | gandr_diagramas::uml::Tipo::Estados
                        ) {
                            " ou mermaid"
                        } else {
                            ""
                        }
                    );
                    return ExitCode::from(64);
                }
            }
        }
        "classes" | "fluxo" | "fluxograma" => {
            let Some(f) = gandr_diagramas::Formato::de_nome(&formato) else {
                eprintln!("erro: formato desconhecido {formato:?} (use mermaid, plantuml ou svg)");
                return ExitCode::from(64);
            };
            let r = gandr_sintaxe::analisar(&texto);
            if r.diagnosticos.iter().any(|d| d.eh_erro()) {
                let fonte = Fonte::new(arquivo.as_str(), texto.as_str());
                for d in &r.diagnosticos {
                    eprintln!("{}", renderizar_terminal(d, &fonte, estilo()));
                }
                return ExitCode::from(1);
            }
            if tipo == "classes" {
                gandr_diagramas::diagrama_classes(&r.programa, f)
            } else {
                match gandr_diagramas::fluxograma(&r.programa, pos.get(2).map(|s| s.as_str()), f) {
                    Ok(s) => s,
                    Err(e) => {
                        eprintln!("erro: {e}");
                        return ExitCode::from(1);
                    }
                }
            }
        }
        "chamadas" | "recursão" | "recursao" => {
            let p = match carregar_texto(arquivo, &texto) {
                Ok(p) => p,
                Err(c) => return c,
            };
            let entrada = match valor_de(args, &["--entrada"]) {
                Some(c) => match ler_arquivo(&c) {
                    Ok(t) => t,
                    Err(e) => return e,
                },
                None => String::new(),
            };
            match arvore_de_chamadas(&p, &entrada, 400) {
                Err(e) => {
                    eprintln!("erro: o programa parou com um erro: {e}");
                    return ExitCode::from(2);
                }
                Ok(a) => {
                    match formato.as_str() {
                        "mermaid" => a.mermaid(),
                        "svg" => a.svg(),
                        "texto" => a.texto(),
                        f => {
                            eprintln!("erro: a árvore de chamadas sai em mermaid, svg ou texto, não {f:?}");
                            return ExitCode::from(64);
                        }
                    }
                }
            }
        }
        t => {
            eprintln!("erro: tipo de diagrama desconhecido {t:?}\n{USO}");
            return ExitCode::from(64);
        }
    };
    match valor_de(args, &["--saida", "--saída"]) {
        Some(destino) => {
            if let Err(e) = std::fs::write(&destino, saida) {
                eprintln!(
                    "erro: não consegui gravar {destino:?}: {}",
                    gandr_diagnosticos::erro_sistema(&e)
                );
                return ExitCode::from(73);
            }
            eprintln!("diagrama gravado em {destino}");
        }
        None => print!("{saida}"),
    }
    ExitCode::SUCCESS
}

fn carregar_texto(arquivo: &str, texto: &str) -> Result<Projeto, ExitCode> {
    match gandr_cli::compilar_projeto(Path::new(arquivo), arquivo, texto, &gandr_cli::ler_do_disco)
    {
        Ok(p) => Ok(p),
        Err((modulos, d)) => {
            crate::mostrar_projeto(&d, &modulos);
            resumo(&d);
            Err(ExitCode::from(1))
        }
    }
}

/// Entrada do programa: `--entrada arquivo`, ou digitada antes do passo a
/// passo se o programa usa `leia`.
fn entrada_para_rastreio(
    args: &[String],
    p: &Projeto,
    perguntar: bool,
) -> Result<String, ExitCode> {
    if let Some(c) = valor_de(args, &["--entrada"]) {
        return ler_arquivo(&c);
    }
    let usa_leia = p.modulos.iter().any(|m| m.fonte.texto.contains("leia"));
    if usa_leia && perguntar && std::io::stdin().is_terminal() {
        eprintln!("O programa lê dados. Digite a entrada, uma linha por vez, e termine com uma linha vazia:");
        let mut t = String::new();
        for linha in std::io::stdin().lock().lines() {
            let Ok(l) = linha else { break };
            if l.is_empty() {
                break;
            }
            t.push_str(&l);
            t.push('\n');
        }
        return Ok(t);
    }
    Ok(String::new())
}

fn opcoes_de(args: &[String]) -> Result<OpcoesRastreio, ExitCode> {
    let mut o = OpcoesRastreio::default();
    if let Some(n) = maximo_passos(args)? {
        o.maximo_passos = n;
    }
    Ok(o)
}

fn maximo_passos(args: &[String]) -> Result<Option<usize>, ExitCode> {
    match valor_de(args, &["--max-passos"]) {
        None => Ok(None),
        Some(n) => match n.parse::<usize>() {
            Ok(n) => Ok(Some(n)),
            Err(_) => {
                eprintln!("erro: --max-passos precisa de um número");
                Err(ExitCode::from(64))
            }
        },
    }
}

/// Opções da gravação para andar no tempo: sem teto de passos além do que
/// cabe na memória (`--max-passos` ainda limita, se for dado).
fn opcoes_viagem_de(args: &[String]) -> Result<OpcoesViagem, ExitCode> {
    let mut o = OpcoesViagem::default();
    if let Some(n) = maximo_passos(args)? {
        o.maximo_passos = n;
    }
    Ok(o)
}

pub fn cmd_rastrear(args: &[String]) -> ExitCode {
    let com_valor = ["--entrada", "--max-passos"];
    let pos = posicionais(args, &com_valor);
    let Some(arquivo) = pos.first() else {
        eprintln!("uso: gandr rastrear <arquivo> [--json] [--entrada arquivo] [--max-passos n]");
        return ExitCode::from(64);
    };
    let p = match carregar(arquivo) {
        Ok(p) => p,
        Err(c) => return c,
    };
    let entrada = match entrada_para_rastreio(args, &p, false) {
        Ok(t) => t,
        Err(c) => return c,
    };
    if args.iter().any(|a| a == "--json") {
        // O JSON leva a memória de cada passo, então continua com teto.
        let opcoes = match opcoes_de(args) {
            Ok(o) => o,
            Err(c) => return c,
        };
        let r = rastrear(&p, &entrada, &opcoes);
        println!("{}", rastro_json(&p, &r).escrever());
        return ExitCode::SUCCESS;
    }
    let opcoes = match opcoes_viagem_de(args) {
        Ok(o) => o,
        Err(c) => return c,
    };
    let v = gravar(&p, &entrada, &opcoes);
    // Modo acessível: um passo por linha, em texto.
    for (k, frase) in v.explicar_todos().iter().enumerate() {
        for c in v.coletas.iter().filter(|c| c.passo == k) {
            println!("   {}", gandr_cli::rastreio::explicar_coleta(c));
        }
        println!("{}. {frase}", k + 1);
    }
    final_do_rastro(&p, &v);
    if v.erro.is_some() {
        ExitCode::from(2)
    } else {
        ExitCode::SUCCESS
    }
}

fn final_do_rastro(p: &Projeto, v: &Viagem<&Projeto>) {
    if v.truncado {
        println!(
            "(parei de gravar depois de {} passos; o programa continuou até o fim)",
            v.total()
        );
    }
    if let Some(e) = &v.erro {
        let (_, linha, _) = e.span.map(|s| localizar(p, s)).unwrap_or((0, 0, 0));
        println!(
            "o programa parou com um erro na linha {linha}: {} ({})",
            e.mensagem, e.codigo
        );
    } else {
        println!("o programa terminou");
    }
}

const AJUDA_PASSOS: &str = "\
comandos: [Enter] ou a avança, v volta, i <n> vai ao passo n, f vai ao fim,
          m mostra a memória completa, s mostra a saída, q sai";

/// `gandr executar --passo-a-passo`: grava a execução e deixa andar para
/// frente e para trás vendo a linha, as variáveis e a memória.
pub fn passo_a_passo(arquivo: &str, args: &[String]) -> ExitCode {
    let p = match carregar(arquivo) {
        Ok(p) => p,
        Err(c) => return c,
    };
    let entrada = match entrada_para_rastreio(args, &p, true) {
        Ok(t) => t,
        Err(c) => return c,
    };
    let mut opcoes = match opcoes_viagem_de(args) {
        Ok(o) => o,
        Err(c) => return c,
    };
    let interativo = std::io::stdin().is_terminal();
    if !interativo {
        // Mostra todos os passos em ordem: janelas grandes reexecutam menos.
        opcoes.janela = 1024;
    }
    let v = gravar(&p, &entrada, &opcoes);
    if v.total() == 0 {
        print!("{}", v.saida);
        final_do_rastro(&p, &v);
        return ExitCode::SUCCESS;
    }
    let mut k = 0usize;
    let total = v.total();
    println!("{AJUDA_PASSOS}");
    let mut linhas = std::io::stdin().lock().lines();
    loop {
        mostrar_passo(&p, &v, k);
        if !interativo {
            // Sem terminal (por exemplo num teste): mostra todos os passos.
            if k + 1 < total {
                k += 1;
                continue;
            }
            break;
        }
        print!("passo {}/{} > ", k + 1, total);
        let _ = std::io::stdout().flush();
        let Some(Ok(cmd)) = linhas.next() else { break };
        let cmd = cmd.trim();
        match cmd {
            "" | "a" => {
                if k + 1 < total {
                    k += 1;
                } else {
                    println!("este é o último passo");
                }
            }
            "v" => {
                if k > 0 {
                    k -= 1;
                } else {
                    println!("este é o primeiro passo");
                }
            }
            "f" => k = total - 1,
            "m" => {
                print!("{}", v.retrato(k).unwrap_or_default().em_texto());
            }
            "s" => {
                println!("--- saída até aqui ---");
                print!("{}", v.saida_ate(k));
                println!("----------------------");
            }
            "q" | "sair" => break,
            c if c.starts_with('i') => match c[1..].trim().parse::<usize>() {
                Ok(n) if n >= 1 && n <= total => k = n - 1,
                _ => println!("use i e um número de 1 a {total}"),
            },
            _ => println!("{AJUDA_PASSOS}"),
        }
    }
    println!();
    final_do_rastro(&p, &v);
    ExitCode::SUCCESS
}

fn mostrar_passo(p: &Projeto, v: &Viagem<&Projeto>, k: usize) {
    let marco = v.marcos[k];
    let retrato = v.retrato(k).unwrap_or_default();
    let (m, linha, _) = localizar(p, marco.trecho);
    let fonte = &p.modulos[m].fonte;
    println!();
    println!(
        "── passo {} de {} · {} linha {linha}",
        k + 1,
        v.total(),
        fonte.nome
    );
    let ini = linha.saturating_sub(2).max(1);
    let fim = (linha + 2).min(fonte.total_linhas());
    for n in ini..=fim {
        let marca = if n == linha { "→" } else { " " };
        println!(" {marca} {n:>4} │ {}", fonte.linha(n));
    }
    println!("   {}", v.explicar(k));
    if let Some(q) = retrato.quadros.last() {
        let vars: Vec<String> = q
            .variaveis
            .iter()
            .map(|(n, x)| format!("{n} = {}", visto_curto(&retrato, x)))
            .collect();
        let onde = if retrato.quadros.len() == 1 {
            "programa principal".to_string()
        } else {
            format!("em {}", q.funcao)
        };
        if vars.is_empty() && retrato.globais.is_empty() {
            println!("   {onde}: sem variáveis ainda");
        } else {
            let mut todas = vars;
            let global = if retrato.quadros.len() > 1 {
                " (global)"
            } else {
                ""
            };
            todas.extend(
                retrato
                    .globais
                    .iter()
                    .map(|(n, x)| format!("{n} = {}{global}", visto_curto(&retrato, x))),
            );
            println!("   {onde}: {}", todas.join(", "));
        }
    }
    mostrar_desenhos(v, k, &retrato);
}

/// Desenha as estruturas marcadas com `@visualizar` que mudaram neste passo
/// (no primeiro passo, todas).
fn mostrar_desenhos(v: &Viagem<&Projeto>, k: usize, retrato: &gandr_vm::Retrato) {
    use gandr_vm::desenho::desenhos_do_retrato;
    let atuais = desenhos_do_retrato(retrato);
    if atuais.is_empty() {
        return;
    }
    let antes = match k.checked_sub(1) {
        Some(a) => desenhos_do_retrato(&v.retrato(a).unwrap_or_default()),
        None => Vec::new(),
    };
    for d in atuais {
        let texto = d.em_texto();
        let igual = antes.iter().any(|a| a.id == d.id && a.em_texto() == texto);
        if igual {
            continue;
        }
        println!("   {}:", d.titulo);
        for linha in texto.lines() {
            println!("     {linha}");
        }
    }
}

fn visto_curto(r: &gandr_vm::Retrato, v: &gandr_vm::Visto) -> String {
    visto_curto_em(r, v, 0)
}

fn visto_curto_em(r: &gandr_vm::Retrato, v: &gandr_vm::Visto, nivel: usize) -> String {
    use gandr_vm::{Caixa, Visto};
    match v {
        Visto::Ref(id) if nivel > 1 => format!("#{id}"),
        Visto::Simples { texto, .. } => texto.clone(),
        Visto::Ref(id) => match r.montao.iter().find(|(i, _)| i == id).map(|(_, c)| &**c) {
            Some(Caixa::Vetor(xs)) | Some(Caixa::Tupla(xs)) if xs.len() <= 10 => {
                let partes: Vec<String> =
                    xs.iter().map(|x| visto_curto_em(r, x, nivel + 1)).collect();
                format!("[{}] #{id}", partes.join(", "))
            }
            Some(Caixa::Objeto { classe, .. }) => format!("{classe} #{id}"),
            Some(c) => format!("{} #{id}", c.tipo()),
            None => format!("#{id}"),
        },
    }
}
