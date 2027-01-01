//! Expressões de POO: membros, chamadas de métodos, construção de objetos,
//! `super`, `é`, conjuntos, operadores redefinidos e iteradores em classes.

use super::poo::*;
use super::*;
use crate::tipos::RefClasse;

impl<'c> Verificador<'c> {
    // ----- visibilidade ------------------------------------------------------

    pub(super) fn pode_ver(&self, dona: u32, vis: Visibilidade) -> bool {
        match vis {
            Visibilidade::Publico => true,
            Visibilidade::Privado => self.classe_atual.iter().any(|&c| self.dentro_de(c, dona)),
            Visibilidade::Protegido => self
                .classe_atual
                .iter()
                .any(|&c| self.dentro_de(c, dona) || self.ctx.eh_subtipo(c, dona)),
        }
    }

    /// `c` é `dona` ou está aninhada nela (direto ou por outra aninhada):
    /// uma classe aninhada vê os membros privados da classe de fora.
    pub(super) fn dentro_de(&self, c: u32, dona: u32) -> bool {
        let mut atual = Some(c);
        while let Some(a) = atual {
            if a == dona {
                return true;
            }
            atual = self.ctx.classes.get(a as usize).and_then(|i| i.externa);
        }
        false
    }

    /// Uma classe aninhada privada (ou protegida) só aparece dentro da
    /// classe de fora; fora dela, é erro citar seu nome.
    pub(super) fn conferir_aninhada(&mut self, c: u32, span: Span) {
        let info = &self.ctx.classes[c as usize];
        let Some(fora) = info.externa else {
            return;
        };
        let vis = info.vis;
        if self.pode_ver(fora, vis) {
            return;
        }
        let nome = info.nome.clone();
        let de_fora = self.ctx.classes[fora as usize].nome.clone();
        let palavra = if vis == Visibilidade::Privado {
            "privada"
        } else {
            "protegida"
        };
        let explica = if vis == Visibilidade::Privado {
            format!("só o código de dentro de `{de_fora}` usa essa classe")
        } else {
            format!("só `{de_fora}` e as classes que herdam dela usam essa classe")
        };
        let d = Diagnostico::erro(
            "E2031",
            format!("a classe `{nome}` é {palavra} em `{de_fora}`"),
        )
        .em(span, format!("classe {palavra}"))
        .explicando(explica)
        .sugerindo(format!(
            "declare `publico classe` dentro de `{de_fora}` para usá-la fora"
        ));
        self.erro(d);
    }

    /// `tamanho: inteiro { obter; privado definir; }`: fora da classe só lê.
    fn conferir_escrita(&mut self, nome: &str, f: &InfoCampo, span: Span) {
        let Some(w) = f.escrita else {
            return;
        };
        if f.constante || self.pode_ver(f.dona, w) {
            return;
        }
        let classe = self.ctx.classes[f.dona as usize].nome.clone();
        let explica = if w == Visibilidade::Privado {
            format!("o `definir` é privado: só os métodos de `{classe}` mudam o valor")
        } else {
            format!("o `definir` é protegido: só `{classe}` e as filhas mudam o valor")
        };
        let d = Diagnostico::erro(
            "E2031",
            format!("`{nome}` só pode ser alterado dentro de `{classe}`"),
        )
        .em(span, "fora pode ler, mas não alterar")
        .tambem(f.span, format!("`{}` definir", w.nome()))
        .explicando(explica)
        .sugerindo("use um método público da classe que faça a mudança");
        self.erro(d);
    }

    fn erro_visibilidade(&mut self, nome: &str, dona: u32, vis: Visibilidade, span: Span) {
        let classe = self.ctx.classes[dona as usize].nome.clone();
        let (palavra, explica) = match vis {
            Visibilidade::Privado => (
                "privado",
                format!("só os métodos de `{classe}` podem usá-lo"),
            ),
            _ => (
                "protegido",
                format!("só `{classe}` e as classes que herdam dela podem usá-lo"),
            ),
        };
        let d = Diagnostico::erro("E2031", format!("`{nome}` é {palavra} em `{classe}`"))
            .em(span, format!("membro {palavra}"))
            .explicando(explica)
            .sugerindo("use um método público da classe, ou um `obter`");
        self.erro(d);
    }

    // ----- busca de membros --------------------------------------------------------

    /// Método de instância da classe de `r` (já com os tipos de `r`).
    pub(super) fn achar_metodo(&self, r: &RefClasse, nome: &str) -> Option<InfoMetodo> {
        let info = self.ctx.classes.get(r.id as usize)?;
        let m = mapa(&info.genericos, &r.args);
        info.metodos
            .iter()
            .find(|x| gandr_diagnosticos::mesmo_nome(&x.nome, nome))
            .map(|x| metodo_subst(x, &m))
    }

    /// Todas as versões do método (sobrecarga), já com os tipos de `r`.
    pub(super) fn achar_versoes(&self, r: &RefClasse, nome: &str) -> Vec<InfoMetodo> {
        let Some(info) = self.ctx.classes.get(r.id as usize) else {
            return Vec::new();
        };
        let m = mapa(&info.genericos, &r.args);
        info.metodos
            .iter()
            .filter(|x| gandr_diagnosticos::mesmo_nome(&x.nome, nome))
            .map(|x| metodo_subst(x, &m))
            .collect()
    }

    fn achar_campo(&self, r: &RefClasse, nome: &str) -> Option<InfoCampo> {
        let info = self.ctx.classes.get(r.id as usize)?;
        let m = mapa(&info.genericos, &r.args);
        info.campos
            .iter()
            .find(|x| gandr_diagnosticos::mesmo_nome(&x.nome, nome))
            .map(|x| InfoCampo {
                tipo: subst(&x.tipo, &m),
                ..x.clone()
            })
    }

    fn achar_acessor(&self, r: &RefClasse, nome: &str, definir: bool) -> Option<InfoMetodo> {
        let info = self.ctx.classes.get(r.id as usize)?;
        let m = mapa(&info.genericos, &r.args);
        let lista = if definir { &info.definir } else { &info.obter };
        lista
            .iter()
            .find(|x| gandr_diagnosticos::mesmo_nome(&x.nome, nome))
            .map(|x| metodo_subst(x, &m))
    }

    fn nomes_membros(&self, c: u32) -> Vec<String> {
        let info = &self.ctx.classes[c as usize];
        info.campos
            .iter()
            .map(|f| f.nome.clone())
            .chain(info.metodos.iter().map(|m| m.nome.clone()))
            .chain(info.obter.iter().map(|m| m.nome.clone()))
            .filter(|n| !n.starts_with("operador"))
            .collect()
    }

