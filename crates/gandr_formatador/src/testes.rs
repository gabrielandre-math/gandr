use super::*;

fn f(texto: &str) -> String {
    let r = formatar_interno(texto, &Opcoes::default()).unwrap_or_else(|d| panic!("{d:#?}"));
    assert!(r.conferido, "a conferência de tokens falhou para:\n{texto}");
    r.texto
}

#[test]
fn espacos_basicos() {
    assert_eq!(f("var x=1+2*3;"), "var x = 1 + 2 * 3;\n");
    assert_eq!(f("escreva( x ,y );"), "escreva(x, y);\n");
    assert_eq!(f("var v:inteiro[]=[1,2];"), "var v: inteiro[] = [1, 2];\n");
}

/// Todos os `.gandr` de `exemplos/` e `conformidade/`.
pub(crate) fn corpus() -> Vec<std::path::PathBuf> {
    fn coletar(dir: &std::path::Path, saida: &mut Vec<std::path::PathBuf>) {
        let mut v: Vec<_> = std::fs::read_dir(dir)
            .unwrap()
            .flatten()
            .map(|e| e.path())
            .collect();
        v.sort();
        for p in v {
            if p.is_dir() {
                coletar(&p, saida);
            } else if p.extension().is_some_and(|e| e == "gandr") {
                saida.push(p);
            }
        }
    }
    let raiz = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut v = Vec::new();
    coletar(&raiz.join("exemplos"), &mut v);
    coletar(&raiz.join("conformidade"), &mut v);
    v
}

#[test]
fn corpus_conferido_e_idempotente() {
    let despejo = std::env::var_os("GANDR_FMT_DESPEJO").map(std::path::PathBuf::from);
    let mut falhas = Vec::new();
    for p in corpus() {
        let texto = std::fs::read_to_string(&p).unwrap();
        let Ok(r) = formatar_interno(&texto, &Opcoes::default()) else {
            continue;
        };
        if !r.conferido {
            falhas.push(format!("{}: conferência falhou", p.display()));
            continue;
        }
        if let Some(d) = &despejo {
            let nome = p.to_string_lossy().replace('/', "_");
            std::fs::create_dir_all(d).unwrap();
            std::fs::write(d.join(nome), &r.texto).unwrap();
        }
        let segunda = formatar_interno(&r.texto, &Opcoes::default())
            .unwrap_or_else(|e| panic!("{}: a saída não analisa: {e:#?}", p.display()));
        if segunda.texto != r.texto {
            falhas.push(format!(
                "{}: não é idempotente\n--- primeira ---\n{}\n--- segunda ---\n{}",
                p.display(),
                r.texto,
                segunda.texto
            ));
        }
    }
    assert!(falhas.is_empty(), "{}", falhas.join("\n\n"));
}

/// Gerador pseudoaleatório simples (sem dependências), reprodutível.
struct Sorteio(u64);

impl Sorteio {
    fn ate(&mut self, n: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 33) % n
    }
}

/// Bagunça os espaços de um programa sem mudar os tokens nem as quebras de linha:
/// espaços entre tokens viram 0 a 3 espaços (nunca 0 onde havia espaço) e a
/// indentação vira qualquer coisa. Comentários e textos ficam como estão.
fn baguncar(texto: &str, semente: u64) -> String {
    let (tokens, _) = gandr_sintaxe::tokenizar(texto, 0);
    let toks: Vec<_> = tokens
        .iter()
        .filter(|t| !matches!(t.tk, Tk::NovaLinha | Tk::Fim))
        .collect();
    let mut r = Sorteio(semente);
    let mut saida = String::new();
    let mut fim = 0usize;
    for (k, t) in toks.iter().enumerate() {
        let inicio = t.span.inicio as usize;
        let lacuna = &texto[fim..inicio];
        let perto_de_seta = matches!(t.tk, Tk::SetaEsquerda)
            || (k > 0 && matches!(toks[k - 1].tk, Tk::SetaEsquerda));
        if lacuna.contains("//") || lacuna.contains("/*") || perto_de_seta {
            saida.push_str(lacuna);
        } else {
            let quebras = lacuna.matches('\n').count();
            for _ in 0..quebras {
                saida.push('\n');
            }
            let n = if quebras > 0 {
                r.ate(9)
            } else if lacuna.is_empty() || k == 0 {
                r.ate(2)
            } else {
                1 + r.ate(3)
            };
            for _ in 0..n {
                saida.push(' ');
            }
        }
        saida.push_str(&texto[inicio..t.span.fim as usize]);
        fim = t.span.fim as usize;
    }
    saida.push_str(&texto[fim..]);
    saida
}

