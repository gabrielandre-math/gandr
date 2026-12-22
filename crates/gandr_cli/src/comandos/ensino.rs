//! Comandos de ensino: `gandr testar`, `gandr exercicio` e `gandr corrigir`.

use std::collections::BTreeMap;
use std::io::{IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant, SystemTime};

use gandr_cli::cobertura::Cobertura;
use gandr_cli::corretor;
use gandr_cli::exercicio::{arquivos_de_exemplo, json_bonito, Exercicio};
use gandr_cli::testes::{self, caminho_visivel, Cores, OpcoesTestes};

use super::{posicionais, valor_de};
use crate::estilo;

fn gravar(destino: &Path, texto: &str) -> Result<(), ExitCode> {
    if let Some(pai) = destino.parent() {
        if !pai.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(pai);
        }
    }
    std::fs::write(destino, texto).map_err(|e| {
        eprintln!(
            "erro: não consegui gravar {}: {}",
            destino.display(),
            gandr_diagnosticos::erro_sistema(&e)
        );
        ExitCode::from(73)
    })
}

fn numero(args: &[String], nomes: &[&str]) -> Result<Option<u64>, ExitCode> {
    match valor_de(args, nomes) {
        None => Ok(None),
        Some(t) => match t.replace(['_', '.'], "").parse::<u64>() {
            Ok(n) if n > 0 => Ok(Some(n)),
            _ => {
                eprintln!("erro: {} precisa de um número inteiro positivo", nomes[0]);
                Err(ExitCode::from(64))
            }
        },
    }
}

const AJUDA_TESTAR: &str = "\
Uso: gandr testar [arquivos ou pastas] [opções]

Roda os arquivos *.teste.gandr (sem argumentos, procura nas pastas da seção
[testes] do pacote.toml, ou na pasta atual) e os blocos @exemplo dos
comentários de documentação dos outros arquivos .gandr.

  --filtro <texto>       só os testes cujo nome contém o texto; pode repetir,
                         e =nome exige o nome completo
  --formato <f>          texto (padrão), tap, junit ou json
  --saida <arquivo>      grava o resultado num arquivo em vez da tela
  --cobertura            mostra a cobertura por linha e grava cobertura.lcov
                         (linhas, funções e ramos)
  --lcov <arquivo>       grava a cobertura LCOV neste arquivo (liga --cobertura)
  --passos <n>           limite de passos de cada teste (padrão 10000000)
  --limite-tempo <ms>    tempo máximo de cada teste, em milissegundos
  --observar             roda de novo a cada arquivo .gandr salvo (Ctrl+C sai)

