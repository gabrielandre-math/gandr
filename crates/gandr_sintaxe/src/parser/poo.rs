//! Partes do parser da fase 2: classes, interfaces, registros, enumerações,
//! decoradores, exceções e módulos.

use super::{Parser, R};
use crate::ast::*;
use crate::cst::TipoSintaxe;
use crate::token::{fase_da_reservada, Tk};
use gandr_diagnosticos::{sem_acentos, Diagnostico, Span};
use std::rc::Rc;

/// Palavra reservada normalizada (sem acento), se o token for uma.
pub(super) fn reservada(tk: &Tk) -> Option<String> {
    match tk {
        Tk::Reservada(p) => Some(sem_acentos(p)),
        _ => None,
    }
}

impl<'a> Parser<'a> {
    pub(super) fn eh_res(&mut self, palavra: &str) -> bool {
        reservada(self.olhar()).as_deref() == Some(palavra)
    }

    fn eh_res_adiante(&self, n: usize, palavra: &str) -> bool {
        reservada(self.olhar_adiante(n)).as_deref() == Some(palavra)
    }

    /// Instrução que começa com palavra reservada da fase 2.
    pub(super) fn instrucao_reservada(&mut self, p: &str) -> R<Instr> {
        let inicio = self.olhar_span();
        match sem_acentos(p).as_str() {
            "classe" | "interface" | "registro" | "enumeracao" | "abstrata" | "abstrato"
            | "mescla" | "extensao" => {
                let c = self.classe(Vec::new())?;
                Ok(Instr {
                    tipo: InstrK::Classe(Rc::new(c)),
                    span: self.desde(inicio),
                })
            }
            "produzir" => {
                let s = self.pular();
                if self.em_medir > 0 || self.em_funcao == 0 {
                    self.diags.push(
                        Diagnostico::erro("E1006", "`produzir` fora de uma função")
                            .em(s, "só uma função ou um método pode produzir itens")
                            .sugerindo("escreva uma função que devolve `Iteravel<T>` e use `produzir` dentro dela"),
                    );
                }
                let valor = self.expressao()?;
                self.fim_instrucao()?;
                Ok(Instr {
                    tipo: InstrK::Produzir(valor),
                    span: self.desde(inicio),
                })
            }
            "estatico"
                if [
                    "classe",
                    "interface",
                    "registro",
                    "enumeracao",
                    "mescla",
                    "extensao",
                    "abstrata",
                    "abstrato",
                ]
                .iter()
                .any(|t| self.eh_res_adiante(1, t)) =>
            {
                let c = self.classe(Vec::new())?;
                Ok(Instr {
                    tipo: InstrK::Classe(Rc::new(c)),
                    span: self.desde(inicio),
                })
            }
            "isto" | "super" | "novo" => self.instrucao_expressao(true),
            "tente" | "tentar" => self.tente(),
            "falhar" => {
                self.pular();
                let e = self.expressao()?;
                self.fim_instrucao()?;
                Ok(Instr {
                    tipo: InstrK::Falhar(e),
                    span: self.desde(inicio),
                })
            }
            "tendo" => self.tendo(),
            "importar" if *self.olhar_adiante(1) == Tk::AbreParen => self.instrucao_expressao(true),
            "importar" => self.importar(),
            "exportar" => self.exportar(),
            "modulo" => self.declaracao_modulo(),
            "publico" | "privado" | "protegido" | "estatico" => {
                let s = self.pular();
                self.diags.push(
                    Diagnostico::erro("E1024", format!("`{p}` só existe dentro de uma classe"))
                        .em(s, "tire esta palavra")
                        .sugerindo(
                            "fora das classes, tudo o que está no arquivo já é visível nele",
                        ),
                );
                // segue com a declaração que vem depois
                match self.olhar() {
                    Tk::Reservada(_) | Tk::Funcao | Tk::Var | Tk::Const => self.instrucao(),
                    _ => Err(()),
                }
            }
            _ => {
                let s = self.pular();
                let palavra = p.to_string();
                self.diags.push(
                    Diagnostico::erro("E1008", format!("`{palavra}` ainda não está implementado"))
                        .em(s, "recurso ainda não disponível")
                        .explicando(format!(
                            "`{palavra}` faz parte da especificação do Gandr e chega na {}",
                            fase_da_reservada(&palavra)
                        )),
                );
                Err(())
            }
        }
    }

    /// `@nome`, `@nome.pontuado(args)`: zero ou mais decoradores seguidos.
    pub(super) fn decoradores(&mut self) -> R<Vec<Decorador>> {
        let mut v = Vec::new();
        while self.eh(&Tk::Arroba) {
            let inicio = self.pular();
            let (mut nome, _) = self.esperar_nome("o nome do decorador")?;
            while self.eh(&Tk::Ponto) {
                self.pular();
                let (n, _) = self.esperar_nome("o nome do decorador")?;
                nome.push('.');
                nome.push_str(&n);
            }
            let mut args = Vec::new();
            if self.eh(&Tk::AbreParen) {
                let abre = self.pular();
                self.ignora_nl += 1;
                while !self.eh(&Tk::FechaParen) {
                    let nome_arg = match (self.olhar().clone(), self.olhar_adiante(1).clone()) {
                        (Tk::Nome(n), Tk::DoisPontos) | (Tk::Nome(n), Tk::Atribui) => {
                            let s = self.pular();
                            self.pular();
                            Some((n, s))
                        }
                        _ => None,
                    };
                    let espalhar = self.reticencias_do_argumento();
                    let valor = self.expressao()?;
                    args.push(Arg {
                        nome: nome_arg,
                        valor,
                        espalhar,
                    });
                    if !self.veio(&Tk::Virgula) {
                        break;
                    }
                }
                self.esperar_fecha(Tk::FechaParen, abre)?;
                self.ignora_nl -= 1;
            }
            v.push(Decorador {
                nome,
                args,
                span: self.desde(inicio),
            });
            self.pular_nls();
        }
        Ok(v)
    }

