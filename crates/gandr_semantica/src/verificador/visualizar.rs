//! Conferência do decorador `@visualizar(como: "...", opções)` das classes
//! (seção 12.2 da especificação): a forma existe (E2160), os campos que a
//! forma lê existem na classe e no nó (E2161) e têm o tipo certo (E2162).
//! A forma e os nomes ficam no texto do decorador, guardado nos metadados da
//! classe (a reflexão mostra) e lido pela máquina para desenhar.

use gandr_diagnosticos::visualizar::{Forma, Papel, FORMAS};

use super::*;

/// Uma opção escrita no decorador: o nome, o valor e onde está.
struct Escrita {
    nome: String,
    valor: String,
    span: Span,
}

fn compativel(t: &Tipo, papel: Papel) -> bool {
    let t = match t {
        Tipo::Opcional(x) => x.as_ref(),
        t => t,
    };
    let livre = |t: &Tipo| {
        matches!(
            t,
            Tipo::Qualquer | Tipo::Erro | Tipo::Generico(..) | Tipo::Var(_)
        )
    };
    if livre(t) {
        return true;
    }
    match papel {
        Papel::Vetor | Papel::FilhosDoNo => matches!(t, Tipo::Vetor(_)),
        Papel::No | Papel::LigacaoDoNo => matches!(t, Tipo::Objeto(_) | Tipo::Nulo),
        Papel::Dicionario => matches!(t, Tipo::Dicionario(..)),
        Papel::Logico => matches!(t, Tipo::Logico),
        Papel::Inteiro => matches!(t, Tipo::Inteiro),
        Papel::VetorDeInteiros => {
            matches!(t, Tipo::Vetor(x) if livre(x) || matches!(**x, Tipo::Inteiro))
        }
        Papel::Matriz => matches!(t, Tipo::Vetor(x) if livre(x) || matches!(**x, Tipo::Vetor(_))),
        Papel::ValorDoNo => true,
    }
}

fn achar<'c>(campos: &'c [InfoCampo], nome: &str) -> Option<&'c InfoCampo> {
    campos.iter().find(|c| c.nome == nome).or_else(|| {
        let alvo = sem_acentos(nome);
        campos.iter().find(|c| sem_acentos(&c.nome) == alvo)
    })
}

