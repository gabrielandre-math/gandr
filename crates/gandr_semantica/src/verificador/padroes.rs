//! Casamento de padrões no verificador: `escolha` com guardas, curinga, tipos,
//! tuplas, vetores, alternativas, intervalos, campos por nome e padrões
//! aninhados; `se var` e `enquanto var`; exaustividade dessas formas.

use super::poo::{mapa, subst};
use super::*;
use crate::tipos::RefClasse;

/// O que o compilador precisa saber de cada nó de um padrão completo
/// (guardado pelo início e fim do trecho do nó).
#[derive(Debug, Clone, PartialEq)]
pub enum InfoPadrao {
    /// Casa sempre (curinga, nome que recebe o valor, tipo que o valor já tem).
    Sempre,
    /// Casa se o valor não for nulo (nome sozinho em `se var`).
    NaoNulo,
    /// Compara com o literal (`==`).
    Igual,
    /// Testa o tipo (`texto t`, `Gato g`).
    Tipo(TesteTipo),
    /// Variante de enumeração: posição de cada campo do padrão na variante.
    Variante {
        classe: u32,
        variante: u32,
        campos: Vec<u16>,
        testar_classe: bool,
    },
    /// Registro ou objeto: nome de cada campo do padrão.
    Objeto {
        classe: u32,
        campos: Vec<Rc<str>>,
        testar_classe: bool,
    },
    /// Tupla; `testar`: o tipo do valor não garante que seja uma tupla desse tamanho.
    Tupla {
        testar: bool,
    },
    Vetor,
    Intervalo,
    Alternativas,
}

/// Chave de um nó de padrão nas tabelas da análise.
pub fn chave_padrao(p: &Padrao) -> (u32, u32) {
    let s = p.span();
    (s.inicio, s.fim)
}

impl<'c> Verificador<'c> {
    /// O `escolha` usa alguma forma nova de padrão (ou guarda)?
    pub(super) fn escolha_completa(casos: &[Caso]) -> bool {
        casos.iter().any(|c| {
            c.guarda.is_some()
                || c.padroes
                    .iter()
                    .any(|p| matches!(p, PadraoCaso::Completo(_)))
        })
    }

    /// `escolha` com padrões completos.
    pub(super) fn escolha_geral(
        &mut self,
        tv: &Tipo,
        casos: &[Caso],
        padrao: Option<&Bloco>,
        span: Span,
    ) {
        self.exigir_nivel(Nivel::Algoritmos2, span, "casamento de padrões");
        let tv = self.res(tv);
        let mut cobertura = Cobertura::default();
        let mut avisou = false;
        for caso in casos {
            if !avisou && (cobertura.tudo || self.faltam(&tv, &cobertura).is_none()) {
                let d = Diagnostico::aviso("W0104", "este caso nunca é alcançado")
                    .em(caso.span, "os casos anteriores já cobrem todos os valores")
                    .sugerindo("tire este caso ou mova-o para antes do caso que casa com tudo");
                self.erro(d);
                avisou = true;
            }
            let padroes: Vec<Padrao> = caso.padroes.iter().map(padrao_de_caso).collect();
            let erros_antes = self.contar_erros();
            let mut ligacoes: Vec<(Decl, Tipo)> = Vec::new();
            let multiplos = padroes.len() > 1;
            for p in &padroes {
                let mut lig = Vec::new();
                self.casar(p, &tv, &mut lig, false);
                if multiplos && !lig.is_empty() {
                    let d = Diagnostico::erro(
                        "E2037",
                        "um caso com vários padrões não pode dar nomes aos valores",
                    )
                    .em(lig[0].0.span, "nome num caso múltiplo")
                    .explicando(
                        "quando um dos padrões casa, os nomes dos outros ficariam sem valor",
                    )
                    .sugerindo("escreva um caso para cada padrão que dá nomes");
                    self.erro(d);
                } else {
                    ligacoes.extend(lig);
                }
            }
            self.abrir_escopo();
            for (d, t) in ligacoes {
                self.declarar(&d, t, true, true, false, None);
            }
            let com_erro = self.contar_erros() > erros_antes;
            if let Some(g) = &caso.guarda {
                self.condicao(g, "caso");
            } else if !com_erro {
                for p in &padroes {
                    self.cobrir(p, &mut cobertura);
                }
            }
            self.bloco(&caso.corpo);
            self.fechar_escopo();
        }
        match padrao {
            Some(b) => self.bloco(b),
            None => {
                let faltam = self.faltam(&tv, &cobertura);
                match faltam {
                    None => marcar_exaustivo(span),
                    Some(f) if !f.is_empty() => {
                        let d = Diagnostico::aviso(
                            "W0105",
                            format!("o `escolha` não cobre: {}", f.join(", ")),
                        )
                        .em(span, "valores sem caso")
                        .sugerindo(
                            "acrescente os casos que faltam, um `caso _:` ou um `padrão { }`",
                        );
                        self.erro(d);
                    }
                    Some(_) => {}
                }
            }
        }
    }

