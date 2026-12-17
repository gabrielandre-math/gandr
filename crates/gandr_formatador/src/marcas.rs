//! Marcas que a árvore sintática dá aos tokens: o mesmo `-` pode ser binário ou
//! unário, o mesmo `<` pode comparar ou abrir um genérico, a mesma `{` pode abrir
//! um bloco ou um dicionário. O formatador trabalha sobre os tokens, mas pergunta
//! à árvore o papel de cada um.

use gandr_diagnosticos::sem_acentos;
use gandr_sintaxe::ast::*;
use gandr_sintaxe::token::{Tk, Token};

pub(crate) struct Marcas {
    /// Operador prefixo (`-x`, `+x`, `!x`, `~x`): sem espaço depois.
    pub unario: Vec<bool>,
    /// `<`, `>` e `>>` de genéricos: sem espaço em volta.
    pub generico: Vec<bool>,
    /// `?` de tipo opcional: sem espaço antes.
    pub opcional: Vec<bool>,
    /// `?` e `:` do operador ternário: espaço dos dois lados.
    pub ternario: Vec<bool>,
    /// `{` e `}` de dicionário ou conjunto: sem espaço por dentro.
    pub literal: Vec<bool>,
    /// `{` de um bloco de instruções, corpo de classe ou `escolha`.
    pub estrutural: Vec<bool>,
    /// `{` de um `escolha` (os corpos dos casos ganham um nível a mais).
    pub escolha: Vec<bool>,
    /// `(` e `[` de chamada, índice ou `novo`.
    pub chamada: Vec<bool>,
    /// `<-` usado como `< -` dentro de uma comparação.
    pub seta_comparacao: Vec<bool>,
    /// `senão`, `pegue`, `finalmente`, `enquanto` (de `fazer`) e `até` (de `repita`)
    /// que podem subir para a linha do `}` anterior.
    pub juntar: Vec<bool>,
    /// Símbolo de `operador +(...)`: sem espaço antes do `(`.
    pub operador_decl: Vec<bool>,
    /// `:` de uma fatia (`v[1:3]`): sem espaço em volta.
    pub fatia: Vec<bool>,
    /// Rótulo de `sustar rótulo valor`: espaço antes do valor, mesmo um `(`.
    pub rotulo: Vec<bool>,
    /// Índice do par de cada `(`, `[`, `{` e do seu fechamento (e das palavras
    /// dos blocos no estilo do VisuAlg).
    pub par: Vec<Option<usize>>,
    /// Palavra que abre um bloco no estilo do VisuAlg: `faça`, `então`, `senão`,
    /// `repita` e o `escolha` de `escolha x ... fimescolha`.
    pub abre_fim: Vec<bool>,
    /// Palavra que fecha um bloco no estilo do VisuAlg: `fimpara`, `fimenquanto`,
    /// `fimse`, `fimescolha`, o `senão` que fecha o `então` e o `até` de `repita`.
    pub fecha_fim: Vec<bool>,
}

pub(crate) fn marcar(tokens: &[Token], programa: &Programa) -> Marcas {
    let n = tokens.len();
    let mut m = Marcador {
        tokens,
        marcas: Marcas {
            unario: vec![false; n],
            generico: vec![false; n],
            opcional: vec![false; n],
            ternario: vec![false; n],
            literal: vec![false; n],
            estrutural: vec![false; n],
            escolha: vec![false; n],
            chamada: vec![false; n],
            seta_comparacao: vec![false; n],
            juntar: vec![false; n],
            operador_decl: vec![false; n],
            fatia: vec![false; n],
            rotulo: vec![false; n],
            par: pares(tokens),
            abre_fim: vec![false; n],
            fecha_fim: vec![false; n],
        },
    };
    m.marcas_por_token();
    for i in &programa.instrucoes {
        m.instr(i);
    }
    m.marcas
}