    /// Decoradores antes de uma função ou classe.
    pub(super) fn instrucao_decorada(&mut self) -> R<Instr> {
        let inicio = self.olhar_span();
        let decs = self.decoradores()?;
        let exportar = self.eh_res("exportar");
        if exportar {
            self.pular();
        }
        let tipo = if self.eh(&Tk::Funcao) && matches!(self.olhar_adiante(1), Tk::Nome(_)) {
            let mut f = self.funcao(true)?;
            f.decoradores = decs;
            self.pular_nls();
            InstrK::Funcao(Rc::new(f))
        } else if matches!(
            reservada(self.olhar()).as_deref(),
            Some(
                "classe"
                    | "interface"
                    | "registro"
                    | "enumeracao"
                    | "abstrata"
                    | "abstrato"
                    | "estatico"
            )
        ) {
            InstrK::Classe(Rc::new(self.classe(decs)?))
        } else {
            self.erro_esperava("uma função ou classe depois do decorador");
            return Err(());
        };
        let span = self.desde(inicio);
        let i = Instr { tipo, span };
        if exportar {
            Ok(Instr {
                tipo: InstrK::Exportar(Box::new(i)),
                span,
            })
        } else {
            Ok(i)
        }
    }

    fn exportar(&mut self) -> R<Instr> {
        let inicio = self.pular();
        if self.eh(&Tk::AbreChave) {
            return self.reexportar(inicio);
        }
        let ok = matches!(self.olhar(), Tk::Var | Tk::Const | Tk::Arroba)
            || (self.eh(&Tk::Funcao) && matches!(self.olhar_adiante(1), Tk::Nome(_)))
            || matches!(
                reservada(self.olhar()).as_deref(),
                Some(
                    "classe"
                        | "interface"
                        | "registro"
                        | "enumeracao"
                        | "abstrata"
                        | "abstrato"
                        | "estatico"
                )
            );
        if !ok {
            self.erro_esperava(
                "uma declaração (função, classe, var ou const) depois de `exportar`",
            );
            return Err(());
        }
        let i = self.instrucao()?;
        // as classes aninhadas públicas saem junto: `modulo.Lista.No`
        for a in self.aninhadas.iter_mut() {
            if matches!(&a.tipo, InstrK::Classe(c) if c.visibilidade == Visibilidade::Publico) {
                let span = a.span;
                let dentro = a.clone();
                *a = Instr {
                    tipo: InstrK::Exportar(Box::new(dentro)),
                    span,
                };
            }
        }
        Ok(Instr {
            tipo: InstrK::Exportar(Box::new(i)),
            span: self.desde(inicio),
        })
    }

    fn importar(&mut self) -> R<Instr> {
        let inicio = self.pular();
        let forma;
        let modulo;
        if self.eh(&Tk::AbreChave) {
            let nomes = self.nomes_importados("o nome a importar")?;
            if !self.eh_palavra("de") {
                self.erro_esperava("`de` e o nome do módulo");
                return Err(());
            }
            self.pular();
            modulo = self.nome_modulo()?;
            forma = FormaImportacao::Nomes(nomes);
        } else if self.eh_palavra("tudo") {
            self.pular();
            if !self.eh_palavra("como") {
                self.erro_esperava("`como` e um nome (importar tudo como g de modulo)");
                return Err(());
            }
            self.pular();
            let (n, s) = self.esperar_nome("o nome do módulo importado")?;
            let decl = Decl {
                id: self.novo_id(),
                nome: n,
                span: s,
            };
            if !self.eh_palavra("de") {
                self.erro_esperava("`de` e o nome do módulo");
                return Err(());
            }
            self.pular();
            modulo = self.nome_modulo()?;
            forma = FormaImportacao::Tudo(decl);
        } else {
            modulo = self.nome_modulo()?;
            let nome = modulo
                .0
                .rsplit(['/', '\\'])
                .next()
                .unwrap_or("")
                .trim_end_matches(".gandr")
                .to_string();
            let (nome, span) = if self.eh_palavra("como") {
                self.pular();
                self.esperar_nome("o novo nome")?
            } else {
                (nome, modulo.2)
            };
            forma = FormaImportacao::Modulo(Decl {
                id: self.novo_id(),
                nome,
                span,
            });
        }
        self.fim_instrucao()?;
        Ok(Instr {
            tipo: InstrK::Importar(Importacao {
                modulo: modulo.0,
                caminho: modulo.1,
                span_modulo: modulo.2,
                forma,
            }),
            span: self.desde(inicio),
        })
    }

    pub(super) fn nome_modulo(&mut self) -> R<(String, bool, Span)> {
        match self.olhar().clone() {
            Tk::Texto(t) => {
                let s = self.pular();
                Ok((t, true, s))
            }
            Tk::Nome(n) => {
                let s = self.pular();
                Ok((n, false, s))
            }
            _ => {
                self.erro_esperava("o nome do módulo");
                Err(())
            }
        }
    }

    /// `pegue (e)` e `pegue (Erro e)`: dá o erro com a forma certa e segue a
    /// leitura com o nome que o aluno deu.
    fn nome_do_erro_como_no_java(&mut self) -> Option<(String, Span)> {
        if self.eh(&Tk::E) {
            let s = self.pular();
            self.diags.push(
                Diagnostico::erro("E1001", "`e` não pode ser o nome do erro capturado")
                    .em(s, "`e` é o operador lógico, como em `x > 0 e x < 10`")
                    .sugerindo("use outro nome: `pegue (erro) { ... }`"),
            );
            return Some(("e".into(), s));
        }
        let (Tk::Nome(tipo), Tk::FechaParen) = (self.olhar().clone(), self.olhar_adiante(2)) else {
            return None;
        };
        let nome = match self.olhar_adiante(1) {
            Tk::Nome(n) => n.clone(),
            Tk::E => "e".to_string(),
            _ => return None,
        };
        let s = self.pular();
        let s = s.juntar(self.pular());
        let tipo = if tipo.ends_with("Exception") {
            "Erro"
        } else {
            tipo.as_str()
        };
        let novo = if nome == "e" { "erro" } else { nome.as_str() };
        self.diags.push(
            Diagnostico::erro("E1025", "em Gandr o tipo vem depois do nome")
                .em(s, "o tipo está na frente do nome")
                .sugerindo(format!("escreva `pegue ({novo}: {tipo}) {{ ... }}`")),
        );
        Some((nome, s))
    }

