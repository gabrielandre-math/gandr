//! Consertos de um toque (Ctrl+. ou Alt+Enter) para os erros de quem está
//! começando ou vem de outra linguagem: `div`, `else`, `1,75`, `&&`, aspas
//! curvas, o `;` depois do `se`, a falta de um `)`. Cada um faz o que a
//! sugestão da mensagem diz, no trecho que ela aponta. O que pede uma decisão
//! de quem escreve (um caso base, um valor inicial) fica só na mensagem.

use gandr_diagnosticos::Diagnostico;

use super::acoes::Troca;
use super::recursos::eh_letra;

/// Palavras e sinais de outras linguagens com a forma do Gandr.
const FORMAS: &[(&str, &str)] = &[
    ("div", "/"),
    ("mod", "%"),
    ("retorne", "retorna"),
    ("return", "retorna"),
    ("else", "senao"),
    ("elif", "senao se"),
    ("elseif", "senao se"),
    ("senaose", "senao se"),
    ("se nao", "senao"),
    ("<>", "!="),
    ("=!", "!="),
    ("&&", "e"),
    ("||", "ou"),
    ("def", "funcao"),
    ("func", "funcao"),
    ("function", "funcao"),
    ("procedimento", "funcao"),
    ("True", "verdadeiro"),
    ("true", "verdadeiro"),
    ("False", "falso"),
    ("false", "falso"),
    ("None", "nulo"),
    ("null", "nulo"),
    ("this", "isto"),
    ("self", "isto"),
    ("=+", "+="),
    ("=-", "-="),
    ("≥", ">="),
    ("≤", "<="),
    ("≠", "!="),
    ("–", "-"),
    ("—", "-"),
];

/// Os trechos entre crases da sugestão que são código pronto (sem `...`).
fn prontos(sug: &str) -> Vec<&str> {
    sug.split('`')
        .skip(1)
        .step_by(2)
        .filter(|s| !s.is_empty() && !s.contains("..."))
        .collect()
}

fn troca(ini: usize, fim: usize, novo: impl Into<String>) -> Troca {
    Troca {
        ini,
        fim,
        novo: novo.into(),
    }
}

/// O fim da instrução que contém `pos`: depois do `;` ou no fim da linha.
fn fim_da_instrucao(texto: &str, pos: usize) -> usize {
    let resto = &texto[pos..];
    let linha = &resto[..resto.find('\n').unwrap_or(resto.len())];
    pos + linha.find(';').map_or(linha.trim_end().len(), |i| i + 1)
}

fn inicio_da_linha(texto: &str, pos: usize) -> usize {
    texto[..pos].rfind('\n').map_or(0, |i| i + 1)
}

fn recuo(linha: &str) -> usize {
    linha.len() - linha.trim_start().len()
}

/// O `)` que fecha o `(` em `abre`.
fn fecho(texto: &str, abre: usize) -> Option<usize> {
    let mut nivel = 0;
    for (i, c) in texto[abre..].char_indices() {
        match c {
            '(' => nivel += 1,
            ')' => {
                nivel -= 1;
                if nivel == 0 {
                    return Some(abre + i + 1);
                }
            }
            '\n' => return None,
            _ => {}
        }
    }
    None
}

/// Um nome, com campos: `x`, `aluno.nota`.
fn caminho_simples(s: &str) -> usize {
    s.char_indices()
        .find(|(_, c)| !eh_letra(*c) && *c != '.')
        .map_or(s.len(), |(i, _)| i)
}

type Conserto = (String, Vec<Troca>);