No pacote.toml:
  [testes]
  pastas = [\"testes\"]
  limite_tempo_ms = 2000
  passos = 1000000
";

/// Tudo o que uma rodada de `gandr testar` precisa.
struct ConfigTestar {
    formato: String,
    saida: Option<String>,
    lcov: Option<String>,
    com_cobertura: bool,
    alvos: Vec<String>,
    opcoes: OpcoesTestes,
}

/// Junta os `--filtro` repetidos, um por linha (basta um aceitar o teste).
fn filtros_de(args: &[String]) -> Option<String> {
    let v: Vec<&str> = args
        .windows(2)
        .filter(|w| w[0] == "--filtro")
        .map(|w| w[1].as_str())
        .collect();
    (!v.is_empty()).then(|| v.join("\n"))
}

/// `gandr testar [arquivos ou pastas]`.
pub fn cmd_testar(args: &[String]) -> ExitCode {
    if args.iter().any(|a| a == "--ajuda" || a == "-h") {
        print!("{AJUDA_TESTAR}");
        return ExitCode::SUCCESS;
    }
    let com_valor = [
        "--filtro",
        "--formato",
        "--saida",
        "--saída",
        "--lcov",
        "--passos",
        "--limite-tempo",
    ];
    let sem_valor = ["--cobertura", "--observar"];
    for a in args {
        if a.starts_with("--")
            && !com_valor.contains(&a.as_str())
            && !sem_valor.contains(&a.as_str())
        {
            eprintln!("erro: opção desconhecida {a:?}\n");
            eprint!("{AJUDA_TESTAR}");
            return ExitCode::from(64);
        }
    }
    let formato = valor_de(args, &["--formato"]).unwrap_or_else(|| "texto".into());
    if !["texto", "tap", "junit", "json"].contains(&formato.as_str()) {
        eprintln!("erro: formato {formato:?} desconhecido (use texto, tap, junit ou json)");
        return ExitCode::from(64);
    }
    let passos = match numero(args, &["--passos"]) {
        Ok(n) => n,
        Err(c) => return c,
    };
    let limite_tempo = match numero(args, &["--limite-tempo"]) {
        Ok(n) => n,
        Err(c) => return c,
    };
    let lcov = valor_de(args, &["--lcov"]);
    let com_cobertura = lcov.is_some() || args.iter().any(|a| a == "--cobertura");
    let saida = valor_de(args, &["--saida", "--saída"]);
    let mut alvos = posicionais(args, &com_valor);
    for a in &alvos {
        if !Path::new(a).exists() {
            eprintln!("erro: não encontrei {a:?}");
            return ExitCode::from(66);
        }
    }
    // A seção [testes] do pacote.toml mais próximo completa o que a linha
    // de comando não disse.
    let base = alvos
        .first()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let base = gandr_pacotes::caminho_real(&base).unwrap_or(base);
    let pacote = match gandr_cli::pacote::achar(&base, &gandr_cli::ler_do_disco) {
        Ok(p) => p,
        Err((arquivo, erro)) => {
            eprintln!("erro: {}: {erro}", arquivo.display());
            return ExitCode::from(65);
        }
    };
    let config = pacote
        .as_ref()
        .map(|p| p.testes.clone())
        .unwrap_or_default();
    if alvos.is_empty() {
        if let Some(p) = &pacote {
            for pasta in &config.pastas {
                let c = p.pasta.join(pasta);
                if c.exists() {
                    let c = gandr_pacotes::caminho_real(&c).unwrap_or(c);
                    let visivel = caminho_visivel(&c);
                    alvos.push(if visivel.is_empty() {
                        ".".to_string()
                    } else {
                        visivel
                    });
                }
            }
        }
    }
    let config = ConfigTestar {
        formato,
        saida,
        lcov,
        com_cobertura,
        alvos,
        opcoes: OpcoesTestes {
            filtro: filtros_de(args),
            passos_por_teste: passos.or(config.passos),
            estilo: Some(estilo()),
            limite_tempo: limite_tempo
                .or(config.limite_tempo_ms)
                .map(Duration::from_millis),
        },
    };
    if args.iter().any(|a| a == "--observar") {
        return observar(&config);
    }
    match rodada(&config) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(c) => c,
    }
}