/// Casa cada abertura com o seu fechamento.
fn pares(tokens: &[Token]) -> Vec<Option<usize>> {
    let mut par = vec![None; tokens.len()];
    let mut pilha: Vec<usize> = Vec::new();
    for (i, t) in tokens.iter().enumerate() {
        match t.tk {
            Tk::AbreParen | Tk::AbreColchete | Tk::AbreChave => pilha.push(i),
            Tk::FechaParen | Tk::FechaColchete | Tk::FechaChave => {
                if let Some(a) = pilha.pop() {
                    par[a] = Some(i);
                    par[i] = Some(a);
                }
            }
            _ => {}
        }
    }
    par
}

struct Marcador<'a> {
    tokens: &'a [Token],
    marcas: Marcas,
}

impl Marcador<'_> {
    /// Índice do token que começa exatamente em `pos`.
    fn comeca_em(&self, pos: u32) -> Option<usize> {
        let i = self.tokens.partition_point(|t| t.span.inicio < pos);
        (i < self.tokens.len() && self.tokens[i].span.inicio == pos).then_some(i)
    }

    /// Primeiro token de uma expressão: o parser estende o intervalo de uma
    /// expressão entre parênteses até o `(`, então os `(` do começo são pulados.
    fn primeiro_da_expr(&self, pos: u32) -> Option<usize> {
        let mut i = self.comeca_em(pos)?;
        while matches!(self.tk(i), Tk::AbreParen) && i + 1 < self.tokens.len() {
            i += 1;
        }
        Some(i)
    }

    /// Índice do token que termina exatamente em `pos`.
    fn termina_em(&self, pos: u32) -> Option<usize> {
        let i = self.tokens.partition_point(|t| t.span.fim < pos);
        (i < self.tokens.len() && self.tokens[i].span.fim == pos).then_some(i)
    }

    /// Índices dos tokens contidos em `[inicio, fim)`.
    fn dentro(&self, inicio: u32, fim: u32) -> std::ops::Range<usize> {
        let a = self.tokens.partition_point(|t| t.span.inicio < inicio);
        let b = self.tokens.partition_point(|t| t.span.inicio < fim);
        a..b.max(a)
    }

    fn tk(&self, i: usize) -> &Tk {
        &self.tokens[i].tk
    }

    /// Marcas que dependem só da sequência de tokens.
    fn marcas_por_token(&mut self) {
        for i in 0..self.tokens.len() {
            let palavra = match self.tk(i) {
                Tk::Reservada(p) => sem_acentos(p),
                _ => continue,
            };
            match palavra.as_str() {
                // bloco de visibilidade: `privado { ... }`
                "publico" | "privado" | "protegido" => {
                    if matches!(self.tokens.get(i + 1).map(|t| &t.tk), Some(Tk::AbreChave)) {
                        self.marcas.estrutural[i + 1] = true;
                    }
                }
                "operador" => {
                    let mut j = i + 1;
                    while j < self.tokens.len()
                        && !matches!(self.tk(j), Tk::AbreParen | Tk::NovaLinha | Tk::Fim)
                    {
                        self.marcas.operador_decl[j] = true;
                        j += 1;
                    }
                }
                _ => {}
            }
        }
    }

    /// Marca a lista de genéricos que começa no `<` de índice `abre`.
    fn lista_generica(&mut self, abre: usize) {
        if !matches!(self.tk(abre), Tk::Menor) {
            return;
        }
        let mut nivel = 0i32;
        let mut j = abre;
        while j < self.tokens.len() {
            match self.tk(j) {
                Tk::Menor => nivel += 1,
                Tk::Maior | Tk::MaiorIgual => nivel -= 1,
                Tk::DeslocaDir => nivel -= 2,
                Tk::NovaLinha | Tk::Fim | Tk::AbreChave => return,
                _ => {}
            }
            if matches!(
                self.tk(j),
                Tk::Menor | Tk::Maior | Tk::MaiorIgual | Tk::DeslocaDir
            ) {
                self.marcas.generico[j] = true;
            }
            if matches!(self.tk(j), Tk::Interrogacao) {
                self.marcas.opcional[j] = true;
            }
            if nivel <= 0 {
                return;
            }
            j += 1;
        }
    }

    fn genericos(&mut self, genericos: &[ParamGenerico]) {
        if let Some(g) = genericos.first() {
            if let Some(i) = self.comeca_em(g.span.inicio) {
                if i > 0 {
                    self.lista_generica(i - 1);
                }
            }
        }
        for g in genericos {
            for r in &g.restricoes {
                self.tipo(r);
            }
        }
    }

    fn tipo(&mut self, t: &TipoAst) {
        let s = t.span();
        for i in self.dentro(s.inicio, s.fim) {
            match self.tk(i) {
                Tk::Menor | Tk::Maior | Tk::MaiorIgual | Tk::DeslocaDir => {
                    self.marcas.generico[i] = true
                }
                Tk::Interrogacao => self.marcas.opcional[i] = true,
                _ => {}
            }
        }
    }

    /// Marca a `{ ... }` de um bloco, se o bloco tiver chaves de verdade, ou a
    /// palavra que abre e a que fecha um bloco no estilo do VisuAlg.
    fn bloco(&mut self, b: &Bloco) {
        if let (Some(a), Some(f)) = (self.comeca_em(b.span.inicio), self.termina_em(b.span.fim)) {
            if matches!(self.tk(a), Tk::AbreChave)
                && matches!(self.tk(f), Tk::FechaChave)
                && self.marcas.par[a] == Some(f)
            {
                self.marcas.estrutural[a] = true;
            }
        }
        if let Some(a) = self.comeca_em(b.span.inicio) {
            if matches!(self.tk(a), Tk::Fazer | Tk::Entao | Tk::Senao | Tk::Repita) {
                // o bloco vai da palavra até a última instrução; o fecho é o
                // próximo token depois dele
                let mut f = self.tokens.partition_point(|t| t.span.inicio < b.span.fim);
                while f < self.tokens.len()
                    && matches!(self.tk(f), Tk::NovaLinha | Tk::PontoEVirgula)
                {
                    f += 1;
                }
                if f < self.tokens.len()
                    && matches!(
                        self.tk(f),
                        Tk::FimPara | Tk::FimEnquanto | Tk::FimSe | Tk::Senao | Tk::Ate
                    )
                {
                    self.par_de_palavras(a, f);
                    self.marcas.estrutural[a] = true;
                }
            }
        }
        for i in &b.instrucoes {
            self.instr(i);
        }
    }

    /// Casa a palavra que abre um bloco no estilo do VisuAlg com a que fecha.
    fn par_de_palavras(&mut self, a: usize, f: usize) {
        self.marcas.abre_fim[a] = true;
        self.marcas.fecha_fim[f] = true;
        self.marcas.par[a] = Some(f);
        // o `senão` abre o próprio bloco: o par dele é o `fimse`
        if !self.marcas.abre_fim[f] {
            self.marcas.par[f] = Some(a);
        }
    }

    /// Marca a palavra que vem logo depois do `}` que fecha `b` (se for uma das esperadas).
    fn juntar_depois(&mut self, b: &Bloco, aceitas: &[&str]) {
        let Some(f) = self.termina_em(b.span.fim) else {
            return;
        };
        if !matches!(self.tk(f), Tk::FechaChave) {
            return;
        }
        let mut j = f + 1;
        while j < self.tokens.len() && matches!(self.tk(j), Tk::NovaLinha) {
            j += 1;
        }
        // o `senão` e o `até` que fecham um bloco no estilo do VisuAlg ficam na
        // própria linha, mesmo depois de um `}` de dentro do bloco
        if j >= self.tokens.len() || self.marcas.fecha_fim[j] {
            return;
        }
        let palavra = match self.tk(j) {
            Tk::Senao => "senao".to_string(),
            Tk::Enquanto => "enquanto".to_string(),
            Tk::Ate => "ate".to_string(),
            Tk::Reservada(p) => sem_acentos(p),
            _ => return,
        };
        if aceitas.contains(&palavra.as_str()) {
            self.marcas.juntar[j] = true;
        }
    }

    /// `{` de `var {nome, idade} = r`: sem espaço por dentro, como um literal.
    fn alvo(&mut self, a: &Alvo) {
        match a {
            Alvo::Nome(_) => {}
            Alvo::Tupla(itens, _) | Alvo::Vetor { itens, .. } => {
                for x in itens {
                    self.alvo(x);
                }
            }
            Alvo::Registro(campos, span) => {
                if let Some(i) = self.comeca_em(span.inicio) {
                    if matches!(self.tk(i), Tk::AbreChave) {
                        self.marcas.literal[i] = true;
                        if let Some(f) = self.marcas.par[i] {
                            self.marcas.literal[f] = true;
                        }
                    }
                }
                for c in campos {
                    self.alvo(&c.alvo);
                }
            }
        }
    }

    /// Marca a `{` cujo `}` termina em `fim`.
    fn chave_que_fecha_em(&mut self, fim: u32) -> Option<usize> {
        let f = self.termina_em(fim)?;
        if !matches!(self.tk(f), Tk::FechaChave) {
            return None;
        }
        let a = self.marcas.par[f]?;
        self.marcas.estrutural[a] = true;
        Some(a)
    }

    fn funcao(&mut self, f: &Funcao) {
        // `função passo()`: o nome pode ser uma palavra de contexto (`passo`,
        // `de`, `como`), que leva espaço antes de `(`; na declaração não leva.
        if let Some(i) = f.nome.as_ref().and_then(|d| self.comeca_em(d.span.inicio)) {
            if matches!(self.tokens.get(i + 1).map(|t| &t.tk), Some(Tk::AbreParen)) {
                self.marcas.chamada[i + 1] = true;
            }
        }
        for d in &f.decoradores {
            self.decorador(d);
        }
        self.genericos(&f.genericos);
        for p in &f.params {
            if let Some(t) = &p.tipo {
                self.tipo(t);
            }
            if let Some(e) = &p.padrao {
                self.expr(e);
            }
        }
        if let Some(t) = &f.retorno {
            self.tipo(t);
        }
        match &f.corpo {
            CorpoFuncao::Bloco(b) => self.bloco(b),
            CorpoFuncao::Expr(e) => self.expr(e),
        }
    }

    fn decorador(&mut self, d: &Decorador) {
        for a in &d.args {
            self.expr(&a.valor);
        }
    }

    fn classe(&mut self, c: &Classe) {
        self.chave_que_fecha_em(c.span.fim);
        for d in &c.decoradores {
            self.decorador(d);
        }
        self.genericos(&c.genericos);
        for t in c
            .pai
            .iter()
            .chain(c.interfaces.iter())
            .chain(c.mesclas.iter())
            .chain(c.alvo.iter())
        {
            self.tipo(t);
        }
        for v in &c.variantes {
            for (_, t) in &v.campos {
                self.tipo(t);
            }
        }
        for membro in &c.membros {
            for d in &membro.decoradores {
                self.decorador(d);
            }
            match &membro.k {
                MembroK::Campo { tipo, valor, .. } => {
                    if let Some(t) = tipo {
                        self.tipo(t);
                    }
                    if let Some(e) = valor {
                        self.expr(e);
                    }
                }
                MembroK::Metodo { funcao, .. } => self.funcao(funcao),
            }
        }
    }

    fn instr(&mut self, i: &Instr) {
        match &i.tipo {
            InstrK::Var {
                alvo,
                anotacao,
                valor,
                ..
            } => {
                self.alvo(alvo);
                if let Some(t) = anotacao {
                    self.tipo(t);
                }
                if let Some(e) = valor {
                    self.expr(e);
                }
            }
            InstrK::Funcao(f) => self.funcao(f),
            InstrK::Expr(e) | InstrK::Falhar(e) => self.expr(e),
            InstrK::Atribuicao { alvo, valor, .. } => {
                self.expr(alvo);
                self.expr(valor);
            }
            InstrK::Incremento { alvo, .. } => self.expr(alvo),
            InstrK::Se { cond, entao, senao } => {
                self.expr(cond);
                self.bloco(entao);
                if let Some(s) = senao {
                    self.juntar_depois(entao, &["senao"]);
                    self.instr(s);
                }
            }
            InstrK::Enquanto { cond, corpo, .. } => {
                self.expr(cond);
                self.bloco(corpo);
            }
            InstrK::SeVar {
                padrao,
                valor,
                entao,
                senao,
            } => {
                self.padrao(padrao);
                self.expr(valor);
                self.bloco(entao);
                if let Some(s) = senao {
                    self.juntar_depois(entao, &["senao"]);
                    self.instr(s);
                }
            }
            InstrK::EnquantoVar {
                padrao,
                valor,
                corpo,
                ..
            } => {
                self.padrao(padrao);
                self.expr(valor);
                self.bloco(corpo);
            }
            InstrK::Modulo(_) => {}
            InstrK::Fazer { corpo, cond, .. } => {
                self.bloco(corpo);
                self.juntar_depois(corpo, &["enquanto"]);
                self.expr(cond);
            }
            InstrK::Repita { corpo, cond, .. } => {
                self.bloco(corpo);
                self.juntar_depois(corpo, &["ate"]);
                self.expr(cond);
            }
            InstrK::ParaNumerico {
                inicio,
                fim,
                passo,
                corpo,
                ..
            } => {
                self.expr(inicio);
                self.expr(fim);
                if let Some(p) = passo {
                    self.expr(p);
                }
                self.bloco(corpo);
            }
            InstrK::ParaCada {
                alvo,
                iteravel,
                corpo,
                ..
            } => {
                self.alvo(alvo);
                self.expr(iteravel);
                self.bloco(corpo);
            }
            InstrK::ParaC {
                inicio,
                cond,
                passo,
                corpo,
                ..
            } => {
                if let Some(x) = inicio {
                    self.instr(x);
                }
                if let Some(c) = cond {
                    self.expr(c);
                }
                if let Some(x) = passo {
                    self.instr(x);
                }
                self.bloco(corpo);
            }
            InstrK::Escolha {
                valor,
                casos,
                padrao,
            } => {
                self.expr(valor);
                if let Some(a) = self.chave_que_fecha_em(i.span.fim) {
                    self.marcas.escolha[a] = true;
                } else if let (Some(a), Some(f)) =
                    (self.comeca_em(i.span.inicio), self.termina_em(i.span.fim))
                {
                    // `escolha x ... fimescolha`: a linha do `escolha` abre o bloco
                    if matches!(self.tk(f), Tk::FimEscolha) {
                        self.par_de_palavras(a, f);
                        self.marcas.escolha[a] = true;
                    }
                }
                for c in casos {
                    for p in &c.padroes {
                        match p {
                            PadraoCaso::Valor(e) => self.expr(e),
                            PadraoCaso::Intervalo { inicio, fim, .. } => {
                                self.expr(inicio);
                                self.expr(fim);
                            }
                            PadraoCaso::Variante { .. } => {}
                            PadraoCaso::Completo(p) => self.padrao(p),
                        }
                    }
                    if let Some(g) = &c.guarda {
                        self.expr(g);
                    }
                    self.bloco(&c.corpo);
                }
                if let Some(b) = padrao {
                    self.bloco(b);
                }
            }
            InstrK::Retorna(e) => {
                if let Some(e) = e {
                    self.expr(e);
                }
            }
            InstrK::Produzir(e) => self.expr(e),
            InstrK::Sustar(_) | InstrK::Continua(_) | InstrK::Importar(_) | InstrK::Invalida => {}
            InstrK::ApelidoTipo { tipo, .. } => self.tipo(tipo),
            InstrK::Externo(e) => {
                self.chave_que_fecha_em(i.span.fim);
                for f in &e.funcoes {
                    self.funcao(f);
                }
            }
            InstrK::SustarValor { valor, rotulo } => {
                if let Some(t) = rotulo.as_ref().and_then(|r| self.comeca_em(r.span.inicio)) {
                    self.marcas.rotulo[t] = true;
                }
                self.expr(valor);
            }
            InstrK::Assercao { cond, mensagem } => {
                self.expr(cond);
                if let Some(m) = mensagem {
                    self.expr(m);
                }
            }
            InstrK::Bloco(b) => self.bloco(b),
            InstrK::Classe(c) => self.classe(c),
            InstrK::Tente {
                corpo,
                pegues,
                senao,
                finalmente,
            } => {
                let seguintes = ["pegue", "pegar", "senao", "finalmente"];
                self.bloco(corpo);
                self.juntar_depois(corpo, &seguintes);
                for p in pegues {
                    if let Some(t) = &p.tipo {
                        self.tipo(t);
                    }
                    for t in &p.outros_tipos {
                        self.tipo(t);
                    }
                    if let Some(f) = &p.filtro {
                        self.expr(f);
                    }
                    self.bloco(&p.corpo);
                    self.juntar_depois(&p.corpo, &seguintes);
                }
                if let Some(b) = senao {
                    self.bloco(b);
                    self.juntar_depois(b, &seguintes);
                }
                if let Some(b) = finalmente {
                    self.bloco(b);
                }
            }
            InstrK::Tendo { valor, corpo, .. } => {
                self.expr(valor);
                self.bloco(corpo);
            }
            InstrK::Exportar(x) => self.instr(x),
        }
    }

    /// Padrão de `caso`, `se var` ou `enquanto var`.
    fn padrao(&mut self, p: &Padrao) {
        match p {
            Padrao::Curinga(_) | Padrao::Nome(_) => {}
            Padrao::Valor(e) => self.expr(e),
            Padrao::Intervalo { inicio, fim, .. } => {
                self.expr(inicio);
                self.expr(fim);
            }
            Padrao::Tipo { tipo, .. } => self.tipo(tipo),
            Padrao::Construtor {
                span_nome, campos, ..
            } => {
                self.abertura_depois(span_nome.fim);
                for c in campos {
                    self.padrao(&c.padrao);
                }
            }
            Padrao::Vetor { itens, resto, .. } => {
                for x in itens {
                    self.padrao(x);
                }
                // `...resto`: sem espaço depois dos pontos
                if let Some(r) = resto {
                    if let Some(i) = self.primeiro_da_expr(r.span.inicio) {
                        self.marcas.unario[i] = true;
                    }
                }
            }
            Padrao::Tupla(itens, _) | Padrao::Alternativas(itens, _) => {
                for x in itens {
                    self.padrao(x);
                }
            }
        }
    }

    fn args(&mut self, args: &[Arg]) {
        for a in args {
            self.expr(&a.valor);
        }
    }

    /// Marca o `(` ou `[` que vem logo depois de `fim` como chamada ou índice.
    /// Marca os `:` de `objeto[i:j:k]` que estão no nível do próprio colchete.
    fn marcar_fatia(&mut self, fim_objeto: u32) {
        let Some(o) = self.termina_em(fim_objeto) else {
            return;
        };
        let abre = o + 1;
        if !matches!(self.tokens.get(abre).map(|t| &t.tk), Some(Tk::AbreColchete)) {
            return;
        }
        let Some(fecha) = self.marcas.par[abre] else {
            return;
        };
        let mut i = abre + 1;
        while i < fecha {
            match self.tk(i) {
                Tk::DoisPontos => self.marcas.fatia[i] = true,
                Tk::AbreParen | Tk::AbreColchete | Tk::AbreChave => {
                    if let Some(f) = self.marcas.par[i] {
                        i = f;
                    }
                }
                _ => {}
            }
            i += 1;
        }
    }

    fn abertura_depois(&mut self, fim: u32) {
        if let Some(i) = self.termina_em(fim) {
            if let Some(t) = self.tokens.get(i + 1) {
                if matches!(t.tk, Tk::AbreParen | Tk::AbreColchete) {
                    self.marcas.chamada[i + 1] = true;
                }
            }
        }
    }

    fn expr(&mut self, e: &Expr) {
        match &e.tipo {
            ExprK::Inteiro(_)
            | ExprK::Real(_)
            | ExprK::Texto(_)
            | ExprK::Interpolacao(_)
            | ExprK::Caractere(_)
            | ExprK::Regex { .. }
            | ExprK::Grande(_)
            | ExprK::Logico(_)
            | ExprK::Nulo
            | ExprK::Nome(_)
            | ExprK::Alvo
            | ExprK::Super { .. }
            | ExprK::Invalida => {}
            ExprK::ImportarDinamico(arg) => {
                self.abertura_depois(e.span.inicio + "importar".len() as u32);
                self.expr(arg);
            }
            ExprK::Vetor(v) | ExprK::Tupla(v) => {
                for x in v {
                    self.expr(x);
                }
            }
            ExprK::Conjunto(v) => {
                if let Some(c) = self.primeiro_da_expr(e.span.inicio) {
                    if let Some(a) = self.tokens.get(c + 1).map(|_| c + 1) {
                        if matches!(self.tk(a), Tk::AbreChave) {
                            self.marcas.literal[a] = true;
                            if let Some(f) = self.marcas.par[a] {
                                self.marcas.literal[f] = true;
                            }
                        }
                    }
                }
                for x in v {
                    self.expr(x);
                }
            }
            ExprK::Compreensao(c) => {
                // `{` de dicionário ou `#{` de conjunto: sem espaço por dentro
                if let Some(a) = self.primeiro_da_expr(e.span.inicio) {
                    let a = if matches!(self.tk(a), Tk::Cerquilha) {
                        a + 1
                    } else {
                        a
                    };
                    if a < self.tokens.len() && matches!(self.tk(a), Tk::AbreChave) {
                        self.marcas.literal[a] = true;
                        if let Some(f) = self.marcas.par[a] {
                            self.marcas.literal[f] = true;
                        }
                    }
                }
                self.expr(&c.elemento);
                if let Some(v) = &c.valor {
                    self.expr(v);
                }
                for cl in &c.clausulas {
                    match cl {
                        Clausula::Para { alvo, iteravel } => {
                            self.alvo(alvo);
                            self.expr(iteravel);
                        }
                        Clausula::Se(x) => self.expr(x),
                    }
                }
            }
            ExprK::Dicionario(pares) => {
                if let Some(a) = self.primeiro_da_expr(e.span.inicio) {
                    if matches!(self.tk(a), Tk::AbreChave) {
                        self.marcas.literal[a] = true;
                        if let Some(f) = self.marcas.par[a] {
                            self.marcas.literal[f] = true;
                        }
                    }
                }
                for (k, v) in pares {
                    self.expr(k);
                    self.expr(v);
                }
            }
            ExprK::Tarefa(dentro) | ExprK::Aguardar(dentro) => self.expr(dentro),
            ExprK::Unaria(_, dentro) => {
                if let Some(i) = self.primeiro_da_expr(e.span.inicio) {
                    if matches!(self.tk(i), Tk::Menos | Tk::Mais | Tk::Til | Tk::Exclamacao) {
                        self.marcas.unario[i] = true;
                    }
                }
                self.expr(dentro);
            }
            ExprK::Binaria(_, a, b) | ExprK::Logica(_, a, b) | ExprK::Coalescencia(a, b) => {
                self.expr(a);
                self.expr(b);
            }
            ExprK::Intervalo {
                inicio, fim, passo, ..
            } => {
                self.expr(inicio);
                self.expr(fim);
                if let Some(k) = passo {
                    self.expr(k);
                }
            }
            ExprK::Comparacao(a, cadeia) => {
                self.expr(a);
                for (_, x, s) in cadeia {
                    if let Some(i) = self.comeca_em(s.inicio) {
                        if matches!(self.tk(i), Tk::SetaEsquerda) {
                            self.marcas.seta_comparacao[i] = true;
                        }
                    }
                    self.expr(x);
                }
            }
            ExprK::Laco { laco, senao } => {
                self.instr(laco);
                if let Some(s) = senao {
                    if let Some(corpo) = corpo_do_laco(laco) {
                        self.juntar_depois(corpo, &["senao"]);
                    }
                    self.expr(s);
                }
            }
            ExprK::Ternario(c, a, b) => {
                for i in self.dentro(c.span.fim, a.span.inicio) {
                    if matches!(self.tk(i), Tk::Interrogacao) {
                        self.marcas.ternario[i] = true;
                    }
                }
                for i in self.dentro(a.span.fim, b.span.inicio) {
                    if matches!(self.tk(i), Tk::DoisPontos) {
                        self.marcas.ternario[i] = true;
                    }
                }
                self.expr(c);
                self.expr(a);
                self.expr(b);
            }
            ExprK::Chamada { funcao, args } => {
                self.expr(funcao);
                self.abertura_depois(funcao.span.fim);
                self.args(args);
            }
            ExprK::Membro { objeto, .. }
            | ExprK::CampoTupla(objeto, _)
            | ExprK::Desembrulhar(objeto)
            | ExprK::TipoDe(objeto) => self.expr(objeto),
            ExprK::Indice(o, i) => {
                self.expr(o);
                self.abertura_depois(o.span.fim);
                self.expr(i);
            }
            ExprK::Fatia {
                objeto,
                inicio,
                fim,
                passo,
            } => {
                self.expr(objeto);
                self.abertura_depois(objeto.span.fim);
                self.marcar_fatia(objeto.span.fim);
                for l in [inicio, fim, passo].into_iter().flatten() {
                    self.expr(l);
                }
            }
            ExprK::Seguro { objeto, corpo } => {
                self.expr(objeto);
                self.expr(corpo);
            }
            ExprK::Lambda(f) => self.funcao(f),
            ExprK::Novo {
                span_classe,
                tipos,
                args,
                ..
            } => {
                if !tipos.is_empty() {
                    if let Some(i) = self.termina_em(span_classe.fim) {
                        if i + 1 < self.tokens.len() {
                            self.lista_generica(i + 1);
                        }
                    }
                }
                for t in tipos {
                    self.tipo(t);
                }
                if let Some(f) = self.termina_em(e.span.fim) {
                    if matches!(self.tk(f), Tk::FechaParen) {
                        if let Some(a) = self.marcas.par[f] {
                            self.marcas.chamada[a] = true;
                        }
                    }
                }
                self.args(args);
            }
            ExprK::Eh { valor, tipo, .. } => {
                self.expr(valor);
                self.tipo(tipo);
            }
        }
    }
}

/// Corpo de um laço (para juntar o `senão` de um laço usado como valor).
fn corpo_do_laco(laco: &Instr) -> Option<&Bloco> {
    match &laco.tipo {
        InstrK::Enquanto { corpo, .. }
        | InstrK::Fazer { corpo, .. }
        | InstrK::Repita { corpo, .. }
        | InstrK::ParaNumerico { corpo, .. }
        | InstrK::ParaCada { corpo, .. }
        | InstrK::ParaC { corpo, .. } => Some(corpo),
        _ => None,
    }
}
