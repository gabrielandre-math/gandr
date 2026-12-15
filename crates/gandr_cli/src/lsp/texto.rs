//! Posições do protocolo (linha e coluna em unidades UTF-16, contando de 0)
//! e endereços `file://`.

use std::path::{Path, PathBuf};

use crate::json::Json;

/// Mapa de linhas de um texto, para converter bytes em posições do protocolo.
#[derive(Debug, Clone)]
pub struct Linhas {
    inicios: Vec<usize>,
    tamanho: usize,
}

impl Linhas {
    pub fn new(texto: &str) -> Linhas {
        let mut inicios = vec![0];
        for (i, b) in texto.bytes().enumerate() {
            if b == b'\n' {
                inicios.push(i + 1);
            }
        }
        Linhas {
            inicios,
            tamanho: texto.len(),
        }
    }

    pub fn total(&self) -> usize {
        self.inicios.len()
    }

    /// Linha (de 0) do byte.
    pub fn linha_de(&self, byte: usize) -> usize {
        match self.inicios.binary_search(&byte.min(self.tamanho)) {
            Ok(i) => i,
            Err(i) => i - 1,
        }
    }

    pub fn inicio_da_linha(&self, linha: usize) -> usize {
        self.inicios.get(linha).copied().unwrap_or(self.tamanho)
    }

    /// Fim da linha (antes da quebra).
    pub fn fim_da_linha(&self, texto: &str, linha: usize) -> usize {
        let fim = self
            .inicios
            .get(linha + 1)
            .map(|i| i - 1)
            .unwrap_or(self.tamanho);
        let ini = self.inicio_da_linha(linha);
        if fim > ini && texto.as_bytes().get(fim - 1) == Some(&b'\r') {
            fim - 1
        } else {
            fim.max(ini)
        }
    }

    /// Byte -> (linha, coluna UTF-16).
    pub fn posicao(&self, texto: &str, byte: usize) -> (usize, usize) {
        let mut byte = byte.min(texto.len());
        while byte > 0 && !texto.is_char_boundary(byte) {
            byte -= 1;
        }
        let linha = self.linha_de(byte);
        let ini = self.inicio_da_linha(linha).min(byte);
        let coluna = texto[ini..byte].chars().map(char::len_utf16).sum();
        (linha, coluna)
    }

    /// (linha, coluna UTF-16) -> byte. Posições além do fim são limitadas.
    pub fn byte(&self, texto: &str, linha: usize, coluna: usize) -> usize {
        if linha >= self.inicios.len() {
            return texto.len();
        }
        let ini = self.inicio_da_linha(linha);
        let fim = self.fim_da_linha(texto, linha);
        let mut u = 0;
        for (i, c) in texto[ini..fim].char_indices() {
            if u >= coluna {
                return ini + i;
            }
            u += c.len_utf16();
        }
        fim
    }

    /// `{"line", "character"}` de um byte.
    pub fn json_posicao(&self, texto: &str, byte: usize) -> Json {
        let (l, c) = self.posicao(texto, byte);
        Json::objeto().com("line", l).com("character", c)
    }

    /// `{"start", "end"}` de um intervalo de bytes.
    pub fn json_intervalo(&self, texto: &str, ini: usize, fim: usize) -> Json {
        Json::objeto()
            .com("start", self.json_posicao(texto, ini))
            .com("end", self.json_posicao(texto, fim.max(ini)))
    }
}

/// Byte de uma posição `{"line", "character"}` do protocolo.
pub fn byte_de(texto: &str, linhas: &Linhas, pos: Option<&Json>) -> usize {
    let Some(p) = pos else { return 0 };
    let l = p.obter("line").and_then(Json::inteiro).unwrap_or(0).max(0) as usize;
    let c = p
        .obter("character")
        .and_then(Json::inteiro)
        .unwrap_or(0)
        .max(0) as usize;
    linhas.byte(texto, l, c)
}

fn hex(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    }
}

/// Desfaz os `%XX` de um endereço.
pub fn decodificar(s: &str) -> String {
    let b = s.as_bytes();
    let mut v = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let (Some(a), Some(c)) = (hex(b[i + 1]), hex(b[i + 2])) {
                v.push(a * 16 + c);
                i += 3;
                continue;
            }
        }
        v.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&v).into_owned()
}

/// Caminho de um endereço `file://` (outros esquemas devolvem `None`).
pub fn caminho_da_uri(uri: &str) -> Option<PathBuf> {
    let resto = uri.strip_prefix("file://")?;
    // file:///home/x ou file://servidor/x
    let resto = match resto.find('/') {
        Some(0) => resto,
        Some(i) => &resto[i..],
        None => return None,
    };
    let mut caminho = decodificar(resto);
    // file:///C:/x no Windows
    let b = caminho.as_bytes();
    if b.len() >= 3 && b[0] == b'/' && b[2] == b':' && b[1].is_ascii_alphabetic() {
        caminho.remove(0);
    }
    Some(PathBuf::from(caminho))
}

/// Endereço `file://` de um caminho (com `%XX` só onde é preciso).
pub fn uri_do_caminho(p: &Path) -> String {
    let texto = p.to_string_lossy().replace('\\', "/");
    let mut s = String::from("file://");
    if !texto.starts_with('/') {
        s.push('/');
    }
    for b in texto.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'/' | b':' => {
                s.push(b as char)
            }
            _ => s.push_str(&format!("%{b:02X}")),
        }
    }
    s
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn colunas_em_utf16() {
        let t = "var ação = \"😀\"\nescreva(ação)\n";
        let l = Linhas::new(t);
        let b = t.find('=').unwrap();
        assert_eq!(l.posicao(t, b), (0, 9));
        assert_eq!(l.byte(t, 0, 9), b);
        let fim = t.find("\"\n").unwrap();
        // o emoji conta como duas unidades UTF-16
        assert_eq!(l.posicao(t, fim), (0, 14));
        assert_eq!(l.byte(t, 0, 14), fim);
        assert_eq!(l.posicao(t, t.find("escreva").unwrap()), (1, 0));
        assert_eq!(l.byte(t, 9, 0), t.len());
    }

    #[test]
    fn enderecos() {
        let p = caminho_da_uri("file:///home/ana/meu%20c%C3%B3digo/a.gandr").unwrap();
        assert_eq!(p, PathBuf::from("/home/ana/meu código/a.gandr"));
        assert_eq!(
            uri_do_caminho(&p),
            "file:///home/ana/meu%20c%C3%B3digo/a.gandr"
        );
        assert_eq!(
            caminho_da_uri("file:///c%3A/x/a.gandr").unwrap(),
            PathBuf::from("c:/x/a.gandr")
        );
        assert!(caminho_da_uri("untitled:Sem título-1").is_none());
    }
}
