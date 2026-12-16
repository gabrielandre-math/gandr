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
    // A página entra no executável na compilação. Esta marca muda quando
    // qualquer arquivo de web/dist muda, e o Cargo recompila o app.
    let mut h = std::collections::hash_map::DefaultHasher::new();
    marcar(dist, &mut h);
    println!("cargo:rustc-env=GANDR_MARCA_DA_PAGINA={:x}", h.finish());
    tauri_build::build()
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
