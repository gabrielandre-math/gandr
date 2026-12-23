//! O banco de exercícios de `exercicios/`: cada gabarito do professor tira 10
//! no corretor, e cada resposta errada de `professor/erradas/` é recusada pelo
//! motivo anotado na primeira linha (`// espera: trecho do relatório`).

use gandr_cli::corretor;
use gandr_cli::exercicio::Exercicio;
use gandr_sintaxe::token::{ParteTexto, Tk};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

fn raiz() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn exercicios(dir: &Path, saida: &mut Vec<PathBuf>) {
    let mut entradas: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    entradas.sort();
    for p in entradas {
        if p.is_dir() {
            if p.file_name().is_some_and(|n| n == "professor") {
                continue;
            }
            if p.join("exercicio.toml").is_file() {
                saida.push(p);
            } else {
                exercicios(&p, saida);
            }
        }
    }
}

fn todos() -> Vec<PathBuf> {
    let mut v = Vec::new();
    exercicios(&raiz().join("exercicios"), &mut v);
    v
}

#[test]
fn quantidades_por_disciplina() {
    let mut por: BTreeMap<String, usize> = BTreeMap::new();
    let base = raiz().join("exercicios");
    for p in todos() {
        let disciplina = p
            .strip_prefix(&base)
            .unwrap()
            .components()
            .next()
            .unwrap()
            .as_os_str()
            .to_string_lossy()
            .to_string();
        *por.entry(disciplina).or_default() += 1;
    }
    let minimos = [
        ("algoritmos1", 40),
        ("algoritmos2", 30),
        ("poo", 25),
        ("estruturas", 25),
    ];
    for (d, m) in minimos {
        let n = por.get(d).copied().unwrap_or(0);
        assert!(n >= m, "{d} tem {n} exercícios, o mínimo é {m}");
    }
    let total: usize = por.values().sum();
    assert!(total >= 120, "o banco tem {total} exercícios");
}

#[test]
fn cada_exercicio_tem_testes_publicos_e_ocultos_e_gabarito() {
    for p in todos() {
        let ex = Exercicio::ler(&p.join("exercicio.toml"))
            .unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        assert!(ex.nivel.is_some(), "{}: falta o nível", p.display());
        assert!(
            ex.testes.iter().any(|t| !t.oculto),
            "{}: nenhum teste público",
            p.display()
        );
        assert!(
            ex.testes.iter().any(|t| t.oculto),
            "{}: nenhum teste oculto",
            p.display()
        );
        assert!(
            p.join("professor/gabarito.gandr").is_file(),
            "{}: falta professor/gabarito.gandr",
            p.display()
        );
    }
}

#[test]
fn gabaritos_tiram_dez_e_erradas_sao_recusadas() {
    let mut falhas = Vec::new();
    let mut erradas = 0;
    let lista = todos();
    for p in &lista {
        let rel = p.strip_prefix(raiz()).unwrap().display().to_string();
        let ex = Exercicio::ler(&p.join("exercicio.toml")).unwrap();
        let c = corretor::corrigir_resposta(&ex, &p.join("professor/gabarito.gandr"));
        if c.nota < 10.0 {
            falhas.push(format!(
                "{rel}: o gabarito tirou {}\n{}",
                c.nota,
                corretor::relatorio(&ex, &c)
            ));
        }
        let dir = p.join("professor/erradas");
        let Ok(ler) = std::fs::read_dir(&dir) else {
            continue;
        };
        let mut arquivos: Vec<PathBuf> = ler.map(|e| e.unwrap().path()).collect();
        arquivos.sort();
        for a in arquivos {
            if a.extension().is_none_or(|e| e != "gandr") {
                continue;
            }
            erradas += 1;
            let texto = std::fs::read_to_string(&a).unwrap();
            let espera = texto
                .lines()
                .next()
                .and_then(|l| l.strip_prefix("// espera: "))
                .unwrap_or_else(|| panic!("{}: falta `// espera:` na linha 1", a.display()))
                .to_string();
            let c = corretor::corrigir_resposta(&ex, &a);
            let relatorio = corretor::relatorio(&ex, &c);
            let nome = a.file_name().unwrap().to_string_lossy();
            if c.nota >= 10.0 {
                falhas.push(format!("{rel}/{nome}: a resposta errada tirou 10"));
            } else if !relatorio.contains(&espera) {
                falhas.push(format!(
                    "{rel}/{nome}: o relatório não diz `{espera}`\n{relatorio}"
                ));
            }
        }
    }
    assert!(erradas >= 120, "só {erradas} respostas erradas");
    assert!(
        falhas.is_empty(),
        "{} problemas no banco:\n\n{}",
        falhas.len(),
        falhas.join("\n\n")
    );
}

