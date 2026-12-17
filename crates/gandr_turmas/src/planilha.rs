//! Planilha do Excel (`.xlsx`) escrita à mão: um ZIP sem compressão com o
//! mínimo do formato Office Open XML (SpreadsheetML). Cada aba é uma tabela;
//! a primeira linha sai em negrito e fica presa no topo ao rolar.
//!
//! Os textos vão direto na célula (`inlineStr`), sem a tabela de textos
//! compartilhados, e os números vão como números, para o Excel e o
//! LibreOffice somarem e ordenarem.

use gandr_pacotes::arquivo::crc32;

/// O conteúdo de uma célula.
#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Texto(String),
    Numero(f64),
    Vazio,
}

impl From<&str> for Valor {
    fn from(t: &str) -> Valor {
        Valor::Texto(t.to_string())
    }
}

impl From<String> for Valor {
    fn from(t: String) -> Valor {
        Valor::Texto(t)
    }
}

impl From<f64> for Valor {
    fn from(n: f64) -> Valor {
        Valor::Numero(n)
    }
}

impl From<Option<f64>> for Valor {
    fn from(n: Option<f64>) -> Valor {
        n.map(Valor::Numero).unwrap_or(Valor::Vazio)
    }
}

/// Uma aba: o nome (até 31 caracteres, sem `[]:*?/\`) e as linhas.
pub struct Aba {
    pub nome: String,
    pub linhas: Vec<Vec<Valor>>,
    /// A largura de cada coluna, em caracteres (as que faltarem ficam em 12).
    pub larguras: Vec<f64>,
}

fn xml(t: &str) -> String {
    let mut s = String::with_capacity(t.len());
    for c in t.chars() {
        match c {
            '&' => s.push_str("&amp;"),
            '<' => s.push_str("&lt;"),
            '>' => s.push_str("&gt;"),
            '"' => s.push_str("&quot;"),
            // caracteres de controle não são aceitos no XML 1.0
            c if (c as u32) < 0x20 && !matches!(c, '\t' | '\n' | '\r') => {}
            c => s.push(c),
        }
    }
    s
}

/// A coluna no estilo do Excel: 0 é A, 25 é Z, 26 é AA.
fn coluna(mut i: usize) -> String {
    let mut s = Vec::new();
    loop {
        s.push(b'A' + (i % 26) as u8);
        if i < 26 {
            break;
        }
        i = i / 26 - 1;
    }
    s.reverse();
    String::from_utf8(s).unwrap_or_default()
}

fn nome_da_aba(t: &str) -> String {
    let limpo: String = t
        .chars()
        .filter(|c| !matches!(c, '[' | ']' | ':' | '*' | '?' | '/' | '\\'))
        .take(31)
        .collect();
    if limpo.trim().is_empty() {
        "Planilha".into()
    } else {
        limpo
    }
}

