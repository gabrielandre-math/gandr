//! `gandr pacote` de ponta a ponta, com um registro local numa pasta
//! temporária (`GANDR_REGISTRO`) e o cache numa casa temporária
//! (`GANDR_CASA`). Nada sai da máquina: as dependências Git usam
//! repositórios criados aqui com `git init`.

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

struct Ambiente {
    raiz: PathBuf,
}

impl Ambiente {
    fn novo(nome: &str) -> Ambiente {
        let raiz =
            std::env::temp_dir().join(format!("gandr-pacotes-{nome}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&raiz);
        std::fs::create_dir_all(raiz.join("registro")).unwrap();
        std::fs::create_dir_all(raiz.join("casa")).unwrap();
        Ambiente { raiz }
    }

    fn registro(&self) -> PathBuf {
        self.raiz.join("registro")
    }

    fn casa(&self) -> PathBuf {
        self.raiz.join("casa")
    }

    fn gandr_com(&self, pasta: &Path, registro: &str, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_gandr"))
            .args(args)
            .current_dir(pasta)
            .env("NO_COLOR", "1")
            .env("GANDR_CASA", self.casa())
            .env("GANDR_REGISTRO", registro)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .stdin(Stdio::null())
            .output()
            .unwrap()
    }

    fn gandr(&self, pasta: &Path, args: &[&str]) -> Output {
        let reg = self.registro().to_string_lossy().to_string();
        self.gandr_com(pasta, &reg, args)
    }

    /// Escreve os arquivos de um pacote em `raiz/fontes/<nome>-<versao>`.
    fn pacote(&self, nome: &str, versao: &str, deps: &str, codigo: &str) -> PathBuf {
        let pasta = self.raiz.join("fontes").join(format!("{nome}-{versao}"));
        std::fs::create_dir_all(&pasta).unwrap();
        std::fs::write(
            pasta.join("pacote.toml"),
            format!(
                "[pacote]\nnome = \"{nome}\"\nversao = \"{versao}\"\ndescricao = \"Pacote {nome} de teste\"\n\n[dependencias]\n{deps}"
            ),
        )
        .unwrap();
        std::fs::write(pasta.join("principal.gandr"), codigo).unwrap();
        pasta
    }

    /// Cria e publica um pacote no registro local.
    fn publicar(&self, nome: &str, versao: &str, deps: &str, codigo: &str) {
        let pasta = self.pacote(nome, versao, deps, codigo);
        let s = self.gandr(&pasta, &["pacote", "publicar"]);
        assert!(s.status.success(), "{}", texto(&s.stderr));
    }

    /// Um projeto vazio (só o `pacote.toml`) em `raiz/<nome>`.
    fn projeto(&self, nome: &str) -> PathBuf {
        let pasta = self.raiz.join(nome);
        std::fs::create_dir_all(&pasta).unwrap();
        std::fs::write(
            pasta.join("pacote.toml"),
            format!("[pacote]\nnome = \"{nome}\"\nversao = \"0.1.0\"\n"),
        )
        .unwrap();
        pasta
    }
}

impl Drop for Ambiente {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.raiz);
    }
}

fn texto(v: &[u8]) -> String {
    String::from_utf8_lossy(v).to_string()
}

