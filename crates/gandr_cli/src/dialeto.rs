//! Erros de programas em dialetos (`.alg`, `.por`, `.delegua`) mostrados no
//! arquivo original. O programa roda traduzido para Gandr; o tradutor guarda,
//! para cada linha do código traduzido, a linha do original. Cada trecho de
//! um erro vai para a linha original e, se o mesmo texto aparece nela (sem
//! diferenciar maiúsculas), para o lugar exato; senão, para a linha inteira,
//! com o trecho traduzido numa nota.

use gandr_diagnosticos::{renderizar_terminal, Diagnostico, Estilo, Fonte, Quadro, Rotulo, Span};
use gandr_dialetos::Traducao;

/// Um programa de dialeto: o texto original, a tradução e o mapa de linhas.
#[derive(Debug, Clone)]
pub struct Dialetal {
    pub nome: String,
    pub original: String,
    pub traduzido: String,
    /// Linha do traduzido (de 0) para a linha do original (de 1).
    pub mapa: Vec<u32>,
}

fn inicios(texto: &str) -> Vec<usize> {
    let mut v = vec![0];
    v.extend(texto.match_indices('\n').map(|(i, _)| i + 1));
    v
}

/// Onde o texto `alvo` aparece na linha (sem diferenciar maiúsculas de minúsculas).
fn achar(linha: &str, alvo: &str) -> Option<usize> {
    if alvo.is_empty() || alvo.len() > linha.len() {
        return None;
    }
    let (l, a) = (linha.as_bytes(), alvo.as_bytes());
    (0..=l.len() - a.len())
        .filter(|&i| linha.is_char_boundary(i) && linha.is_char_boundary(i + a.len()))
        .find(|&i| l[i..i + a.len()].eq_ignore_ascii_case(a))
}

impl Dialetal {
    pub fn de(nome: &str, original: &str, t: &Traducao) -> Dialetal {
        Dialetal {
            nome: nome.to_string(),
            original: original.to_string(),
            traduzido: t.codigo.clone(),
            mapa: t.mapa_linhas.clone(),
        }
    }

    /// O trecho está no código traduzido (e não num módulo importado)?
    pub fn contem(&self, s: Span) -> bool {
        (s.inicio as usize) <= self.traduzido.len()
    }

    /// Linha original (de 0) de uma posição do traduzido.
    fn linha_original(&self, pos: usize, inicios_t: &[usize]) -> usize {
        let l = inicios_t.partition_point(|&i| i <= pos).saturating_sub(1);
        self.mapa.get(l).copied().unwrap_or(1).max(1) as usize - 1
    }

    /// Leva um trecho do traduzido para o original: `(trecho, achou o mesmo texto)`.
    fn levar(&self, s: Span, inicios_t: &[usize], inicios_o: &[usize]) -> (Span, bool) {
        let lo = self.linha_original(s.inicio as usize, inicios_t);
        let ini = inicios_o.get(lo).copied().unwrap_or(self.original.len());
        let fim = inicios_o
            .get(lo + 1)
            .map(|f| f - 1)
            .unwrap_or(self.original.len());
        let linha = &self.original[ini..fim];
        let trecho = self
            .traduzido
            .get(s.inicio as usize..s.fim as usize)
            .unwrap_or("")
            .trim();
        if let Some(i) = achar(linha, trecho) {
            let a = (ini + i) as u32;
            return (
                Span {
                    inicio: a,
                    fim: a + trecho.len() as u32,
                },
                true,
            );
        }
        let recuo = linha.len() - linha.trim_start().len();
        (
            Span {
                inicio: (ini + recuo) as u32,
                fim: (ini + linha.trim_end().len()) as u32,
            },
            false,
        )
    }

    /// O diagnóstico com os trechos no arquivo original.
    pub fn no_original(&self, d: &Diagnostico) -> Diagnostico {
        let it = inicios(&self.traduzido);
        let io = inicios(&self.original);
        let mut novo = d.clone();
        novo.rotulos.clear();
        let mut nota = None;
        for r in &d.rotulos {
            if !self.contem(r.span) {
                continue;
            }
            let (span, exato) = self.levar(r.span, &it, &io);
            if r.principal && !exato {
                let l = it
                    .partition_point(|&i| i <= r.span.inicio as usize)
                    .saturating_sub(1);
                let fim = it.get(l + 1).map(|f| f - 1).unwrap_or(self.traduzido.len());
                let linha = self.traduzido[it[l]..fim].trim();
                nota = Some(format!("no código traduzido para Gandr: `{linha}`"));
            }
            // um rótulo secundário que não se acha no original só confundiria
            if !r.principal && (!exato || novo.rotulos.iter().any(|x: &Rotulo| x.span == span)) {
                continue;
            }
            novo.rotulos.push(Rotulo {
                span,
                mensagem: r.mensagem.clone(),
                principal: r.principal,
            });
        }
        novo.pilha = d
            .pilha
            .iter()
            .map(|q| Quadro {
                funcao: q.funcao.clone(),
                span: if self.contem(q.span) && q.span != Span::default() {
                    self.levar(q.span, &it, &io).0
                } else {
                    q.span
                },
            })
            .collect();
        if let Some(n) = nota {
            novo.notas.push(n);
        }
        novo
    }

    /// O diagnóstico como no terminal, no arquivo original.
    pub fn renderizar(&self, d: &Diagnostico, estilo: Estilo) -> String {
        renderizar_terminal(
            &self.no_original(d),
            &Fonte::new(self.nome.as_str(), self.original.as_str()),
            estilo,
        )
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn erros_vao_para_o_original() {
        let original = "algoritmo \"t\"\nvar\n   x: inteiro\n   v: vetor[1..3] de inteiro\n   i: inteiro\ninicio\n   X <- \"texto\"\n   escreval(v[i])\nfimalgoritmo\n";
        let t = gandr_dialetos::traduzir(gandr_dialetos::Dialeto::VisuAlg, "t.alg", original);
        let dt = Dialetal::de("t.alg", original, &t);
        let pos = |s: &str| {
            let i = dt.traduzido.find(s).unwrap() as u32;
            Span {
                inicio: i,
                fim: i + s.len() as u32,
            }
        };
        let d = Diagnostico::erro("E2003", "tipo incompatível")
            .em(pos("\"texto\""), "este valor é texto")
            .tambem(pos("x = "), "isto é inteiro");
        let n = dt.no_original(&d);
        let trecho = |s: Span| &original[s.inicio as usize..s.fim as usize];
        assert_eq!(trecho(n.rotulos[0].span), "\"texto\"");
        assert!(n.notas.is_empty());
        let r = dt.renderizar(&d, Estilo::Simples);
        assert!(r.contains("t.alg:7:"), "{r}");
        assert!(r.contains("X <- \"texto\""), "{r}");
        // `v[i - 1]` não aparece no original: vai a linha inteira e uma nota.
        let d = Diagnostico::erro("E3007", "fora dos limites").em(pos("v[i - 1]"), "aqui");
        let n = dt.no_original(&d);
        assert_eq!(trecho(n.rotulos[0].span), "escreval(v[i])");
        assert!(n.notas[0].contains("v[i - 1]"));
    }
}
