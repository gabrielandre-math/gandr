//! Instruções: variáveis, atribuições, laços (com rótulos), exceções e módulos.

use super::{sem_parenteses, Continua, Emissor, Laco};
use crate::comum::{eh_simples, tem_chamada};
use gandr_semantica::{Ref, Tipo};
use gandr_sintaxe::ast::*;

impl Emissor<'_> {
    pub fn instrs(&mut self, v: &[Instr]) {
        for i in v {
            self.instr(i);
        }
    }

    pub fn instr(&mut self, i: &Instr) {
        match &i.tipo {
            InstrK::Var {
                alvo,
                valor,
                constante,
                ..
            } => self.var(alvo, valor.as_ref(), *constante, false),
            InstrK::Funcao(f) => self.funcao_decl(f, false),
            InstrK::Expr(e) => self.instr_expr(e),
            InstrK::Atribuicao {
                alvo, op, valor, ..
            } => {
                let fixos = match op {
                    Some(op) => self.fixar_lugar(alvo, *op),
                    None => Vec::new(),
                };
                self.atribuicao(alvo, *op, valor);
                self.soltar_lugar(fixos);
            }
            InstrK::Incremento { alvo, delta } => {
                let fixos = self.fixar_lugar(alvo, OpBin::Soma);
                self.incremento(alvo, *delta);
                self.soltar_lugar(fixos);
            }
            InstrK::Se { cond, entao, senao } => self.se_instr(cond, entao, senao.as_deref()),
            InstrK::Enquanto {
                cond,
                corpo,
                rotulo,
            } => self.enquanto(cond, corpo, rotulo.as_ref(), false),
            InstrK::Fazer {
                corpo,
                cond,
                rotulo,
            } => self.fazer(corpo, cond, rotulo.as_ref(), false, false),
            InstrK::Repita {
                corpo,
                cond,
                rotulo,
            } => self.fazer(corpo, cond, rotulo.as_ref(), true, false),
            InstrK::ParaNumerico {
                var,
                inicio,
                fim,
                passo,
                corpo,
                rotulo,
            } => self.para_numerico(
                var,
                inicio,
                fim,
                passo.as_ref(),
                corpo,
                rotulo.as_ref(),
                false,
            ),
            InstrK::ParaCada {
                alvo,
                iteravel,
                corpo,
                rotulo,
                ..
            } => self.para_cada(alvo, iteravel, corpo, rotulo.as_ref(), false),
            InstrK::ParaC {
                inicio,
                cond,
                passo,
                corpo,
                rotulo,
            } => self.para_c(
                inicio.as_deref(),
                cond.as_ref(),
                passo.as_deref(),
                corpo,
                rotulo.as_ref(),
                false,
            ),
            InstrK::Escolha {
                valor,
                casos,
                padrao,
            } => self.escolha(valor, casos, padrao.as_ref()),
            InstrK::Retorna(e) => {
                let s = match e {
                    Some(e) => format!("return {}", self.e(e)),
                    None => "return".to_string(),
                };
                let f = self.fim_instr();
                self.linha(format!("{s}{f}"));
            }
            InstrK::Produzir(e) => {
                let s = format!("yield {}", self.e(e));
                let f = self.fim_instr();
                self.linha(format!("{s}{f}"));
            }
            InstrK::Sustar(rot) => self.sustar(rot.as_ref(), None),
            InstrK::SustarValor { valor, rotulo } => self.sustar(rotulo.as_ref(), Some(valor)),
            InstrK::Continua(rot) => self.continua(rot.as_ref()),
            InstrK::Assercao { cond, mensagem } => {
                let c = self.e(cond);
                let s = match mensagem {
                    Some(m) => format!("gandr.assercao({c}, {})", self.e(m)),
                    None => format!("gandr.assercao({c})"),
                };
                let f = self.fim_instr();
                self.linha(format!("{s}{f}"));
            }
            InstrK::Bloco(b) => {
                if b.span == gandr_diagnosticos::Span::new(0, 0) || self.py {
                    self.instrs(&b.instrucoes);
                } else {
                    let m = self.abrir("");
                    self.instrs(&b.instrucoes);
                    self.fechar(m);
                }
            }
            InstrK::Classe(c) => self.classe(c, false),
            InstrK::Tente {
                corpo,
                pegues,
                senao,
                finalmente,
            } => self.tente(corpo, pegues, senao.as_ref(), finalmente.as_ref()),
            InstrK::Falhar(e) => {
                let v = self.valor_de_erro(e);
                if self.py {
                    self.linha(format!("raise {v}"));
                } else {
                    self.linha(format!("throw {v};"));
                }
            }
            InstrK::Tendo { valor, decl, corpo } => {
                let v = self.e(valor);
                let n = self.nome_decl(decl);
                if self.py {
                    self.linha(format!("{n} = {v}"));
                    let m = self.abrir("try");
                    self.instrs(&corpo.instrucoes);
                    let m = self.emendar(m, "finally");
                    self.linha(format!("{n}.finalizar()"));
                    self.fechar(m);
                } else {
                    let m = self.abrir("");
                    self.linha(format!("const {n} = {v};"));
                    let m2 = self.abrir("try");
                    self.instrs(&corpo.instrucoes);
                    let m2 = self.emendar(m2, "finally");
                    self.linha(format!("{n}.finalizar();"));
                    self.fechar(m2);
                    self.fechar(m);
                }
            }
            InstrK::Importar(imp) => self.importar(imp, false),
            InstrK::Exportar(dentro) => self.exportar(dentro),
            InstrK::ApelidoTipo { .. } | InstrK::Modulo(_) | InstrK::Invalida => {}
            InstrK::Externo(_) => {
                let c = self.sem_traducao(
                    "externo",
                    "chama uma biblioteca nativa pela FFI da máquina do Gandr",
                    i.span,
                );
                self.comentario(c);
            }
            InstrK::SeVar {
                padrao,
                valor,
                entao,
                senao,
            } => self.se_var(padrao, valor, entao, senao.as_deref()),
            InstrK::EnquantoVar {
                padrao,
                valor,
                corpo,
                rotulo,
            } => self.enquanto_var(padrao, valor, corpo, rotulo.as_ref()),
        }
    }

    /// Expressão usada como instrução.
    fn instr_expr(&mut self, e: &Expr) {
        // `pausar()` e companhia: só o comentário
        if let ExprK::Chamada { funcao, .. } = &e.tipo {
            if let Some(Ref::Nativa(i)) = self.a.refs.get(&funcao.id) {
                let nome = gandr_semantica::NATIVAS[*i as usize].nome;
                if let Some((_, motivo)) = super::SEM_TRADUCAO.iter().find(|(n, _)| *n == nome) {
                    let c = self.sem_traducao(nome, motivo, e.span);
                    self.comentario(c);
                    return;
                }
            }
        }
        let s = self.e(e);
        let s = if self.py { s } else { format!("{s};") };
        self.linha(s);
    }

    // ----- variáveis e atribuições -----------------------------------------------------

    pub fn var(&mut self, alvo: &Alvo, valor: Option<&Expr>, constante: bool, exportar: bool) {
        let v = match valor {
            Some(v) => self.e(v),
            None => {
                let t = alvo.nomes().first().and_then(|d| self.tipo_decl(d.id));
                self.valor_padrao(t.as_ref())
            }
        };
        if self.py {
            self.registrar_capturas(alvo);
            match alvo {
                Alvo::Nome(d) => {
                    let n = self.nome_decl(d);
                    self.linha(format!("{n} = {v}"));
                }
                Alvo::Tupla(..) | Alvo::Vetor { .. } if !tem_registro(alvo) => {
                    let a = self.alvo_py(alvo);
                    self.linha(format!("{a} = {v}"));
                }
                _ => {
                    let t = self.novo_temp("valor");
                    self.linha(format!("{t} = {v}"));
                    self.desestruturar_py(alvo, &t);
                }
            }
        } else {
            let kw = if constante { "const" } else { "let" };
            let ex = if exportar { "export " } else { "" };
            let a = self.alvo_js(alvo);
            self.linha(format!("{ex}{kw} {a} = {v};"));
        }
    }

    /// Alvo de tupla ou vetor no Python (`a, (b, c), *resto`).
    pub fn alvo_py(&self, alvo: &Alvo) -> String {
        match alvo {
            Alvo::Nome(d) => self.nome_decl(d),
            Alvo::Tupla(v, _) => {
                let partes: Vec<String> = v.iter().map(|a| self.alvo_py_dentro(a)).collect();
                if partes.len() == 1 {
                    format!("{},", partes[0])
                } else {
                    partes.join(", ")
                }
            }
            Alvo::Vetor { itens, resto, .. } => {
                let mut partes: Vec<String> =
                    itens.iter().map(|a| self.alvo_py_dentro(a)).collect();
                if let Some(r) = resto {
                    partes.push(format!("*{}", self.nome_decl(r)));
                }
                if partes.len() == 1 && resto.is_none() {
                    format!("[{}]", partes[0])
                } else {
                    format!("[{}]", partes.join(", "))
                }
            }
            Alvo::Registro(..) => "_".into(),
        }
    }

    fn alvo_py_dentro(&self, a: &Alvo) -> String {
        match a {
            Alvo::Nome(_) => self.alvo_py(a),
            Alvo::Tupla(..) => format!("({})", self.alvo_py(a)),
            _ => self.alvo_py(a),
        }
    }

    /// Desestruturação com registros no Python: uma atribuição por nome.
    pub fn desestruturar_py(&mut self, alvo: &Alvo, origem: &str) {
        match alvo {
            Alvo::Nome(d) => {
                let n = self.nome_decl(d);
                self.linha(format!("{n} = {origem}"));
            }
            Alvo::Tupla(v, _) => {
                for (i, a) in v.iter().enumerate() {
                    self.desestruturar_py(a, &format!("{origem}[{i}]"));
                }
            }
            Alvo::Vetor { itens, resto, .. } => {
                for (i, a) in itens.iter().enumerate() {
                    self.desestruturar_py(a, &format!("{origem}[{i}]"));
                }
                if let Some(r) = resto {
                    let n = self.nome_decl(r);
                    self.linha(format!("{n} = {origem}[{}:]", itens.len()));
                }
            }
            Alvo::Registro(campos, _) => {
                for c in campos {
                    let o = format!("{origem}.{}", self.atributo(&c.campo));
                    self.desestruturar_py(&c.alvo, &o);
                }
            }
        }
    }

    /// Os nomes de um alvo e a expressão que dá o valor de cada um, a partir
    /// de `origem` (para desestruturar registros dentro de compreensões).
    pub fn extrair_py(&self, alvo: &Alvo, origem: &str, saida: &mut Vec<(String, String)>) {
        match alvo {
            Alvo::Nome(d) => saida.push((self.nome_decl(d), origem.to_string())),
            Alvo::Tupla(v, _) => {
                for (i, a) in v.iter().enumerate() {
                    self.extrair_py(a, &format!("{origem}[{i}]"), saida);
                }
            }
            Alvo::Vetor { itens, resto, .. } => {
                for (i, a) in itens.iter().enumerate() {
                    self.extrair_py(a, &format!("{origem}[{i}]"), saida);
                }
                if let Some(r) = resto {
                    saida.push((self.nome_decl(r), format!("{origem}[{}:]", itens.len())));
                }
            }
            Alvo::Registro(campos, _) => {
                for c in campos {
                    let o = format!("{origem}.{}", self.atributo(&c.campo));
                    self.extrair_py(&c.alvo, &o, saida);
                }
            }
        }
    }

    /// Alvo de declaração no JavaScript (`[a, b]`, `{nome, idade: i}`).
    pub fn alvo_js(&self, alvo: &Alvo) -> String {
        match alvo {
            Alvo::Nome(d) => self.nome_decl(d),
            Alvo::Tupla(v, _) => {
                let partes: Vec<String> = v.iter().map(|a| self.alvo_js(a)).collect();
                format!("[{}]", partes.join(", "))
            }
            Alvo::Vetor { itens, resto, .. } => {
                let mut partes: Vec<String> = itens.iter().map(|a| self.alvo_js(a)).collect();
                if let Some(r) = resto {
                    partes.push(format!("...{}", self.nome_decl(r)));
                }
                format!("[{}]", partes.join(", "))
            }
            Alvo::Registro(campos, _) => {
                let partes: Vec<String> = campos
                    .iter()
                    .map(|c| match &c.alvo {
                        Alvo::Nome(d) if self.nome_decl(d) == c.campo => c.campo.clone(),
                        a => format!("{}: {}", c.campo, self.alvo_js(a)),
                    })
                    .collect();
                format!("{{{}}}", partes.join(", "))
            }
        }
    }

    /// `v[próximo()] += 1` lê e escreve na mesma posição, e `próximo()` só pode
    /// ser chamada uma vez: o que tem chamada no alvo vai antes para uma variável.
    fn fixar_lugar(&mut self, alvo: &Expr, op: OpBin) -> Vec<Id> {
        let partes: Vec<(&Expr, &str)> = match &alvo.tipo {
            ExprK::Indice(obj, i) => vec![(obj, "vetor"), (i, "posicao")],
            ExprK::Membro { objeto, .. } => vec![(objeto, "objeto")],
            _ => return Vec::new(),
        };
        // no Python, `o.x += v` e `d[k] += v` já calculam o alvo uma vez só
        let direto = self.py
            && !self.a.faixas_alvo.contains_key(&alvo.id)
            && !matches!(
                op,
                OpBin::Div | OpBin::DivInt | OpBin::Resto | OpBin::Pot | OpBin::Coalescencia
            )
            && match &alvo.tipo {
                ExprK::Indice(obj, _) => !self.confere_posicao(obj),
                _ => true,
            };
        if direto || !partes.iter().any(|(x, _)| tem_chamada(x)) {
            return Vec::new();
        }
        let mut fixos = Vec::new();
        for (x, base) in partes {
            if eh_simples(x) {
                continue;
            }
            let v = self.e(x);
            let t = self.novo_temp(base);
            if self.py {
                self.linha(format!("{t} = {v}"));
            } else {
                self.linha(format!("const {t} = {v};"));
            }
            self.lugares.insert(x.id, t);
            fixos.push(x.id);
        }
        fixos
    }

    fn soltar_lugar(&mut self, fixos: Vec<Id>) {
        for id in fixos {
            self.lugares.remove(&id);
        }
    }

    /// Se escrever em `obj[i]` precisa conferir a posição. Dicionários e
    /// objetos com `operador []=` aceitam qualquer chave.
    fn confere_posicao(&self, obj: &Expr) -> bool {
        !matches!(self.tipo(obj), Tipo::Dicionario(..) | Tipo::Objeto(_))
    }

    /// Lê o valor atual de um alvo de atribuição.
    pub fn ler_alvo(&mut self, alvo: &Expr) -> String {
        self.exp(alvo, 15)
    }

    /// Um alvo de atribuição no Python: posições ficam como `o[k]`, sem a conferência.
    fn alvo_escrita_py(&mut self, alvo: &Expr) -> String {
        match &alvo.tipo {
            ExprK::Indice(obj, i) => {
                let o = self.exp(obj, 15);
                let k = self.e(i);
                format!("{o}[{k}]")
            }
            _ => self.exp(alvo, 15),
        }
    }

    /// Escreve `alvo = valor` (no JavaScript, dicionários usam `set`).
    pub fn atribuir(&mut self, alvo: &Expr, valor: String) {
        self.atribuir_em(alvo, valor, &[]);
    }

    /// Como `atribuir`, num alvo que `valor` acabou de ler: a leitura já
    /// conferiu a posição.
    fn atribuir_lido(&mut self, alvo: &Expr, valor: String) {
        let lido = self.ler_alvo(alvo);
        self.atribuir_em(alvo, valor, &[lido]);
    }

    /// Escreve `alvo = valor`. `lidos` são as posições que `valor` já leu.
    fn atribuir_em(&mut self, alvo: &Expr, valor: String, lidos: &[String]) {
        match &alvo.tipo {
            ExprK::Indice(obj, i) => {
                let confere = self.confere_posicao(obj);
                let lido = confere && {
                    let a = self.ler_alvo(alvo);
                    lidos.contains(&a)
                };
                let o = self.exp(obj, 15);
                let k = self.e(i);
                let fim = if self.py { "" } else { ";" };
                let vetor = matches!(self.tipo(obj), Tipo::Vetor(_));
                self.linha(match self.tipo(obj) {
                    Tipo::Dicionario(..) if !self.py => format!("{o}.set({k}, {valor});"),
                    Tipo::Objeto(_) if !self.py => format!("{o}.$definirIndice({k}, {valor});"),
                    _ if !confere || (lido && (self.py || vetor)) => {
                        format!("{o}[{k}] = {valor}{fim}")
                    }
                    _ => format!("gandr.definirIndice({o}, {k}, {valor}){fim}"),
                });
            }
            ExprK::Tupla(itens) | ExprK::Vetor(itens) if self.py => {
                let direto = itens.iter().all(|x| match &x.tipo {
                    ExprK::Indice(obj, _) => {
                        !self.confere_posicao(obj) || {
                            let a = self.ler_alvo(x);
                            lidos.contains(&a)
                        }
                    }
                    _ => true,
                });
                if direto {
                    let p: Vec<String> = itens.iter().map(|x| self.alvo_escrita_py(x)).collect();
                    self.linha(format!("{} = {valor}", p.join(", ")));
                    return;
                }
                let t = self.novo_temp("valores");
                self.linha(format!("{t} = {valor}"));
                for (i, x) in itens.iter().enumerate() {
                    self.atribuir(x, format!("{t}[{i}]"));
                }
            }
            ExprK::Tupla(itens) | ExprK::Vetor(itens) => {
                if itens.iter().all(|x| matches!(x.tipo, ExprK::Nome(_))) {
                    let p: Vec<String> = itens.iter().map(|x| self.exp(x, 15)).collect();
                    self.linha(format!("[{}] = {valor};", p.join(", ")));
                } else {
                    // posições e campos: guarda os valores antes e atribui um por um
                    let t = self.novo_temp("valores");
                    self.linha(format!("const {t} = {valor};"));
                    for (i, x) in itens.iter().enumerate() {
                        self.atribuir(x, format!("{t}[{i}]"));
                    }
                }
            }
            _ => {
                let a = self.exp(alvo, 15);
                let fim = if self.py { "" } else { ";" };
                self.linha(format!("{a} = {valor}{fim}"));
            }
        }
    }

    fn atribuicao(&mut self, alvo: &Expr, op: Option<OpBin>, valor: &Expr) {
        // `b += v` num alvo com tamanho: confere a faixa antes de guardar
        if let (Some(op), Some(f)) = (op, self.a.faixas_alvo.get(&alvo.id).copied()) {
            if op != OpBin::Coalescencia {
                let novo = if self.py {
                    let a = self.ler_alvo(alvo);
                    let op = if op == OpBin::Div && self.eh_inteiro(alvo) && self.eh_inteiro(valor)
                    {
                        OpBin::DivInt
                    } else {
                        op
                    };
                    match op {
                        OpBin::Div | OpBin::DivInt | OpBin::Resto => {
                            let v = self.e(valor);
                            let f = match op {
                                OpBin::Div => "div",
                                OpBin::DivInt => "divint",
                                _ => "resto",
                            };
                            format!("gandr.{f}({a}, {v})")
                        }
                        _ => {
                            let v = self.exp(valor, super::expr::P_UN);
                            format!("{a} {} {v}", op_py(op))
                        }
                    }
                } else {
                    let t = self.tipo(alvo);
                    self.binaria_js(op, alvo, valor, &t)
                };
                let novo = self.com_faixa(f, novo);
                self.atribuir_lido(alvo, novo);
                return;
            }
        }
        if let (None, ExprK::Tupla(alvos)) = (op, &alvo.tipo) {
            self.atribuicao_simples(alvo, valor);
            // `a, b = ...` com alvos de tamanho: confere cada um depois
            for a in alvos {
                if let Some(f) = self.a.faixas_alvo.get(&a.id).copied() {
                    let v = self.ler_alvo(a);
                    let v = self.com_faixa(f, v);
                    self.atribuir_lido(a, v);
                }
            }
            return;
        }
        let Some(op) = op else {
            // `a, b = b, a`: no JavaScript o lado direito vira um vetor comum
            self.atribuicao_simples(alvo, valor);
            return;
        };
        if op == OpBin::Coalescencia {
            let a = self.ler_alvo(alvo);
            let v = self.e(valor);
            let cond = if self.py {
                format!("{a} is None")
            } else {
                format!("{a} === null")
            };
            let cab = self.se(&cond);
            let m = self.abrir(cab);
            self.atribuir_lido(alvo, v);
            self.fechar(m);
            return;
        }
        if self.py {
            // `/=` como em C# e Java: entre dois inteiros é a divisão inteira
            let op = if op == OpBin::Div && self.eh_inteiro(alvo) && self.eh_inteiro(valor) {
                OpBin::DivInt
            } else {
                op
            };
            let div_aberta = op == OpBin::Div && !(self.eh_real(alvo) || self.eh_real(valor));
            match op {
                _ if div_aberta || op == OpBin::DivInt || op == OpBin::Resto => {
                    let a = self.ler_alvo(alvo);
                    let v = self.e(valor);
                    let f = match op {
                        OpBin::Div => "div",
                        OpBin::DivInt => "divint",
                        _ => "resto",
                    };
                    self.atribuir_lido(alvo, format!("gandr.{f}({a}, {v})"));
                }
                _ if matches!(&alvo.tipo, ExprK::Indice(obj, _) if self.confere_posicao(obj))
                    || (op == OpBin::Pot && !super::expr::expoente_simples(valor))
                    || (matches!(op, OpBin::DeslEsq | OpBin::DeslDir)
                        && !super::expr::casas_certas(valor)) =>
                {
                    let novo = self.binaria_py(op, alvo, valor).0;
                    self.atribuir_lido(alvo, novo);
                }
                _ => {
                    let a = self.alvo_escrita_py(alvo);
                    let v = self.e(valor);
                    self.linha(format!("{a} {}= {v}", op_py(op)));
                }
            }
            return;
        }
        // JavaScript: operador composto direto quando os tipos combinam
        // com índice, a leitura confere os limites e por isso não serve de alvo
        let dicionario = matches!(&alvo.tipo, ExprK::Indice(..));
        let ti = self.eh_inteiro(alvo);
        let tr = matches!(self.tipo(alvo), Tipo::Real);
        let simples = !dicionario
            && match op {
                OpBin::Soma => {
                    (ti && self.eh_inteiro(valor))
                        || (tr && self.eh_numero(valor))
                        || (self.eh_texto(alvo) && self.eh_texto(valor))
                }
                OpBin::Sub | OpBin::Mul | OpBin::Pot => {
                    (ti && self.eh_inteiro(valor)) || (tr && self.eh_numero(valor))
                }
                OpBin::Div => {
                    (tr && self.eh_numero(valor) && super::expr::divisor_certo(valor))
                        || (ti && self.eh_inteiro(valor))
                }
                OpBin::DivInt | OpBin::Resto => ti && self.eh_inteiro(valor),
                OpBin::DeslEsq | OpBin::DeslDir => ti && super::expr::casas_certas(valor),
                OpBin::BitE | OpBin::BitOu | OpBin::BitXou => ti && self.eh_inteiro(valor),
                OpBin::Coalescencia => false,
            };
        if simples {
            let a = self.ler_alvo(alvo);
            let v = if tr { self.num(valor) } else { self.e(valor) };
            let o = if op == OpBin::DivInt { "/" } else { op_js(op) };
            self.linha(format!("{a} {o}= {v};"));
            return;
        }
        let t = self.tipo(alvo);
        let novo = self.binaria_js(op, alvo, valor, &t);
        self.atribuir_lido(alvo, novo);
    }

    fn atribuicao_simples(&mut self, alvo: &Expr, valor: &Expr) {
        // o Python calcula o valor antes da chave; o Gandr, a chave primeiro
        if let (true, ExprK::Indice(obj, i)) = (self.py, &alvo.tipo) {
            if !self.confere_posicao(obj) && tem_chamada(i) && tem_chamada(valor) {
                let o = self.exp(obj, 15);
                let k = self.e(i);
                let t = self.novo_temp("posicao");
                self.linha(format!("{t} = {k}"));
                let v = self.e(valor);
                self.linha(format!("{o}[{t}] = {v}"));
                return;
            }
        }
        let v = match (&alvo.tipo, &valor.tipo, self.py) {
            (ExprK::Tupla(_), ExprK::Tupla(itens), false) => {
                let p: Vec<String> = itens.iter().map(|x| self.e(x)).collect();
                format!("[{}]", p.join(", "))
            }
            (ExprK::Tupla(_), ExprK::Tupla(itens), true) => {
                let p: Vec<String> = itens.iter().map(|x| self.e(x)).collect();
                p.join(", ")
            }
            (ExprK::Membro { objeto, nome, .. }, ..) => self.valor_do_campo(objeto, nome, valor),
            _ => self.e(valor),
        };
        // `v[i], v[j] = v[j], v[i]`: as posições trocadas já foram conferidas na leitura
        let lidos: Vec<String> = match &valor.tipo {
            ExprK::Tupla(itens) => itens
                .iter()
                .filter(|x| matches!(x.tipo, ExprK::Indice(..)))
                .map(|x| self.e(x))
                .collect(),
            _ => Vec::new(),
        };
        self.atribuir_em(alvo, v, &lidos);
    }

    fn incremento(&mut self, alvo: &Expr, delta: i64) {
        if let Some(f) = self.a.faixas_alvo.get(&alvo.id).copied() {
            let a = self.ler_alvo(alvo);
            let (o, n) = if delta >= 0 {
                ("+", delta)
            } else {
                ("-", -delta)
            };
            let n = if self.py || !self.eh_inteiro(alvo) {
                n.to_string()
            } else {
                format!("{n}n")
            };
            let novo = self.com_faixa(f, format!("{a} {o} {n}"));
            self.atribuir_lido(alvo, novo);
            return;
        }
        if self.py {
            if matches!(&alvo.tipo, ExprK::Indice(obj, _) if self.confere_posicao(obj)) {
                let a = self.ler_alvo(alvo);
                let novo = format!("{a} + {delta}").replace("+ -", "- ");
                self.atribuir_lido(alvo, novo);
                return;
            }
            let a = self.alvo_escrita_py(alvo);
            let (o, n) = if delta >= 0 {
                ("+", delta)
            } else {
                ("-", -delta)
            };
            self.linha(format!("{a} {o}= {n}"));
            return;
        }
        // com índice, a leitura confere os limites e por isso não serve de alvo
        let dicionario = matches!(&alvo.tipo, ExprK::Indice(..));
        let um = if self.eh_inteiro(alvo) { "1n" } else { "1" };
        if dicionario {
            let a = self.ler_alvo(alvo);
            let novo = if self.eh_numero(alvo) {
                let o = if delta >= 0 { "+" } else { "-" };
                format!("{a} {o} {um}")
            } else {
                // sem tipo conhecido, o apoio decide na execução
                let f = if delta >= 0 { "soma" } else { "sub" };
                format!("gandr.{f}({a}, 1n)")
            };
            self.atribuir_lido(alvo, novo);
        } else {
            let a = self.ler_alvo(alvo);
            let o = if delta >= 0 { "++" } else { "--" };
            if delta.abs() == 1 {
                self.linha(format!("{a}{o};"));
            } else {
                let o = if delta >= 0 { "+" } else { "-" };
                let n = if self.eh_inteiro(alvo) {
                    format!("{}n", delta.abs())
                } else {
                    delta.abs().to_string()
                };
                self.linha(format!("{a} {o}= {n};"));
            }
        }
    }

    // ----- se e laços ------------------------------------------------------------------

    fn se_instr(&mut self, cond: &Expr, entao: &Bloco, senao: Option<&Instr>) {
        let c = self.e(cond);
        let cab = self.se(&c);
        let mut m = self.abrir(cab);
        self.instrs(&entao.instrucoes);
        let mut resto = senao;
        let mut aninhados = Vec::new();
        while let Some(s) = resto {
            match &s.tipo {
                InstrK::Se { cond, entao, senao } => {
                    let c = self.e(cond);
                    if self.tem_pre() {
                        // a condição precisa de instruções antes: `else` com `if` dentro
                        m = self.emendar(m, "else");
                        aninhados.push(m);
                        let cab = self.se(&c);
                        m = self.abrir(cab);
                    } else {
                        let cab = self.senao_se(&c);
                        m = self.emendar(m, cab);
                    }
                    self.instrs(&entao.instrucoes);
                    resto = senao.as_deref();
                }
                InstrK::Bloco(b) => {
                    m = self.emendar(m, "else");
                    self.instrs(&b.instrucoes);
                    resto = None;
                }
                _ => {
                    m = self.emendar(m, "else");
                    self.instr(s);
                    resto = None;
                }
            }
        }
        self.fechar(m);
        while let Some(a) = aninhados.pop() {
            self.fechar(a);
        }
    }

    /// Rótulo do JavaScript antes do laço.
    fn rotulo_js(&self, rotulo: Option<&Rotulo>) -> String {
        match rotulo {
            Some(r) if !self.py => format!("{}: ", r.nome),
            _ => String::new(),
        }
    }

    /// Prepara as bandeiras do Python para os saltos com rótulo vindos de laços de dentro.
    fn abrir_laco(
        &mut self,
        rotulo: Option<&Rotulo>,
        corpo: &Bloco,
        continua: Continua,
        valor: bool,
    ) {
        let mut l = Laco {
            rotulo: rotulo.map(|r| r.nome.clone()),
            bandeira_sustar: None,
            bandeira_continua: None,
            continua,
            valor,
            capturas: self.capturas_laco.len(),
        };
        if self.py {
            if let Some(r) = rotulo {
                let (s, c) = saltos_de_dentro(&corpo.instrucoes, &r.nome, 0);
                if s {
                    let b = format!("_sair_{}", r.nome);
                    self.linha(format!("{b} = False"));
                    l.bandeira_sustar = Some(b);
                }
                if c {
                    l.bandeira_continua = Some(format!("_pular_{}", r.nome));
                }
            }
        }
        self.lacos.push(l);
    }

    /// Anota as variáveis de `alvo` que alguma função anônima captura, quando
    /// estão dentro de um laço (Python).
    pub fn registrar_capturas(&mut self, alvo: &Alvo) {
        if self.lacos.is_empty() {
            return;
        }
        for d in alvo.nomes() {
            if self.a.capturadas.contains(&d.id) {
                let n = self.nome_decl(d);
                self.capturas_laco.push((d.id, n));
            }
        }
    }

    /// Começo do corpo de um laço (zera a bandeira do `continua rótulo`).
    fn inicio_corpo(&mut self) {
        if let Some(b) = self.lacos.last().and_then(|l| l.bandeira_continua.clone()) {
            self.linha(format!("{b} = False"));
        }
    }

    /// Fecha o laço e, no Python, repassa as bandeiras para os laços de fora.
    fn fechar_laco(&mut self, corpo: &Bloco) {
        if let Some(l) = self.lacos.pop() {
            self.capturas_laco.truncate(l.capturas);
        }
        if !self.py || self.lacos.is_empty() {
            return;
        }
        let n = self.lacos.len();
        for k in (0..n).rev() {
            let Some(r) = self.lacos[k].rotulo.clone() else {
                continue;
            };
            // `corpo` já é de um laço de dentro deste: todo salto para o rótulo conta
            let (s, c) = saltos_de_dentro(&corpo.instrucoes, &r, 1);
            let direto = k == n - 1;
            if s {
                if let Some(b) = self.lacos[k].bandeira_sustar.clone() {
                    let cab = self.se(&b);
                    let m = self.abrir(cab);
                    self.linha("break");
                    self.fechar(m);
                }
            }
            if c {
                if let Some(b) = self.lacos[k].bandeira_continua.clone() {
                    let cab = self.se(&b);
                    let m = self.abrir(cab);
                    if direto {
                        self.continuar_laco(n - 1);
                    } else {
                        self.linha("break");
                    }
                    self.fechar(m);
                }
            }
        }
    }

    pub fn enquanto(&mut self, cond: &Expr, corpo: &Bloco, rotulo: Option<&Rotulo>, valor: bool) {
        let c = self.e(cond);
        self.abrir_laco(rotulo, corpo, Continua::Simples, valor);
        let cab = if self.py {
            format!("while {c}")
        } else {
            format!("{}while ({})", self.rotulo_js(rotulo), sem_parenteses(&c))
        };
        let m = self.abrir(cab);
        self.inicio_corpo();
        self.instrs(&corpo.instrucoes);
        self.fechar(m);
        self.fechar_laco(corpo);
    }

    pub fn fazer(
        &mut self,
        corpo: &Bloco,
        cond: &Expr,
        rotulo: Option<&Rotulo>,
        repita: bool,
        valor: bool,
    ) {
        if self.py {
            let c = self.e(cond);
            let continuar = if repita {
                format!("not {}", self.parenteses_py_nao(&c))
            } else {
                c.clone()
            };
            self.abrir_laco(rotulo, corpo, Continua::Condicao(continuar.clone()), valor);
            let m = self.abrir("while True");
            self.inicio_corpo();
            self.instrs(&corpo.instrucoes);
            let sair = if repita {
                c
            } else {
                format!("not {}", self.parenteses_py_nao(&c))
            };
            let cab = self.se(&sair);
            let m2 = self.abrir(cab);
            self.linha("break");
            self.fechar(m2);
            self.fechar(m);
            self.fechar_laco(corpo);
        } else {
            self.abrir_laco(rotulo, corpo, Continua::Simples, valor);
            let m = self.abrir(format!("{}do", self.rotulo_js(rotulo)));
            self.instrs(&corpo.instrucoes);
            self.ind -= 1;
            let c = self.e(cond);
            let c = if repita {
                format!("!({})", sem_parenteses(&c))
            } else {
                sem_parenteses(&c).to_string()
            };
            self.linha(format!("}} while ({c});"));
            let _ = m;
            self.fechar_laco(corpo);
        }
    }

    /// Parênteses para pôr `not` na frente no Python.
    fn parenteses_py_nao(&self, c: &str) -> String {
        if c.contains(' ') && !(c.starts_with('(') && sem_parenteses(c).len() + 2 == c.len()) {
            format!("({c})")
        } else {
            c.to_string()
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn para_numerico(
        &mut self,
        var: &Decl,
        inicio: &Expr,
        fim: &Expr,
        passo: Option<&Expr>,
        corpo: &Bloco,
        rotulo: Option<&Rotulo>,
        valor: bool,
    ) {
        let n = self.nome_decl(var);
        let ini = self.e(inicio);
        // sinal do passo, quando é um literal
        let sinal = match passo {
            None => Some(1),
            Some(p) => literal_inteiro(p).map(|k| k.signum()),
        };
        if self.py {
            let cab = match (passo, sinal) {
                (None, _) => format!("for {n} in range({ini}, {})", self.mais_um_py(fim, 1)),
                (Some(p), Some(s)) if s != 0 => {
                    let ps = self.e(p);
                    format!("for {n} in range({ini}, {}, {ps})", self.mais_um_py(fim, s))
                }
                (Some(p), _) => {
                    let f = self.e(fim);
                    let ps = self.e(p);
                    format!("for {n} in gandr.de_ate({ini}, {f}, {ps})")
                }
            };
            self.abrir_laco(rotulo, corpo, Continua::Simples, valor);
            if self.a.capturadas.contains(&var.id) {
                self.capturas_laco.push((var.id, n.clone()));
            }
            let m = self.abrir(cab);
            self.inicio_corpo();
            self.instrs(&corpo.instrucoes);
            self.fechar(m);
            self.fechar_laco(corpo);
            return;
        }
        let f = self.e(fim);
        let rot = self.rotulo_js(rotulo);
        // sem tipo, o apoio confere que os limites são inteiros
        let inteiros = [Some(inicio), Some(fim), passo]
            .into_iter()
            .flatten()
            .all(|x| self.eh_inteiro(x));
        let (fim_s, decl_fim) = if !inteiros || self.fim_direto(fim, corpo) {
            (f, String::new())
        } else {
            let t = self.novo_temp("fim");
            (t.clone(), format!(", {t} = {f}"))
        };
        let cab = match (passo, sinal) {
            _ if !inteiros => {
                let ps = match passo {
                    Some(p) => format!(", {}", self.e(p)),
                    None => String::new(),
                };
                format!("{rot}for (const {n} of gandr.de_ate({ini}, {fim_s}{ps}))")
            }
            (None, _) => format!("{rot}for (let {n} = {ini}{decl_fim}; {n} <= {fim_s}; {n}++)"),
            (Some(p), Some(s)) if s != 0 => {
                let ps = self.e(p);
                let cmp = if s > 0 { "<=" } else { ">=" };
                format!("{rot}for (let {n} = {ini}{decl_fim}; {n} {cmp} {fim_s}; {n} += {ps})")
            }
            (Some(p), _) => {
                let ps = self.e(p);
                format!("{rot}for (const {n} of gandr.de_ate({ini}, {fim_s}, {ps}))")
            }
        };
        self.abrir_laco(rotulo, corpo, Continua::Simples, valor);
        let m = self.abrir(cab);
        self.instrs(&corpo.instrucoes);
        self.fechar(m);
        self.fechar_laco(corpo);
    }

    /// O fim do laço pode ir direto na condição do `for` do JavaScript: é simples
    /// e não muda de uma volta para outra.
    fn fim_direto(&self, fim: &Expr, corpo: &Bloco) -> bool {
        eh_simples(fim) && crate::comum::fixo_no_laco(fim, Some(corpo), self.a)
    }

    /// `fim + 1` (ou `fim - 1`) para o `range` do Python, simplificando literais.
    fn mais_um_py(&mut self, fim: &Expr, sinal: i64) -> String {
        if let Some(k) = literal_inteiro(fim) {
            return (k + sinal).to_string();
        }
        if let ExprK::Binaria(op, a, b) = &fim.tipo {
            if let Some(k) = literal_inteiro(b) {
                if (*op == OpBin::Sub && k == sinal) || (*op == OpBin::Soma && k == -sinal) {
                    return self.e(a);
                }
            }
        }
        let f = self.exp(fim, 11);
        if sinal > 0 {
            format!("{f} + 1")
        } else {
            format!("{f} - 1")
        }
    }

    pub fn para_cada(
        &mut self,
        alvo: &Alvo,
        iteravel: &Expr,
        corpo: &Bloco,
        rotulo: Option<&Rotulo>,
        valor: bool,
    ) {
        let rot = self.rotulo_js(rotulo);
        // intervalos simples viram `range` (Python) ou o `for` de C (JavaScript)
        if let (
            ExprK::Intervalo {
                inicio,
                fim,
                inclusivo,
                passo: None,
            },
            Alvo::Nome(d),
        ) = (&iteravel.tipo, alvo)
        {
            if self.eh_inteiro(inicio) && (self.py || self.eh_inteiro(fim)) {
                let n = self.nome_decl(d);
                let ini = self.e(inicio);
                let cab = if self.py {
                    let f = if *inclusivo {
                        self.mais_um_py(fim, 1)
                    } else {
                        self.e(fim)
                    };
                    format!("for {n} in range({ini}, {f})")
                } else {
                    let f = self.e(fim);
                    let (fim_s, decl_fim) = if self.fim_direto(fim, corpo) {
                        (f, String::new())
                    } else {
                        let t = self.novo_temp("fim");
                        (t.clone(), format!(", {t} = {f}"))
                    };
                    let cmp = if *inclusivo { "<=" } else { "<" };
                    format!("{rot}for (let {n} = {ini}{decl_fim}; {n} {cmp} {fim_s}; {n}++)")
                };
                self.abrir_laco(rotulo, corpo, Continua::Simples, valor);
                if self.py {
                    self.registrar_capturas(alvo);
                }
                let m = self.abrir(cab);
                self.inicio_corpo();
                self.instrs(&corpo.instrucoes);
                self.fechar(m);
                self.fechar_laco(corpo);
                return;
            }
        }
        let it = self.iteravel(alvo, iteravel, Some(corpo));
        if self.py {
            let (a, registro) = if tem_registro(alvo) {
                (self.novo_temp("item"), true)
            } else {
                (self.alvo_py(alvo), false)
            };
            self.abrir_laco(rotulo, corpo, Continua::Simples, valor);
            self.registrar_capturas(alvo);
            let m = self.abrir(format!("for {a} in {it}"));
            self.inicio_corpo();
            if registro {
                self.desestruturar_py(alvo, &a);
            }
            self.instrs(&corpo.instrucoes);
            self.fechar(m);
            self.fechar_laco(corpo);
        } else {
            let a = self.alvo_js(alvo);
            self.abrir_laco(rotulo, corpo, Continua::Simples, valor);
            let m = self.abrir(format!("{rot}for (const {a} of {it})"));
            self.instrs(&corpo.instrucoes);
            self.fechar(m);
            self.fechar_laco(corpo);
        }
    }

    /// O que o `for` percorre: chaves ou pares de dicionário, caracteres de texto.
    pub fn iteravel(&mut self, alvo: &Alvo, iteravel: &Expr, corpo: Option<&Bloco>) -> String {
        let it = self.exp(iteravel, 15);
        let copia = |s: String| {
            if !crate::comum::muda_no_laco(alvo, iteravel, corpo, self.a) {
                s
            } else if self.py {
                format!("list({s})")
            } else {
                format!("[...{s}]")
            }
        };
        match self.tipo(iteravel) {
            Tipo::Dicionario(..) => {
                let pares =
                    matches!(alvo, Alvo::Tupla(..)) && !self.a.para_chaves.contains(&iteravel.id);
                copia(match (self.py, pares) {
                    (true, true) => format!("{it}.items()"),
                    (true, false) => it,
                    (false, true) => it,
                    (false, false) => format!("{it}.keys()"),
                })
            }
            Tipo::Texto => format!("gandr.caracteres({it})"),
            Tipo::Conjunto(_) => copia(it),
            Tipo::Vetor(_) | Tipo::Tupla(_) => it,
            // sem tipo no programa: um nome sozinho percorre as chaves do dicionário
            _ if matches!(alvo, Alvo::Nome(_)) => format!("gandr.iterar({it})"),
            _ => format!("gandr.iterar_pares({it})"),
        }
    }

    pub fn para_c(
        &mut self,
        inicio: Option<&Instr>,
        cond: Option<&Expr>,
        passo: Option<&Instr>,
        corpo: &Bloco,
        rotulo: Option<&Rotulo>,
        valor: bool,
    ) {
        if self.py {
            if let Some(i) = inicio {
                self.instr(i);
            }
            let c = match cond {
                Some(c) => self.e(c),
                None => "True".into(),
            };
            let passo_linhas = match passo {
                Some(p) => self.capturar(|e| e.instr(p)),
                None => Vec::new(),
            };
            self.abrir_laco(rotulo, corpo, Continua::Passo(passo_linhas.clone()), valor);
            let m = self.abrir(format!("while {c}"));
            self.inicio_corpo();
            self.instrs(&corpo.instrucoes);
            for l in passo_linhas {
                self.linha(l);
            }
            self.fechar(m);
            self.fechar_laco(corpo);
            return;
        }
        let ini = match inicio {
            Some(i) => {
                let l = self.capturar(|e| e.instr(i));
                l.join(" ").trim_end_matches(';').to_string()
            }
            None => String::new(),
        };
        let c = match cond {
            Some(c) => sem_parenteses(&self.e(c)).to_string(),
            None => String::new(),
        };
        let p = match passo {
            Some(p) => {
                let l = self.capturar(|e| e.instr(p));
                l.join(" ").trim_end_matches(';').to_string()
            }
            None => String::new(),
        };
        let rot = self.rotulo_js(rotulo);
        self.abrir_laco(rotulo, corpo, Continua::Simples, valor);
        let m = self.abrir(format!("{rot}for ({ini}; {c}; {p})"));
        self.instrs(&corpo.instrucoes);
        self.fechar(m);
        self.fechar_laco(corpo);
    }

    /// Índice do laço que um `sustar`/`continua` (com ou sem rótulo) atinge.
    fn laco_alvo(&self, rotulo: Option<&Rotulo>) -> Option<usize> {
        match rotulo {
            None => self.lacos.len().checked_sub(1),
            Some(r) => self
                .lacos
                .iter()
                .rposition(|l| l.rotulo.as_deref() == Some(r.nome.as_str())),
        }
    }

    fn sustar(&mut self, rotulo: Option<&Rotulo>, valor: Option<&Expr>) {
        let f = self.fim_instr();
        if let Some(v) = valor {
            let s = self.e(v);
            self.linha(format!("return {s}{f}"));
            return;
        }
        let Some(k) = self.laco_alvo(rotulo) else {
            self.linha(format!("break{f}"));
            return;
        };
        if self.lacos[k].valor {
            let n = self.nulo();
            self.linha(format!("return {n}{f}"));
            return;
        }
        let ultimo = k + 1 == self.lacos.len();
        if self.py {
            if !ultimo {
                if let Some(b) = self.lacos[k].bandeira_sustar.clone() {
                    self.linha(format!("{b} = True"));
                }
            }
            self.linha("break");
        } else if ultimo || rotulo.is_none() {
            self.linha("break;");
        } else {
            self.linha(format!("break {};", rotulo.unwrap().nome));
        }
    }

    fn continua(&mut self, rotulo: Option<&Rotulo>) {
        let Some(k) = self.laco_alvo(rotulo) else {
            let f = self.fim_instr();
            self.linha(format!("continue{f}"));
            return;
        };
        let ultimo = k + 1 == self.lacos.len();
        if self.py {
            if ultimo {
                self.continuar_laco(k);
            } else {
                if let Some(b) = self.lacos[k].bandeira_continua.clone() {
                    self.linha(format!("{b} = True"));
                }
                self.linha("break");
            }
        } else if ultimo || rotulo.is_none() {
            self.linha("continue;");
        } else {
            self.linha(format!("continue {};", rotulo.unwrap().nome));
        }
    }

    /// `continue` do Python para o laço `k`, com o passo ou a condição antes.
    fn continuar_laco(&mut self, k: usize) {
        match self.lacos[k].continua.clone() {
            Continua::Simples => self.linha("continue"),
            Continua::Passo(linhas) => {
                for l in linhas {
                    self.linha(l);
                }
                self.linha("continue");
            }
            Continua::Condicao(c) => {
                let cab = self.se(&c);
                let m = self.abrir(cab);
                self.linha("continue");
                self.fechar(m);
                self.linha("break");
            }
        }
    }

    // ----- exceções --------------------------------------------------------------------

    /// O valor de `falhar`: um texto vira `Erro`.
    fn valor_de_erro(&mut self, e: &Expr) -> String {
        let v = self.e(e);
        if self.eh_texto(e) {
            if self.py {
                format!("gandr.Erro({v})")
            } else {
                format!("new gandr.Erro({v})")
            }
        } else {
            v
        }
    }

    fn tente(
        &mut self,
        corpo: &Bloco,
        pegues: &[Pegue],
        senao: Option<&Bloco>,
        finalmente: Option<&Bloco>,
    ) {
        if self.py {
            self.tente_py(corpo, pegues, senao, finalmente);
        } else {
            self.tente_js(corpo, pegues, senao, finalmente);
        }
    }

    fn tipos_pegue(&self, p: &Pegue) -> Vec<String> {
        p.tipo
            .iter()
            .chain(p.outros_tipos.iter())
            .filter_map(super::nome_tipo)
            .collect()
    }

    /// O filtro de `pegue ... quando`, já com o erro ligado ao nome do `pegue`: a
    /// condição roda antes de o bloco escolher este `pegue`, então o nome vem de uma
    /// função de um parâmetro, sem vazar para os outros `pegue`.
    fn filtro_pegue(&mut self, p: &Pegue, var: Option<&str>) -> Option<String> {
        let f = p.filtro.as_ref()?;
        let fe = self.e(f);
        Some(match (var, self.py) {
            (Some(v), true) => format!("(lambda {v}: {fe})(gandr.erro_de(_erro))"),
            (Some(v), false) => format!("(({v}) => {fe})(gandr.erro_de(_erro))"),
            (None, _) => format!("({fe})"),
        })
    }

    fn tente_py(
        &mut self,
        corpo: &Bloco,
        pegues: &[Pegue],
        senao: Option<&Bloco>,
        finalmente: Option<&Bloco>,
    ) {
        let mut m = self.abrir("try");
        self.instrs(&corpo.instrucoes);
        // erros do próprio Python (divisão por zero, índice) precisam virar erros
        // do Gandr antes de escolher o `pegue`
        let nativos = [
            "Erro",
            "ErroAritmetico",
            "ErroDeIndice",
            "ErroDeChave",
            "ErroDeTipo",
            "ErroDeNulo",
            "ErroDeEstouroDePilha",
        ];
        let geral = pegues.iter().any(|p| {
            if p.filtro.is_some() {
                // `except` não tem filtro: a escolha vira uma cadeia de `if`
                return true;
            }
            let t = self.tipos_pegue(p);
            t.is_empty() || t.iter().any(|n| nativos.contains(&n.as_str()))
        });
        if !pegues.is_empty() {
            if geral {
                m = self.emendar(m, "except Exception as _erro");
                let mut cadeia: Option<usize> = None;
                let mut capturou_tudo = false;
                for p in pegues {
                    let tipos = self.tipos_pegue(p);
                    let var = p.decl.as_ref().map(|d| self.nome_decl(d));
                    let cond = if tipos.is_empty() || tipos == ["Erro"] {
                        None
                    } else {
                        let ts: Vec<String> = tipos.iter().map(|t| self.nome_classe(t)).collect();
                        let alvo = if ts.len() == 1 {
                            ts[0].clone()
                        } else {
                            format!("({})", ts.join(", "))
                        };
                        Some(format!("isinstance(gandr.erro_de(_erro), {alvo})"))
                    };
                    let cond = match (cond, self.filtro_pegue(p, var.as_deref())) {
                        (Some(c), Some(f)) => Some(format!("{c} and {f}")),
                        (c, f) => c.or(f),
                    };
                    match (cond, cadeia) {
                        (Some(c), None) => {
                            let cab = self.se(&c);
                            cadeia = Some(self.abrir(cab));
                        }
                        (Some(c), Some(k)) => {
                            let cab = self.senao_se(&c);
                            cadeia = Some(self.emendar(k, cab));
                        }
                        (None, None) => {
                            capturou_tudo = true;
                        }
                        (None, Some(k)) => {
                            cadeia = Some(self.emendar(k, "else"));
                            capturou_tudo = true;
                        }
                    }
                    if let Some(v) = var {
                        self.linha(format!("{v} = gandr.erro_de(_erro)"));
                    }
                    self.instrs(&p.corpo.instrucoes);
                    if capturou_tudo {
                        break;
                    }
                }
                if let Some(k) = cadeia {
                    if !capturou_tudo {
                        let k = self.emendar(k, "else");
                        self.linha("raise");
                        self.fechar(k);
                    } else {
                        self.fechar(k);
                    }
                }
            } else {
                for p in pegues {
                    let tipos: Vec<String> = self
                        .tipos_pegue(p)
                        .iter()
                        .map(|t| self.nome_classe(t))
                        .collect();
                    let alvo = if tipos.len() == 1 {
                        tipos[0].clone()
                    } else {
                        format!("({})", tipos.join(", "))
                    };
                    let cab = match &p.decl {
                        Some(d) => format!("except {alvo} as {}", self.nome_decl(d)),
                        None => format!("except {alvo}"),
                    };
                    m = self.emendar(m, cab);
                    self.instrs(&p.corpo.instrucoes);
                }
            }
        }
        if let Some(b) = senao {
            m = self.emendar(m, "else");
            self.instrs(&b.instrucoes);
        }
        if let Some(b) = finalmente {
            m = self.emendar(m, "finally");
            self.instrs(&b.instrucoes);
        } else if pegues.is_empty() {
            m = self.emendar(m, "finally");
        }
        self.fechar(m);
    }

    fn tente_js(
        &mut self,
        corpo: &Bloco,
        pegues: &[Pegue],
        senao: Option<&Bloco>,
        finalmente: Option<&Bloco>,
    ) {
        let externo = senao.is_some() && finalmente.is_some();
        let mut mf = None;
        if externo {
            mf = Some(self.abrir("try"));
        }
        let ok = senao.map(|_| self.novo_temp("semErro"));
        if let Some(o) = &ok {
            self.linha(format!("let {o} = false;"));
        }
        let mut m = self.abrir("try");
        self.instrs(&corpo.instrucoes);
        if let Some(o) = &ok {
            self.linha(format!("{o} = true;"));
        }
        if !pegues.is_empty() {
            m = self.emendar(m, "catch (_erro)");
            let mut cadeia: Option<usize> = None;
            let mut capturou_tudo = false;
            for p in pegues {
                let tipos = self.tipos_pegue(p);
                let cond = if tipos.is_empty() || tipos == ["Erro"] {
                    None
                } else {
                    let cs: Vec<String> = tipos
                        .iter()
                        .map(|t| format!("gandr.erro_de(_erro) instanceof {}", self.nome_classe(t)))
                        .collect();
                    Some(cs.join(" || "))
                };
                let var = p.decl.as_ref().map(|d| self.nome_decl(d));
                let cond = match (cond, self.filtro_pegue(p, var.as_deref())) {
                    (Some(c), Some(f)) if c.contains(" || ") => Some(format!("({c}) && {f}")),
                    (Some(c), Some(f)) => Some(format!("{c} && {f}")),
                    (c, f) => c.or(f),
                };
                match (cond, cadeia) {
                    (Some(c), None) => {
                        let cab = self.se(&c);
                        cadeia = Some(self.abrir(cab));
                    }
                    (Some(c), Some(k)) => {
                        let cab = self.senao_se(&c);
                        cadeia = Some(self.emendar(k, cab));
                    }
                    (None, None) => capturou_tudo = true,
                    (None, Some(k)) => {
                        cadeia = Some(self.emendar(k, "else"));
                        capturou_tudo = true;
                    }
                }
                if let Some(d) = &p.decl {
                    let v = self.nome_decl(d);
                    self.linha(format!("const {v} = gandr.erro_de(_erro);"));
                }
                self.instrs(&p.corpo.instrucoes);
                if capturou_tudo {
                    break;
                }
            }
            if let Some(k) = cadeia {
                if !capturou_tudo {
                    let k = self.emendar(k, "else");
                    self.linha("throw _erro;");
                    self.fechar(k);
                } else {
                    self.fechar(k);
                }
            }
        }
        if let (Some(b), false) = (finalmente, externo) {
            m = self.emendar(m, "finally");
            self.instrs(&b.instrucoes);
        } else if pegues.is_empty() && finalmente.is_none() {
            m = self.emendar(m, "finally");
        }
        self.fechar(m);
        if let (Some(b), Some(o)) = (senao, &ok) {
            let cab = self.se(o);
            let k = self.abrir(cab);
            self.instrs(&b.instrucoes);
            self.fechar(k);
        }
        if let Some(mf) = mf {
            let mf = self.emendar(mf, "finally");
            if let Some(b) = finalmente {
                self.instrs(&b.instrucoes);
            }
            self.fechar(mf);
        }
    }

    // ----- módulos ---------------------------------------------------------------------

    fn eh_modulo_padrao(imp: &Importacao) -> bool {
        if imp.caminho {
            return false;
        }
        let n = gandr_diagnosticos::sem_acentos(&imp.modulo);
        gandr_semantica::nativas::MODULOS_PADRAO
            .iter()
            .chain(gandr_semantica::nativas::ESPACOS.iter())
            .any(|m| gandr_diagnosticos::sem_acentos(m) == n)
    }

    pub fn importar(&mut self, imp: &Importacao, reexportar: bool) {
        if Self::eh_modulo_padrao(imp) {
            return;
        }
        if imp.modulo.is_empty() {
            // `exportar { a, b como c }` sem `de`
            if let FormaImportacao::Nomes(v) = &imp.forma {
                if self.py {
                    for (n, _, d) in v {
                        let alias = self.atributo(&d.nome);
                        let orig = self.nome_global_texto(n);
                        if alias != orig {
                            self.linha(format!("{alias} = {orig}"));
                        }
                    }
                } else {
                    let p: Vec<String> = v
                        .iter()
                        .map(|(n, _, d)| {
                            let alias = d.nome.clone();
                            if &alias == n {
                                n.clone()
                            } else {
                                format!("{n} as {alias}")
                            }
                        })
                        .collect();
                    self.linha(format!("export {{ {} }};", p.join(", ")));
                }
            }
            return;
        }
        let Some(caminho) = self.caminho_modulo(&imp.modulo, imp.span_modulo) else {
            return;
        };
        if self.py {
            match &imp.forma {
                FormaImportacao::Modulo(d) | FormaImportacao::Tudo(d) => {
                    let n = self.nome_decl(d);
                    if n == caminho {
                        self.linha(format!("import {caminho}"));
                    } else {
                        self.linha(format!("import {caminho} as {n}"));
                    }
                }
                FormaImportacao::Nomes(v) => {
                    let p: Vec<String> = v
                        .iter()
                        .map(|(n, _, d)| {
                            let alias = self.nome_decl(d);
                            let orig = self.atributo(n);
                            if alias == orig {
                                orig
                            } else {
                                format!("{orig} as {alias}")
                            }
                        })
                        .collect();
                    self.linha(format!("from {caminho} import {}", p.join(", ")));
                }
            }
        } else {
            let pal = if reexportar { "export" } else { "import" };
            match &imp.forma {
                FormaImportacao::Modulo(d) | FormaImportacao::Tudo(d) => {
                    let n = self.nome_decl(d);
                    if reexportar {
                        self.linha(format!("export * as {n} from \"{caminho}\";"));
                    } else {
                        self.linha(format!("import * as {n} from \"{caminho}\";"));
                    }
                }
                FormaImportacao::Nomes(v) => {
                    let p: Vec<String> = v
                        .iter()
                        .map(|(n, _, d)| {
                            let alias = if reexportar {
                                d.nome.clone()
                            } else {
                                self.nome_decl(d)
                            };
                            if &alias == n {
                                n.clone()
                            } else {
                                format!("{n} as {alias}")
                            }
                        })
                        .collect();
                    self.linha(format!("{pal} {{ {} }} from \"{caminho}\";", p.join(", ")));
                }
            }
        }
    }

    fn exportar(&mut self, dentro: &Instr) {
        match &dentro.tipo {
            InstrK::Importar(imp) => self.importar(imp, true),
            InstrK::Var {
                alvo,
                valor,
                constante,
                ..
            } => self.var(alvo, valor.as_ref(), *constante, true),
            InstrK::Funcao(f) => self.funcao_decl(f, true),
            InstrK::Classe(c) => self.classe(c, true),
            _ => self.instr(dentro),
        }
    }

    // ----- laços como valor ------------------------------------------------------------

    /// O laço dentro de um laço usado como valor (o `sustar valor` vira `return`).
    pub fn laco_valor(&mut self, laco: &Instr) {
        match &laco.tipo {
            InstrK::Enquanto {
                cond,
                corpo,
                rotulo,
            } => self.enquanto(cond, corpo, rotulo.as_ref(), true),
            InstrK::Fazer {
                corpo,
                cond,
                rotulo,
            } => self.fazer(corpo, cond, rotulo.as_ref(), false, true),
            InstrK::Repita {
                corpo,
                cond,
                rotulo,
            } => self.fazer(corpo, cond, rotulo.as_ref(), true, true),
            InstrK::ParaNumerico {
                var,
                inicio,
                fim,
                passo,
                corpo,
                rotulo,
            } => self.para_numerico(
                var,
                inicio,
                fim,
                passo.as_ref(),
                corpo,
                rotulo.as_ref(),
                true,
            ),
            InstrK::ParaCada {
                alvo,
                iteravel,
                corpo,
                rotulo,
                ..
            } => self.para_cada(alvo, iteravel, corpo, rotulo.as_ref(), true),
            InstrK::ParaC {
                inicio,
                cond,
                passo,
                corpo,
                rotulo,
            } => self.para_c(
                inicio.as_deref(),
                cond.as_ref(),
                passo.as_deref(),
                corpo,
                rotulo.as_ref(),
                true,
            ),
            _ => self.instr(laco),
        }
    }

    /// `global` e `nonlocal` do Python no começo de uma função.
    pub fn declaracoes_escopo(&mut self, id: Id) {
        if !self.py {
            return;
        }
        if let Some(g) = self.n.globais.get(&id).cloned() {
            if !g.is_empty() {
                self.linha(format!("global {}", g.join(", ")));
            }
        }
        if let Some(g) = self.n.nao_locais.get(&id).cloned() {
            if !g.is_empty() {
                self.linha(format!("nonlocal {}", g.join(", ")));
            }
        }
    }
}

fn op_py(op: OpBin) -> &'static str {
    match op {
        OpBin::Soma => "+",
        OpBin::Sub => "-",
        OpBin::Mul => "*",
        OpBin::Div => "/",
        OpBin::DivInt => "//",
        OpBin::Resto => "%",
        OpBin::Pot => "**",
        OpBin::BitE => "&",
        OpBin::BitOu => "|",
        OpBin::BitXou => "^",
        OpBin::DeslEsq => "<<",
        OpBin::DeslDir => ">>",
        OpBin::Coalescencia => "??",
    }
}

