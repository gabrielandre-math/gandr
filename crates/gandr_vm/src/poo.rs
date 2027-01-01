//! Classes, objetos e exceções em tempo de execução.

use crate::valor::{ClasseRt, Memo, Objeto};
use crate::Txt;
use crate::{Chave, Dic, Iterador, Valor};
use crate::{ErroExec, Resultado, Tratador, Vm};
use gandr_bytecode::ClasseDesc;
use gandr_diagnosticos::{
    sem_acentos, CAMPOS_ERRO, CAMPOS_MEDICAO, CAMPOS_REFLEXAO, CLASSES_ERRO, CLASSES_EXTRAS,
};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// Índices das classes de erro embutidas (mesma ordem de `CLASSES_ERRO`).
pub const ERRO: usize = 0;

fn nome_classe_erro(codigo: &str) -> &'static str {
    match codigo {
        "E3001" | "E3002" | "E3004" | "E3012" | "E3005" | "E3006" => "ErroAritmetico",
        "E3007" => "ErroDeIndice",
        "E3008" => "ErroDeChave",
        "E3010" => "ErroDeNulo",
        "E3011" => "ErroDeTipo",
        "E3003" => "ErroDeConversao",
        "E3040" => "ErroDeAssercao",
        "E3020" => "ErroDeEstouroDePilha",
        "E3060" => "ErroDeArquivo",
        _ => "Erro",
    }
}

/// Erros com explicação própria: um objeto de erro cuja classe declara os
/// campos `código` (um código de erro de execução do catálogo, como
/// `"E3009"`), `explicação` e `sugestão` (textos) aparece com eles no lugar
/// do E3050 genérico quando ninguém o trata. É assim que o módulo
/// `estruturas` explica, por exemplo, por que não dá para desempilhar de uma
/// pilha vazia.
fn didatico_do_erro(v: &Valor) -> (Option<&'static str>, Option<String>, Option<String>) {
    let Valor::Objeto(o) = v else {
        return (None, None, None);
    };
    if !o.classe.eh_erro {
        return (None, None, None);
    }
    let campo = |nome: &str| -> Option<String> {
        let i = o.posicao(nome)?;
        match &o.campos.borrow()[i] {
            Valor::Texto(t) if !t.is_empty() => Some(t.to_string()),
            _ => None,
        }
    };
    let codigo = campo("codigo").and_then(|c| {
        gandr_diagnosticos::CODIGOS
            .iter()
            .find(|e| e.codigo == c && c.starts_with("E3"))
            .map(|e| e.codigo)
    });
    (codigo, campo("explicacao"), campo("sugestao"))
}

pub(crate) fn erro_membro(o_que: &str, nome: &str) -> ErroExec {
    ErroExec::novo("E3061", format!("{o_que} não tem o membro `{nome}`"))
        .explicando("só existem os campos e métodos declarados na classe (e nas que ela herda)")
}

impl Vm {
    /// Cria as classes embutidas (erros, interfaces e `Reflexão`) nas primeiras globais.
    pub(crate) fn criar_embutidas(&mut self) {
        if self.embutidas.is_empty() {
            let mut lista: Vec<Rc<ClasseRt>> = Vec::new();
            for (i, (nome, pai)) in CLASSES_ERRO.iter().enumerate() {
                let pai = if pai.is_empty() {
                    None
                } else {
                    Some(lista[ERRO].clone())
                };
                let campos: Vec<Txt> = CAMPOS_ERRO.iter().map(|c| Txt::from(*c)).collect();
                let mut ancestrais = vec![i as u32];
                if let Some(p) = &pai {
                    ancestrais.extend(p.ancestrais.iter().copied());
                }
                lista.push(Rc::new(classe_vazia(
                    nome, i as u32, 0, pai, ancestrais, campos, true,
                )));
            }
            for (k, nome) in CLASSES_EXTRAS.iter().enumerate() {
                let g = (CLASSES_ERRO.len() + k) as u32;
                let (tipo, campos) = if *nome == "Reflexao" {
                    (2, CAMPOS_REFLEXAO.iter().map(|c| Txt::from(*c)).collect())
                } else if *nome == "Medicao" {
                    (2, CAMPOS_MEDICAO.iter().map(|c| Txt::from(*c)).collect())
                } else {
                    (1, Vec::new())
                };
                lista.push(Rc::new(classe_vazia(
                    nome,
                    g,
                    tipo,
                    None,
                    vec![g],
                    campos,
                    false,
                )));
            }
            self.embutidas = lista;
        }
        for (i, c) in self.embutidas.iter().enumerate() {
            if i < self.globais.len() && matches!(self.globais[i], Valor::Nulo | Valor::Ausente) {
                self.globais[i] = Valor::Classe(c.clone());
            }
        }
    }

    pub(crate) fn embutida(&self, nome: &str) -> Rc<ClasseRt> {
        self.embutidas
            .iter()
            .find(|c| &*c.nome == nome)
            .cloned()
            .unwrap_or_else(|| self.embutidas[ERRO].clone())
    }

    /// O número do último objeto criado (o próximo é este mais um).
    pub fn ultimo_id(&self) -> u64 {
        self.proximo_id
    }

    /// Conta `n` objetos criados fora da máquina (pelo código nativo), com os
    /// números seguintes ao último.
    pub fn avancar_ids(&mut self, n: u64) {
        self.proximo_id += n;
    }

    pub fn novo_objeto(
        &mut self,
        classe: &Rc<ClasseRt>,
        variante: Option<u16>,
        campos: Vec<Valor>,
    ) -> Valor {
        self.proximo_id += 1;
        self.contadores.alocacoes += 1;
        Valor::Objeto(self.monte.alocar(Objeto {
            classe: classe.clone(),
            id: self.proximo_id,
            variante,
            campos: RefCell::new(campos),
            marca: std::cell::Cell::new(0),
        }))
    }

    /// Cria um objeto de erro de uma classe embutida.
    pub fn objeto_erro(&mut self, classe: &str, mensagem: &str) -> Valor {
        let c = self.embutida(classe);
        let pilha = self.texto_pilha();
        self.novo_objeto(
            &c,
            None,
            vec![Valor::texto(mensagem), Valor::Nulo, Valor::texto(&pilha)],
        )
    }

    fn texto_pilha(&self) -> String {
        let mut s = String::new();
        for (f, sp) in self.pilha_de_chamadas() {
            if !s.is_empty() {
                s.push('\n');
            }
            let _ = sp;
            s.push_str(&format!("em {f}"));
        }
        s
    }

    /// Converte um erro de execução no objeto de erro que o `pegue` recebe.
    pub(crate) fn valor_do_erro(&mut self, e: &ErroExec) -> Valor {
        if let Some(v) = &e.valor {
            return v.clone();
        }
        let v = self.objeto_erro(nome_classe_erro(e.codigo), &e.mensagem);
        if let Valor::Objeto(o) = &v {
            self.erros_originais.push((o.clone(), e.clone()));
            if self.erros_originais.len() > 16 {
                self.erros_originais.remove(0);
            }
        }
        v
    }