/// Os consertos do diagnóstico, o melhor primeiro (vazio: nenhum sem dúvida).
pub(crate) fn consertar(d: &Diagnostico, texto: &str, ini: usize, fim: usize) -> Vec<Conserto> {
    let atual = &texto[ini..fim];
    let sug = d.sugestao.as_deref().unwrap_or("");
    let prontos = prontos(sug);
    let um = |titulo: String, t: Vec<Troca>| vec![(titulo, t)];
    let por = |novo: &str| um(format!("Trocar por `{novo}`"), vec![troca(ini, fim, novo)]);
    let antes = &texto[..ini];
    let depois = &texto[fim..];
    let linha = inicio_da_linha(texto, ini);

    // aspas: fecha as que faltam, endireita as curvas
    if d.codigo == "E0002" {
        let f = texto[ini..].find('\n').map_or(texto.len(), |i| ini + i);
        let dentro = texto[ini..f].trim_end_matches([';', ')', ']', ' ']);
        if let Some(a) = dentro.chars().next().filter(|c| matches!(c, '"' | '\'')) {
            let p = ini + dentro.len();
            return um("Fechar as aspas".into(), vec![troca(p, p, a)]);
        }
        return Vec::new();
    }
    if matches!(atual, "“" | "”" | "„" | "‘" | "’") {
        let f = texto[ini..].find('\n').map_or(texto.len(), |i| ini + i);
        let trocas = texto[linha..f]
            .char_indices()
            .filter_map(|(i, c)| {
                let reta = match c {
                    '“' | '”' | '„' => "\"",
                    '‘' | '’' => "'",
                    _ => return None,
                };
                Some(troca(linha + i, linha + i + c.len_utf8(), reta))
            })
            .collect();
        return um("Usar aspas retas".into(), trocas);
    }

    // `break` num `escolha` sobra: cada `caso` já termina automaticamente
    if matches!(atual, "break" | "pare" | "interrompa") {
        let ultimo = |p: &str| antes.rfind(p).unwrap_or(0);
        let laco = ["enquanto", "para ", "repita"]
            .iter()
            .map(|p| ultimo(p))
            .max()
            .unwrap_or(0);
        if ultimo("escolha") > laco {
            let i = antes.trim_end_matches(' ').len();
            return um(
                format!("Apagar `{atual}`"),
                vec![troca(i, fim_da_instrucao(texto, ini), "")],
            );
        }
        return por("sustar");
    }
    if atual == "else" {
        if let Some(r) = depois.trim_start().strip_prefix("if") {
            if r.starts_with([' ', '(']) {
                let f = texto.len() - r.len();
                return um(
                    "Trocar por `senao se`".into(),
                    vec![troca(ini, f, "senao se")],
                );
            }
        }
    }
    if let Some((_, certo)) = FORMAS.iter().find(|(e, _)| *e == atual) {
        return por(certo);
    }

    if d.codigo == "E2010" {
        for (errado, certo) in [("=>", ">="), ("=<", "<=")] {
            if let Some(i) = atual.find(errado) {
                return um(
                    format!("Trocar por `{certo}`"),
                    vec![troca(ini + i, ini + i + 2, certo)],
                );
            }
        }
    }
    if sug.starts_with("para multiplicar") {
        if atual == "x" {
            return por("*");
        }
        return prontos
            .iter()
            .find(|p| p.len() > 1)
            .map_or(Vec::new(), |p| por(p));
    }

    // sinais que sobram ou faltam
    if sug.starts_with("tire este `;`") {
        return um("Tirar o `;`".into(), vec![troca(ini, fim, "")]);
    }
    if sug.starts_with("tire o `entao`") {
        let i = antes.trim_end_matches(' ').len();
        return um("Tirar o `entao`".into(), vec![troca(i, fim, "")]);
    }
    if sug.starts_with("apague este `}`") {
        let so = texto[linha..ini].trim().is_empty() && depois.starts_with('\n');
        return um(
            "Apagar este `}`".into(),
            vec![if so {
                troca(linha, fim + 1, "")
            } else {
                troca(ini, fim, "")
            }],
        );
    }
    if sug.starts_with("acrescente `}`") {
        let p = texto.trim_end().len();
        return um("Fechar o bloco com `}`".into(), vec![troca(p, p, "\n}")]);
    }
    if matches!(atual, ";" | "" | "\n") {
        for f in [")", "]"] {
            if d.mensagem.starts_with(&format!("esperava `{f}`")) {
                let p = antes.trim_end_matches(' ').len();
                return um(format!("Pôr o `{f}` que falta"), vec![troca(p, p, f)]);
            }
        }
    }

    // blocos sem chaves
    if sug.starts_with("o bloco do `") || sug.starts_with("o bloco do Gandr") {
        let base = recuo(&texto[linha..]);
        let fim_linha = texto[ini..].find('\n').map_or(texto.len(), |i| ini + i);
        let so_uma = atual != ":";
        let mut p = fim_linha;
        let mut ultima = None;
        while p < texto.len() {
            let f = texto[p + 1..].find('\n').map_or(texto.len(), |i| p + 1 + i);
            let l = &texto[p + 1..f];
            if !l.trim().is_empty() {
                if recuo(l) <= base {
                    break;
                }
                ultima = Some(f);
                if so_uma {
                    break;
                }
            }
            p = f;
        }
        let Some(u) = ultima else { return Vec::new() };
        let i = antes.trim_end_matches(' ').len();
        let f = if so_uma { i } else { fim };
        return um(
            "Pôr o bloco entre chaves".into(),
            vec![
                troca(i, f, " {"),
                troca(u, u, format!("\n{}}}", " ".repeat(base))),
            ],
        );
    }
    if sug.starts_with("para testar outra condição") && atual.starts_with("sen") {
        return um("Trocar por `senao se`".into(), vec![troca(fim, fim, " se")]);
    }

    // números
    if atual == "%" {
        let i = antes
            .rfind(|c: char| !c.is_ascii_digit() && c != '.')
            .map_or(0, |i| i + 1);
        return prontos.first().filter(|_| i < ini).map_or(Vec::new(), |p| {
            um(format!("Escrever `{p}`"), vec![troca(i, fim, *p)])
        });
    }
    if sug.contains("no lugar de `") && prontos.len() == 2 {
        let (novo, velho) = (prontos[0], prontos[1]);
        let achado = atual.rmatch_indices(velho).find(|(i, _)| {
            let vizinho = |c: Option<char>| c.is_some_and(|c| eh_letra(c) || c == '.');
            !vizinho(atual[..*i].chars().next_back())
                && !vizinho(atual[i + velho.len()..].chars().next())
        });
        return achado.map_or(Vec::new(), |(i, v)| {
            um(
                format!("Trocar `{velho}` por `{novo}`"),
                vec![troca(ini + i, ini + i + v.len(), novo)],
            )
        });
    }
    if atual == "R$" {
        let f = fim + (depois.len() - depois.trim_start_matches(' ').len());
        return um("Tirar o `R$`".into(), vec![troca(ini, f, "")]);
    }
    if matches!(d.codigo, "E1026" | "E0003") || sug.starts_with("junte as palavras") {
        return prontos
            .iter()
            .map(|p| (format!("Escrever `{p}`"), vec![troca(ini, fim, *p)]))
            .collect();
    }

    // leitura e escrita
    if sug.starts_with("para mostrar algo na tela use escreva") {
        let n = caminho_simples(&texto[ini..]);
        if texto[ini + n..].starts_with('(') {
            return um(
                "Trocar por `escreva`".into(),
                vec![troca(ini, ini + n, "escreva")],
            );
        }
    }
    if sug.contains("veio do `leia()`") {
        let achado = prontos
            .last()
            .and_then(|p| Some(&p[p.find("leia.")?..p.find('(')?]));
        let onde = antes.rmatch_indices("leia(").find(|(i, _)| {
            let l = inicio_da_linha(texto, *i);
            texto[l..*i].trim_end().strip_suffix('=').is_some_and(|e| {
                let e = e.split(':').next().unwrap_or(e).trim_end();
                e.ends_with(atual) && !e[..e.len() - atual.len()].ends_with(eh_letra)
            })
        });
        if let (Some(novo), Some((i, _))) = (achado, onde) {
            return um(format!("Ler com `{novo}()`"), vec![troca(i, i + 4, novo)]);
        }
        return Vec::new();
    }
    if sug.starts_with("o `leia` devolve o que foi digitado") {
        if let (Some(p), Some(i)) = (prontos.last(), antes.rfind("leia")) {
            if i >= linha {
                return um(
                    format!("Escrever `{p}`"),
                    vec![troca(i, fim_da_instrucao(texto, fim), *p)],
                );
            }
        }
    }
    if let (true, Some(p), Some(i)) = (
        sug.starts_with("o certo é `escreva("),
        prontos.first(),
        antes.rfind("escreva"),
    ) {
        return um(
            format!("Escrever `{p}`"),
            vec![troca(i, fim_da_instrucao(texto, fim), *p)],
        );
    }
    if sug.starts_with("use `formatar`") {
        if let (Some(p), Some(i)) = (prontos.last(), antes.rfind("escreva(")) {
            if let Some(f) = fecho(texto, i + 7) {
                return um("Usar `formatar`".into(), vec![troca(i, f, *p)]);
            }
        }
    }

    // textos com valores
    if atual == "f" && depois.starts_with(['"', '\'']) {
        let aspa = &depois[..1];
        if let Some(n) = depois[1..].find(aspa) {
            let mut t = vec![troca(ini, fim, "")];
            for (i, _) in depois[1..=n].match_indices('{') {
                t.push(troca(fim + 1 + i, fim + 1 + i, "$"));
            }
            return um("Usar `${ }` no texto".into(), t);
        }
    }
    if d.codigo == "W0121" && atual.matches('%').count() == 1 {
        let i = atual.find('%').unwrap_or(0);
        let tipo = atual[i + 1..]
            .find(|c: char| !c.is_ascii_digit() && c != '.')
            .map_or(atual.len(), |k| i + 1 + k + 1);
        if let Some(r) = depois.strip_prefix(',').map(str::trim_start) {
            let n = caminho_simples(r);
            if n > 0 && r[n..].starts_with(')') && tipo < atual.len() {
                let f = texto.len() - r.len() + n;
                return um(
                    "Usar `${ }` no texto".into(),
                    vec![
                        troca(ini + i, ini + tipo, format!("${{{}}}", &r[..n])),
                        troca(fim, f, ""),
                    ],
                );
            }
        }
    }
    if sug.starts_with("para juntar texto com outro valor") && atual.ends_with(['"', '\'']) {
        // `"x = " + x`: o valor entra no próprio texto
        if let Some(r) = depois.trim_start().strip_prefix('+').map(str::trim_start) {
            let n = caminho_simples(r);
            if n > 0 && r[n..].trim_start().starts_with([')', ';', ',']) {
                let f = texto.len() - r.len() + n;
                return um(
                    "Usar `${ }` no texto".into(),
                    vec![troca(
                        fim - 1,
                        f,
                        format!("${{{}}}{}", &r[..n], &atual[atual.len() - 1..]),
                    )],
                );
            }
        }
    }

    // comparações
    if sug.starts_with("repita a comparação") {
        let parte = prontos
            .first()
            .and_then(|p| [" ou ", " e "].iter().find_map(|s| p.rsplit_once(s)))
            .map(|(_, p)| p);
        return parte
            .filter(|p| p.ends_with(atual))
            .map_or(Vec::new(), |p| {
                um(format!("Escrever `{p}`"), vec![troca(ini, fim, p)])
            });
    }
    if sug.starts_with("para comparar com um texto, ponha as aspas") {
        return prontos.first().map_or(Vec::new(), |p| por(p));
    }

    // vetores
    if sug.starts_with("para pegar um elemento use colchetes") && depois.starts_with('(') {
        if let Some(f) = fecho(texto, fim) {
            let dentro = &texto[fim + 1..f - 1];
            return um(
                "Usar colchetes".into(),
                vec![troca(fim, f, format!("[{dentro}]"))],
            );
        }
    }
    if atual == "," && prontos.first().is_some_and(|p| p.contains("][")) {
        let f = fim + (depois.len() - depois.trim_start_matches(' ').len());
        return um("Usar `][`".into(), vec![troca(ini, f, "][")]);
    }
    if d.codigo == "E1027" || (d.codigo == "E1025" && prontos.iter().any(|p| p.starts_with("var ")))
    {
        if let Some(p) = prontos.iter().find(|p| p.starts_with("var ")) {
            let i = linha + recuo(&texto[linha..]);
            return um(
                format!("Escrever `{p}`"),
                vec![troca(i, fim_da_instrucao(texto, ini), *p)],
            );
        }
    }
    if d.codigo == "E1025" {
        return prontos.first().map_or(Vec::new(), |p| por(p));
    }
    if d.codigo == "E2009" && prontos.first().is_some_and(|p| p.contains("tamanho()")) {
        let novo = if depois.starts_with('(') {
            "tamanho"
        } else {
            "tamanho()"
        };
        return por(novo);
    }

    // conversões
    if d.codigo == "E2003" {
        let mut v = Vec::new();
        for (marca, a, b) in [
            ("inteiro(valor)", "inteiro(", ")"),
            ("inteiro(arredondar(valor))", "inteiro(arredondar(", "))"),
            ("real(valor)", "real(", ")"),
            ("texto(valor)", "texto(", ")"),
        ] {
            if sug.contains(&format!("use {marca}")) {
                v.push((
                    format!("Converter com `{a}...{b}`"),
                    vec![troca(ini, ini, a), troca(fim, fim, b)],
                ));
            }
        }
        return v;
    }

    // declarações
    if sug.starts_with("para mudar o valor, tire o `var`") {
        let a = texto[linha..ini].trim_start();
        if a == "var " && depois.trim_start().starts_with('=') {
            return um("Tirar o `var`".into(), vec![troca(ini - 4, ini, "")]);
        }
    }
    if sug.starts_with("o método começa pelo nome")
        || sug.starts_with("fora das classes, tudo o que está no arquivo")
    {
        return um(format!("Tirar `{atual}`"), vec![troca(ini, fim + 1, "")]);
    }
    if sug.starts_with("escreva `novo ") {
        return um("Pôr o `novo`".into(), vec![troca(ini, ini, "novo ")]);
    }
    if sug.starts_with("o comentário começa com `//`") && atual.starts_with('#') {
        return um(
            "Trocar `#` por `//`".into(),
            vec![troca(ini, ini + 1, "//")],
        );
    }
    if d.codigo == "E1007" {
        // o nível mais parecido: o mesmo começo e a mesma última letra
        let comum = |p: &str| {
            p.chars()
                .zip(atual.chars())
                .take_while(|(a, b)| a == b)
                .count()
        };
        let melhor = sug
            .trim_start_matches("use ")
            .split([',', ' '])
            .filter(|p| p.len() > 2)
            .max_by_key(|p| comum(p) * 2 + usize::from(p.chars().last() == atual.chars().last()));
        return melhor.filter(|p| comum(p) >= 2).map_or(Vec::new(), por);
    }
    Vec::new()
}
