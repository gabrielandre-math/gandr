//! Envolver linhas com `se`, `se / senão`, `enquanto`, `para`, `para cada` e `tente`.

use super::extrair::instrucoes_selecionadas;
use super::*;

/// As formas de envolver: título, abertura (com `{r}` e `{u}`), fechamento, marcador a selecionar.
const FORMAS: &[(&str, &str, &str, &str)] = &[
    ("Envolver com se", "se condição {", "}", "condição"),
    (
        "Envolver com se / senão",
        "se condição {",
        "} senão {\n{r}{u}\n{r}}",
        "condição",
    ),
    (
        "Envolver com enquanto",
        "enquanto condição {",
        "}",
        "condição",
    ),
    ("Envolver com para", "para {i} de 1 até n {", "}", "n"),
    (
        "Envolver com para cada",
        "para cada item em lista {",
        "}",
        "lista",
    ),
    (
        "Envolver com tente / pegue",
        "tente {",
        "} pegue (erro) {\n{r}{u}\n{r}}",
        "",
    ),
];

pub fn acoes(c: &Ctx, a: usize, b: usize) -> Vec<Acao> {
    let Some((_, sel)) = instrucoes_selecionadas(c, a, b) else {
        return Vec::new();
    };
    let (ini, fim) = (sel.inicio as usize, sel.fim as usize);
    if !comeca_linha(c.texto, ini) {
        return Vec::new();
    }
    // O que nasce lá dentro e é usado depois deixaria de ser visto.
    let some_depois = c.est.indice.decls.iter().any(|(p, d)| {
        *p >= sel.inicio
            && *p < sel.fim
            && eh_variavel(d)
            && c.usos(*p).iter().any(|u| u.inicio >= sel.fim)
    });
    if some_depois {
        return Vec::new();
    }
    let la = inicio_da_linha(c.texto, ini);
    let r = recuo(c.texto, ini).to_string();
    let u = unidade(c.texto);
    let corpo = reindentar(&c.texto[la..fim], &r, &format!("{r}{u}"));
    let i = c.nome_livre("i");
    let mut v = Vec::new();
    for (titulo, abre, fecha, marca) in FORMAS {
        let abre = abre.replace("{i}", &i);
        let fecha = fecha.replace("{r}", &r).replace("{u}", &u);
        let novo = format!("{r}{abre}\n{corpo}\n{r}{fecha}");
        let (desloc, tam) = if marca.is_empty() {
            // Cursor na linha vazia do `pegue`.
            (novo.len() - r.len() - 2, 0)
        } else {
            (r.len() + abre.find(marca).unwrap(), marca.len())
        };
        v.push(
            Acao::nova(
                *titulo,
                "refactor.surround",
                c.principal,
                vec![Troca { ini: la, fim, novo }],
            )
            .com_cursor(0, desloc, tam),
        );
    }
    v
}