impl Verificador<'_> {
    /// Confere os `@visualizar` de todas as classes (depois de montadas, para
    /// enxergar os campos herdados e as classes dos nós).
    pub(super) fn conferir_visualizar(&mut self, classes: &[Rc<Classe>]) {
        for c in classes {
            for d in &c.decoradores {
                if d.nome == "visualizar" {
                    self.visualizar_da_classe(c, d);
                }
            }
        }
    }

    fn visualizar_da_classe(&mut self, c: &Classe, d: &Decorador) {
        let Some(&idx) = self.ids_classe.get(&c.id) else {
            return;
        };
        let mut escritas = Vec::new();
        for (i, a) in d.args.iter().enumerate() {
            let nome = match &a.nome {
                Some((n, _)) => n.clone(),
                None if i == 0 => "como".to_string(),
                None => {
                    let dd = Diagnostico::erro(
                        "E2160",
                        "as opções de `@visualizar` precisam de nome",
                    )
                    .em(a.valor.span, "opção sem nome")
                    .sugerindo(
                        "escreva o nome da opção antes do valor, como `inicio: \"primeiro\"`",
                    );
                    self.erro(dd);
                    return;
                }
            };
            let ExprK::Texto(valor) = &a.valor.tipo else {
                let dd = Diagnostico::erro(
                    "E2160",
                    format!("o valor de `{nome}` em `@visualizar` precisa ser um texto"),
                )
                .em(a.valor.span, "não é um texto")
                .sugerindo(format!(
                    "escreva o nome entre aspas, como `{nome}: \"lista\"`"
                ));
                self.erro(dd);
                return;
            };
            let span = match &a.nome {
                Some((_, s)) => Span {
                    inicio: s.inicio,
                    fim: a.valor.span.fim,
                },
                None => a.valor.span,
            };
            escritas.push(Escrita {
                nome,
                valor: valor.to_string(),
                span,
            });
        }
        let Some(como) = escritas
            .iter()
            .find(|e| sem_acentos(&e.nome).to_lowercase() == "como")
        else {
            let dd = Diagnostico::erro("E2160", "falta a forma do desenho em `@visualizar`")
                .em(d.span, "sem `como`")
                .sugerindo("diga a forma, como `@visualizar(como: \"lista\")`")
                .com_nota(format!("formas: {}", nomes_formas()));
            self.erro(dd);
            return;
        };
        let Some(forma) = gandr_diagnosticos::visualizar::forma(&como.valor) else {
            let mut dd = Diagnostico::erro(
                "E2160",
                format!("forma de desenho desconhecida \"{}\"", como.valor),
            )
            .em(como.span, "forma desconhecida")
            .com_nota(format!("formas: {}", nomes_formas()));
            let s = mais_parecido(&como.valor, FORMAS.iter().map(|f| f.nome));
            dd = match s {
                Some(s) => dd.sugerindo(format!("você quis dizer \"{s}\"?")),
                None => dd.sugerindo("escolha uma das formas da nota"),
            };
            self.erro(dd);
            return;
        };
        let mut nomes: Vec<(&'static str, String, Option<Span>)> = Vec::new();
        for e in &escritas {
            if sem_acentos(&e.nome).to_lowercase() == "como" {
                continue;
            }
            let Some(o) = forma.opcao(&e.nome) else {
                let lista: Vec<&str> = forma.opcoes.iter().map(|o| o.nome).collect();
                let mut dd = Diagnostico::erro(
                    "E2160",
                    format!("a forma \"{}\" não tem a opção `{}`", forma.nome, e.nome),
                )
                .em(e.span, "opção desconhecida");
                dd = if lista.is_empty() {
                    dd.com_nota(format!("a forma \"{}\" não tem opções", forma.nome))
                } else {
                    dd.com_nota(format!(
                        "opções de \"{}\": {}",
                        forma.nome,
                        lista.join(", ")
                    ))
                };
                if let Some(s) = mais_parecido(&e.nome, lista.iter().copied()) {
                    dd = dd.sugerindo(format!("você quis dizer `{s}`?"));
                }
                self.erro(dd);
                continue;
            };
            nomes.push((o.nome, e.valor.clone(), Some(e.span)));
        }
        let nome_de = |opcao: &str| -> Option<(String, Option<Span>)> {
            if let Some((_, v, s)) = nomes.iter().find(|(o, _, _)| *o == opcao) {
                return Some((v.clone(), *s));
            }
            forma
                .opcao(opcao)
                .filter(|o| !o.padrao.is_empty())
                .map(|o| (o.padrao.to_string(), None))
        };
        let campos = self.ctx.classes[idx as usize].campos.clone();
        let classe = c.nome.nome.clone();
        let mut no: Option<u32> = None;
        let eh_no = forma.nome == "nó";
        for o in forma.opcoes {
            if o.papel.do_no() && !eh_no {
                continue;
            }
            let Some((campo, span)) = nome_de(o.nome) else {
                continue;
            };
            match achar(&campos, &campo) {
                Some(info) => {
                    if !compativel(&info.tipo, o.papel) {
                        self.tipo_incompativel(
                            forma,
                            &classe,
                            info,
                            o.papel,
                            span.unwrap_or(d.span),
                        );
                    } else if o.papel == Papel::No && no.is_none() {
                        let t = match &info.tipo {
                            Tipo::Opcional(x) => x.as_ref().clone(),
                            t => t.clone(),
                        };
                        if let Tipo::Objeto(r) = t {
                            no = Some(r.id);
                        }
                    }
                }
                None if o.obrigatoria || span.is_some() => {
                    self.campo_que_falta(
                        forma,
                        o.nome,
                        &classe,
                        &campo,
                        &campos,
                        span.unwrap_or(d.span),
                        span.is_some(),
                    );
                }
                None => {}
            }
        }
        let Some(no) = no else {
            return;
        };
        // Os campos do nó: os da forma, ou os escolhidos no `@visualizar(como: "nó")`
        // da classe do nó.
        let info_no = self.ctx.classes[no as usize].clone();
        let do_no = info_no.nome.clone();
        let campos_no = info_no.campos.clone();
        let nomes_no = self.nomes_do_no(no);
        let tem = |opcao: &str| -> Option<(String, Option<Span>)> {
            let (nome, span) = nome_de(opcao)?;
            if span.is_none() {
                if let Some((_, n)) = nomes_no.iter().find(|(o, _)| *o == opcao) {
                    return Some((n.clone(), None));
                }
            }
            Some((nome, span))
        };
        if forma.nome == "árvore" {
            let binaria = ["esquerda", "direita"]
                .iter()
                .all(|o| tem(o).is_some_and(|(n, _)| achar(&campos_no, &n).is_some()));
            let n_aria = tem("filhos").is_some_and(|(n, _)| achar(&campos_no, &n).is_some());
            if !binaria && !n_aria {
                let dd = Diagnostico::erro(
                    "E2161",
                    format!(
                        "o nó `{do_no}` da árvore não tem `esquerda` e `direita` nem `filhos`"
                    ),
                )
                .em(d.span, "a árvore lê os filhos de cada nó")
                .sugerindo("declare `esquerda` e `direita` (árvore binária) ou `filhos: No[]` (n-ária), ou diga os nomes com as opções `esquerda:`, `direita:` e `filhos:`");
                self.erro(dd);
            }
        }
        for o in forma.opcoes.iter().filter(|o| o.papel.do_no()) {
            let Some((campo, span)) = tem(o.nome) else {
                continue;
            };
            match achar(&campos_no, &campo) {
                Some(info) => {
                    if !compativel(&info.tipo, o.papel) {
                        self.tipo_incompativel(
                            forma,
                            &do_no,
                            info,
                            o.papel,
                            span.unwrap_or(d.span),
                        );
                    }
                }
                None if o.obrigatoria || span.is_some() => {
                    self.campo_que_falta(
                        forma,
                        o.nome,
                        &do_no,
                        &campo,
                        &campos_no,
                        span.unwrap_or(d.span),
                        span.is_some(),
                    );
                }
                None => {}
            }
        }
    }

    /// `@visualizar` numa função ou num método: só vale em classes.
    pub(super) fn visualizar_fora_de_classe(&mut self, d: &Decorador) {
        let dd = Diagnostico::erro("E2040", "`@visualizar` é para classes")
            .em(d.span, "aqui")
            .sugerindo("ponha `@visualizar(como: \"...\")` antes de `classe`, para desenhar os objetos dela");
        self.erro(dd);
    }

    /// Os nomes escolhidos no `@visualizar(como: "nó", ...)` da classe `id`.
    fn nomes_do_no(&self, id: u32) -> Vec<(&'static str, String)> {
        let nome = &self.ctx.classes[id as usize].nome;
        let Some(c) = self.a.classes.values().find(|c| &c.nome == nome) else {
            return Vec::new();
        };
        c.decoradores
            .iter()
            .filter_map(|d| gandr_diagnosticos::visualizar::Visualizar::de_texto(d))
            .filter(|v| v.forma.nome == "nó")
            .flat_map(|v| v.campos)
            .collect()
    }

    #[allow(clippy::too_many_arguments)]
    fn campo_que_falta(
        &mut self,
        forma: &Forma,
        opcao: &str,
        classe: &str,
        campo: &str,
        campos: &[InfoCampo],
        span: Span,
        escrito: bool,
    ) {
        let papel = forma
            .opcao(opcao)
            .map(|o| o.papel)
            .unwrap_or(Papel::ValorDoNo);
        let mut dd = Diagnostico::erro(
            "E2161",
            format!(
                "`{classe}` não tem o campo `{campo}` que o desenho \"{}\" usa",
                forma.nome
            ),
        )
        .em(
            span,
            if escrito {
                "campo inexistente".to_string()
            } else {
                format!("a forma \"{}\" lê o campo `{campo}`", forma.nome)
            },
        );
        let parecido = mais_parecido(campo, campos.iter().map(|c| c.nome.as_str()));
        dd = match parecido {
            Some(s) => dd.sugerindo(format!(
                "você quis dizer `{s}`? Diga o nome com a opção `{opcao}: \"{s}\"`"
            )),
            None => dd.sugerindo(format!(
                "declare o campo `{campo}` ({}) em `{classe}`, ou diga o nome do campo com a opção `{opcao}: \"...\"`",
                papel.descricao()
            )),
        };
        self.erro(dd);
    }

    fn tipo_incompativel(
        &mut self,
        forma: &Forma,
        classe: &str,
        info: &InfoCampo,
        papel: Papel,
        span: Span,
    ) {
        let dd = Diagnostico::erro(
            "E2162",
            format!(
                "o campo `{}` de `{classe}` é {}, mas o desenho \"{}\" precisa de {}",
                info.nome,
                info.tipo,
                forma.nome,
                papel.descricao()
            ),
        )
        .em(span, "tipo incompatível com a forma")
        .com_nota(format!(
            "o campo foi declarado como `{}: {}`",
            info.nome, info.tipo
        ))
        .sugerindo(format!(
            "use outra forma ou outro campo; a forma \"{}\" é: {}",
            forma.nome, forma.descricao
        ));
        self.erro(dd);
    }
}

fn nomes_formas() -> String {
    FORMAS
        .iter()
        .map(|f| format!("\"{}\"", f.nome))
        .collect::<Vec<_>>()
        .join(", ")
}
