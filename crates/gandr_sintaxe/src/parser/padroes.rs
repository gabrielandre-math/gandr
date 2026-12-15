//! Casamento de padrões: os padrões do `escolha` (com guardas, curinga, tipos,
//! tuplas, vetores, alternativas, intervalos e campos), e as formas
//! `se var padrão = valor` e `enquanto var padrão = valor`.

use super::{Parser, R};
use crate::ast::*;
use crate::token::Tk;
use gandr_diagnosticos::{Diagnostico, Span};

impl<'a> Parser<'a> {
    /// Os padrões de um `caso` (separados por vírgula) e a guarda `se`, se houver.
    pub(super) fn padroes_do_caso(&mut self) -> R<(Vec<PadraoCaso>, Option<Expr>)> {
        let mut padroes = Vec::new();
        loop {
            let p = self.padrao()?;
            padroes.push(simplificar(p, self));
            if !self.veio(&Tk::Virgula) {
                break;
            }
        }
        let guarda = if self.veio(&Tk::Se) {
            Some(self.expressao()?)
        } else {
            None
        };
        Ok((padroes, guarda))
    }

    /// Um padrão completo, com alternativas: `p | p | ...`.
    pub(super) fn padrao(&mut self) -> R<Padrao> {
        let primeiro = self.padrao_simples()?;
        if !self.eh(&Tk::Barrinha) {
            return Ok(primeiro);
        }
        let inicio = primeiro.span();
        let mut opcoes = vec![primeiro];
        while self.veio(&Tk::Barrinha) {
            opcoes.push(self.padrao_simples()?);
        }
        let span = self.desde(inicio);
        Ok(Padrao::Alternativas(opcoes, span))
    }

    fn padrao_simples(&mut self) -> R<Padrao> {
        let inicio = self.olhar_span();
        match self.olhar().clone() {
            Tk::Nome(n) if n == "_" => {
                self.avancar();
                Ok(Padrao::Curinga(inicio))
            }
            Tk::AbreParen => {
                let abre = self.avancar().span;
                self.ignora_nl += 1;
                let mut itens = Vec::new();
                let mut virgula = false;
                while !self.eh(&Tk::FechaParen) {
                    itens.push(self.padrao()?);
                    if !self.veio(&Tk::Virgula) {
                        break;
                    }
                    virgula = true;
                }
                self.esperar_fecha(Tk::FechaParen, abre)?;
                self.ignora_nl -= 1;
                if itens.len() == 1 && !virgula {
                    return Ok(itens.pop().unwrap());
                }
                Ok(Padrao::Tupla(itens, self.desde(abre)))
            }
            Tk::AbreColchete => self.padrao_vetor(),
            Tk::Nome(_) => self.padrao_nome(),
            _ => self.padrao_literal(),
        }
    }

    /// `[a, b, ...resto]`
    fn padrao_vetor(&mut self) -> R<Padrao> {
        let abre = self.avancar().span;
        self.ignora_nl += 1;
        let mut itens = Vec::new();
        let mut resto: Option<RestoPadrao> = None;
        while !self.eh(&Tk::FechaColchete) {
            if self.eh(&Tk::Reticencias) {
                let s = self.avancar().span;
                let decl = match self.olhar().clone() {
                    Tk::Nome(n) if n == "_" => {
                        self.avancar();
                        None
                    }
                    Tk::Nome(n) => {
                        let sn = self.avancar().span;
                        Some(Decl {
                            id: self.novo_id(),
                            nome: n,
                            span: sn,
                        })
                    }
                    _ => None,
                };
                let span = self.desde(s);
                if resto.is_some() {
                    self.diags.push(
                        Diagnostico::erro("E1001", "um padrão de vetor só pode ter um `...`")
                            .em(span, "segundo `...`")
                            .sugerindo("o `...` junta todos os elementos do meio num vetor só"),
                    );
                    return Err(());
                }
                resto = Some(RestoPadrao {
                    posicao: itens.len(),
                    decl,
                    span,
                });
            } else {
                itens.push(self.padrao()?);
            }
            if !self.veio(&Tk::Virgula) {
                break;
            }
        }
        self.esperar_fecha(Tk::FechaColchete, abre)?;
        self.ignora_nl -= 1;
        Ok(Padrao::Vetor {
            itens,
            resto,
            span: self.desde(abre),
        })
    }

