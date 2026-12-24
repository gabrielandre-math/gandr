//! Fotos das contas e a aparência das turmas: logo da instituição ou da
//! turma, capa (uma imagem enviada ou uma capa da galeria) e cor de destaque.
//!
//! As imagens ficam no banco (entram na cópia diária) e nunca saem deste
//! servidor. Só PNG e JPEG, conferidos pelo conteúdo e não pelo nome, com
//! tamanho e medidas limitados; o navegador já manda a imagem redesenhada, e
//! aqui ainda se tiram os pedaços que levam dados escondidos (EXIF com a
//! localização, XMP, IPTC, comentários e textos do PNG). SVG não entra: a
//! página converte a logo em PNG antes de enviar.
//!
//! Quem vê a foto de uma conta: a própria pessoa, os professores das turmas
//! em que ela está e, só quando a turma permite e a pessoa quer, os colegas.
//! Logo e capa de turma são públicas, como o nome da turma na tela de entrada.

use crate::banco::{erro, Banco};
use crate::json::Json;
use rusqlite::{params, OptionalExtension};

/// Para que serve a imagem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Uso {
    Foto,
    Logo,
    LogoEscuro,
    Capa,
}

impl Uso {
    pub fn nome(self) -> &'static str {
        match self {
            Uso::Foto => "foto",
            Uso::Logo => "logo",
            Uso::LogoEscuro => "logo_escuro",
            Uso::Capa => "capa",
        }
    }
    pub fn de(t: &str) -> Option<Uso> {
        Some(match t {
            "foto" => Uso::Foto,
            "logo" => Uso::Logo,
            "logo_escuro" => Uso::LogoEscuro,
            "capa" => Uso::Capa,
            _ => return None,
        })
    }
    /// O maior arquivo aceito, em bytes.
    pub fn maximo(self) -> usize {
        match self {
            Uso::Foto => 400 * 1024,
            Uso::Logo | Uso::LogoEscuro => 700 * 1024,
            Uso::Capa => 1536 * 1024,
        }
    }
}

/// De quem é a imagem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Dono {
    Conta(i64),
    Turma(String),
    Instituicao(i64),
}

impl Dono {
    fn partes(&self) -> (&'static str, String) {
        match self {
            Dono::Conta(id) => ("conta", id.to_string()),
            Dono::Turma(id) => ("turma", id.clone()),
            Dono::Instituicao(id) => ("instituicao", id.to_string()),
        }
    }
}

/// As galerias de capa que vêm com o Gandr, desenhadas na página a partir de
/// estruturas de verdade.
pub const GALERIA: &[&str] = &["arvore", "ordenacao", "grafo", "pilha", "matriz", "fila"];

/// Uma imagem conferida e limpa, pronta para guardar.
#[derive(Debug, Clone, PartialEq)]
pub struct Limpa {
    pub tipo: &'static str,
    pub dados: Vec<u8>,
    pub largura: u32,
    pub altura: u32,
}

const MAIOR_LADO: u32 = 4096;

/// Confere o tipo pelo conteúdo, as medidas e o tamanho, e tira os metadados.
pub fn limpar(dados: &[u8], uso: Uso) -> Result<Limpa, String> {
    if dados.len() > uso.maximo() {
        return Err(format!(
            "a imagem tem {} KB; o limite é {} KB",
            dados.len() / 1024,
            uso.maximo() / 1024
        ));
    }
    let limpa = if dados.starts_with(b"\x89PNG\r\n\x1a\n") {
        limpar_png(dados)?
    } else if dados.starts_with(&[0xFF, 0xD8, 0xFF]) {
        limpar_jpeg(dados)?
    } else {
        return Err("a imagem precisa ser PNG ou JPEG".into());
    };
    if limpa.largura == 0
        || limpa.altura == 0
        || limpa.largura > MAIOR_LADO
        || limpa.altura > MAIOR_LADO
    {
        return Err(format!(
            "a imagem tem de ter até {MAIOR_LADO} pixels de cada lado"
        ));
    }
    Ok(limpa)
}