fn ler(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn ok(s: &Output) -> String {
    assert!(
        s.status.success(),
        "saída: {}\nerros: {}",
        texto(&s.stdout),
        texto(&s.stderr)
    );
    texto(&s.stdout)
}

fn tem_git() -> bool {
    Command::new("git")
        .arg("--version")
        .output()
        .is_ok_and(|s| s.status.success())
}

fn git(pasta: &Path, args: &[&str]) {
    let s = Command::new("git")
        .args([
            "-c",
            "user.name=Turma",
            "-c",
            "user.email=turma@exemplo.invalid",
        ])
        .args([
            "-c",
            "init.defaultBranch=principal",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .current_dir(pasta)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .unwrap();
    assert!(s.status.success(), "git {args:?}: {}", texto(&s.stderr));
}

const CORES_1_0: &str = "exportar função vermelho(): texto {\n    retorna \"vermelho\";\n}\n";
const CORES_1_1: &str = "exportar função vermelho(): texto {\n    retorna \"vermelho vivo\";\n}\n";
const GRAF: &str = "importar { vermelho } de \"cores\";\n\nexportar função pintar(x: texto): texto {\n    retorna \"${x} em ${vermelho()}\";\n}\n";

#[test]
fn novo_cria_um_pacote_que_empacota() {
    let a = Ambiente::novo("novo");
    ok(&a.gandr(&a.raiz, &["pacote", "novo", "texto-util"]));
    let pasta = a.raiz.join("texto-util");
    assert!(ler(&pasta.join("pacote.toml")).contains("nome = \"texto-util\""));
    assert!(pasta.join("principal.gandr").is_file());
    let s = ok(&a.gandr(&pasta, &["pacote", "empacotar"]));
    assert!(s.contains("empacotado texto-util 0.1.0"), "{s}");
    assert!(pasta.join("alvo/pacote/texto-util-0.1.0.tar.gz").is_file());
    // os testes do modelo passam
    let s = a.gandr(&pasta, &["testar"]);
    assert!(
        s.status.success(),
        "{}{}",
        texto(&s.stdout),
        texto(&s.stderr)
    );
    // nome inválido é recusado com explicação
    let s = a.gandr(&a.raiz, &["pacote", "novo", "Texto Util"]);
    assert!(!s.status.success());
    assert!(texto(&s.stderr).contains("erro:"), "{}", texto(&s.stderr));
    // o apelido no plural e sem acento também vale
    let s = ok(&a.gandr(&pasta, &["pacotes", "arvore"]));
    assert!(s.contains("texto-util 0.1.0"), "{s}");
}

#[test]
fn registro_local_dependencias_cruzadas_e_trava() {
    let a = Ambiente::novo("cruzadas");
    a.publicar("cores", "1.0.0", "", CORES_1_0);
    a.publicar("cores", "1.1.0", "", CORES_1_1);
    a.publicar("graf", "1.0.0", "cores = \"^1.0\"\n", GRAF);
    // índice: um arquivo por pacote, as versões em ordem
    let indice = ler(&a.registro().join("indice/cores.toml"));
    assert!(
        indice.find("1.0.0").unwrap() < indice.find("1.1.0").unwrap(),
        "{indice}"
    );
    assert!(a
        .registro()
        .join("arquivos/cores/cores-1.1.0.tar.gz")
        .is_file());

    // publicar a mesma versão de novo é recusado
    let pasta = a.pacote("cores", "1.0.0", "", CORES_1_0);
    let s = a.gandr(&pasta, &["pacote", "publicar"]);
    assert!(!s.status.success());
    assert!(texto(&s.stderr).contains("1.0.0"), "{}", texto(&s.stderr));

    let app = a.projeto("app");
    let s = ok(&a.gandr(&app, &["pacote", "adicionar", "graf"]));
    assert!(s.contains("graf = \"^1.0.0\""), "{s}");
    let trava = ler(&app.join("pacote.trava"));
    assert!(trava.contains("nome = \"graf\""), "{trava}");
    assert!(trava.contains("versao = \"1.1.0\""), "{trava}");
    assert!(trava.contains("soma = \""), "{trava}");

    std::fs::write(
        app.join("principal.gandr"),
        "importar { pintar } de \"graf\";\nescreva(pintar(\"casa\"));\n",
    )
    .unwrap();
    let s = ok(&a.gandr(&app, &["principal.gandr"]));
    assert_eq!(s, "casa em vermelho vivo\n");

    // cores não foi declarado pelo app: só o graf pode importá-lo
    std::fs::write(
        app.join("direto.gandr"),
        "importar { vermelho } de \"cores\";\nescreva(vermelho());\n",
    )
    .unwrap();
    let s = a.gandr(&app, &["direto.gandr"]);
    assert!(!s.status.success());
    let e = texto(&s.stderr);
    assert!(
        e.contains("E2170") && e.contains("gandr pacote adicionar cores"),
        "{e}"
    );

    let s = ok(&a.gandr(&app, &["pacote", "árvore"]));
    assert!(s.contains("graf 1.0.0") && s.contains("cores 1.1.0"), "{s}");

    let s = ok(&a.gandr(&app, &["pacote", "buscar", "cor"]));
    assert!(s.contains("cores 1.1.0") && !s.contains("graf"), "{s}");

    // instalar de novo não muda nada, byte a byte
    let s = ok(&a.gandr(&app, &["pacote", "instalar"]));
    assert!(s.contains("a trava não mudou"), "{s}");
    assert_eq!(ler(&app.join("pacote.trava")), trava);

    // sem o cache, instalar baixa de novo e confere a soma
    std::fs::remove_dir_all(a.casa().join("pacotes")).unwrap();
    let s = a.gandr(&app, &["principal.gandr"]);
    assert!(texto(&s.stderr).contains("E2171"), "{}", texto(&s.stderr));
    let s = ok(&a.gandr(&app, &["pacote", "instalar"]));
    assert!(s.contains("baixado"), "{s}");
    assert_eq!(
        ok(&a.gandr(&app, &["principal.gandr"])),
        "casa em vermelho vivo\n"
    );

    // uma versão incompatível com a trava
    let toml = ler(&app.join("pacote.toml")).replace("^1.0.0", "^2.0");
    std::fs::write(app.join("pacote.toml"), toml).unwrap();
    let s = a.gandr(&app, &["principal.gandr"]);
    assert!(texto(&s.stderr).contains("E2172"), "{}", texto(&s.stderr));

    ok(&a.gandr(&app, &["pacote", "remover", "graf"]));
    assert!(!ler(&app.join("pacote.toml")).contains("graf"));
    let s = ok(&a.gandr(&app, &["pacote", "instalar"]));
    assert!(s.contains("nenhuma dependência"), "{s}");
}

#[test]
fn conflito_tem_mensagem_clara_e_nao_estraga_o_projeto() {
    let a = Ambiente::novo("conflito");
    a.publicar("base", "1.0.0", "", "exportar const N = 1;\n");
    a.publicar("base", "2.0.0", "", "exportar const N = 2;\n");
    a.publicar(
        "velho",
        "1.0.0",
        "base = \"^1\"\n",
        "exportar const V = 1;\n",
    );
    a.publicar(
        "novo",
        "1.0.0",
        "base = \"^2\"\n",
        "exportar const W = 1;\n",
    );
    let app = a.projeto("app");
    ok(&a.gandr(&app, &["pacote", "adicionar", "velho"]));
    let antes = (
        ler(&app.join("pacote.toml")),
        ler(&app.join("pacote.trava")),
    );
    let s = a.gandr(&app, &["pacote", "adicionar", "novo"]);
    assert!(!s.status.success());
    let e = texto(&s.stderr);
    assert!(e.contains("não há versão de `base`"), "{e}");
    assert!(e.contains("velho 1.0.0 pede base ^1"), "{e}");
    assert!(e.contains("novo 1.0.0 pede base ^2"), "{e}");
    assert!(e.contains("versões que existem: 1.0.0, 2.0.0"), "{e}");
    // o pacote.toml e a trava ficam como estavam
    let depois = (
        ler(&app.join("pacote.toml")),
        ler(&app.join("pacote.trava")),
    );
    assert_eq!(antes, depois);
    // pacote que não existe
    let s = a.gandr(&app, &["pacote", "adicionar", "fantasma"]);
    assert!(
        texto(&s.stderr).contains("fantasma"),
        "{}",
        texto(&s.stderr)
    );
}

#[test]
fn atualizar_respeita_a_trava_e_congelado_recusa_mudancas() {
    let a = Ambiente::novo("atualizar");
    a.publicar("cores", "1.0.0", "", CORES_1_0);
    let app = a.projeto("app");
    // `cores@1.0` aceitaria só 1.0.x; `cores@1.0.0` vira `^1.0.0`
    ok(&a.gandr(&app, &["pacote", "adicionar", "cores@1.0.0"]));
    assert!(ler(&app.join("pacote.toml")).contains("cores = \"^1.0.0\""));
    a.publicar("cores", "1.1.0", "", CORES_1_1);
    // instalar fica com o que a trava diz
    ok(&a.gandr(&app, &["pacote", "instalar"]));
    assert!(ler(&app.join("pacote.trava")).contains("versao = \"1.0.0\""));
    // atualizar pega a mais nova que o pacote.toml aceita
    let s = ok(&a.gandr(&app, &["pacote", "atualizar"]));
    assert!(s.contains("cores 1.0.0 -> 1.1.0"), "{s}");
    assert!(ler(&app.join("pacote.trava")).contains("versao = \"1.1.0\""));
    // --congelado não deixa a trava mudar
    let toml = ler(&app.join("pacote.toml")) + "outro = \"^1\"\n";
    std::fs::write(app.join("pacote.toml"), toml).unwrap();
    let s = a.gandr(&app, &["pacote", "instalar", "--congelado"]);
    assert!(!s.status.success());
    assert!(
        texto(&s.stderr).contains("--congelado"),
        "{}",
        texto(&s.stderr)
    );
}

#[test]
fn dependencia_de_caminho_sem_registro() {
    let a = Ambiente::novo("caminho");
    let cores = a.pacote("cores", "1.0.0", "", CORES_1_0);
    let app = a.projeto("app");
    let rel = format!("../fontes/{}", cores.file_name().unwrap().to_string_lossy());
    let s = ok(&a.gandr_com(
        &app,
        "/nao/existe",
        &["pacote", "adicionar", "cores", "--caminho", &rel],
    ));
    assert!(s.contains("caminho = \"../fontes/cores-1.0.0\""), "{s}");
    std::fs::write(
        app.join("principal.gandr"),
        "importar { vermelho } de \"cores\";\nescreva(vermelho());\n",
    )
    .unwrap();
    assert_eq!(
        ok(&a.gandr_com(&app, "/nao/existe", &["principal.gandr"])),
        "vermelho\n"
    );
    let s = ok(&a.gandr_com(&app, "/nao/existe", &["pacote", "árvore"]));
    assert!(s.contains("(caminho ../fontes/cores-1.0.0)"), "{s}");
    // com --dev vai para [dependencias-dev]
    a.pacote("ajuda", "0.1.0", "", "exportar const X = 1;\n");
    let s = ok(&a.gandr_com(
        &app,
        "/nao/existe",
        &[
            "pacote",
            "adicionar",
            "ajuda",
            "--caminho",
            "../fontes/ajuda-0.1.0",
            "--dev",
        ],
    ));
    assert!(s.contains("dependencias-dev"), "{s}");
    // o nome do pacote.toml da pasta tem de bater com o nome pedido
    let s = a.gandr_com(
        &app,
        "/nao/existe",
        &["pacote", "adicionar", "outro", "--caminho", &rel],
    );
    let e = texto(&s.stderr);
    assert!(
        e.contains("(pedida pelo projeto) é o pacote `cores`"),
        "{e}"
    );
    assert!(!ler(&app.join("pacote.toml")).contains("outro"));
}

#[test]
fn dependencia_git_com_repositorio_local() {
    if !tem_git() {
        eprintln!("git não está instalado; teste pulado");
        return;
    }
    let a = Ambiente::novo("git");
    let repo = a.pacote("cores", "1.0.0", "", CORES_1_0);
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-q", "-m", "primeira"]);
    git(&repo, &["tag", "v1.0.0"]);
    std::fs::write(repo.join("principal.gandr"), CORES_1_1).unwrap();
    git(&repo, &["commit", "-q", "-am", "segunda"]);

    let app = a.projeto("app");
    let url = repo.to_string_lossy().to_string();
    let s = ok(&a.gandr(
        &app,
        &[
            "pacote",
            "adicionar",
            "cores",
            "--git",
            &url,
            "--etiqueta",
            "v1.0.0",
        ],
    ));
    assert!(s.contains("etiqueta = \"v1.0.0\""), "{s}");
    let trava = ler(&app.join("pacote.trava"));
    assert!(trava.contains("commit = \""), "{trava}");
    std::fs::write(
        app.join("principal.gandr"),
        "importar { vermelho } de \"cores\";\nescreva(vermelho());\n",
    )
    .unwrap();
    assert_eq!(ok(&a.gandr(&app, &["principal.gandr"])), "vermelho\n");
    let s = ok(&a.gandr(&app, &["pacote", "árvore"]));
    assert!(s.contains("(git "), "{s}");

    // sem etiqueta, o padrão do repositório (o último commit)
    let app2 = a.projeto("app2");
    ok(&a.gandr(&app2, &["pacote", "adicionar", "cores", "--git", &url]));
    std::fs::write(
        app2.join("principal.gandr"),
        "importar { vermelho } de \"cores\";\nescreva(vermelho());\n",
    )
    .unwrap();
    assert_eq!(ok(&a.gandr(&app2, &["principal.gandr"])), "vermelho vivo\n");
}

#[test]
fn registro_git_le_os_pacotes_e_publicar_so_prepara() {
    if !tem_git() {
        eprintln!("git não está instalado; teste pulado");
        return;
    }
    let a = Ambiente::novo("registro-git");
    a.publicar("cores", "1.0.0", "", CORES_1_0);
    let reg = a.registro();
    git(&reg, &["init", "-q"]);
    git(&reg, &["add", "."]);
    git(&reg, &["commit", "-q", "-m", "índice"]);
    let url = format!("file://{}", reg.display());

    let app = a.projeto("app");
    ok(&a.gandr_com(&app, &url, &["pacote", "adicionar", "cores"]));
    std::fs::write(
        app.join("principal.gandr"),
        "importar { vermelho } de \"cores\";\nescreva(vermelho());\n",
    )
    .unwrap();
    assert_eq!(
        ok(&a.gandr_com(&app, &url, &["principal.gandr"])),
        "vermelho\n"
    );

    // publicar num registro Git não envia nada: prepara os arquivos do PR
    let pasta = a.pacote("cores", "1.1.0", "", CORES_1_1);
    let s = ok(&a.gandr_com(&pasta, &url, &["pacote", "publicar"]));
    assert!(s.contains("nada foi enviado"), "{s}");
    assert!(s.contains("pedido de junção"), "{s}");
    let indice = ler(&pasta.join("alvo/publicar/indice/cores.toml"));
    assert!(
        indice.contains("1.0.0") && indice.contains("1.1.0"),
        "{indice}"
    );
    assert!(pasta
        .join("alvo/publicar/arquivos/cores/cores-1.1.0.tar.gz")
        .is_file());
    // o registro continua com um commit só e sem a versão nova
    assert!(!ler(&reg.join("indice/cores.toml")).contains("1.1.0"));
}

#[test]
fn registro_feito_a_mao_com_uma_pasta_por_versao() {
    let a = Ambiente::novo("a-mao");
    let fonte = a.pacote("cores", "1.0.0", "", CORES_1_0);
    ok(&a.gandr(&fonte, &["pacote", "empacotar"]));
    // a entrada do índice que `empacotar` sugere, apontando para uma pasta
    let entrada = ler(&fonte.join("alvo/pacote/cores-1.0.0.indice.toml"))
        .replace("arquivos/cores/cores-1.0.0.tar.gz", "arquivos/cores/1.0.0");
    let destino = a.registro().join("arquivos/cores/1.0.0");
    std::fs::create_dir_all(&destino).unwrap();
    for n in ["pacote.toml", "principal.gandr"] {
        std::fs::copy(fonte.join(n), destino.join(n)).unwrap();
    }
    std::fs::create_dir_all(a.registro().join("indice")).unwrap();
    std::fs::write(
        a.registro().join("indice/cores.toml"),
        format!("nome = \"cores\"\n\n{entrada}"),
    )
    .unwrap();
    let app = a.projeto("app");
    ok(&a.gandr(&app, &["pacote", "adicionar", "cores"]));
    std::fs::write(
        app.join("principal.gandr"),
        "importar { vermelho } de \"cores\";\nescreva(vermelho());\n",
    )
    .unwrap();
    assert_eq!(ok(&a.gandr(&app, &["principal.gandr"])), "vermelho\n");
    // um arquivo mexido depois da publicação não passa pela soma
    std::fs::remove_dir_all(a.casa().join("pacotes")).unwrap();
    std::fs::write(destino.join("principal.gandr"), CORES_1_1).unwrap();
    let s = a.gandr(&app, &["pacote", "instalar"]);
    assert!(!s.status.success());
    assert!(
        texto(&s.stderr).contains("não confere"),
        "{}",
        texto(&s.stderr)
    );
}
