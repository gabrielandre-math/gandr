//! Compilação do casamento de padrões: `escolha` com padrões completos,
//! `se var` e `enquanto var`.

use super::*;
use gandr_semantica::{chave_padrao, padrao_de_caso, InfoPadrao, TesteTipo};

/// Um passo do caminho que leva do valor casado até uma parte dele.
#[derive(Clone)]
enum Passo {
    Campo(u16),
    Tupla(u32),
    Elemento(i32),
    Nome(Rc<str>),
}

impl<'a> Compilador<'a> {
    /// O `escolha` foi conferido como casamento de padrões completo?
    pub(crate) fn escolha_completa(&self, casos: &[Caso]) -> bool {
        casos.iter().flat_map(|c| c.padroes.iter()).any(|p| {
            self.a
                .padroes_completos
                .contains_key(&chave_padrao(&padrao_de_caso(p)))
        })
    }

    pub(crate) fn escolha_geral(&mut self, valor: &Expr, casos: &[Caso], padrao: Option<&Bloco>) {
        let t = self.novo_slot("(escolha)");
        self.expr(valor);
        self.emitir(Op::GuardaLocal(t), valor.span);
        let mut fins = Vec::new();
        for c in casos {
            let padroes: Vec<Padrao> = c.padroes.iter().map(padrao_de_caso).collect();
            let mut para_corpo = Vec::new();
            for p in &padroes {
                self.testar_padrao(p, t, &mut Vec::new());
                para_corpo.push(self.emitir(Op::PuloSeVerdadeiro(0), c.span));
            }
            let proximo = self.emitir(Op::Pulo(0), c.span);
            for p in para_corpo {
                self.remendar(p);
            }
            let marca = self.f().abertos.len();
            if let [p] = padroes.as_slice() {
                self.ligar_padrao(p, t, &mut Vec::new());
            }
            let falhou = c.guarda.as_ref().map(|g| {
                self.expr(g);
                self.emitir(Op::PuloSeFalso(0), g.span)
            });
            self.bloco(&c.corpo);
            self.morrer_desde(marca);
            fins.push(self.emitir(Op::Pulo(0), c.span));
            self.remendar(proximo);
            if let Some(f) = falhou {
                self.remendar(f);
            }
        }
        if let Some(p) = padrao {
            self.bloco(p);
        }
        for f in fins {
            self.remendar(f);
        }
    }

    /// `se var padrão = valor { } senão ...`
    pub(crate) fn se_var(
        &mut self,
        padrao: &Padrao,
        valor: &Expr,
        entao: &Bloco,
        senao: Option<&Instr>,
    ) {
        let marca = self.f().abertos.len();
        let t = self.novo_slot("(se var)");
        self.expr(valor);
        self.emitir(Op::GuardaLocal(t), valor.span);
        self.testar_padrao(padrao, t, &mut Vec::new());
        let pf = self.emitir(Op::PuloSeFalso(0), padrao.span());
        self.ligar_padrao(padrao, t, &mut Vec::new());
        self.bloco(entao);
        self.morrer_desde(marca);
        match senao {
            Some(s) => {
                let fim = self.emitir(Op::Pulo(0), s.span);
                self.remendar(pf);
                self.instrucao(s);
                self.remendar(fim);
            }
            None => self.remendar(pf),
        }
    }

    /// `enquanto var padrão = valor { }`
    pub(crate) fn enquanto_var(
        &mut self,
        padrao: &Padrao,
        valor: &Expr,
        corpo: &Bloco,
        rotulo: &Option<Rotulo>,
        span: Span,
    ) {
        let t = self.novo_slot("(enquanto var)");
        let inicio = self.aqui();
        let marca = self.f().abertos.len();
        self.expr(valor);
        self.emitir(Op::GuardaLocal(t), valor.span);
        self.testar_padrao(padrao, t, &mut Vec::new());
        let pf = self.emitir(Op::PuloSeFalso(0), padrao.span());
        self.ligar_padrao(padrao, t, &mut Vec::new());
        self.abrir_laco(rotulo);
        self.bloco(corpo);
        self.morrer_desde(marca);
        self.emitir(Op::Pulo(inicio as u32), span);
        self.remendar(pf);
        self.fechar_laco(inicio);
    }

    /// `pegue (erro: A | B)`: com o teste de `A` na pilha, junta os das outras classes.
    pub(crate) fn pegue_outras_classes(&mut self, p: &Pegue, tmp: u16) {
        let Some(outras) = self.a.pegues_extra.get(&p.span.inicio) else {
            return;
        };
        let mut acertos = Vec::new();
        for &g in outras {
            acertos.push(self.emitir(Op::PuloSeVerdadeiroMantem(0), p.span));
            self.emitir(Op::CarregaLocal(tmp), p.span);
            self.emitir(Op::EClasse(g), p.span);
        }
        for a in acertos {
            self.remendar(a);
        }
    }

