//! Módulos da biblioteca padrão escritos no próprio Gandr, embutidos no
//! binário com `include_str!`: `estruturas` (pilhas, filas, listas, árvores,
//! tabelas hash, grafos) e `algoritmos` (ordenações, buscas, grafos,
//! programação dinâmica e backtracking).
//!
//! O carregador de programas trata `importar { Pilha } de estruturas` como a
//! importação de um arquivo cujo texto vem daqui, com uma chave própria
//! ([`chave`]) que nunca coincide com um arquivo do disco. O aluno pode ler o
//! código (`gandr fonte estruturas.Pilha`) e a documentação
//! (`gandr ajuda estruturas.Pilha`), escritos com comentários `///` e
//! `@complexidade` em cada operação.

use gandr_diagnosticos::sem_acentos;

/// Um módulo escrito em Gandr.
pub struct ModuloEmbutido {
    /// Nome usado no `importar` (com acentos, a forma canônica).
    pub nome: &'static str,
    /// Uma linha sobre o conteúdo (para `gandr ajuda` e a lista de módulos).
    pub resumo: &'static str,
    /// O código, como está no repositório.
    pub codigo: &'static str,
}

/// Os módulos embutidos, na ordem em que aparecem na ajuda.
pub static MODULOS: &[ModuloEmbutido] = &[
    ModuloEmbutido {
        nome: "estruturas",
        resumo: "estruturas de dados genéricas: pilhas, filas, listas ligadas, heaps, árvores, tabelas hash, grafos e união-busca",
        codigo: include_str!("estruturas.gandr"),
    },
    ModuloEmbutido {
        nome: "algoritmos",
        resumo: "algoritmos clássicos instrumentados: ordenações, buscas, grafos, programação dinâmica e backtracking",
        codigo: include_str!("algoritmos.gandr"),
    },
];

/// Prefixo das chaves dos módulos embutidos. Os sinais `<` e `>` não
/// aparecem em caminhos normalizados de arquivos `.gandr` do aluno.
const PREFIXO: &str = "<biblioteca>/";

/// O módulo embutido com este nome (sem diferenciar acentos e maiúsculas).
pub fn modulo(nome: &str) -> Option<&'static ModuloEmbutido> {
    let n = sem_acentos(nome).to_lowercase();
    MODULOS
        .iter()
        .find(|m| sem_acentos(m.nome).to_lowercase() == n)
}

/// A chave (o "caminho") de um módulo embutido no programa.
pub fn chave(m: &ModuloEmbutido) -> String {
    format!("{PREFIXO}{}.gandr", m.nome)
}

/// O nome que aparece nas mensagens e na pilha de chamadas.
pub fn nome_de_arquivo(m: &ModuloEmbutido) -> String {
    format!("biblioteca/{}.gandr", m.nome)
}

/// A chave é de um módulo embutido?
pub fn eh_chave_embutida(chave: &str) -> bool {
    chave.starts_with(PREFIXO)
}

/// Linhas de ligação: `// desenhar: código` vira `código` quando a função
/// global indicada existe na biblioteca (por exemplo `desenhar`, dos
/// desenhos de estruturas). Enquanto ela não existe, a linha continua um
/// comentário e o módulo funciona do mesmo jeito, sem desenho.
pub fn com_ligacoes(codigo: &str, existe: &dyn Fn(&str) -> bool) -> String {
    let mut r = String::with_capacity(codigo.len());
    for linha in codigo.split_inclusive('\n') {
        let recuo = linha.len() - linha.trim_start().len();
        let resto = &linha[recuo..];
        if let Some(chamada) = resto.strip_prefix("// ligação ") {
            if let Some((funcao, codigo)) = chamada.split_once(": ") {
                if existe(funcao.trim()) {
                    r.push_str(&linha[..recuo]);
                    r.push_str(codigo);
                    continue;
                }
            }
        }
        r.push_str(linha);
    }
    r
}