    fn tente(&mut self) -> R<Instr> {
        let inicio = self.pular();
        let corpo = self.bloco()?;
        let mut pegues = Vec::new();
        let mut senao = None;
        let mut finalmente = None;
        loop {
            let i = self.pos;
            self.pular_quebras();
            if self.eh_res("pegue") || self.eh_res("pegar") {
                let ini = self.pular();
                let (decl, tipo, outros_tipos) = if self.eh(&Tk::AbreParen) {
                    let abre = self.pular();
                    let (n, s) = match self.nome_do_erro_como_no_java() {
                        Some(achado) => achado,
                        None => self.esperar_nome("o nome do erro capturado")?,
                    };
                    let decl = Decl {
                        id: self.novo_id(),
                        nome: n,
                        span: s,
                    };
                    let mut outros_tipos = Vec::new();
                    let tipo = if self.veio(&Tk::DoisPontos) {
                        let t = self.tipo()?;
                        while self.veio(&Tk::Barrinha) {
                            outros_tipos.push(self.tipo()?);
                        }
                        Some(t)
                    } else {
                        None
                    };
                    self.esperar_fecha(Tk::FechaParen, abre)?;
                    (Some(decl), tipo, outros_tipos)
                } else {
                    (None, None, Vec::new())
                };
                let filtro = if self.eh_palavra("quando") {
                    self.pular();
                    Some(self.condicao()?)
                } else {
                    None
                };
                let corpo = self.bloco()?;
                pegues.push(Pegue {
                    decl,
                    tipo,
                    outros_tipos,
                    filtro,
                    corpo,
                    span: self.desde(ini),
                });
            } else if self.eh(&Tk::Senao) && senao.is_none() && finalmente.is_none() {
                self.pular();
                senao = Some(self.bloco()?);
            } else if self.eh_res("finalmente") && finalmente.is_none() {
                self.pular();
                finalmente = Some(self.bloco()?);
            } else {
                self.pos = i;
                break;
            }
        }
        if pegues.is_empty() && finalmente.is_none() {
            let s = self.desde(inicio);
            self.diags.push(
                Diagnostico::erro("E1001", "`tente` sem `pegue` nem `finalmente`")
                    .em(s, "este `tente` não trata erro nenhum")
                    .sugerindo("acrescente `pegue (erro) { ... }` depois do bloco"),
            );
        }
        self.pular_nls();
        Ok(Instr {
            tipo: InstrK::Tente {
                corpo,
                pegues,
                senao,
                finalmente,
            },
            span: self.desde(inicio),
        })
    }

    fn tendo(&mut self) -> R<Instr> {
        let inicio = self.pular();
        if matches!(self.olhar(), Tk::Nome(_)) && *self.olhar_adiante(1) == Tk::Atribui {
            return self.tendo_com_nome(inicio);
        }
        let valor = self.expressao()?;
        if !self.eh_palavra("como") {
            self.erro_esperava("`como` e um nome (tendo valor como f { ... })");
            return Err(());
        }
        self.pular();
        let (n, s) = self.esperar_nome("um nome")?;
        let decl = Decl {
            id: self.novo_id(),
            nome: n,
            span: s,
        };
        let corpo = self.bloco()?;
        self.pular_nls();
        Ok(Instr {
            tipo: InstrK::Tendo { valor, decl, corpo },
            span: self.desde(inicio),
        })
    }

    // ----- classes ------------------------------------------------------------

    pub(super) fn classe(&mut self, decoradores: Vec<Decorador>) -> R<Classe> {
        let inicio = self.olhar_span();
        let mut abstrata = false;
        let mut estatica = false;
        loop {
            if self.eh_res("abstrata") || self.eh_res("abstrato") {
                self.pular();
                abstrata = true;
            } else if self.eh_res("estatico") {
                self.pular();
                estatica = true;
            } else {
                break;
            }
        }
        self.classe_com(
            decoradores,
            inicio,
            abstrata,
            estatica,
            Visibilidade::Publico,
        )
    }