    /// `x é Variante`.
    pub(crate) fn eh_variante(&mut self, e: &Expr, valor: &Expr, negado: bool) {
        let span = e.span;
        let (g, vi, testar) = self.a.eh_variante[&e.id];
        self.expr(valor);
        if testar {
            let t = self.novo_slot("(é)");
            self.emitir(Op::GuardaLocal(t), span);
            self.emitir(Op::CarregaLocal(t), span);
            self.emitir(Op::EClasse(g), span);
            let fim = self.emitir(Op::PuloSeFalsoMantem(0), span);
            self.emitir(Op::CarregaLocal(t), span);
            self.emitir(Op::TestaVariante(vi as u16), span);
            self.remendar(fim);
        } else {
            self.emitir(Op::TestaVariante(vi as u16), span);
        }
        if negado {
            self.emitir(Op::Nao, span);
        }
    }

    fn info_padrao(&self, p: &Padrao) -> InfoPadrao {
        self.a
            .padroes_completos
            .get(&chave_padrao(p))
            .cloned()
            .unwrap_or(InfoPadrao::Sempre)
    }

    /// Põe na pilha a parte do valor indicada pelo caminho.
    fn carregar_parte(&mut self, t: u16, caminho: &[Passo], span: Span) {
        self.emitir(Op::CarregaLocal(t), span);
        for passo in caminho {
            match passo {
                Passo::Campo(k) => {
                    self.emitir(Op::CampoObjeto(*k), span);
                }
                Passo::Tupla(i) => {
                    self.emitir(Op::CampoTupla(*i), span);
                }
                Passo::Elemento(i) => {
                    self.emitir(Op::ElementoSeq(*i), span);
                }
                Passo::Nome(n) => self.obtem_nome(n, span),
            }
        }
    }

    /// O padrão sempre casa (não precisa de teste)?
    fn sem_teste(&self, p: &Padrao) -> bool {
        match self.info_padrao(p) {
            InfoPadrao::Sempre => true,
            InfoPadrao::Tupla { testar: false } => match p {
                Padrao::Tupla(itens, _) => itens.iter().all(|x| self.sem_teste(x)),
                _ => false,
            },
            _ => false,
        }
    }

    /// Emite o teste do padrão: deixa um lógico na pilha.
    fn testar_padrao(&mut self, p: &Padrao, t: u16, caminho: &mut Vec<Passo>) {
        let span = p.span();
        // cada teste parcial deixa um lógico; um falso pula direto para o fim
        let mut saidas = Vec::new();
        let mut algum = false;
        macro_rules! proximo {
            () => {
                if algum {
                    saidas.push(self.emitir(Op::PuloSeFalsoMantem(0), span));
                }
                #[allow(unused_assignments)]
                {
                    algum = true;
                }
            };
        }
        match (self.info_padrao(p), p) {
            (InfoPadrao::Sempre, _) => {}
            (InfoPadrao::NaoNulo, _) => {
                proximo!();
                self.carregar_parte(t, caminho, span);
                self.emitir(Op::EhTipo(9), span);
                self.emitir(Op::Nao, span);
            }
            (InfoPadrao::Igual, Padrao::Valor(e)) => {
                proximo!();
                self.carregar_parte(t, caminho, span);
                self.expr(e);
                self.emitir(Op::Igual, span);
            }
            (
                InfoPadrao::Intervalo,
                Padrao::Intervalo {
                    inicio,
                    fim,
                    inclusivo,
                    ..
                },
            ) => {
                proximo!();
                self.carregar_parte(t, caminho, span);
                self.emitir(Op::EhTipo(9), span);
                self.emitir(Op::Nao, span);
                proximo!();
                self.carregar_parte(t, caminho, span);
                self.expr(inicio);
                self.expr(fim);
                self.emitir(
                    if *inclusivo {
                        Op::EntreInclusivo
                    } else {
                        Op::EntreExclusivo
                    },
                    span,
                );
            }
            (InfoPadrao::Tipo(teste), _) => {
                proximo!();
                self.carregar_parte(t, caminho, span);
                match teste {
                    TesteTipo::Classe(g) => self.emitir(Op::EClasse(g), span),
                    TesteTipo::Primitivo(k) => self.emitir(Op::EhTipo(k), span),
                };
            }
            (
                InfoPadrao::Variante {
                    classe,
                    variante,
                    campos,
                    testar_classe,
                },
                _,
            ) => {
                if testar_classe {
                    proximo!();
                    self.carregar_parte(t, caminho, span);
                    self.emitir(Op::EClasse(classe), span);
                }
                proximo!();
                self.carregar_parte(t, caminho, span);
                self.emitir(Op::TestaVariante(variante as u16), span);
                for (sub, k) in subpadroes(p).into_iter().zip(campos) {
                    if self.sem_teste(sub) {
                        continue;
                    }
                    proximo!();
                    caminho.push(Passo::Campo(k));
                    self.testar_padrao(sub, t, caminho);
                    caminho.pop();
                }
            }
            (
                InfoPadrao::Objeto {
                    classe,
                    campos,
                    testar_classe,
                },
                _,
            ) => {
                if testar_classe {
                    proximo!();
                    self.carregar_parte(t, caminho, span);
                    self.emitir(Op::EClasse(classe), span);
                }
                for (sub, nome) in subpadroes(p).into_iter().zip(campos) {
                    if self.sem_teste(sub) {
                        continue;
                    }
                    proximo!();
                    caminho.push(Passo::Nome(nome));
                    self.testar_padrao(sub, t, caminho);
                    caminho.pop();
                }
            }
            (InfoPadrao::Tupla { testar }, Padrao::Tupla(itens, _)) => {
                if testar {
                    proximo!();
                    self.carregar_parte(t, caminho, span);
                    self.emitir(Op::TestaTamanho(itens.len() as u32, 2), span);
                }
                for (i, sub) in itens.iter().enumerate() {
                    if self.sem_teste(sub) {
                        continue;
                    }
                    proximo!();
                    caminho.push(Passo::Tupla(i as u32));
                    self.testar_padrao(sub, t, caminho);
                    caminho.pop();
                }
            }
            (InfoPadrao::Vetor, Padrao::Vetor { itens, resto, .. }) => {
                proximo!();
                self.carregar_parte(t, caminho, span);
                let tipo = if resto.is_some() { 1 } else { 0 };
                let n_fixos = itens.len();
                self.emitir(Op::TestaTamanho(n_fixos as u32, tipo), span);
                for (i, sub) in itens.iter().enumerate() {
                    if self.sem_teste(sub) {
                        continue;
                    }
                    proximo!();
                    caminho.push(Passo::Elemento(posicao_no_vetor(i, n_fixos, resto)));
                    self.testar_padrao(sub, t, caminho);
                    caminho.pop();
                }
            }
            (InfoPadrao::Alternativas, Padrao::Alternativas(opcoes, _)) => {
                proximo!();
                let mut acertos = Vec::new();
                for (i, o) in opcoes.iter().enumerate() {
                    self.testar_padrao(o, t, caminho);
                    if i + 1 < opcoes.len() {
                        acertos.push(self.emitir(Op::PuloSeVerdadeiroMantem(0), span));
                    }
                }
                for a in acertos {
                    self.remendar(a);
                }
            }
            _ => {}
        }
        if !algum {
            self.emitir(Op::Verdadeiro, span);
        }
        for s in saidas {
            self.remendar(s);
        }
    }