    /// `obj.nome`, `Classe.estatico`, `Cor.Vermelho`.
    pub(super) fn membro_poo(
        &mut self,
        t: &Tipo,
        objeto: &Expr,
        nome: &str,
        span: Span,
    ) -> Option<Tipo> {
        match t {
            Tipo::Objeto(r) => {
                if let Some(acessor) = self.achar_acessor(r, nome, false) {
                    if !self.pode_ver(acessor.dona, acessor.vis) {
                        self.erro_visibilidade(nome, acessor.dona, acessor.vis, span);
                    }
                    return Some(acessor.sig.retorno.clone());
                }
                if let Some(f) = self.achar_campo(r, nome) {
                    if !self.pode_ver(f.dona, f.vis) {
                        self.erro_visibilidade(nome, f.dona, f.vis, span);
                    }
                    return Some(f.tipo);
                }
                let info = &self.ctx.classes[r.id as usize];
                if info
                    .metodos
                    .iter()
                    .any(|m| gandr_diagnosticos::mesmo_nome(&m.nome, nome))
                    || nome == "paraTexto"
                {
                    let d = Diagnostico::erro(
                        "E2009",
                        format!("`{nome}` é um método e precisa de parênteses"),
                    )
                    .em(span, "falta ()")
                    .sugerindo(format!("escreva `{nome}()`"));
                    self.erro(d);
                    return Some(Tipo::Erro);
                }
                if info.tipo == TipoClasse::Enumeracao {
                    if let Some(t) = self.campo_estreitado(r, objeto, nome, span) {
                        return Some(t);
                    }
                    let info = &self.ctx.classes[r.id as usize];
                    let d = Diagnostico::erro(
                        "E2009",
                        format!(
                            "os campos de uma variante de `{}` são lidos com `escolha`",
                            info.nome
                        ),
                    )
                    .em(span, "campo de variante")
                    .sugerindo("por exemplo `escolha forma { caso Circulo(r): ... }`, ou teste antes com `se forma é Circulo { ... }`");
                    self.erro(d);
                    return Some(Tipo::Erro);
                }
                let opcoes = self.nomes_membros(r.id);
                let mut d =
                    Diagnostico::erro("E2009", format!("`{}` não tem o campo `{nome}`", info.nome))
                        .em(span, "campo desconhecido");
                if let Some(s) = mais_parecido(nome, opcoes.iter().map(|s| s.as_str())) {
                    d = d.sugerindo(format!("você quis dizer `{s}`?"));
                }
                self.erro(d);
                Some(Tipo::Erro)
            }
            Tipo::Classe(r) => {
                let info = self.ctx.classes[r.id as usize].clone();
                if let Some(f) = info
                    .estaticos
                    .iter()
                    .find(|f| gandr_diagnosticos::mesmo_nome(&f.nome, nome))
                {
                    if !self.pode_ver(f.dona, f.vis) {
                        self.erro_visibilidade(nome, f.dona, f.vis, span);
                    }
                    return Some(f.tipo.clone());
                }
                if let Some(v) = info
                    .variantes
                    .iter()
                    .find(|v| gandr_diagnosticos::mesmo_nome(&v.nome, nome))
                {
                    if v.campos.is_empty() {
                        return Some(self.ctx.tipo_objeto(r.id));
                    }
                    let campos: Vec<String> =
                        v.campos.iter().map(|(n, t)| format!("{n}: {t}")).collect();
                    let d = Diagnostico::erro(
                        "E2009",
                        format!("a variante `{nome}` tem campos e precisa deles entre parênteses"),
                    )
                    .em(span, "faltam os campos")
                    .sugerindo(format!(
                        "escreva `{}.{nome}({})`",
                        info.nome,
                        campos.join(", ")
                    ));
                    self.erro(d);
                    return Some(Tipo::Erro);
                }
                if info
                    .campos
                    .iter()
                    .any(|f| gandr_diagnosticos::mesmo_nome(&f.nome, nome))
                {
                    let d = Diagnostico::erro(
                        "E2009",
                        format!(
                            "`{nome}` é campo de cada objeto de `{}`, não da classe",
                            info.nome
                        ),
                    )
                    .em(span, "campo de instância")
                    .explicando(
                        "só campos `estatico` pertencem à classe; os outros existem em cada objeto",
                    )
                    .sugerindo(format!(
                        "crie um objeto com `novo {}(...)` e use `objeto.{nome}`",
                        info.nome
                    ));
                    self.erro(d);
                    return Some(Tipo::Erro);
                }
                let opcoes: Vec<&str> = info
                    .estaticos
                    .iter()
                    .map(|f| f.nome.as_str())
                    .chain(info.variantes.iter().map(|v| v.nome.as_str()))
                    .collect();
                let mut d = Diagnostico::erro(
                    "E2009",
                    format!("`{}` não tem o membro estático `{nome}`", info.nome),
                )
                .em(span, "membro desconhecido");
                if let Some(s) = mais_parecido(nome, opcoes.iter().copied()) {
                    d = d.sugerindo(format!("você quis dizer `{s}`?"));
                }
                self.erro(d);
                let _ = objeto;
                Some(Tipo::Erro)
            }
            Tipo::Generico(_, n) => {
                let d = Diagnostico::erro(
                    "E2009",
                    format!("não se sabe que campos um `{n}` tem"),
                )
                .em(span, "campo de tipo genérico")
                .explicando("de um parâmetro de tipo só dá para usar os métodos das interfaces da restrição");
                self.erro(d);
                Some(Tipo::Erro)
            }
            _ => None,
        }
    }

    /// `obj.campo = valor` (o lado esquerdo).
    pub(super) fn alvo_membro(&mut self, objeto: &Expr, nome: &str, span: Span) -> Tipo {
        if let ExprK::Nome(m) = &objeto.tipo {
            if self.procurar(m).is_none() && self.modulos_apelido.contains_key(m) {
                let d = Diagnostico::erro(
                    "E2039",
                    "nomes de outro módulo não podem ser alterados daqui",
                )
                .em(span, "nome importado");
                self.erro(d);
                return Tipo::Erro;
            }
        }
        let to = self.valor(objeto, None);
        let to = self.res(&to);
        let no_construtor = self
            .funcoes
            .last()
            .map(|f| f.nome == "construtor")
            .unwrap_or(false);
        match &to {
            t if t.eh_aberto() => Tipo::Qualquer,
            Tipo::Objeto(r) => {
                if let Some(def) = self.achar_acessor(r, nome, true) {
                    if !self.pode_ver(def.dona, def.vis) {
                        self.erro_visibilidade(nome, def.dona, def.vis, span);
                    }
                    return def
                        .sig
                        .params
                        .first()
                        .map(|p| p.tipo.clone())
                        .unwrap_or(Tipo::Erro);
                }
                let info = self.ctx.classes[r.id as usize].clone();
                match self.achar_campo(r, nome) {
                    Some(f) => {
                        if !self.pode_ver(f.dona, f.vis) {
                            self.erro_visibilidade(nome, f.dona, f.vis, span);
                        } else {
                            self.conferir_escrita(nome, &f, span);
                        }
                        if info.tipo == TipoClasse::Registro {
                            let d = Diagnostico::erro(
                                "E2008",
                                format!("os campos de um registro não mudam (`{nome}`)"),
                            )
                            .em(span, "registro é imutável")
                            .sugerindo(format!(
                                "crie uma cópia alterada: `{}.com({nome}: novoValor)`",
                                objeto_nome(objeto)
                            ));
                            self.erro(d);
                        } else if f.constante
                            && !(no_construtor && self.classe_atual.last() == Some(&f.dona))
                        {
                            let d = if f.escrita.is_some() {
                                Diagnostico::erro("E2008", format!("`{nome}` só pode ser lido"))
                                    .em(span, "não pode mudar")
                                    .tambem(f.span, "propriedade só com `obter`")
                                    .explicando("uma propriedade sem `definir` recebe valor só na declaração ou no construtor")
                                    .sugerindo("acrescente `privado definir;` para mudar dentro da classe")
                            } else {
                                Diagnostico::erro("E2008", format!("o campo `{nome}` é constante"))
                                    .em(span, "não pode mudar")
                                    .tambem(f.span, "declarado com `constante`")
                                    .explicando(
                                        "campos constantes recebem valor só na declaração ou no construtor",
                                    )
                            };
                            self.erro(d);
                        }
                        f.tipo
                    }
                    None => {
                        if info
                            .obter
                            .iter()
                            .any(|o| gandr_diagnosticos::mesmo_nome(&o.nome, nome))
                        {
                            let d =
                                Diagnostico::erro("E2008", format!("`{nome}` só pode ser lido"))
                                    .em(span, "tem `obter` mas não tem `definir`")
                                    .sugerindo(format!(
                                "acrescente `definir {nome}(valor: Tipo) {{ ... }}` na classe"
                            ));
                            self.erro(d);
                            return Tipo::Erro;
                        }
                        self.membro_poo(&to, objeto, nome, span)
                            .unwrap_or(Tipo::Erro)
                    }
                }
            }
            Tipo::Classe(r) => {
                let info = self.ctx.classes[r.id as usize].clone();
                match info
                    .estaticos
                    .iter()
                    .find(|f| gandr_diagnosticos::mesmo_nome(&f.nome, nome))
                {
                    Some(f) => {
                        if !self.pode_ver(f.dona, f.vis) {
                            self.erro_visibilidade(nome, f.dona, f.vis, span);
                        } else {
                            self.conferir_escrita(nome, f, span);
                        }
                        if f.constante {
                            let d =
                                Diagnostico::erro("E2008", format!("o campo `{nome}` é constante"))
                                    .em(span, "não pode mudar");
                            self.erro(d);
                        }
                        f.tipo.clone()
                    }
                    None => self
                        .membro_poo(&to, objeto, nome, span)
                        .unwrap_or(Tipo::Erro),
                }
            }
            t => {
                let d = Diagnostico::erro("E2009", format!("{t} não tem campos para alterar"))
                    .em(span, format!("isto é {t}"));
                self.erro(d);
                Tipo::Erro
            }
        }
    }