/// Roda todos os testes uma vez. `Ok(true)`: tudo passou.
fn rodada(c: &ConfigTestar) -> Result<bool, ExitCode> {
    let mut arquivos = testes::achar_arquivos(&c.alvos);
    let com_exemplos = gandr_cli::doctest::achar_arquivos(&c.alvos);
    // um arquivo comum passado pelo nome, com exemplos e sem testes, roda só os exemplos
    arquivos.retain(|p| !com_exemplos.contains(p) || gandr_cli::doctest::usa_testes(p));
    if arquivos.is_empty() && com_exemplos.is_empty() {
        eprintln!(
            "nenhum arquivo de teste encontrado (os testes ficam em arquivos que terminam em .teste.gandr)"
        );
        return Ok(false);
    }
    let inicio = Instant::now();
    let mut cobertura = Cobertura::default();
    let mut resultados: Vec<_> = arquivos
        .iter()
        .map(|p| {
            testes::testar_arquivo(
                p,
                &c.opcoes,
                if c.com_cobertura {
                    Some(&mut cobertura)
                } else {
                    None
                },
            )
        })
        .collect();
    // exemplos (@exemplo) dos comentários de documentação
    for p in &com_exemplos {
        let r = gandr_cli::doctest::testar_arquivo(p, &c.opcoes);
        if !r.testes.is_empty() {
            resultados.push(r);
        }
    }
    let total = inicio.elapsed();
    let falhou = resultados.iter().any(|r| r.falhou());
    let cores = Cores(
        c.saida.is_none()
            && std::env::var_os("NO_COLOR").is_none()
            && std::io::stdout().is_terminal(),
    );
    let texto = match c.formato.as_str() {
        "tap" => testes::tap(&testes::suites(&resultados)),
        "junit" => testes::junit(&testes::suites(&resultados)),
        "json" => testes::formato_json(&resultados, total),
        _ => testes::formato_texto(&resultados, total, cores),
    };
    match &c.saida {
        Some(destino) => {
            gravar(Path::new(destino), &texto)?;
            let todos = testes::todos(&resultados);
            eprintln!(
                "{} (resultado em {destino})",
                gandr_padrao::testador::texto_resumo(&todos)
            );
        }
        None => print!("{texto}"),
    }
    if c.com_cobertura {
        let visivel = |n: &str| caminho_visivel(Path::new(n));
        let resumo = cobertura.resumo(&visivel);
        if c.saida.is_none() && c.formato == "texto" {
            print!("\n{resumo}");
        } else {
            eprint!("\n{resumo}");
        }
        let destino = c.lcov.clone().unwrap_or_else(|| "cobertura.lcov".into());
        gravar(Path::new(&destino), &cobertura.lcov(&visivel))?;
        eprintln!("cobertura LCOV gravada em {destino}");
    }
    let _ = std::io::stdout().flush();
    Ok(!falhou)
}

/// Data de modificação de cada arquivo `.gandr` (e `pacote.toml`) das pastas.
fn retrato_das_pastas(alvos: &[String]) -> BTreeMap<PathBuf, SystemTime> {
    fn visitar(p: &Path, saida: &mut BTreeMap<PathBuf, SystemTime>, fundo: usize) {
        if fundo > 12 {
            return;
        }
        if p.is_dir() {
            let Ok(ler) = std::fs::read_dir(p) else {
                return;
            };
            for e in ler.flatten() {
                let c = e.path();
                let oculto = c
                    .file_name()
                    .is_some_and(|n| n.to_string_lossy().starts_with('.'));
                if !oculto {
                    visitar(&c, saida, fundo + 1);
                }
            }
        } else if p.extension().is_some_and(|e| e == "gandr")
            || p.file_name().is_some_and(|n| n == "pacote.toml")
        {
            if let Ok(m) = std::fs::metadata(p).and_then(|m| m.modified()) {
                saida.insert(p.to_path_buf(), m);
            }
        }
    }
    let mut saida = BTreeMap::new();
    if alvos.is_empty() {
        visitar(Path::new("."), &mut saida, 0);
    }
    for a in alvos {
        // Num arquivo, observa a pasta dele (o código testado mora ao lado).
        let p = Path::new(a);
        let pasta = if p.is_dir() {
            p.to_path_buf()
        } else {
            p.parent()
                .filter(|q| !q.as_os_str().is_empty())
                .map(Path::to_path_buf)
                .unwrap_or_else(|| PathBuf::from("."))
        };
        visitar(&pasta, &mut saida, 0);
    }
    saida
}

/// `gandr testar --observar`: roda, espera um arquivo mudar e roda de novo.
/// `GANDR_OBSERVAR_RODADAS` limita as rodadas (para os testes da própria CLI).
fn observar(c: &ConfigTestar) -> ExitCode {
    let maximo: Option<usize> = std::env::var("GANDR_OBSERVAR_RODADAS")
        .ok()
        .and_then(|v| v.parse().ok());
    let mut rodadas = 0usize;
    loop {
        let antes = retrato_das_pastas(&c.alvos);
        let passou = match rodada(c) {
            Ok(p) => p,
            Err(codigo) => return codigo,
        };
        rodadas += 1;
        if maximo.is_some_and(|m| rodadas >= m) {
            return if passou {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            };
        }
        eprintln!(
            "\nobservando os arquivos .gandr; salve um arquivo para rodar de novo (Ctrl+C sai)"
        );
        loop {
            std::thread::sleep(Duration::from_millis(300));
            let agora = retrato_das_pastas(&c.alvos);
            if agora != antes {
                let mudou: Vec<String> = agora
                    .iter()
                    .filter(|(p, m)| antes.get(*p) != Some(m))
                    .map(|(p, _)| caminho_visivel(p))
                    .chain(
                        antes
                            .keys()
                            .filter(|p| !agora.contains_key(*p))
                            .map(|p| caminho_visivel(p)),
                    )
                    .collect();
                eprintln!("\n── mudou: {} ──\n", mudou.join(", "));
                break;
            }
        }
    }
}

