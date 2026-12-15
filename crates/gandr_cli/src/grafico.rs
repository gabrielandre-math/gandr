//! Gráfico SVG de `contar operações`: `gandr executar programa.gandr
//! --grafico contagem.svg`.
//!
//! A tabela que `contar operações` escreve é a fonte: o gráfico é lido da
//! saída do programa (o cabeçalho `contar operações (...)`, as linhas
//! `n operações` e a ordem de crescimento estimada), assim a CLI não precisa
//! de nada além do que o aluno já vê no terminal.

use std::cell::RefCell;
use std::rc::Rc;

use gandr_vm::Ambiente;

/// Uma tabela de `contar operações`.
#[derive(Debug, Clone, PartialEq)]
pub struct Contagem {
    /// O que foi contado: `comparações + atribuições + acessos` ou `passos`.
    pub medida: String,
    /// (n, operações)
    pub pontos: Vec<(i64, u64)>,
    /// `O(n), linear`, se houve estimativa.
    pub ordem: Option<String>,
}

/// Acha as tabelas de `contar operações` num texto de saída.
pub fn contagens_da_saida(saida: &str) -> Vec<Contagem> {
    let mut v = Vec::new();
    let mut linhas = saida.lines().peekable();
    while let Some(l) = linhas.next() {
        let Some(medida) = l
            .strip_prefix("contar operações (")
            .and_then(|r| r.strip_suffix(')'))
        else {
            continue;
        };
        // cabeçalho "n  operações"
        if !linhas
            .peek()
            .is_some_and(|h| h.split_whitespace().collect::<Vec<_>>() == ["n", "operações"])
        {
            continue;
        }
        linhas.next();
        let mut c = Contagem {
            medida: medida.to_string(),
            pontos: Vec::new(),
            ordem: None,
        };
        while let Some(l) = linhas.peek() {
            let mut p = l.split_whitespace();
            match (
                p.next().and_then(|x| x.parse::<i64>().ok()),
                p.next().and_then(|x| x.parse::<u64>().ok()),
            ) {
                (Some(n), Some(o)) => {
                    c.pontos.push((n, o));
                    linhas.next();
                }
                _ => break,
            }
        }
        if let Some(o) = linhas
            .peek()
            .and_then(|l| l.strip_prefix("ordem de crescimento estimada: "))
        {
            c.ordem = Some(o.to_string());
            linhas.next();
        }
        if !c.pontos.is_empty() {
            v.push(c);
        }
    }
    v
}

fn escapar(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Número com separador de milhares (ponto), como se lê em português.
fn milhares(n: u64) -> String {
    let s = n.to_string();
    let mut r = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            r.push('.');
        }
        r.push(c);
    }
    r
}

/// Um valor "redondo" para o topo do eixo (1, 2 ou 5 vezes uma potência de 10).
fn topo_redondo(maior: u64) -> u64 {
    if maior == 0 {
        return 1;
    }
    let mut base = 1u64;
    while base.saturating_mul(10) <= maior {
        base *= 10;
    }
    for m in [1, 2, 4, 5, 10] {
        if base.saturating_mul(m) >= maior {
            return base.saturating_mul(m);
        }
    }
    base.saturating_mul(10)
}

