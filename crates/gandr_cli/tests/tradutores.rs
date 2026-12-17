//! Traduz os programas de conformidade para Python e JavaScript, roda cada
//! tradução com `python3` e `node` (com a mesma `.entrada`) e compara a saída
//! com o `.saida` do Gandr.
//!
//! Ficam de fora os programas que terminam com erro (o `.erros` tem `erro[`)
//! e os que usam construções sem tradução (E4001, E4002). Se `python3` ou
//! `node` não estiverem instalados, a parte daquela linguagem é pulada com um
//! aviso.
//!
//! O Java entra do mesmo jeito: cada tradução é compilada com `javac` e rodada
//! com `java` (pulado com um aviso se o JDK não estiver instalado).
//!
//! `GANDR_TRADUCAO_DETALHES=1` mostra a diferença de cada programa que falhou;
//! `GANDR_TRADUCAO_FILTRO=texto` roda só os programas cujo caminho tem o texto.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use gandr_tradutores::{tradutor, Opcoes};

fn programas(dir: &Path, saida: &mut Vec<PathBuf>) {
    let mut entradas: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .collect();
    entradas.sort();
    for p in entradas {
        if p.is_dir() {
            if p.file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with('_'))
            {
                continue;
            }
            programas(&p, saida);
        } else if p.extension().is_some_and(|e| e == "gandr") {
            saida.push(p);
        }
    }
}

fn ler(p: &Path) -> Option<String> {
    std::fs::read_to_string(p)
        .ok()
        .map(|t| t.replace("\r\n", "\n"))
}

fn tem_interpretador(cmd: &str) -> bool {
    Command::new(cmd)
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

/// Roda `cmd arquivo` na pasta, com `entrada` na entrada padrão e um limite de tempo.
fn rodar(cmd: &str, pasta: &Path, arquivo: &str, entrada: &str) -> Result<String, String> {
    let mut c = Command::new(cmd);
    c.arg(arquivo).current_dir(pasta);
    rodar_comando(c, entrada)
}

/// Roda o comando com `entrada` na entrada padrão e um limite de tempo.
fn rodar_comando(mut c: Command, entrada: &str) -> Result<String, String> {
    let mut filho = c
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    let mut stdin = filho.stdin.take().unwrap();
    let texto = entrada.to_string();
    let escritor = std::thread::spawn(move || {
        let _ = stdin.write_all(texto.as_bytes());
    });
    let inicio = Instant::now();
    loop {
        match filho.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if inicio.elapsed() > Duration::from_secs(20) => {
                let _ = filho.kill();
                let _ = filho.wait();
                return Err("passou de 20 segundos".into());
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(5)),
            Err(e) => return Err(e.to_string()),
        }
    }
    let _ = escritor.join();
    let saida = filho.wait_with_output().map_err(|e| e.to_string())?;
    let out = String::from_utf8_lossy(&saida.stdout).replace("\r\n", "\n");
    if !saida.status.success() {
        let err = String::from_utf8_lossy(&saida.stderr);
        let ultima = err
            .lines()
            .rev()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("");
        return Err(format!("terminou com erro: {ultima}\n--- saída ---\n{out}"));
    }
    Ok(out)
}

/// Primeira linha diferente, para o relatório.
fn diferenca(esperado: &str, obtido: &str) -> String {
    for (i, (a, b)) in esperado.lines().zip(obtido.lines()).enumerate() {
        if a != b {
            return format!("linha {}: esperado {a:?}, veio {b:?}", i + 1);
        }
    }
    format!(
        "esperado {} linhas, vieram {}",
        esperado.lines().count(),
        obtido.lines().count()
    )
}

struct Resultado {
    traduzidos: usize,
    passaram: usize,
    falhas: Vec<(String, String)>,
}

