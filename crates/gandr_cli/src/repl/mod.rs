//! `gandr repl`: o modo interativo.
//!
//! Lê declarações e expressões, uma entrada por vez, e mostra o valor das
//! expressões com cores por tipo (só num terminal e sem `NO_COLOR`). Num
//! terminal, a linha é editada com as setas e o histórico fica salvo em
//! arquivo (`~/.gandr_historico`, ou o caminho de `GANDR_HISTORICO`).

mod editor;
mod terminal;

use std::io::{IsTerminal, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use gandr_cli::{compilar_com, executar, nova_vm};
use gandr_diagnosticos::{explicacao_longa, titulo_do_codigo, Diagnostico, Fonte};
use gandr_semantica::Contexto;
use gandr_sintaxe::ast::InstrK;
use gandr_vm::{Numeracao, Terminal, Valor, Vm};

use editor::Editor;
use terminal::{ler_linha_editada, Lida};

const AJUDA_REPL: &str = "\
Escreva declarações e expressões; o valor de uma expressão aparece logo abaixo.
Blocos com { continuam na linha seguinte até fechar.
  :ajuda           esta lista
  :ajuda <nome>    explica uma palavra-chave, função, método ou módulo
  :tipo <expr>     mostra o tipo da expressão, sem executá-la
  :memória         mostra as variáveis e os objetos guardados até agora
  :erro            explica o último erro (também: :ajuda erro)
  :limpar          esquece tudo o que foi declarado
  :sair            sai do modo interativo (também: Ctrl+D)
No terminal: setas para andar na linha e no histórico, Ctrl+C desiste da linha.";

/// Conta chaves e parênteses abertos, ignorando textos e comentários.
pub fn aberturas(t: &str) -> i32 {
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

fn exibir_repl(v: &Valor, vm: &Vm) -> String {
    match v {
        Valor::Texto(t) => format!("{:?}", &**t),
        Valor::Caractere(c) => format!("'{c}'"),
        v => vm.exibir(v),
    }
}

/// Cor ANSI de cada tipo de valor.
fn cor_do_tipo(v: &Valor) -> Option<&'static str> {
    Some(match v {
        Valor::Inteiro(_) | Valor::Real(_) => "\x1b[36m",
        Valor::Texto(_) | Valor::Caractere(_) => "\x1b[32m",
        Valor::Logico(_) => "\x1b[33m",
        Valor::Nulo => "\x1b[90m",
        Valor::Objeto(_) | Valor::Classe(_) => "\x1b[35m",
        Valor::Funcao(_) | Valor::Nativa(_) | Valor::Memo(_) => "\x1b[34m",
        Valor::Vetor(_)
        | Valor::Dicionario(_)
        | Valor::Tupla(_)
        | Valor::Conjunto(_)
        | Valor::Intervalo(..) => "\x1b[1m",
        _ => return None,
    })
}

/// O valor como o modo interativo mostra, com cor se `cores`.
pub fn mostrar_valor(v: &Valor, vm: &Vm, cores: bool) -> String {
    let s = exibir_repl(v, vm);
    match cor_do_tipo(v) {
        Some(c) if cores => format!("{c}{s}\x1b[0m"),
        _ => s,
    }
}

/// Cores na saída: só num terminal e sem a variável `NO_COLOR`.
fn usar_cores() -> bool {
    std::env::var_os("NO_COLOR").is_none() && std::io::stdout().is_terminal()
}

/// Arquivo do histórico: `GANDR_HISTORICO`, ou `.gandr_historico` na pasta do usuário.
fn arquivo_historico() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("GANDR_HISTORICO") {
        return Some(PathBuf::from(p));
    }
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(|h| PathBuf::from(h).join(".gandr_historico"))
}

fn ler_historico(p: &PathBuf) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_to_string(p)
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(str::to_string)
        .collect();
    if v.len() > editor::MAXIMO_HISTORICO {
        v.drain(..v.len() - editor::MAXIMO_HISTORICO);
        // o arquivo também não cresce sem fim
        let _ = std::fs::write(p, v.join("\n") + "\n");
    }
    v
}

fn guardar_no_historico(p: &PathBuf, linha: &str) {
    if linha.trim().is_empty() {
        return;
    }
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(p)
    {
        let _ = writeln!(f, "{linha}");
    }
}

/// Explicação do último erro: código, título, a mensagem e a explicação longa.
pub fn explicar_erro(d: &Diagnostico) -> String {
    let mut s = format!("{}: {}", d.codigo, d.mensagem);
    if let Some(t) = titulo_do_codigo(d.codigo) {
        s.push_str(&format!("\n({t})"));
    }
    for n in &d.notas {
        s.push_str(&format!("\n{n}"));
    }
    if let Some(e) = explicacao_longa(d.codigo) {
        s.push_str(&format!("\n\n{e}"));
    }
    s
}