    /// O erro da máquina que virou este objeto de erro (para `ajuda(erro)`
    /// explicar o código), se ainda estiver guardado.
    pub fn erro_original(&self, o: &crate::monte::Gc) -> Option<&ErroExec> {
        self.erros_originais
            .iter()
            .find(|(x, _)| crate::monte::Gc::ptr_eq(x, o))
            .map(|(_, e)| e)
    }

    /// O erro que `falhar` (ou `relançar`) lança com este valor.
    pub(crate) fn erro_lancado(&mut self, v: Valor, relancar: bool) -> ErroExec {
        if relancar {
            if let Valor::Objeto(o) = &v {
                if let Some((_, e)) = self
                    .erros_originais
                    .iter()
                    .find(|(x, _)| crate::monte::Gc::ptr_eq(x, o))
                {
                    let mut e = e.clone();
                    e.valor = Some(v.clone());
                    return e;
                }
            }
        }
        let v = match v {
            Valor::Texto(t) => self.objeto_erro("Erro", &t),
            v => v,
        };
        let mensagem = match &v {
            Valor::Objeto(o) if o.classe.eh_erro => {
                let pilha = self.texto_pilha();
                if let Some(i) = o.posicao("pilha") {
                    let mut c = o.campos.borrow_mut();
                    if matches!(&c[i], Valor::Texto(t) if t.is_empty())
                        || matches!(c[i], Valor::Nulo)
                    {
                        c[i] = Valor::texto(&pilha);
                    }
                }
                self.exibir(&v)
            }
            v => self.exibir(v),
        };
        let didatico = didatico_do_erro(&v);
        let mut e = ErroExec::novo(didatico.0.unwrap_or("E3050"), mensagem)
            .explicando("o erro foi lançado com `falhar` e nenhum `tente ... pegue` o tratou")
            .sugerindo("envolva a chamada num `tente` e trate o erro num `pegue`");
        if let Some(x) = didatico.1 {
            e.explicacao = Some(x);
        }
        if let Some(s) = didatico.2 {
            e.sugestao = Some(s);
        }
        e.com_valor(v)
    }

    // ----- definição de classes ------------------------------------------------

    pub(crate) fn definir_classe(&mut self, d: &ClasseDesc) -> Resultado<Valor> {
        let n = d.metodos.len() + d.tem_iniciar as usize;
        let mut fechos = self.pilha.split_off(self.pilha.len() - n);
        let iniciar = if d.tem_iniciar {
            Some(fechos.remove(0))
        } else {
            None
        };
        let classe_de = |vm: &Vm, g: u32| -> Option<Rc<ClasseRt>> {
            match vm.globais.get(g as usize) {
                Some(Valor::Classe(c)) => Some(c.clone()),
                _ => None,
            }
        };
        let pai = d.pai.and_then(|g| classe_de(self, g));
        let interfaces: Vec<Rc<ClasseRt>> = d
            .interfaces
            .iter()
            .filter_map(|g| classe_de(self, *g))
            .collect();
        let mesclas: Vec<Rc<ClasseRt>> = d
            .mesclas
            .iter()
            .filter_map(|g| classe_de(self, *g))
            .collect();
        let mut ancestrais = vec![d.global];
        let mut campos: Vec<Txt> = Vec::new();
        let mut iniciares = Vec::new();
        let mut metodos: HashMap<Txt, Valor> = HashMap::new();
        let mut obter = HashMap::new();
        let mut definir = HashMap::new();
        let mut restritos: HashMap<Txt, (u32, u8)> = HashMap::new();
        let mut reais = d.reais.clone();
        for i in &interfaces {
            ancestrais.extend(i.ancestrais.iter().copied());
            for (k, v) in &i.metodos {
                metodos.insert(k.clone(), v.clone());
            }
        }
        if let Some(p) = &pai {
            ancestrais.extend(p.ancestrais.iter().copied());
            campos.extend(p.campos.iter().cloned());
            iniciares.extend(p.iniciares.iter().cloned());
            for (k, v) in &p.metodos {
                metodos.insert(k.clone(), v.clone());
            }
            obter.extend(p.obter.iter().map(|(k, v)| (k.clone(), v.clone())));
            definir.extend(p.definir.iter().map(|(k, v)| (k.clone(), v.clone())));
            restritos.extend(p.restritos.iter().map(|(k, v)| (k.clone(), *v)));
            reais.extend(p.reais.iter().cloned());
        }
        for m in &mesclas {
            restritos.extend(m.restritos.iter().map(|(k, v)| (k.clone(), *v)));
            reais.extend(m.reais.iter().cloned());
            ancestrais.extend(m.ancestrais.iter().copied());
            for c in &m.campos {
                if !campos.contains(c) {
                    campos.push(c.clone());
                }
            }
            iniciares.extend(m.iniciares.iter().cloned());
            for (k, v) in &m.metodos {
                metodos.insert(k.clone(), v.clone());
            }
            obter.extend(m.obter.iter().map(|(k, v)| (k.clone(), v.clone())));
            definir.extend(m.definir.iter().map(|(k, v)| (k.clone(), v.clone())));
        }
        for c in &d.campos {
            if !campos.contains(c) {
                campos.push(c.clone());
            }
        }
        if let Some(f) = iniciar {
            iniciares.push(f);
        }
        for (nome, vis) in &d.restritos {
            restritos.insert(nome.clone(), (d.global, *vis));
        }
        let mut metodos_estaticos = HashMap::new();
        let mut nomes_metodos = Vec::new();
        let mut nomes_estaticos = Vec::new();
        for ((nome, estatico), f) in d.metodos.iter().zip(fechos) {
            if *estatico {
                nomes_estaticos.push(nome.clone());
                metodos_estaticos.insert(nome.clone(), f);
            } else if let Some(campo) = nome.strip_prefix("obter ") {
                obter.insert(Txt::from(campo), f);
            } else if let Some(campo) = nome.strip_prefix("definir ") {
                definir.insert(Txt::from(campo), f);
            } else {
                nomes_metodos.push(nome.clone());
                metodos.insert(nome.clone(), f);
            }
        }
        let indice = campos
            .iter()
            .enumerate()
            .map(|(i, c)| (c.clone(), i))
            .collect();
        let campos_reais = campos
            .iter()
            .take(64)
            .enumerate()
            .filter(|(_, c)| reais.contains(c))
            .fold(0, |m, (i, _)| m | 1 << i);
        let estaticos = d
            .estaticos
            .iter()
            .map(|s| (s.clone(), Valor::Nulo))
            .collect();
        let eh_erro = d.eh_erro || pai.as_ref().is_some_and(|p| p.eh_erro);
        let (vtabela, posicao_metodo) = ClasseRt::montar_vtabela(&metodos);
        let classe = ClasseRt {
            nome: d.nome.clone(),
            global: d.global,
            tipo: d.tipo,
            pai,
            ancestrais,
            campos,
            indice,
            iniciares,
            metodos,
            obter,
            definir,
            estaticos: RefCell::new(estaticos),
            metodos_estaticos,
            variantes: d.variantes.clone(),
            unitarias: RefCell::new(vec![None; d.variantes.len()]),
            abstrata: d.abstrata,
            eh_erro,
            decoradores: d.decoradores.clone(),
            decoradores_membros: d.decoradores_membros.clone(),
            nomes_metodos,
            nomes_estaticos,
            restritos,
            reais,
            campos_reais,
            serial: ClasseRt::novo_serial(),
            vtabela,
            posicao_metodo,
            molde: Default::default(),
            simples: Default::default(),
        };
        Ok(Valor::Classe(Rc::new(classe)))
    }