    /// Padrões que começam com um nome: `x`, `texto t`, `Gato g`, `Círculo(r)`,
    /// `Forma.Círculo(r)`, `Cor.Azul`, `geometria.Círculo c`.
    fn padrao_nome(&mut self) -> R<Padrao> {
        let i = self.pos;
        // nome pontuado: Nome { . Nome }
        let mut j = i + 1;
        while self.tokens.get(j).map(|t| &t.tk) == Some(&Tk::Ponto)
            && matches!(self.tokens.get(j + 1).map(|t| &t.tk), Some(Tk::Nome(_)))
        {
            j += 2;
        }
        let depois = self.tokens.get(j).map(|t| t.tk.clone());
        match depois {
            Some(Tk::AbreParen) => self.padrao_construtor(j),
            // `texto t`, `Gato g`, `Gato _`
            Some(Tk::Nome(n)) => {
                let tipo = self.tipo_padrao(j)?;
                let s = self.avancar().span;
                let decl = if n == "_" {
                    None
                } else {
                    Some(Decl {
                        id: self.novo_id(),
                        nome: n,
                        span: s,
                    })
                };
                let span = self.desde(tipo.span());
                Ok(Padrao::Tipo { tipo, decl, span })
            }
            _ if j == i + 1 => {
                // nome sozinho (ou começo de intervalo: `a..b` com constantes)
                if matches!(
                    self.tokens.get(j).map(|t| &t.tk),
                    Some(Tk::PontoPonto | Tk::PontoPontoIgual)
                ) {
                    return self.padrao_literal();
                }
                let t = self.avancar();
                let Tk::Nome(nome) = t.tk else { unreachable!() };
                Ok(Padrao::Nome(Decl {
                    id: self.novo_id(),
                    nome,
                    span: t.span,
                }))
            }
            _ => self.padrao_literal(),
        }
    }

    /// O tipo de um padrão de tipo: os nomes de `i` até `fim` (exclusive), pontuados.
    fn tipo_padrao(&mut self, fim: usize) -> R<TipoAst> {
        let inicio = self.olhar_span();
        let mut nome = String::new();
        while self.pos < fim {
            let t = self.avancar();
            match t.tk {
                Tk::Nome(n) => nome.push_str(&n),
                Tk::Ponto => nome.push('.'),
                _ => {}
            }
        }
        Ok(TipoAst::Nome {
            nome,
            argumentos: Vec::new(),
            span: self.desde(inicio),
        })
    }

    /// `Nome(campos)` ou `Q.Nome(campos)`; `abre` é a posição do `(`.
    fn padrao_construtor(&mut self, abre_pos: usize) -> R<Padrao> {
        let inicio = self.olhar_span();
        let mut partes: Vec<(String, Span)> = Vec::new();
        while self.pos < abre_pos {
            let t = self.avancar();
            if let Tk::Nome(n) = t.tk {
                partes.push((n, t.span));
            }
        }
        let (nome, span_nome) = partes.pop().unwrap();
        let qualificador = if partes.is_empty() {
            None
        } else {
            Some(
                partes
                    .iter()
                    .map(|(n, _)| n.as_str())
                    .collect::<Vec<_>>()
                    .join("."),
            )
        };
        let abre = self.avancar().span;
        self.ignora_nl += 1;
        let mut campos = Vec::new();
        while !self.eh(&Tk::FechaParen) {
            let nome_campo = match (self.olhar().clone(), self.olhar_adiante(1).clone()) {
                (Tk::Nome(n), Tk::DoisPontos) if n != "_" => {
                    let s = self.avancar().span;
                    self.avancar();
                    Some((n, s))
                }
                _ => None,
            };
            let padrao = self.padrao()?;
            campos.push(CampoPadrao {
                nome: nome_campo,
                padrao,
            });
            if !self.veio(&Tk::Virgula) {
                break;
            }
        }
        self.esperar_fecha(Tk::FechaParen, abre)?;
        self.ignora_nl -= 1;
        Ok(Padrao::Construtor {
            qualificador,
            nome,
            span_nome,
            campos,
            span: self.desde(inicio),
        })
    }