/// Tipo de uma expressão, verificada no contexto do modo interativo, sem executar.
fn tipo_da_expressao(texto: &str, ctx: &mut Contexto, id: u32) -> Result<String, Vec<Diagnostico>> {
    let r = gandr_sintaxe::analisar_a_partir(texto, id);
    if r.diagnosticos
        .iter()
        .any(|d| d.eh_erro() && d.codigo != gandr_sintaxe::E_PONTO_E_VIRGULA)
    {
        return Err(r.diagnosticos);
    }
    let Some(InstrK::Expr(e)) = r.programa.instrucoes.first().map(|i| &i.tipo) else {
        return Err(vec![Diagnostico::erro(
            "E1002",
            ":tipo precisa de uma expressão, por exemplo :tipo 1 + 2.5",
        )]);
    };
    if r.programa.instrucoes.len() > 1 {
        return Err(vec![Diagnostico::erro(
            "E1002",
            ":tipo aceita uma expressão só",
        )]);
    }
    let id_expr = e.id;
    let a = gandr_semantica::verificar(&r.programa, ctx);
    let erros: Vec<Diagnostico> = a
        .diagnosticos
        .iter()
        .filter(|d| d.eh_erro())
        .cloned()
        .collect();
    if !erros.is_empty() {
        return Err(erros);
    }
    Ok(a.tipos
        .get(&id_expr)
        .map(|t| t.to_string())
        .unwrap_or_else(|| "vazio".into()))
}

/// Estado do modo interativo.
struct Sessao {
    ctx: Contexto,
    vm: Vm,
    proximo_id: u32,
    ultimo_erro: Option<Diagnostico>,
    cores: bool,
}

impl Sessao {
    fn nova(cores: bool) -> Sessao {
        let mut ctx = Contexto::new();
        ctx.modo_repl = true;
        Sessao {
            ctx,
            vm: nova_vm(Box::new(Terminal::default())),
            proximo_id: 0,
            ultimo_erro: None,
            cores,
        }
    }

    fn mostrar(&mut self, diags: &[Diagnostico], fonte: &Fonte) {
        if let Some(d) = diags.iter().rev().find(|d| d.eh_erro()) {
            self.ultimo_erro = Some(d.clone());
        }
        crate::mostrar(diags, fonte);
    }

    /// Trata um comando que começa com `:`. Devolve `false` para sair.
    fn comando(&mut self, texto: &str) -> bool {
        let (cmd, resto) = match texto.split_once(char::is_whitespace) {
            Some((c, r)) => (c, r.trim()),
            None => (texto, ""),
        };
        match cmd {
            ":sair" | ":q" => return false,
            ":ajuda" | ":a" if resto.is_empty() => println!("{AJUDA_REPL}"),
            ":ajuda" | ":a" if resto == "erro" => self.explicar_ultimo_erro(),
            ":ajuda" | ":a" => match crate::ajuda::texto(resto, None) {
                Ok(t) => println!("{t}"),
                Err(m) => println!("{m}"),
            },
            ":erro" => self.explicar_ultimo_erro(),
            ":limpar" => {
                let cores = self.cores;
                *self = Sessao::nova(cores);
                println!("(tudo esquecido)");
            }
            ":memória" | ":memoria" | ":m" => {
                let t = self.vm.retrato(&mut Numeracao::default()).em_texto();
                print!("{t}");
            }
            ":tipo" | ":t" => {
                if resto.is_empty() {
                    println!("use :tipo seguido de uma expressão, por exemplo :tipo 1 + 2.5");
                } else {
                    let fonte = Fonte::new("<repl>", resto);
                    match tipo_da_expressao(resto, &mut self.ctx, self.proximo_id) {
                        Ok(t) => {
                            if self.cores {
                                println!("\x1b[35m{t}\x1b[0m");
                            } else {
                                println!("{t}");
                            }
                        }
                        Err(d) => self.mostrar(&d, &fonte),
                    }
                    self.proximo_id += 1_000_000;
                }
            }
            outro => println!("comando desconhecido {outro}; digite :ajuda para ver os comandos"),
        }
        true
    }

    fn explicar_ultimo_erro(&self) {
        match &self.ultimo_erro {
            Some(d) => println!("{}", explicar_erro(d)),
            None => println!("ainda não houve erro nesta sessão"),
        }
    }