    // ----- nomes ----------------------------------------------------------------

    /// Nomes que não são variáveis: `isto` fora de método, variantes sem o nome
    /// da enumeração, campos usados sem `isto`, constantes importadas.
    pub(super) fn nome_extra(&mut self, nome: &str, e: &Expr) -> Option<Tipo> {
        if nome == "isto" {
            let msg = if self.em_estatico {
                "métodos estáticos não têm `isto`"
            } else {
                "`isto` só existe dentro de métodos"
            };
            let d = Diagnostico::erro("E2041", msg)
                .em(e.span, "aqui não há objeto")
                .explicando("`isto` é o objeto cujo método está rodando");
            self.erro(d);
            return Some(Tipo::Erro);
        }
        if let Some(&idx) = self.nativas_importadas.get(nome) {
            self.a.refs.insert(e.id, Ref::Nativa(idx as u32));
            return Some(self.tipo_de_nativa(idx).0);
        }
        // variante usada sem o nome da enumeração
        let mut achadas: Vec<(u32, usize)> = Vec::new();
        for &c in self.ctx.classes_por_nome.values() {
            let info = &self.ctx.classes[c as usize];
            if info.tipo == TipoClasse::Enumeracao {
                if let Some(v) = info
                    .variantes
                    .iter()
                    .position(|v| gandr_diagnosticos::mesmo_nome(&v.nome, nome))
                {
                    achadas.push((c, v));
                }
            }
        }
        if achadas.len() == 1 {
            let (c, v) = achadas[0];
            let info = self.ctx.classes[c as usize].clone();
            self.a
                .variantes_nome
                .insert(e.id, (info.global, nome.to_string()));
            self.globais_usadas.insert(info.global);
            let var = &info.variantes[v];
            let obj = self.ctx.tipo_objeto(c);
            if var.campos.is_empty() {
                return Some(obj);
            }
            return Some(Tipo::Funcao(
                var.campos.iter().map(|(_, t)| t.clone()).collect(),
                Box::new(obj),
            ));
        }
        if achadas.len() > 1 {
            let nomes: Vec<String> = achadas
                .iter()
                .map(|(c, _)| self.ctx.classes[*c as usize].nome.clone())
                .collect();
            let d = Diagnostico::erro(
                "E2101",
                format!("`{nome}` existe em mais de uma enumeração"),
            )
            .em(e.span, "nome ambíguo")
            .sugerindo(format!("escreva `{}.{nome}`", nomes[0]))
            .com_nota(format!("enumerações com `{nome}`: {}", nomes.join(", ")));
            self.erro(d);
            return Some(Tipo::Erro);
        }
        // campo usado sem `isto`
        if let Some(&c) = self.classe_atual.last() {
            let info = &self.ctx.classes[c as usize];
            let eh_campo = info
                .campos
                .iter()
                .any(|f| gandr_diagnosticos::mesmo_nome(&f.nome, nome))
                || info
                    .obter
                    .iter()
                    .any(|f| gandr_diagnosticos::mesmo_nome(&f.nome, nome));
            let eh_estatico = info
                .estaticos
                .iter()
                .any(|f| gandr_diagnosticos::mesmo_nome(&f.nome, nome));
            let eh_metodo = info
                .metodos
                .iter()
                .any(|f| gandr_diagnosticos::mesmo_nome(&f.nome, nome));
            let classe = info.nome.clone();
            if eh_campo || eh_metodo {
                let d = Diagnostico::erro("E2101", format!("`{nome}` não foi definido"))
                    .em(e.span, "nome desconhecido")
                    .explicando(format!(
                        "`{nome}` é membro de `{classe}`; membros são acessados pelo objeto"
                    ))
                    .sugerindo(format!("escreva `isto.{nome}`"));
                self.erro(d);
                return Some(Tipo::Erro);
            }
            if eh_estatico {
                let d = Diagnostico::erro("E2101", format!("`{nome}` não foi definido"))
                    .em(e.span, "nome desconhecido")
                    .sugerindo(format!(
                        "campos estáticos são acessados pela classe: `{classe}.{nome}`"
                    ));
                self.erro(d);
                return Some(Tipo::Erro);
            }
        }
        None
    }

    // ----- construção -------------------------------------------------------------

    pub(super) fn instanciar_classe(&mut self, c: u32) -> (HashMap<u32, Tipo>, Vec<Tipo>) {
        let genericos = self.ctx.classes[c as usize].genericos.clone();
        let mut m = HashMap::new();
        let mut args = Vec::new();
        for g in genericos {
            let v = self.nova_var();
            m.insert(g, v.clone());
            args.push(v);
        }
        (m, args)
    }

    fn construir_objeto(
        &mut self,
        e: &Expr,
        c: u32,
        m: HashMap<u32, Tipo>,
        targs: Vec<Tipo>,
        args: &[Arg],
        span: Span,
    ) -> Tipo {
        let info = self.ctx.classes[c as usize].clone();
        let nome = info.nome.clone();
        let versoes: Vec<InfoMetodo> = info
            .construtor
            .iter()
            .chain(info.outros_construtores.iter())
            .cloned()
            .collect();
        let escolhido = if versoes.len() > 1 {
            match self.escolher_versao(e, versoes, args, &nome, span) {
                Some(v) => Some(v),
                None => {
                    self.checar_restricoes(&m, span);
                    return Tipo::Erro;
                }
            }
        } else {
            info.construtor.clone()
        };
        match &escolhido {
            Some(ctor) => {
                if !self.pode_ver(ctor.dona, ctor.vis) {
                    let d = Diagnostico::erro(
                        "E2031",
                        format!("o construtor de `{nome}` não é público"),
                    )
                    .em(span, "construtor inacessível")
                    .explicando("a classe controla a criação dos próprios objetos")
                    .sugerindo("procure um método estático da classe que crie o objeto");
                    self.erro(d);
                }
                let s = sig_subst(&ctor.sig, &m);
                self.verificar_args(e, &s, args, &nome);
            }
            None => {
                let s = Assinatura {
                    params: Vec::new(),
                    retorno: Tipo::Vazio,
                    variadico: None,
                };
                self.verificar_args(e, &s, args, &nome);
            }
        }
        self.checar_restricoes(&m, span);
        let targs = targs.iter().map(|t| self.res(t)).collect();
        Tipo::Objeto(RefClasse {
            id: c,
            nome: nome.as_str().into(),
            args: targs,
        })
    }