const AJUDA_EXERCICIO: &str = "\
Uso:
  gandr exercicio novo <pasta>                   cria um exercício de exemplo
  gandr exercicio empacotar <exercicio.toml>     gera o JSON para o editor web
        --saida <arquivo>                        (padrão: exercicio.json ao lado)
  gandr exercicio verificar <exercicio.toml>     só confere se o exercício está bem escrito
";

/// `gandr exercicio novo|empacotar|verificar`.
pub fn cmd_exercicio(args: &[String]) -> ExitCode {
    let pos = posicionais(args, &["--saida", "--saída"]);
    match pos.first().map(String::as_str) {
        Some("novo") => {
            let Some(pasta) = pos.get(1) else {
                eprintln!("erro: diga a pasta, por exemplo: gandr exercicio novo maior-de-dois");
                return ExitCode::from(64);
            };
            let pasta = PathBuf::from(pasta);
            if pasta.join("exercicio.toml").exists() {
                eprintln!("erro: {} já tem um exercicio.toml", pasta.display());
                return ExitCode::from(73);
            }
            for (nome, texto) in arquivos_de_exemplo() {
                if let Err(c) = gravar(&pasta.join(nome), texto) {
                    return c;
                }
            }
            println!("exercício criado em {}", pasta.display());
            println!("  {}", pasta.join("exercicio.toml").display());
            println!("  {}", pasta.join("testes_resposta.gandr").display());
            println!(
                "  {}",
                pasta.join("respostas").join("exemplo.gandr").display()
            );
            println!(
                "\nPara corrigir: gandr corrigir {} {}",
                pasta.join("exercicio.toml").display(),
                pasta.join("respostas").display()
            );
            ExitCode::SUCCESS
        }
        Some("empacotar") | Some("verificar") => {
            let empacotar = pos[0] == "empacotar";
            let Some(arquivo) = pos.get(1) else {
                eprintln!(
                    "erro: diga o arquivo, por exemplo: gandr exercicio {} exercicio.toml",
                    pos[0]
                );
                return ExitCode::from(64);
            };
            let caminho = Path::new(arquivo);
            let ex = match Exercicio::ler(caminho) {
                Ok(e) => e,
                Err(m) => {
                    eprintln!("erro E2133: {m}");
                    return ExitCode::from(1);
                }
            };
            if !empacotar {
                let ocultos = ex.testes.iter().filter(|t| t.oculto).count();
                println!(
                    "{}: {} testes ({} ocultos){}",
                    ex.titulo,
                    ex.testes.len(),
                    ocultos,
                    if ex.testes_gandr.is_some() {
                        ", mais os testes em Gandr"
                    } else {
                        ""
                    }
                );
                return ExitCode::SUCCESS;
            }
            let destino = valor_de(args, &["--saida", "--saída"])
                .map(PathBuf::from)
                .unwrap_or_else(|| caminho.with_file_name("exercicio.json"));
            if let Err(c) = gravar(&destino, &json_bonito(&ex.json_publico())) {
                return c;
            }
            let ocultos = ex.testes.iter().filter(|t| t.oculto).count();
            let publicos = ex.testes.len() - ocultos;
            println!(
                "exercício empacotado em {} ({} {}; {} {} de fora)",
                destino.display(),
                publicos,
                if publicos == 1 {
                    "teste público"
                } else {
                    "testes públicos"
                },
                ocultos,
                if ocultos == 1 {
                    "oculto ficou"
                } else {
                    "ocultos ficaram"
                }
            );
            ExitCode::SUCCESS
        }
        Some("--ajuda") | Some("ajuda") | None => {
            print!("{AJUDA_EXERCICIO}");
            if pos.is_empty() {
                ExitCode::from(64)
            } else {
                ExitCode::SUCCESS
            }
        }
        Some(outro) => {
            eprintln!("erro: subcomando {outro:?} desconhecido\n");
            eprint!("{AJUDA_EXERCICIO}");
            ExitCode::from(64)
        }
    }
}