    /// `se var padrão = valor` e `enquanto var padrão = valor`: confere o
    /// padrão e declara os nomes (o escopo já está aberto).
    pub(super) fn casar_se_var(&mut self, padrao: &Padrao, valor: &Expr, span: Span, onde: &str) {
        self.exigir_nivel(Nivel::Algoritmos2, span, &format!("`{onde} var`"));
        let tv = self.valor(valor, None);
        let tv = self.res(&tv);
        let mut lig = Vec::new();
        self.casar(padrao, &tv, &mut lig, true);
        if self.irrefutavel(padrao) && !tv.eh_aberto() {
            let d = Diagnostico::aviso("W0110", format!("este `{onde} var` sempre casa"))
                .em(padrao.span(), format!("o valor é {tv} e nunca é nulo"))
                .explicando(format!(
                    "`{onde} var` serve para valores que podem não casar, como opcionais (`T?`) e variantes"
                ))
                .sugerindo("para só dar um nome ao valor, use `var`");
            self.erro(d);
        }
        for (d, t) in lig {
            self.declarar(&d, t, true, true, false, None);
        }
    }

    fn info(&mut self, p: &Padrao, i: InfoPadrao) {
        self.a.padroes_completos.insert(chave_padrao(p), i);
    }

    /// Confere o padrão contra o tipo do valor, guarda o que o compilador
    /// precisa e junta os nomes que o padrão declara.
    pub(super) fn casar(
        &mut self,
        p: &Padrao,
        t: &Tipo,
        lig: &mut Vec<(Decl, Tipo)>,
        nao_nulo: bool,
    ) {
        let t = self.res(t);
        match p {
            Padrao::Curinga(_) => self.info(p, InfoPadrao::Sempre),
            Padrao::Nome(d) => {
                if let Some((r, vi)) = self.variante_de(&t, None, &d.nome) {
                    let info = self.ctx.classes[r.id as usize].clone();
                    let v = &info.variantes[vi as usize];
                    if !v.campos.is_empty() {
                        let campos: Vec<&str> = v.campos.iter().map(|(n, _)| n.as_str()).collect();
                        let e = Diagnostico::erro(
                            "E2037",
                            format!("a variante `{}` tem campos", d.nome),
                        )
                        .em(d.span, "faltam os campos")
                        .sugerindo(format!(
                            "escreva `{}({})`",
                            d.nome,
                            campos.join(", ")
                        ));
                        self.erro(e);
                    }
                    self.info(
                        p,
                        InfoPadrao::Variante {
                            classe: info.global,
                            variante: vi,
                            campos: Vec::new(),
                            testar_classe: false,
                        },
                    );
                    return;
                }
                // `caso inteiro:`, `caso Gato:`: teste de tipo sem nome
                if !nao_nulo && self.nome_de_tipo(&d.nome) {
                    let tipo = TipoAst::Nome {
                        nome: d.nome.clone(),
                        argumentos: Vec::new(),
                        span: d.span,
                    };
                    self.casar_tipo(p, &tipo, None, &t, lig);
                    return;
                }
                if nao_nulo {
                    let inner = match &t {
                        Tipo::Opcional(x) => (**x).clone(),
                        t => t.clone(),
                    };
                    lig.push((d.clone(), inner));
                    let i = if matches!(t, Tipo::Opcional(_)) || t.eh_aberto() {
                        InfoPadrao::NaoNulo
                    } else {
                        InfoPadrao::Sempre
                    };
                    self.info(p, i);
                } else {
                    lig.push((d.clone(), t.clone()));
                    self.info(p, InfoPadrao::Sempre);
                }
            }
            Padrao::Valor(e) => self.casar_valor(p, e, &t),
            Padrao::Intervalo { inicio, fim, .. } => {
                let tb = sem_opcional(&t);
                self.caso_constante(inicio, &tb);
                self.caso_constante(fim, &tb);
                self.info(p, InfoPadrao::Intervalo);
            }
            Padrao::Tipo { tipo, decl, .. } => self.casar_tipo(p, tipo, decl.as_ref(), &t, lig),
            Padrao::Construtor {
                qualificador,
                nome,
                span_nome,
                campos,
                ..
            } => self.casar_construtor(
                p,
                qualificador.as_deref(),
                nome,
                *span_nome,
                campos,
                &t,
                lig,
            ),
            Padrao::Tupla(itens, span) => {
                let testar = t.eh_aberto() || matches!(t, Tipo::Opcional(_));
                let tipos: Vec<Tipo> = match sem_opcional(&t) {
                    Tipo::Tupla(ts) if ts.len() == itens.len() => ts,
                    Tipo::Tupla(ts) => {
                        let d = Diagnostico::erro(
                            "E2037",
                            format!(
                                "a tupla tem {} elementos, mas o padrão tem {}",
                                ts.len(),
                                itens.len()
                            ),
                        )
                        .em(*span, "quantidade de elementos");
                        self.erro(d);
                        vec![Tipo::Erro; itens.len()]
                    }
                    t if t.eh_aberto() => vec![Tipo::Qualquer; itens.len()],
                    t => {
                        self.padrao_incompativel(*span, "uma tupla", &t);
                        vec![Tipo::Erro; itens.len()]
                    }
                };
                self.info(p, InfoPadrao::Tupla { testar });
                for (sub, ts) in itens.iter().zip(tipos.iter()) {
                    self.casar(sub, ts, lig, false);
                }
            }
            Padrao::Vetor { itens, resto, span } => {
                let elem = match &t {
                    Tipo::Vetor(e) => (**e).clone(),
                    t if t.eh_aberto() => Tipo::Qualquer,
                    t => {
                        self.padrao_incompativel(*span, "um vetor", t);
                        Tipo::Erro
                    }
                };
                self.info(p, InfoPadrao::Vetor);
                for sub in itens {
                    self.casar(sub, &elem, lig, false);
                }
                if let Some(RestoPadrao { decl: Some(d), .. }) = resto {
                    lig.push((d.clone(), Tipo::vetor(elem)));
                }
            }
            Padrao::Alternativas(opcoes, _) => {
                self.info(p, InfoPadrao::Alternativas);
                for o in opcoes {
                    let mut sub = Vec::new();
                    self.casar(o, &t, &mut sub, false);
                    if let Some((d, _)) = sub.first() {
                        let e = Diagnostico::erro(
                            "E2037",
                            "padrões alternativos (com `|`) não podem dar nomes aos valores",
                        )
                        .em(d.span, "nome dentro de uma alternativa")
                        .explicando("quando outra alternativa casa, este nome ficaria sem valor")
                        .sugerindo(
                            "use `_` no lugar do nome, ou escreva um caso para cada alternativa",
                        );
                        self.erro(e);
                    }
                }
            }
        }
    }