/// Gráfico de barras (uma barra por tamanho n), em SVG.
pub fn svg(c: &Contagem) -> String {
    const AZUL: &str = "#257de0";
    const TEXTO: &str = "#191919";
    const TEXTO2: &str = "#666666";
    const GRADE: &str = "#e6e6e6";
    let n = c.pontos.len().max(1);
    let (esq, dir, cima, baixo) = (84.0, 24.0, 76.0, 56.0);
    let largura_barra = 48.0;
    let vao = 28.0;
    let largura = esq + dir + n as f64 * (largura_barra + vao);
    let largura = largura.max(420.0);
    let altura_plot = 260.0;
    let altura = cima + altura_plot + baixo;
    let maior = c.pontos.iter().map(|p| p.1).max().unwrap_or(0);
    let topo = topo_redondo(maior);
    let y = |v: u64| cima + altura_plot - (v as f64 / topo as f64) * altura_plot;
    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{largura:.0}\" height=\"{altura:.0}\" viewBox=\"0 0 {largura:.0} {altura:.0}\" font-family=\"system-ui, sans-serif\" role=\"img\" aria-label=\"contar operações\">\n"
    );
    s.push_str(&format!(
        "<rect width=\"100%\" height=\"100%\" fill=\"#ffffff\"/>\n<text x=\"{esq}\" y=\"28\" font-size=\"16\" font-weight=\"600\" fill=\"{TEXTO}\">contar operações</text>\n<text x=\"{esq}\" y=\"48\" font-size=\"12\" fill=\"{TEXTO2}\">{}</text>\n",
        escapar(&c.medida)
    ));
    if let Some(o) = &c.ordem {
        s.push_str(&format!(
            "<text x=\"{esq}\" y=\"64\" font-size=\"12\" fill=\"{TEXTO}\">ordem de crescimento estimada: {}</text>\n",
            escapar(o)
        ));
    }
    // grade e eixo y: 0, 1/4, 1/2, 3/4 e o topo
    for k in 0..=4u64 {
        let v = topo / 4 * k;
        let v = if k == 4 { topo } else { v };
        let yy = y(v);
        s.push_str(&format!(
            "<line x1=\"{esq}\" y1=\"{yy:.1}\" x2=\"{:.1}\" y2=\"{yy:.1}\" stroke=\"{}\" stroke-width=\"1\"/>\n<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"11\" fill=\"{TEXTO2}\" text-anchor=\"end\">{}</text>\n",
            largura - dir,
            if k == 0 { TEXTO2 } else { GRADE },
            esq - 8.0,
            yy + 4.0,
            milhares(v)
        ));
    }
    for (i, (tam, ops)) in c.pontos.iter().enumerate() {
        let x = esq + vao / 2.0 + i as f64 * (largura_barra + vao);
        let yy = y(*ops);
        let h = (cima + altura_plot - yy).max(0.0);
        // barra com a ponta de cima arredondada (4px), presa no eixo
        let r = 4.0_f64.min(h / 2.0).min(largura_barra / 2.0);
        let base = cima + altura_plot;
        s.push_str(&format!(
            "<path d=\"M{x:.1},{base:.1} V{:.1} Q{x:.1},{yy:.1} {:.1},{yy:.1} H{:.1} Q{:.1},{yy:.1} {:.1},{:.1} V{base:.1} Z\" fill=\"{AZUL}\"><title>n = {tam}: {} operações</title></path>\n",
            yy + r,
            x + r,
            x + largura_barra - r,
            x + largura_barra,
            x + largura_barra,
            yy + r,
            milhares(*ops)
        ));
        let meio = x + largura_barra / 2.0;
        s.push_str(&format!(
            "<text x=\"{meio:.1}\" y=\"{:.1}\" font-size=\"11\" fill=\"{TEXTO}\" text-anchor=\"middle\">{}</text>\n<text x=\"{meio:.1}\" y=\"{:.1}\" font-size=\"12\" fill=\"{TEXTO2}\" text-anchor=\"middle\">{}</text>\n",
            yy - 6.0,
            milhares(*ops),
            base + 18.0,
            tam
        ));
    }
    s.push_str(&format!(
        "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"12\" fill=\"{TEXTO2}\" text-anchor=\"middle\">tamanho n</text>\n",
        esq + (largura - esq - dir) / 2.0,
        altura - 14.0
    ));
    s.push_str("</svg>\n");
    s
}

/// Ambiente que repassa tudo para outro e guarda uma cópia do que foi escrito.
pub struct Espelho {
    pub dentro: Box<dyn Ambiente>,
    pub copia: Rc<RefCell<String>>,
}

impl Ambiente for Espelho {
    fn escrever(&mut self, texto: &str) {
        self.copia.borrow_mut().push_str(texto);
        self.dentro.escrever(texto);
    }
    fn ler_linha(&mut self) -> Option<String> {
        self.dentro.ler_linha()
    }
    fn descarregar(&mut self) {
        self.dentro.descarregar()
    }
    fn interativo(&self) -> bool {
        self.dentro.interativo()
    }
}

/// Nome do arquivo da k-ésima contagem: `g.svg`, `g-2.svg`, `g-3.svg`...
pub fn nome_do_arquivo(base: &str, k: usize) -> String {
    if k == 0 {
        return base.to_string();
    }
    match base.rsplit_once('.') {
        Some((a, ext)) if !a.is_empty() => format!("{a}-{}.{ext}", k + 1),
        _ => format!("{base}-{}", k + 1),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const SAIDA: &str = "antes\ncontar operações (comparações + atribuições + acessos)\n      n  operações\n     10         21  █\n    100        201  ████\n   1000       2001  ████████████████████████████████████████\nordem de crescimento estimada: O(n), linear\ndepois\n";

    #[test]
    fn le_a_tabela_da_saida() {
        let c = contagens_da_saida(SAIDA);
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].medida, "comparações + atribuições + acessos");
        assert_eq!(c[0].pontos, vec![(10, 21), (100, 201), (1000, 2001)]);
        assert_eq!(c[0].ordem.as_deref(), Some("O(n), linear"));
        assert!(contagens_da_saida("contar operações (x)\nnada\n").is_empty());
    }

    #[test]
    fn desenha_barras_com_rotulos() {
        let c = &contagens_da_saida(SAIDA)[0];
        let s = svg(c);
        assert!(s.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""));
        assert_eq!(s.matches("<path ").count(), 3);
        assert!(s.contains(">2.001<") && s.contains(">1000<"));
        assert!(s.contains("O(n), linear"));
        assert!(s.contains("<title>n = 100: 201 operações</title>"));
        assert_eq!(topo_redondo(2001), 4000);
        assert_eq!(topo_redondo(30_003), 40_000);
        assert_eq!(topo_redondo(100), 100);
        assert_eq!(nome_do_arquivo("g.svg", 1), "g-2.svg");
        assert_eq!(nome_do_arquivo("g", 2), "g-3");
    }
}