#[test]
fn espacos_baguncados_dao_o_mesmo_resultado() {
    let mut testados = 0;
    for (n, p) in corpus().iter().enumerate() {
        let texto = std::fs::read_to_string(p).unwrap();
        // (só os que o analisador aceita direto: sem `#nível` de turma)
        let Ok(esperado) = formatar_interno(&texto, &Opcoes::default()).map(|r| r.texto) else {
            continue;
        };
        for semente in 0..3u64 {
            let feio = baguncar(&texto, semente * 7919 + n as u64);
            let obtido = formatar_interno(&feio, &Opcoes::default())
                .unwrap_or_else(|d| panic!("{}: {d:#?}\n{feio}", p.display()));
            assert!(obtido.conferido, "{}", p.display());
            assert_eq!(
                obtido.texto,
                esperado,
                "{} (semente {semente}) deu outro resultado; entrada:\n{feio}",
                p.display()
            );
        }
        testados += 1;
    }
    assert!(testados > 300);
}

#[test]
fn comentarios_ficam_onde_estavam() {
    let entrada = "// topo\nvar x = 1;   // alinhado\n/* bloco */ var y = f(/* dentro */ x);\n\
                   se x {\n// dentro do bloco\nescreva(x); /* fim */\n    // antes do fecha\n}\n";
    let saida = f(entrada);
    assert_eq!(
        saida,
        "// topo\nvar x = 1;   // alinhado\n/* bloco */ var y = f(/* dentro */ x);\n\
         se x {\n    // dentro do bloco\n    escreva(x); /* fim */\n    // antes do fecha\n}\n"
    );
}

#[test]
fn textos_saem_como_foram_escritos() {
    let entrada = "var t = \"\"\"\n        um   \n          dois ${ x+1 }\n        \"\"\";\n\
                   escreva(\"a  b ${ y :.2}\",c\"cru\\n\");\n";
    let saida = f(entrada);
    assert!(saida.contains("\"\"\"\n        um   \n          dois ${ x+1 }\n        \"\"\""));
    assert!(saida.contains("escreva(\"a  b ${ y :.2}\", c\"cru\\n\");"));
}

#[test]
fn linhas_em_branco_no_maximo_uma() {
    assert_eq!(
        f("\n\n\nvar a = 1;\n\n\n\nvar b = 2;\n\n\n"),
        "var a = 1;\n\nvar b = 2;\n"
    );
    assert_eq!(f("se a {\n\n    b();\n\n}\n"), "se a {\n    b();\n}\n");
}

#[test]
fn blocos_de_varias_linhas_sao_normalizados() {
    assert_eq!(
        f("função f() { var a = 1;\n    retorna a; }"),
        "função f() {\n    var a = 1;\n    retorna a;\n}\n"
    );
    assert_eq!(
        f("se a {\n    b();\n}\nsenão {\n    c();\n}"),
        "se a {\n    b();\n} senão {\n    c();\n}\n"
    );
    // bloco de uma linha antes do `senão` fica como o autor escreveu
    assert_eq!(
        f("se a { b(); }\nsenão { c(); }"),
        "se a { b(); }\nsenão { c(); }\n"
    );
    // comentário entre `}` e `senão` impede a junção
    assert_eq!(
        f("se a {\n    b();\n}\n// outro caso\nsenão { c(); }"),
        "se a {\n    b();\n}\n// outro caso\nsenão { c(); }\n"
    );
}

#[test]
fn bloco_curto_que_nao_cabe_e_aberto() {
    let opcoes = Opcoes {
        largura: 30,
        indentacao: 2,
    };
    let saida = formatar_com("se condicao { escreva(\"um texto comprido\"); }", &opcoes).unwrap();
    assert_eq!(
        saida,
        "se condicao {\n  escreva(\"um texto comprido\");\n}\n"
    );
    assert_eq!(f("se x { escreva(1); }"), "se x { escreva(1); }\n");
    assert_eq!(f("se x {   }"), "se x { }\n");
}