#[test]
fn pastas_citadas_no_livro_existem() {
    let livro = raiz().join("docs/livro");
    let mut faltam = Vec::new();
    for e in std::fs::read_dir(&livro).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_none_or(|x| x != "md") {
            continue;
        }
        let texto = std::fs::read_to_string(&p).unwrap();
        for (i, _) in texto.match_indices("`exercicios/") {
            let resto = &texto[i + 1..];
            let fim = resto.find('`').unwrap();
            let caminho = resto[..fim].trim_end_matches('/');
            if !raiz().join(caminho).is_dir() {
                faltam.push(format!("{}: {caminho}", p.display()));
            }
        }
    }
    assert!(
        faltam.is_empty(),
        "pastas citadas e ausentes:\n{}",
        faltam.join("\n")
    );
}

/// Todo código inicial compila: o aluno nunca abre um exercício já com erro.
#[test]
fn todo_codigo_inicial_compila() {
    let mut lista = todos();
    exercicios(&raiz().join("exemplos/exercicios"), &mut lista);
    let mut falhas = Vec::new();
    let mut confere = |nome: String, codigo: &str| {
        if let Err(ds) = gandr_cli::compilar(codigo) {
            let erros: Vec<String> = ds
                .iter()
                .map(|d| format!("{} {}", d.codigo, d.mensagem))
                .collect();
            falhas.push(format!("{nome}: {}", erros.join("; ")));
        }
    };
    for p in &lista {
        let ex = Exercicio::ler(&p.join("exercicio.toml")).unwrap();
        confere(p.display().to_string(), &ex.arquivo_inicial);
    }
    // os exercícios de exemplo que o editor web leva
    for e in std::fs::read_dir(raiz().join("web/exemplos")).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_none_or(|x| x != "json") {
            continue;
        }
        let j = gandr_cli::json::Json::ler(&std::fs::read_to_string(&p).unwrap()).unwrap();
        if let Some(c) = j.obter("arquivo_inicial").and_then(|c| c.texto()) {
            confere(p.display().to_string(), c);
        }
    }
    assert!(falhas.is_empty(), "{}", falhas.join("\n"));
}

fn sem_acentos(t: &str) -> String {
    let com = "áàâãéêíóôõúçÁÀÂÃÉÊÍÓÔÕÚÇ";
    let sem = "aaaaeeiooouc AAAAEEIOOOUC".replace(' ', "");
    t.chars()
        .map(|c| {
            com.chars()
                .position(|x| x == c)
                .map_or(c, |i| sem.chars().nth(i).unwrap())
        })
        .collect()
}

/// Os tokens de um código, com os das interpolações `${...}` no lugar delas.
fn tokens(codigo: &str, usados: &mut BTreeSet<String>) -> Vec<Tk> {
    let mut saida = Vec::new();
    for t in gandr_sintaxe::lexer::tokenizar(codigo, 0).0 {
        match t.tk {
            Tk::TextoInterpolado(partes) => {
                for p in partes {
                    if let ParteTexto::Codigo { texto, casas, .. } = p {
                        usados.insert("${...}".to_string());
                        if casas.is_some() {
                            usados.insert("${...:.2}".to_string());
                        }
                        saida.push(Tk::Virgula);
                        saida.extend(tokens(&texto, usados));
                        saida.push(Tk::Virgula);
                    }
                }
            }
            Tk::NovaLinha | Tk::Fim => {}
            t => saida.push(t),
        }
    }
    saida
}