    // ----- construção -------------------------------------------------------------

    /// `Classe(args)`: a pilha tem [classe, args...]. Pode entrar no construtor.
    pub(crate) fn construir(&mut self, c: Rc<ClasseRt>, n: usize) -> Resultado<()> {
        self.construir_com(c, n, "construtor")
    }

    /// Como [`Self::construir`], com a versão do construtor pelo nome
    /// (`construtor(real)` quando ele é sobrecarregado).
    pub(crate) fn construir_com(
        &mut self,
        c: Rc<ClasseRt>,
        n: usize,
        construtor: &str,
    ) -> Resultado<()> {
        let inicio = self.pilha.len() - n - 1;
        match c.tipo {
            1 | 4 => {
                return Err(ErroExec::new_tipo(format!(
                    "não dá para criar objetos de {} {}",
                    if c.tipo == 1 {
                        "uma interface, como"
                    } else {
                        "uma mescla, como"
                    },
                    c.nome
                )))
            }
            3 => {
                return Err(ErroExec::new_tipo(format!(
                    "use uma das variantes de {} (por exemplo `{}.{}`)",
                    c.nome,
                    c.nome,
                    c.variantes.first().map(|v| &*v.0).unwrap_or("Variante")
                )))
            }
            _ => {}
        }
        if c.abstrata {
            return Err(ErroExec::new_tipo(format!(
                "a classe {} é abstrata; crie um objeto de uma classe filha",
                c.nome
            )));
        }
        if c.tipo == 0 && construtor == "construtor" {
            if let Some(s) = construtor_simples(&c) {
                if s.aridade == n + 1
                    && self.observador.is_none()
                    && !self.modo_referencia
                    && self.limite_passos.is_none()
                {
                    let obj = match self.instanciar_molde(&c) {
                        Some(o) => o,
                        None => self.instanciar(&c)?,
                    };
                    if self.cabe(s.instrucoes) && self.quadros.len() < self.limite_chamadas {
                        self.construir_simples(&s, inicio, obj);
                        return Ok(());
                    }
                    return self.construir_resto(c, n, construtor, inicio, obj);
                }
            }
        }
        let obj = self.instanciar(&c)?;
        self.construir_resto(c, n, construtor, inicio, obj)
    }

    /// O caminho do molde de [`Vm::instanciar`] sem passos extras: só para
    /// quem já conferiu que ninguém olha a execução.
    fn instanciar_molde(&mut self, c: &Rc<ClasseRt>) -> Option<Valor> {
        if c.eh_erro || c.iniciares.is_empty() {
            return None;
        }
        let molde = c.molde.borrow();
        let crate::valor::Molde::Pronto(m) = &*molde else {
            return None;
        };
        let n = self.contadores.passos;
        if (n | 0x3FF) < n + m.contadores.passos || m.campos.len() != c.campos.len() {
            return None;
        }
        let obj = self.novo_objeto(c, None, crate::valor::campos_copiados(&m.campos));
        self.somar_contadores(&m.contadores);
        if m.eventos > 0 {
            crate::coletor::candidato(&obj);
            crate::coletor::contar_eventos(m.eventos as u64 - 1);
        }
        Some(obj)
    }

    /// O mesmo que entrar no construtor simples, rodar e voltar: os mesmos
    /// campos, contadores e solturas, sem o quadro de chamada.
    fn construir_simples(
        &mut self,
        s: &crate::valor::ConstrutorSimples,
        inicio: usize,
        obj: Valor,
    ) {
        use crate::valor::FonteCampo;
        reais_na_entrada(s.reais, usize::MAX, &mut self.pilha[inicio..]);
        self.contadores.chamadas += 1;
        self.contar_passos(s.instrucoes);
        self.contadores.atribuicoes += s.guardas.len() as u64;
        if let Valor::Objeto(o) = &obj {
            for (fonte, i) in &s.guardas {
                let v = match fonte {
                    FonteCampo::Local(0) => obj.clone(),
                    FonteCampo::Local(k) => self.pilha[inicio + k].clone(),
                    FonteCampo::Valor(v) => v.clone(),
                };
                let velho = std::mem::replace(&mut o.campos.borrow_mut()[*i], v);
                drop(velho);
            }
        }
        // a volta solta o objeto (que o quadro ainda segura) e os argumentos
        crate::memoria::soltar(obj.clone());
        for v in self.pilha.drain(inicio + 1..) {
            crate::memoria::soltar(v);
        }
        self.pilha.pop();
        self.pilha.push(obj);
    }

    fn construir_resto(
        &mut self,
        c: Rc<ClasseRt>,
        n: usize,
        construtor: &str,
        inicio: usize,
        obj: Valor,
    ) -> Resultado<()> {
        let mut args = self.pilha.split_off(inicio + 1);
        self.pilha.pop();
        if c.tipo == 2 {
            reais_na_entrada(c.campos_reais, usize::MAX, &mut args);
            if let Valor::Objeto(o) = &obj {
                let mut campos = o.campos.borrow_mut();
                for (i, a) in args.into_iter().enumerate() {
                    if i < campos.len() && !matches!(a, Valor::Ausente) {
                        campos[i] = a;
                    }
                }
            }
            self.pilha.push(obj);
            return Ok(());
        }
        let metodo = match &self.ultimo_construtor {
            Some((s, nome, m)) if *s == c.serial && *nome == construtor => m.clone(),
            _ => {
                let m = c.metodo(construtor).cloned();
                if construtor == "construtor" {
                    self.ultimo_construtor = Some((c.serial, "construtor", m.clone()));
                }
                m
            }
        };
        match metodo {
            Some(Valor::Funcao(f)) => {
                self.pilha.push(Valor::Funcao(f.clone()));
                self.pilha.push(obj.clone());
                self.pilha.extend(args);
                self.entrar(f, n + 1)?;
                self.quadros.last_mut().unwrap().construcao = Some(obj);
            }
            _ if c.eh_erro => {
                if let Valor::Objeto(o) = &obj {
                    iniciar_erro(o, &args);
                }
                self.pilha.push(obj);
            }
            _ => {
                if args.iter().any(|a| !matches!(a, Valor::Ausente)) {
                    return Err(ErroExec::new_tipo(format!(
                        "a classe {} não tem construtor, então não recebe argumentos",
                        c.nome
                    )));
                }
                self.pilha.push(obj);
            }
        }
        Ok(())
    }