    /// Literal, constante ou intervalo: `1`, `-2`, `"a"`, `'x'`, `Cor.Azul`, `1..5`.
    fn padrao_literal(&mut self) -> R<Padrao> {
        let a = self.aditiva()?;
        let inclusivo = match self.olhar() {
            Tk::PontoPonto => false,
            Tk::PontoPontoIgual => true,
            _ => return Ok(Padrao::Valor(a)),
        };
        self.avancar();
        let b = self.aditiva()?;
        let span = a.span.juntar(b.span);
        Ok(Padrao::Intervalo {
            inicio: a,
            fim: b,
            inclusivo,
            span,
        })
    }

    /// `se var padrão = valor { } senão { }`, depois do `se`.
    pub(super) fn se_var(&mut self, inicio: Span) -> R<Instr> {
        self.avancar(); // var
        let padrao = self.padrao()?;
        self.esperar(Tk::Atribui, "`=` e o valor a casar com o padrão")?;
        let valor = self.expressao()?;
        let entao = self.bloco()?;
        let salvo = self.pos;
        self.pular_quebras();
        let senao = if self.eh(&Tk::Senao) {
            self.avancar();
            if self.eh(&Tk::Se) {
                Some(Box::new(self.se()?))
            } else {
                let b = self.bloco()?;
                let span = b.span;
                Some(Box::new(Instr {
                    tipo: InstrK::Bloco(b),
                    span,
                }))
            }
        } else {
            self.pos = salvo;
            None
        };
        self.pular_nls();
        Ok(Instr {
            tipo: InstrK::SeVar {
                padrao,
                valor,
                entao,
                senao,
            },
            span: self.desde(inicio),
        })
    }

    /// `enquanto var padrão = valor { }`, depois do `enquanto`.
    pub(super) fn enquanto_var(&mut self, inicio: Span, rotulo: Option<Rotulo>) -> R<Instr> {
        self.avancar(); // var
        let padrao = self.padrao()?;
        self.esperar(Tk::Atribui, "`=` e o valor a casar com o padrão")?;
        let valor = self.expressao()?;
        let corpo = self.corpo_laco()?;
        self.pular_nls();
        Ok(Instr {
            tipo: InstrK::EnquantoVar {
                padrao,
                valor,
                corpo,
                rotulo,
            },
            span: self.desde(inicio),
        })
    }
}

/// Transforma o padrão na forma simples antiga quando ele cabe nela (para que
/// os programas de antes continuem com as mesmas mensagens).
fn simplificar(p: Padrao, parser: &mut Parser) -> PadraoCaso {
    match p {
        Padrao::Valor(e) => PadraoCaso::Valor(e),
        Padrao::Intervalo {
            inicio,
            fim,
            inclusivo,
            ..
        } => PadraoCaso::Intervalo {
            inicio,
            fim,
            inclusivo,
        },
        Padrao::Nome(d) => {
            let id = parser.novo_id();
            PadraoCaso::Valor(Expr {
                id,
                tipo: ExprK::Nome(d.nome),
                span: d.span,
            })
        }
        Padrao::Construtor {
            qualificador,
            nome,
            span_nome,
            campos,
            span,
        } if campos
            .iter()
            .all(|c| c.nome.is_none() && matches!(c.padrao, Padrao::Nome(_))) =>
        {
            let ligacoes = campos
                .into_iter()
                .map(|c| match c.padrao {
                    Padrao::Nome(d) => d,
                    _ => unreachable!(),
                })
                .collect();
            let span = if qualificador.is_some() {
                // o trecho antigo ia do qualificador até o nome
                Span {
                    inicio: span.inicio,
                    fim: span_nome.fim,
                }
            } else {
                span_nome
            };
            PadraoCaso::Variante {
                qualificador,
                nome,
                span,
                ligacoes,
            }
        }
        outro => PadraoCaso::Completo(outro),
    }
}
