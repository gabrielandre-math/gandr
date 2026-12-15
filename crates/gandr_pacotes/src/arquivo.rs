//! O arquivo de um pacote: um `.tar.gz` escrito à mão.
//!
//! - O tar segue o formato ustar, com os arquivos em ordem, sem pastas,
//!   modo 0644, dono 0 e data 0: o mesmo conteúdo dá sempre os mesmos bytes.
//! - O gzip grava blocos deflate sem compressão (válidos para qualquer
//!   descompactador) e lê qualquer deflate (blocos guardados, Huffman fixo e
//!   dinâmico), para aceitar arquivos feitos por outras ferramentas.
//! - A soma de um pacote é o SHA-256 do tar canônico do conteúdo
//!   ([`soma_do_conteudo`]): não depende da compressão, então o pacote do
//!   registro, a pasta e o commit do Git com os mesmos arquivos têm a mesma soma.

use std::path::Path;

/// Arquivos de um pacote: caminho relativo (com `/`) e conteúdo.
pub type Arquivos = Vec<(String, Vec<u8>)>;

/// O arquivo entra no pacote? Ficam de fora arquivos e pastas ocultos
/// (`.git`, `.gandr`), a pasta `alvo/` (onde `empacotar` grava), a trava e
/// as correções do corretor.
pub fn entra_no_pacote(rel: &str) -> bool {
    let partes: Vec<&str> = rel.split('/').collect();
    if partes.iter().any(|p| p.starts_with('.') || p.is_empty()) {
        return false;
    }
    match partes[0] {
        "alvo" | "correcao" => false,
        "pacote.trava" => partes.len() > 1,
        _ => true,
    }
}

/// Lê os arquivos de uma pasta (os que [`entra_no_pacote`]), em ordem.
pub fn ler_pasta(pasta: &Path) -> Result<Arquivos, String> {
    let mut v = Vec::new();
    juntar(pasta, "", &mut v)?;
    v.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(v)
}

fn juntar(pasta: &Path, prefixo: &str, v: &mut Arquivos) -> Result<(), String> {
    let entradas = std::fs::read_dir(pasta)
        .map_err(|e| format!("não consegui ler a pasta {}: {e}", pasta.display()))?;
    for e in entradas.flatten() {
        let nome = e.file_name().to_string_lossy().to_string();
        let rel = format!("{prefixo}{nome}");
        let p = e.path();
        if p.is_dir() {
            if entra_no_pacote(&format!("{rel}/x")) {
                juntar(&p, &format!("{rel}/"), v)?;
            }
        } else if entra_no_pacote(&rel) {
            let bytes =
                std::fs::read(&p).map_err(|e| format!("não consegui ler {}: {e}", p.display()))?;
            v.push((rel, bytes));
        }
    }
    Ok(())
}

/// Grava os arquivos dentro de `pasta` (criando as subpastas).
pub fn gravar_em(pasta: &Path, arquivos: &Arquivos) -> Result<(), String> {
    for (rel, bytes) in arquivos {
        if !caminho_seguro(rel) {
            return Err(format!("o pacote tem um caminho perigoso: {rel}"));
        }
        let destino = pasta.join(rel);
        if let Some(pai) = destino.parent() {
            std::fs::create_dir_all(pai)
                .map_err(|e| format!("não consegui criar {}: {e}", pai.display()))?;
        }
        std::fs::write(&destino, bytes)
            .map_err(|e| format!("não consegui gravar {}: {e}", destino.display()))?;
    }
    Ok(())
}

/// Um caminho relativo que não sai da pasta (`../`, `/` no começo, `C:`).
pub fn caminho_seguro(rel: &str) -> bool {
    !rel.is_empty()
        && !rel.starts_with('/')
        && !rel.starts_with('\\')
        && !rel.contains(':')
        && rel
            .split(['/', '\\'])
            .all(|p| !p.is_empty() && p != ".." && p != ".")
}

/// Só os arquivos que entram no pacote, em ordem.
pub fn filtrar(arquivos: Arquivos) -> Arquivos {
    let mut v: Arquivos = arquivos
        .into_iter()
        .filter(|(r, _)| entra_no_pacote(r))
        .collect();
    v.sort_by(|a, b| a.0.cmp(&b.0));
    v
}

/// SHA-256 do tar canônico dos arquivos (a soma gravada na trava e no índice).
pub fn soma_do_conteudo(arquivos: &Arquivos) -> String {
    crate::soma::sha256(&tar(&filtrar(arquivos.clone())))
}

