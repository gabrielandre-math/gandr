//! `gandr pacote ...` (também `gandr pacotes ...`): o gerenciador de pacotes.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use gandr_pacotes::manifesto::{Origem, RefGit};
use gandr_pacotes::projeto::{self, Atualizar, Casa, Instalacao, Publicacao};
use gandr_pacotes::registro::Registro;

use super::{posicionais, valor_de};

const USO: &str = "\
uso: gandr pacote <comando>

  novo <nome>                      cria a pasta de um pacote novo
  adicionar <nome>[@versão]        põe uma dependência no pacote.toml e instala
        --git <url>                do GitHub (com --etiqueta, --commit ou --ramo)
        --caminho <pasta>          de uma pasta local
        --dev                      só para os testes (seção [dependencias-dev])
  remover <nome>                   tira uma dependência
  instalar                         resolve as versões, baixa e grava a pacote.trava
        --congelado                falha se a trava precisar mudar (para a CI)
  atualizar [nomes...]             procura versões mais novas dentro do permitido
  árvore                           mostra as dependências
  buscar [termo]                   procura pacotes no registro
  empacotar                        confere o pacote e gera o arquivo e a entrada do índice
  publicar                         publica no registro (num registro remoto, só prepara
                                   os arquivos do pedido de junção; nada é enviado)
        --registro <endereço>      outro registro (padrão: GANDR_REGISTRO ou o oficial)
";

fn erro(m: impl std::fmt::Display) -> ExitCode {
    eprintln!("erro: {m}");
    ExitCode::from(1)
}

/// A pasta do projeto: a do `pacote.toml` mais próximo, subindo a partir da
/// pasta atual.
fn pasta_do_projeto() -> Result<PathBuf, ExitCode> {
    let atual = std::env::current_dir().map_err(erro)?;
    let mut p: Option<&Path> = Some(&atual);
    while let Some(d) = p {
        if d.join("pacote.toml").is_file() {
            return Ok(d.to_path_buf());
        }
        p = d.parent();
    }
    Err(erro(
        "não achei um pacote.toml nesta pasta nem acima dela; crie um com `gandr pacote novo <nome>` ou `gandr novo projeto <pasta>`",
    ))
}

fn quantos(n: usize) -> String {
    if n == 1 {
        "1 pacote".into()
    } else {
        format!("{n} pacotes")
    }
}

fn relatar(i: &Instalacao) {
    for b in &i.baixados {
        println!("  baixado {b}");
    }
    if i.mudou {
        println!(
            "pacote.trava atualizada ({})",
            quantos(i.trava.pacotes.len())
        );
    } else if i.trava.pacotes.is_empty() {
        println!("nenhuma dependência para instalar");
    } else {
        println!(
            "tudo instalado ({}, a trava não mudou)",
            quantos(i.trava.pacotes.len())
        );
    }
}