fn verificar(alvo: &str, cmd: &str, lista: &[PathBuf], raiz: &Path) -> Option<Resultado> {
    if !tem_interpretador(cmd) {
        eprintln!(
            "aviso: `{cmd}` não está instalado; as traduções para {alvo} não foram executadas"
        );
        return None;
    }
    let t = tradutor(alvo).unwrap();
    let detalhes = std::env::var_os("GANDR_TRADUCAO_DETALHES").is_some();
    let base = std::env::temp_dir().join(format!("gandr_traducao_{}_{alvo}", std::process::id()));
    let mut r = Resultado {
        traduzidos: 0,
        passaram: 0,
        falhas: Vec::new(),
    };
    for (n, p) in lista.iter().enumerate() {
        let nome = p
            .strip_prefix(raiz)
            .unwrap_or(p)
            .to_string_lossy()
            .to_string();
        let tr = gandr_cli::traducao::traduzir_arquivo(
            p,
            t.as_ref(),
            &Opcoes::default(),
            &|c: &Path| ler(c),
        );
        if tr.traducao.tem_erros() || tr.traducao.arquivos.is_empty() {
            continue;
        }
        r.traduzidos += 1;
        let pasta = base.join(format!("p{n}"));
        for a in &tr.traducao.arquivos {
            let c = pasta.join(&a.caminho);
            std::fs::create_dir_all(c.parent().unwrap()).unwrap();
            std::fs::write(&c, &a.conteudo).unwrap();
        }
        let principal = tr.traducao.principal().unwrap().caminho.clone();
        let entrada = ler(&p.with_extension("entrada")).unwrap_or_default();
        let esperado = ler(&p.with_extension("saida")).unwrap_or_default();
        match rodar(cmd, &pasta, &principal, &entrada) {
            Ok(obtido) if obtido == esperado => {
                r.passaram += 1;
                let _ = std::fs::remove_dir_all(&pasta);
            }
            Ok(obtido) => {
                if detalhes {
                    eprintln!("--- {nome} ({alvo})\nesperado:\n{esperado}\nveio:\n{obtido}");
                }
                r.falhas.push((nome, diferenca(&esperado, &obtido)));
            }
            Err(e) => {
                if detalhes {
                    eprintln!("--- {nome} ({alvo})\n{e}");
                }
                let primeira = e.lines().next().unwrap_or("").to_string();
                r.falhas.push((nome, primeira));
            }
        }
    }
    if r.falhas.is_empty() {
        let _ = std::fs::remove_dir_all(&base);
    }
    Some(r)
}

#[test]
fn traducoes_dos_programas_de_conformidade() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformidade");
    let mut todos = Vec::new();
    programas(&raiz, &mut todos);
    let filtro = std::env::var("GANDR_TRADUCAO_FILTRO").ok();
    // só os que rodam sem erro no Gandr (avisos e dicas não contam)
    let lista: Vec<PathBuf> = todos
        .into_iter()
        .filter(|p| {
            ler(&p.with_extension("erros")).is_none_or(|e| !e.contains("erro["))
                && filtro
                    .as_ref()
                    .is_none_or(|f| p.to_string_lossy().contains(f.as_str()))
        })
        .collect();
    let mut problemas = Vec::new();
    for (alvo, cmd) in [("python", "python3"), ("javascript", "node")] {
        let Some(r) = verificar(alvo, cmd, &lista, &raiz) else {
            continue;
        };
        let pct = if r.traduzidos == 0 {
            100.0
        } else {
            100.0 * r.passaram as f64 / r.traduzidos as f64
        };
        eprintln!(
            "{alvo}: {} programas sem erro, {} traduzidos, {} com a mesma saída ({pct:.1}%)",
            lista.len(),
            r.traduzidos,
            r.passaram
        );
        for (nome, motivo) in &r.falhas {
            eprintln!("  falhou {nome}: {motivo}");
        }
        // o limite acompanha o que já foi alcançado: uma queda é regressão
        if filtro.is_none() && pct < 98.0 {
            problemas.push(format!(
                "{alvo}: só {pct:.1}% das traduções deram a mesma saída"
            ));
        }
    }
    assert!(problemas.is_empty(), "{}", problemas.join("\n"));
}

/// Um bloco `externo` chama código nativo pela máquina do Gandr: as duas
/// traduções recusam com E4001 (e o programa fica fora da comparação acima).
#[test]
fn bloco_externo_nao_tem_traducao() {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../conformidade/37_externo/externo_recusado_no_isolado.gandr");
    for alvo in ["python", "javascript"] {
        let t = tradutor(alvo).unwrap();
        let tr =
            gandr_cli::traducao::traduzir_arquivo(&p, t.as_ref(), &Opcoes::default(), &|c| ler(c));
        assert!(tr.traducao.tem_erros(), "{alvo}");
        assert!(
            tr.traducao
                .diagnosticos
                .iter()
                .any(|d| d.codigo == "E4001" && d.mensagem.contains("`externo`")),
            "{alvo}: {:?}",
            tr.traducao.diagnosticos
        );
    }
}

