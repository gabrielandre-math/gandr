//! Classes, interfaces, registros e enumerações no Java e no C#.

use super::expr::nome_tipo_ast;
use super::*;

/// Nome do método que faz um operador de classe (`operador +` -> `somar`).
pub fn metodo_operador(simbolo: &str) -> &'static str {
    match simbolo {
        "+" => "somar",
        "-" => "subtrair",
        "*" => "multiplicar",
        "/" => "dividir",
        "\\" => "dividirInteiro",
        "%" => "resto",
        "**" => "elevar",
        "==" => "igualA",
        "<" => "menorQue",
        "<=" => "menorOuIgual",
        ">" => "maiorQue",
        ">=" => "maiorOuIgual",
        "[]" => "noIndice",
        "[]=" => "definirNoIndice",
        "neg" => "negar",
        "&" => "eBit",
        "|" => "ouBit",
        "^" => "xouBit",
        "<<" => "deslocarEsquerda",
        ">>" => "deslocarDireita",
        "chamar" => "chamar",
        _ => "operar",
    }
}

/// `primeiraLetra` -> `PrimeiraLetra` (sem acentos), o estilo de nomes do C#.
pub fn pascal(nome: &str) -> String {
    let base = gandr_diagnosticos::sem_acentos(nome);
    let mut cs = base.chars();
    match cs.next() {
        Some(c) => c.to_uppercase().chain(cs).collect(),
        None => String::new(),
    }
}

/// O nome de um método no alvo: igual no Java, PascalCase no C#.
pub fn pascal_se(nome: &str, java: bool) -> String {
    if java {
        nome.to_string()
    } else {
        pascal(nome)
    }
}

fn visibilidade(v: Visibilidade) -> &'static str {
    match v {
        Visibilidade::Publico => "public",
        Visibilidade::Protegido => "protected",
        Visibilidade::Privado => "private",
    }
}

impl<'a> Emissor<'a> {
    pub fn classe(&mut self, c: &'a Classe) {
        // classe aninhada: declarada pelo nome curto dentro da que a contém
        let nome = if c.externa.is_some() {
            nomes::seguro(c.nome_curto(), self.d)
        } else {
            self.nome_classe(&c.nome.nome)
        };
        self.classe_atual.push(c.nome.nome.clone());
        let antes = self.linhas.len();
        self.classe_tipo(c, &nome);
        let aninhadas = self.aninhadas_de(c);
        if !aninhadas.is_empty() && self.linhas.len() > antes {
            // as aninhadas entram antes da chave que fecha a classe
            let fim = self.linhas.pop().unwrap_or_default();
            self.ind += 1;
            for a in aninhadas {
                self.linha("");
                self.classe(a);
            }
            self.ind = self.ind.saturating_sub(1);
            self.linhas.push(fim);
        }
        self.classe_atual.pop();
    }