/// Mantém só os pedaços do PNG que desenham a imagem.
fn limpar_png(d: &[u8]) -> Result<Limpa, String> {
    const MANTER: &[&[u8; 4]] = &[
        b"IHDR", b"PLTE", b"tRNS", b"IDAT", b"IEND", b"gAMA", b"cHRM", b"sRGB", b"sBIT", b"pHYs",
    ];
    let ruim = || "PNG inválido".to_string();
    let mut saida = d[..8].to_vec();
    let mut i = 8;
    let (mut largura, mut altura) = (0u32, 0u32);
    let mut fim = false;
    while i + 12 <= d.len() {
        let n = u32::from_be_bytes(d[i..i + 4].try_into().map_err(|_| ruim())?) as usize;
        let tipo: &[u8; 4] = d[i + 4..i + 8].try_into().map_err(|_| ruim())?;
        let total = 12usize.checked_add(n).ok_or_else(ruim)?;
        if i + total > d.len() {
            return Err(ruim());
        }
        if tipo == b"IHDR" {
            if n < 8 {
                return Err(ruim());
            }
            largura = u32::from_be_bytes(d[i + 8..i + 12].try_into().map_err(|_| ruim())?);
            altura = u32::from_be_bytes(d[i + 12..i + 16].try_into().map_err(|_| ruim())?);
        }
        if MANTER.contains(&tipo) {
            saida.extend_from_slice(&d[i..i + total]);
        }
        i += total;
        if tipo == b"IEND" {
            fim = true;
            break;
        }
    }
    if !fim || largura == 0 {
        return Err(ruim());
    }
    Ok(Limpa {
        tipo: "image/png",
        dados: saida,
        largura,
        altura,
    })
}

/// Tira do JPEG os segmentos APP1 a APP13 e APP15 (EXIF, XMP, IPTC...) e os
/// comentários. Mantém APP0 (JFIF) e APP14 (Adobe, que diz como ler as cores).
fn limpar_jpeg(d: &[u8]) -> Result<Limpa, String> {
    let ruim = || "JPEG inválido".to_string();
    let mut saida = vec![0xFF, 0xD8];
    let mut i = 2;
    let (mut largura, mut altura) = (0u32, 0u32);
    loop {
        // pula bytes de enchimento 0xFF
        while i < d.len() && d[i] == 0xFF && d.get(i + 1) == Some(&0xFF) {
            i += 1;
        }
        if i + 4 > d.len() || d[i] != 0xFF {
            return Err(ruim());
        }
        let marca = d[i + 1];
        if marca == 0xD9 {
            saida.extend_from_slice(&d[i..i + 2]);
            break;
        }
        let n = u16::from_be_bytes([d[i + 2], d[i + 3]]) as usize;
        if n < 2 || i + 2 + n > d.len() {
            return Err(ruim());
        }
        let segmento = &d[i..i + 2 + n];
        // SOF0..SOF15, menos DHT (C4), JPG (C8) e DAC (CC)
        if (0xC0..=0xCF).contains(&marca) && !matches!(marca, 0xC4 | 0xC8 | 0xCC) && n >= 7 {
            altura = u16::from_be_bytes([segmento[5], segmento[6]]) as u32;
            largura = u16::from_be_bytes([segmento[7], segmento[8]]) as u32;
        }
        let tirar = (0xE1..=0xED).contains(&marca) || marca == 0xEF || marca == 0xFE;
        if !tirar {
            saida.extend_from_slice(segmento);
        }
        i += 2 + n;
        if marca == 0xDA {
            // depois do começo da varredura vem a imagem até o fim
            saida.extend_from_slice(&d[i..]);
            break;
        }
    }
    if largura == 0 || altura == 0 {
        return Err(ruim());
    }
    Ok(Limpa {
        tipo: "image/jpeg",
        dados: saida,
        largura,
        altura,
    })
}

/// Lê o base64 que a página manda (aceita o prefixo `data:...;base64,`).
pub fn de_base64(t: &str) -> Result<Vec<u8>, String> {
    let t = t.split_once(";base64,").map(|(_, r)| r).unwrap_or(t);
    let mut saida = Vec::with_capacity(t.len() / 4 * 3);
    let mut acc = 0u32;
    let mut bits = 0u32;
    for c in t.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            b'=' | b'\n' | b'\r' | b' ' => continue,
            _ => return Err("imagem em base64 inválido".into()),
        } as u32;
        acc = (acc << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            saida.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Ok(saida)
}