    fn pode_criar(&mut self, c: u32, span: Span, com_novo: bool) -> bool {
        let info = &self.ctx.classes[c as usize];
        let nome = info.nome.clone();
        let (msg, sugestao): (String, String) = match info.tipo {
            TipoClasse::Interface => (
                format!("`{nome}` é uma interface e não cria objetos"),
                format!("crie um objeto de uma classe que `implementa {nome}`"),
            ),
            TipoClasse::Mescla => (
                format!("`{nome}` é uma mescla e não cria objetos"),
                format!("use `mescla {nome}` numa classe"),
            ),
            TipoClasse::Enumeracao => (
                format!("os valores de `{nome}` são as variantes"),
                format!(
                    "use `{nome}.{}`",
                    info.variantes
                        .first()
                        .map(|v| v.nome.as_str())
                        .unwrap_or("Variante")
                ),
            ),
            TipoClasse::Registro if com_novo => (
                "registros são criados sem `novo`".to_string(),
                format!("escreva `{nome}(campo: valor, ...)`"),
            ),
            TipoClasse::Classe if info.estatica => (
                format!("`{nome}` é uma classe estática e não cria objetos"),
                format!("use os membros direto: `{nome}.membro`"),
            ),
            TipoClasse::Classe if info.abstrata => (
                format!("a classe `{nome}` é abstrata e não cria objetos"),
                format!("crie um objeto de uma classe que herda de `{nome}`"),
            ),
            TipoClasse::Classe if !com_novo && !info.eh_erro => (
                format!("objetos de `{nome}` são criados com `novo`"),
                format!("escreva `novo {nome}(...)`"),
            ),
            _ => return true,
        };
        let d = Diagnostico::erro("E2035", msg)
            .em(span, "criação inválida")
            .sugerindo(sugestao);
        self.erro(d);
        false
    }

    /// `Ponto(x: 1, y: 2)` e `ErroDeValor("...")`.
    pub(super) fn criar_por_chamada(&mut self, e: &Expr, c: u32, args: &[Arg], span: Span) -> Tipo {
        self.exigir_nivel(Nivel::Poo, span, self.ctx.classes[c as usize].tipo.nome());
        let ok = self.pode_criar(c, span, false);
        let (m, targs) = self.instanciar_classe(c);
        let t = self.construir_objeto(e, c, m, targs, args, span);
        if ok {
            t
        } else {
            Tipo::Erro
        }
    }

    /// A classe que um caminho de nomes cita sem ser valor: `Tabuleiro`, `Tabuleiro.Casa`.
    pub(super) fn classe_do_caminho(&self, e: &Expr) -> Option<u32> {
        match &e.tipo {
            ExprK::Nome(n) => match self.procurar(n)? {
                Simb::Global(g) => match &self.ctx.globais[g as usize].tipo {
                    Tipo::Classe(r) => Some(r.id),
                    _ => None,
                },
                Simb::Local(_) => None,
            },
            ExprK::Membro { objeto, nome, .. } => {
                let fora = self.classe_do_caminho(objeto)?;
                let completo = format!("{}.{nome}", self.ctx.classes[fora as usize].nome);
                self.ctx.classes_por_nome.get(&completo).copied()
            }
            _ => None,
        }
    }

    pub(super) fn chamada_classe(&mut self, e: &Expr, funcao: &Expr, args: &[Arg]) -> Option<Tipo> {
        if let ExprK::Membro { span_nome, .. } = &funcao.tipo {
            // registro ou erro aninhado: `Tabuleiro.Casa(linha: 1, coluna: 1)`
            let c = self.classe_do_caminho(funcao)?;
            self.valor(funcao, None);
            return Some(self.criar_por_chamada(e, c, args, *span_nome));
        }
        let ExprK::Nome(nome) = &funcao.tipo else {
            return None;
        };
        match self.procurar(nome) {
            Some(Simb::Global(g)) => {
                let Tipo::Classe(r) = self.ctx.globais[g as usize].tipo.clone() else {
                    return None;
                };
                self.globais_usadas.insert(g);
                self.a.refs.insert(funcao.id, Ref::Global(g));
                self.a.tipos.insert(funcao.id, Tipo::Classe(r.clone()));
                Some(self.criar_por_chamada(e, r.id, args, funcao.span))
            }
            Some(Simb::Local(_)) => None,
            None => {
                // variante com campos, sem o nome da enumeração: `Círculo(2.0)`
                let t = self.nome_extra(nome, funcao)?;
                self.a.tipos.insert(funcao.id, t.clone());
                let (g, var) = self.a.variantes_nome.get(&funcao.id)?.clone();
                let Tipo::Classe(r) = self.ctx.globais[g as usize].tipo.clone() else {
                    return None;
                };
                Some(self.criar_variante(e, r.id, &var, args, funcao.span))
            }
        }
    }

    fn criar_variante(&mut self, e: &Expr, c: u32, var: &str, args: &[Arg], span: Span) -> Tipo {
        let info = self.ctx.classes[c as usize].clone();
        let Some(v) = info.variantes.iter().find(|v| v.nome == var) else {
            return Tipo::Erro;
        };
        if v.campos.is_empty() {
            let d = Diagnostico::erro("E2009", format!("a variante `{var}` não tem campos"))
                .em(span, "sem parênteses")
                .sugerindo(format!("escreva só `{}.{var}`", info.nome));
            self.erro(d);
            return Tipo::Erro;
        }
        let s = Assinatura {
            params: v
                .campos
                .iter()
                .map(|(n, t)| ParamSig {
                    nome: n.clone(),
                    tipo: t.clone(),
                    opcional: false,
                    faixa: None,
                })
                .collect(),
            retorno: Tipo::Vazio,
            variadico: None,
        };
        let (m, targs) = self.instanciar_classe(c);
        let s = sig_subst(&s, &m);
        self.verificar_args(e, &s, args, var);
        let targs = targs.iter().map(|t| self.res(t)).collect();
        Tipo::Objeto(RefClasse {
            id: c,
            nome: info.nome.as_str().into(),
            args: targs,
        })
    }

    /// `novo Classe<T>(...)`.
    pub(super) fn expr_novo(
        &mut self,
        e: &Expr,
        classe: &str,
        span: Span,
        tipos: &[TipoAst],
        args: &[Arg],
    ) -> Tipo {
        self.exigir_nivel(Nivel::Poo, span, "`novo`");
        let Some(c) = self.classe_por_nome(classe) else {
            let opcoes: Vec<String> = self.ctx.classes_por_nome.keys().cloned().collect();
            let mut d = Diagnostico::erro("E2101", format!("a classe `{classe}` não foi definida"))
                .em(span, "classe desconhecida");
            if let Some(s) = mais_parecido(classe, opcoes.iter().map(|s| s.as_str())) {
                d = d.sugerindo(format!("você quis dizer `{s}`?"));
            }
            self.erro(d);
            for a in args {
                self.valor(&a.valor, None);
            }
            return Tipo::Erro;
        };
        let g = self.ctx.classes[c as usize].global;
        self.globais_usadas.insert(g);
        self.a.novos.insert(e.id, g);
        self.conferir_aninhada(c, span);
        let ok = self.pode_criar(c, span, true);
        let (m, targs) = if tipos.is_empty() {
            self.instanciar_classe(c)
        } else {
            match self.tipo_classe_args(c, tipos, span) {
                Tipo::Objeto(r) => {
                    let gs = self.ctx.classes[c as usize].genericos.clone();
                    (mapa(&gs, &r.args), r.args.clone())
                }
                _ => self.instanciar_classe(c),
            }
        };
        let t = self.construir_objeto(e, c, m, targs, args, span);
        if ok {
            t
        } else {
            Tipo::Erro
        }
    }

    // ----- super ------------------------------------------------------------------