/// O trecho do código que declara `nome` (classe, função ou constante
/// exportada), com os comentários `///` e decoradores logo acima.
pub fn trecho(codigo: &str, nome: &str) -> Option<String> {
    let linhas: Vec<&str> = codigo.lines().collect();
    let alvo = sem_acentos(nome);
    let inicio = linhas.iter().position(|l| {
        let l = l.trim_start();
        let l = l.strip_prefix("exportar ").unwrap_or(l);
        let l = l.strip_prefix("abstrata ").unwrap_or(l);
        let resto = [
            "classe ",
            "interface ",
            "função ",
            "const ",
            "var ",
            "registro ",
            "enumeração ",
        ]
        .iter()
        .find_map(|p| l.strip_prefix(p))
        .or_else(|| l.strip_prefix("classe abstrata "));
        resto.is_some_and(|r| {
            let n: String = r
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            sem_acentos(&n) == alvo
        })
    })?;
    // sobe pelos comentários de documentação e decoradores
    let mut primeiro = inicio;
    while primeiro > 0 {
        let l = linhas[primeiro - 1].trim_start();
        if l.starts_with("///") || l.starts_with('@') {
            primeiro -= 1;
        } else {
            break;
        }
    }
    // desce até a chave que fecha a declaração (ou só a linha, sem chaves)
    let mut profundidade = 0i32;
    let mut abriu = false;
    let mut fim = inicio;
    for (i, l) in linhas.iter().enumerate().skip(inicio) {
        for c in sem_textos(l).chars() {
            match c {
                '{' => {
                    profundidade += 1;
                    abriu = true;
                }
                '}' => profundidade -= 1,
                _ => {}
            }
        }
        fim = i;
        if !abriu || profundidade <= 0 {
            break;
        }
    }
    Some(linhas[primeiro..=fim].join("\n") + "\n")
}

/// A linha sem textos entre aspas e sem comentário de fim de linha (para
/// contar chaves).
fn sem_textos(linha: &str) -> String {
    let mut r = String::new();
    let mut aspas = false;
    let mut anterior = ' ';
    let mut cs = linha.chars().peekable();
    while let Some(c) = cs.next() {
        if aspas {
            if c == '"' && anterior != '\\' {
                aspas = false;
            }
        } else if c == '"' {
            aspas = true;
        } else if c == '/' && cs.peek() == Some(&'/') {
            break;
        } else {
            r.push(c);
        }
        anterior = c;
    }
    r
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn acha_os_modulos_sem_diferenciar_acentos() {
        assert_eq!(modulo("estruturas").unwrap().nome, "estruturas");
        assert_eq!(modulo("Algoritmos").unwrap().nome, "algoritmos");
        assert!(modulo("matemática").is_none());
        assert!(eh_chave_embutida(&chave(modulo("estruturas").unwrap())));
        assert!(!eh_chave_embutida("pasta/estruturas.gandr"));
    }

    #[test]
    fn ligacoes_so_viram_codigo_quando_a_funcao_existe() {
        let c = "a()\n    // ligação desenhar: desenhar(v)\nb()\n";
        assert_eq!(com_ligacoes(c, &|_| false), c);
        assert_eq!(
            com_ligacoes(c, &|f| f == "desenhar"),
            "a()\n    desenhar(v)\nb()\n"
        );
    }

    #[test]
    fn trecho_de_uma_classe_com_a_documentacao() {
        let c = "var x = 1\n/// Doc.\n@visualizar(como: \"pilha\")\nexportar classe Pilha<T> {\n    f() { escreva(\"}\") }\n}\nclasse Outra { }\n";
        assert_eq!(
            trecho(c, "Pilha").unwrap(),
            "/// Doc.\n@visualizar(como: \"pilha\")\nexportar classe Pilha<T> {\n    f() { escreva(\"}\") }\n}\n"
        );
        assert_eq!(trecho(c, "Outra").unwrap(), "classe Outra { }\n");
        assert!(trecho(c, "Nada").is_none());
    }

    #[test]
    fn os_modulos_embutidos_documentam_cada_operacao() {
        // cada método público de uma classe exportada tem `///` e `@complexidade`
        for m in MODULOS {
            let linhas: Vec<&str> = m.codigo.lines().collect();
            for (i, l) in linhas.iter().enumerate() {
                if l.trim_start().starts_with("@complexidade") {
                    assert!(
                        linhas[..i]
                            .iter()
                            .rev()
                            .take(6)
                            .any(|x| x.trim_start().starts_with("///")),
                        "{}:{}: @complexidade sem documentação ///",
                        m.nome,
                        i + 1
                    );
                }
            }
        }
    }
}