/// O que um trecho de código usa da linguagem e da biblioteca: palavras
/// reservadas, chamadas (`leia()`), métodos (`.dividir()`), interpolação e
/// vetores. O que o próprio trecho declara fica de fora.
fn assuntos(codigo: &str) -> BTreeSet<String> {
    let mut usados = BTreeSet::new();
    let tks = tokens(codigo, &mut usados);
    let (mut livres, mut metodos) = (BTreeSet::new(), BTreeSet::new());
    let mut declarados = BTreeSet::new();
    for (i, t) in tks.iter().enumerate() {
        let antes = i.checked_sub(1).map(|a| &tks[a]);
        let chama = matches!(tks.get(i + 1), Some(Tk::AbreParen));
        match t {
            Tk::Nome(n) => {
                let n = sem_acentos(n);
                if matches!(antes, Some(Tk::Ponto)) {
                    if chama {
                        metodos.insert(n);
                    }
                } else if chama && !matches!(antes, Some(Tk::Funcao)) {
                    // `nome(...)` fora de uma expressão, dentro de uma classe,
                    // declara um método
                    if declara_metodo(&tks, i) {
                        declarados.insert(n);
                    } else {
                        livres.insert(n);
                    }
                } else {
                    declarados.insert(n);
                }
            }
            Tk::SetaDupla => {
                usados.insert("=>".into());
            }
            Tk::AbreColchete => {
                usados.insert("[ ]".into());
            }
            Tk::Reservada(p) => {
                usados.insert(sem_acentos(p));
            }
            t if t.eh_palavra_reservada() => {
                usados.insert(t.simbolo().to_string());
            }
            _ => {}
        }
    }
    usados.extend(livres.difference(&declarados).map(|n| format!("{n}()")));
    usados.extend(metodos.difference(&declarados).map(|n| format!(".{n}()")));
    usados
}

/// Se o nome em `i`, seguido de `(`, declara um método: depois do `)` vem um
/// tipo ou um bloco, ou ele é um método sem corpo de uma interface.
fn declara_metodo(tks: &[Tk], i: usize) -> bool {
    let mut fundo = 0;
    for (j, t) in tks.iter().enumerate().skip(i + 1) {
        match t {
            Tk::AbreParen => fundo += 1,
            Tk::FechaParen => {
                fundo -= 1;
                if fundo == 0 {
                    return matches!(tks.get(j + 1), Some(Tk::DoisPontos | Tk::AbreChave));
                }
            }
            _ => {}
        }
    }
    false
}