    /// Cria o objeto e roda os valores iniciais dos campos.
    pub fn instanciar(&mut self, c: &Rc<ClasseRt>) -> Resultado<Valor> {
        let campos = crate::valor::campos_novos(c.campos.len());
        let obj = self.novo_objeto(c, None, campos);
        if c.eh_erro {
            if let Valor::Objeto(o) = &obj {
                let mut cs = o.campos.borrow_mut();
                if let Some(i) = o.posicao("mensagem") {
                    cs[i] = Valor::texto("");
                }
                if let Some(i) = o.posicao("pilha") {
                    cs[i] = Valor::texto("");
                }
            }
        }
        if c.iniciares.is_empty() {
            return Ok(obj);
        }
        // Sem ninguém olhando passo a passo, os iniciares que só guardam
        // constantes viram uma cópia do molde (o mesmo resultado, os mesmos
        // contadores e as mesmas solturas que a volta de cada iniciar faz).
        let livre =
            self.observador.is_none() && !self.modo_referencia && self.limite_passos.is_none();
        if livre {
            let pronto = match &*c.molde.borrow() {
                crate::valor::Molde::Pronto(m) => Some(m.clone()),
                _ => None,
            };
            // a conferência do coletor cai a cada 1024 instruções: se ela
            // cairia dentro dos iniciares, eles rodam de verdade
            let passa = |m: &crate::valor::MoldeCampos| {
                let n = self.contadores.passos;
                (n | 0x3FF) >= n + m.contadores.passos
            };
            if let Some(m) = pronto.filter(|m| passa(m)) {
                if let Valor::Objeto(o) = &obj {
                    o.campos.borrow_mut().clone_from_slice(&m.campos);
                }
                self.somar_contadores(&m.contadores);
                if m.eventos > 0 {
                    crate::coletor::candidato(&obj);
                    crate::coletor::contar_eventos(m.eventos as u64 - 1);
                }
                return Ok(obj);
            }
        }
        let antes = self.contadores;
        let (eventos_antes, coletas_antes) = crate::coletor::marca_eventos();
        // sem o acelerador: o caminho existe para a conferência do coletor
        // cair dentro dos iniciares, e o código nativo não para nela
        let acelerador = if livre { self.acelerador.take() } else { None };
        let r = c
            .iniciares
            .clone()
            .iter()
            .try_for_each(|f| self.chamar(f, std::slice::from_ref(&obj)).map(drop));
        if acelerador.is_some() {
            self.acelerador = acelerador;
        }
        r?;
        let (eventos_depois, coletas_depois) = crate::coletor::marca_eventos();
        // uma coleta no meio zera a conta: a medida não serve, fica para o próximo
        if livre
            && coletas_antes == coletas_depois
            && matches!(*c.molde.borrow(), crate::valor::Molde::Desconhecido)
        {
            let molde = if iniciares_constantes(c) {
                let campos = match &obj {
                    Valor::Objeto(o) => o.campos.borrow().clone(),
                    _ => Vec::new(),
                };
                crate::valor::Molde::Pronto(Rc::new(crate::valor::MoldeCampos {
                    campos,
                    contadores: self.contadores.desde(&antes),
                    eventos: eventos_depois - eventos_antes,
                }))
            } else {
                crate::valor::Molde::Nao
            };
            *c.molde.borrow_mut() = molde;
        }
        Ok(obj)
    }

    /// Soma aos contadores o que um trecho já medido somaria.
    fn somar_contadores(&mut self, d: &crate::observar::Contadores) {
        let c = &mut self.contadores;
        c.passos += d.passos;
        c.comparacoes += d.comparacoes;
        c.atribuicoes += d.atribuicoes;
        c.acessos += d.acessos;
        c.chamadas += d.chamadas;
        c.alocacoes += d.alocacoes;
        c.trocas += d.trocas;
    }

    /// `super.nome(args)`: a pilha tem [classe mãe, isto, args...].
    pub(crate) fn chamar_super(&mut self, nome: &str, n: usize) -> Resultado<()> {
        let inicio = self.pilha.len() - n - 2;
        let Valor::Classe(pai) = self.pilha[inicio].clone() else {
            self.pilha.truncate(inicio);
            self.pilha.push(Valor::Nulo);
            return Ok(());
        };
        if let Some(Valor::Funcao(f)) = pai.metodo(nome).cloned() {
            self.pilha[inicio] = Valor::Funcao(f.clone());
            return self.entrar(f, n + 1);
        }
        let args = self.pilha.split_off(inicio + 2);
        let isto = self.pilha.pop().unwrap_or(Valor::Nulo);
        self.pilha.pop();
        let r = if nome == "construtor" {
            if pai.eh_erro {
                if let Valor::Objeto(o) = &isto {
                    iniciar_erro(o, &args);
                }
            }
            Valor::Nulo
        } else if nome == "paraTexto" {
            Valor::texto(&self.exibir(&isto))
        } else {
            return Err(erro_membro(&format!("a classe {}", pai.nome), nome));
        };
        self.pilha.push(r);
        Ok(())
    }

    // ----- membros ------------------------------------------------------------------

    /// Confere `privado` e `protegido` num acesso que o verificador não
    /// pôde conferir (objeto do tipo `qualquer`). `classe` é a global da
    /// classe em cujo corpo está o código que faz o acesso.
    pub(crate) fn conferir_visibilidade(
        &self,
        alvo: &Valor,
        nome: &str,
        classe: Option<u32>,
    ) -> Resultado<()> {
        let Valor::Objeto(o) = alvo else {
            return Ok(());
        };
        let Some(&(dona, vis)) = o.classe.restritos.get(nome) else {
            return Ok(());
        };
        let pode = match (vis, classe) {
            (_, Some(c)) if c == dona => true,
            (1, Some(c)) => matches!(
                self.globais.get(c as usize),
                Some(Valor::Classe(rt)) if rt.ancestrais.contains(&dona)
            ),
            _ => false,
        };
        if pode {
            return Ok(());
        }
        let nome_dona = match self.globais.get(dona as usize) {
            Some(Valor::Classe(rt)) => rt.nome.clone(),
            _ => o.classe.nome.clone(),
        };
        let (palavra, quem) = if vis == 2 {
            (
                "privado",
                format!("só os métodos de `{nome_dona}` podem usá-lo"),
            )
        } else {
            (
                "protegido",
                format!("só `{nome_dona}` e as classes que herdam dela podem usá-lo"),
            )
        };
        Err(
            ErroExec::novo("E3031", format!("`{nome}` é {palavra} em `{nome_dona}`"))
                .explicando(format!(
            "{quem}; o valor tem tipo `qualquer`, então a regra foi conferida durante a execução"
        ))
                .sugerindo("use um método público da classe, ou um `obter`"),
        )
    }

