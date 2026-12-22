//! O resto dos módulos `arquivos` e `sistema`: listar pastas, montar e
//! desmontar caminhos, arquivos abertos com `abrir()` (que funcionam com
//! `tendo ... como`), processos externos e argumentos nomeados.
//!
//! Tudo o que toca o disco, a pasta atual, outros programas e as variáveis do
//! sistema passa pelo ambiente da máquina (`vm.ambiente`), para o corretor,
//! os testes e o editor web rodarem a resposta isolada.

use crate::nativos::{nativo, valor, ArquivoV, EstadoArquivo};
use crate::{arg, invalida, texto, v_texto, vetor};
use gandr_semantica::Receptor;
use gandr_vm::{Chave, Dic, ErroExec, FnNativa, Resultado, Valor, ValorNativo, Vm};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// Os caminhos saem sempre com `/`, também no Windows (que aceita as duas
/// barras): o mesmo programa dá a mesma saída em qualquer sistema.
fn texto_de(p: &Path) -> String {
    com_barras(p.to_string_lossy().into_owned())
}

fn com_barras(c: String) -> String {
    if cfg!(windows) {
        c.replace('\\', "/")
    } else {
        c
    }
}

fn com_arquivo<R>(a: &[Valor], f: impl FnOnce(&mut EstadoArquivo) -> Resultado<R>) -> Resultado<R> {
    let n: Rc<Box<dyn ValorNativo>> = nativo::<ArquivoV>(a, 0, "um arquivo")?;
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

fn escrever(vm: &mut Vm, a: &[Valor], t: &str) -> Resultado<()> {
    let caminho = com_arquivo(a, |e| {
        if !e.aberto {
            return Err(fechado(e));
        }
        if !e.escreve {
            return Err(ErroExec::novo(
                "E3060",
                format!(
                    "o arquivo \"{}\" foi aberto para ler, não para escrever",
                    e.caminho
                ),
            )
            .sugerindo("abra com o modo \"e\" (escrever do zero) ou \"a\" (acrescentar no fim)"));
        }
        Ok(e.caminho.clone())
    })?;
    vm.ambiente.gravar_arquivo(&caminho, t, true)
}

fn abrir(vm: &mut Vm, caminho: &str, modo: &str) -> Resultado<Valor> {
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
        escreve: m != 'l',
        aberto: true,
    };
    match m {
        'l' => e.conteudo = vm.ambiente.ler_arquivo(caminho)?,
        // "e" cria ou esvazia o arquivo; "a" só cria se faltar
        _ => vm.ambiente.gravar_arquivo(caminho, "", m == 'a')?,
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
        "arquivos.listar" => |vm, a| {
            let pasta = match arg(a, 0) {
                Some(_) => texto(a, 0)?.to_string(),
                None => ".".into(),
            };
            let nomes = vm.ambiente.listar_pasta(&pasta)?;
            Ok(Valor::vetor(nomes.into_iter().map(v_texto).collect()))
        },
        "arquivos.apagar" => |vm, a| {
            let c = texto(a, 0)?;
            vm.ambiente.apagar_caminho(&c)?;
            Ok(Valor::Nulo)
        },
        "arquivos.abrir" => |vm, a| {
            let c = texto(a, 0)?;
            let modo = match arg(a, 1) {
                Some(_) => texto(a, 1)?.to_string(),
                None => "l".into(),
            };
            abrir(vm, &c, &modo)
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
        "arquivos.extensao" => |_, a| {
            let c = texto(a, 0)?;
            Ok(v_texto(
                Path::new(&*c)
                    .extension()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default(),
            ))
        },
        "arquivos.semExtensao" => |_, a| {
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
        "arquivos.absoluto" => |vm, a| {
            let c = texto(a, 0)?;
            let p = Path::new(&*c);
            let abs = if p.is_absolute() {
                p.to_path_buf()
            } else {
                PathBuf::from(vm.ambiente.pasta_atual()?).join(p)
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
        "arquivos.ePasta" => |vm, a| Ok(Valor::Logico(vm.ambiente.e_pasta(&texto(a, 0)?)?)),
        "arquivos.eArquivo" => |vm, a| Ok(Valor::Logico(vm.ambiente.e_arquivo(&texto(a, 0)?)?)),
        "arquivos.criarPasta" => |vm, a| {
            vm.ambiente.criar_pasta(&texto(a, 0)?)?;
            Ok(Valor::Nulo)
        },
        "arquivos.tamanho" => |vm, a| {
            let n = vm.ambiente.tamanho_arquivo(&texto(a, 0)?)?;
            Ok(Valor::Inteiro(n as i64))
        },
        "arquivos.copiar" => |vm, a| {
            let (de, para) = (texto(a, 0)?, texto(a, 1)?);
            vm.ambiente.copiar_arquivo(&de, &para)?;
            Ok(Valor::Nulo)
        },
        "arquivos.mover" => |vm, a| {
            let (de, para) = (texto(a, 0)?, texto(a, 1)?);
            vm.ambiente.mover_arquivo(&de, &para)?;
            Ok(Valor::Nulo)
        },
        "arquivos.pastaAtual" => |vm, _| Ok(v_texto(com_barras(vm.ambiente.pasta_atual()?))),
        // ----- sistema -----
        "sistema.executar" => |vm, a| {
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
            let (codigo, saida, erro) = vm.ambiente.executar_processo(&cmd, &args)?;
            Ok(dicionario([
                ("código".into(), Valor::Inteiro(codigo)),
                ("saída".into(), v_texto(saida)),
                ("erro".into(), v_texto(erro)),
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
        "sistema.variaveis" => |vm, _| {
            let vs = vm.ambiente.variaveis();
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
            escrever(vm, a, &t)?;
            Ok(Valor::Nulo)
        },
        "escreverLinha" => |vm, a| {
            let mut t = match a.get(1) {
                Some(Valor::Texto(t)) => t.to_string(),
                Some(Valor::Nulo) | None => String::new(),
                Some(v) => vm.exibir_r(v)?,
            };
            t.push('\n');
            escrever(vm, a, &t)?;
            Ok(Valor::Nulo)
        },
        "finalizar" | "fechar" => |_, a| {
            com_arquivo(a, |e| {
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
