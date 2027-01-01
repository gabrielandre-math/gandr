//! Programas errados não podem derrubar nem travar o Gandr. Aqui os programas
//! de `conformidade/` são estragados de propósito (palavras trocadas, linhas
//! cortadas, símbolos soltos, aninhamento fundo) e passam pelo verificador,
//! formatador, diagramas, editor, tradutores e pela execução com limite de
//! passos. Cada diagnóstico precisa de mensagem e de uma linha que exista.
//!
//! Os casos são sempre os mesmos: dependem só do número do caso.
//! `GANDR_MUTACOES=n` muda quantos rodam; `GANDR_MUTACAO=k` roda só o caso k e
//! mostra o programa.

use gandr_cli::json::Json;
use gandr_web as web;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// A pilha do fio principal do Linux e do macOS. Sem otimização cada chamada gasta bem mais.
const PILHA: usize = if cfg!(debug_assertions) {
    64 << 20
} else {
    8 << 20
};
const PADRAO: u64 = 1500;
const ALVOS: [&str; 3] = ["python", "javascript", "java"];

/// O caso que um fio está rodando e desde quando.
type Atual = Mutex<Option<(u64, Instant)>>;

struct Sorteio(u64);

impl Sorteio {
    fn novo(caso: u64) -> Self {
        Sorteio(caso.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x5851_F42D_4C95_7F2D)
    }
    fn prox(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn ate(&mut self, n: usize) -> usize {
        (self.prox() % n.max(1) as u64) as usize
    }
}

const PEDACOS: &[&str] = &[
    "se",
    "senao",
    "enquanto",
    "para",
    "de",
    "ate",
    "passo",
    "em",
    "cada",
    "repita",
    "escolha",
    "caso",
    "padrao",
    "funcao",
    "retorna",
    "classe",
    "herda",
    "implementa",
    "interface",
    "construtor",
    "isto",
    "super",
    "novo",
    "privado",
    "publico",
    "protegido",
    "estatico",
    "abstrata",
    "obter",
    "definir",
    "tente",
    "pegue",
    "finalmente",
    "lance",
    "importar",
    "exportar",
    "registro",
    "enumeracao",
    "nulo",
    "verdadeiro",
    "falso",
    "var",
    "const",
    "inteiro",
    "real",
    "texto",
    "vazio",
    "é",
    "como",
    "e",
    "ou",
    "nao",
    "sustar",
    "continua",
    "tendo",
    "aguardar",
    "assincrona",
    "gerar",
    "externo",
    "modulo",
    "mescla",
    "tipo",
    "(",
    ")",
    "[",
    "]",
    "{",
    "}",
    "<",
    ">",
    "=>",
    "->",
    "<-",
    "=",
    "==",
    "!=",
    "+=",
    "++",
    "--",
    "**",
    "..",
    "...",
    ".",
    "?.",
    "??",
    "?",
    ":",
    ";",
    ",",
    "@",
    "#",
    "#nivel poo",
    "\\",
    "/",
    "%",
    "&",
    "&&",
    "|",
    "||",
    "!",
    "~",
    "^",
    "$",
    "`",
    "\"",
    "\"\"\"",
    "'",
    "${",
    "/*",
    "*/",
    "//",
    "///",
    "0",
    "1",
    "-1",
    "0.5",
    "1.",
    ".5",
    "0x",
    "0b2",
    "1e",
    "1e999",
    "99999999999999999999",
    "9223372036854775807",
    "\"${\"",
    "\"${a",
    "'ab'",
    "''",
    "\u{0}",
    "\u{feff}",
    "é",
    "👩‍👩‍👧",
    "\u{301}",
    "\r",
    "\t",
    "\u{a0}",
    "“",
    "”",
    "–",
    "ß",
    "İ",
    "x",
    "v[0]",
    "f()",
    "a.b",
];

/// Os pedaços do programa: palavras, números, espaços e símbolos soltos.
fn picar(t: &str) -> Vec<String> {
    let mut r: Vec<String> = Vec::new();
    let tipo = |c: char| {
        if c.is_alphanumeric() || c == '_' {
            0
        } else if c == ' ' {
            1
        } else {
            2
        }
    };
    let mut ultimo = 2;
    for c in t.chars() {
        let k = tipo(c);
        if k == 2 || k != ultimo || r.is_empty() {
            r.push(c.to_string());
        } else {
            r.last_mut().unwrap().push(c);
        }
        ultimo = k;
    }
    r
}

fn estragar(base: &[String], s: &mut Sorteio) -> String {
    let mut t = base[s.ate(base.len())].clone();
    for _ in 0..1 + s.ate(4) {
        match s.ate(12) {
            0..=4 => {
                let mut p = picar(&t);
                if p.is_empty() {
                    continue;
                }
                let i = s.ate(p.len());
                match s.ate(5) {
                    0 => {
                        p.remove(i);
                    }
                    1 => {
                        let j = s.ate(p.len());
                        p.swap(i, j);
                    }
                    2 => {
                        let x = p[i].clone();
                        p.insert(i, x);
                    }
                    3 => p[i] = PEDACOS[s.ate(PEDACOS.len())].to_string(),
                    _ => p.insert(i, format!(" {} ", PEDACOS[s.ate(PEDACOS.len())])),
                }
                t = p.concat();
            }
            5 => {
                // corta no meio, como um arquivo salvo pela metade
                let cs: Vec<char> = t.chars().collect();
                t = cs[..s.ate(cs.len() + 1)].iter().collect();
            }
            6 | 7 => {
                let mut l: Vec<&str> = t.lines().collect();
                if l.is_empty() {
                    continue;
                }
                let (i, j) = (s.ate(l.len()), s.ate(l.len()));
                match s.ate(3) {
                    0 => {
                        l.remove(i);
                    }
                    1 => l.swap(i, j),
                    _ => l.insert(i, l[j]),
                }
                t = l.join("\n");
            }
            8 => {
                // o começo de um programa com o fim de outro
                let o = &base[s.ate(base.len())];
                let a = t.lines().count();
                let b = o.lines().count();
                let (na, nb) = (s.ate(a + 1), s.ate(b + 1));
                t = t
                    .lines()
                    .take(na)
                    .chain(o.lines().skip(nb))
                    .collect::<Vec<_>>()
                    .join("\n");
            }
            9 => {
                let abre = [
                    "(",
                    "[",
                    "{",
                    "se x {",
                    "f(",
                    "[[",
                    "-",
                    "nao ",
                    "\"${",
                    "funcao(){",
                    "a.",
                    "x ? ",
                    "(x) => ",
                ];
                let vezes = [3, 30, 300, 3000][s.ate(4)];
                t.push_str(&abre[s.ate(abre.len())].repeat(vezes));
            }
            10 => t = t.replace('\n', ["\r\n", "\r", " ", "\n\n"][s.ate(4)]),
            _ => {
                let cs: Vec<char> = t.chars().collect();
                let i = s.ate(cs.len() + 1);
                let c = char::from_u32(s.ate(0x3000) as u32).unwrap_or('x');
                t = cs[..i].iter().chain([&c]).chain(&cs[i..]).collect();
            }
        }
    }
    t
}

fn conferir_diagnosticos(ds: Option<&Json>, linhas: f64, onde: &str) -> Result<bool, String> {
    let mut erro = false;
    for d in ds.and_then(Json::lista).unwrap_or(&[]) {
        let codigo = d.obter("codigo").and_then(Json::texto).unwrap_or("");
        let mensagem = d.obter("mensagem").and_then(Json::texto).unwrap_or("");
        erro |= d.obter("severidade").and_then(Json::texto) == Some("erro");
        if mensagem.trim().is_empty() {
            return Err(format!("{onde}: {codigo} sem mensagem"));
        }
        match d.obter("linha").and_then(Json::numero) {
            Some(l) if l >= 1.0 && l <= linhas => {}
            outra => {
                return Err(format!(
                    "{onde}: {codigo} ({mensagem}) na linha {outra:?} de {linhas}"
                ))
            }
        }
    }
    Ok(erro)
}

/// Roda uma etapa; no modo de um caso só, mostra o nome dela e quanto levou.
fn etapa<R>(nome: &str, f: impl FnOnce() -> R) -> R {
    let mostrar = std::env::var_os("GANDR_MUTACAO").is_some();
    if mostrar {
        print!("{nome}: ");
        let _ = std::io::Write::flush(&mut std::io::stdout());
    }
    let inicio = Instant::now();
    let r = f();
    if mostrar {
        println!("{} ms", inicio.elapsed().as_millis());
    }
    r
}

fn conferir(t: &str) -> Result<(), String> {
    let linhas = t.split('\n').count() as f64;
    let ds = etapa("verificar", || web::verificar(t));
    let com_erro = conferir_diagnosticos(Some(&ds), linhas, "verificar")?;
    let f = etapa("formatar", || web::formatar(t));
    if let Some(novo) = f.obter("codigo").and_then(Json::texto) {
        let de_novo = web::formatar(novo);
        if de_novo.obter("codigo").and_then(Json::texto) != Some(novo) {
            return Err(format!("formatar duas vezes muda o texto:\n{novo}"));
        }
    }
    etapa("funcoes", || web::funcoes(t));
    etapa("fluxograma", || web::fluxograma(t, ""));
    etapa("diagrama_classes", || web::diagrama_classes(t));
    etapa("usos_proibidos", || {
        web::usos_proibidos(t, &["ordenar".into()])
    });
    let p = web::projeto::ProjetoWeb::de_um(t);
    let nome = p.principal.clone();
    let fim = format!(
        "{{\"position\":{{\"line\":{},\"character\":3}}}}",
        linhas as usize / 2
    );
    for metodo in [
        "textDocument/completion",
        "textDocument/hover",
        "textDocument/signatureHelp",
        "textDocument/definition",
    ] {
        etapa(metodo, || web::lsp(&p, &nome, metodo, &fim));
    }
    if com_erro {
        return Ok(());
    }
    let r = etapa("executar", || {
        web::executar(t, "3\n1\nana\n", Some(200_000))
    });
    conferir_diagnosticos(r.obter("diagnosticos"), linhas, "executar")?;
    let r = etapa("rastrear", || web::rastrear(t, "3\n1\nana\n", 300));
    conferir_diagnosticos(r.obter("diagnosticos"), linhas, "rastrear")?;
    for alvo in ALVOS {
        etapa(alvo, || web::traduzir_para(&p, alvo));
    }
    Ok(())
}

fn programas(pasta: &Path, saida: &mut Vec<PathBuf>) {
    let mut fs: Vec<_> = std::fs::read_dir(pasta)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .collect();
    fs.sort();
    for f in fs {
        if f.is_dir() {
            programas(&f, saida);
        } else if f.extension().is_some_and(|e| e == "gandr") {
            saida.push(f);
        }
    }
}

#[test]
fn programas_estragados_nao_derrubam() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformidade");
    // os programas que gravam arquivos gravam aqui, e não na pasta do projeto
    let rascunho = std::env::temp_dir().join(format!("gandr-estragados-{}", std::process::id()));
    std::fs::create_dir_all(&rascunho).unwrap();
    std::env::set_current_dir(&rascunho).unwrap();
    let mut arquivos = Vec::new();
    programas(&raiz, &mut arquivos);
    let base: Arc<Vec<String>> = Arc::new(
        arquivos
            .iter()
            .filter_map(|p| std::fs::read_to_string(p).ok())
            .filter(|t| t.len() < 6000)
            // aqui a rede é a de verdade, e uma conexão que demora parece um travamento
            .filter(|t| !t.contains("importar rede"))
            .collect(),
    );
    let numero = |n: &str| std::env::var(n).ok().and_then(|v| v.parse::<u64>().ok());
    if let Some(k) = numero("GANDR_MUTACAO") {
        let t = estragar(&base, &mut Sorteio::novo(k));
        println!("{t}\n----- {k} -----");
        conferir(&t).unwrap();
        return;
    }
    let total = numero("GANDR_MUTACOES").unwrap_or(PADRAO);
    let comeco = numero("GANDR_MUTACOES_DE").unwrap_or(0);
    let proximo = Arc::new(AtomicU64::new(comeco));
    let falhas = Arc::new(Mutex::new(Vec::<(u64, String)>::new()));
    let n = std::thread::available_parallelism().map_or(2, |n| n.get());
    let atuais: Arc<Vec<Atual>> = Arc::new((0..n).map(|_| Mutex::new(None)).collect());
    let mut fios = Vec::new();
    for i in 0..n {
        let (base, proximo, falhas, atuais) = (
            base.clone(),
            proximo.clone(),
            falhas.clone(),
            atuais.clone(),
        );
        let fio = std::thread::Builder::new()
            .stack_size(PILHA)
            .spawn(move || loop {
                let k = proximo.fetch_add(1, Ordering::Relaxed);
                if k >= comeco + total {
                    *atuais[i].lock().unwrap() = None;
                    return;
                }
                *atuais[i].lock().unwrap() = Some((k, Instant::now()));
                if std::env::var_os("GANDR_MUTACOES_DIARIO").is_some() {
                    let _ = std::fs::write(
                        std::env::temp_dir().join(format!("gandr_mutacao_{i}")),
                        k.to_string(),
                    );
                }
                let t = estragar(&base, &mut Sorteio::novo(k));
                let r = std::panic::catch_unwind(|| conferir(&t)).unwrap_or_else(|e| {
                    let m = e
                        .downcast_ref::<String>()
                        .cloned()
                        .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()));
                    Err(format!("derrubou: {}", m.unwrap_or_default()))
                });
                if let Err(m) = r {
                    falhas.lock().unwrap().push((k, m));
                }
            });
        fios.push(fio.unwrap());
    }
    while fios.iter().any(|f| !f.is_finished()) {
        std::thread::sleep(Duration::from_millis(100));
        for a in atuais.iter() {
            if let Some((k, desde)) = *a.lock().unwrap() {
                assert!(
                    desde.elapsed() < Duration::from_secs(30),
                    "o caso {k} travou (GANDR_MUTACAO={k} mostra o programa)"
                );
            }
        }
    }
    let _ = std::env::set_current_dir(&raiz);
    let _ = std::fs::remove_dir_all(&rascunho);
    let mut f = falhas.lock().unwrap().clone();
    f.sort();
    let lista: Vec<String> = f
        .iter()
        .take(40)
        .map(|(k, m)| format!("caso {k}: {m}"))
        .collect();
    assert!(
        f.is_empty(),
        "{} de {total} casos falharam:\n{}",
        f.len(),
        lista.join("\n")
    );
}
