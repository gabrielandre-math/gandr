//! O resto dos módulos `arquivos` e `sistema`: listar pastas, montar e
//! desmontar caminhos, arquivos abertos com `abrir()` (que funcionam com
//! `tendo ... como`), processos externos e argumentos nomeados.

use crate::modulos::erro_arquivo;
use crate::nativos::{nativo, valor, ArquivoV, EstadoArquivo};
use crate::{arg, invalida, texto, v_texto, vetor};
use gandr_semantica::Receptor;
use gandr_vm::{Chave, Dic, ErroExec, FnNativa, Resultado, Valor, ValorNativo, Vm};
use std::cell::RefCell;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::rc::Rc;

fn texto_de(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

fn com_arquivo<R>(a: &[Valor], f: impl FnOnce(&mut EstadoArquivo) -> Resultado<R>) -> Resultado<R> {
    let n: Rc<dyn ValorNativo> = nativo::<ArquivoV>(a, 0, "um arquivo")?;
    let arq = n.como_any().downcast_ref::<ArquivoV>().unwrap();
    let mut e = arq.0.borrow_mut();
    f(&mut e)
}

fn fechado(e: &EstadoArquivo) -> ErroExec {
    ErroExec::novo(
        "E3060",
        format!("o arquivo \"{}\" já foi fechado", e.caminho),
    )
    .sugerindo("use o arquivo dentro do bloco `tendo`, ou abra de novo com arquivos.abrir")
}

fn para_ler(e: &EstadoArquivo) -> Resultado<()> {
    if !e.aberto {
        return Err(fechado(e));
    }
    if e.modo != 'l' {
        return Err(ErroExec::novo(
            "E3060",
            format!(
                "o arquivo \"{}\" foi aberto para escrever, não para ler",
                e.caminho
            ),
        )
        .sugerindo("abra com arquivos.abrir(caminho) ou arquivos.abrir(caminho, \"l\") para ler"));
    }
    Ok(())
}

fn escrever(e: &mut EstadoArquivo, t: &str) -> Resultado<()> {
    if !e.aberto {
        return Err(fechado(e));
    }
    let caminho = e.caminho.clone();
    match e.arquivo.as_mut() {
        Some(f) => f
            .write_all(t.as_bytes())
            .map_err(|x| erro_arquivo(&caminho, x)),
        None => Err(ErroExec::novo(
            "E3060",
            format!("o arquivo \"{caminho}\" foi aberto para ler, não para escrever"),
        )
        .sugerindo("abra com o modo \"e\" (escrever do zero) ou \"a\" (acrescentar no fim)")),
    }
}

fn abrir(caminho: &str, modo: &str) -> Resultado<Valor> {
    let m = match modo {
        "l" | "ler" | "r" => 'l',
        "e" | "escrever" | "w" => 'e',
        "a" | "acrescentar" => 'a',
        _ => return Err(
            invalida(format!("modo de abertura desconhecido: {modo:?}")).sugerindo(
                "use \"l\" para ler, \"e\" para escrever do zero ou \"a\" para acrescentar no fim",
            ),
        ),
    };
    let mut e = EstadoArquivo {
        caminho: caminho.to_string(),
        modo: m,
        conteudo: String::new(),
        pos: 0,
        arquivo: None,
        aberto: true,
    };
    match m {
        'l' => {
            e.conteudo = std::fs::read_to_string(caminho).map_err(|x| erro_arquivo(caminho, x))?
        }
        _ => {
            let f = std::fs::OpenOptions::new()
                .create(true)
                .write(true)
                .append(m == 'a')
                .truncate(m == 'e')
                .open(caminho)
                .map_err(|x| erro_arquivo(caminho, x))?;
            e.arquivo = Some(f);
        }
    }
    Ok(valor(ArquivoV(RefCell::new(e))))
}

fn dicionario(pares: impl IntoIterator<Item = (String, Valor)>) -> Valor {
    let mut d = Dic::default();
    for (k, v) in pares {
        let k = v_texto(k);
        d.inserir(Chave::de(&k).unwrap(), k, v);
    }
    Valor::Dicionario(Rc::new(RefCell::new(d)))
}

/// `--nome=valor`, `--nome valor` e `--opção` (vale "verdadeiro").
fn argumentos_nomeados(args: &[String]) -> Vec<(String, String)> {
    let mut r: Vec<(String, String)> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if let Some(s) = args[i].strip_prefix("--").filter(|s| !s.is_empty()) {
            let (k, v) = match s.split_once('=') {
                Some((k, v)) => (k.to_string(), v.to_string()),
                None => match args.get(i + 1) {
                    Some(prox) if !prox.starts_with("--") => {
                        i += 1;
                        (s.to_string(), prox.clone())
                    }
                    _ => (s.to_string(), "verdadeiro".to_string()),
                },
            };
            match r.iter_mut().find(|(c, _)| *c == k) {
                Some(e) => e.1 = v,
                None => r.push((k, v)),
            }
        }
        i += 1;
    }
    r
}