    /// `obj.nome`: a pilha tem [obj]. Pode entrar num acessor `obter`.
    pub(crate) fn obter_membro(&mut self, nome: &str) -> Resultado<()> {
        let v = self.pilha.pop().unwrap_or(Valor::Nulo);
        match &v {
            Valor::Objeto(o) => {
                if let Some(Valor::Funcao(f)) = o.classe.obter.get(nome).cloned() {
                    self.pilha.push(Valor::Funcao(f.clone()));
                    self.pilha.push(v.clone());
                    return self.entrar(f, 1);
                }
                if let Some(x) = o.campo(nome) {
                    self.pilha.push(x);
                    return Ok(());
                }
                if o.classe.metodos.contains_key(nome) {
                    return Err(ErroExec::new_tipo(format!(
                        "`{nome}` é um método; chame-o com `{nome}()`"
                    )));
                }
                Err(erro_membro(&o.classe.nome, nome))
            }
            Valor::Classe(c) => {
                if let Some(i) = c.variantes.iter().position(|x| &*x.0 == nome) {
                    let u = self.variante(c, i, Vec::new())?;
                    self.pilha.push(u);
                    return Ok(());
                }
                if let Some(x) = c.estatico(nome) {
                    self.pilha.push(x);
                    return Ok(());
                }
                if let Some(x) = c.metodo_estatico(nome) {
                    self.pilha.push(x);
                    return Ok(());
                }
                Err(erro_membro(&format!("a classe {}", c.nome), nome))
            }
            Valor::Nulo => Err(ErroExec::novo(
                "E3010",
                format!("o valor é nulo; não dá para ler `{nome}`"),
            )
            .sugerindo("confira com `!= nulo` antes, ou use `?.`")),
            Valor::Tupla(t) => match gandr_diagnosticos::ordinal(nome) {
                Some(i) if i < t.len() => {
                    let x = t[i].clone();
                    self.pilha.push(x);
                    Ok(())
                }
                Some(i) => Err(crate::indice_fora(i as i64, t.len(), "tupla")),
                None => Err(erro_membro("tupla", nome)),
            },
            Valor::Nativo(n) => match n
                .campo(nome)
                .or_else(|| n.campo(&gandr_diagnosticos::sem_acentos(nome)))
            {
                Some(x) => {
                    self.pilha.push(x);
                    Ok(())
                }
                None => Err(erro_membro(n.nome_tipo(), nome)),
            },
            v => Err(erro_membro(v.nome_tipo(), nome)),
        }
    }

    /// O valor no topo vai para `alvo.nome`, de um alvo sem tipo: o inteiro
    /// vira real se o campo foi declarado `real`. A pilha tem [alvo, valor].
    pub(crate) fn real_no_campo(&mut self, nome: &str) {
        let n = self.pilha.len();
        let Valor::Inteiro(x) = self.pilha[n - 1] else {
            return;
        };
        let classe = match &self.pilha[n - 2] {
            Valor::Objeto(o) => &o.classe,
            Valor::Classe(c) => c,
            _ => return,
        };
        if classe.reais.iter().any(|r| **r == *nome) {
            self.pilha[n - 1] = Valor::Real(x as f64);
        }
    }

    /// `obj.nome = valor`: a pilha tem [obj, valor].
    pub(crate) fn guardar_membro(&mut self, nome: &str) -> Resultado<()> {
        let val = self.pilha.pop().unwrap_or(Valor::Nulo);
        let alvo = self.pilha.pop().unwrap_or(Valor::Nulo);
        match &alvo {
            Valor::Objeto(o) => {
                if let Some(f) = o.classe.definir.get(nome).cloned() {
                    self.chamar(&f, &[alvo.clone(), val])?;
                    return Ok(());
                }
                match o.posicao(nome) {
                    Some(i) => {
                        o.campos.borrow_mut()[i] = val;
                        Ok(())
                    }
                    None => Err(erro_membro(&o.classe.nome, nome)),
                }
            }
            Valor::Classe(c) => {
                if c.guardar_estatico(nome, val) {
                    Ok(())
                } else {
                    Err(erro_membro(&format!("a classe {}", c.nome), nome))
                }
            }
            Valor::Nulo => Err(ErroExec::novo(
                "E3010",
                format!("o valor é nulo; não dá para guardar em `{nome}`"),
            )),
            v => Err(erro_membro(v.nome_tipo(), nome)),
        }
    }

    pub(crate) fn variante(
        &mut self,
        c: &Rc<ClasseRt>,
        i: usize,
        args: Vec<Valor>,
    ) -> Resultado<Valor> {
        let ncampos = c.variantes[i].1.len();
        if ncampos == 0 {
            if let Some(u) = c.unitarias.borrow()[i].clone() {
                return Ok(u);
            }
            let u = self.novo_objeto(c, Some(i as u16), Vec::new());
            c.unitarias.borrow_mut()[i] = Some(u.clone());
            return Ok(u);
        }
        let mut campos: Vec<Valor> = args
            .into_iter()
            .map(|a| {
                if matches!(a, Valor::Ausente) {
                    Valor::Nulo
                } else {
                    a
                }
            })
            .collect();
        campos.resize(ncampos, Valor::Nulo);
        Ok(self.novo_objeto(c, Some(i as u16), campos))
    }

    /// `alvo.nome(args)` para objetos, classes e valores embutidos.
    /// A pilha tem [alvo, args...]. Pode entrar num método.
    pub(crate) fn chamar_metodo_nome(&mut self, nome: &str, n: usize) -> Resultado<()> {
        let inicio = self.pilha.len() - n - 1;
        let alvo = self.pilha[inicio].clone();
        match &alvo {
            Valor::Objeto(o) => {
                if let Some(f) = o.classe.metodo(nome).cloned() {
                    self.pilha.insert(inicio, f.clone());
                    return self.chamar_valor(f, n + 1);
                }
                if let Some(f) = o.campo(nome) {
                    if matches!(
                        f,
                        Valor::Funcao(_) | Valor::Nativa(_) | Valor::Memo(_) | Valor::Objeto(_)
                    ) {
                        self.pilha[inicio] = f.clone();
                        return self.chamar_valor(f, n);
                    }
                }
                let args = self.pilha.split_off(inicio + 1);
                self.pilha.pop();
                let r = self.metodo_embutido_objeto(o, nome, args)?;
                self.pilha.push(r);
                Ok(())
            }
            Valor::Classe(c) => {
                if let Some(f) = c.metodo_estatico(nome) {
                    self.pilha[inicio] = f.clone();
                    return self.chamar_valor(f, n);
                }
                let args = self.pilha.split_off(inicio + 1);
                self.pilha.pop();
                let r = if let Some(i) = c.variantes.iter().position(|x| &*x.0 == nome) {
                    self.variante(c, i, args)?
                } else if c.tipo == 3 && (nome == "valores" || nome == "todos") {
                    let mut v = Vec::new();
                    for i in 0..c.variantes.len() {
                        if c.variantes[i].1.is_empty() {
                            v.push(self.variante(c, i, Vec::new())?);
                        }
                    }
                    Valor::vetor(v)
                } else if let Some(f) = c.estatico(nome) {
                    self.pilha.push(f.clone());
                    self.pilha.extend(args);
                    return self.chamar_valor(f, n);
                } else {
                    return Err(erro_membro(&format!("a classe {}", c.nome), nome));
                };
                self.pilha.push(r);
                Ok(())
            }
            Valor::Nulo => Err(ErroExec::novo(
                "E3010",
                format!("o valor é nulo; não dá para chamar `{nome}`"),
            )
            .sugerindo("confira com `!= nulo` antes, ou use `?.`")),
            v => {
                let codigo = crate::receptor_de(v);
                match codigo.and_then(|c| self.metodos_por_nome.get(&(c, sem_acentos(nome)))) {
                    Some(&i) => {
                        let args = self.pilha.split_off(inicio);
                        let g = self.metodos[i].f;
                        let r = g(self, &args)?;
                        self.pilha.push(r);
                        Ok(())
                    }
                    None => Err(ErroExec::new_tipo(format!(
                        "{} não tem o método `{nome}`",
                        v.nome_tipo()
                    ))),
                }
            }
        }
    }

