//! Programas completos de cada dialeto: traduz, roda no Gandr e compara a saída.

use gandr_dialetos::{dialeto_da_extensao, dialeto_do_arquivo, traduzir, Dialeto, Traducao};

fn rodar(d: Dialeto, texto: &str, entrada: &str) -> (Traducao, String) {
    let t = traduzir(d, "teste", texto);
    assert!(
        !t.tem_erros(),
        "a tradução falhou: {:#?}",
        t.diagnosticos
            .iter()
            .map(|d| format!("{} {}", d.codigo, d.mensagem))
            .collect::<Vec<_>>()
    );
    let r = gandr_cli::rodar("teste.gandr", &t.codigo, entrada, Some(1_000_000));
    assert!(
        r.ok(),
        "o programa traduzido falhou:\n{}\n{:#?}",
        t.codigo,
        r.diagnosticos
            .iter()
            .map(|d| format!("{} {}", d.codigo, d.mensagem))
            .collect::<Vec<_>>()
    );
    assert_eq!(t.mapa_linhas.len(), t.codigo.lines().count());
    (t, r.saida)
}

fn confere(d: Dialeto, texto: &str, entrada: &str, esperado: &str) {
    let (t, saida) = rodar(d, texto, entrada);
    assert_eq!(saida, esperado, "código traduzido:\n{}", t.codigo);
}

#[test]
fn extensoes() {
    assert_eq!(dialeto_da_extensao("a.alg"), Some(Dialeto::VisuAlg));
    assert_eq!(dialeto_da_extensao("dir/B.ALG"), Some(Dialeto::VisuAlg));
    assert_eq!(dialeto_da_extensao("x.por"), Some(Dialeto::PortugolStudio));
    assert_eq!(dialeto_da_extensao("x.delegua"), Some(Dialeto::Delegua));
    assert_eq!(dialeto_da_extensao("x.egua"), Some(Dialeto::Delegua));
    assert_eq!(dialeto_da_extensao("x.gandr"), None);
    assert_eq!(dialeto_da_extensao("semextensao"), None);
    assert_eq!(dialeto_da_extensao("x.pitu"), Some(Dialeto::Pitugues));
    assert_eq!(dialeto_da_extensao("x.pitugues"), Some(Dialeto::Pitugues));
    assert_eq!(dialeto_da_extensao("x.poti"), Some(Dialeto::Potigol));
    assert_eq!(dialeto_da_extensao("x.mapler"), Some(Dialeto::Mapler));
    assert_eq!(dialeto_da_extensao("x.calango"), Some(Dialeto::Calango));
    assert_eq!(dialeto_da_extensao("x.ipt"), Some(Dialeto::PortugolIpt));
    assert_eq!(dialeto_da_extensao("x.birl"), Some(Dialeto::Birl));
    assert_eq!(dialeto_da_extensao("x.prisma"), Some(Dialeto::Prisma));
    assert_eq!(dialeto_da_extensao("x.tenda"), Some(Dialeto::Tenda));
    assert_eq!(dialeto_da_extensao("x.guarani"), Some(Dialeto::Guarani));
    for d in Dialeto::TODOS {
        assert_eq!(Dialeto::pelo_nome(d.chave()), Some(d));
        assert_eq!(Dialeto::pelo_nome(d.nome()), Some(d));
        for e in d.extensoes() {
            assert_eq!(dialeto_da_extensao(&format!("a.{e}")), Some(d));
        }
    }
    assert_eq!(
        Dialeto::pelo_nome("Portugol IPT"),
        Some(Dialeto::PortugolIpt)
    );
    assert_eq!(Dialeto::pelo_nome("égua"), Some(Dialeto::Delegua));
    assert_eq!(Dialeto::pelo_nome("klingon"), None);
}