    fn rodar(&mut self, texto: &str) {
        let fonte = Fonte::new("<repl>", texto);
        match compilar_com(texto, &mut self.ctx, self.proximo_id, true) {
            Err(d) => {
                self.proximo_id += 1_000_000;
                self.mostrar(&d, &fonte);
            }
            Ok((c, prox)) => {
                self.proximo_id = prox;
                crate::mostrar(&c.avisos, &fonte);
                let _vigia = gandr_vm::vigia::Vigia::nova();
                match executar(&mut self.vm, &c) {
                    Ok(Valor::Nulo) => self.vm.ambiente.descarregar(),
                    Ok(v) => {
                        let s = mostrar_valor(&v, &self.vm, self.cores);
                        self.vm.escrever(&format!("{s}\n"));
                        self.vm.ambiente.descarregar();
                    }
                    Err(e) => {
                        self.vm.ambiente.descarregar();
                        self.mostrar(&[e.para_diagnostico()], &fonte);
                    }
                }
            }
        }
    }
}

/// Lê uma linha: com o editor (num terminal) ou do jeito simples.
fn ler(editor: &mut Editor, prompt: &str, simples: &mut bool) -> Lida {
    if !*simples {
        match ler_linha_editada(editor, prompt) {
            Some(l) => return l,
            None => *simples = true,
        }
    }
    print!("{prompt}");
    let _ = std::io::stdout().flush();
    let mut l = String::new();
    match std::io::stdin().read_line(&mut l) {
        Ok(0) | Err(_) => Lida::Fim,
        Ok(_) => Lida::Linha(l.trim_end_matches(['\n', '\r']).to_string()),
    }
}

pub fn cmd_repl() -> ExitCode {
    println!(
        "Gandr {} (modo interativo). Digite :ajuda para os comandos, :sair para sair.",
        env!("CARGO_PKG_VERSION")
    );
    let interativo = std::io::stdin().is_terminal();
    // Sem terminal o histórico só é gravado se GANDR_HISTORICO pedir.
    let historico = if interativo || std::env::var_os("GANDR_HISTORICO").is_some() {
        arquivo_historico()
    } else {
        None
    };
    let mut editor =
        Editor::com_historico(historico.as_ref().map(ler_historico).unwrap_or_default());
    let mut simples = !interativo;
    let mut sessao = Sessao::nova(usar_cores());
    'entradas: loop {
        let mut texto = match ler(&mut editor, ">> ", &mut simples) {
            Lida::Linha(l) => l,
            Lida::Cancelada => continue,
            Lida::Fim => break,
        };
        if let Some(h) = &historico {
            guardar_no_historico(h, &texto);
        }
        while aberturas(&texto) > 0 {
            match ler(&mut editor, ".. ", &mut simples) {
                Lida::Linha(l) => {
                    if let Some(h) = &historico {
                        guardar_no_historico(h, &l);
                    }
                    texto.push('\n');
                    texto.push_str(&l);
                }
                Lida::Cancelada => continue 'entradas,
                Lida::Fim => break,
            }
        }
        let t = texto.trim();
        if t.is_empty() {
            continue;
        }
        if t.starts_with(':') {
            if !sessao.comando(t) {
                break;
            }
            continue;
        }
        sessao.rodar(&texto);
    }
    println!();
    ExitCode::SUCCESS
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn tipo_sem_executar() {
        let mut ctx = Contexto::new();
        ctx.modo_repl = true;
        assert_eq!(tipo_da_expressao("1 + 2.5", &mut ctx, 0).unwrap(), "real");
        assert_eq!(
            tipo_da_expressao("[1, 2]", &mut ctx, 1_000_000).unwrap(),
            "inteiro[]"
        );
        assert!(tipo_da_expressao("var x = 1;", &mut ctx, 2_000_000).is_err());
        assert!(tipo_da_expressao("nada + 1", &mut ctx, 3_000_000).is_err());
    }

    #[test]
    fn cores_por_tipo() {
        let vm = nova_vm(Box::new(Terminal::default()));
        assert_eq!(
            mostrar_valor(&Valor::Inteiro(3), &vm, true),
            "\x1b[36m3\x1b[0m"
        );
        assert_eq!(
            mostrar_valor(&Valor::texto("oi"), &vm, true),
            "\x1b[32m\"oi\"\x1b[0m"
        );
        assert_eq!(
            mostrar_valor(&Valor::Logico(true), &vm, false),
            "verdadeiro"
        );
    }

    #[test]
    fn conta_aberturas() {
        assert_eq!(aberturas("se x {"), 1);
        assert_eq!(aberturas("escreva(\"{\"); // {"), 0);
    }
}