const AJUDA_CORRIGIR: &str = "\
Uso: gandr corrigir <exercicio.toml> <pasta de respostas> [opções]

Corrige cada resposta (.gandr, e também .alg, .por e .delegua) e grava
notas.csv e um relatório por aluno em relatorios/.

  --saida <pasta>        onde gravar (padrão: correcao/ ao lado da pasta de respostas)
  --formato <f>          também grava junit (correcao.xml) ou tap (correcao.tap)
  --similaridade[=<x>]   compara as respostas duas a duas (tokens normalizados,
                         winnowing e estrutura da árvore) e grava
                         similaridade.html (trechos coincidentes lado a lado),
                         similaridade.csv e similaridade.md com os pares de
                         semelhança acima de x (padrão 0.8; aceita 0.8 ou 80)
  --base <arquivo>       código dado pelo professor, descontado na
                         similaridade (padrão: o arquivo inicial do exercício)
";

/// Acrescenta uma linha por correção ao registro da prova (cria o arquivo,
/// com o cabeçalho, na primeira vez).
fn registrar_prova(registro: &Path, correcoes: &[corretor::Correcao]) -> Result<(), ExitCode> {
    use gandr_cli::prova;
    use std::io::Write;
    if let Some(pai) = registro.parent() {
        let _ = std::fs::create_dir_all(pai);
    }
    let novo = !registro.exists();
    let quando = prova::agora();
    let mut texto = String::new();
    if novo {
        texto.push_str(prova::CABECALHO);
    }
    for c in correcoes {
        texto.push_str(&prova::linha_de_registro(c, quando));
    }
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(registro)
        .and_then(|mut f| f.write_all(texto.as_bytes()))
        .map_err(|e| {
            eprintln!(
                "erro: não consegui gravar {}: {}",
                registro.display(),
                gandr_diagnosticos::erro_sistema(&e)
            );
            ExitCode::from(73)
        })
}