fn escrever_erro(vm: &mut Vm, a: &[Valor]) -> Resultado<Valor> {
    let mut partes = Vec::new();
    for v in a {
        partes.push(vm.exibir_r(v)?);
    }
    let mut t = partes.join(" ");
    t.push('\n');
    vm.ambiente.escrever_erro(&t);
    Ok(Valor::Nulo)
}

pub(crate) fn nativa(nome: &str) -> Option<FnNativa> {
    Some(match nome {
        "arquivos.listar" => |_, a| {
            let pasta = match arg(a, 0) {
                Some(_) => texto(a, 0)?.to_string(),
                None => ".".into(),
            };
            let mut nomes: Vec<String> = std::fs::read_dir(&pasta)
                .map_err(|x| erro_arquivo(&pasta, x))?
                .filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect();
            nomes.sort();
            Ok(Valor::vetor(nomes.into_iter().map(v_texto).collect()))
        },
        "arquivos.apagar" => |_, a| {
            let c = texto(a, 0)?;
            let p = Path::new(&*c);
            let r = if p.is_dir() {
                std::fs::remove_dir(p)
            } else {
                std::fs::remove_file(p)
            };
            r.map_err(|x| erro_arquivo(&c, x))?;
            Ok(Valor::Nulo)
        },
        "arquivos.abrir" => |_, a| {
            let c = texto(a, 0)?;
            let modo = match arg(a, 1) {
                Some(_) => texto(a, 1)?.to_string(),
                None => "l".into(),
            };
            abrir(&c, &modo)
        },
        "arquivos.caminho" => |_, a| {
            let mut p = PathBuf::new();
            for (i, x) in a.iter().enumerate() {
                match x {
                    Valor::Texto(t) => p.push(&**t),
                    Valor::Vetor(v) => {
                        for y in v.borrow().iter() {
                            match y {
                                Valor::Texto(t) => p.push(&**t),
                                v => {
                                    return Err(crate::tipo_errado(
                                        "as partes do caminho são textos",
                                        v,
                                    ))
                                }
                            }
                        }
                    }
                    v => {
                        return Err(crate::tipo_errado(
                            &format!("a parte {} do caminho precisa ser texto", i + 1),
                            v,
                        ))
                    }
                }
            }
            Ok(v_texto(texto_de(&p)))
        },
        "arquivos.nome" => |_, a| {
            let c = texto(a, 0)?;
            Ok(v_texto(
                Path::new(&*c)
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default(),
            ))
        },
        "arquivos.extensão" => |_, a| {
            let c = texto(a, 0)?;
            Ok(v_texto(
                Path::new(&*c)
                    .extension()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default(),
            ))
        },
        "arquivos.semExtensão" => |_, a| {
            let c = texto(a, 0)?;
            Ok(v_texto(
                Path::new(&*c)
                    .file_stem()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default(),
            ))
        },
        "arquivos.pasta" => |_, a| {
            let c = texto(a, 0)?;
            Ok(v_texto(
                Path::new(&*c).parent().map(texto_de).unwrap_or_default(),
            ))
        },
        "arquivos.absoluto" => |_, a| {
            let c = texto(a, 0)?;
            let p = Path::new(&*c);
            let abs = if p.is_absolute() {
                p.to_path_buf()
            } else {
                std::env::current_dir()
                    .map_err(|x| erro_arquivo(&c, x))?
                    .join(p)
            };
            // tira os "." e resolve os ".." sem exigir que o caminho exista
            let mut limpo = PathBuf::new();
            for parte in abs.components() {
                match parte {
                    std::path::Component::CurDir => {}
                    std::path::Component::ParentDir => {
                        limpo.pop();
                    }
                    outra => limpo.push(outra),
                }
            }
            Ok(v_texto(texto_de(&limpo)))
        },
        "arquivos.éPasta" => |_, a| Ok(Valor::Logico(Path::new(&*texto(a, 0)?).is_dir())),
        "arquivos.éArquivo" => |_, a| Ok(Valor::Logico(Path::new(&*texto(a, 0)?).is_file())),
        "arquivos.criarPasta" => |_, a| {
            let c = texto(a, 0)?;
            std::fs::create_dir_all(&*c).map_err(|x| erro_arquivo(&c, x))?;
            Ok(Valor::Nulo)
        },
        "arquivos.tamanho" => |_, a| {
            let c = texto(a, 0)?;
            let m = std::fs::metadata(&*c).map_err(|x| erro_arquivo(&c, x))?;
            Ok(Valor::Inteiro(m.len() as i64))
        },
        "arquivos.copiar" => |_, a| {
            let (de, para) = (texto(a, 0)?, texto(a, 1)?);
            std::fs::copy(&*de, &*para).map_err(|x| erro_arquivo(&de, x))?;
            Ok(Valor::Nulo)
        },
        "arquivos.mover" => |_, a| {
            let (de, para) = (texto(a, 0)?, texto(a, 1)?);
            std::fs::rename(&*de, &*para).map_err(|x| erro_arquivo(&de, x))?;
            Ok(Valor::Nulo)
        },
        "arquivos.pastaAtual" => |_, _| {
            let p = std::env::current_dir().map_err(|x| erro_arquivo(".", x))?;
            Ok(v_texto(texto_de(&p)))
        },
        // ----- sistema -----
        "sistema.executar" => |_, a| {
            let cmd = texto(a, 0)?;
            let mut args = Vec::new();
            if arg(a, 1).is_some() {
                for x in vetor(a, 1)?.borrow().iter() {
                    match x {
                        Valor::Texto(t) => args.push(t.to_string()),
                        v => {
                            return Err(crate::tipo_errado(
                                "os argumentos do processo são textos",
                                v,
                            ))
                        }
                    }
                }
            }
            let saida = std::process::Command::new(&*cmd).args(&args).output().map_err(|e| {
                let motivo = match e.kind() {
                    std::io::ErrorKind::NotFound => "o programa não foi encontrado".to_string(),
                    std::io::ErrorKind::PermissionDenied => "sem permissão para executá-lo".to_string(),
                    _ => e.to_string(),
                };
                ErroExec::novo("E3073", format!("não consegui executar \"{cmd}\": {motivo}"))
                    .sugerindo("confira o nome do programa; os argumentos vão no segundo parâmetro, como vetor de textos")
            })?;
            Ok(dicionario([
                (
                    "código".into(),
                    Valor::Inteiro(saida.status.code().unwrap_or(-1) as i64),
                ),
                (
                    "saída".into(),
                    v_texto(String::from_utf8_lossy(&saida.stdout)),
                ),
                (
                    "erro".into(),
                    v_texto(String::from_utf8_lossy(&saida.stderr)),
                ),
            ]))
        },
        "sistema.escreverErro" => escrever_erro,
        "sistema.arquitetura" => |_, _| Ok(v_texto(std::env::consts::ARCH)),
        "sistema.argumentosNomeados" => |vm, _| {
            Ok(dicionario(
                argumentos_nomeados(&vm.argumentos)
                    .into_iter()
                    .map(|(k, v)| (k, v_texto(v))),
            ))
        },
        "sistema.argumento" => |vm, a| {
            let nome = texto(a, 0)?;
            let alvo = nome.trim_start_matches('-');
            Ok(argumentos_nomeados(&vm.argumentos)
                .into_iter()
                .find(|(k, _)| k == alvo)
                .map(|(_, v)| v_texto(v))
                .unwrap_or_else(|| a.get(1).cloned().unwrap_or(Valor::Nulo)))
        },
        "sistema.variáveis" => |_, _| {
            let mut vs: Vec<(String, String)> = std::env::vars().collect();
            vs.sort();
            Ok(dicionario(vs.into_iter().map(|(k, v)| (k, v_texto(v)))))
        },
        _ => return None,
    })
}