#[test]
fn operadores_unarios_genericos_e_opcionais() {
    assert_eq!(f("var a=- -x;"), "var a = - -x;\n");
    assert_eq!(f("var a=2- -x*(-3);"), "var a = 2 - -x * (-3);\n");
    assert_eq!(f("var a=!b;"), "var a = !b;\n");
    assert_eq!(
        f("var m:dicionário<texto,Lista<Lista<inteiro>>>={:};"),
        "var m: dicionário<texto, Lista<Lista<inteiro>>> = {:};\n"
    );
    assert_eq!(
        f("var v:Lista<inteiro>=[];"),
        "var v: Lista<inteiro> = [];\n"
    );
    assert_eq!(f("var p:Ponto?=nulo;"), "var p: Ponto? = nulo;\n");
    assert_eq!(f("var q=p?.x??0;"), "var q = p?.x ?? 0;\n");
    assert_eq!(f("var q=c?1:2;"), "var q = c ? 1 : 2;\n");
    assert_eq!(f("var q=p!.x;"), "var q = p!.x;\n");
    assert_eq!(f("var q=a<b;"), "var q = a < b;\n");
    assert_eq!(f("var q=0<=i<n;"), "var q = 0 <= i < n;\n");
    assert_eq!(f("i++"), "i++;\n");
    assert_eq!(f("var v=0..n;"), "var v = 0..n;\n");
}

#[test]
fn colecoes_e_chamadas() {
    assert_eq!(f("var d={ \"a\" : 1 };"), "var d = {\"a\": 1};\n");
    assert_eq!(f("var c=# { 1,2 };"), "var c = #{1, 2};\n");
    assert_eq!(f("escreva ( v.contém (1) );"), "escreva(v.contém(1));\n");
    assert_eq!(f("para cada(k,v)em d{ }"), "para cada (k, v) em d { }\n");
    assert_eq!(
        f("importar {a,b como c} de \"m\";"),
        "importar { a, b como c } de \"m\";\n"
    );
}

#[test]
fn escolha_indenta_os_casos() {
    assert_eq!(
        f("escolha x {\ncaso 1: a()\ncaso 2:\nb()\npadrão:\nc()\n}"),
        "escolha x {\n    caso 1: a();\n    caso 2:\n        b();\n    padrão:\n        c();\n}\n"
    );
}

#[test]
fn classes_e_operadores() {
    let entrada = "@sobrescreve\nclasse A<T>herda B implementa C<T>,D{\nprivado estático n:inteiro=0;\n\
                   operador +(o:A<T>):A<T>{retorna o;}\noperador []=(i:inteiro,v:T){ }\nconstrutor(x:T){super.construtor(x);}\n}";
    assert_eq!(
        f(entrada),
        "@sobrescreve\nclasse A<T> herda B implementa C<T>, D {\n    privado estático n: inteiro = 0;\n    \
         operador +(o: A<T>): A<T> { retorna o; }\n    operador []=(i: inteiro, v: T) { }\n    \
         construtor(x: T) { super.construtor(x); }\n}\n"
    );
}

#[test]
fn continuacao_de_linha_e_cadeia_fluente() {
    assert_eq!(f("var a = 1 +\n2 +\n3;"), "var a = 1 +\n    2 +\n    3;\n");
    assert_eq!(
        f("var r = v\n.filtrar(x => x > 1)\n.mapear(x => x * 2);"),
        "var r = v\n    .filtrar(x => x > 1)\n    .mapear(x => x * 2);\n"
    );
    assert_eq!(f("escreva(\n1,\n2\n);"), "escreva(\n    1,\n    2\n);\n");
}

#[test]
fn entradas_especiais() {
    assert_eq!(f(""), "");
    assert_eq!(f("\n\n  \n"), "");
    assert_eq!(f("// só comentário"), "// só comentário\n");
    assert_eq!(
        f("\u{feff}var a=1;\r\nvar b=2;\r\n"),
        "var a = 1;\nvar b = 2;\n"
    );
    assert_eq!(f("se x<-1 { }"), "se x<-1 { }\n");
}