// ----- tar ------------------------------------------------------------------------------

fn octal(campo: &mut [u8], n: u64) {
    let largura = campo.len() - 1;
    let t = format!("{n:0largura$o}");
    campo[..largura].copy_from_slice(t.as_bytes());
    campo[largura] = 0;
}

/// Tar ustar dos arquivos, na ordem dada.
pub fn tar(arquivos: &Arquivos) -> Vec<u8> {
    let mut saida = Vec::new();
    for (nome, bytes) in arquivos {
        let mut h = [0u8; 512];
        let (prefixo, curto) = if nome.len() <= 100 {
            ("", nome.as_str())
        } else {
            // divide no último `/` que deixa o nome com até 100 bytes
            let corte = nome
                .char_indices()
                .filter(|(i, c)| *c == '/' && nome.len() - i - 1 <= 100 && *i <= 155)
                .map(|(i, _)| i)
                .next()
                .unwrap_or(0);
            (&nome[..corte], &nome[corte + 1..])
        };
        let n = curto.len().min(100);
        h[..n].copy_from_slice(&curto.as_bytes()[..n]);
        octal(&mut h[100..108], 0o644);
        octal(&mut h[108..116], 0);
        octal(&mut h[116..124], 0);
        octal(&mut h[124..136], bytes.len() as u64);
        octal(&mut h[136..148], 0);
        h[156] = b'0';
        h[257..263].copy_from_slice(b"ustar\0");
        h[263..265].copy_from_slice(b"00");
        let p = prefixo.len().min(155);
        h[345..345 + p].copy_from_slice(&prefixo.as_bytes()[..p]);
        h[148..156].copy_from_slice(b"        ");
        let soma: u32 = h.iter().map(|&b| b as u32).sum();
        let t = format!("{soma:06o}\0 ");
        h[148..156].copy_from_slice(t.as_bytes());
        saida.extend_from_slice(&h);
        saida.extend_from_slice(bytes);
        let resto = bytes.len() % 512;
        if resto != 0 {
            saida.extend(std::iter::repeat_n(0u8, 512 - resto));
        }
    }
    saida.extend(std::iter::repeat_n(0u8, 1024));
    saida
}

fn ler_octal(campo: &[u8]) -> Option<u64> {
    let t: String = campo
        .iter()
        .take_while(|&&b| b != 0)
        .map(|&b| b as char)
        .collect();
    let t = t.trim();
    if t.is_empty() {
        return Some(0);
    }
    u64::from_str_radix(t, 8).ok()
}

fn texto_c(campo: &[u8]) -> String {
    let fim = campo.iter().position(|&b| b == 0).unwrap_or(campo.len());
    String::from_utf8_lossy(&campo[..fim]).to_string()
}

/// Lê um tar (ustar, pax ou o do `git archive`): só os arquivos comuns.
pub fn ler_tar(dados: &[u8]) -> Result<Arquivos, String> {
    let ruim = || "arquivo tar corrompido".to_string();
    let mut v = Vec::new();
    let mut pos = 0;
    let mut nome_pax: Option<String> = None;
    while pos + 512 <= dados.len() {
        let h = &dados[pos..pos + 512];
        if h.iter().all(|&b| b == 0) {
            break;
        }
        let tamanho = ler_octal(&h[124..136]).ok_or_else(ruim)? as usize;
        let tipo = h[156];
        let inicio = pos + 512;
        let fim = inicio.checked_add(tamanho).ok_or_else(ruim)?;
        if fim > dados.len() {
            return Err(ruim());
        }
        let corpo = &dados[inicio..fim];
        let mut nome = texto_c(&h[0..100]);
        if &h[257..262] == b"ustar" {
            let prefixo = texto_c(&h[345..500]);
            if !prefixo.is_empty() {
                nome = format!("{prefixo}/{nome}");
            }
        }
        match tipo {
            b'x' => {
                // cabeçalho pax: linhas "tamanho chave=valor\n"
                let t = String::from_utf8_lossy(corpo);
                for linha in t.lines() {
                    if let Some((_, kv)) = linha.split_once(' ') {
                        if let Some(p) = kv.strip_prefix("path=") {
                            nome_pax = Some(p.to_string());
                        }
                    }
                }
            }
            b'0' | 0 | b'7' => {
                let nome = nome_pax.take().unwrap_or(nome);
                let nome = nome.trim_start_matches("./").to_string();
                v.push((nome, corpo.to_vec()));
            }
            _ => nome_pax = None,
        }
        pos = inicio + tamanho.div_ceil(512) * 512;
    }
    Ok(v)
}