    fn metodo_embutido_objeto(
        &mut self,
        o: &crate::monte::Gc,
        nome: &str,
        args: Vec<Valor>,
    ) -> Resultado<Valor> {
        if let Some(n) = self.gerador_de(o) {
            if let Some(r) = self.metodo_gerador(o, &n, nome) {
                return r;
            }
        }
        let c = &o.classe;
        Ok(match nome {
            "com" if c.tipo == 2 => {
                let mut campos = o.campos.borrow().clone();
                for (i, a) in args.into_iter().enumerate() {
                    if i < campos.len() && !matches!(a, Valor::Ausente) {
                        campos[i] = a;
                    }
                }
                self.novo_objeto(c, None, campos)
            }
            "nome" if c.tipo == 3 => match o.variante {
                Some(i) => Valor::Texto(c.variantes[i as usize].0.clone()),
                None => Valor::texto(""),
            },
            "ordinal" if c.tipo == 3 => Valor::Inteiro(o.variante.unwrap_or(0) as i64),
            "paraTexto" => Valor::texto(&self.exibir(&Valor::Objeto(o.clone()))),
            _ => return Err(erro_membro(&c.nome, nome)),
        })
    }

    /// Chama `f` com a pilha já arrumada como [f, args(n)].
    pub(crate) fn chamar_valor(&mut self, f: Valor, n: usize) -> Resultado<()> {
        match f {
            Valor::Funcao(c) => self.entrar(c, n),
            f => {
                let args = self.pilha.split_off(self.pilha.len() - n);
                self.pilha.pop();
                let r = self.chamar(&f, &args)?;
                self.pilha.push(r);
                Ok(())
            }
        }
    }

    /// Método de operador definido pela classe do objeto.
    pub(crate) fn operador(&self, v: &Valor, nome: &str) -> Option<Valor> {
        match v {
            Valor::Objeto(o) => o.classe.metodo(nome).cloned(),
            _ => None,
        }
    }

    /// Compara dois objetos com `operador <` ou `comparar`.
    pub fn comparar_objetos(
        &mut self,
        a: &Valor,
        b: &Valor,
    ) -> Resultado<Option<std::cmp::Ordering>> {
        if let Some(f) = self.operador(a, "comparar") {
            let r = self.chamar(&f, &[a.clone(), b.clone()])?;
            return Ok(match r {
                Valor::Inteiro(n) => Some(n.cmp(&0)),
                _ => None,
            });
        }
        if let Some(f) = self.operador(a, "operador <") {
            let menor = matches!(
                self.chamar(&f, &[a.clone(), b.clone()])?,
                Valor::Logico(true)
            );
            if menor {
                return Ok(Some(std::cmp::Ordering::Less));
            }
            let maior = matches!(
                self.chamar(&f, &[b.clone(), a.clone()])?,
                Valor::Logico(true)
            );
            return Ok(Some(if maior {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }));
        }
        Ok(a.comparar(b))
    }

    /// Comparação geral (usada por `ordenar`, `máximo` e afins).
    pub fn comparar_valores(
        &mut self,
        a: &Valor,
        b: &Valor,
    ) -> Resultado<Option<std::cmp::Ordering>> {
        if matches!(a, Valor::Objeto(_)) {
            self.comparar_objetos(a, b)
        } else {
            Ok(a.comparar(b))
        }
    }

    /// Igualdade com `operador ==` quando a classe o define. Ele só vale entre
    /// dois objetos, e vale também para os que estão dentro de uma coleção.
    pub fn igual_valores(&mut self, a: &Valor, b: &Valor) -> Resultado<bool> {
        a.igual_com(b, &mut |x, y| {
            let Some(f) = self.operador(x, "operador ==") else {
                return Ok(None);
            };
            let r = self.chamar(&f, &[x.clone(), y.clone()])?;
            Ok(Some(matches!(r, Valor::Logico(true))))
        })
    }

    /// Texto de um valor usando o `paraTexto` dos objetos.
    pub fn exibir_r(&mut self, v: &Valor) -> Resultado<String> {
        self.exibir_modo(v, false)
    }

    pub fn exibir_modo(&mut self, v: &Valor, literal: bool) -> Resultado<String> {
        if !literal {
            let mut s = String::new();
            if crate::valor::exibir_simples_em(&mut s, v) {
                return Ok(s);
            }
        }
        if !contem_objeto(v) {
            return Ok(if literal {
                v.exibir_literal(&self.nomes_nativas)
            } else {
                self.exibir(v)
            });
        }
        let nomes = self.nomes_nativas.clone();
        let mut erro = None;
        let s = v.exibir_com(&nomes, literal, &mut |x| {
            if erro.is_some() {
                return None;
            }
            let Valor::Objeto(o) = x else { return None };
            let f = o.classe.metodos.get("paraTexto")?.clone();
            match self.chamar(&f, std::slice::from_ref(x)) {
                Ok(Valor::Texto(t)) => Some(t.to_string()),
                Ok(v) => Some(v.exibir(&nomes)),
                Err(e) => {
                    erro = Some(e);
                    None
                }
            }
        });
        match erro {
            Some(e) => Err(e),
            None => Ok(s),
        }
    }

    // ----- iteração e outros ------------------------------------------------------

    /// Iterador para `para cada` sobre um objeto.
    pub(crate) fn iterador_objeto(&mut self, v: Valor) -> Resultado<Iterador> {
        let Valor::Objeto(o) = &v else { unreachable!() };
        if self.gerador_de(o).is_some() {
            return Ok(Iterador::Objeto(v.clone()));
        }
        if let Some(f) = metodo_flex(o, "iterador") {
            let it = self.chamar(&f, std::slice::from_ref(&v))?;
            return match &it {
                Valor::Objeto(_) => Ok(Iterador::Objeto(it)),
                Valor::Vetor(x) => Ok(Iterador::Vetor(x.clone(), 0)),
                _ => Err(ErroExec::new_tipo(
                    "`iterador()` precisa devolver um iterador",
                )),
            };
        }
        if metodo_flex(o, "temProximo").is_some() {
            return Ok(Iterador::Objeto(v.clone()));
        }
        Err(ErroExec::new_tipo(format!(
            "não dá para percorrer um objeto de {} com `para cada`",
            o.classe.nome
        ))
        .sugerindo("implemente a interface Iterável (método `iterador()`) ou Iterador (`temProximo()` e `proximo()`)"))
    }

    pub(crate) fn proximo_objeto(&mut self, it: &Valor) -> Resultado<Option<Valor>> {
        let Valor::Objeto(o) = it else {
            return Ok(None);
        };
        if let Some(n) = self.gerador_de(o) {
            return self.gerador_proximo(&n);
        }
        let tem = metodo_flex(o, "temProximo")
            .ok_or_else(|| erro_membro(&o.classe.nome, "temProximo"))?;
        let prox =
            metodo_flex(o, "proximo").ok_or_else(|| erro_membro(&o.classe.nome, "proximo"))?;
        if !matches!(
            self.chamar(&tem, std::slice::from_ref(it))?,
            Valor::Logico(true)
        ) {
            return Ok(None);
        }
        Ok(Some(self.chamar(&prox, std::slice::from_ref(it))?))
    }