/// Os programas que param com E3026 (estouro de `byte`, `short`, `int`,
/// `float`...) param do mesmo jeito em Python e JavaScript: a mesma saída
/// até o erro e a mesma mensagem no fim.
#[test]
fn estouro_de_tipo_com_tamanho_para_igual() {
    let pasta =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformidade/41_tipos_com_tamanho");
    let mut lista: Vec<PathBuf> = std::fs::read_dir(&pasta)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            p.file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with("estouro_"))
                && p.extension().is_some_and(|e| e == "gandr")
        })
        .collect();
    lista.sort();
    assert!(lista.len() >= 8, "{lista:?}");
    for (alvo, cmd) in [("python", "python3"), ("javascript", "node")] {
        if !tem_interpretador(cmd) {
            eprintln!("aviso: `{cmd}` não está instalado; {alvo} não foi testado");
            continue;
        }
        let t = tradutor(alvo).unwrap();
        let base =
            std::env::temp_dir().join(format!("gandr_estouro_{}_{alvo}", std::process::id()));
        for (n, p) in lista.iter().enumerate() {
            let tr = gandr_cli::traducao::traduzir_arquivo(
                p,
                t.as_ref(),
                &Opcoes::default(),
                &|c: &Path| ler(c),
            );
            assert!(
                !tr.traducao.tem_erros(),
                "{} não traduziu para {alvo}",
                p.display()
            );
            let dir = base.join(format!("p{n}"));
            for a in &tr.traducao.arquivos {
                let c = dir.join(&a.caminho);
                std::fs::create_dir_all(c.parent().unwrap()).unwrap();
                std::fs::write(&c, &a.conteudo).unwrap();
            }
            let principal = tr.traducao.principal().unwrap().caminho.clone();
            let esperado = ler(&p.with_extension("saida")).unwrap_or_default();
            let erro = match rodar(cmd, &dir, &principal, "") {
                Ok(s) => panic!("{} ({alvo}) não parou:\n{s}", p.display()),
                Err(e) => e,
            };
            let (ultima, saida) = erro.split_once("\n--- saída ---\n").unwrap();
            assert!(
                ultima.contains("não cabe em"),
                "{} ({alvo}): {ultima}",
                p.display()
            );
            assert_eq!(saida, esperado, "{} ({alvo})", p.display());
        }
        let _ = std::fs::remove_dir_all(&base);
    }
}

/// Compila a tradução para Java da pasta e roda a classe que tem o `main`.
fn rodar_java(pasta: &Path, apoio: &Path, entrada: &str) -> Result<String, String> {
    let mut fontes = Vec::new();
    let mut principal = None;
    for e in std::fs::read_dir(pasta)
        .map_err(|e| e.to_string())?
        .flatten()
    {
        let p = e.path();
        if p.extension().is_none_or(|x| x != "java")
            || p.file_name().is_some_and(|n| n == "Gandr.java")
        {
            continue;
        }
        if std::fs::read_to_string(&p).is_ok_and(|t| t.contains("public static void main(")) {
            principal = p.file_stem().map(|s| s.to_string_lossy().into_owned());
        }
        fontes.push(p);
    }
    let principal = principal.ok_or("nenhuma classe tem o main")?;
    let mut javac = Command::new("javac");
    javac
        .args(["-encoding", "UTF-8", "-nowarn", "-cp"])
        .arg(apoio)
        .arg("-d")
        .arg(pasta.join("out"))
        .args(&fontes)
        .env("LC_ALL", "C.UTF-8")
        .env("LANG", "C.UTF-8");
    let c = javac.output().map_err(|e| e.to_string())?;
    if !c.status.success() {
        let err = String::from_utf8_lossy(&c.stderr);
        let primeira = err.lines().find(|l| l.contains("error:")).unwrap_or("");
        return Err(format!("não compilou: {primeira}"));
    }
    let sep = if cfg!(windows) { ";" } else { ":" };
    let mut java = Command::new("java");
    java.arg("-cp")
        .arg(format!(
            "{}{sep}{}",
            pasta.join("out").display(),
            apoio.display()
        ))
        .arg(&principal)
        .current_dir(pasta)
        .env("LC_ALL", "C.UTF-8")
        .env("LANG", "C.UTF-8");
    rodar_comando(java, entrada)
}