// ----- CRC-32 e gzip --------------------------------------------------------------------

fn tabela_crc() -> [u32; 256] {
    let mut t = [0u32; 256];
    for (i, x) in t.iter_mut().enumerate() {
        let mut c = i as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 {
                0xEDB8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
        }
        *x = c;
    }
    t
}

/// CRC-32 (o do gzip e do zip).
pub fn crc32(dados: &[u8]) -> u32 {
    let t = tabela_crc();
    let mut c = 0xFFFF_FFFFu32;
    for &b in dados {
        c = t[((c ^ b as u32) & 0xFF) as usize] ^ (c >> 8);
    }
    c ^ 0xFFFF_FFFF
}

/// Comprime em gzip com blocos deflate guardados (sem compressão).
pub fn gzip(dados: &[u8]) -> Vec<u8> {
    let mut s = vec![0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 0xff];
    let mut blocos = dados.chunks(65_535).peekable();
    if blocos.peek().is_none() {
        s.extend_from_slice(&[1, 0, 0, 0xff, 0xff]);
    }
    while let Some(b) = blocos.next() {
        let ultimo = blocos.peek().is_none();
        s.push(u8::from(ultimo));
        let n = b.len() as u16;
        s.extend_from_slice(&n.to_le_bytes());
        s.extend_from_slice(&(!n).to_le_bytes());
        s.extend_from_slice(b);
    }
    s.extend_from_slice(&crc32(dados).to_le_bytes());
    s.extend_from_slice(&(dados.len() as u32).to_le_bytes());
    s
}

/// Descomprime um gzip (um membro).
pub fn gunzip(dados: &[u8]) -> Result<Vec<u8>, String> {
    let ruim = |m: &str| format!("arquivo gzip inválido: {m}");
    if dados.len() < 18 || dados[0] != 0x1f || dados[1] != 0x8b {
        return Err(ruim("não começa com a assinatura do gzip"));
    }
    if dados[2] != 8 {
        return Err(ruim("compressão desconhecida"));
    }
    let flags = dados[3];
    let mut pos = 10;
    if flags & 4 != 0 {
        let n = u16::from_le_bytes([dados[pos], dados[pos + 1]]) as usize;
        pos += 2 + n;
    }
    for bit in [8u8, 16] {
        if flags & bit != 0 {
            while pos < dados.len() && dados[pos] != 0 {
                pos += 1;
            }
            pos += 1;
        }
    }
    if flags & 2 != 0 {
        pos += 2;
    }
    if pos >= dados.len() {
        return Err(ruim("cabeçalho cortado"));
    }
    let (saida, lidos) = inflar(&dados[pos..]).map_err(|m| ruim(&m))?;
    let fim = pos + lidos;
    if fim + 8 > dados.len() {
        return Err(ruim("final cortado"));
    }
    let crc = u32::from_le_bytes(dados[fim..fim + 4].try_into().unwrap());
    if crc != crc32(&saida) {
        return Err(ruim("o CRC não confere"));
    }
    Ok(saida)
}

// ----- deflate (só a leitura) -----------------------------------------------------------

struct Bits<'a> {
    dados: &'a [u8],
    pos: usize,
    acum: u32,
    n: u32,
}

impl Bits<'_> {
    fn bit(&mut self, quantos: u32) -> Result<u32, String> {
        while self.n < quantos {
            let b = *self.dados.get(self.pos).ok_or("dados acabaram no meio")?;
            self.pos += 1;
            self.acum |= (b as u32) << self.n;
            self.n += 8;
        }
        let v = self.acum & ((1u64 << quantos) - 1) as u32;
        self.acum >>= quantos;
        self.n -= quantos;
        Ok(v)
    }

    fn alinhar(&mut self) {
        self.acum = 0;
        self.n = 0;
    }
}

/// Código de Huffman canônico: quantos códigos de cada tamanho e os
/// símbolos em ordem.
struct Huffman {
    contagem: [u16; 16],
    simbolos: Vec<u16>,
}

impl Huffman {
    fn novo(tamanhos: &[u8]) -> Huffman {
        let mut contagem = [0u16; 16];
        for &t in tamanhos {
            contagem[t as usize] += 1;
        }
        contagem[0] = 0;
        let mut desloc = [0u16; 16];
        for i in 1..16 {
            desloc[i] = desloc[i - 1] + contagem[i - 1];
        }
        let mut simbolos = vec![0u16; tamanhos.len()];
        for (s, &t) in tamanhos.iter().enumerate() {
            if t != 0 {
                simbolos[desloc[t as usize] as usize] = s as u16;
                desloc[t as usize] += 1;
            }
        }
        Huffman { contagem, simbolos }
    }