    pub(crate) fn chamar_memo(&mut self, m: &Rc<Memo>, args: Vec<Valor>) -> Resultado<Valor> {
        let chave = args
            .iter()
            .map(Chave::de)
            .collect::<Option<Vec<_>>>()
            .map(Chave::Tupla);
        if let Some(k) = &chave {
            if let Some(v) = m.cache.borrow().get(k) {
                return Ok(v.clone());
            }
        }
        let r = self.chamar(&m.funcao, &args)?;
        if let Some(k) = chave {
            m.cache.borrow_mut().insert(k, r.clone());
            m.presos
                .borrow_mut()
                .extend(args.into_iter().filter(|a| matches!(a, Valor::Objeto(_))));
        }
        Ok(r)
    }

    pub(crate) fn novo_tratador(&mut self, ip: usize) {
        self.tratadores.push(Tratador {
            quadro: self.quadros.len() - 1,
            pilha: self.pilha.len(),
            ip,
        });
    }

    /// Registro `Medição` com os contadores de um trecho e o tempo em milissegundos.
    pub fn nova_medicao(&mut self, c: &crate::Contadores, tempo_ms: f64) -> Valor {
        let n = |x: u64| Valor::Inteiro(x.min(i64::MAX as u64) as i64);
        let campos = vec![
            n(c.comparacoes),
            n(c.trocas),
            n(c.atribuicoes),
            n(c.acessos),
            n(c.chamadas),
            n(c.alocacoes),
            n(c.passos),
            Valor::Real(tempo_ms),
        ];
        let r = self.embutida("Medicao");
        self.novo_objeto(&r, None, campos)
    }

    /// Registro `Reflexão` com o que se sabe de uma classe (ou da classe de um objeto).
    pub fn refletir(&mut self, v: &Valor) -> Valor {
        let c = match v {
            Valor::Objeto(o) => Some(o.classe.clone()),
            Valor::Classe(c) => Some(c.clone()),
            _ => None,
        };
        let textos =
            |xs: &[Txt]| Valor::vetor(xs.iter().map(|x| Valor::Texto(x.clone())).collect());
        let campos = match &c {
            Some(c) => {
                let mut ms: Vec<Txt> = c.nomes_metodos.clone();
                ms.extend(c.nomes_estaticos.iter().cloned());
                let mut d = Dic::default();
                for (n, ds) in &c.decoradores_membros {
                    let k = Valor::Texto(n.clone());
                    if let Some(ch) = Chave::de(&k) {
                        d.inserir(ch, k, textos(ds));
                    }
                }
                let mut todos_campos = c.campos.clone();
                for e in c.estaticos.borrow().keys() {
                    if !todos_campos.contains(e) {
                        todos_campos.push(e.clone());
                    }
                }
                vec![
                    Valor::Texto(c.nome.clone()),
                    Valor::texto(c.tipo_nome()),
                    c.pai
                        .as_ref()
                        .map(|p| Valor::Texto(p.nome.clone()))
                        .unwrap_or(Valor::Nulo),
                    textos(&todos_campos),
                    textos(&ms),
                    textos(&c.decoradores),
                    Valor::Dicionario(Rc::new(RefCell::new(d))),
                ]
            }
            None => vec![
                Valor::texto(v.nome_tipo()),
                Valor::texto("primitivo"),
                Valor::Nulo,
                Valor::vetor(Vec::new()),
                Valor::vetor(Vec::new()),
                Valor::vetor(Vec::new()),
                Valor::Dicionario(Rc::default()),
            ],
        };
        let r = self.embutida("Reflexao");
        self.novo_objeto(&r, None, campos)
    }
}

fn metodo_flex(o: &Objeto, nome: &str) -> Option<Valor> {
    if let Some(f) = o.classe.metodo(nome) {
        return Some(f.clone());
    }
    let alvo = sem_acentos(nome);
    o.classe
        .metodos
        .iter()
        .find(|(k, _)| sem_acentos(k) == alvo)
        .map(|(_, v)| v.clone())
}

fn iniciar_erro(o: &Objeto, args: &[Valor]) {
    let mut cs = o.campos.borrow_mut();
    if let (Some(a), Some(i)) = (args.first(), o.posicao("mensagem")) {
        if !matches!(a, Valor::Ausente) {
            cs[i] = a.clone();
        }
    }
    if let (Some(a), Some(i)) = (args.get(1), o.posicao("causa")) {
        if !matches!(a, Valor::Ausente) {
            cs[i] = a.clone();
        }
    }
}

/// Há algum objeto dentro de `v`? Percorre com uma lista de pendentes e
/// lembra as coleções já vistas, então ciclos e aninhamentos fundos não
/// usam a pilha do Rust.
pub(crate) fn contem_objeto(v: &Valor) -> bool {
    match v {
        Valor::Objeto(_) => return true,
        Valor::Vetor(_)
        | Valor::Tupla(_)
        | Valor::Dicionario(_)
        | Valor::Conjunto(_)
        | Valor::Celula(_) => {}
        _ => return false,
    }
    let mut pendentes = vec![v.clone()];
    let mut vistos = std::collections::HashSet::new();
    while let Some(x) = pendentes.pop() {
        if let Some(e) = x.endereco() {
            if !vistos.insert(e) {
                continue;
            }
        }
        match &x {
            Valor::Objeto(_) => return true,
            Valor::Vetor(v) => pendentes.extend(v.borrow().iter().cloned()),
            Valor::Tupla(t) => pendentes.extend(t.iter().cloned()),
            Valor::Dicionario(d) => {
                for (k, v) in &d.borrow().entradas {
                    pendentes.push(k.clone());
                    pendentes.push(v.clone());
                }
            }
            Valor::Conjunto(d) => {
                pendentes.extend(d.borrow().entradas.iter().map(|(k, _)| k.clone()))
            }
            Valor::Celula(c) => pendentes.push(c.borrow().clone()),
            _ => {}
        }
    }
    false
}

pub(crate) fn classe_vazia(
    nome: &str,
    global: u32,
    tipo: u8,
    pai: Option<Rc<ClasseRt>>,
    ancestrais: Vec<u32>,
    campos: Vec<Txt>,
    eh_erro: bool,
) -> ClasseRt {
    let indice = campos
        .iter()
        .enumerate()
        .map(|(i, c)| (c.clone(), i))
        .collect();
    ClasseRt {
        nome: Txt::from(nome),
        global,
        tipo,
        pai,
        ancestrais,
        campos,
        indice,
        iniciares: Vec::new(),
        metodos: HashMap::new(),
        obter: HashMap::new(),
        definir: HashMap::new(),
        estaticos: RefCell::new(HashMap::new()),
        metodos_estaticos: HashMap::new(),
        variantes: Vec::new(),
        unitarias: RefCell::new(Vec::new()),
        abstrata: false,
        eh_erro,
        decoradores: Vec::new(),
        decoradores_membros: Vec::new(),
        nomes_metodos: Vec::new(),
        nomes_estaticos: Vec::new(),
        restritos: HashMap::new(),
        reais: Vec::new(),
        campos_reais: 0,
        serial: ClasseRt::novo_serial(),
        vtabela: Vec::new(),
        posicao_metodo: HashMap::new(),
        molde: Default::default(),
        simples: Default::default(),
    }
}