#[test]
fn diretiva_escolhe_o_dialeto() {
    let t = "#dialeto pituguês\nimprima(1)\n";
    assert_eq!(dialeto_do_arquivo("a.txt", t), Some(Dialeto::Pitugues));
    // a diretiva vale mais que a extensão
    assert_eq!(dialeto_do_arquivo("a.alg", t), Some(Dialeto::Pitugues));
    assert_eq!(
        dialeto_do_arquivo("a.txt", "\n// dialeto: visualg\n"),
        Some(Dialeto::VisuAlg)
    );
    assert_eq!(
        dialeto_do_arquivo("a.por", "programa {}"),
        Some(Dialeto::PortugolStudio)
    );
    assert_eq!(dialeto_do_arquivo("a.txt", "imprima(1);"), None);
    confere(Dialeto::Pitugues, t, "", "1\n");
    // nome desconhecido na diretiva é erro
    let r = traduzir(Dialeto::Pitugues, "a", "#dialeto klingon\nimprima(1)\n");
    assert!(r.diagnosticos.iter().any(|d| d.codigo == "E1512"));
}

// ----------------------------------------------------------------------
// Pituguês
// ----------------------------------------------------------------------

#[test]
fn pitugues_blocos_por_recuo() {
    confere(
        Dialeto::Pitugues,
        "total = 0\nfuncao somar(lista):\n    s = 0\n    para cada x em lista:\n        se x > 0:\n            s += x\n    retorna s\n\nimprima(somar([1, -2, 3]))\n",
        "",
        "4\n",
    );
}

#[test]
fn pitugues_declaracao_sobe_para_fora_do_bloco() {
    // `maior` nasce dentro do `se`, mas é usada depois dele
    confere(
        Dialeto::Pitugues,
        "x = 5\nse x > 3:\n    maior = Verdadeiro\nsenao:\n    maior = Falso\nimprima(maior)\n",
        "",
        "verdadeiro\n",
    );
}

#[test]
fn pitugues_f_string_e_chaves_escapadas() {
    confere(
        Dialeto::Pitugues,
        "n = 3\nimprima(f\"{n} itens {{ok}}\")\n",
        "",
        "3 itens {ok}\n",
    );
}

#[test]
fn pitugues_parenteses_atravessam_linhas() {
    confere(
        Dialeto::Pitugues,
        "v = soma = (1 +\n    2 +\n        3)\nimprima(v, soma)\n",
        "",
        "6 6\n",
    );
}

#[test]
fn pitugues_erros_de_recuo() {
    let t = traduzir(
        Dialeto::Pitugues,
        "a",
        "se 1 < 2:\n        x = 1\n    y = 2\n",
    );
    assert!(t.diagnosticos.iter().any(|d| d.codigo == "E1511"));
    let t = traduzir(Dialeto::Pitugues, "a", "se 1 < 2:\nx = 1\n");
    assert!(t.diagnosticos.iter().any(|d| d.codigo == "E1504"));
}

// ----------------------------------------------------------------------
// VisuAlg
// ----------------------------------------------------------------------

#[test]
fn visualg_media_e_condicionais() {
    confere(
        Dialeto::VisuAlg,
        r#"Algoritmo "Media"
// calcula a média de duas notas
Var
   n1, n2, media: Real
   nome: Caractere
Inicio
   Escreva("Nome: ")
   Leia(nome)
   Leia(n1, n2)
   media <- (n1 + n2) / 2
   EscrevaL(nome, ", sua média é ", media:5:2)
   Se media >= 7 Entao
      EscrevaL("Aprovado")
   Senao
      Se media >= 5 entao
         escreval("Recuperação")
      senao
         escreval("Reprovado")
      fimse
   FimSe
FimAlgoritmo
"#,
        "Ana\n6\n5\n",
        "Nome: Ana, sua média é  5,50\nRecuperação\n",
    );
}