    /// Classe depois dos modificadores que vêm antes de `classe`.
    fn classe_com(
        &mut self,
        decoradores: Vec<Decorador>,
        inicio: Span,
        mut abstrata: bool,
        mut estatica: bool,
        visibilidade: Visibilidade,
    ) -> R<Classe> {
        let mut final_ = false;
        let palavra = reservada(self.olhar()).unwrap_or_default();
        let tipo = match palavra.as_str() {
            "classe" => TipoClasse::Classe,
            "interface" => TipoClasse::Interface,
            "registro" => TipoClasse::Registro,
            "enumeracao" => TipoClasse::Enumeracao,
            "mescla" => TipoClasse::Mescla,
            "extensao" => TipoClasse::Extensao,
            _ => {
                self.erro_esperava("`classe`");
                return Err(());
            }
        };
        self.pular();
        loop {
            if self.eh_res("abstrata") || self.eh_res("abstrato") {
                self.pular();
                abstrata = true;
            } else if self.eh_res("estatico") {
                self.pular();
                estatica = true;
            } else if self.eh_palavra("final") {
                self.pular();
                final_ = true;
            } else {
                break;
            }
        }
        if abstrata && tipo != TipoClasse::Classe {
            self.diags.push(
                Diagnostico::erro(
                    "E1010",
                    format!(
                        "{} não pode ser {}",
                        tipo.nome(),
                        if tipo == TipoClasse::Registro {
                            "abstrato"
                        } else {
                            "abstrata"
                        }
                    ),
                )
                .em(self.desde(inicio), "só classes podem ser abstratas"),
            );
        }
        if estatica && tipo != TipoClasse::Classe {
            self.diags.push(
                Diagnostico::erro(
                    "E1010",
                    format!(
                        "{} não pode ser {}",
                        tipo.nome(),
                        if tipo == TipoClasse::Registro {
                            "estatico"
                        } else {
                            "estatica"
                        }
                    ),
                )
                .em(self.desde(inicio), "só classes podem ser estáticas"),
            );
        } else if estatica && (abstrata || final_) {
            let palavra = if abstrata { "abstrata" } else { "final" };
            self.diags.push(
                Diagnostico::erro(
                    "E1010",
                    format!("uma classe estática não pode ser {palavra}"),
                )
                .em(
                    self.desde(inicio),
                    "estática já não cria objetos nem tem filhas",
                )
                .sugerindo(format!("tire `{palavra}`")),
            );
        }
        let mut alvo = None;
        let (nome, span_nome) = if tipo == TipoClasse::Extensao {
            let t = self.tipo()?;
            let s = t.span();
            let texto = match &t {
                TipoAst::Nome { nome, .. } => nome.clone(),
                _ => "?".to_string(),
            };
            alvo = Some(t);
            (texto, s)
        } else {
            self.esperar_nome(&format!("o nome da {}", tipo.nome()))?
        };
        let externa = self.classes_abertas.last().map(|(n, _)| n.clone());
        let nome = match &externa {
            Some(e) => format!("{e}.{nome}"),
            None => nome,
        };
        let nome = Decl {
            id: self.novo_id(),
            nome,
            span: span_nome,
        };
        let genericos = self.genericos()?;
        let mut pai: Option<TipoAst> = None;
        let mut interfaces = Vec::new();
        let mut mesclas = Vec::new();
        loop {
            if self.eh_res("herda") {
                self.pular();
                let n = self.tipo()?;
                if pai.is_some() {
                    self.diags.push(
                        Diagnostico::erro("E1010", "uma classe herda de uma só classe")
                            .em(n.span(), "segunda classe mãe")
                            .explicando("o Gandr tem herança simples; para reunir comportamentos use interfaces (`implementa`) ou mesclas (`mescla`)"),
                    );
                }
                pai = Some(n);
            } else if self.eh_res("implementa") {
                self.pular();
                loop {
                    interfaces.push(self.tipo()?);
                    if !self.veio(&Tk::Virgula) {
                        break;
                    }
                }
            } else if self.eh_res("mescla") {
                self.pular();
                loop {
                    mesclas.push(self.tipo()?);
                    if !self.veio(&Tk::Virgula) {
                        break;
                    }
                }
            } else {
                break;
            }
        }
        self.pular_quebras();
        let abre = self.esperar(Tk::AbreChave, &format!("`{{` para abrir a {}", tipo.nome()))?;
        let salvo = self.ignora_nl;
        self.ignora_nl = 0;
        let mut membros = Vec::new();
        let mut variantes = Vec::new();
        if tipo == TipoClasse::Enumeracao {
            self.variantes(&mut variantes)?;
        }
        let internas = self.nomes_aninhados();
        self.classes_abertas.push((nome.nome.clone(), internas));
        let salvo_bloco = std::mem::replace(&mut self.bloco_membros, (estatica, false));
        let r = self.membros(tipo, Visibilidade::Publico, &mut membros, abre);
        self.bloco_membros = salvo_bloco;
        self.classes_abertas.pop();
        r?;
        self.ignora_nl = salvo;
        self.pular_nls();
        Ok(Classe {
            id: self.novo_id(),
            tipo,
            nome,
            abstrata,
            final_,
            genericos,
            pai,
            interfaces,
            mesclas,
            alvo,
            membros,
            variantes,
            decoradores,
            span: self.desde(inicio),
            estatica,
            externa,
            visibilidade,
        })
    }

    /// `<T, U: Comparável>` depois do nome de uma classe ou função.
    pub(super) fn genericos(&mut self) -> R<Vec<ParamGenerico>> {
        let mut v: Vec<ParamGenerico> = Vec::new();
        if !self.eh(&Tk::Menor) {
            return Ok(v);
        }
        self.pular();
        loop {
            let (nome, span) = self.esperar_nome("o nome do parâmetro de tipo")?;
            let mut restricoes = Vec::new();
            if self.veio(&Tk::DoisPontos) {
                loop {
                    restricoes.push(self.tipo()?);
                    if !self.veio(&Tk::Mais) {
                        break;
                    }
                }
            }
            if v.iter().any(|g| g.nome == nome) {
                self.diags.push(
                    Diagnostico::erro("E1009", format!("parâmetro de tipo `{nome}` repetido"))
                        .em(span, "nome repetido"),
                );
            }
            v.push(ParamGenerico {
                nome,
                span,
                restricoes,
            });
            if !self.veio(&Tk::Virgula) {
                break;
            }
        }
        self.fechar_generico()?;
        Ok(v)
    }

    /// Nomes curtos das classes declaradas direto no corpo que começa aqui
    /// (logo depois do `{`), para que o corpo as cite sem o nome de fora.
    fn nomes_aninhados(&self) -> Vec<String> {
        let mut nomes = Vec::new();
        let mut fundo = 0usize;
        let mut i = self.pos;
        while let Some(t) = self.tokens.get(i) {
            match &t.tk {
                Tk::AbreChave => fundo += 1,
                Tk::FechaChave => {
                    if fundo == 0 {
                        break;
                    }
                    fundo -= 1;
                }
                Tk::Fim => break,
                tk if fundo == 0 => {
                    if let Some(p) = reservada(tk) {
                        if matches!(
                            p.as_str(),
                            "classe" | "interface" | "registro" | "enumeracao"
                        ) {
                            if let Some(Tk::Nome(n)) = self.tokens.get(i + 1).map(|t| &t.tk) {
                                nomes.push(n.clone());
                            }
                        }
                    }
                }
                _ => {}
            }
            i += 1;
        }
        nomes
    }

    /// Troca o nome curto de uma classe aninhada pelo nome completo
    /// (`No` vira `Lista.No`) quando o código está dentro da classe de fora.
    pub(super) fn qualificar(&self, nome: String) -> String {
        let (primeiro, resto) = match nome.split_once('.') {
            Some((a, b)) => (a, Some(b)),
            None => (nome.as_str(), None),
        };
        for (dona, internas) in self.classes_abertas.iter().rev() {
            if internas.iter().any(|n| n == primeiro) {
                return match resto {
                    Some(r) => format!("{dona}.{primeiro}.{r}"),
                    None => format!("{dona}.{primeiro}"),
                };
            }
        }
        nome
    }