    fn contar_erros(&self) -> usize {
        self.a.diagnosticos.iter().filter(|d| d.eh_erro()).count()
    }

    /// O nome é de um tipo simples ou de uma classe?
    fn nome_de_tipo(&self, nome: &str) -> bool {
        const SIMPLES: &[&str] = &[
            "inteiro",
            "real",
            "texto",
            "logico",
            "caractere",
            "vetor",
            "dicionario",
            "tupla",
            "conjunto",
            "funcao",
        ];
        SIMPLES.contains(&sem_acentos(nome).as_str()) || self.classe_por_nome(nome).is_some()
    }

    fn padrao_incompativel(&mut self, span: Span, forma: &str, t: &Tipo) {
        let d = Diagnostico::erro("E2037", format!("o padrão é {forma}, mas o valor é {t}"))
            .em(span, format!("o valor aqui é {t}"));
        self.erro(d);
    }

    fn casar_valor(&mut self, p: &Padrao, e: &Expr, t: &Tipo) {
        // `Cor.Azul`: variante sem campos de uma enumeração
        if let ExprK::Membro { objeto, nome, .. } = &e.tipo {
            if let ExprK::Nome(q) = &objeto.tipo {
                if let Some((r, vi)) = self.variante_de(t, Some(q), nome) {
                    let g = self.ctx.classes[r.id as usize].global;
                    self.globais_usadas.insert(g);
                    self.info(
                        p,
                        InfoPadrao::Variante {
                            classe: g,
                            variante: vi,
                            campos: Vec::new(),
                            testar_classe: t.eh_aberto(),
                        },
                    );
                    return;
                }
            }
        }
        if let ExprK::Nulo = e.tipo {
            if !matches!(t, Tipo::Opcional(_) | Tipo::Nulo) && !t.eh_aberto() {
                let d = Diagnostico::erro("E2037", format!("o valor é {t} e nunca é nulo"))
                    .em(e.span, "este caso nunca casa")
                    .explicando("só valores opcionais (`T?`) podem ser nulos");
                self.erro(d);
            }
            self.valor(e, None);
            self.info(p, InfoPadrao::Igual);
            return;
        }
        let tb = sem_opcional(t);
        self.caso_constante(e, &tb);
        self.info(p, InfoPadrao::Igual);
    }