#[test]
fn visualg_lacos_vetores_e_matrizes() {
    confere(
        Dialeto::VisuAlg,
        r#"algoritmo "lacos"
var
   v: vetor[1..5] de inteiro
   m: vetor[1..2, 1..3] de inteiro
   i, j, soma: inteiro
inicio
   para i de 1 ate 5 faca
      v[i] <- i * i
   fimpara
   soma <- 0
   i <- 1
   enquanto i <= 5 faca
      soma <- soma + v[i]
      i <- i + 1
   fimenquanto
   escreval("soma = ", soma)
   para i de 1 ate 2 faca
      para j de 1 ate 3 faca
         m[i, j] <- i * 10 + j
      fimpara
   fimpara
   escreval(m[2, 3])
   i <- 10
   repita
      i <- i - 3
   ate i < 0
   escreval(i)
   para i de 10 ate 1 passo -4 faca
      escreva(i, " ")
   fimpara
   escreval()
fimalgoritmo
"#,
        "",
        "soma = 55\n23\n-2\n10 6 2 \n",
    );
}

#[test]
fn visualg_funcoes_procedimentos_e_referencia() {
    confere(
        Dialeto::VisuAlg,
        r#"algoritmo "funcoes"
var
   a, b: inteiro
funcao fat(n: inteiro): inteiro
var r: inteiro
inicio
   se n <= 1 entao
      retorne 1
   fimse
   r <- n * fat(n - 1)
   retorne r
fimfuncao
procedimento troca(var x, y: inteiro)
var t: inteiro
inicio
   t <- x
   x <- y
   y <- t
fimprocedimento
inicio
   a <- 3
   b <- 8
   troca(a, b)
   escreval(a, " ", b)
   escreval(fat(5))
   escreval(10 div 3, " ", 10 mod 3, " ", 2 ^ 10)
   escreval(nao (a > b) e verdadeiro, " ", (a = 8) xou (b = 3))
fimalgoritmo
"#,
        "",
        "8 3\n120\n3 1 1024\nfalso falso\n",
    );
}

#[test]
fn visualg_escolha_e_funcoes_de_texto() {
    confere(
        Dialeto::VisuAlg,
        r#"algoritmo "texto"
var
   s: caractere
   k: inteiro
inicio
   s <- "Gandr"
   escreval(compr(s), " ", maiusc(s), " ", minusc(s))
   escreval(copia(s, 2, 3), " ", pos("nd", s), " ", asc("A"), " ", carac(66))
   escreval(caracpnum("42") + 1, " ", numpcarac(7) + "!")
   escreval(abs(-3), " ", int(7.9), " ", raizq(16), " ", quad(3))
   para k de 1 ate 4 faca
      escolha k
      caso 1
         escreval("um")
      caso 2, 3
         escreval("dois ou três")
      outrocaso
         escreval("outro")
      fimescolha
   fimpara
fimalgoritmo
"#,
        "",
        "5 GANDR gandr\nand 3 65 B\n43 7!\n3 7 4 9\num\ndois ou três\ndois ou três\noutro\n",
    );
}

#[test]
fn visualg_erro_de_sintaxe_aponta_o_original() {
    let texto = "algoritmo \"x\"\nvar\n   a: inteiro\ninicio\n   se a > 1\n      a <- 2\n   fimse\nfimalgoritmo\n";
    let t = traduzir(Dialeto::VisuAlg, "x.alg", texto);
    assert!(t.tem_erros());
    assert!(t.codigo.is_empty());
    let d = t.diagnosticos.iter().find(|d| d.eh_erro()).unwrap();
    assert!(d.codigo.starts_with("E15"), "{}", d.codigo);
    let span = d.span_principal().unwrap();
    assert!((span.inicio as usize) < texto.len());
}

#[test]
fn visualg_nao_declarada() {
    let t = traduzir(
        Dialeto::VisuAlg,
        "x.alg",
        "algoritmo \"x\"\ninicio\n   y <- 2\nfimalgoritmo\n",
    );
    assert!(t.diagnosticos.iter().any(|d| d.codigo == "E1507"));
}