    fn decodificar(&self, b: &mut Bits) -> Result<u16, String> {
        let mut codigo: i32 = 0;
        let mut primeiro: i32 = 0;
        let mut indice: i32 = 0;
        for tamanho in 1..16 {
            codigo |= b.bit(1)? as i32;
            let c = self.contagem[tamanho] as i32;
            if codigo - c < primeiro {
                return self
                    .simbolos
                    .get((indice + codigo - primeiro) as usize)
                    .copied()
                    .ok_or_else(|| "código de Huffman inválido".to_string());
            }
            indice += c;
            primeiro += c;
            primeiro <<= 1;
            codigo <<= 1;
        }
        Err("código de Huffman inválido".into())
    }
}

const BASE_TAM: [u16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];
const EXTRA_TAM: [u8; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
const BASE_DIST: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const EXTRA_DIST: [u8; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13,
];

/// Descomprime um fluxo deflate. Devolve os dados e quantos bytes leu.
pub fn inflar(dados: &[u8]) -> Result<(Vec<u8>, usize), String> {
    let mut b = Bits {
        dados,
        pos: 0,
        acum: 0,
        n: 0,
    };
    let mut saida: Vec<u8> = Vec::new();
    loop {
        let ultimo = b.bit(1)?;
        match b.bit(2)? {
            0 => {
                b.alinhar();
                if b.pos + 4 > dados.len() {
                    return Err("bloco guardado cortado".into());
                }
                let n = u16::from_le_bytes([dados[b.pos], dados[b.pos + 1]]) as usize;
                let nn = u16::from_le_bytes([dados[b.pos + 2], dados[b.pos + 3]]);
                if n as u16 != !nn {
                    return Err("tamanho do bloco guardado não confere".into());
                }
                b.pos += 4;
                let fim = b.pos + n;
                if fim > dados.len() {
                    return Err("bloco guardado cortado".into());
                }
                saida.extend_from_slice(&dados[b.pos..fim]);
                b.pos = fim;
            }
            1 => {
                let mut t = [0u8; 288];
                t[..144].fill(8);
                t[144..256].fill(9);
                t[256..280].fill(7);
                t[280..].fill(8);
                let lit = Huffman::novo(&t);
                let dist = Huffman::novo(&[5u8; 30]);
                bloco(&mut b, &mut saida, &lit, &dist)?;
            }
            2 => {
                let hlit = b.bit(5)? as usize + 257;
                let hdist = b.bit(5)? as usize + 1;
                let hclen = b.bit(4)? as usize + 4;
                const ORDEM: [usize; 19] = [
                    16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
                ];
                let mut tc = [0u8; 19];
                for &i in ORDEM.iter().take(hclen) {
                    tc[i] = b.bit(3)? as u8;
                }
                let hc = Huffman::novo(&tc);
                let mut tamanhos = vec![0u8; hlit + hdist];
                let mut i = 0;
                while i < hlit + hdist {
                    let s = hc.decodificar(&mut b)?;
                    let (valor, rep) = match s {
                        0..=15 => (s as u8, 1),
                        16 => {
                            if i == 0 {
                                return Err("repetição sem tamanho anterior".into());
                            }
                            (tamanhos[i - 1], 3 + b.bit(2)? as usize)
                        }
                        17 => (0, 3 + b.bit(3)? as usize),
                        _ => (0, 11 + b.bit(7)? as usize),
                    };
                    if i + rep > tamanhos.len() {
                        return Err("tamanhos de código demais".into());
                    }
                    tamanhos[i..i + rep].fill(valor);
                    i += rep;
                }
                let lit = Huffman::novo(&tamanhos[..hlit]);
                let dist = Huffman::novo(&tamanhos[hlit..]);
                bloco(&mut b, &mut saida, &lit, &dist)?;
            }
            _ => return Err("tipo de bloco inválido".into()),
        }
        if ultimo == 1 {
            break;
        }
    }
    Ok((saida, b.pos))
}

fn bloco(b: &mut Bits, saida: &mut Vec<u8>, lit: &Huffman, dist: &Huffman) -> Result<(), String> {
    loop {
        let s = lit.decodificar(b)? as usize;
        match s {
            0..=255 => saida.push(s as u8),
            256 => return Ok(()),
            _ => {
                let i = s - 257;
                if i >= 29 {
                    return Err("tamanho inválido".into());
                }
                let tam = BASE_TAM[i] as usize + b.bit(EXTRA_TAM[i] as u32)? as usize;
                let d = dist.decodificar(b)? as usize;
                if d >= 30 {
                    return Err("distância inválida".into());
                }
                let dist = BASE_DIST[d] as usize + b.bit(EXTRA_DIST[d] as u32)? as usize;
                if dist > saida.len() {
                    return Err("distância antes do começo".into());
                }
                let inicio = saida.len() - dist;
                for k in 0..tam {
                    let x = saida[inicio + k];
                    saida.push(x);
                }
            }
        }
    }
}

/// `.tar.gz` dos arquivos (em ordem, só os que entram no pacote).
pub fn tar_gz(arquivos: &Arquivos) -> Vec<u8> {
    gzip(&tar(&filtrar(arquivos.clone())))
}

/// Lê um `.tar.gz`.
pub fn ler_tar_gz(dados: &[u8]) -> Result<Arquivos, String> {
    ler_tar(&gunzip(dados)?)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn exemplo() -> Arquivos {
        vec![
            (
                "principal.gandr".into(),
                b"exportar funcao f() {}\n".to_vec(),
            ),
            ("pacote.toml".into(), b"[pacote]\nnome = \"a\"\n".to_vec()),
            (
                format!("{}/fundo.gandr", "sub/".repeat(40).trim_end_matches('/')),
                vec![7u8; 1500],
            ),
        ]
    }

    #[test]
    fn crc_conhecido() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(crc32(b""), 0);
    }

    #[test]
    fn tar_e_gzip_de_ida_e_volta() {
        let a = filtrar(exemplo());
        let gz = tar_gz(&a);
        assert_eq!(ler_tar_gz(&gz).unwrap(), a);
        // determinístico
        assert_eq!(tar_gz(&exemplo()), gz);
        assert_eq!(gunzip(&gzip(b"")).unwrap(), b"");
        let grande = vec![42u8; 200_000];
        assert_eq!(gunzip(&gzip(&grande)).unwrap(), grande);
    }

    fn hex(t: &str) -> Vec<u8> {
        (0..t.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&t[i..i + 2], 16).unwrap())
            .collect()
    }

    #[test]
    fn inflar_huffman_fixo_e_dinamico() {
        // feitos pelo zlib (nível 9, deflate puro): o primeiro com Huffman
        // fixo e repetição, o segundo com Huffman dinâmico
        let (fixo, _) = inflar(&hex("cbcf4954c847602e00")).unwrap();
        assert_eq!(fixo, b"ola ola ola ola\n");
        let dinamico = hex(concat!(
            "add2c90980301005d0bb554c09ee6b351f1230128d04d3bf134907fecb6c0ceff4bd",
            "bb7648bd4a9088474bb049a02ddd10a3bb7562acee2736bd2322ff23962e471e2bff",
            "290d4569294a47517a8a32509491a24c1465a6280b2775a4f0fe4def0b"
        ));
        assert_eq!((dinamico[0] >> 1) & 3, 2);
        let esperado: String = (0..12)
            .map(|i| {
                format!("linha {i}: o rato roeu a roupa do rei de roma; a aranha arranha a jarra\n")
            })
            .collect();
        let (texto, lidos) = inflar(&dinamico).unwrap();
        assert_eq!(String::from_utf8(texto).unwrap(), esperado);
        assert_eq!(lidos, dinamico.len());
        assert!(inflar(&[0x07]).is_err());
    }

    #[test]
    fn soma_independe_da_ordem_e_dos_ocultos() {
        let mut a = exemplo();
        let s = soma_do_conteudo(&a);
        a.reverse();
        a.push((".git/HEAD".into(), b"x".to_vec()));
        a.push(("alvo/pacote.tar.gz".into(), b"x".to_vec()));
        a.push(("pacote.trava".into(), b"x".to_vec()));
        assert_eq!(soma_do_conteudo(&a), s);
        a.push(("novo.gandr".into(), b"x".to_vec()));
        assert_ne!(soma_do_conteudo(&a), s);
    }

    #[test]
    fn caminhos_perigosos() {
        assert!(caminho_seguro("a/b.gandr"));
        for ruim in ["../a", "/etc/x", "a/../../b", "C:/x", "a//b", "./a"] {
            assert!(!caminho_seguro(ruim), "{ruim}");
        }
        assert!(gravar_em(Path::new("/tmp/nada"), &vec![("../x".into(), vec![])]).is_err());
    }
}