fn folha(aba: &Aba) -> String {
    let mut s = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetViews><sheetView workbookViewId="0"><pane ySplit="1" topLeftCell="A2" activePane="bottomLeft" state="frozen"/></sheetView></sheetViews>"#,
    );
    let colunas = aba.linhas.iter().map(Vec::len).max().unwrap_or(0);
    if colunas > 0 {
        s.push_str("<cols>");
        for i in 0..colunas {
            let w = aba.larguras.get(i).copied().unwrap_or(12.0);
            s.push_str(&format!(
                r#"<col min="{n}" max="{n}" width="{w}" customWidth="1"/>"#,
                n = i + 1
            ));
        }
        s.push_str("</cols>");
    }
    s.push_str("<sheetData>");
    for (l, linha) in aba.linhas.iter().enumerate() {
        s.push_str(&format!(r#"<row r="{}">"#, l + 1));
        let estilo = if l == 0 { r#" s="1""# } else { "" };
        for (c, v) in linha.iter().enumerate() {
            let r = format!("{}{}", coluna(c), l + 1);
            match v {
                Valor::Texto(t) => s.push_str(&format!(
                    r#"<c r="{r}"{estilo} t="inlineStr"><is><t xml:space="preserve">{}</t></is></c>"#,
                    xml(t)
                )),
                Valor::Numero(n) if n.is_finite() => {
                    s.push_str(&format!(r#"<c r="{r}"{estilo}><v>{n}</v></c>"#))
                }
                _ => {}
            }
        }
        s.push_str("</row>");
    }
    s.push_str("</sheetData></worksheet>");
    s
}

/// A planilha inteira, pronta para gravar como `.xlsx`.
pub fn xlsx(abas: &[Aba]) -> Vec<u8> {
    let mut arquivos: Vec<(String, Vec<u8>)> = Vec::new();
    let mut tipos = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/>"#,
    );
    let mut livro = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets>"#,
    );
    let mut ligacoes = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">"#,
    );
    let mut usados: Vec<String> = Vec::new();
    for (i, aba) in abas.iter().enumerate() {
        let n = i + 1;
        let mut nome = nome_da_aba(&aba.nome);
        if usados.contains(&nome) {
            nome = format!("{} {n}", nome.chars().take(27).collect::<String>());
        }
        usados.push(nome.clone());
        tipos.push_str(&format!(
            r#"<Override PartName="/xl/worksheets/sheet{n}.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>"#
        ));
        livro.push_str(&format!(
            r#"<sheet name="{}" sheetId="{n}" r:id="rId{n}"/>"#,
            xml(&nome)
        ));
        ligacoes.push_str(&format!(
            r#"<Relationship Id="rId{n}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet{n}.xml"/>"#
        ));
        arquivos.push((
            format!("xl/worksheets/sheet{n}.xml"),
            folha(aba).into_bytes(),
        ));
    }
    let estilos = abas.len() + 1;
    tipos.push_str("</Types>");
    livro.push_str("</sheets></workbook>");
    ligacoes.push_str(&format!(
        r#"<Relationship Id="rId{estilos}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/></Relationships>"#
    ));
    let raiz = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#;
    let estilo = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><fonts count="2"><font><sz val="11"/><name val="Calibri"/></font><font><b/><sz val="11"/><name val="Calibri"/></font></fonts><fills count="2"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill></fills><borders count="1"><border><left/><right/><top/><bottom/><diagonal/></border></borders><cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs><cellXfs count="2"><xf numFmtId="0" fontId="0" fillId="0" borderId="0" xfId="0"/><xf numFmtId="0" fontId="1" fillId="0" borderId="0" xfId="0" applyFont="1"/></cellXfs></styleSheet>"#;
    let mut todos = vec![
        ("[Content_Types].xml".to_string(), tipos.into_bytes()),
        ("_rels/.rels".to_string(), raiz.as_bytes().to_vec()),
        ("xl/workbook.xml".to_string(), livro.into_bytes()),
        (
            "xl/_rels/workbook.xml.rels".to_string(),
            ligacoes.into_bytes(),
        ),
        ("xl/styles.xml".to_string(), estilo.as_bytes().to_vec()),
    ];
    todos.extend(arquivos);
    zip(&todos)
}

/// Um ZIP sem compressão (método 0), com a data fixa em 1/1/1980.
pub fn zip(arquivos: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut saida = Vec::new();
    let mut central = Vec::new();
    for (nome, dados) in arquivos {
        let crc = crc32(dados);
        let tamanho = dados.len() as u32;
        let inicio = saida.len() as u32;
        let nome = nome.as_bytes();
        // cabeçalho local
        saida.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        saida.extend_from_slice(&20u16.to_le_bytes()); // versão para extrair
        saida.extend_from_slice(&0x0800u16.to_le_bytes()); // nomes em UTF-8
        saida.extend_from_slice(&0u16.to_le_bytes()); // sem compressão
        saida.extend_from_slice(&0u16.to_le_bytes()); // hora
        saida.extend_from_slice(&0x0021u16.to_le_bytes()); // 1/1/1980
        saida.extend_from_slice(&crc.to_le_bytes());
        saida.extend_from_slice(&tamanho.to_le_bytes());
        saida.extend_from_slice(&tamanho.to_le_bytes());
        saida.extend_from_slice(&(nome.len() as u16).to_le_bytes());
        saida.extend_from_slice(&0u16.to_le_bytes());
        saida.extend_from_slice(nome);
        saida.extend_from_slice(dados);
        // entrada no diretório central
        central.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes()); // feito por
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&0x0800u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0x0021u16.to_le_bytes());
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&tamanho.to_le_bytes());
        central.extend_from_slice(&tamanho.to_le_bytes());
        central.extend_from_slice(&(nome.len() as u16).to_le_bytes());
        central.extend_from_slice(&[0; 2]); // extra
        central.extend_from_slice(&[0; 2]); // comentário
        central.extend_from_slice(&[0; 2]); // disco
        central.extend_from_slice(&[0; 2]); // atributos internos
        central.extend_from_slice(&[0; 4]); // atributos externos
        central.extend_from_slice(&inicio.to_le_bytes());
        central.extend_from_slice(nome);
    }
    let onde = saida.len() as u32;
    let tamanho_central = central.len() as u32;
    saida.extend_from_slice(&central);
    saida.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    saida.extend_from_slice(&[0; 4]); // disco e disco do diretório
    saida.extend_from_slice(&(arquivos.len() as u16).to_le_bytes());
    saida.extend_from_slice(&(arquivos.len() as u16).to_le_bytes());
    saida.extend_from_slice(&tamanho_central.to_le_bytes());
    saida.extend_from_slice(&onde.to_le_bytes());
    saida.extend_from_slice(&0u16.to_le_bytes());
    saida
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Lê os arquivos de um ZIP sem compressão pelo diretório central.
    fn ler(z: &[u8]) -> Vec<(String, Vec<u8>)> {
        let u16_em = |i: usize| u16::from_le_bytes([z[i], z[i + 1]]) as usize;
        let u32_em = |i: usize| u32::from_le_bytes(z[i..i + 4].try_into().unwrap()) as usize;
        let fim = z.len() - 22;
        assert_eq!(u32_em(fim), 0x0605_4b50);
        let total = u16_em(fim + 10);
        let mut p = u32_em(fim + 16);
        let mut v = Vec::new();
        for _ in 0..total {
            assert_eq!(u32_em(p), 0x0201_4b50);
            let crc = u32_em(p + 16) as u32;
            let tamanho = u32_em(p + 20);
            let n = u16_em(p + 28);
            let local = u32_em(p + 42);
            let nome = String::from_utf8(z[p + 46..p + 46 + n].to_vec()).unwrap();
            assert_eq!(u32_em(local), 0x0403_4b50);
            let dados_em = local + 30 + u16_em(local + 26) + u16_em(local + 28);
            let dados = z[dados_em..dados_em + tamanho].to_vec();
            assert_eq!(crc32(&dados), crc, "{nome}");
            v.push((nome, dados));
            p += 46 + n;
        }
        v
    }

    #[test]
    fn colunas_do_excel() {
        assert_eq!(coluna(0), "A");
        assert_eq!(coluna(25), "Z");
        assert_eq!(coluna(26), "AA");
        assert_eq!(coluna(27), "AB");
        assert_eq!(coluna(701), "ZZ");
        assert_eq!(coluna(702), "AAA");
    }

    #[test]
    fn planilha_com_texto_e_numero() {
        let aba = Aba {
            nome: "Notas: 2027/1".into(),
            linhas: vec![
                vec!["Aluno".into(), "Nota".into()],
                vec!["Ana <&> Bia".into(), 7.5.into()],
                vec!["Caio".into(), Valor::Vazio],
            ],
            larguras: vec![30.0],
        };
        let z = xlsx(&[aba]);
        let arquivos = ler(&z);
        let nomes: Vec<&str> = arquivos.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(nomes[0], "[Content_Types].xml");
        assert!(nomes.contains(&"xl/worksheets/sheet1.xml"));
        let livro = String::from_utf8(
            arquivos
                .iter()
                .find(|(n, _)| n == "xl/workbook.xml")
                .unwrap()
                .1
                .clone(),
        )
        .unwrap();
        assert!(livro.contains(r#"name="Notas 20271""#), "{livro}");
        let folha = String::from_utf8(
            arquivos
                .iter()
                .find(|(n, _)| n == "xl/worksheets/sheet1.xml")
                .unwrap()
                .1
                .clone(),
        )
        .unwrap();
        assert!(folha.contains("Ana &lt;&amp;&gt; Bia"));
        assert!(folha.contains(r#"<c r="B2"><v>7.5</v></c>"#));
        assert!(folha.contains(r#"<c r="A1" s="1" t="inlineStr">"#));
        assert!(!folha.contains(r#"r="B3""#));
    }
}