#[test]
fn visualg_mapa_de_linhas() {
    let t = traduzir(
        Dialeto::VisuAlg,
        "x.alg",
        "algoritmo \"x\"\nvar a: inteiro\ninicio\na <- 1\nescreval(a)\nfimalgoritmo\n",
    );
    assert!(!t.tem_erros());
    let linha = t
        .codigo
        .lines()
        .position(|l| l.contains("escreva("))
        .unwrap();
    assert_eq!(t.linha_original(linha), Some(5));
}

// ----------------------------------------------------------------------
// Portugol Studio
// ----------------------------------------------------------------------

#[test]
fn portugol_bibliotecas_e_vetores() {
    confere(
        Dialeto::PortugolStudio,
        r#"programa
{
    inclua biblioteca Matematica --> mat
    inclua biblioteca Texto --> tx
    inclua biblioteca Util --> u

    const inteiro TAM = 5

    funcao inicio()
    {
        inteiro v[TAM] = {5, 3, 9, 1, 7}
        inteiro maior = v[0]
        para (inteiro i = 1; i < TAM; i++)
        {
            se (v[i] > maior)
            {
                maior = v[i]
            }
        }
        escreva("maior: ", maior, "\n")
        escreva(mat.potencia(2.0, 3.0), " ", mat.raiz(27.0, 3.0), "\n")
        escreva(tx.caixa_alta("abc"), " ", tx.numero_caracteres("gandr"), "\n")
        escreva(u.numero_elementos(v), "\n")
        cadeia nome = "Portugol"
        escreva(tx.extrair_subtexto(nome, 0, 4), "\n")
    }
}
"#,
        "",
        "maior: 9\n8.0 3.0\nABC 5\n5\nPort\n",
    );
}

#[test]
fn portugol_funcoes_referencia_e_matriz() {
    confere(
        Dialeto::PortugolStudio,
        r#"programa
{
    funcao trocar(inteiro &a, inteiro &b)
    {
        inteiro t = a
        a = b
        b = t
    }

    funcao inteiro somar_matriz(inteiro m[][])
    {
        inteiro s = 0
        para (inteiro i = 0; i < 2; i++)
            para (inteiro j = 0; j < 3; j++)
                s += m[i][j]
        retorne s
    }

    funcao inicio()
    {
        inteiro x = 1, y = 2
        trocar(x, y)
        escreva(x, " ", y, "\n")
        inteiro m[2][3] = {{1, 2, 3}, {4, 5, 6}}
        escreva(somar_matriz(m), "\n")
        escreva(7 / 2, " ", 7.0 / 2, " ", 7 % 3, "\n")
        logico ok = verdadeiro e nao falso
        escreva(ok, "\n")
    }
}
"#,
        "",
        "2 1\n21\n3 3.5 1\nverdadeiro\n",
    );
}

#[test]
fn portugol_escolha_lacos_e_leia() {
    confere(
        Dialeto::PortugolStudio,
        r#"programa
{
    funcao inicio()
    {
        inteiro op, n
        real r
        cadeia s
        leia(op, r)
        leia(s)
        escolha (op)
        {
            caso 1:
                escreva("um\n")
                pare
            caso 2:
            caso 3:
                escreva("dois ou três\n")
                pare
            caso contrario:
                escreva("outro\n")
        }
        n = 3
        faca
        {
            escreva(n, " ")
            n--
        }
        enquanto (n > 0)
        escreva("\n", r * 2, " ", s, "\n")
    }
}
"#,
        "3\n1.5\nolá\n",
        "dois ou três\n3 2 1 \n3.0 olá\n",
    );
}

#[test]
fn portugol_biblioteca_nao_suportada() {
    let t = traduzir(
        Dialeto::PortugolStudio,
        "x.por",
        "programa {\n inclua biblioteca Graficos --> g\n funcao inicio() { }\n}\n",
    );
    assert!(t.diagnosticos.iter().any(|d| d.codigo == "E1508"));
}