    fn nome_qualificado(&mut self, o_que: &str) -> R<(String, Span)> {
        let (mut n, s) = self.esperar_nome(o_que)?;
        let mut span = s;
        while self.eh(&Tk::Ponto) {
            self.pular();
            let (m, sm) = self.esperar_nome(o_que)?;
            n.push('.');
            n.push_str(&m);
            span = span.juntar(sm);
        }
        Ok((n, span))
    }

    fn variantes(&mut self, v: &mut Vec<Variante>) -> R<()> {
        self.pular_nls();
        while let Tk::Nome(n) = self.olhar().clone() {
            let s = self.pular();
            let nome = Decl {
                id: self.novo_id(),
                nome: n,
                span: s,
            };
            let mut campos = Vec::new();
            if self.eh(&Tk::AbreParen) {
                let abre = self.pular();
                self.ignora_nl += 1;
                while !self.eh(&Tk::FechaParen) {
                    let (cn, cs) = self.esperar_nome("o nome do campo")?;
                    self.esperar(Tk::DoisPontos, "`:` e o tipo do campo")?;
                    let t = self.tipo()?;
                    let id = self.novo_id();
                    campos.push((
                        Decl {
                            id,
                            nome: cn,
                            span: cs,
                        },
                        t,
                    ));
                    if !self.veio(&Tk::Virgula) {
                        break;
                    }
                }
                self.esperar_fecha(Tk::FechaParen, abre)?;
                self.ignora_nl -= 1;
            }
            v.push(Variante { nome, campos });
            // as variantes são separadas por vírgula; depois da última vêm os métodos
            let virgula = self.veio(&Tk::Virgula);
            self.pular_nls();
            if !virgula && !self.parece_variante() {
                break;
            }
        }
        Ok(())
    }

    /// Sem vírgula, a próxima linha ainda é variante se não parecer um método
    /// (`nome(...)` seguido de `:` ou `{`) nem um campo (`nome: tipo`).
    fn parece_variante(&mut self) -> bool {
        if !matches!(self.olhar(), Tk::Nome(_)) {
            return false;
        }
        match self.olhar_adiante(1) {
            Tk::DoisPontos => false,
            Tk::AbreParen => {
                let mut prof = 0;
                let mut i = 1;
                loop {
                    match self.olhar_adiante(i) {
                        Tk::AbreParen => prof += 1,
                        Tk::FechaParen => {
                            prof -= 1;
                            if prof == 0 {
                                break;
                            }
                        }
                        Tk::Fim => return false,
                        _ => {}
                    }
                    i += 1;
                }
                !matches!(self.olhar_adiante(i + 1), Tk::DoisPontos | Tk::AbreChave)
            }
            _ => true,
        }
    }

    /// Fim de um campo ou de um método sem corpo: `;`, como em C# e Java.
    /// Uma vírgula também separa (`x: real, y: real`).
    fn fim_membro(&mut self) {
        match self.tokens[self.pos].tk {
            Tk::PontoEVirgula => {
                self.pular();
            }
            Tk::Virgula => {}
            // `registro Ponto { x: real, y: real }`: a lista com vírgulas fecha sem `;`.
            Tk::FechaChave if self.membro_apos_virgula => {}
            Tk::NovaLinha | Tk::FechaChave | Tk::Fim => self.falta_ponto_e_virgula(),
            _ => {}
        }
    }

    /// Membros até `}`. `vis` é a visibilidade de um bloco `privado { ... }`.
    fn membros(
        &mut self,
        tipo: TipoClasse,
        vis: Visibilidade,
        membros: &mut Vec<Membro>,
        abre: Span,
    ) -> R<()> {
        self.pular_nls();
        self.membro_apos_virgula = false;
        loop {
            match self.tokens[self.pos].tk {
                Tk::FechaChave => {
                    self.pular();
                    return Ok(());
                }
                Tk::Fim => {
                    let s = self.tokens[self.pos].span;
                    self.diags.push(
                        Diagnostico::erro("E1002", format!("{} não foi fechada", tipo.nome()))
                            .em(s, "o arquivo acabou aqui")
                            .tambem(abre, "`{` aberto aqui"),
                    );
                    return Ok(());
                }
                _ => {}
            }
            let pos = self.pos;
            let ndiags = self.diags.len();
            let salvo_nl = self.ignora_nl;
            let marca = self.abrir();
            let antes = membros.len();
            let no = match self.membro(tipo, vis, membros) {
                Ok(()) => match &membros[antes..] {
                    [m] => match m.k {
                        MembroK::Campo { .. } => TipoSintaxe::Campo,
                        MembroK::Metodo { .. } => TipoSintaxe::Metodo,
                    },
                    _ => TipoSintaxe::Membro,
                },
                Err(()) => {
                    let conhecido = self.engano_no_membro(pos, ndiags);
                    if !(conhecido && self.seguir_depois_do_engano(pos)) {
                        if self.pos == pos {
                            self.pos += 1;
                        }
                        self.sincronizar();
                    }
                    self.ignora_nl = salvo_nl;
                    TipoSintaxe::Erro
                }
            };
            self.fechar(marca, no);
            self.membro_apos_virgula = self.veio(&Tk::Virgula);
            self.pular_nls();
        }
    }