    fn casar_tipo(
        &mut self,
        p: &Padrao,
        tipo: &TipoAst,
        decl: Option<&Decl>,
        t: &Tipo,
        lig: &mut Vec<(Decl, Tipo)>,
    ) {
        // `Círculo c`: variante da enumeração do valor
        if let TipoAst::Nome { nome, .. } = tipo {
            if self.classe_por_nome(nome).is_none() {
                if let Some((r, vi)) = self.variante_de(t, None, nome) {
                    let g = self.ctx.classes[r.id as usize].global;
                    self.info(
                        p,
                        InfoPadrao::Variante {
                            classe: g,
                            variante: vi,
                            campos: Vec::new(),
                            testar_classe: false,
                        },
                    );
                    if let Some(d) = decl {
                        lig.push((d.clone(), t.clone()));
                    }
                    return;
                }
            }
        }
        let Some((teste, tt)) = self.teste_de_tipo(tipo) else {
            self.info(p, InfoPadrao::Sempre);
            if let Some(d) = decl {
                lig.push((d.clone(), Tipo::Erro));
            }
            return;
        };
        let base = sem_opcional(t);
        let ja_e = match (&teste, &base) {
            (TesteTipo::Classe(_), Tipo::Objeto(r)) => match &tt {
                Tipo::Objeto(alvo) => self.ctx.converter(r, alvo.id).is_some(),
                _ => false,
            },
            (TesteTipo::Primitivo(_), b) => !b.eh_aberto() && *b == tt,
            _ => false,
        };
        if ja_e && !matches!(t, Tipo::Opcional(_)) {
            self.info(p, InfoPadrao::Sempre);
        } else if ja_e {
            self.info(p, InfoPadrao::NaoNulo);
        } else {
            self.info(p, InfoPadrao::Tipo(teste));
        }
        if let Some(d) = decl {
            let tipo_nome = if ja_e { base } else { tt };
            lig.push((d.clone(), tipo_nome));
        }
    }