    pub(super) fn chamada_super(&mut self, e: &Expr, nome: &str, span: Span, args: &[Arg]) -> Tipo {
        let pai = self
            .classe_atual
            .last()
            .and_then(|c| self.ctx.classes[*c as usize].pai.clone());
        let Some(r) = pai.filter(|_| !self.em_estatico && !self.funcoes.is_empty()) else {
            let d = Diagnostico::erro(
                "E2036",
                "`super` só existe nos métodos de uma classe que herda de outra",
            )
            .em(span, "sem classe mãe aqui")
            .explicando("`super.metodo()` chama a versão da classe mãe");
            self.erro(d);
            for a in args {
                self.valor(&a.valor, None);
            }
            return Tipo::Erro;
        };
        let pai_info = self.ctx.classes[r.id as usize].clone();
        let m = mapa(&pai_info.genericos, &r.args);
        self.a.supers.insert(e.id, pai_info.global);
        if nome == "construtor" {
            if self.funcoes.last().map(|f| f.nome.as_str()) != Some("construtor") {
                let d = Diagnostico::erro(
                    "E2036",
                    "`super.construtor(...)` só pode ser chamado dentro do construtor",
                )
                .em(span, "fora do construtor");
                self.erro(d);
            }
            let versoes: Vec<InfoMetodo> = pai_info
                .construtor
                .iter()
                .chain(pai_info.outros_construtores.iter())
                .cloned()
                .collect();
            let exibido = format!("{}.construtor", pai_info.nome);
            let escolhido = if versoes.len() > 1 {
                match self.escolher_versao(e, versoes, args, &exibido, span) {
                    Some(v) => Some(v),
                    None => return Tipo::Vazio,
                }
            } else {
                pai_info.construtor.clone()
            };
            let s = match &escolhido {
                Some(c) => sig_subst(&c.sig, &m),
                None => Assinatura {
                    params: Vec::new(),
                    retorno: Tipo::Vazio,
                    variadico: None,
                },
            };
            self.verificar_args(e, &s, args, &format!("{}.construtor", pai_info.nome));
            return Tipo::Vazio;
        }
        let versoes = self.achar_versoes(&r, nome);
        let escolhido = if versoes.len() > 1 {
            match self.escolher_versao(e, versoes, args, nome, span) {
                Some(v) => Some(v),
                None => return Tipo::Erro,
            }
        } else {
            versoes.into_iter().next()
        };
        match escolhido {
            Some(mt) => {
                if mt.abstrato {
                    let d = Diagnostico::erro(
                        "E2033",
                        format!("`{nome}` é abstrato em `{}` e não tem corpo", pai_info.nome),
                    )
                    .em(span, "método sem implementação na mãe");
                    self.erro(d);
                }
                if !self.pode_ver(mt.dona, mt.vis) {
                    self.erro_visibilidade(nome, mt.dona, mt.vis, span);
                }
                self.chamada_generica(e, &mt.sig, &mt.genericos, args, nome)
            }
            None if nome == "paraTexto" => self.verificar_args(
                e,
                &Assinatura {
                    params: vec![],
                    retorno: Tipo::Texto,
                    variadico: None,
                },
                args,
                nome,
            ),
            None => {
                let opcoes: Vec<String> = pai_info.metodos.iter().map(|m| m.nome.clone()).collect();
                let mut d = Diagnostico::erro(
                    "E2009",
                    format!("`{}` não tem o método `{nome}`", pai_info.nome),
                )
                .em(span, "método desconhecido");
                if let Some(s) = mais_parecido(nome, opcoes.iter().map(|s| s.as_str())) {
                    d = d.sugerindo(format!("você quis dizer `super.{s}`?"));
                }
                self.erro(d);
                for a in args {
                    self.valor(&a.valor, None);
                }
                Tipo::Erro
            }
        }
    }

    // ----- métodos ------------------------------------------------------------------

    fn sig_simples(params: Vec<(&str, Tipo, bool)>, retorno: Tipo) -> Assinatura {
        Assinatura {
            params: params
                .into_iter()
                .map(|(n, t, o)| ParamSig {
                    nome: n.into(),
                    tipo: t,
                    opcional: o,
                    faixa: None,
                })
                .collect(),
            retorno,
            variadico: None,
        }
    }

    pub(super) fn chamada_metodo_poo(
        &mut self,
        e: &Expr,
        to: &Tipo,
        objeto: &Expr,
        nome: &str,
        span: Span,
        args: &[Arg],
    ) -> Option<Tipo> {
        match to {
            Tipo::Objeto(r) => Some(self.metodo_objeto(e, r, objeto, nome, span, args)),
            Tipo::Classe(r) => Some(self.metodo_classe(e, r, nome, span, args)),
            Tipo::Generico(g, n) => {
                let restricoes = self.ctx.genericos[*g as usize].restricoes.clone();
                for rt in restricoes {
                    if let Tipo::Objeto(ri) = self.res(&rt) {
                        if let Some(mt) = self.achar_metodo(&ri, nome) {
                            return Some(self.chamada_generica(
                                e,
                                &mt.sig,
                                &mt.genericos,
                                args,
                                nome,
                            ));
                        }
                    }
                }
                if nome == "paraTexto" {
                    return Some(self.verificar_args(
                        e,
                        &Self::sig_simples(vec![], Tipo::Texto),
                        args,
                        nome,
                    ));
                }
                let d = Diagnostico::erro("E2009", format!("não se sabe se um `{n}` tem o método `{nome}`"))
                    .em(span, "método de tipo genérico")
                    .explicando("de um parâmetro de tipo só dá para usar os métodos das interfaces da restrição")
                    .sugerindo(format!("restrinja o tipo: `<{n}: Interface>` com uma interface que tenha `{nome}`"));
                self.erro(d);
                for a in args {
                    self.valor(&a.valor, None);
                }
                Some(Tipo::Erro)
            }
            _ => {
                let rec = receptor_de(to)?;
                if metodo_por_nome(rec, nome).is_some() {
                    return None;
                }
                let ext = self.extensao(to, nome)?;
                self.a.chamadas_extensao.insert(e.id, ext.global);
                Some(self.chamar_extensao(e, to, &ext, args))
            }
        }
    }

    fn chamar_extensao(&mut self, e: &Expr, to: &Tipo, ext: &InfoExtensao, args: &[Arg]) -> Tipo {
        let _ = to;
        self.chamada_generica(
            e,
            &ext.metodo.sig,
            &ext.metodo.genericos,
            args,
            &ext.metodo.nome,
        )
    }