    fn membro(
        &mut self,
        tipo: TipoClasse,
        vis_bloco: Visibilidade,
        membros: &mut Vec<Membro>,
    ) -> R<()> {
        let inicio = self.olhar_span();
        let decoradores = self.decoradores()?;
        let mut vis = None;
        let mut estatico = false;
        let mut abstrato = false;
        let mut final_ = false;
        let mut padrao = false;
        loop {
            let r = reservada(self.olhar());
            match r.as_deref() {
                Some("publico") => vis = Some(Visibilidade::Publico),
                Some("privado") => vis = Some(Visibilidade::Privado),
                Some("protegido") => vis = Some(Visibilidade::Protegido),
                Some("estatico") => estatico = true,
                Some("abstrato") | Some("abstrata") => abstrato = true,
                _ => {
                    if self.eh_palavra("final")
                        && matches!(self.olhar_adiante(1), Tk::Nome(_) | Tk::Reservada(_))
                    {
                        final_ = true;
                    } else if self.eh(&Tk::Padrao) {
                        padrao = true;
                    } else {
                        break;
                    }
                }
            }
            self.pular();
        }
        // bloco de visibilidade: privado { ... }
        if let (Some(v), true, false, false) = (vis, self.eh(&Tk::AbreChave), estatico, abstrato) {
            let abre = self.pular();
            return self.membros(tipo, v, membros, abre);
        }
        // bloco estático { ... } ou abstrato { ... }
        if (estatico || abstrato) && self.eh(&Tk::AbreChave) && decoradores.is_empty() {
            return self.bloco_modificador(
                tipo,
                vis.unwrap_or(vis_bloco),
                estatico,
                abstrato,
                membros,
            );
        }
        // classe aninhada: `classe No { ... }` dentro de outra classe
        if matches!(
            reservada(self.olhar()).as_deref(),
            Some("classe" | "interface" | "registro" | "enumeracao")
        ) {
            let c = self.classe_com(
                decoradores,
                inicio,
                abstrato,
                estatico,
                vis.unwrap_or(vis_bloco),
            )?;
            let span = c.span;
            self.aninhadas.push(Instr {
                tipo: InstrK::Classe(Rc::new(c)),
                span,
            });
            return Ok(());
        }
        estatico |= self.bloco_membros.0;
        abstrato |= self.bloco_membros.1;
        let visibilidade = vis.unwrap_or(vis_bloco);
        let mut constante = false;
        if self.eh(&Tk::Var) {
            self.pular();
        } else if self.eh(&Tk::Const) {
            self.pular();
            constante = true;
        }
        // método especial ou acessor
        let mut tipo_metodo = TipoMetodo::Normal;
        let (mut nome, span_nome) = if self.eh_res("construtor") {
            tipo_metodo = TipoMetodo::Construtor;
            let s = self.pular();
            ("construtor".to_string(), s)
        } else if self.eh_res("operador") {
            let s = self.pular();
            tipo_metodo = TipoMetodo::Operador;
            let t = self.avancar();
            let mut fim = t.span;
            let op = match &t.tk {
                Tk::IgualIgual => "==",
                Tk::Mais => "+",
                Tk::Menos => "-",
                Tk::Asterisco => "*",
                Tk::Barra => "/",
                Tk::BarraInvertida => "\\",
                Tk::Porcento => "%",
                Tk::Potencia => "**",
                Tk::Menor => "<",
                Tk::AbreColchete => {
                    fim = self.esperar(Tk::FechaColchete, "`]` em `operador []`")?;
                    if self.eh(&Tk::Atribui) {
                        fim = self.pular();
                        "[]="
                    } else {
                        "[]"
                    }
                }
                Tk::Nome(n) if n == "chamar" => "chamar",
                _ => {
                    self.diags.push(
                        Diagnostico::erro("E1009", "este operador não pode ser redefinido")
                            .em(t.span, "operador")
                            .explicando("podem ser redefinidos: + - * / \\ % ** == < [] []= e chamar; `!=`, `>`, `<=` e `>=` vêm de graça a partir de `==` e `<`"),
                    );
                    return Err(());
                }
            };
            (format!("operador {op}"), s.juntar(fim))
        } else if (self.eh_palavra("obter") || self.eh_palavra("definir"))
            && matches!(self.olhar_adiante(1), Tk::Nome(_))
        {
            tipo_metodo = if self.eh_palavra("obter") {
                TipoMetodo::Obter
            } else {
                TipoMetodo::Definir
            };
            self.pular();
            self.esperar_nome("o nome do acessor")?
        } else if self.eh(&Tk::Contem) && matches!(self.olhar_adiante(1), Tk::AbreParen) {
            // `contém(x)` como nome de método, como em `vetor.contém(x)`
            let s = self.pular();
            ("contem".to_string(), s)
        } else {
            self.esperar_nome("o nome de um campo ou método")?
        };
        if constante && (self.eh(&Tk::AbreParen) || tipo_metodo != TipoMetodo::Normal) {
            self.erro_esperava("`:` e o tipo do campo constante");
            return Err(());
        }
        let eh_metodo =
            tipo_metodo != TipoMetodo::Normal || self.eh(&Tk::AbreParen) || self.eh(&Tk::Menor);
        if !eh_metodo {
            // campo
            let decl = Decl {
                id: self.novo_id(),
                nome,
                span: span_nome,
            };
            let t = if self.veio(&Tk::DoisPontos) {
                Some(self.tipo()?)
            } else {
                None
            };
            let acessores = if t.is_some()
                && self.eh(&Tk::AbreChave)
                && matches!(self.olhar_adiante(1), Tk::Nome(_) | Tk::Reservada(_))
            {
                let a = self.acessores_automaticos(visibilidade)?;
                if constante {
                    self.diags.push(
                        Diagnostico::erro("E1010", "uma propriedade não é `const`")
                            .em(a.span, "propriedade automática")
                            .sugerindo("para so ler, escreva `{ obter; }`, sem `definir`"),
                    );
                }
                if a.definir.is_none() {
                    constante = true;
                }
                Some(a)
            } else {
                None
            };
            let valor = if self.veio(&Tk::Atribui) {
                self.pular_quebras();
                Some(self.expressao()?)
            } else {
                None
            };
            let tem_acessores = acessores.is_some();
            let tem_valor = valor.is_some();
            if t.is_none() && valor.is_none() {
                self.erro_esperava("`:` e o tipo do campo, ou `(` para um método");
                return Err(());
            }
            membros.push(Membro {
                visibilidade,
                estatico,
                abstrato,
                final_,
                padrao,
                decoradores,
                k: MembroK::Campo {
                    decl,
                    tipo: t,
                    valor,
                    constante,
                },
                span: self.desde(inicio),
                acessores,
            });
            // `x: inteiro { obter; definir; }` fecha na chave, como no C#;
            // com valor inicial, `{ obter; } = 0;` pede o `;`.
            if !(tem_acessores && !tem_valor) {
                self.fim_membro();
            } else if self.eh(&Tk::PontoEVirgula) {
                self.pular();
            }
            return Ok(());
        }
        // método
        let genericos = self.genericos()?;
        let mut params = if tipo_metodo == TipoMetodo::Obter && !self.eh(&Tk::AbreParen) {
            Vec::new()
        } else {
            self.parametros()?
        };
        let retorno = if self.veio(&Tk::DoisPontos) {
            Some(self.tipo()?)
        } else {
            None
        };
        if !estatico {
            let id = self.novo_id();
            params.insert(
                0,
                Param {
                    decl: Decl {
                        id,
                        nome: "isto".into(),
                        span: span_nome,
                    },
                    tipo: None,
                    padrao: None,
                    variadico: false,
                },
            );
        }
        let sem_corpo = !self.eh(&Tk::AbreChave);
        let corpo = if sem_corpo {
            let b = Bloco {
                instrucoes: Vec::new(),
                span: self.anterior,
            };
            if abstrato || tipo == TipoClasse::Interface {
                self.fim_membro();
            }
            b
        } else {
            self.corpo_funcao()?
        };
        // sem parâmetros (fora o `isto`) é o menos de um valor só: `-p`
        if tipo_metodo == TipoMetodo::Operador
            && nome == "operador -"
            && params.len() == usize::from(!estatico)
        {
            nome = "operador neg".to_string();
        }
        if sem_corpo && !abstrato && tipo != TipoClasse::Interface {
            let s = self.olhar_span();
            self.diags.push(
                Diagnostico::erro("E1001", format!("o método `{nome}` não tem corpo"))
                    .em(s, "esperava `{` com o corpo do método")
                    .sugerindo("se o método deve ser implementado pelas subclasses, marque-o como `abstrato`"),
            );
            return Err(());
        }
        let decl = Decl {
            id: self.novo_id(),
            nome,
            span: span_nome,
        };
        let funcao = Funcao {
            id: self.novo_id(),
            nome: Some(decl),
            params,
            retorno,
            corpo: CorpoFuncao::Bloco(corpo),
            span: self.desde(inicio),
            decoradores: decoradores.clone(),
            genericos,
        };
        membros.push(Membro {
            visibilidade,
            estatico,
            abstrato,
            final_,
            padrao,
            decoradores,
            k: MembroK::Metodo {
                tipo: tipo_metodo,
                funcao: Rc::new(funcao),
                sem_corpo,
            },
            span: self.desde(inicio),
            acessores: None,
        });
        Ok(())
    }