pub fn cmd_pacote(args: &[String]) -> ExitCode {
    let Some(sub) = args.first() else {
        eprint!("{USO}");
        return ExitCode::from(64);
    };
    let resto = &args[1..];
    let casa = Casa::detectar();
    match sub.as_str() {
        "novo" => novo(resto),
        "adicionar" => adicionar(resto, &casa),
        "remover" => {
            let Some(nome) = posicionais(resto, &[]).into_iter().next() else {
                return erro("diga qual dependência remover: gandr pacote remover <nome>");
            };
            let pasta = match pasta_do_projeto() {
                Ok(p) => p,
                Err(c) => return c,
            };
            match projeto::remover(&pasta, &casa, &nome) {
                Ok(i) => {
                    println!("removido {nome}");
                    relatar(&i);
                    ExitCode::SUCCESS
                }
                Err(e) => erro(e),
            }
        }
        "instalar" => {
            let pasta = match pasta_do_projeto() {
                Ok(p) => p,
                Err(c) => return c,
            };
            let congelado = resto.iter().any(|a| a == "--congelado");
            match projeto::instalar(&pasta, &casa, &Atualizar::Nada, congelado) {
                Ok(i) => {
                    relatar(&i);
                    ExitCode::SUCCESS
                }
                Err(e) => erro(e),
            }
        }
        "atualizar" => {
            let pasta = match pasta_do_projeto() {
                Ok(p) => p,
                Err(c) => return c,
            };
            let nomes = posicionais(resto, &[]);
            let alvo = if nomes.is_empty() {
                Atualizar::Todos
            } else {
                Atualizar::Alguns(nomes)
            };
            let antes = projeto::ler_trava(&pasta).unwrap_or_default();
            match projeto::instalar(&pasta, &casa, &alvo, false) {
                Ok(i) => {
                    for p in &i.trava.pacotes {
                        match antes.obter(&p.nome) {
                            Some(a) if a.versao != p.versao => {
                                println!("  {} {} -> {}", p.nome, a.versao, p.versao)
                            }
                            None => println!("  {} {} (novo)", p.nome, p.versao),
                            _ => {}
                        }
                    }
                    relatar(&i);
                    ExitCode::SUCCESS
                }
                Err(e) => erro(e),
            }
        }
        "árvore" | "arvore" => {
            let pasta = match pasta_do_projeto() {
                Ok(p) => p,
                Err(c) => return c,
            };
            match projeto::arvore(&pasta) {
                Ok(t) => {
                    print!("{t}");
                    ExitCode::SUCCESS
                }
                Err(e) => erro(e),
            }
        }
        "buscar" => {
            let termo = posicionais(resto, &[]).join(" ");
            let endereco = casa.endereco_registro();
            let r = match Registro::abrir(&endereco, &casa.raiz, true) {
                Ok(r) => r,
                Err(e) => return erro(format!("não consegui abrir o registro {endereco}: {e}")),
            };
            let achados = r.buscar(&termo);
            if achados.is_empty() {
                println!("nenhum pacote com \"{termo}\" no registro {endereco}");
            }
            for (nome, v) in achados {
                match &v.descricao {
                    Some(d) => println!("{nome} {}  {d}", v.versao),
                    None => println!("{nome} {}", v.versao),
                }
            }
            ExitCode::SUCCESS
        }
        "empacotar" => {
            let pasta = match pasta_do_projeto() {
                Ok(p) => p,
                Err(c) => return c,
            };
            match projeto::empacotar(&pasta) {
                Ok(e) => {
                    let saida = pasta.join("alvo").join("pacote");
                    let arq = saida.join(format!("{}-{}.tar.gz", e.nome, e.versao));
                    let ind = saida.join(format!("{}-{}.indice.toml", e.nome, e.versao));
                    let gravar = std::fs::create_dir_all(&saida)
                        .and_then(|_| std::fs::write(&arq, &e.tar_gz))
                        .and_then(|_| std::fs::write(&ind, e.indice.para_texto()));
                    if let Err(x) = gravar {
                        return erro(format!("não consegui gravar em {}: {x}", saida.display()));
                    }
                    println!(
                        "empacotado {} {} ({} arquivos, soma {})",
                        e.nome,
                        e.versao,
                        e.arquivos.len(),
                        e.indice.soma
                    );
                    println!("  {}", arq.display());
                    println!("  {}", ind.display());
                    ExitCode::SUCCESS
                }
                Err(e) => erro(e),
            }
        }
        "publicar" => {
            let pasta = match pasta_do_projeto() {
                Ok(p) => p,
                Err(c) => return c,
            };
            let endereco =
                valor_de(resto, &["--registro"]).unwrap_or_else(|| casa.endereco_registro());
            match projeto::publicar(&pasta, &casa, &endereco) {
                Ok(Publicacao::Local { indice, arquivo }) => {
                    println!("publicado no registro {endereco}:");
                    println!("  {}", indice.display());
                    println!("  {}", arquivo.display());
                    ExitCode::SUCCESS
                }
                Ok(Publicacao::Preparada {
                    pasta: saida,
                    arquivos,
                    aviso,
                }) => {
                    if let Some(a) = aviso {
                        println!("aviso: {a}");
                    }
                    println!("o registro {endereco} é um repositório Git; nada foi enviado.");
                    println!("Preparei em {}:", saida.display());
                    for a in &arquivos {
                        println!("  {a}");
                    }
                    println!(
                        "\nPara publicar, abra um pedido de junção (PR) no repositório do índice:\n  1. faça um fork de {endereco} e clone o seu fork;\n  2. copie para ele os arquivos acima, nos mesmos caminhos;\n  3. faça um commit, envie para o seu fork e abra o PR.\nQuando o PR for aceito, `gandr pacote adicionar` já acha a versão nova."
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => erro(e),
            }
        }
        "--ajuda" | "ajuda" | "-h" | "--help" => {
            print!("{USO}");
            ExitCode::SUCCESS
        }
        outro => {
            eprintln!("erro: não conheço o comando `gandr pacote {outro}`\n");
            eprint!("{USO}");
            ExitCode::from(64)
        }
    }
}

fn novo(args: &[String]) -> ExitCode {
    let Some(nome) = posicionais(args, &[]).into_iter().next() else {
        return erro("diga o nome do pacote: gandr pacote novo <nome>");
    };
    if let Err(e) = gandr_pacotes::manifesto::validar_nome(&nome) {
        return erro(e);
    }
    let pasta = PathBuf::from(&nome);
    if pasta.join("pacote.toml").exists() {
        return erro(format!("{} já tem um pacote.toml", pasta.display()));
    }
    let arquivos = [
        ("pacote.toml", include_str!("../modelos/pacote_pacote.toml")),
        (
            "principal.gandr",
            include_str!("../modelos/pacote_principal.gandr"),
        ),
        (
            "testes/principal.teste.gandr",
            include_str!("../modelos/pacote_principal.teste.gandr"),
        ),
    ];
    println!("pacote criado em {}:", pasta.display());
    for (rel, texto) in arquivos {
        let destino = pasta.join(rel);
        if let Some(pai) = destino.parent() {
            let _ = std::fs::create_dir_all(pai);
        }
        if let Err(e) = std::fs::write(&destino, texto.replace("<<nome>>", &nome)) {
            return erro(format!("não consegui gravar {}: {e}", destino.display()));
        }
        println!("  {}", destino.display());
    }
    println!(
        "\nPara testar: cd {nome} && gandr testar\nPara publicar: gandr pacote empacotar e depois gandr pacote publicar\nPara usar em outro projeto: gandr pacote adicionar {nome} --caminho <pasta do pacote>"
    );
    ExitCode::SUCCESS
}

fn adicionar(args: &[String], casa: &Casa) -> ExitCode {
    let com_valor = [
        "--git",
        "--caminho",
        "--etiqueta",
        "--tag",
        "--commit",
        "--ramo",
        "--branch",
    ];
    let Some(alvo) = posicionais(args, &com_valor).into_iter().next() else {
        return erro("diga o pacote: gandr pacote adicionar <nome>[@versão]");
    };
    let (nome, requisito) = match projeto::ler_nome_e_versao(&alvo) {
        Ok(x) => x,
        Err(e) => return erro(e),
    };
    let dev = args.iter().any(|a| a == "--dev");
    let git = valor_de(args, &["--git"]);
    let caminho = valor_de(args, &["--caminho"]);
    let origem = match (git, caminho) {
        (Some(_), Some(_)) => return erro("use --git ou --caminho, não os dois"),
        (Some(url), None) => {
            let referencia = if let Some(e) = valor_de(args, &["--etiqueta", "--tag"]) {
                RefGit::Etiqueta(e)
            } else if let Some(c) = valor_de(args, &["--commit"]) {
                RefGit::Commit(c.to_lowercase())
            } else if let Some(r) = valor_de(args, &["--ramo", "--branch"]) {
                RefGit::Ramo(r)
            } else {
                RefGit::Padrao
            };
            Some(Origem::Git { url, referencia })
        }
        (None, Some(c)) => Some(Origem::Caminho(c.replace('\\', "/"))),
        (None, None) => requisito.map(Origem::Registro),
    };
    let pasta = match pasta_do_projeto() {
        Ok(p) => p,
        Err(c) => return c,
    };
    match projeto::adicionar(&pasta, casa, &nome, origem, dev) {
        Ok((linha, i)) => {
            let secao = if dev {
                "[dependencias-dev]"
            } else {
                "[dependencias]"
            };
            println!("adicionado em {secao}: {linha}");
            relatar(&i);
            ExitCode::SUCCESS
        }
        Err(e) => erro(e),
    }
}
