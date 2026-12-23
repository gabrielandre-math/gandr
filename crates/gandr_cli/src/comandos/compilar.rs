//! `gandr compilar`: gera um executável autocontido (o runtime do Gandr com o
//! programa anexado) ou, com `--para c`, o programa traduzido para C.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use gandr_cli::executavel::{self, Formato, OpcoesCarga, ProgramaEmbutido};
use gandr_diagnosticos::{renderizar_terminal, Diagnostico, Fonte};
use gandr_vm::Terminal;

use crate::{estilo, mostrar_projeto, resumo, texto_do_programa, Origem};

/// Opções de `gandr compilar`.
#[derive(Debug, Default, PartialEq)]
pub struct OpcoesCompilar {
    pub arquivo: Option<String>,
    pub saida: Option<String>,
    pub alvo: Option<String>,
    pub runtime: Option<String>,
    pub para: Option<String>,
    pub construir: bool,
    pub permitir_ffi: bool,
    pub nivel: Option<String>,
}

pub fn ler_opcoes(args: &[String]) -> Result<OpcoesCompilar, String> {
    let mut o = OpcoesCompilar::default();
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        let mut valor = |nome: &str| -> Result<String, String> {
            i += 1;
            args.get(i)
                .cloned()
                .ok_or_else(|| format!("{nome} precisa de um valor"))
        };
        match a {
            "-o" | "--saida" | "--saída" => o.saida = Some(valor(a)?),
            "--alvo" => o.alvo = Some(valor("--alvo")?),
            "--runtime" => o.runtime = Some(valor("--runtime")?),
            "--para" => o.para = Some(valor("--para")?),
            "--construir" => o.construir = true,
            "--permitir-ffi" => o.permitir_ffi = true,
            "--nível" | "--nivel" => o.nivel = Some(valor("--nível")?),
            _ if a.starts_with('-') && a.len() > 1 => {
                return Err(format!("opção desconhecida {a:?}"))
            }
            _ if o.arquivo.is_none() => o.arquivo = Some(a.to_string()),
            _ => return Err(format!("argumento a mais: {a:?}")),
        }
        i += 1;
    }
    Ok(o)
}

pub fn cmd_compilar(args: &[String]) -> ExitCode {
    let o = match ler_opcoes(args) {
        Ok(o) => o,
        Err(m) => {
            eprintln!("erro: {m}");
            return ExitCode::from(64);
        }
    };
    let Some(arquivo) = o.arquivo.clone() else {
        eprintln!("erro: diga qual programa compilar, por exemplo: gandr compilar ola.gandr");
        return ExitCode::from(64);
    };
    match o.para.as_deref() {
        None => compilar_executavel(&arquivo, &o),
        Some("c") => super::compilar_c::cmd_compilar_c(&arquivo, &o),
        Some(outro) => {
            eprintln!(
                "erro: não sei compilar para {outro:?}; use --para c, ou nenhum --para para gerar um executável"
            );
            ExitCode::from(64)
        }
    }
}

/// Nome do executável: o dado em `-o`, ou o do programa sem `.gandr`; com
/// `.exe` quando o runtime é do Windows.
fn nome_da_saida(arquivo: &str, saida: Option<&str>, formato: Formato) -> PathBuf {
    let mut p = match saida {
        Some(s) => PathBuf::from(s),
        None => {
            let base = Path::new(arquivo)
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "programa".to_string());
            PathBuf::from(base)
        }
    };
    if formato == Formato::Pe && p.extension().is_none_or(|e| !e.eq_ignore_ascii_case("exe")) {
        let mut s = p.into_os_string();
        s.push(".exe");
        p = PathBuf::from(s);
    }
    p
}