// ----------------------------------------------------------------------
// Delégua
// ----------------------------------------------------------------------

#[test]
fn delegua_basico() {
    confere(
        Dialeto::Delegua,
        r#"// teste básico
var nome = "Mundo"
escreva("Olá, " + nome + "!")
var a, b = 10, 4
escreva(a + b, a - b, a * b, a / b, a % b)
var v = [1, 2, 3]
v.empilhar(4)
escreva(v, tamanho(v))
para (var i = 0; i < 3; i++) {
    escrevaMesmaLinha(i)
}
escreva("")
para cada x em v {
    se (x % 2 == 0) {
        escreva(x, "par")
    } senao se (x == 3) {
        escreva("três")
    } senão {
        escreva(x, "ímpar")
    }
}
funcao fat(n) {
    se (n <= 1) retorna 1
    retorna n * fat(n - 1)
}
escreva(fat(5))
var d = {"um": 1, "dois": 2}
escreva(d["dois"], d)
var k = 0
enquanto (k < 3) { k = k + 1 }
fazer { k-- } enquanto (k > 0)
escolha (k) {
    caso 0:
        escreva("zero")
    padrao:
        escreva("outro")
}
escreva("interpolado ${k + 1} fim")
var misto = [1, "dois", 3.5, verdadeiro, nulo]
escreva(misto)
"#,
        "",
        "Olá, Mundo!\n14 6 40 2.5 2\n[1, 2, 3, 4] 4\n012\n1 ímpar\n2 par\ntrês\n4 par\n120\n2 {\"um\": 1, \"dois\": 2}\nzero\ninterpolado 1 fim\n[1, \"dois\", 3.5, verdadeiro, nulo]\n",
    );
}

#[test]
fn delegua_classes_e_erros() {
    let texto = r#"classe Animal {
    construtor(nome) {
        isto.nome = nome
    }
    falar() {
        retorna isto.nome + " faz algum som"
    }
}
classe Cachorro herda Animal {
    construtor(nome, raca) {
        super(nome)
        isto.raca = raca
    }
    falar() {
        retorna isto.nome + " late"
    }
}
var a = Animal("Bicho")
var c = novo Cachorro("Rex", "vira-lata")
escreva(a.falar())
escreva(c.falar(), c.raca)
tente {
    falhar "deu ruim"
} pegue (erro) {
    escreva("capturado: " + erro.mensagem)
} finalmente {
    escreva("fim")
}
"#;
    let (t, saida) = rodar(Dialeto::Delegua, texto, "");
    assert_eq!(
        saida,
        "Bicho faz algum som\nRex late vira-lata\ncapturado: deu ruim\nfim\n"
    );
    for codigo in ["W0151", "W0152", "W0159", "W0157", "W0156"] {
        assert!(
            t.diagnosticos.iter().any(|d| d.codigo == codigo),
            "faltou o aviso {codigo}"
        );
    }
    assert!(t.diagnosticos.iter().all(|d| !d.eh_erro()));
}

#[test]
fn delegua_funcoes_globais_e_anonimas() {
    confere(
        Dialeto::Delegua,
        r#"var nums = [5, 3, 8, 1]
escreva(ordenar(nums))
escreva(mapear(nums, funcao(x) { retorna x * 10 }))
escreva(filtrarPor(nums, funcao(x) { retorna x > 2 }))
escreva(somar(nums))
var dobro = funcao(x) {
    retorna x * 2
}
escreva(dobro(21))
var t = "abc"
escreva(t.maiusculo(), tamanho(t), texto(42) + "!", inteiro("7") + 1)
var x = 5
x += 2
x *= 3
escreva(x)
escreva(2 ** 10, 7 \ 2, nao verdadeiro, 3 em [1, 2, 3])
var p, q = 0, 0
p = q = 7
escreva(p + q)
"#,
        "",
        "[1, 3, 5, 8]\n[50, 30, 80, 10]\n[5, 3, 8]\n17\n42\nABC 3 42! 8\n21\n1024 3 falso verdadeiro\n14\n",
    );
}