    fn metodo_objeto(
        &mut self,
        e: &Expr,
        r: &RefClasse,
        objeto: &Expr,
        nome: &str,
        span: Span,
        args: &[Arg],
    ) -> Tipo {
        let info = self.ctx.classes[r.id as usize].clone();
        let versoes = self.achar_versoes(r, nome);
        if !versoes.is_empty() {
            let Some(mt) = self.escolher_versao(e, versoes, args, nome, span) else {
                return Tipo::Erro;
            };
            if !self.pode_ver(mt.dona, mt.vis) {
                self.erro_visibilidade(nome, mt.dona, mt.vis, span);
            }
            if let Some(msg) = &mt.obsoleto {
                let msg = msg.clone();
                self.obsoleto(nome, &msg, span);
            }
            let t = self.chamada_generica(e, &mt.sig, &mt.genericos, args, nome);
            self.resultado_real(e, &t);
            return t;
        }
        if info.tipo == TipoClasse::Registro && nome == "com" {
            let m = mapa(&info.genericos, &r.args);
            let s = Assinatura {
                params: info
                    .campos
                    .iter()
                    .map(|f| ParamSig {
                        nome: f.nome.clone(),
                        tipo: subst(&f.tipo, &m),
                        opcional: true,
                        faixa: None,
                    })
                    .collect(),
                retorno: Tipo::Objeto(r.clone()),
                variadico: None,
            };
            if let Some(a) = args.iter().find(|a| a.nome.is_none()) {
                let d = Diagnostico::erro("E2007", "`com` recebe os campos pelo nome")
                    .em(a.valor.span, "argumento sem nome")
                    .sugerindo(format!(
                        "por exemplo `.com({}: valor)`",
                        info.campos
                            .first()
                            .map(|f| f.nome.as_str())
                            .unwrap_or("campo")
                    ));
                self.erro(d);
            }
            return self.verificar_args(e, &s, args, "com");
        }
        if info.tipo == TipoClasse::Enumeracao && (nome == "nome" || nome == "ordinal") {
            let t = if nome == "nome" {
                Tipo::Texto
            } else {
                Tipo::Inteiro
            };
            return self.verificar_args(e, &Self::sig_simples(vec![], t), args, nome);
        }
        if nome == "paraTexto" {
            return self.verificar_args(e, &Self::sig_simples(vec![], Tipo::Texto), args, nome);
        }
        // campo que guarda uma função: `isto.aoMudar(x)`
        if let Some(f) = self.achar_campo(r, nome) {
            if let Tipo::Funcao(ps, ret) = self.res(&f.tipo) {
                if !self.pode_ver(f.dona, f.vis) {
                    self.erro_visibilidade(nome, f.dona, f.vis, span);
                }
                let s = Assinatura {
                    params: ps
                        .iter()
                        .enumerate()
                        .map(|(i, t)| ParamSig {
                            nome: format!("#{i}"),
                            tipo: t.clone(),
                            opcional: false,
                            faixa: None,
                        })
                        .collect(),
                    retorno: *ret,
                    variadico: None,
                };
                return self.verificar_args(e, &s, args, nome);
            }
        }
        let to = Tipo::Objeto(r.clone());
        if let Some(ext) = self.extensao(&to, nome) {
            self.a.chamadas_extensao.insert(e.id, ext.global);
            return self.chamar_extensao(e, &to, &ext, args);
        }
        let opcoes: Vec<String> = info
            .metodos
            .iter()
            .map(|m| m.nome.clone())
            .filter(|n| !n.starts_with("operador"))
            .collect();
        let mut d = Diagnostico::erro(
            "E2009",
            format!("`{}` não tem o método `{nome}`", info.nome),
        )
        .em(span, "método desconhecido");
        if let Some(s) = mais_parecido(nome, opcoes.iter().map(|s| s.as_str())) {
            d = d.sugerindo(format!("você quis dizer `{s}`?"));
        } else if info
            .campos
            .iter()
            .any(|f| gandr_diagnosticos::mesmo_nome(&f.nome, nome))
        {
            d = d.sugerindo(format!(
                "`{nome}` é um campo: use `{}.{nome}` sem parênteses",
                objeto_nome(objeto)
            ));
        } else if info
            .metodos_estaticos
            .iter()
            .any(|m| gandr_diagnosticos::mesmo_nome(&m.nome, nome))
        {
            d = d.sugerindo(format!(
                "`{nome}` é estático: chame `{}.{nome}(...)`",
                info.nome
            ));
        } else {
            // o método existe numa classe filha: o tipo declarado é que não o tem
            let filhas: Vec<String> = (0..self.ctx.classes.len() as u32)
                .filter(|&c| c != r.id && self.ctx.ancestrais(c).contains(&r.id))
                .filter(|&c| {
                    self.ctx.classes[c as usize]
                        .metodos
                        .iter()
                        .any(|m| gandr_diagnosticos::mesmo_nome(&m.nome, nome))
                })
                .map(|c| self.ctx.classes[c as usize].nome.clone())
                .collect();
            if let Some(f) = filhas.first() {
                // `se a.b é F` não muda o tipo de `a.b`, que pode trocar de objeto
                let antes = if matches!(objeto.tipo, ExprK::Nome(_)) {
                    "teste o tipo antes"
                } else {
                    "guarde o objeto numa variável (`var objeto = ...;`) e teste o tipo dela"
                };
                d = d
                    .explicando(format!(
                        "a variável é do tipo `{}`; mesmo que o objeto seja um `{f}`, só os métodos de `{}` podem ser chamados por ela",
                        info.nome, info.nome
                    ))
                    .sugerindo(format!(
                        "{antes}: `se {o} é {f} {{ {o}.{nome}(...) }}`",
                        o = objeto_nome(objeto)
                    ));
            }
        }
        self.erro(d);
        for a in args {
            self.valor(&a.valor, None);
        }
        Tipo::Erro
    }

    fn metodo_classe(
        &mut self,
        e: &Expr,
        r: &RefClasse,
        nome: &str,
        span: Span,
        args: &[Arg],
    ) -> Tipo {
        let info = self.ctx.classes[r.id as usize].clone();
        let versoes: Vec<InfoMetodo> = info
            .metodos_estaticos
            .iter()
            .filter(|m| gandr_diagnosticos::mesmo_nome(&m.nome, nome))
            .cloned()
            .collect();
        if !versoes.is_empty() {
            let Some(mt) = self.escolher_versao(e, versoes, args, nome, span) else {
                return Tipo::Erro;
            };
            if !self.pode_ver(mt.dona, mt.vis) {
                self.erro_visibilidade(nome, mt.dona, mt.vis, span);
            }
            if let Some(msg) = &mt.obsoleto {
                self.obsoleto(nome, msg, span);
            }
            return self.chamada_generica(e, &mt.sig, &mt.genericos, args, nome);
        }
        if info
            .variantes
            .iter()
            .any(|v| gandr_diagnosticos::mesmo_nome(&v.nome, nome))
        {
            return self.criar_variante(e, r.id, nome, args, span);
        }
        if info.tipo == TipoClasse::Enumeracao && nome == "valores" {
            let t = Tipo::vetor(self.ctx.tipo_objeto(r.id));
            return self.verificar_args(e, &Self::sig_simples(vec![], t), args, nome);
        }
        let mut d = Diagnostico::erro(
            "E2009",
            format!("`{}` não tem o método estático `{nome}`", info.nome),
        )
        .em(span, "método desconhecido");
        if info
            .metodos
            .iter()
            .any(|m| gandr_diagnosticos::mesmo_nome(&m.nome, nome))
        {
            d = d
                .explicando(format!(
                    "`{nome}` é um método de cada objeto, não da classe"
                ))
                .sugerindo(format!(
                    "crie um objeto (`novo {}(...)`) e chame `objeto.{nome}(...)`",
                    info.nome
                ));
        } else {
            let opcoes: Vec<&str> = info
                .metodos_estaticos
                .iter()
                .map(|m| m.nome.as_str())
                .collect();
            if let Some(s) = mais_parecido(nome, opcoes.iter().copied()) {
                d = d.sugerindo(format!("você quis dizer `{s}`?"));
            }
        }
        self.erro(d);
        for a in args {
            self.valor(&a.valor, None);
        }
        Tipo::Erro
    }

    // ----- atribuição de tipos ----------------------------------------------------------

    pub(super) fn objeto_atribuivel(&mut self, a: &RefClasse, b: &RefClasse) -> bool {
        let Some(conv) = self.ctx.converter(a, b.id) else {
            return false;
        };
        if conv.args.is_empty() || b.args.is_empty() {
            return true;
        }
        conv.args.len() == b.args.len()
            && conv
                .args
                .iter()
                .zip(b.args.iter())
                .all(|(x, y)| self.unificar(x, y))
    }

    pub(super) fn generico_atribuivel(&mut self, de: &Tipo, para: &Tipo) -> bool {
        match (de, para) {
            (Tipo::Generico(g, _), Tipo::Objeto(_)) => {
                let rs = self.ctx.genericos[*g as usize].restricoes.clone();
                rs.iter().any(|r| self.atribuivel(r, para))
            }
            _ => false,
        }
    }