    /// As classes declaradas dentro de `c`, na ordem do programa.
    fn aninhadas_de(&self, c: &Classe) -> Vec<&'a Classe> {
        let mut v = Vec::new();
        for i in &self.m.programa.instrucoes {
            let i = match &i.tipo {
                InstrK::Exportar(x) => &**x,
                _ => i,
            };
            if let InstrK::Classe(a) = &i.tipo {
                if a.externa.as_deref() == Some(c.nome.nome.as_str()) {
                    v.push(&**a);
                }
            }
        }
        v
    }

    fn classe_tipo(&mut self, c: &'a Classe, nome: &str) {
        let nome = nome.to_string();
        match c.tipo {
            TipoClasse::Enumeracao => {
                if self.enum_com_dados(c) {
                    self.enumeracao_com_dados(c, &nome);
                } else {
                    self.enumeracao_simples(c, &nome);
                }
            }
            TipoClasse::Registro => self.registro(c, &nome),
            TipoClasse::Interface => self.interface(c, &nome),
            TipoClasse::Classe => self.classe_comum(c, &nome),
            TipoClasse::Mescla => {
                // não vira tipo: cada classe que a usa recebe uma cópia dos membros
                self.linha(format!(
                    "// mescla {}: os membros entram em cada classe que a usa",
                    c.nome.nome
                ));
            }
            TipoClasse::Extensao => {
                let cod = self.ainda_nao("a `extensao`", c.span);
                self.linha(format!("// {}", cod.s));
            }
        }
    }

    fn cabecalho_generico(&self, c: &Classe) -> String {
        self.genericos(&c.genericos)
    }

    /// `extends Pai implements I1, I2` (Java) ou `: Pai, I1, I2` (C#).
    fn heranca(&self, c: &Classe, nome: &str, extra: &[String]) -> String {
        let java = self.java();
        let pai = c.pai.as_ref().map(|p| self.tipo_pai(p));
        let mut interfaces: Vec<String> = c
            .interfaces
            .iter()
            .map(|t| {
                let s = self.tipo_ast(t, true);
                match s.as_str() {
                    "Comparable" => format!("Comparable<{nome}>"),
                    "IComparable" => format!("IComparable<{nome}>"),
                    _ => s,
                }
            })
            .collect();
        interfaces.extend(extra.iter().cloned());
        let mut s = String::new();
        if java {
            if let Some(p) = pai {
                s.push_str(&format!(" extends {p}"));
            }
            if !interfaces.is_empty() {
                let kw = if c.tipo == TipoClasse::Interface {
                    "extends"
                } else {
                    "implements"
                };
                s.push_str(&format!(" {kw} {}", interfaces.join(", ")));
            }
        } else {
            let mut todos = Vec::new();
            if let Some(p) = pai {
                todos.push(p);
            }
            todos.extend(interfaces);
            if !todos.is_empty() {
                s.push_str(&format!(" : {}", todos.join(", ")));
            }
        }
        s
    }

    /// O pai de uma classe: os erros da biblioteca têm o nome do apoio.
    fn tipo_pai(&self, t: &TipoAst) -> String {
        let n = nome_tipo_ast(t).unwrap_or_default();
        if !self.java() && n == "Erro" {
            return "Erro".into();
        }
        self.tipo_ast(t, true)
    }

    fn eh_comparavel(&self, c: &Classe) -> bool {
        c.interfaces.iter().any(|t| {
            matches!(
                nome_tipo_ast(t).as_deref(),
                Some("Comparável" | "Comparavel")
            )
        })
    }

    // ----- classe --------------------------------------------------------------------

    fn classe_comum(&mut self, c: &'a Classe, nome: &str) {
        let java = self.java();
        let g = self.cabecalho_generico(c);
        // aninhada: a visibilidade dela; estática: não cria objetos
        let vis = if c.externa.is_some() && (java || c.visibilidade != Visibilidade::Publico) {
            format!("{} ", visibilidade(c.visibilidade))
        } else {
            String::new()
        };
        let mods = if c.estatica {
            if java {
                "static final class"
            } else {
                "public static class"
            }
        } else if c.abstrata {
            if java {
                "static abstract class"
            } else {
                "public abstract class"
            }
        } else if c.final_ {
            if java {
                "static final class"
            } else {
                "public sealed class"
            }
        } else if java {
            "static class"
        } else {
            "public class"
        };
        // `comparar` ou `operador <` sem `Comparável`: a classe ganha a ordem
        // natural do alvo, para `ordenar()`, `mínimo()` e companhia
        let ordem = self.ordem_por_operador(c, nome);
        let extra = self.ordem_do_alvo(c, nome);
        let h = self.heranca(c, nome, &extra);
        let w = self.restricoes_cs(&c.genericos);
        let mods = if vis.is_empty() {
            mods.to_string()
        } else {
            format!("{vis}{}", mods.trim_start_matches("public "))
        };
        self.abrir(format!("{mods} {nome}{g}{h}{w}"));
        if c.estatica && java {
            self.linha(format!("private {nome}() {{}}"));
            self.linha("");
        }
        self.membros(c, nome);
        if ordem {
            self.linha("");
            let (f, m) = if java {
                ("public int compareTo", "menorQue")
            } else {
                ("public int CompareTo", "MenorQue")
            };
            let o = "o";
            self.abrir(format!("{f}({nome} {o})"));
            let antes = self.logico_do_operador(&c.nome.nome, "<", format!("this.{m}({o})"));
            let depois = self.logico_do_operador(&c.nome.nome, "<", format!("{o}.{m}(this)"));
            self.linha(format!("return {antes} ? -1 : {depois} ? 1 : 0;"));
            self.fechar();
        }
        // `operador ==`: a igualdade de valor vale também nas coleções do alvo
        // (`contém`, `índice`, conjuntos e chaves de dicionário)
        if self.declara_operador(c, "==") {
            let igual = pascal_se(metodo_operador("=="), java);
            let dispersao = self
                .funcao_de_metodo_em(
                    &Tipo::Objeto(gandr_semantica::tipos::RefClasse {
                        id: 0,
                        nome: c.nome.nome.as_str().into(),
                        args: Vec::new(),
                    }),
                    "dispersao",
                    None,
                )
                .is_some_and(|f| f.params.len() <= 1);
            let hash = if dispersao {
                let m = self.nome_metodo_chamado("dispersao");
                if self.devolve_aberto(&c.nome.nome, "dispersao") {
                    format!("Long.hashCode(Gandr.comoInteiro(this.{m}()))")
                } else if java {
                    format!("Long.hashCode(this.{m}())")
                } else {
                    format!("this.{m}().GetHashCode()")
                }
            } else if java {
                "System.identityHashCode(this)".to_string()
            } else {
                "System.Runtime.CompilerServices.RuntimeHelpers.GetHashCode(this)".to_string()
            };
            self.linha("");
            if java {
                self.linha("@Override");
                self.abrir("public boolean equals(Object o)");
                let iguais =
                    self.logico_do_operador(&c.nome.nome, "==", format!("this.{igual}(x)"));
                self.linha(format!("return o instanceof {nome} x && {iguais};"));
                self.fechar();
                self.linha("");
                self.linha("@Override");
                self.abrir("public int hashCode()");
                self.linha(format!("return {hash};"));
                self.fechar();
            } else {
                self.abrir("public override bool Equals(object? o)");
                self.linha(format!("return o is {nome}{g} x && this.{igual}(x);"));
                self.fechar();
                self.linha("");
                self.abrir("public override int GetHashCode()");
                self.linha(format!("return {hash};"));
                self.fechar();
            }
        }
        self.fechar();
    }

    /// A própria classe declara `operador simb`.
    fn declara_operador(&self, c: &Classe, simb: &str) -> bool {
        let chave = format!("operador {simb}");
        c.membros.iter().any(|m| {
            matches!(&m.k, MembroK::Metodo { tipo: TipoMetodo::Operador, funcao, .. }
                if funcao.nome.as_ref().is_some_and(|n| n.nome == chave))
        })
    }

    /// A classe declara `operador <` e não é `Comparável` (nem genérica).
    fn ordem_por_operador(&self, c: &Classe, nome: &str) -> bool {
        c.genericos.is_empty()
            && !self.eh_comparavel(c)
            && self.ordem_propria(c).is_none()
            && c.membros.iter().any(|m| {
                matches!(&m.k, MembroK::Metodo { tipo: TipoMetodo::Operador, funcao, .. }
                    if funcao.nome.as_ref().is_some_and(|n| n.nome == "operador <"))
            })
            && !nome.is_empty()
    }

    /// A interface de ordem do alvo, quando a classe tem ordem e nem ela nem
    /// uma mãe dela diz `Comparável`.
    fn ordem_do_alvo(&self, c: &Classe, nome: &str) -> Vec<String> {
        let outro = if self.ordem_por_operador(c, nome) {
            nome.to_string()
        } else {
            let herdada = self
                .ancestrais(c)
                .iter()
                .any(|a| self.eh_comparavel(a) || !self.ordem_do_alvo(a, &a.nome.nome).is_empty());
            match self.ordem_propria(c) {
                Some(t) if !herdada && !self.eh_comparavel(c) => self.tjc(&t),
                _ => return Vec::new(),
            }
        };
        let i = if self.java() {
            "Comparable"
        } else {
            "IComparable"
        };
        vec![format!("{i}<{outro}>")]
    }

    fn interface(&mut self, c: &'a Classe, nome: &str) {
        let java = self.java();
        let g = self.cabecalho_generico(c);
        let h = self.heranca(c, nome, &[]);
        let kw = if java {
            "interface"
        } else {
            "public interface"
        };
        self.abrir(format!("{kw} {nome}{g}{h}"));
        for m in &c.membros {
            let MembroK::Metodo {
                tipo,
                funcao,
                sem_corpo,
            } = &m.k
            else {
                let cod = self.ainda_nao("o campo de uma interface", m.span);
                self.linha(format!("// {}", cod.s));
                continue;
            };
            let (ret, ps) = self.assinatura(funcao, !m.estatico);
            let ret = self.retorno_no_alvo(c, funcao, ret);
            let r = self.tj(&ret);
            let n = self.nome_metodo_decl(*tipo, funcao, &ret);
            if *sem_corpo {
                self.linha(format!("{r} {n}({});", ps.join(", ")));
            } else {
                let kw = if m.estatico {
                    "static"
                } else if java {
                    "default"
                } else {
                    "public"
                };
                self.abrir(format!("{kw} {r} {n}({})", ps.join(", ")));
                self.corpo_funcao(funcao, ret, false);
                self.fechar();
            }
        }
        self.fechar();
    }

    // ----- registro ------------------------------------------------------------------

    fn registro(&mut self, c: &'a Classe, nome: &str) {
        let java = self.java();
        let g = self.cabecalho_generico(c);
        let mut comps = Vec::new();
        for m in &c.membros {
            if let MembroK::Campo { decl, tipo, .. } = &m.k {
                if m.estatico {
                    continue;
                }
                let t = self.tipo_decl(decl.id);
                let tj = match (&t, tipo) {
                    (t, Some(ast)) if t.eh_aberto() => self.tipo_ast(ast, false),
                    _ => self.tj(&t),
                };
                comps.push(format!("{tj} {}", self.nome_membro(&decl.nome)));
            }
        }
        let h = self.heranca(c, nome, &self.ordem_do_alvo(c, nome));
        if java {
            self.abrir(format!("record {nome}{g}({}){h}", comps.join(", ")));
        } else {
            self.abrir(format!("public record {nome}{g}({}){h}", comps.join(", ")));
        }
        for m in &c.membros {
            match &m.k {
                MembroK::Campo { .. } if !m.estatico => {}
                MembroK::Metodo {
                    tipo: TipoMetodo::Construtor,
                    ..
                } => {
                    let cod = self.ainda_nao("o construtor de um registro", m.span);
                    self.linha(format!("// {}", cod.s));
                }
                _ => self.membro_classe(c, nome, m),
            }
        }
        self.fechar();
    }

    // ----- enumerações ---------------------------------------------------------------

    fn enumeracao_simples(&mut self, c: &'a Classe, nome: &str) {
        let java = self.java();
        let kw = if java { "enum" } else { "public enum" };
        let nomes: Vec<String> = c
            .variantes
            .iter()
            .map(|v| self.nome_membro(&v.nome.nome))
            .collect();
        let tem_membros = !c.membros.is_empty();
        if tem_membros && !java {
            // C#: os métodos vão para uma classe de extensão ao lado
            self.abrir(format!("{kw} {nome}"));
            self.linha(nomes.join(", "));
            self.fechar();
            self.abrir(format!("public static class {nome}Metodos"));
            for m in &c.membros {
                self.metodo_extensao_cs(nome, m);
            }
            self.fechar();
            return;
        }
        self.abrir(format!("{kw} {nome}"));
        if tem_membros {
            self.linha(format!("{};", nomes.join(", ")));
            for m in &c.membros {
                self.linha("");
                self.membro_classe(c, nome, m);
            }
        } else {
            self.linha(nomes.join(", "));
        }
        self.fechar();
    }

    fn metodo_extensao_cs(&mut self, nome: &str, m: &Membro) {
        let MembroK::Metodo { funcao, tipo, .. } = &m.k else {
            return;
        };
        let (ret, mut ps) = self.assinatura(funcao, true);
        ps.insert(0, format!("this {nome} self"));
        let r = self.tj(&ret);
        let n = self.nome_metodo_decl(*tipo, funcao, &ret);
        self.abrir(format!("public static {r} {n}({})", ps.join(", ")));
        if let Some(p) = funcao.params.iter().find(|p| p.decl.nome == "isto") {
            self.troca.insert(p.decl.id, "self".into());
        }
        self.corpo_funcao(funcao, ret, false);
        self.fechar();
    }

    fn enumeracao_com_dados(&mut self, c: &'a Classe, nome: &str) {
        let java = self.java();
        let g = self.cabecalho_generico(c);
        if java {
            let permits: Vec<String> = c
                .variantes
                .iter()
                .map(|v| format!("{nome}.{}", self.nome_membro(&v.nome.nome)))
                .collect();
            self.abrir(format!(
                "sealed interface {nome}{g} permits {}",
                permits.join(", ")
            ));
        } else {
            self.abrir(format!("public abstract record {nome}{g}"));
        }
        for v in &c.variantes {
            let vn = self.nome_membro(&v.nome.nome);
            let campos: Vec<String> = v
                .campos
                .iter()
                .map(|(d, t)| {
                    let td = self.tipo_decl(d.id);
                    let tj = if td.eh_aberto() {
                        self.tipo_ast(t, false)
                    } else {
                        self.tj(&td)
                    };
                    format!("{tj} {}", self.nome_membro(&d.nome))
                })
                .collect();
            if java {
                if campos.is_empty() {
                    self.linha(format!("record {vn}() implements {nome}{g} {{}}"));
                    self.linha(format!("{nome}{g} {vn} = new {vn}();"));
                } else {
                    self.linha(format!(
                        "record {vn}{g}({}) implements {nome}{g} {{}}",
                        campos.join(", ")
                    ));
                }
            } else if campos.is_empty() {
                self.linha(format!(
                    "public sealed record {vn}Caso() : {nome}{g} {{ public override string ToString() => \"{vn}\"; }}"
                ));
                self.linha(format!(
                    "public static readonly {nome}{g} {vn} = new {vn}Caso();"
                ));
            } else {
                self.linha(format!(
                    "public sealed record {vn}({}) : {nome}{g};",
                    campos.join(", ")
                ));
            }
        }
        for m in &c.membros {
            self.linha("");
            if java {
                // métodos de interface: `default`
                if let MembroK::Metodo { tipo, funcao, .. } = &m.k {
                    let (ret, ps) = self.assinatura(funcao, !m.estatico);
                    let ret = self.retorno_no_alvo(c, funcao, ret);
                    let r = self.tj(&ret);
                    let n = self.nome_metodo_decl(*tipo, funcao, &ret);
                    let kw = if m.estatico { "static" } else { "default" };
                    self.abrir(format!("{kw} {r} {n}({})", ps.join(", ")));
                    self.corpo_funcao(funcao, ret, false);
                    self.fechar();
                } else {
                    self.membro_classe(c, nome, m);
                }
            } else {
                self.membro_classe(c, nome, m);
            }
        }
        self.fechar();
    }

    // ----- membros -------------------------------------------------------------------

    fn membros(&mut self, c: &'a Classe, nome: &str) {
        let mut primeiro = true;
        for m in &c.membros {
            if !primeiro && matches!(m.k, MembroK::Metodo { .. }) {
                self.linha("");
            }
            primeiro = false;
            self.membro_classe(c, nome, m);
        }
        // `mescla`: os campos e métodos dela entram na classe, como se fossem
        // escritos ali; o que a classe declara com o mesmo nome vale mais
        let mut vistos: HashSet<String> = c.membros.iter().map(nome_do_membro).collect();
        for t in &c.mesclas {
            let Some(n) = nome_tipo_ast(t) else { continue };
            let Some(info) = self.classes.get(n.as_str()) else {
                continue;
            };
            let mescla = info.classe;
            for m in &mescla.membros {
                let chave = nome_do_membro(m);
                if matches!(m.k, MembroK::Metodo { .. }) && !vistos.insert(chave) {
                    continue;
                }
                if !primeiro && matches!(m.k, MembroK::Metodo { .. }) {
                    self.linha("");
                }
                primeiro = false;
                self.membro_classe(c, nome, m);
            }
        }
        self.construtores_herdados(c, nome);
    }

    /// `comparar(outro): inteiro`, o método que dá a ordem dos objetos: o tipo
    /// de `outro`. Uma enumeração já tem a ordem dela no alvo.
    fn outro_da_ordem(&self, c: &Classe, m: &Membro) -> Option<Tipo> {
        let MembroK::Metodo { tipo, funcao, .. } = &m.k else {
            return None;
        };
        if m.estatico
            || matches!(c.tipo, TipoClasse::Interface | TipoClasse::Enumeracao)
            || *tipo == TipoMetodo::Operador
            || funcao.nome.as_ref().is_none_or(|n| n.nome != "comparar")
        {
            return None;
        }
        let (ret, _) = self.assinatura(funcao, true);
        if !matches!(ret, Tipo::Inteiro) && !ret.eh_aberto() {
            return None;
        }
        let mut ps = funcao.params.iter().filter(|p| p.decl.nome != "isto");
        let p = ps.next()?;
        ps.next()
            .is_none()
            .then(|| match (self.tipo_decl(p.decl.id), &p.tipo) {
                // num método abstrato, só o tipo escrito diz
                (t, Some(ast)) if t.eh_aberto() => self.tipo_do_ast(ast),
                (t, _) => t,
            })
    }

    /// A ordem que a própria classe declara com `comparar`.
    fn ordem_propria(&self, c: &Classe) -> Option<Tipo> {
        c.membros.iter().find_map(|m| self.outro_da_ordem(c, m))
    }

    /// As classes de que `c` herda, da mais próxima à mais distante.
    fn ancestrais(&self, c: &Classe) -> Vec<&'a Classe> {
        let mut saida: Vec<&'a Classe> = Vec::new();
        let mut pai = c.pai.as_ref().and_then(nome_tipo_ast);
        while let Some(i) = pai.and_then(|p| self.classes.get(&p)) {
            if saida.len() > 32 {
                break;
            }
            saida.push(i.classe);
            pai = i.classe.pai.as_ref().and_then(nome_tipo_ast);
        }
        saida
    }

    /// O `compareTo` que o alvo usa para ordenar: o sinal do `comparar`.
    fn ponte_da_ordem(&mut self, c: &Classe, m: &Membro, nome: &str, ps: &[String]) {
        let Some(outro) = self.outro_da_ordem(c, m) else {
            return;
        };
        let herdada = self
            .ancestrais(c)
            .iter()
            .any(|a| self.ordem_propria(a).as_ref() == Some(&outro));
        let MembroK::Metodo { funcao, .. } = &m.k else {
            return;
        };
        if herdada {
            return;
        }
        let Some(p) = funcao.params.iter().find(|p| p.decl.nome != "isto") else {
            return;
        };
        let o = self.nome_decl(&p.decl);
        // `comparar(outro)` sem tipo numa classe que diz com quem se compara
        let dito = c.interfaces.iter().find_map(|t| match t {
            TipoAst::Nome { argumentos, .. }
                if outro.eh_aberto()
                    && matches!(
                        nome_tipo_ast(t).as_deref(),
                        Some("Comparável" | "Comparavel")
                    ) =>
            {
                Some(match argumentos.first() {
                    Some(a) => self.tipo_ast(a, true),
                    None => self.nome_classe(&c.nome.nome),
                })
            }
            _ => None,
        });
        let param = dito.map_or_else(|| ps.join(", "), |t| format!("{t} {o}"));
        let mut valor = format!("{nome}({o})");
        if self.assinatura(funcao, true).0.eh_aberto() {
            let f = if self.java() {
                "Gandr.comoInteiro"
            } else {
                "Gandr.ComoInteiro"
            };
            valor = format!("{f}({valor})");
        }
        let (cab, sinal) = if self.java() {
            ("public int compareTo", "Long.signum")
        } else {
            ("public int CompareTo", "Math.Sign")
        };
        self.linha("");
        self.abrir(format!("{cab}({param})"));
        self.linha(format!("return {sinal}({valor});"));
        self.fechar();
    }

    /// Onde o método implementa uma interface (ou mãe) genérica com um
    /// parâmetro de tipo: (retorno em caixa, parâmetros em caixa). O Java não
    /// aceita `long próximo()` no lugar de `T próximo()` com `T = Long`.
    fn posicoes_genericas(&self, c: &Classe, f: &Funcao) -> (bool, Vec<bool>) {
        let Some(nome) = f.nome.as_ref().map(|n| n.nome.clone()) else {
            return (false, Vec::new());
        };
        let n_params = f.params.iter().filter(|p| p.decl.nome != "isto").count();
        let mut ret = false;
        let mut ps = vec![false; n_params];
        let mut fila: Vec<TipoAst> = c.interfaces.clone();
        fila.extend(c.pai.clone());
        let mut vistos = 0;
        while let Some(t) = fila.pop() {
            vistos += 1;
            if vistos > 64 {
                break;
            }
            let TipoAst::Nome {
                nome: n,
                argumentos,
                ..
            } = &t
            else {
                continue;
            };
            match n.as_str() {
                "Iterador" if nome == "proximo" && !argumentos.is_empty() => ret = true,
                _ => {}
            }
            let Some(info) = self.classes.get(n.as_str()) else {
                continue;
            };
            let gen: Vec<String> = info
                .classe
                .genericos
                .iter()
                .map(|g| g.nome.clone())
                .collect();
            fila.extend(info.classe.interfaces.iter().cloned());
            fila.extend(info.classe.pai.clone());
            if gen.is_empty() {
                continue;
            }
            for mb in &info.classe.membros {
                let MembroK::Metodo { funcao: g, .. } = &mb.k else {
                    continue;
                };
                if g.nome.as_ref().map(|x| x.nome.as_str()) != Some(nome.as_str()) {
                    continue;
                }
                let eh_param = |t: &Option<TipoAst>| matches!(t, Some(TipoAst::Nome { nome, argumentos, .. }) if argumentos.is_empty() && gen.contains(nome));
                if eh_param(&g.retorno) {
                    ret = true;
                }
                for (i, p) in g
                    .params
                    .iter()
                    .filter(|p| p.decl.nome != "isto")
                    .enumerate()
                {
                    if i < ps.len() && eh_param(&p.tipo) {
                        ps[i] = true;
                    }
                }
            }
        }
        (ret, ps)
    }

    fn construtores_de(c: &Classe) -> Vec<&Funcao> {
        c.membros
            .iter()
            .filter_map(|m| match &m.k {
                MembroK::Metodo {
                    tipo: TipoMetodo::Construtor,
                    funcao,
                    ..
                } => Some(&**funcao),
                _ => None,
            })
            .collect()
    }

    /// No Gandr a classe sem construtor herda os da mãe; no Java e no C# não:
    /// os construtores da mãe viram construtores que só chamam `super`.
    fn construtores_herdados(&mut self, c: &'a Classe, nome: &str) {
        let java = self.java();
        if !Self::construtores_de(c).is_empty() {
            return;
        }
        let mut pai = c.pai.as_ref().and_then(nome_tipo_ast);
        let mut voltas = 0;
        while let Some(p) = pai {
            voltas += 1;
            if voltas > 32 {
                return;
            }
            let base = p.split('<').next().unwrap_or(&p).to_string();
            let Some(info) = self.classes.get(&base) else {
                // a mãe é da biblioteca (um erro): mensagem ou nada
                if base.starts_with("Erro") {
                    self.linha("");
                    if java {
                        self.linha(format!(
                            "public {nome}(String mensagem) {{ super(mensagem); }}"
                        ));
                        self.linha(format!("public {nome}() {{ super(); }}"));
                    } else {
                        self.linha(format!(
                            "public {nome}(string mensagem) : base(mensagem) {{ }}"
                        ));
                        self.linha(format!("public {nome}() : base() {{ }}"));
                    }
                }
                return;
            };
            let classe: &'a Classe = info.classe;
            let cs = Self::construtores_de(classe);
            if cs.is_empty() {
                pai = classe.pai.as_ref().and_then(nome_tipo_ast);
                continue;
            }
            for f in cs {
                let (_, ps) = self.assinatura(f, true);
                let args: Vec<String> = f
                    .params
                    .iter()
                    .filter(|p| p.decl.nome != "isto")
                    .map(|p| self.nome_decl(&p.decl))
                    .collect();
                self.linha("");
                if java {
                    self.linha(format!(
                        "public {nome}({}) {{ super({}); }}",
                        ps.join(", "),
                        args.join(", ")
                    ));
                } else {
                    self.linha(format!(
                        "public {nome}({}) : base({}) {{ }}",
                        ps.join(", "),
                        args.join(", ")
                    ));
                }
            }
            return;
        }
    }

    /// Nome de um método no alvo, pelo tipo de método.
    /// O retorno do método no Java: o que a mãe ou a interface diz, quando ela
    /// diz real e a classe escreve inteiro.
    fn retorno_no_alvo(&self, c: &Classe, f: &Funcao, ret: Tipo) -> Tipo {
        let (true, Some(n)) = (self.java(), &f.nome) else {
            return ret;
        };
        if n.nome == "paraTexto" && ret.eh_aberto() {
            return Tipo::Texto;
        }
        self.alargados
            .get(&(c.nome.nome.clone(), n.nome.clone()))
            .cloned()
            .unwrap_or(ret)
    }

    fn nome_metodo_decl(&self, tipo: TipoMetodo, f: &Funcao, ret: &Tipo) -> String {
        let java = self.java();
        let n = f.nome.as_ref().map(|d| d.nome.clone()).unwrap_or_default();
        let _ = ret;
        match tipo {
            TipoMetodo::Operador => {
                let simb = n.strip_prefix("operador ").unwrap_or(&n);
                pascal_se(metodo_operador(simb), java)
            }
            TipoMetodo::Obter => self.acessor(&n, false),
            TipoMetodo::Definir => self.acessor(&n, true),
            _ => match n.as_str() {
                "paraTexto" => pascal_se("toString", java),
                _ => {
                    if java {
                        self.nome_membro(&n)
                    } else {
                        pascal(&n)
                    }
                }
            },
        }
    }

    fn membro_classe(&mut self, c: &'a Classe, nome: &str, m: &'a Membro) {
        let java = self.java();
        let vis = visibilidade(m.visibilidade);
        let st = if m.estatico { " static" } else { "" };
        match &m.k {
            MembroK::Campo {
                decl,
                tipo,
                valor,
                constante,
            } => {
                let t = self.tipo_decl(decl.id);
                let tj = match (&t, tipo) {
                    (t, Some(ast)) if t.eh_aberto() => self.tipo_ast(ast, false),
                    _ => self.tj(&t),
                };
                let fin = if *constante {
                    if java {
                        " final"
                    } else {
                        " readonly"
                    }
                } else {
                    ""
                };
                let n = self.nome_membro(&decl.nome);
                if let Some(a) = &m.acessores {
                    let inicial = valor.as_ref().map(|v| match &t {
                        Tipo::Inteiro | Tipo::Real | Tipo::Logico | Tipo::Caractere => {
                            self.para(v, &t)
                        }
                        _ => self.elemento(v, &t),
                    });
                    self.propriedade_automatica_decl(nome, m, &decl.nome, &tj, a, inicial);
                    return;
                }
                match valor {
                    Some(v) => {
                        let s = match &t {
                            Tipo::Inteiro | Tipo::Real | Tipo::Logico | Tipo::Caractere => {
                                self.para(v, &t)
                            }
                            _ => self.elemento(v, &t),
                        };
                        self.linha(format!("{vis}{st}{fin} {tj} {n} = {s};"));
                    }
                    None => self.linha(format!("{vis}{st}{fin} {tj} {n};")),
                }
            }
            MembroK::Metodo {
                tipo,
                funcao,
                sem_corpo,
            } => {
                let (ret_caixa, caixa) = if java && !m.estatico {
                    self.posicoes_genericas(c, funcao)
                } else {
                    (false, Vec::new())
                };
                let (ret, ps) = self.assinatura_c(funcao, !m.estatico, &caixa);
                let ret = self.retorno_no_alvo(c, funcao, ret);
                let r = if ret_caixa {
                    self.tjc(&ret)
                } else {
                    self.tj(&ret)
                };
                let g = self.genericos(&funcao.genericos);
                let g = if g.is_empty() { g } else { format!("{g} ") };
                match tipo {
                    TipoMetodo::Construtor => {
                        if java {
                            self.abrir(format!("{vis} {nome}({})", ps.join(", ")));
                            self.corpo_funcao(funcao, Tipo::Vazio, false);
                        } else {
                            // C#: `super(...)` no começo vira `: base(...)`
                            let (base, resto) = self.base_cs(funcao);
                            self.abrir(format!("{vis} {nome}({}){base}", ps.join(", ")));
                            match resto {
                                Some(b) => {
                                    self.abertas.push(FuncaoAberta {
                                        retorno: Tipo::Vazio,
                                        anonima: false,
                                    });
                                    self.instrs(b);
                                    self.abertas.pop();
                                }
                                None => self.corpo_funcao(funcao, Tipo::Vazio, false),
                            }
                        }
                        self.fechar();
                    }
                    TipoMetodo::Obter if !java => {
                        let n = self.acessor(&funcao.nome.as_ref().unwrap().nome, false);
                        let set = self.definir_de(c, &funcao.nome.as_ref().unwrap().nome);
                        self.abrir(format!("{vis}{st} {r} {n}"));
                        self.abrir("get");
                        self.corpo_funcao(funcao, ret.clone(), false);
                        self.fechar();
                        if let Some(d) = set {
                            self.abrir("set");
                            if let Some(p) = d.params.iter().find(|p| p.decl.nome != "isto") {
                                self.troca.insert(p.decl.id, "value".into());
                            }
                            self.corpo_funcao(d, Tipo::Vazio, false);
                            self.fechar();
                        }
                        self.fechar();
                    }
                    TipoMetodo::Definir if !java => {
                        // escrito junto com o `obter`; sozinho, só o `set`
                        let n = funcao.nome.as_ref().unwrap().nome.clone();
                        if self.tem_obter(c, &n) {
                            return;
                        }
                        let tp = funcao
                            .params
                            .iter()
                            .find(|p| p.decl.nome != "isto")
                            .map(|p| self.tj(&self.tipo_decl(p.decl.id)))
                            .unwrap_or_else(|| "object".into());
                        let an = self.acessor(&n, false);
                        self.abrir(format!("{vis}{st} {tp} {an}"));
                        self.abrir("set");
                        if let Some(p) = funcao.params.iter().find(|p| p.decl.nome != "isto") {
                            self.troca.insert(p.decl.id, "value".into());
                        }
                        self.corpo_funcao(funcao, Tipo::Vazio, false);
                        self.fechar();
                        self.fechar();
                    }
                    _ => {
                        let n = self.nome_metodo_decl(*tipo, funcao, &ret);
                        let especial = matches!(n.as_str(), "toString" | "ToString");
                        let (vis, r) = match n.as_str() {
                            "toString" => ("public", "String".to_string()),
                            "ToString" => ("public override", "string".to_string()),
                            _ => (vis, r),
                        };
                        let abs = if *sem_corpo || m.abstrato {
                            " abstract"
                        } else if !java && !m.estatico && !especial && self.sobrescreve(c, &n) {
                            " override"
                        } else if !java && !m.estatico && !especial && !m.final_ {
                            " virtual"
                        } else {
                            ""
                        };
                        let w = self.restricoes_cs(&funcao.genericos);
                        let cab = if java {
                            format!("{vis}{st}{abs} {g}{r} {n}({})", ps.join(", "))
                        } else {
                            let g2 = self.genericos(&funcao.genericos);
                            format!("{vis}{st}{abs} {r} {n}{g2}({}){w}", ps.join(", "))
                        };
                        if *sem_corpo {
                            self.linha(format!("{cab};"));
                            self.ponte_da_ordem(c, m, &n, &ps);
                            return;
                        }
                        if java && n == "toString" {
                            self.linha("@Override");
                        }
                        self.abrir(cab);
                        self.corpo_funcao(funcao, ret, false);
                        self.fechar();
                        self.ponte_da_ordem(c, m, &n, &ps);
                    }
                }
            }
        }
    }

    /// `nome: tipo { obter; privado definir; }`: no Java, o campo privado com
    /// `getNome()` e `setNome()`; no C#, a propriedade automática do próprio C#.
    fn propriedade_automatica_decl(
        &mut self,
        classe: &str,
        m: &Membro,
        campo: &str,
        tj: &str,
        a: &Acessores,
        inicial: Option<String>,
    ) {
        let vis = visibilidade(m.visibilidade);
        let st = if m.estatico { " static" } else { "" };
        let ini = inicial.map(|s| format!(" = {s}")).unwrap_or_default();
        if self.java() {
            let n = self.nome_membro(campo);
            let fin = if a.definir.is_none() { " final" } else { "" };
            let dono = if m.estatico {
                classe.to_string()
            } else {
                "this".to_string()
            };
            self.linha(format!("private{st}{fin} {tj} {n}{ini};"));
            self.linha("");
            let g = self.acessor(campo, false);
            self.abrir(format!("{vis}{st} {tj} {g}()"));
            self.linha(format!("return {dono}.{n};"));
            self.fechar();
            if let Some(w) = a.definir {
                let sn = self.acessor(campo, true);
                self.linha("");
                self.abrir(format!("{}{st} void {sn}({tj} valor)", visibilidade(w)));
                self.linha(format!("{dono}.{n} = valor;"));
                self.fechar();
            }
        } else {
            let p = self.acessor(campo, false);
            let set = match a.definir {
                None => String::new(),
                Some(w) if w == m.visibilidade => " set;".to_string(),
                Some(w) => format!(" {} set;", visibilidade(w)),
            };
            let fim = if ini.is_empty() {
                String::new()
            } else {
                format!("{ini};")
            };
            self.linha(format!("{vis}{st} {tj} {p} {{ get;{set} }}{fim}"));
        }
    }

    fn definir_de(&self, c: &'a Classe, nome: &str) -> Option<&'a Funcao> {
        let _ = c;
        let i = self.classes.get(&c.nome.nome)?;
        for m in &i.classe.membros {
            if let MembroK::Metodo {
                tipo: TipoMetodo::Definir,
                funcao,
                ..
            } = &m.k
            {
                if funcao.nome.as_ref().is_some_and(|n| n.nome == nome) {
                    return Some(&**funcao);
                }
            }
        }
        None
    }

    fn tem_obter(&self, c: &Classe, nome: &str) -> bool {
        c.membros.iter().any(|m| {
            matches!(&m.k, MembroK::Metodo { tipo: TipoMetodo::Obter, funcao, .. }
                if funcao.nome.as_ref().is_some_and(|n| n.nome == nome))
        })
    }

    /// O método existe numa classe ancestral (C#: `override`).
    fn sobrescreve(&self, c: &Classe, nome_alvo: &str) -> bool {
        let mut atual = c.pai.as_ref().and_then(nome_tipo_ast);
        let mut voltas = 0;
        while let Some(p) = atual {
            voltas += 1;
            if voltas > 32 {
                break;
            }
            let Some(i) = self.classes.get(&p) else {
                break;
            };
            if i.classe
                .membros
                .iter()
                .any(|m| pascal(m.nome()) == nome_alvo)
            {
                return true;
            }
            atual = i.classe.pai.as_ref().and_then(nome_tipo_ast);
        }
        false
    }

    /// C#: separa um `super(...)` no começo do construtor.
    fn base_cs(&mut self, f: &'a Funcao) -> (String, Option<&'a [Instr]>) {
        let CorpoFuncao::Bloco(b) = &f.corpo else {
            return (String::new(), None);
        };
        let Some(primeira) = b.instrucoes.first() else {
            return (String::new(), None);
        };
        if let InstrK::Expr(x) = &primeira.tipo {
            if let ExprK::Chamada { funcao, args } = &x.tipo {
                if let ExprK::Super { nome, .. } = &funcao.tipo {
                    if nome == "construtor" {
                        let a = self.argumentos(x.id, args, None);
                        return (
                            format!(" : base({})", a.join(", ")),
                            Some(&b.instrucoes[1..]),
                        );
                    }
                }
            }
        }
        (String::new(), None)
    }
}

/// O nome de um membro, para saber se a classe já declara o que a mescla traz.
fn nome_do_membro(m: &Membro) -> String {
    match &m.k {
        MembroK::Campo { decl, .. } => decl.nome.clone(),
        MembroK::Metodo { funcao, tipo, .. } => format!(
            "{:?} {}",
            tipo,
            funcao.nome.as_ref().map(|n| n.nome.as_str()).unwrap_or("")
        ),
    }
}
