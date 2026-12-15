//! Comandos de ensino: `gandr testar`, `gandr exercicio` e `gandr corrigir`.

use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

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

Roda os arquivos *.teste.gandr (sem argumentos, procura na pasta atual) e os
blocos @exemplo dos comentários de documentação dos outros arquivos .gandr.

  --filtro <texto>       só os testes cujo nome contém o texto
  --formato <f>          texto (padrão), tap, junit ou json
  --saida <arquivo>      grava o resultado num arquivo em vez da tela
  --cobertura            mostra a cobertura por linha e grava cobertura.lcov
  --lcov <arquivo>       grava a cobertura LCOV neste arquivo (liga --cobertura)
  --passos <n>           limite de passos de cada teste (padrão 10000000)
";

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
    ];
    for a in args {
        if a.starts_with("--") && !com_valor.contains(&a.as_str()) && a != "--cobertura" {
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
    let lcov = valor_de(args, &["--lcov"]);
    let com_cobertura = lcov.is_some() || args.iter().any(|a| a == "--cobertura");
    let saida = valor_de(args, &["--saida", "--saída"]);
    let alvos = posicionais(args, &com_valor);
    for a in &alvos {
        if !Path::new(a).exists() {
            eprintln!("erro: não encontrei {a:?}");
            return ExitCode::from(66);
        }
    }
    let mut arquivos = testes::achar_arquivos(&alvos);
    let com_exemplos = gandr_cli::doctest::achar_arquivos(&alvos);
    // um arquivo comum passado pelo nome, com exemplos e sem testes, roda só os exemplos
    arquivos.retain(|p| !com_exemplos.contains(p) || gandr_cli::doctest::usa_testes(p));
    if arquivos.is_empty() && com_exemplos.is_empty() {
        eprintln!(
            "nenhum arquivo de teste encontrado (os testes ficam em arquivos que terminam em .teste.gandr)"
        );
        return ExitCode::from(1);
    }
    let opcoes = OpcoesTestes {
        filtro: valor_de(args, &["--filtro"]),
        passos_por_teste: passos,
        estilo: Some(estilo()),
    };
    let inicio = Instant::now();
    let mut cobertura = Cobertura::default();
    let mut resultados: Vec<_> = arquivos
        .iter()
        .map(|p| {
            testes::testar_arquivo(
                p,
                &opcoes,
                if com_cobertura {
                    Some(&mut cobertura)
                } else {
                    None
                },
            )
        })
        .collect();
    // exemplos (@exemplo) dos comentários de documentação
    for p in &com_exemplos {
        let r = gandr_cli::doctest::testar_arquivo(p, &opcoes);
        if !r.testes.is_empty() {
            resultados.push(r);
        }
    }
    let total = inicio.elapsed();
    let falhou = resultados.iter().any(|r| r.falhou());
    let cores = Cores(
        saida.is_none()
            && std::env::var_os("NO_COLOR").is_none()
            && std::io::stdout().is_terminal(),
    );
    let texto = match formato.as_str() {
        "tap" => testes::tap(&testes::suites(&resultados)),
        "junit" => testes::junit(&testes::suites(&resultados)),
        "json" => testes::formato_json(&resultados, total),
        _ => testes::formato_texto(&resultados, total, cores),
    };
    match &saida {
        Some(destino) => {
            if let Err(c) = gravar(Path::new(destino), &texto) {
                return c;
            }
            let todos = testes::todos(&resultados);
            eprintln!(
                "{} (resultado em {destino})",
                gandr_padrao::testador::texto_resumo(&todos)
            );
        }
        None => print!("{texto}"),
    }
    if com_cobertura {
        let visivel = |n: &str| caminho_visivel(Path::new(n));
        let resumo = cobertura.resumo(&visivel);
        if saida.is_none() && formato == "texto" {
            print!("\n{resumo}");
        } else {
            eprint!("\n{resumo}");
        }
        let destino = lcov.unwrap_or_else(|| "cobertura.lcov".into());
        if let Err(c) = gravar(Path::new(&destino), &cobertura.lcov(&visivel)) {
            return c;
        }
        eprintln!("cobertura LCOV gravada em {destino}");
    }
    if falhou {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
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
  --similaridade[=<x>]   compara as respostas pela árvore sintática e grava
                         similaridade.csv e similaridade.md com os pares de
                         semelhança acima de x (padrão 0.8; aceita 0.8 ou 80)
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
    let com_valor = ["--saida", "--saída", "--formato"];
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
            let absoluta = std::fs::canonicalize(&pasta).unwrap_or_else(|_| pasta.clone());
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
        let (n, csv, md) = corretor::similaridade(&ex, &correcoes, limiar, anterior.as_deref());
        if let Err(c) = gravar(&planilha, &csv) {
            return c;
        }
        if let Err(c) = gravar(&destino.join("similaridade.md"), &md) {
            return c;
        }
        println!(
            "similaridade: {} acima de {:.0}% em {} (revise antes de concluir qualquer coisa)",
            match n {
                0 => "nenhum par".to_string(),
                1 => "1 par".to_string(),
                n => format!("{n} pares"),
            },
            limiar * 100.0,
            corretor::mostrar_caminho(&planilha)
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