    // ----- conjuntos e `é` ----------------------------------------------------------------

    pub(super) fn expr_conjunto(
        &mut self,
        e: &Expr,
        itens: &[Expr],
        esperado: Option<&Tipo>,
    ) -> Tipo {
        self.exigir_nivel(Nivel::Algoritmos2, e.span, "o uso de conjuntos");
        let elem_esperado = match esperado.map(|t| self.res(t)) {
            Some(Tipo::Conjunto(t)) => Some(*t),
            _ => None,
        };
        if itens.is_empty() {
            return Tipo::Conjunto(Box::new(elem_esperado.unwrap_or_else(|| self.nova_var())));
        }
        let mut tipo: Option<Tipo> = elem_esperado.clone();
        let mut tipos = Vec::new();
        for it in itens {
            let t = self.valor(it, elem_esperado.as_ref());
            tipos.push(t.clone());
            tipo = match tipo {
                None => Some(t),
                Some(atual) => match self.unir(&atual, &t) {
                    Some(u) if elem_esperado.is_none() || self.atribuivel(&t, &atual) => Some(u),
                    _ => {
                        let (a, b) = (self.res(&atual), self.res(&t));
                        let d = Diagnostico::erro(
                            "E2015",
                            "elementos de tipos diferentes no mesmo conjunto",
                        )
                        .em(it.span, format!("isto é {b}"))
                        .tambem(itens[0].span, format!("os anteriores são {a}"))
                        .explicando("um conjunto guarda elementos de um único tipo");
                        self.erro(d);
                        return Tipo::Conjunto(Box::new(Tipo::Erro));
                    }
                },
            };
        }
        let elem = tipo.unwrap();
        for (it, t) in itens.iter().zip(&tipos) {
            self.coagir(it, t, &elem);
        }
        Tipo::Conjunto(Box::new(elem))
    }

    pub(super) fn teste_de_tipo(&mut self, t: &TipoAst) -> Option<(TesteTipo, Tipo)> {
        let TipoAst::Nome { nome, span, .. } = t else {
            let d = Diagnostico::erro("E2013", "`é` testa classes e tipos simples")
                .em(t.span(), "tipo composto")
                .sugerindo("por exemplo `x é texto`, `x é vetor` ou `x é Cachorro`");
            self.erro(d);
            return None;
        };
        let prim = match sem_acentos(nome).as_str() {
            "inteiro" => Some((0, Tipo::Inteiro)),
            "real" => Some((1, Tipo::Real)),
            "texto" => Some((2, Tipo::Texto)),
            "logico" => Some((3, Tipo::Logico)),
            "caractere" => Some((4, Tipo::Caractere)),
            "vetor" => Some((5, Tipo::vetor(Tipo::Qualquer))),
            "dicionario" => Some((
                6,
                Tipo::Dicionario(Box::new(Tipo::Qualquer), Box::new(Tipo::Qualquer)),
            )),
            "tupla" => Some((7, Tipo::Qualquer)),
            "conjunto" => Some((8, Tipo::Conjunto(Box::new(Tipo::Qualquer)))),
            "nulo" => Some((9, Tipo::Nulo)),
            "funcao" => Some((10, Tipo::Qualquer)),
            _ => None,
        };
        if let Some((k, tt)) = prim {
            return Some((TesteTipo::Primitivo(k), tt));
        }
        let Some(c) = self.classe_por_nome(nome) else {
            let opcoes: Vec<String> = self.ctx.classes_por_nome.keys().cloned().collect();
            let mut d = Diagnostico::erro("E2101", format!("`{nome}` não é um tipo conhecido"))
                .em(*span, "tipo desconhecido");
            if let Some(s) = mais_parecido(nome, opcoes.iter().map(|s| s.as_str())) {
                d = d.sugerindo(format!("você quis dizer `{s}`?"));
            }
            self.erro(d);
            return None;
        };
        let g = self.ctx.classes[c as usize].global;
        self.globais_usadas.insert(g);
        let tt = if self.ctx.classes[c as usize].genericos.is_empty() {
            self.ctx.tipo_objeto(c)
        } else {
            let (_, args) = self.instanciar_classe(c);
            Tipo::Objeto(RefClasse {
                id: c,
                nome: self.ctx.classes[c as usize].nome.as_str().into(),
                args,
            })
        };
        Some((TesteTipo::Classe(g), tt))
    }

    pub(super) fn expr_eh(&mut self, e: &Expr, valor: &Expr, tipo: &TipoAst) -> Tipo {
        self.exigir_nivel(Nivel::Poo, e.span, "o teste `é`");
        let tv = self.valor(valor, None);
        if self.eh_variante(e, &tv, tipo) {
            return Tipo::Logico;
        }
        if let Some((t, _)) = self.teste_de_tipo(tipo) {
            self.a.eh.insert(e.id, t);
        }
        Tipo::Logico
    }

    // ----- estreitamento -------------------------------------------------------------

    fn tipo_atual(&self, nome: &str) -> Option<Tipo> {
        if let Some(t) = self.estreito(nome) {
            return Some(t);
        }
        match self.procurar(nome)? {
            Simb::Local(i) => Some(self.res(&self.locais[i].tipo)),
            Simb::Global(g) => Some(self.res(&self.ctx.globais[g as usize].tipo)),
        }
    }

    pub(super) fn estreito(&self, nome: &str) -> Option<Tipo> {
        self.estreitos
            .iter()
            .rev()
            .find(|(n, _)| n == nome)
            .map(|(_, t)| t.clone())
    }

    /// Estreita os tipos de variáveis conforme a condição seja verdadeira ou
    /// falsa. Devolve quantos estreitamentos foram empilhados.
    pub(super) fn estreitar(&mut self, cond: &Expr, verdadeiro: bool) -> usize {
        match &cond.tipo {
            ExprK::Eh {
                valor,
                tipo,
                negado,
            } => {
                let ExprK::Nome(n) = &valor.tipo else {
                    return 0;
                };
                if verdadeiro == *negado {
                    return 0;
                }
                let Some(atual) = self.tipo_atual(n) else {
                    return 0;
                };
                if self.estreitar_variante(n, &atual, tipo) {
                    return 1;
                }
                let alvo = match tipo {
                    TipoAst::Nome { nome, .. } => match self.classe_por_nome(nome) {
                        Some(c) => {
                            if let Tipo::Objeto(r) = &atual {
                                if let Some(conv) = self.ctx.converter(&r.clone(), c) {
                                    // já é desse tipo: nada a estreitar
                                    let _ = conv;
                                    return 0;
                                }
                            }
                            if self.ctx.classes[c as usize].genericos.is_empty() {
                                self.ctx.tipo_objeto(c)
                            } else {
                                return 0;
                            }
                        }
                        None => match tipo_primitivo(nome) {
                            Some(t) => t,
                            None => return 0,
                        },
                    },
                    _ => return 0,
                };
                self.estreitos.push((n.clone(), alvo));
                1
            }
            ExprK::Comparacao(a, resto) if resto.len() == 1 => {
                let (op, b, _) = &resto[0];
                let (nome, outro) = match (&a.tipo, &b.tipo) {
                    (ExprK::Nome(n), ExprK::Nulo) => (n, true),
                    (ExprK::Nulo, ExprK::Nome(n)) => (n, true),
                    _ => return 0,
                };
                let _ = outro;
                let nao_nulo = match op {
                    OpCmp::Diferente => verdadeiro,
                    OpCmp::Igual => !verdadeiro,
                    _ => return 0,
                };
                if !nao_nulo {
                    return 0;
                }
                match self.tipo_atual(nome) {
                    Some(Tipo::Opcional(t)) => {
                        self.estreitos.push((nome.clone(), *t));
                        1
                    }
                    _ => 0,
                }
            }
            ExprK::Logica(op, a, b) => {
                let ambos =
                    (*op == OpLogico::E && verdadeiro) || (*op == OpLogico::Ou && !verdadeiro);
                if ambos {
                    self.estreitar(a, verdadeiro) + self.estreitar(b, verdadeiro)
                } else {
                    0
                }
            }
            ExprK::Unaria(OpUn::Nao, x) => self.estreitar(x, !verdadeiro),
            _ => 0,
        }
    }