    /// `{ obter; privado definir; }` depois do tipo de um campo, como as
    /// propriedades automáticas do C#. `obter` tem a visibilidade do campo;
    /// `definir` pode ser mais restrito; sem `definir`, só o construtor altera.
    fn acessores_automaticos(&mut self, vis_campo: Visibilidade) -> R<Acessores> {
        let abre = self.pular();
        let salvo = self.ignora_nl;
        self.ignora_nl += 1;
        let mut obter = false;
        let mut definir = None;
        while !self.eh(&Tk::FechaChave) {
            let inicio = self.olhar_span();
            let vis = match reservada(self.olhar()).as_deref() {
                Some("publico") => Some(Visibilidade::Publico),
                Some("privado") => Some(Visibilidade::Privado),
                Some("protegido") => Some(Visibilidade::Protegido),
                _ => None,
            };
            if vis.is_some() {
                self.pular();
            }
            if self.eh_palavra("obter") {
                let s = self.pular();
                if obter || definir.is_some() {
                    self.diags.push(
                        Diagnostico::erro("E1010", "`obter` vem uma vez só, antes de `definir`")
                            .em(s, "fora do lugar"),
                    );
                }
                if vis.is_some() {
                    self.diags.push(
                        Diagnostico::erro("E1010", "`obter` usa a visibilidade da propriedade")
                            .em(self.desde(inicio), "visibilidade aqui")
                            .sugerindo("ponha a visibilidade antes do nome da propriedade"),
                    );
                }
                obter = true;
            } else if self.eh_palavra("definir") {
                let s = self.pular();
                if definir.is_some() {
                    self.diags.push(
                        Diagnostico::erro("E1010", "`definir` repetido").em(s, "segunda vez"),
                    );
                }
                let v = vis.unwrap_or(vis_campo);
                if v < vis_campo {
                    self.diags.push(
                        Diagnostico::erro(
                            "E1010",
                            format!(
                                "`definir` não pode ser mais aberto que a propriedade, que é {}",
                                match vis_campo {
                                    Visibilidade::Privado => "privada",
                                    Visibilidade::Protegido => "protegida",
                                    Visibilidade::Publico => "publica",
                                }
                            ),
                        )
                        .em(self.desde(inicio), "mais aberto")
                        .sugerindo("tire a visibilidade de `definir`"),
                    );
                }
                definir = Some(v);
            } else {
                self.erro_esperava("`obter;` ou `definir;` dentro das chaves da propriedade");
                self.ignora_nl = salvo;
                return Err(());
            }
            if !self.veio(&Tk::PontoEVirgula) && !self.eh(&Tk::FechaChave) {
                self.erro_esperava("`;` depois do acessor");
                self.ignora_nl = salvo;
                return Err(());
            }
        }
        let fecha = self.pular();
        self.ignora_nl = salvo;
        let span = abre.juntar(fecha);
        if !obter {
            self.diags.push(
                Diagnostico::erro("E1010", "a propriedade precisa de `obter`")
                    .em(span, "sem `obter`")
                    .sugerindo("escreva `{ obter; definir; }`"),
            );
        }
        Ok(Acessores { definir, span })
    }