pub(crate) fn metodo(rec: Receptor, nome: &str) -> Option<FnNativa> {
    if rec != Receptor::Arquivo {
        return None;
    }
    Some(match nome {
        "lerTudo" => |_, a| {
            com_arquivo(a, |e| {
                para_ler(e)?;
                let r = e.conteudo[e.pos..].to_string();
                e.pos = e.conteudo.len();
                Ok(v_texto(r))
            })
        },
        "lerLinha" => |_, a| {
            com_arquivo(a, |e| {
                para_ler(e)?;
                if e.pos >= e.conteudo.len() {
                    return Ok(Valor::Nulo);
                }
                let resto = &e.conteudo[e.pos..];
                let (linha, avanco) = match resto.find('\n') {
                    Some(i) => (&resto[..i], i + 1),
                    None => (resto, resto.len()),
                };
                let r = v_texto(linha.strip_suffix('\r').unwrap_or(linha));
                e.pos += avanco;
                Ok(r)
            })
        },
        "linhas" => |_, a| {
            com_arquivo(a, |e| {
                para_ler(e)?;
                let r: Vec<Valor> = e.conteudo[e.pos..].lines().map(v_texto).collect();
                e.pos = e.conteudo.len();
                Ok(Valor::vetor(r))
            })
        },
        "terminou" => |_, a| {
            com_arquivo(a, |e| {
                para_ler(e)?;
                Ok(Valor::Logico(e.pos >= e.conteudo.len()))
            })
        },
        "escrever" => |vm, a| {
            let t = match a.get(1) {
                Some(Valor::Texto(t)) => t.to_string(),
                Some(v) => vm.exibir_r(v)?,
                None => String::new(),
            };
            com_arquivo(a, |e| escrever(e, &t))?;
            Ok(Valor::Nulo)
        },
        "escreverLinha" => |vm, a| {
            let mut t = match a.get(1) {
                Some(Valor::Texto(t)) => t.to_string(),
                Some(Valor::Nulo) | None => String::new(),
                Some(v) => vm.exibir_r(v)?,
            };
            t.push('\n');
            com_arquivo(a, |e| escrever(e, &t))?;
            Ok(Valor::Nulo)
        },
        "finalizar" | "fechar" => |_, a| {
            com_arquivo(a, |e| {
                if let Some(mut f) = e.arquivo.take() {
                    let caminho = e.caminho.clone();
                    f.flush().map_err(|x| erro_arquivo(&caminho, x))?;
                }
                e.aberto = false;
                e.conteudo.clear();
                Ok(Valor::Nulo)
            })
        },
        "fechado" => |_, a| com_arquivo(a, |e| Ok(Valor::Logico(!e.aberto))),
        "caminho" => |_, a| com_arquivo(a, |e| Ok(v_texto(&e.caminho))),
        _ => return None,
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn nomeados() {
        let a: Vec<String> = ["entrada.txt", "--modo=rápido", "--n", "3", "--verboso"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(
            argumentos_nomeados(&a),
            vec![
                ("modo".to_string(), "rápido".to_string()),
                ("n".to_string(), "3".to_string()),
                ("verboso".to_string(), "verdadeiro".to_string()),
            ]
        );
    }
}