    // ----- operadores e iteradores -------------------------------------------------------

    fn metodo_operador(&self, r: &RefClasse, nome: &str) -> Option<InfoMetodo> {
        self.achar_metodo(r, nome)
    }

    /// Alguma classe conhecida define o operador de dois lados `simbolo`?
    pub(super) fn operador_declarado(&self, simbolo: &str) -> bool {
        self.ctx.classes.iter().any(|c| {
            c.metodos.iter().any(|m| {
                m.nome
                    .strip_prefix("operador ")
                    .is_some_and(|o| o == simbolo)
            })
        })
    }

    pub(super) fn elemento_iteravel(&mut self, r: &RefClasse, span: Span) -> Tipo {
        if let Some(it) = self.achar_metodo(r, "iterador") {
            if let Tipo::Objeto(ri) = self.res(&it.sig.retorno) {
                if let Some(p) = self.achar_metodo(&ri, "proximo") {
                    return p.sig.retorno.clone();
                }
            }
        }
        if let (Some(_), Some(p)) = (
            self.achar_metodo(r, "temProximo"),
            self.achar_metodo(r, "proximo"),
        ) {
            return p.sig.retorno.clone();
        }
        let nome = self.ctx.classes[r.id as usize].nome.clone();
        let d = Diagnostico::erro("E2014", format!("objetos de `{nome}` não podem ser percorridos com `para cada`"))
            .em(span, "não é iterável")
            .explicando("para percorrer um objeto, a classe implementa `Iteravel<T>` (método `iterador()`) ou `Iterador<T>` (métodos `temProximo()` e `proximo()`)")
            .sugerindo(format!("declare `classe {nome} implementa Iteravel<Tipo>`"));
        self.erro(d);
        Tipo::Erro
    }

    fn sem_operador(&mut self, r: &RefClasse, op: &str, assinatura: &str, span: Span) {
        let nome = self.ctx.classes[r.id as usize].nome.clone();
        let d = Diagnostico::erro("E2006", format!("`{nome}` não define o operador `{op}`"))
            .em(span, format!("isto é {nome}"))
            .explicando("classes podem redefinir operadores com métodos `operador`")
            .sugerindo(format!("declare na classe `{assinatura}`"));
        self.erro(d);
    }

    pub(super) fn indice_objeto(&mut self, r: &RefClasse, idx: &Expr, span: Span) -> Tipo {
        match self.metodo_operador(r, "operador []") {
            Some(mt) => {
                let p = mt
                    .sig
                    .params
                    .first()
                    .map(|p| p.tipo.clone())
                    .unwrap_or(Tipo::Erro);
                let t = self.valor(idx, Some(&p));
                self.argumento_operador(idx, &t, &p);
                mt.sig.retorno.clone()
            }
            None => {
                self.valor(idx, None);
                self.sem_operador(r, "[]", "operador [](i: inteiro): Tipo { ... }", span);
                Tipo::Erro
            }
        }
    }

    pub(super) fn indice_objeto_atribuir(&mut self, r: &RefClasse, idx: &Expr, span: Span) -> Tipo {
        match self.metodo_operador(r, "operador []=") {
            Some(mt) if mt.sig.params.len() == 2 => {
                let p = mt.sig.params[0].tipo.clone();
                let t = self.valor(idx, Some(&p));
                self.argumento_operador(idx, &t, &p);
                mt.sig.params[1].tipo.clone()
            }
            _ => {
                self.valor(idx, None);
                self.sem_operador(
                    r,
                    "[]=",
                    "operador []=(i: inteiro, valor: Tipo) { ... }",
                    span,
                );
                Tipo::Erro
            }
        }
    }

    fn argumento_operador(&mut self, e: &Expr, t: &Tipo, p: &Tipo) {
        if !self.atribuivel(t, p) {
            let (a, b) = (self.res(t), self.res(p));
            let d = Diagnostico::erro("E2006", format!("o operador espera {b}, mas recebeu {a}"))
                .em(e.span, format!("isto é {a}"));
            self.erro(d);
        } else {
            self.coagir(e, t, p);
        }
    }

    pub(super) fn negar_objeto(&mut self, r: &RefClasse, span: Span) -> Tipo {
        match self.metodo_operador(r, "operador neg") {
            Some(mt) if mt.sig.params.is_empty() => mt.sig.retorno.clone(),
            _ => {
                self.sem_operador(r, "-", "operador -(): Tipo { ... }", span);
                Tipo::Erro
            }
        }
    }

    pub(super) fn operador_objeto(
        &mut self,
        r: &RefClasse,
        simbolo: &str,
        b: &Tipo,
        sb: Span,
    ) -> Option<Tipo> {
        let mt = self.metodo_operador(r, &format!("operador {simbolo}"))?;
        let p = mt.sig.params.first()?.tipo.clone();
        if !self.atribuivel(b, &p) {
            let (x, y) = (self.res(b), self.res(&p));
            let d = Diagnostico::erro(
                "E2006",
                format!(
                    "o operador `{simbolo}` de `{}` espera {y}, mas recebeu {x}",
                    r.nome
                ),
            )
            .em(sb, format!("isto é {x}"));
            self.erro(d);
        }
        self.param_operador = Some(p);
        Some(mt.sig.retorno.clone())
    }

    pub(super) fn ordenaveis_poo(&mut self, a: &Tipo, b: &Tipo, sa: Span) -> bool {
        match a {
            Tipo::Objeto(r) => {
                let tem = self.metodo_operador(r, "operador <").is_some()
                    || self.achar_metodo(r, "comparar").is_some();
                if !tem {
                    let nome = r.nome.to_string();
                    let d = Diagnostico::erro("E2005", format!("objetos de `{nome}` não podem ser comparados com < e >"))
                        .em(sa, format!("isto é {nome}"))
                        .explicando("para ordenar objetos, a classe implementa `Comparavel<T>` ou define `operador <`")
                        .sugerindo(format!("declare `classe {nome} implementa Comparavel<{nome}>` com `comparar(outro: {nome}): inteiro`"));
                    self.erro(d);
                    return true;
                }
                if let Tipo::Objeto(rb) = b {
                    if !self.objeto_atribuivel(rb, r) && !self.objeto_atribuivel(r, rb) {
                        return false;
                    }
                }
                true
            }
            Tipo::Generico(g, _) => {
                let rs = self.ctx.genericos[*g as usize].restricoes.clone();
                let ok = rs
                    .iter()
                    .any(|r| matches!(self.res(r), Tipo::Objeto(ri) if ri.id == COMPARAVEL));
                ok && (a == b || b.eh_aberto())
            }
            _ => false,
        }
    }

    pub(super) fn chamar_objeto(
        &mut self,
        e: &Expr,
        r: &RefClasse,
        args: &[Arg],
        span: Span,
    ) -> Tipo {
        match self.metodo_operador(r, "operador chamar") {
            Some(mt) => self.chamada_generica(e, &mt.sig, &mt.genericos, args, &r.nome),
            None => {
                for a in args {
                    self.valor(&a.valor, None);
                }
                self.sem_operador(r, "chamar", "operador chamar(x: Tipo): Tipo { ... }", span);
                Tipo::Erro
            }
        }
    }
}

fn objeto_nome(e: &Expr) -> String {
    match &e.tipo {
        ExprK::Nome(n) => n.clone(),
        _ => "objeto".into(),
    }
}