    /// `Nome(campos)`: variante, registro ou objeto.
    #[allow(clippy::too_many_arguments)]
    fn casar_construtor(
        &mut self,
        p: &Padrao,
        qualificador: Option<&str>,
        nome: &str,
        span_nome: Span,
        campos: &[CampoPadrao],
        t: &Tipo,
        lig: &mut Vec<(Decl, Tipo)>,
    ) {
        let base = sem_opcional(t);
        // variante de enumeração
        if let Some((r, vi)) = self.variante_de(&base, qualificador, nome) {
            let info = self.ctx.classes[r.id as usize].clone();
            self.globais_usadas.insert(info.global);
            let m = mapa(&info.genericos, &r.args);
            let v = info.variantes[vi as usize].clone();
            let lista: Vec<(String, Tipo)> = v
                .campos
                .iter()
                .map(|(n, tc)| (n.clone(), subst(tc, &m)))
                .collect();
            let posicoes = self.posicoes_campos(nome, span_nome, &lista, campos, true);
            let testar =
                !matches!(&base, Tipo::Objeto(b) if b.id == r.id) || matches!(t, Tipo::Opcional(_));
            self.info(
                p,
                InfoPadrao::Variante {
                    classe: info.global,
                    variante: vi,
                    campos: posicoes.iter().map(|x| x.unwrap_or(0) as u16).collect(),
                    testar_classe: testar,
                },
            );
            for (c, pos) in campos.iter().zip(posicoes) {
                let tc = pos.map(|k| lista[k].1.clone()).unwrap_or(Tipo::Erro);
                self.casar(&c.padrao, &tc, lig, false);
            }
            return;
        }
        // registro ou classe pelo nome
        let nome_classe = match qualificador {
            Some(q) => format!("{q}.{nome}"),
            None => nome.to_string(),
        };
        if let Some(c) = self.classe_por_nome(&nome_classe) {
            let info = self.ctx.classes[c as usize].clone();
            if info.tipo == TipoClasse::Enumeracao {
                let d = Diagnostico::erro(
                    "E2037",
                    format!("`{nome}` é uma enumeração; o padrão usa uma das variantes dela"),
                )
                .em(span_nome, "enumeração")
                .sugerindo(format!(
                    "por exemplo `{nome}.{}(...)`",
                    info.variantes
                        .first()
                        .map(|v| v.nome.as_str())
                        .unwrap_or("Variante")
                ));
                self.erro(d);
                self.info(p, InfoPadrao::Sempre);
                return;
            }
            self.globais_usadas.insert(info.global);
            let (m, args) = self.instanciar_classe(c);
            let tipo_classe = Tipo::Objeto(RefClasse {
                id: c,
                nome: info.nome.as_str().into(),
                args,
            });
            // o valor precisa poder ser deste tipo
            let testar = match &base {
                Tipo::Objeto(r) if r.id == c => {
                    self.unificar(&base, &tipo_classe);
                    matches!(t, Tipo::Opcional(_))
                }
                Tipo::Objeto(r) if self.ctx.eh_subtipo(c, r.id) => true,
                b if b.eh_aberto() => true,
                b => {
                    self.padrao_incompativel(span_nome, &format!("um `{}`", info.nome), b);
                    true
                }
            };
            let lista: Vec<(String, Tipo)> = info
                .campos
                .iter()
                .map(|f| (f.nome.clone(), subst(&f.tipo, &m)))
                .collect();
            let posicional = info.tipo == TipoClasse::Registro;
            let posicoes = self.posicoes_campos(nome, span_nome, &lista, campos, posicional);
            self.info(
                p,
                InfoPadrao::Objeto {
                    classe: info.global,
                    campos: posicoes
                        .iter()
                        .map(|x| Rc::from(x.map(|k| lista[k].0.as_str()).unwrap_or("")))
                        .collect(),
                    testar_classe: testar,
                },
            );
            for (cp, pos) in campos.iter().zip(posicoes) {
                let tc = pos.map(|k| lista[k].1.clone()).unwrap_or(Tipo::Erro);
                self.casar(&cp.padrao, &tc, lig, false);
            }
            return;
        }
        // nome desconhecido
        let mut d = Diagnostico::erro(
            "E2037",
            format!("`{nome}` não é variante, registro nem classe"),
        )
        .em(span_nome, "padrão desconhecido");
        if let Tipo::Objeto(r) = &base {
            let info = &self.ctx.classes[r.id as usize];
            if info.tipo == TipoClasse::Enumeracao {
                let opcoes: Vec<&str> = info.variantes.iter().map(|v| v.nome.as_str()).collect();
                if let Some(s) = mais_parecido(nome, opcoes.iter().copied()) {
                    d = d.sugerindo(format!("você quis dizer `{s}`?"));
                } else {
                    d = d.com_nota(format!(
                        "variantes de `{}`: {}",
                        info.nome,
                        opcoes.join(", ")
                    ));
                }
            }
        }
        self.erro(d);
        self.info(p, InfoPadrao::Sempre);
        for c in campos {
            self.casar(&c.padrao, &Tipo::Erro, lig, false);
        }
    }