#[test]
fn delegua_aleatorio_entre() {
    // o maior limite fica de fora; com limites iguais o sorteio dá o limite
    confere(
        Dialeto::Delegua,
        r#"escreva(aleatorioEntre(1, 1));
var n = 3;
escreva(aleatorioEntre(n, n));
escreva(aleatorioEntre(n, n + 1));
escreva(aleatorioEntre(1));
var ok = verdadeiro;
para (var i = 0; i < 200; i++) {
    var a = aleatorioEntre(2, 5);
    var b = aleatorioEntre(5, 2);
    var c = aleatorioEntre(n, 0);
    se (a < 2 ou a > 4 ou b < 2 ou b > 4 ou c < 0 ou c > 2) { ok = falso; }
}
escreva(ok);
"#,
        "",
        "1\n3\n3\n0\nverdadeiro\n",
    );
}

#[test]
fn delegua_leia() {
    confere(
        Dialeto::Delegua,
        "var nome = leia();\nvar idade = inteiro(leia());\nescreva(nome + \" tem \" + texto(idade + 1));\n",
        "Ana\n20\n",
        "Ana tem 21\n",
    );
}

#[test]
fn delegua_recurso_nao_suportado() {
    let t = traduzir(
        Dialeto::Delegua,
        "x.delegua",
        "interface Forma {\n    area();\n}\n",
    );
    assert!(t.diagnosticos.iter().any(|d| d.codigo == "E1506"));
}

#[test]
fn delegua_erro_de_sintaxe() {
    let t = traduzir(Dialeto::Delegua, "x.delegua", "var x = (1 + \n");
    assert!(t.tem_erros());
    assert!(t
        .diagnosticos
        .iter()
        .filter(|d| d.eh_erro())
        .all(|d| d.codigo.starts_with("E15")));
}

#[test]
fn auxiliares_compilam() {
    let codigo = gandr_dialetos::codigo_das_auxiliares();
    let r = gandr_cli::rodar("auxiliares.gandr", &codigo, "", Some(1_000));
    let erros: Vec<String> = r
        .diagnosticos
        .iter()
        .filter(|d| d.eh_erro())
        .map(|d| format!("{} {} {:?}", d.codigo, d.mensagem, d.span_principal()))
        .collect();
    assert!(erros.is_empty(), "{erros:#?}");
}

#[test]
fn traducao_enxuta() {
    // variáveis que só guardam inteiros ficam inteiras, sem conversão nem parênteses
    let (t, saida) = rodar(
        Dialeto::Delegua,
        "var soma = 0;\npara (var i = 0; i < 4; i++) {\n    soma = soma + i * 2;\n}\nescreva(soma);\nvar x = 1;\nx = x / 2;\nescreva(x, verdadeiro);\nescreva((1 + 2) * 3);\n",
        "",
    );
    assert_eq!(saida, "12\n0.5 verdadeiro\n9\n");
    for linha in [
        "var soma: inteiro = 0;",
        "soma = soma + (i * 2)",
        "escreva(soma);",
        "var x: qualquer = 1;",
        "escreva(_g_dl_texto(x), verdadeiro);",
        "escreva((1 + 2) * 3);",
    ] {
        assert!(
            t.codigo.contains(linha),
            "falta `{linha}` em:\n{}",
            t.codigo
        );
    }
    assert!(!t.codigo.contains("_g_dl_somar"), "{}", t.codigo);
    // `escreva("...\n")` sem quebra vira um `escreva` com a quebra do Gandr
    let (t, saida) = rodar(
        Dialeto::PortugolStudio,
        "programa {\n\tfuncao inicio() {\n\t\tinteiro n = 3\n\t\tescreva(\"n = \", n, \"\\n\")\n\t\tescreva(\"fim\\n\")\n\t\tescreva(\"\\\\n\")\n\t}\n}\n",
        "",
    );
    assert_eq!(saida, "n = 3\nfim\n\\n");
    assert!(
        t.codigo.contains("escreva(\"n = \", n, separador: \"\");"),
        "{}",
        t.codigo
    );
    assert!(t.codigo.contains("escreva(\"fim\");"), "{}", t.codigo);
    assert!(
        t.codigo.contains("escreva(\"\\\\n\", fim: \"\");"),
        "{}",
        t.codigo
    );
    assert!(!t.codigo.contains("\n\n\n"), "{}", t.codigo);
}

