use std::hash::{Hash, Hasher};
use std::path::Path;

fn main() {
    // A janela mostra web/dist, montado por web/montar.sh. Sem ele, o app
    // abriria com "asset not found: index.html"; melhor parar aqui.
    let dist = Path::new("../../web/dist");
    println!("cargo:rerun-if-changed=../../web/dist");
    if !dist.join("index.html").is_file() {
        panic!("falta web/dist/index.html: rode `sh web/montar.sh` na raiz do repositório antes de compilar o app");
    }
    // Depois de um `git pull` que mexe na interface, o web/dist antigo entraria
    // no app com o núcleo novo (o desenho novo com o CSS e a limpeza antigos).
    // Se algum fonte da interface é mais novo que o web/dist, para aqui.
    if let Some(velho) = fonte_mais_novo_que_a_pagina(Path::new("../.."), &dist.join("index.html"))
    {
        panic!(
            "web/dist está desatualizado ({velho} mudou depois da última montagem): rode `sh web/montar.sh` na raiz do repositório e compile o app de novo"
        );
    }
    // A página entra no executável na compilação. Esta marca muda quando
    // qualquer arquivo de web/dist muda, e o Cargo recompila o app.
    let mut h = std::collections::hash_map::DefaultHasher::new();
    marcar(dist, &mut h);
    println!("cargo:rustc-env=GANDR_MARCA_DA_PAGINA={:x}", h.finish());
    tauri_build::build()
}

/// Os fontes que o web/montar.sh leva para o web/dist.
fn fontes_da_interface(raiz: &Path) -> Vec<std::path::PathBuf> {
    let mut v = Vec::new();
    if let Ok(entradas) = std::fs::read_dir(raiz.join("web")) {
        for e in entradas.flatten() {
            let p = e.path();
            if p.extension().is_some_and(|x| x == "js") {
                v.push(p);
            }
        }
    }
    for f in [
        "web/ui/index.html",
        "web/ui/package.json",
        "web/ui/package-lock.json",
    ] {
        v.push(raiz.join(f));
    }
    fn pasta(dir: &Path, v: &mut Vec<std::path::PathBuf>) {
        let Ok(entradas) = std::fs::read_dir(dir) else {
            return;
        };
        for e in entradas.flatten() {
            let p = e.path();
            if p.is_dir() {
                pasta(&p, v);
            } else {
                v.push(p);
            }
        }
    }
    pasta(&raiz.join("web/ui/src"), &mut v);
    v
}

/// O primeiro fonte da interface alterado depois da montagem do web/dist.
fn fonte_mais_novo_que_a_pagina(raiz: &Path, pagina: &Path) -> Option<String> {
    let montada = pagina.metadata().and_then(|m| m.modified()).ok()?;
    println!(
        "cargo:rerun-if-changed={}",
        raiz.join("web/ui/src").display()
    );
    let mut fontes = fontes_da_interface(raiz);
    fontes.sort();
    let mut achado = None;
    for f in fontes {
        println!("cargo:rerun-if-changed={}", f.display());
        let Ok(quando) = f.metadata().and_then(|m| m.modified()) else {
            continue;
        };
        if achado.is_none() && quando > montada {
            achado = f.strip_prefix(raiz).ok().map(|r| r.display().to_string());
        }
    }
    achado
}

fn marcar(dir: &Path, h: &mut impl Hasher) {
    let Ok(entradas) = std::fs::read_dir(dir) else {
        return;
    };
    let mut caminhos: Vec<_> = entradas.flatten().map(|e| e.path()).collect();
    caminhos.sort();
    for p in caminhos {
        if p.is_dir() {
            marcar(&p, h);
        } else if let Ok(m) = p.metadata() {
            p.hash(h);
            m.len().hash(h);
            m.modified().ok().hash(h);
        }
    }
}