    /// Para cada campo do padrão, a posição dele na lista de campos do tipo.
    fn posicoes_campos(
        &mut self,
        nome: &str,
        span_nome: Span,
        lista: &[(String, Tipo)],
        campos: &[CampoPadrao],
        posicional: bool,
    ) -> Vec<Option<usize>> {
        let por_nome = campos.iter().any(|c| c.nome.is_some());
        let nomes: Vec<&str> = lista.iter().map(|(n, _)| n.as_str()).collect();
        if !por_nome {
            if !posicional && !campos.is_empty() {
                let d = Diagnostico::erro(
                    "E2037",
                    format!("os campos de `{nome}` são casados pelo nome"),
                )
                .em(span_nome, "campos sem nome")
                .sugerindo(format!(
                    "escreva `{nome}({}: ...)`",
                    nomes.first().copied().unwrap_or("campo")
                ));
                self.erro(d);
                return vec![None; campos.len()];
            }
            if campos.len() != lista.len() {
                let d = Diagnostico::erro(
                    "E2037",
                    format!(
                        "`{nome}` tem {} campo(s), mas o padrão dá {}",
                        lista.len(),
                        campos.len()
                    ),
                )
                .em(span_nome, "quantidade de campos")
                .sugerindo(format!(
                    "escreva `{nome}({})` ou dê os campos pelo nome: `{nome}({}: ...)`",
                    nomes.join(", "),
                    nomes.first().copied().unwrap_or("campo")
                ));
                self.erro(d);
                return (0..campos.len())
                    .map(|k| if k < lista.len() { Some(k) } else { None })
                    .collect();
            }
            return (0..campos.len()).map(Some).collect();
        }
        let mut v = Vec::new();
        let mut vistos: Vec<usize> = Vec::new();
        for c in campos {
            let Some((n, s)) = &c.nome else {
                let d = Diagnostico::erro(
                    "E2037",
                    "depois de um campo com nome, os outros também precisam de nome",
                )
                .em(c.padrao.span(), "campo sem nome")
                .sugerindo(format!(
                    "escreva `campo: padrão`; os campos de `{nome}` são {}",
                    nomes.join(", ")
                ));
                self.erro(d);
                v.push(None);
                continue;
            };
            match nomes.iter().position(|x| x == n) {
                Some(k) => {
                    if vistos.contains(&k) {
                        let d =
                            Diagnostico::erro("E2037", format!("o campo `{n}` aparece duas vezes"))
                                .em(*s, "campo repetido");
                        self.erro(d);
                    }
                    vistos.push(k);
                    v.push(Some(k));
                }
                None => {
                    let mut d =
                        Diagnostico::erro("E2037", format!("`{nome}` não tem o campo `{n}`"))
                            .em(*s, "campo desconhecido");
                    if let Some(x) = mais_parecido(n, nomes.iter().copied()) {
                        d = d.sugerindo(format!("você quis dizer `{x}`?"));
                    } else {
                        d = d.com_nota(format!("campos de `{nome}`: {}", nomes.join(", ")));
                    }
                    self.erro(d);
                    v.push(None);
                }
            }
        }
        v
    }

    /// `x é Variante` (ou `x é Enumeração.Variante`): guarda o teste e diz se era isso.
    pub(super) fn eh_variante(&mut self, e: &Expr, tv: &Tipo, tipo: &TipoAst) -> bool {
        let tv = self.res(tv);
        let Some((r, vi)) = self.variante_do_tipo(&tv, tipo) else {
            return false;
        };
        let g = self.ctx.classes[r.id as usize].global;
        self.globais_usadas.insert(g);
        let testar = !matches!(&tv, Tipo::Objeto(b) if b.id == r.id);
        self.a.eh_variante.insert(e.id, (g, vi, testar));
        true
    }

    /// A variante que o tipo do `é` nomeia, se o nome não for de um tipo.
    fn variante_do_tipo(&mut self, tv: &Tipo, tipo: &TipoAst) -> Option<(RefClasse, u32)> {
        let TipoAst::Nome {
            nome, argumentos, ..
        } = tipo
        else {
            return None;
        };
        if !argumentos.is_empty() || self.nome_de_tipo(nome) {
            return None;
        }
        match nome.rsplit_once('.') {
            Some((q, v)) => self.variante_de(tv, Some(q), v),
            None => self.variante_de(tv, None, nome),
        }
    }

    /// Depois de `se x é Variante`, `x` continua com o tipo da enumeração, mas
    /// os campos da variante passam a poder ser lidos (`x.raio`).
    pub(super) fn estreitar_variante(&mut self, nome: &str, atual: &Tipo, tipo: &TipoAst) -> bool {
        let Some((r, vi)) = self.variante_do_tipo(atual, tipo) else {
            return false;
        };
        let len = self.estreitos.len();
        self.estreitos_variante.retain(|(i, ..)| *i < len);
        self.estreitos
            .push((nome.to_string(), Tipo::Objeto(r.clone())));
        self.estreitos_variante
            .push((len, nome.to_string(), r.id, vi));
        true
    }

    /// `x.campo` com `x` estreitado para uma variante que tem esse campo.
    pub(super) fn campo_estreitado(
        &mut self,
        r: &RefClasse,
        objeto: &Expr,
        campo: &str,
        span: Span,
    ) -> Option<Tipo> {
        let ExprK::Nome(n) = &objeto.tipo else {
            return None;
        };
        let i = self.estreitos.iter().rposition(|(x, _)| x == n)?;
        let &(_, _, c, vi) = self
            .estreitos_variante
            .iter()
            .rev()
            .find(|(j, x, ..)| *j == i && x == n)?;
        if c != r.id {
            return None;
        }
        let info = self.ctx.classes[c as usize].clone();
        let v = &info.variantes[vi as usize];
        let Some(k) = v.campos.iter().position(|(x, _)| x == campo) else {
            let nomes: Vec<&str> = v.campos.iter().map(|(x, _)| x.as_str()).collect();
            let mut d = Diagnostico::erro(
                "E2009",
                format!("a variante `{}` não tem o campo `{campo}`", v.nome),
            )
            .em(span, "campo desconhecido");
            d = if nomes.is_empty() {
                d.com_nota(format!("a variante `{}` não tem campos", v.nome))
            } else {
                d.com_nota(format!("campos de `{}`: {}", v.nome, nomes.join(", ")))
            };
            self.erro(d);
            return Some(Tipo::Erro);
        };
        let m = mapa(&info.genericos, &r.args);
        self.a.campos_variante.insert(objeto.id, k as u16);
        Some(subst(&v.campos[k].1, &m))
    }