/// `#1f9e66` em minúsculas, ou erro.
pub fn validar_cor(t: &str) -> Result<String, String> {
    let t = t.trim().to_ascii_lowercase();
    if t.len() == 7 && t.starts_with('#') && t[1..].bytes().all(|b| b.is_ascii_hexdigit()) {
        Ok(t)
    } else {
        Err("a cor vem como #rrggbb".into())
    }
}

/// O endereço de uma imagem guardada.
pub fn endereco(id: i64, chave: &str) -> String {
    format!("/conta/api/imagem/{id}?v={chave}")
}

impl Banco {
    /// Guarda (ou troca) a imagem de um dono para um uso. Devolve o endereço.
    pub fn guardar_imagem(
        &self,
        dono: &Dono,
        uso: Uso,
        limpa: &Limpa,
        agora: i64,
    ) -> Result<String, String> {
        let (tipo_dono, id_dono) = dono.partes();
        let chave = crate::aleatorio::identificador(10)?;
        let c = self.c();
        c.execute(
            "INSERT INTO imagem (dono_tipo, dono, uso, tipo, dados, largura, altura, chave, criada)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
             ON CONFLICT (dono_tipo, dono, uso) DO UPDATE SET tipo = ?4, dados = ?5,
                 largura = ?6, altura = ?7, chave = ?8, criada = ?9",
            params![
                tipo_dono,
                id_dono,
                uso.nome(),
                limpa.tipo,
                limpa.dados,
                limpa.largura,
                limpa.altura,
                chave,
                agora
            ],
        )
        .map_err(erro)?;
        let id: i64 = c
            .query_row(
                "SELECT id FROM imagem WHERE dono_tipo = ?1 AND dono = ?2 AND uso = ?3",
                params![tipo_dono, id_dono, uso.nome()],
                |r| r.get(0),
            )
            .map_err(erro)?;
        Ok(endereco(id, &chave))
    }

    pub fn apagar_imagem(&self, dono: &Dono, uso: Uso) -> Result<bool, String> {
        let (tipo_dono, id_dono) = dono.partes();
        self.c()
            .execute(
                "DELETE FROM imagem WHERE dono_tipo = ?1 AND dono = ?2 AND uso = ?3",
                params![tipo_dono, id_dono, uso.nome()],
            )
            .map(|n| n > 0)
            .map_err(erro)
    }

    /// O endereço da imagem de um dono, se houver.
    pub fn endereco_da_imagem(&self, dono: &Dono, uso: Uso) -> Option<String> {
        let (tipo_dono, id_dono) = dono.partes();
        self.c()
            .query_row(
                "SELECT id, chave FROM imagem WHERE dono_tipo = ?1 AND dono = ?2 AND uso = ?3",
                params![tipo_dono, id_dono, uso.nome()],
                |r| Ok(endereco(r.get(0)?, &r.get::<_, String>(1)?)),
            )
            .optional()
            .ok()
            .flatten()
    }

    /// Os bytes, o tipo e de quem é uma imagem, para servir.
    pub fn imagem(&self, id: i64) -> Option<(String, Vec<u8>, String, String, String)> {
        self.c()
            .query_row(
                "SELECT tipo, dados, dono_tipo, dono, uso FROM imagem WHERE id = ?1",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
            )
            .optional()
            .ok()
            .flatten()
    }