// ----------------------------------------------------------------------
// Potigol
// ----------------------------------------------------------------------

#[test]
fn potigol_indices_comecam_em_1() {
    confere(
        Dialeto::Potigol,
        "v = [7, 8, 9]\ni = 2\nescreva v[1], v[i], v[i + 1]\n",
        "",
        "7 8 9\n",
    );
}

#[test]
fn potigol_ultimo_valor_e_o_resultado() {
    confere(
        Dialeto::Potigol,
        "sinal(n: Inteiro): Texto\n  se n < 0 então\n    \"negativo\"\n  senãose n == 0 então\n    \"zero\"\n  senão\n    \"positivo\"\n  fim\nfim\nescreva sinal(-3), sinal(0), sinal(5)\n",
        "",
        "negativo zero positivo\n",
    );
}

#[test]
fn potigol_troca_paralela() {
    confere(
        Dialeto::Potigol,
        "var a := 1\nvar b := 2\na, b := b, a\nescreva a, b\n",
        "",
        "2 1\n",
    );
}

#[test]
fn potigol_leitura() {
    confere(
        Dialeto::Potigol,
        "n = leia_inteiro\nx = leia_real\nescreva n * 2, x + 1\n",
        "21\n0.5\n",
        "42 1.5\n",
    );
}

#[test]
fn calango_palavras_sem_caixa_e_nomes_com_caixa() {
    confere(
        Dialeto::Calango,
        "algoritmo a;\nPRINCIPAL\n    inteiro x <- 1, X <- 2;\n    ESCREVAL(x, \" \", X);\nfimprincipal\n",
        "",
        "1 2\n",
    );
}

#[test]
fn calango_funcao_e_leitura() {
    confere(
        Dialeto::Calango,
        "algoritmo a;\nfuncao inteiro dobro(inteiro n)\n    retorna n * 2;\nfimFuncao\nprincipal\n    inteiro n;\n    leia(n);\n    escreval(dobro(n));\nfimPrincipal\n",
        "21\n",
        "42\n",
    );
}

#[test]
fn calango_erro_nao_cascateia() {
    let t = traduzir(
        Dialeto::Calango,
        "a",
        "algoritmo a;\nprincipal\n    se 1 > 0 entao\n        escreval(1);\nfimPrincipal\n",
    );
    assert_eq!(t.diagnosticos.len(), 1, "{:?}", t.diagnosticos);
    assert_eq!(t.diagnosticos[0].codigo, "E1504");
}

#[test]
fn mapler_vetor_de_1_e_modulo() {
    confere(
        Dialeto::Mapler,
        "variaveis\n    v: vetor[1..3] de inteiro;\n    i: inteiro;\n    m: modulo;\ninicio\n    para i de 1 ate 3 faca\n        v[i] <- i * 10;\n    fim para;\n    m;\nfim\nmodulo m;\ninicio\n    escrever v[1] + v[3];\nfim;\n",
        "",
        "40\n",
    );
}