    /// A enumeração (do tipo `t`, ou nomeada por `qualificador`) tem a variante `nome`?
    fn variante_de(
        &mut self,
        t: &Tipo,
        qualificador: Option<&str>,
        nome: &str,
    ) -> Option<(RefClasse, u32)> {
        let r = match qualificador {
            Some(q) => {
                let c = self.classe_por_nome(q)?;
                if self.ctx.classes[c as usize].tipo != TipoClasse::Enumeracao {
                    return None;
                }
                match sem_opcional(t) {
                    Tipo::Objeto(r) if r.id == c => r,
                    _ => {
                        let (_, args) = self.instanciar_classe(c);
                        RefClasse {
                            id: c,
                            nome: self.ctx.classes[c as usize].nome.as_str().into(),
                            args,
                        }
                    }
                }
            }
            None => match sem_opcional(t) {
                Tipo::Objeto(r)
                    if self.ctx.classes[r.id as usize].tipo == TipoClasse::Enumeracao =>
                {
                    r
                }
                _ => return None,
            },
        };
        let vi = self.ctx.classes[r.id as usize]
            .variantes
            .iter()
            .position(|v| v.nome == nome)?;
        Some((r, vi as u32))
    }

    /// O padrão casa com qualquer valor do tipo conferido?
    pub(super) fn irrefutavel(&self, p: &Padrao) -> bool {
        let info = self.a.padroes_completos.get(&chave_padrao(p));
        match p {
            Padrao::Curinga(_) => true,
            Padrao::Nome(_) | Padrao::Tipo { .. } => info == Some(&InfoPadrao::Sempre),
            Padrao::Tupla(itens, _) => {
                info == Some(&InfoPadrao::Tupla { testar: false })
                    && itens.iter().all(|x| self.irrefutavel(x))
            }
            Padrao::Construtor { campos, .. } => {
                matches!(
                    info,
                    Some(InfoPadrao::Objeto {
                        testar_classe: false,
                        ..
                    })
                ) && campos.iter().all(|c| self.irrefutavel(&c.padrao))
            }
            Padrao::Alternativas(v, _) => v.iter().any(|x| self.irrefutavel(x)),
            Padrao::Valor(_) | Padrao::Vetor { .. } | Padrao::Intervalo { .. } => false,
        }
    }

    /// Junta o que um padrão sem guarda cobre.
    fn cobrir(&self, p: &Padrao, c: &mut Cobertura) {
        if self.irrefutavel(p) {
            c.tudo = true;
            return;
        }
        match p {
            Padrao::Alternativas(v, _) => {
                for x in v {
                    self.cobrir(x, c);
                }
            }
            _ if self.a.padroes_completos.get(&chave_padrao(p)) == Some(&InfoPadrao::NaoNulo) => {
                c.valores = true;
            }
            Padrao::Valor(e) => match (&e.tipo, self.a.padroes_completos.get(&chave_padrao(p))) {
                (ExprK::Logico(b), _) => c.logicos.push(*b),
                (ExprK::Nulo, _) => c.nulo = true,
                (_, Some(InfoPadrao::Variante { variante, .. })) => c.variantes.push(*variante),
                _ => {}
            },
            Padrao::Nome(_) | Padrao::Tipo { .. } | Padrao::Construtor { .. } => {
                if let Some(InfoPadrao::Variante { variante, .. }) =
                    self.a.padroes_completos.get(&chave_padrao(p))
                {
                    let campos_livres = match p {
                        Padrao::Construtor { campos, .. } => {
                            campos.iter().all(|x| self.irrefutavel(&x.padrao))
                        }
                        _ => true,
                    };
                    if campos_livres {
                        c.variantes.push(*variante);
                    }
                }
            }
            Padrao::Vetor { itens, resto, .. } if itens.iter().all(|x| self.irrefutavel(x)) => {
                match resto {
                    Some(_) => {
                        c.vetor_minimo =
                            Some(c.vetor_minimo.map_or(itens.len(), |m| m.min(itens.len())))
                    }
                    None => c.vetor_tamanhos.push(itens.len()),
                }
            }
            _ => {}
        }
    }