/// Nenhum gabarito usa algo que o livro só mostra num capítulo posterior ao da
/// pasta do exercício. O que o código inicial já entrega pronto não conta.
#[test]
fn exercicios_seguem_a_ordem_do_livro() {
    let mut primeiro: BTreeMap<String, u32> = BTreeMap::new();
    let mut capitulos: Vec<PathBuf> = std::fs::read_dir(raiz().join("docs/livro"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    capitulos.sort();
    for p in capitulos {
        let nome = p.file_name().unwrap().to_string_lossy().to_string();
        let Some(n) = nome.get(..2).and_then(|n| n.parse::<u32>().ok()) else {
            continue;
        };
        let texto = std::fs::read_to_string(&p).unwrap();
        let mut bloco: Option<(bool, String)> = None;
        for linha in texto.lines() {
            if let Some(info) = linha.strip_prefix("```") {
                match bloco.take() {
                    Some((true, codigo)) => {
                        for a in assuntos(&codigo) {
                            primeiro.entry(a).or_insert(n);
                        }
                    }
                    Some(_) => {}
                    None => {
                        let vale = info.starts_with("gandr") && !info.contains("erro");
                        bloco = Some((vale, String::new()));
                    }
                }
            } else if let Some((_, codigo)) = &mut bloco {
                codigo.push_str(linha);
                codigo.push('\n');
            } else {
                // tabelas e frases mostram funções entre crases: `v.trocar(i, j)`
                for trecho in linha.split('`').skip(1).step_by(2) {
                    for a in assuntos(trecho) {
                        if a.ends_with("()") {
                            primeiro.entry(a).or_insert(n);
                        }
                    }
                }
            }
        }
    }
    let mut falhas = Vec::new();
    for p in todos() {
        let pasta = p.parent().unwrap().file_name().unwrap().to_string_lossy();
        let capitulo: u32 = pasta[..2].parse().unwrap();
        let ex = Exercicio::ler(&p.join("exercicio.toml")).unwrap();
        let pronto = assuntos(&ex.arquivo_inicial);
        let gabarito = std::fs::read_to_string(p.join("professor/gabarito.gandr")).unwrap();
        for a in assuntos(&gabarito).difference(&pronto) {
            let onde = match primeiro.get(a) {
                Some(n) if *n <= capitulo => continue,
                Some(n) => format!("o livro só mostra no capítulo {n}"),
                None => "o livro não mostra".to_string(),
            };
            falhas.push(format!("{}: `{a}`, que {onde}", p.display()));
        }
    }
    assert!(
        falhas.is_empty(),
        "{} usos fora de ordem:\n{}",
        falhas.len(),
        falhas.join("\n")
    );
}

/// `web/exercicios.json`: o banco como o editor web mostra, por capítulo do
/// livro, com os testes ocultos marcados (`"oculto": true`) para a correção de
/// quem estuda sozinho. `GANDR_ATUALIZAR=1` grava o arquivo de novo.
#[test]
fn exercicios_do_editor_em_dia() {
    use gandr_cli::json::Json;
    let base = raiz().join("exercicios");
    let mut capitulos: BTreeMap<u32, (String, Vec<Json>)> = BTreeMap::new();
    for p in todos() {
        let rel = p.strip_prefix(&base).unwrap();
        let partes: Vec<String> = rel
            .components()
            .map(|c| c.as_os_str().to_string_lossy().to_string())
            .collect();
        let numero: u32 = partes[1][..2].parse().unwrap();
        let ex = Exercicio::ler(&p.join("exercicio.toml")).unwrap();
        let mut j = ex.json_publico();
        j.inserir("id", partes.join("/"));
        let testes = ex.testes.iter().map(|t| {
            let mut c = Json::objeto()
                .com("nome", t.nome.as_str())
                .com("entrada", t.entrada.as_str())
                .com("saida", t.saida.as_str())
                .com("peso", t.peso);
            if t.oculto {
                c.inserir("oculto", true);
            }
            c
        });
        j.inserir("testes", Json::Lista(testes.collect()));
        capitulos
            .entry(numero)
            .or_insert_with(|| (partes[0].clone(), Vec::new()))
            .1
            .push(j);
    }
    let mut lista = Vec::new();
    for (numero, (disciplina, exercicios)) in capitulos {
        let arquivo = std::fs::read_dir(raiz().join("docs/livro"))
            .unwrap()
            .map(|e| e.unwrap().path())
            .find(|p| {
                let n = p.file_name().unwrap().to_string_lossy();
                n.starts_with(&format!("{numero:02}-"))
            })
            .unwrap_or_else(|| panic!("falta o capítulo {numero} do livro"));
        let texto = std::fs::read_to_string(&arquivo).unwrap();
        let titulo = texto
            .lines()
            .next()
            .and_then(|l| l.split_once(". "))
            .map(|(_, t)| t.trim().to_string())
            .unwrap();
        lista.push(
            Json::objeto()
                .com("numero", numero as f64)
                .com("titulo", titulo.as_str())
                .com("disciplina", disciplina.as_str())
                .com(
                    "livro",
                    arquivo.file_stem().unwrap().to_string_lossy().as_ref(),
                )
                .com("exercicios", Json::Lista(exercicios)),
        );
    }
    // um exercício por linha: o arquivo fica pequeno e o git mostra o que mudou
    let novo = Json::objeto()
        .com("capitulos", Json::Lista(lista))
        .escrever()
        .replace("{\"formato\"", "\n{\"formato\"")
        + "\n";
    let caminho = raiz().join("web/exercicios.json");
    if std::env::var_os("GANDR_ATUALIZAR").is_some() {
        std::fs::write(&caminho, &novo).unwrap();
    }
    let atual = std::fs::read_to_string(&caminho).unwrap_or_default();
    assert!(
        atual.replace("\r\n", "\n") == novo,
        "web/exercicios.json está velho; rode GANDR_ATUALIZAR=1 cargo test -p gandr_cli --test banco_exercicios"
    );
}