    /// Declara os nomes que o padrão dá às partes do valor (já casado).
    fn ligar_padrao(&mut self, p: &Padrao, t: u16, caminho: &mut Vec<Passo>) {
        let span = p.span();
        match (self.info_padrao(p), p) {
            (InfoPadrao::Sempre | InfoPadrao::NaoNulo, Padrao::Nome(d)) => {
                self.carregar_parte(t, caminho, span);
                self.declarar(d, true);
            }
            (_, Padrao::Tipo { decl: Some(d), .. }) => {
                self.carregar_parte(t, caminho, span);
                self.declarar(d, true);
            }
            (InfoPadrao::Variante { campos, .. }, _) => {
                for (sub, k) in subpadroes(p).into_iter().zip(campos) {
                    caminho.push(Passo::Campo(k));
                    self.ligar_padrao(sub, t, caminho);
                    caminho.pop();
                }
            }
            (InfoPadrao::Objeto { campos, .. }, _) => {
                for (sub, nome) in subpadroes(p).into_iter().zip(campos) {
                    caminho.push(Passo::Nome(nome));
                    self.ligar_padrao(sub, t, caminho);
                    caminho.pop();
                }
            }
            (_, Padrao::Tupla(itens, _)) => {
                for (i, sub) in itens.iter().enumerate() {
                    caminho.push(Passo::Tupla(i as u32));
                    self.ligar_padrao(sub, t, caminho);
                    caminho.pop();
                }
            }
            (_, Padrao::Vetor { itens, resto, .. }) => {
                let n = itens.len();
                for (i, sub) in itens.iter().enumerate() {
                    caminho.push(Passo::Elemento(posicao_no_vetor(i, n, resto)));
                    self.ligar_padrao(sub, t, caminho);
                    caminho.pop();
                }
                if let Some(RestoPadrao {
                    posicao,
                    decl: Some(d),
                    span,
                }) = resto
                {
                    self.carregar_parte(t, caminho, *span);
                    self.emitir(Op::RestoVetor(*posicao as u32, (n - posicao) as u32), *span);
                    self.declarar(d, true);
                }
            }
            _ => {}
        }
    }
}

/// Os padrões dos campos de um construtor.
fn subpadroes(p: &Padrao) -> Vec<&Padrao> {
    match p {
        Padrao::Construtor { campos, .. } => campos.iter().map(|c| &c.padrao).collect(),
        _ => Vec::new(),
    }
}

/// Posição do i-ésimo item fixo de um padrão de vetor: os que vêm depois do
/// `...` são contados do fim.
fn posicao_no_vetor(i: usize, n: usize, resto: &Option<RestoPadrao>) -> i32 {
    match resto {
        Some(r) if i >= r.posicao => i as i32 - n as i32,
        _ => i as i32,
    }
}