pub(crate) fn memorizar(f: Valor) -> Valor {
    Valor::Memo(Rc::new(Memo {
        funcao: f,
        cache: RefCell::new(Default::default()),
        presos: RefCell::new(Vec::new()),
    }))
}

/// Os iniciares da classe só guardam constantes nos campos do objeto
/// (`isto.campo = constante` em seguida, e a volta)? Então o resultado e os
/// contadores são sempre os mesmos e podem virar um molde.
fn iniciares_constantes(c: &ClasseRt) -> bool {
    if c.eh_erro || c.tipo != 0 || !c.definir.is_empty() {
        return false;
    }
    c.iniciares.iter().all(|f| match f {
        Valor::Funcao(f) if f.capturas.is_empty() => codigo_constante(&f.proto),
        _ => false,
    })
}

fn codigo_constante(p: &gandr_bytecode::Proto) -> bool {
    use gandr_bytecode::Op;
    if p.aridade != 1 || p.variadico {
        return false;
    }
    let cod = &p.codigo;
    let mut i = 0;
    while i + 2 < cod.len() {
        let constante = matches!(
            cod[i + 1],
            Op::Const(_) | Op::Nulo | Op::Verdadeiro | Op::Falso
        );
        if matches!(cod[i], Op::CarregaLocal(0))
            && constante
            && matches!(cod[i + 2], Op::GuardaNome(_))
        {
            i += 3;
        } else {
            break;
        }
    }
    i + 1 == cod.len() && matches!(cod[i], Op::RetornaNulo)
}

/// Para o código nativo: o construtor simples da classe (ver
/// [`crate::valor::ConstrutorSimples`]) e os campos iniciais já medidos (o
/// molde), quando a classe tem os dois. Com eles, `novo` vira uma cópia do
/// molde mais as guardas, com os mesmos contadores do interpretador.
pub fn novo_simples(
    c: &Rc<ClasseRt>,
) -> Option<(
    Rc<crate::valor::ConstrutorSimples>,
    Rc<crate::valor::MoldeCampos>,
)> {
    if c.tipo != 0 || c.abstrata || c.eh_erro {
        return None;
    }
    let s = construtor_simples(c)?;
    let m = match &*c.molde.borrow() {
        crate::valor::Molde::Pronto(m) => m.clone(),
        _ if c.iniciares.is_empty() => Rc::new(crate::valor::MoldeCampos {
            campos: vec![Valor::Nulo; c.campos.len()],
            contadores: Default::default(),
            eventos: 0,
        }),
        _ => return None,
    };
    (m.campos.len() == c.campos.len()).then_some((s, m))
}

/// Para o código nativo: um objeto comum novo no monte `monte`, com o número
/// `id` (que a máquina avança depois com [`Vm::avancar_ids`]).
pub fn objeto_novo_com(
    monte: &crate::monte::Monte,
    classe: Rc<ClasseRt>,
    id: u64,
    campos: Vec<Valor>,
) -> crate::monte::Gc {
    monte.alocar(Objeto {
        classe,
        id,
        variante: None,
        campos: RefCell::new(campos),
        marca: std::cell::Cell::new(0),
    })
}

/// O construtor da classe, se ele só guarda argumentos e constantes nos
/// campos do próprio objeto (guardas fixas, sem `definir`, sem padrões).
/// Troca por real cada inteiro de `args` que chega num parâmetro marcado em
/// `reais` (veja `Proto::reais`); os que passam de `ultimo` são dele.
#[inline(always)]
pub(crate) fn reais_na_entrada(reais: u64, ultimo: usize, args: &mut [Valor]) {
    if reais == 0 {
        return;
    }
    for (i, v) in args.iter_mut().enumerate() {
        if let Valor::Inteiro(n) = v {
            let i = i.min(ultimo) as u32;
            if reais.checked_shr(i).is_some_and(|r| r & 1 == 1) {
                *v = Valor::Real(*n as f64);
            }
        }
    }
}

fn construtor_simples(c: &Rc<ClasseRt>) -> Option<Rc<crate::valor::ConstrutorSimples>> {
    if let Some(r) = &*c.simples.borrow() {
        return r.clone();
    }
    let r = analisar_construtor(c).map(Rc::new);
    *c.simples.borrow_mut() = Some(r.clone());
    r
}

fn analisar_construtor(c: &Rc<ClasseRt>) -> Option<crate::valor::ConstrutorSimples> {
    use crate::valor::FonteCampo;
    use gandr_bytecode::{Constante, Op};
    if c.abstrata || c.eh_erro {
        return None;
    }
    let f = match c.metodo("construtor") {
        Some(Valor::Funcao(f)) if f.capturas.is_empty() => f.clone(),
        _ => return None,
    };
    let p = &f.proto;
    let aridade = p.aridade as usize;
    if p.variadico
        || p.obrigatorios as usize != aridade
        || (p.nlocais as usize) > aridade
        || !p.dinamicos.is_empty()
        || aridade == 0
    {
        return None;
    }
    let cod = &p.codigo;
    let mut guardas = Vec::new();
    let mut i = 0;
    while i + 2 < cod.len() {
        if !matches!(cod[i], Op::CarregaLocal(0)) {
            return None;
        }
        let fonte = match cod[i + 1] {
            Op::CarregaLocal(k) if (k as usize) < aridade => FonteCampo::Local(k as usize),
            Op::Nulo => FonteCampo::Valor(Valor::Nulo),
            Op::Verdadeiro => FonteCampo::Valor(Valor::Logico(true)),
            Op::Falso => FonteCampo::Valor(Valor::Logico(false)),
            Op::Const(k) => match p.constantes.get(k as usize)? {
                Constante::Inteiro(n) => FonteCampo::Valor(Valor::Inteiro(*n)),
                Constante::Real(r) => FonteCampo::Valor(Valor::Real(*r)),
                Constante::Caractere(x) => FonteCampo::Valor(Valor::Caractere(*x)),
                _ => return None,
            },
            _ => return None,
        };
        let nome = match cod[i + 2] {
            Op::GuardaNome(k) => match p.constantes.get(k as usize)? {
                Constante::Texto(t) => t.clone(),
                _ => return None,
            },
            _ => return None,
        };
        if c.definir.contains_key(&*nome) {
            return None;
        }
        let campo = c.indice.get(&*nome).copied()?;
        guardas.push((fonte, campo));
        i += 3;
    }
    if i + 1 != cod.len() || !matches!(cod[i], Op::RetornaNulo) {
        return None;
    }
    Some(crate::valor::ConstrutorSimples {
        aridade,
        reais: p.reais,
        instrucoes: cod.len() as u64,
        guardas,
    })
}