#[test]
fn erro_de_sintaxe_devolve_diagnosticos() {
    let erros = formatar("var = 3\nse x {").unwrap_err();
    assert!(erros.iter().any(|d| d.eh_erro()));
}

#[test]
fn funcao_com_nome_de_palavra_de_contexto() {
    let t = "função fora() {\n    função passo(): inteiro {\n        retorna 1;\n    }\n    escreva(passo());\n}\n";
    assert_eq!(f(t), t);
}

#[test]
fn preserva_o_nivel_proprio_da_turma() {
    let t = "#nível sem-ordenar\nvar   x=1\nescreva( x )\n";
    let f = formatar(t).unwrap();
    assert_eq!(f, "#nível sem-ordenar\nvar x = 1;\nescreva(x);\n");
    assert_eq!(formatar(&f).unwrap(), f);
    // a linha em branco depois da diretiva fica
    let t = "#nível sem-ordenar\n\nescreva(1);\n";
    assert_eq!(formatar(t).unwrap(), t);
    // níveis da linguagem continuam com o analisador
    assert!(formatar("#nível poo\nvar x = 1;\n")
        .unwrap()
        .starts_with("#nível poo\n"));
}

#[test]
fn blocos_no_estilo_do_visualg_ficam_como_foram_escritos() {
    let entrada = "para i de 1 ate 3 faca\nescreva(i);\n  se i==2 entao\n escreva(\"x\");\n   senao\nescreva(\"y\");\nfimse\nfimpara\nrepita\n escreva(1);\nate verdadeiro;\nenquanto falso faca\nse verdadeiro { escreva(1); }\nfimenquanto\nescolha 2\ncaso 1, 2\nescreva(1);\noutrocaso\nescreva(2);\nfimescolha\n";
    let esperado = "para i de 1 ate 3 faca\n    escreva(i);\n    se i == 2 entao\n        escreva(\"x\");\n    senao\n        escreva(\"y\");\n    fimse\nfimpara\nrepita\n    escreva(1);\nate verdadeiro;\nenquanto falso faca\n    se verdadeiro { escreva(1); }\nfimenquanto\nescolha 2\n    caso 1, 2\n        escreva(1);\n    outrocaso\n        escreva(2);\nfimescolha\n";
    assert_eq!(f(entrada), esperado);
    assert_eq!(f(esperado), esperado);
    // uma linha só continua numa linha só
    assert_eq!(
        f("para x em [1,2] faca escreva(x); fimpara"),
        "para x em [1, 2] faca escreva(x); fimpara\n"
    );
}

/// A linha comprida que se abre pede o `;` do último campo: ele já sai na primeira vez.
#[test]
fn registro_comprido_sai_pronto_na_primeira_vez() {
    let uma = f("registro Endereco { rua: texto, numero: inteiro, cidade: texto, complemento: texto, bairro: texto, estado: texto }\n");
    assert!(uma.contains("estado: texto;\n}"), "{uma}");
    assert_eq!(f(&uma), uma);
}

/// O erro é achado depois de o texto receber os `;`, mas aponta para o que a
/// pessoa escreveu, inclusive com letra que ocupa mais de um byte.
#[test]
fn erro_aponta_para_o_texto_que_a_pessoa_escreveu() {
    for (texto, alvo) in [
        ("var a = 1\nvar b = 2\nvar c = 3\nvar x = ) + 1\n", ')'),
        ("var ação = 1\nescreva(ação)\nvar saída = ) + ação\n", ')'),
        ("escreva(1)😀\n", '😀'),
        ("escreva(1)\nescreva(2)😀\nescreva(3)\n", '😀'),
        ("var a = 1;\nvar x = ) + 1;\n", ')'),
    ] {
        let erros = formatar(texto).unwrap_err();
        let trecho = erros.iter().find(|d| d.eh_erro()).unwrap().span_principal();
        let inicio = trecho.unwrap().inicio as usize;
        assert_eq!(inicio, texto.rfind(alvo).unwrap(), "{texto}{erros:#?}");
    }
}