/// Traduz para Java, compila e roda os programas de conformidade sem erro, em
/// paralelo, e compara com o `.saida` do Gandr.
#[test]
fn traducoes_para_java() {
    if !tem_interpretador("javac") || !tem_interpretador("java") {
        eprintln!("aviso: o JDK (`javac` e `java`) não está instalado; a tradução para Java não foi executada");
        return;
    }
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformidade");
    let mut todos = Vec::new();
    programas(&raiz, &mut todos);
    let filtro = std::env::var("GANDR_TRADUCAO_FILTRO").ok();
    let lista: Vec<PathBuf> = todos
        .into_iter()
        .filter(|p| {
            ler(&p.with_extension("erros")).is_none_or(|e| !e.contains("erro["))
                && filtro
                    .as_ref()
                    .is_none_or(|f| p.to_string_lossy().contains(f.as_str()))
        })
        .collect();
    let t = tradutor("java").unwrap();
    let base = std::env::temp_dir().join(format!("gandr_traducao_{}_java", std::process::id()));
    // o apoio compilado uma vez para todos
    let apoio = base.join("apoio");
    std::fs::create_dir_all(&apoio).unwrap();
    let a = t.apoio();
    std::fs::write(apoio.join(&a.caminho), &a.conteudo).unwrap();
    let c = Command::new("javac")
        .args(["-encoding", "UTF-8", "-nowarn", "-d"])
        .arg(&apoio)
        .arg(apoio.join(&a.caminho))
        .env("LC_ALL", "C.UTF-8")
        .env("LANG", "C.UTF-8")
        .output()
        .unwrap();
    assert!(
        c.status.success(),
        "o Gandr.java não compilou:\n{}",
        String::from_utf8_lossy(&c.stderr)
    );
    let detalhes = std::env::var_os("GANDR_TRADUCAO_DETALHES").is_some();
    let proximo = std::sync::atomic::AtomicUsize::new(0);
    let resultados = std::sync::Mutex::new(Vec::new());
    let n = std::thread::available_parallelism()
        .map_or(2, |n| n.get())
        .min(8);
    std::thread::scope(|s| {
        for _ in 0..n {
            s.spawn(|| {
                let t = tradutor("java").unwrap();
                loop {
                    let k = proximo.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(p) = lista.get(k) else { break };
                    let tr = gandr_cli::traducao::traduzir_arquivo(
                        p,
                        t.as_ref(),
                        &Opcoes::default(),
                        &|c: &Path| ler(c),
                    );
                    if tr.traducao.tem_erros() || tr.traducao.arquivos.is_empty() {
                        continue;
                    }
                    let pasta = base.join(format!("p{k}"));
                    for a in &tr.traducao.arquivos {
                        let c = pasta.join(&a.caminho);
                        std::fs::create_dir_all(c.parent().unwrap()).unwrap();
                        std::fs::write(&c, &a.conteudo).unwrap();
                    }
                    let entrada = ler(&p.with_extension("entrada")).unwrap_or_default();
                    let esperado = ler(&p.with_extension("saida")).unwrap_or_default();
                    let nome = p
                        .strip_prefix(&raiz)
                        .unwrap_or(p)
                        .to_string_lossy()
                        .to_string();
                    let r = match rodar_java(&pasta, &apoio, &entrada) {
                        Ok(obtido) if obtido == esperado => {
                            let _ = std::fs::remove_dir_all(&pasta);
                            None
                        }
                        Ok(obtido) => {
                            if detalhes {
                                eprintln!(
                                    "--- {nome} (java)\nesperado:\n{esperado}\nveio:\n{obtido}"
                                );
                            }
                            Some(diferenca(&esperado, &obtido))
                        }
                        Err(e) => {
                            if detalhes {
                                eprintln!("--- {nome} (java)\n{e}");
                            }
                            Some(e.lines().next().unwrap_or("").to_string())
                        }
                    };
                    resultados.lock().unwrap().push((nome, r));
                }
            });
        }
    });
    let mut r = resultados.into_inner().unwrap();
    r.sort();
    let traduzidos = r.len();
    let falhas: Vec<_> = r
        .iter()
        .filter_map(|(n, m)| m.as_ref().map(|m| (n, m)))
        .collect();
    let passaram = traduzidos - falhas.len();
    let pct = if traduzidos == 0 {
        100.0
    } else {
        100.0 * passaram as f64 / traduzidos as f64
    };
    eprintln!(
        "java: {} programas sem erro, {traduzidos} traduzidos, {passaram} com a mesma saída ({pct:.1}%)",
        lista.len()
    );
    for (nome, motivo) in &falhas {
        eprintln!("  falhou {nome}: {motivo}");
    }
    if falhas.is_empty() {
        let _ = std::fs::remove_dir_all(&base);
    }
    assert!(
        filtro.is_some() || pct >= 99.0,
        "java: só {pct:.1}% das traduções deram a mesma saída"
    );
}