    /// O que falta cobrir: `None` se o `escolha` é exaustivo; uma lista
    /// vazia quando não dá para dizer o que falta (números, textos...).
    fn faltam(&self, t: &Tipo, c: &Cobertura) -> Option<Vec<String>> {
        if c.tudo {
            return None;
        }
        let opcional = matches!(t, Tipo::Opcional(_));
        let mut faltam = Vec::new();
        if opcional && !c.nulo {
            faltam.push("nulo".to_string());
        }
        if c.valores {
            return if faltam.is_empty() {
                None
            } else {
                Some(faltam)
            };
        }
        match sem_opcional(t) {
            Tipo::Objeto(r) if self.ctx.classes[r.id as usize].tipo == TipoClasse::Enumeracao => {
                for (i, v) in self.ctx.classes[r.id as usize].variantes.iter().enumerate() {
                    if !c.variantes.contains(&(i as u32)) {
                        faltam.push(v.nome.clone());
                    }
                }
            }
            Tipo::Logico => {
                for (b, n) in [(true, "verdadeiro"), (false, "falso")] {
                    if !c.logicos.contains(&b) {
                        faltam.push(n.to_string());
                    }
                }
            }
            Tipo::Vetor(_) => match c.vetor_minimo {
                Some(m) => {
                    let sem: Vec<usize> =
                        (0..m).filter(|k| !c.vetor_tamanhos.contains(k)).collect();
                    for k in sem {
                        faltam.push(format!("vetores com {k} elemento(s)"));
                    }
                }
                None => {
                    let maior = c.vetor_tamanhos.iter().max().map_or(0, |m| m + 1);
                    for k in 0..maior {
                        if !c.vetor_tamanhos.contains(&k) {
                            faltam.push(format!("vetores com {k} elemento(s)"));
                        }
                    }
                    faltam.push(format!("vetores com {maior} ou mais elementos"));
                }
            },
            _ => return Some(Vec::new()),
        }
        if faltam.is_empty() {
            None
        } else {
            Some(faltam)
        }
    }
}

/// O que os casos já vistos de um `escolha` cobrem.
#[derive(Default)]
struct Cobertura {
    tudo: bool,
    nulo: bool,
    /// Todos os valores não nulos (`caso texto t:` sobre um `texto?`).
    valores: bool,
    logicos: Vec<bool>,
    variantes: Vec<u32>,
    vetor_tamanhos: Vec<usize>,
    vetor_minimo: Option<usize>,
}

fn sem_opcional(t: &Tipo) -> Tipo {
    match t {
        Tipo::Opcional(x) => (**x).clone(),
        t => t.clone(),
    }
}

/// O padrão de um caso como padrão completo (as formas simples antigas viram
/// as formas novas equivalentes).
pub fn padrao_de_caso(p: &PadraoCaso) -> Padrao {
    match p {
        PadraoCaso::Completo(p) => p.clone(),
        PadraoCaso::Valor(e) => match &e.tipo {
            ExprK::Nome(n) if n == "_" => Padrao::Curinga(e.span),
            ExprK::Nome(n) => Padrao::Nome(Decl {
                id: e.id,
                nome: n.clone(),
                span: e.span,
            }),
            _ => Padrao::Valor(e.clone()),
        },
        PadraoCaso::Intervalo {
            inicio,
            fim,
            inclusivo,
        } => Padrao::Intervalo {
            inicio: inicio.clone(),
            fim: fim.clone(),
            inclusivo: *inclusivo,
            span: inicio.span.juntar(fim.span),
        },
        PadraoCaso::Variante {
            qualificador,
            nome,
            span,
            ligacoes,
        } => {
            let span_nome = match qualificador {
                Some(_) => Span {
                    inicio: span.fim - nome.len() as u32,
                    fim: span.fim,
                },
                None => *span,
            };
            let fim = ligacoes.last().map(|d| d.span.fim + 1).unwrap_or(span.fim);
            Padrao::Construtor {
                qualificador: qualificador.clone(),
                nome: nome.clone(),
                span_nome,
                campos: ligacoes
                    .iter()
                    .map(|d| CampoPadrao {
                        nome: None,
                        padrao: if d.nome == "_" {
                            Padrao::Curinga(d.span)
                        } else {
                            Padrao::Nome(d.clone())
                        },
                    })
                    .collect(),
                span: Span {
                    inicio: span.inicio,
                    fim,
                },
            }
        }
    }
}