    pub(super) fn conjunto(&mut self) -> R<Expr> {
        let inicio = self.pular(); // #
        let abre = self.esperar(Tk::AbreChave, "`{` depois de `#`")?;
        self.ignora_nl += 1;
        let mut itens = Vec::new();
        while !self.eh(&Tk::FechaChave) {
            itens.push(self.expressao()?);
            if itens.len() == 1 && self.eh(&Tk::Para) {
                let elemento = itens.pop().unwrap();
                let mut e = self.compreensao(TipoColecao::Conjunto, elemento, None, abre)?;
                e.span = self.desde(inicio);
                return Ok(e);
            }
            if !self.veio(&Tk::Virgula) {
                break;
            }
        }
        self.esperar_fecha(Tk::FechaChave, abre)?;
        self.ignora_nl -= 1;
        let s = self.desde(inicio);
        Ok(self.expr(ExprK::Conjunto(itens), s))
    }

    /// `novo Classe(args)`
    pub(super) fn novo(&mut self) -> R<Expr> {
        let inicio = self.pular();
        let (classe, span_classe) = self.nome_qualificado("o nome da classe depois de `novo`")?;
        let classe = self.qualificar(classe);
        let mut tipos = Vec::new();
        if self.eh(&Tk::Menor) {
            self.pular();
            loop {
                tipos.push(self.tipo()?);
                if !self.veio(&Tk::Virgula) {
                    break;
                }
            }
            self.fechar_generico()?;
        }
        let args = if self.eh(&Tk::AbreParen) {
            self.argumentos()?
        } else {
            let s = self.olhar_span();
            self.diags.push(
                Diagnostico::erro("E1001", format!("faltou `(` depois de `novo {classe}`"))
                    .em(s, "esperava os argumentos do construtor")
                    .sugerindo(format!("escreva `novo {classe}()` mesmo sem argumentos")),
            );
            return Err(());
        };
        let s = self.desde(inicio);
        Ok(self.expr(
            ExprK::Novo {
                classe,
                span_classe,
                tipos,
                args,
            },
            s,
        ))
    }

    pub(super) fn super_(&mut self) -> R<Expr> {
        let inicio = self.pular();
        if !self.eh(&Tk::Ponto) {
            self.diags.push(
                Diagnostico::erro("E1001", "`super` sozinho não é um valor")
                    .em(inicio, "use `super.metodo(...)` ou `super.construtor(...)`"),
            );
            return Err(());
        }
        self.pular();
        let t = self.avancar();
        let nome = match t.tk {
            Tk::Nome(n) => n,
            Tk::Reservada(ref p) if sem_acentos(p) == "construtor" => "construtor".into(),
            _ => {
                self.pos -= 1;
                self.erro_esperava("o nome de um método depois de `super.`");
                return Err(());
            }
        };
        if !self.eh(&Tk::AbreParen) {
            let s = self.olhar_span();
            self.diags.push(
                Diagnostico::erro("E1001", "depois de `super.` vem uma chamada de método")
                    .em(s, "esperava `(`")
                    .explicando("campos herdados são acessados com `isto.campo`"),
            );
            return Err(());
        }
        let s = self.desde(inicio);
        Ok(self.expr(
            ExprK::Super {
                nome,
                span_nome: t.span,
            },
            s,
        ))
    }

    /// `x é Tipo` / `x não é Tipo`, logo depois do operando esquerdo.
    pub(super) fn talvez_eh(&mut self, esq: Expr) -> R<Expr> {
        let negado = if self.eh(&Tk::Nao)
            && (self.eh_res_adiante(1, "e")
                || matches!(self.olhar_adiante(1), Tk::Reservada(p) if p == "é"))
        {
            self.pular();
            true
        } else if matches!(self.olhar(), Tk::Reservada(p) if p == "é") {
            false
        } else {
            return Ok(esq);
        };
        self.pular();
        let tipo = self.tipo()?;
        let span = esq.span.juntar(tipo.span());
        Ok(self.expr(
            ExprK::Eh {
                valor: Box::new(esq),
                tipo,
                negado,
            },
            span,
        ))
    }

    /// `tendo x = valor como f { ... }`: `x` fica declarada no bloco de fora
    /// (como um `var`) e `f` vale o mesmo objeto dentro do bloco.
    fn tendo_com_nome(&mut self, inicio: Span) -> R<Instr> {
        let (n, s) = self.esperar_nome("um nome")?;
        self.pular(); // =
        let valor = self.expressao()?;
        let x = Decl {
            id: self.novo_id(),
            nome: n.clone(),
            span: s,
        };
        if !self.eh_palavra("como") {
            self.erro_esperava("`como` e um nome (tendo x = valor como f { ... })");
            return Err(());
        }
        self.pular();
        let (nf, sf) = self.esperar_nome("um nome")?;
        let f = Decl {
            id: self.novo_id(),
            nome: nf,
            span: sf,
        };
        let span_valor = valor.span;
        let decl_var = Instr {
            tipo: InstrK::Var {
                alvo: Alvo::Nome(x),
                anotacao: None,
                valor: Some(valor),
                constante: true,
            },
            span: self.desde(inicio),
        };
        let corpo = self.bloco()?;
        let id = self.novo_id();
        let tendo = Instr {
            tipo: InstrK::Tendo {
                valor: Expr {
                    id,
                    tipo: ExprK::Nome(n),
                    span: span_valor,
                },
                decl: f,
                corpo,
            },
            span: self.desde(inicio),
        };
        self.pular_nls();
        // bloco próprio: o nome do valor só vale dentro do `tendo`
        let span = self.desde(inicio);
        Ok(Instr {
            tipo: InstrK::Bloco(Bloco {
                instrucoes: vec![decl_var, tendo],
                span,
            }),
            span,
        })
    }

    /// `estático { ... }` e `abstrato { ... }` dentro de uma classe: todos os
    /// membros do bloco recebem o modificador.
    fn bloco_modificador(
        &mut self,
        tipo: TipoClasse,
        vis: Visibilidade,
        estatico: bool,
        abstrato: bool,
        membros: &mut Vec<Membro>,
    ) -> R<()> {
        let abre = self.pular();
        let salvo = self.bloco_membros;
        self.bloco_membros = (salvo.0 || estatico, salvo.1 || abstrato);
        let r = self.membros(tipo, vis, membros, abre);
        self.bloco_membros = salvo;
        r
    }
}