#[test]
fn ipt_escolhe_e_diferente() {
    confere(
        Dialeto::PortugolIpt,
        "inicio\n    inteiro x <- 2\n    se x =/= 3 entao\n        escrever \"diferente\"\n    fimse\n    escolhe x\n        caso 1: escrever \"um\"\n        caso 2: escrever \"dois\"\n        defeito: escrever \"outro\"\n    fimescolhe\nfim\n",
        "",
        "diferente\ndois\n",
    );
}

#[test]
fn ipt_sem_funcoes() {
    let t = traduzir(Dialeto::PortugolIpt, "a", "inicio\n    funcao f()\nfim\n");
    assert_eq!(t.diagnosticos[0].codigo, "E1506");
}

#[test]
fn birl_printf_e_chamada_em_valor() {
    confere(
        Dialeto::Birl,
        "OH O HOME AI PO (MONSTRO DOBRO(MONSTRO N))\n    BORA CUMPADE N * 2;\nBIRL\nHORA DO SHOW\n    MONSTRO X = 1 + AJUDA O MALUCO TA DOENTE DOBRO(4);\n    CE QUER VER ESSA PORRA? (\"[%3d] %.1f %s\\n\", X, 2.26, \"ok\");\n    BORA CUMPADE 0;\nBIRL\n",
        "",
        "[  9] 2.3 ok\n",
    );
}

#[test]
fn prisma_concatenacao_tamanho_e_divisao_inteira() {
    confere(
        Dialeto::Prisma,
        "-- comentário\nlocal t = \"ab\" .. 1 .. 2\nimprima(t, #t, 7 /. 2)\n",
        "",
        "ab12 4 3\n",
    );
}

#[test]
fn prisma_ternario_e_para_numerico() {
    confere(
        Dialeto::Prisma,
        "para i = 1, 3 faca\n    imprima(i % 2 == 0 ? \"par\" ou \"ímpar\")\nfim\n",
        "",
        "ímpar\npar\nímpar\n",
    );
}

#[test]
fn prisma_global_vista_na_funcao() {
    confere(
        Dialeto::Prisma,
        "contador = 0\nfuncao conta()\n    contador = contador + 1\nfim\nconta()\nconta()\nimprima(contador)\n",
        "",
        "2\n",
    );
}

#[test]
fn tenda_e_e_nao_e() {
    confere(
        Dialeto::Tenda,
        "seja x = 2\nexiba(x é 2, x não é 2, x é 2 e x não é 3)\n",
        "",
        "verdadeiro falso verdadeiro\n",
    );
}

#[test]
fn tenda_se_com_e_sem_faca() {
    confere(
        Dialeto::Tenda,
        "seja n = 5\nse n > 3 então faça exiba(\"a\") fim senão faça exiba(\"b\") fim\nse n < 3 então\n    exiba(\"c\")\nsenão\n    exiba(\"d\")\nfim\n",
        "",
        "a\nd\n",
    );
}

#[test]
fn tenda_ate_fora_do_para() {
    let t = traduzir(Dialeto::Tenda, "a", "seja l = 1 até 3\n");
    assert_eq!(t.diagnosticos[0].codigo, "E1506");
}

#[test]
fn guarani_hai() {
    confere(Dialeto::Guarani, "hai(\"Mba'e\", 1 + 1)\n", "", "Mba'e 2\n");
}

#[test]
fn potigol_propriedade_dentro_da_interpolacao() {
    confere(
        Dialeto::Potigol,
        "nomes = [\"Ana\", \"Bia\"]\nescreva \"{nomes.tamanho} nomes, o primeiro é {nomes[1]}\"\n",
        "",
        "2 nomes, o primeiro é Ana\n",
    );
}

#[test]
fn pitugues_intervalo_como_o_range() {
    confere(
        Dialeto::Pitugues,
        "para i em intervalo(3):\n    escreva(i)\npara i em intervalo(10, 0, -4):\n    escreva(i)\nn = 2\npara i em intervalo(1, n + 1):\n    escreva(i * 10)\n",
        "",
        "0\n1\n2\n10\n6\n2\n10\n20\n",
    );
}