pub fn op_js(op: OpBin) -> &'static str {
    match op {
        OpBin::DivInt => "/",
        o => op_py(o),
    }
}

pub fn literal_inteiro(e: &Expr) -> Option<i64> {
    match &e.tipo {
        ExprK::Inteiro(n) => Some(*n),
        ExprK::Unaria(OpUn::Neg, x) => match &x.tipo {
            ExprK::Inteiro(n) => n.checked_neg(),
            _ => None,
        },
        _ => None,
    }
}

fn tem_registro(a: &Alvo) -> bool {
    match a {
        Alvo::Registro(..) => true,
        Alvo::Nome(_) => false,
        Alvo::Tupla(v, _) => v.iter().any(tem_registro),
        Alvo::Vetor { itens, .. } => itens.iter().any(tem_registro),
    }
}

/// Há `sustar rótulo`/`continua rótulo` dentro de um laço interno (que precisa de bandeira)?
pub fn saltos_de_dentro(instrs: &[Instr], rotulo: &str, prof: usize) -> (bool, bool) {
    let mut r = (false, false);
    for i in instrs {
        let (s, c) = saltos_instr(i, rotulo, prof);
        r.0 |= s;
        r.1 |= c;
    }
    r
}

fn saltos_instr(i: &Instr, rotulo: &str, prof: usize) -> (bool, bool) {
    let rot = |r: &Option<Rotulo>| r.as_ref().is_some_and(|r| r.nome == rotulo);
    match &i.tipo {
        InstrK::Sustar(r) => (prof > 0 && rot(r), false),
        InstrK::SustarValor { rotulo: r, .. } => (prof > 0 && rot(r), false),
        InstrK::Continua(r) => (false, prof > 0 && rot(r)),
        InstrK::Enquanto { corpo, .. }
        | InstrK::Fazer { corpo, .. }
        | InstrK::Repita { corpo, .. }
        | InstrK::ParaNumerico { corpo, .. }
        | InstrK::ParaCada { corpo, .. }
        | InstrK::ParaC { corpo, .. }
        | InstrK::EnquantoVar { corpo, .. } => {
            saltos_de_dentro(&corpo.instrucoes, rotulo, prof + 1)
        }
        InstrK::Se { entao, senao, .. } | InstrK::SeVar { entao, senao, .. } => {
            let a = saltos_de_dentro(&entao.instrucoes, rotulo, prof);
            let b = match senao {
                Some(s) => saltos_instr(s, rotulo, prof),
                None => (false, false),
            };
            (a.0 || b.0, a.1 || b.1)
        }
        InstrK::Bloco(b) => saltos_de_dentro(&b.instrucoes, rotulo, prof),
        InstrK::Escolha { casos, padrao, .. } => {
            let mut r = (false, false);
            for c in casos {
                let x = saltos_de_dentro(&c.corpo.instrucoes, rotulo, prof);
                r = (r.0 || x.0, r.1 || x.1);
            }
            if let Some(b) = padrao {
                let x = saltos_de_dentro(&b.instrucoes, rotulo, prof);
                r = (r.0 || x.0, r.1 || x.1);
            }
            r
        }
        InstrK::Tente {
            corpo,
            pegues,
            senao,
            finalmente,
        } => {
            let mut r = saltos_de_dentro(&corpo.instrucoes, rotulo, prof);
            for p in pegues {
                let x = saltos_de_dentro(&p.corpo.instrucoes, rotulo, prof);
                r = (r.0 || x.0, r.1 || x.1);
            }
            for b in [senao, finalmente].into_iter().flatten() {
                let x = saltos_de_dentro(&b.instrucoes, rotulo, prof);
                r = (r.0 || x.0, r.1 || x.1);
            }
            r
        }
        InstrK::Tendo { corpo, .. } => saltos_de_dentro(&corpo.instrucoes, rotulo, prof),
        _ => (false, false),
    }
}