    /// Se `quem` pode ver a foto da conta `dono`.
    pub fn pode_ver_foto(&self, quem: i64, dono: i64) -> bool {
        if quem == dono {
            return true;
        }
        self.c()
            .query_row(
                "SELECT EXISTS (
                    SELECT 1 FROM pessoa a JOIN pessoa b ON a.turma = b.turma
                    JOIN turma t ON t.id = a.turma
                    WHERE a.usuario = 'conta:' || ?1 AND b.usuario = 'conta:' || ?2
                      AND (a.papel = 'professor'
                           OR (t.fotos_colegas = 1
                               AND (SELECT foto_colegas FROM conta WHERE id = ?2) = 1)))",
                params![quem, dono],
                |r| r.get::<_, bool>(0),
            )
            .unwrap_or(false)
    }

    /// As fotos dos membros de uma turma que `quem` pode ver, por conta.
    pub fn fotos_da_turma(&self, turma: &str, quem: i64) -> Json {
        let c = self.c();
        let professor: bool = c
            .query_row(
                "SELECT EXISTS (SELECT 1 FROM pessoa WHERE turma = ?1 AND usuario = 'conta:' || ?2 AND papel = 'professor')",
                params![turma, quem],
                |r| r.get(0),
            )
            .unwrap_or(false);
        let Ok(mut q) = c.prepare(
            "SELECT i.id, i.chave, CAST(i.dono AS INTEGER), co.foto_colegas, t.fotos_colegas, p.papel
             FROM pessoa p
             JOIN imagem i ON i.dono_tipo = 'conta' AND i.uso = 'foto' AND p.usuario = 'conta:' || i.dono
             JOIN conta co ON co.id = CAST(i.dono AS INTEGER)
             JOIN turma t ON t.id = p.turma
             WHERE p.turma = ?1",
        ) else {
            return Json::objeto();
        };
        let mut j = Json::objeto();
        let linhas = q.query_map([turma], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, Option<i64>>(3)?.unwrap_or(0) == 1,
                r.get::<_, Option<i64>>(4)?.unwrap_or(0) == 1,
                r.get::<_, String>(5)?,
            ))
        });
        if let Ok(linhas) = linhas {
            for (id, chave, dono, quer, permite, papel) in linhas.flatten() {
                // a foto do professor aparece para a turma toda
                if professor || dono == quem || papel == "professor" || (quer && permite) {
                    j.inserir(&dono.to_string(), endereco(id, &chave));
                }
            }
        }
        j
    }

    /// Se a turma deixa os colegas verem as fotos e se a conta quer aparecer.
    pub fn definir_fotos_colegas_turma(&self, turma: &str, ligada: bool) -> Result<(), String> {
        self.c()
            .execute(
                "UPDATE turma SET fotos_colegas = ?2 WHERE id = ?1",
                params![turma, ligada as i64],
            )
            .map(|_| ())
            .map_err(erro)
    }
    pub fn definir_foto_colegas_conta(&self, conta: i64, ligada: bool) -> Result<(), String> {
        self.c()
            .execute(
                "UPDATE conta SET foto_colegas = ?2 WHERE id = ?1",
                params![conta, ligada as i64],
            )
            .map(|_| ())
            .map_err(erro)
    }
    pub fn foto_colegas_da_conta(&self, conta: i64) -> bool {
        self.c()
            .query_row(
                "SELECT foto_colegas FROM conta WHERE id = ?1",
                [conta],
                |r| r.get::<_, Option<i64>>(0),
            )
            .ok()
            .flatten()
            .unwrap_or(0)
            == 1
    }

    /// Capa da galeria (`Some(nome)`), imagem enviada (`None` com imagem) ou
    /// nenhuma; posição vertical da capa (0 a 1) e cor de destaque.
    pub fn definir_aparencia(
        &self,
        turma: &str,
        galeria: Option<&str>,
        capa_y: f64,
        cor: Option<&str>,
    ) -> Result<(), String> {
        if let Some(g) = galeria {
            if !GALERIA.contains(&g) {
                return Err(format!("capa desconhecida: {g}"));
            }
        }
        self.c()
            .execute(
                "UPDATE turma SET capa_galeria = ?2, capa_y = ?3, cor = ?4 WHERE id = ?1",
                params![turma, galeria, capa_y.clamp(0.0, 1.0), cor],
            )
            .map(|_| ())
            .map_err(erro)
    }

    /// A aparência de uma turma, com a logo da instituição quando a turma
    /// não tem a sua.
    pub fn aparencia(&self, turma: &str) -> Json {
        let (galeria, capa_y, cor, colegas, instituicao) = self
            .c()
            .query_row(
                "SELECT t.capa_galeria, t.capa_y, COALESCE(t.cor, i.cor), t.fotos_colegas, t.instituicao
                 FROM turma t LEFT JOIN instituicao i ON i.id = t.instituicao WHERE t.id = ?1",
                [turma],
                |r| {
                    Ok((
                        r.get::<_, Option<String>>(0)?,
                        r.get::<_, Option<f64>>(1)?,
                        r.get::<_, Option<String>>(2)?,
                        r.get::<_, Option<i64>>(3)?,
                        r.get::<_, Option<i64>>(4)?,
                    ))
                },
            )
            .unwrap_or_default();
        let da_turma = Dono::Turma(turma.to_string());
        let da_inst = instituicao.map(Dono::Instituicao);
        let logo = |uso| {
            self.endereco_da_imagem(&da_turma, uso)
                .map(|e| (e, "turma"))
                .or_else(|| {
                    da_inst
                        .as_ref()
                        .and_then(|d| self.endereco_da_imagem(d, uso))
                        .map(|e| (e, "instituicao"))
                })
        };
        let (logo_claro, de_quem) = match logo(Uso::Logo) {
            Some((e, q)) => (Json::from(e.as_str()), Json::from(q)),
            None => (Json::Nulo, Json::Nulo),
        };
        let logo_escuro = logo(Uso::LogoEscuro)
            .map(|(e, _)| Json::from(e.as_str()))
            .unwrap_or(Json::Nulo);
        let capa_imagem = self.endereco_da_imagem(&da_turma, Uso::Capa);
        let capa = match (&galeria, &capa_imagem) {
            (Some(g), _) => Json::objeto()
                .com("tipo", "galeria")
                .com("galeria", g.as_str()),
            (None, Some(e)) => Json::objeto()
                .com("tipo", "imagem")
                .com("imagem", e.as_str()),
            _ => Json::Nulo,
        };
        Json::objeto()
            .com("logo", logo_claro)
            .com("logo_escuro", logo_escuro)
            .com("logo_de", de_quem)
            .com("capa", capa)
            .com(
                "capa_imagem",
                capa_imagem
                    .map(|e| Json::from(e.as_str()))
                    .unwrap_or(Json::Nulo),
            )
            .com("capa_y", capa_y.unwrap_or(0.5))
            .com(
                "cor",
                cor.map(|c| Json::from(c.as_str())).unwrap_or(Json::Nulo),
            )
            .com("fotos_colegas", colegas.unwrap_or(0) == 1)
    }

    /// Cor de destaque da instituição (`gandr turmas instituicao`).
    pub fn definir_cor_da_instituicao(&self, id: i64, cor: Option<&str>) -> Result<(), String> {
        self.c()
            .execute(
                "UPDATE instituicao SET cor = ?2 WHERE id = ?1",
                params![id, cor],
            )
            .map(|_| ())
            .map_err(erro)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn png(extra: &[(&[u8; 4], &[u8])]) -> Vec<u8> {
        let mut d = b"\x89PNG\r\n\x1a\n".to_vec();
        let mut pedaco = |tipo: &[u8; 4], corpo: &[u8]| {
            d.extend_from_slice(&(corpo.len() as u32).to_be_bytes());
            d.extend_from_slice(tipo);
            d.extend_from_slice(corpo);
            d.extend_from_slice(&[0, 0, 0, 0]);
        };
        let mut ihdr = Vec::new();
        ihdr.extend_from_slice(&3u32.to_be_bytes());
        ihdr.extend_from_slice(&2u32.to_be_bytes());
        ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
        pedaco(b"IHDR", &ihdr);
        for (t, c) in extra {
            pedaco(t, c);
        }
        pedaco(b"IDAT", &[1, 2, 3]);
        pedaco(b"IEND", &[]);
        d
    }

    #[test]
    fn png_perde_os_textos_e_guarda_as_medidas() {
        let d = png(&[(b"tEXt", b"GPS\0-22.9,-43.2"), (b"eXIf", b"MM\0*")]);
        let l = limpar(&d, Uso::Logo).unwrap();
        assert_eq!((l.largura, l.altura, l.tipo), (3, 2, "image/png"));
        let texto = String::from_utf8_lossy(&l.dados);
        assert!(!texto.contains("GPS") && !texto.contains("eXIf") && texto.contains("IDAT"));
    }

    #[test]
    fn jpeg_perde_o_exif_e_o_comentario() {
        let mut d = vec![0xFF, 0xD8];
        d.extend_from_slice(&[0xFF, 0xE0, 0, 6, b'J', b'F', b'I', b'F']);
        d.extend_from_slice(&[0xFF, 0xE1, 0, 8, b'E', b'x', b'i', b'f', b'G', b'P']);
        d.extend_from_slice(&[0xFF, 0xFE, 0, 5, b'o', b'i', b'!']);
        d.extend_from_slice(&[0xFF, 0xC0, 0, 11, 8, 0, 20, 0, 30, 1, 1, 0x11, 0]);
        d.extend_from_slice(&[0xFF, 0xDA, 0, 3, 0, 9, 9, 9, 0xFF, 0xD9]);
        let l = limpar(&d, Uso::Foto).unwrap();
        assert_eq!((l.largura, l.altura), (30, 20));
        assert!(
            !l.dados.windows(4).any(|w| w == b"Exif") && !l.dados.windows(3).any(|w| w == b"oi!")
        );
        assert!(l.dados.windows(4).any(|w| w == b"JFIF"));
    }

    #[test]
    fn recusa_o_que_nao_e_imagem_e_o_grande_demais() {
        assert!(limpar(b"<svg onload=alert(1)>", Uso::Logo).is_err());
        assert!(limpar(b"GIF89a....", Uso::Foto).is_err());
        let mut grande = png(&[]);
        grande.resize(Uso::Foto.maximo() + 1, 0);
        assert!(limpar(&grande, Uso::Foto).unwrap_err().contains("limite"));
        assert_eq!(
            de_base64("data:image/png;base64,aGVsbG8=").unwrap(),
            b"hello"
        );
        assert!(validar_cor("#1F9E66").is_ok() && validar_cor("verde").is_err());
    }

    #[test]
    fn quem_ve_a_foto() {
        let b = Banco::em_memoria().unwrap();
        let prof = b
            .criar_conta("Prof", "p@x.br", "professor", None, 1)
            .unwrap();
        let ana = b.criar_conta("Ana", "a@x.br", "aluno", None, 1).unwrap();
        let beto = b.criar_conta("Beto", "b@x.br", "aluno", None, 1).unwrap();
        let turma = b
            .criar_turma("Algoritmos", None, None, &b.conta(prof).unwrap(), 1)
            .unwrap();
        b.entrar_na_turma(&turma.id, &b.conta(ana).unwrap(), "aluno", None, 1)
            .unwrap();
        b.entrar_na_turma(&turma.id, &b.conta(beto).unwrap(), "aluno", None, 1)
            .unwrap();
        let foto = limpar(&png(&[]), Uso::Foto).unwrap();
        b.guardar_imagem(&Dono::Conta(ana), Uso::Foto, &foto, 2)
            .unwrap();
        assert!(b.pode_ver_foto(prof, ana) && b.pode_ver_foto(ana, ana));
        assert!(!b.pode_ver_foto(beto, ana));
        assert!(b.fotos_da_turma(&turma.id, beto).escrever() == "{}");
        b.definir_fotos_colegas_turma(&turma.id, true).unwrap();
        assert!(
            !b.pode_ver_foto(beto, ana),
            "a turma permite, mas a Ana ainda não quis"
        );
        b.definir_foto_colegas_conta(ana, true).unwrap();
        assert!(b.pode_ver_foto(beto, ana));
        assert!(b
            .fotos_da_turma(&turma.id, beto)
            .obter(&ana.to_string())
            .is_some());
        assert!(b.apagar_imagem(&Dono::Conta(ana), Uso::Foto).unwrap());
        assert!(b.endereco_da_imagem(&Dono::Conta(ana), Uso::Foto).is_none());
        b.definir_aparencia(&turma.id, Some("arvore"), 0.3, Some("#2563c9"))
            .unwrap();
        let ap = b.aparencia(&turma.id);
        assert_eq!(ap.obter("cor").and_then(|c| c.texto()), Some("#2563c9"));
        assert!(b
            .definir_aparencia(&turma.id, Some("<x>"), 0.3, None)
            .is_err());
    }
}