/// `gandr corrigir exercicio.toml respostas/`.
pub fn cmd_corrigir(args: &[String]) -> ExitCode {
    if args.iter().any(|a| a == "--ajuda" || a == "-h") {
        print!("{AJUDA_CORRIGIR}");
        return ExitCode::SUCCESS;
    }
    let com_valor = ["--saida", "--saída", "--formato", "--base"];
    let pos = posicionais(args, &com_valor);
    let (Some(arquivo), Some(pasta)) = (pos.first(), pos.get(1)) else {
        eprint!("{AJUDA_CORRIGIR}");
        return ExitCode::from(64);
    };
    let formato = valor_de(args, &["--formato"]);
    if let Some(f) = &formato {
        if !["junit", "tap", "texto"].contains(&f.as_str()) {
            eprintln!("erro: formato {f:?} desconhecido (use junit ou tap)");
            return ExitCode::from(64);
        }
    }
    let ex = match Exercicio::ler(Path::new(arquivo)) {
        Ok(e) => e,
        Err(m) => {
            eprintln!("erro E2133: {m}");
            return ExitCode::from(1);
        }
    };
    let pasta = PathBuf::from(pasta);
    let respostas = match corretor::respostas_da_pasta(&pasta) {
        Ok(v) => v,
        Err(m) => {
            eprintln!("erro: {m}");
            return ExitCode::from(66);
        }
    };
    if respostas.is_empty() {
        eprintln!(
            "erro: nenhuma resposta (.gandr, .alg, .por ou .delegua) em {}",
            pasta.display()
        );
        return ExitCode::from(1);
    }
    let destino = valor_de(args, &["--saida", "--saída"])
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let absoluta = gandr_pacotes::caminho_real(&pasta).unwrap_or_else(|_| pasta.clone());
            absoluta
                .parent()
                .map(|p| p.join("correcao"))
                .unwrap_or_else(|| PathBuf::from("correcao"))
        });
    let similaridade = match args.iter().find(|a| a.starts_with("--similaridade")) {
        None => None,
        Some(a) => {
            match a.strip_prefix("--similaridade").unwrap_or("") {
                "" => Some(gandr_cli::similaridade::LIMIAR_PADRAO),
                resto => match resto
                    .strip_prefix('=')
                    .and_then(gandr_cli::similaridade::limiar_de)
                {
                    Some(x) => Some(x),
                    None => {
                        eprintln!("erro: --similaridade=<x> precisa de um número de 0 a 1 (ou de 0 a 100)");
                        return ExitCode::from(64);
                    }
                },
            }
        }
    };
    let inicio = Instant::now();
    let correcoes = corretor::corrigir_todas(&ex, &respostas);
    let duracao = inicio.elapsed();

    if let Err(c) = gravar(&destino.join("notas.csv"), &corretor::csv(&correcoes)) {
        return c;
    }
    let pasta_rel = destino.join("relatorios");
    for (c, nome) in correcoes
        .iter()
        .zip(corretor::nomes_de_relatorio(&correcoes))
    {
        if let Err(e) = gravar(&pasta_rel.join(nome), &corretor::relatorio(&ex, c)) {
            return e;
        }
    }
    match formato.as_deref() {
        Some("junit") => {
            if let Err(c) = gravar(
                &destino.join("correcao.xml"),
                &testes::junit(&corretor::suites(&correcoes)),
            ) {
                return c;
            }
        }
        Some("tap") => {
            if let Err(c) = gravar(
                &destino.join("correcao.tap"),
                &testes::tap(&corretor::suites(&correcoes)),
            ) {
                return c;
            }
        }
        _ => {}
    }
    if let Some(limiar) = similaridade {
        let planilha = destino.join("similaridade.csv");
        let anterior = std::fs::read_to_string(&planilha).ok();
        let base = match valor_de(args, &["--base"]) {
            Some(b) => match std::fs::read_to_string(&b) {
                Ok(t) => Some(t.replace("\r\n", "\n")),
                Err(e) => {
                    eprintln!(
                        "erro: não consegui ler {}: {}",
                        b,
                        gandr_diagnosticos::erro_sistema(&e)
                    );
                    return ExitCode::from(66);
                }
            },
            None => None,
        };
        let r = corretor::similaridade(
            &ex,
            &correcoes,
            limiar,
            anterior.as_deref(),
            base.as_deref(),
        );
        for (nome, texto) in [
            ("similaridade.csv", &r.csv),
            ("similaridade.md", &r.md),
            ("similaridade.html", &r.html),
        ] {
            if let Err(c) = gravar(&destino.join(nome), texto) {
                return c;
            }
        }
        println!(
            "similaridade: {} acima de {:.0}% em {} (revise antes de concluir qualquer coisa)",
            match r.pares {
                0 => "nenhum par".to_string(),
                1 => "1 par".to_string(),
                n => format!("{n} pares"),
            },
            limiar * 100.0,
            corretor::mostrar_caminho(&destino.join("similaridade.html"))
        );
    }
    if ex.modo_prova {
        let registro = destino.join("prova.log");
        if let Err(c) = registrar_prova(&registro, &correcoes) {
            return c;
        }
        println!(
            "modo prova: execuções registradas em {}",
            corretor::mostrar_caminho(&registro)
        );
    }
    print!("{}", corretor::tabela(&correcoes));
    let media = correcoes.iter().map(|c| c.nota).sum::<f64>() / correcoes.len() as f64;
    println!(
        "\n{} em {}, média {}",
        if correcoes.len() == 1 {
            "1 resposta corrigida".to_string()
        } else {
            format!("{} respostas corrigidas", correcoes.len())
        },
        testes::texto_duracao(duracao),
        format!("{media:.1}").replace('.', ",")
    );
    println!(
        "notas em {}, relatórios em {}",
        corretor::mostrar_caminho(&destino.join("notas.csv")),
        corretor::mostrar_caminho(&pasta_rel)
    );
    ExitCode::SUCCESS
}