fn compilar_executavel(arquivo: &str, o: &OpcoesCompilar) -> ExitCode {
    if let Some(alvo) = o.alvo.as_deref() {
        if alvo != "atual" {
            eprintln!(
                "erro: alvo {alvo:?} desconhecido; o único alvo é `atual` (este sistema). Para outro sistema, baixe o gandr daquele sistema e use --runtime <arquivo>"
            );
            return ExitCode::from(64);
        }
    }
    let (nome, texto) = match texto_do_programa(&Origem::Arquivo(arquivo.to_string())) {
        Ok(t) => t,
        Err(c) => return c,
    };
    let mut opcoes =
        match gandr_cli::OpcoesProjeto::do_caminho(Path::new(&nome), &gandr_cli::ler_do_disco) {
            Ok(op) => op,
            Err(d) => {
                mostrar_projeto(&[d], &[]);
                return ExitCode::from(1);
            }
        };
    opcoes.nivel = o.nivel.clone();
    let p = match gandr_cli::compilar_projeto_com(
        Path::new(&nome),
        &nome,
        &texto,
        &gandr_cli::ler_do_disco,
        &opcoes,
    ) {
        Ok(p) => p,
        Err((modulos, d)) => {
            mostrar_projeto(&d, &modulos);
            resumo(&d);
            return ExitCode::from(1);
        }
    };
    mostrar_projeto(&p.avisos, &p.modulos);
    let permitir_ffi = o.permitir_ffi || opcoes.pacote.as_ref().is_some_and(|pc| pc.permite_ffi());
    let carga = executavel::empacotar(&p, &OpcoesCarga { permitir_ffi });
    let caminho_runtime = match &o.runtime {
        Some(r) => PathBuf::from(r),
        None => match std::env::current_exe() {
            Ok(c) => c,
            Err(e) => {
                eprintln!("erro: não consegui achar o próprio gandr para usar como runtime: {e}");
                return ExitCode::from(70);
            }
        },
    };
    let runtime = match std::fs::read(&caminho_runtime) {
        Ok(b) => b,
        Err(e) => {
            eprintln!(
                "erro: não consegui ler o runtime {}: {}",
                caminho_runtime.display(),
                gandr_diagnosticos::erro_sistema(&e)
            );
            return ExitCode::from(66);
        }
    };
    let formato = Formato::de_bytes(&runtime);
    if formato == Formato::Desconhecido {
        eprintln!(
            "erro: {} não parece um executável (ELF, Mach-O ou PE)",
            caminho_runtime.display()
        );
        return ExitCode::from(65);
    }
    let exe = match executavel::anexar(&runtime, &carga) {
        Ok(b) => b,
        Err(m) => {
            eprintln!("erro: {m}");
            return ExitCode::from(65);
        }
    };
    let destino = nome_da_saida(arquivo, o.saida.as_deref(), formato);
    if let Err(e) = gravar_executavel(&destino, &exe) {
        eprintln!(
            "erro: não consegui gravar {}: {}",
            destino.display(),
            gandr_diagnosticos::erro_sistema(&e)
        );
        return ExitCode::from(73);
    }
    if formato == Formato::MachO {
        assinar_macos(&destino);
    }
    eprintln!(
        "executável gravado em {} ({} KiB, {}; o programa ocupa {} KiB)",
        destino.display(),
        exe.len().div_ceil(1024),
        formato.nome(),
        carga.len().div_ceil(1024)
    );
    if permitir_ffi {
        eprintln!("aviso: o executável pode chamar bibliotecas nativas (externo)");
    }
    ExitCode::SUCCESS
}

fn gravar_executavel(destino: &Path, bytes: &[u8]) -> std::io::Result<()> {
    // grava ao lado e troca no fim, para não deixar meio executável
    let temp = destino.with_extension("gandr-temp");
    std::fs::write(&temp, bytes)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&temp, std::fs::Permissions::from_mode(0o755))?;
    }
    if let Err(e) = std::fs::rename(&temp, destino) {
        let _ = std::fs::remove_file(&temp);
        return Err(e);
    }
    Ok(())
}

/// No macOS, assina de novo (ad hoc): sem assinatura o sistema não roda o
/// executável nos processadores Apple.
fn assinar_macos(destino: &Path) {
    let comando = format!("codesign -s - -f {}", destino.display());
    if cfg!(target_os = "macos") {
        let r = std::process::Command::new("codesign")
            .args(["-s", "-", "-f"])
            .arg(destino)
            .output();
        match r {
            Ok(s) if s.status.success() => return,
            Ok(s) => eprintln!(
                "aviso: o codesign falhou: {}",
                String::from_utf8_lossy(&s.stderr).trim()
            ),
            Err(e) => eprintln!("aviso: não consegui rodar o codesign: {e}"),
        }
    }
    eprintln!("aviso: antes de rodar no macOS, assine o executável: {comando}");
}

/// Roda o programa embutido neste executável (o caminho de quem roda um
/// programa gerado por `gandr compilar`).
pub fn executar_embutido(r: Result<ProgramaEmbutido, String>) -> ExitCode {
    let p = match r {
        Ok(p) => p,
        Err(m) => {
            let d = Diagnostico::erro(
                "E4110",
                "este executável não pode rodar o programa embutido",
            )
            .explicando(m)
            .sugerindo("gere o executável de novo com `gandr compilar`");
            eprintln!("{}", renderizar_terminal(&d, &Fonte::new("", ""), estilo()));
            return ExitCode::from(70);
        }
    };
    let mut vm = gandr_cli::nova_vm(Box::new(Terminal::default()));
    vm.argumentos = std::env::args().skip(1).collect();
    vm.permitir_ffi = p.opcoes.permitir_ffi;
    let _vigia = gandr_vm::vigia::Vigia::nova();
    let r = gandr_cli::executar_projeto(&mut vm, &p.projeto);
    drop(vm);
    let _ = std::io::stdout().flush();
    crate::terminar(r, &p.projeto.modulos)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn nomes_de_saida() {
        assert_eq!(
            nome_da_saida("dir/ola.gandr", None, Formato::Elf),
            PathBuf::from("ola")
        );
        assert_eq!(
            nome_da_saida("ola.gandr", None, Formato::Pe),
            PathBuf::from("ola.exe")
        );
        assert_eq!(
            nome_da_saida("ola.gandr", Some("x.EXE"), Formato::Pe),
            PathBuf::from("x.EXE")
        );
    }

    #[test]
    fn opcoes() {
        let a: Vec<String> = ["p.gandr", "-o", "x", "--permitir-ffi"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let o = ler_opcoes(&a).unwrap();
        assert_eq!(o.arquivo.as_deref(), Some("p.gandr"));
        assert_eq!(o.saida.as_deref(), Some("x"));
        assert!(o.permitir_ffi);
        assert!(ler_opcoes(&["--xyz".to_string()]).is_err());
    }
}
