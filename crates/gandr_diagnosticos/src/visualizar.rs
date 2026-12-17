//! Formas do decorador `@visualizar(como: "...")` e as opções de cada uma.
//!
//! A mesma tabela serve ao verificador (que confere a forma, os campos e os
//! tipos) e à máquina virtual (que lê os campos para desenhar a estrutura).
//! Cada opção nomeada troca o nome de um campo, por exemplo
//! `@visualizar(como: "lista", inicio: "primeiro", proximo: "seguinte")`.

use crate::sem_acentos;

/// O que um campo precisa ser para a forma ser desenhada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Papel {
    /// Campo da estrutura com um vetor (`itens: T[]`, `baldes`).
    Vetor,
    /// Campo da estrutura com um nó ou nulo (`cabeça`, `raiz`).
    No,
    /// Campo da estrutura com um dicionário (`adjacência`).
    Dicionario,
    /// Campo da estrutura com um lógico (`dirigido`).
    Logico,
    /// Campo da estrutura com um inteiro (`início` da fila circular).
    Inteiro,
    /// Campo da estrutura com um vetor de inteiros (`pai` da união e busca).
    VetorDeInteiros,
    /// Campo da estrutura com um vetor de vetores (`dados` da matriz).
    Matriz,
    /// Campo do nó com o valor mostrado (`valor`, ou o `rotulo` extra).
    ValorDoNo,
    /// Campo do nó que aponta para outro nó ou nulo (`próximo`, `esquerda`).
    LigacaoDoNo,
    /// Campo do nó com o vetor dos filhos (`filhos` da árvore n-ária).
    FilhosDoNo,
}

impl Papel {
    /// O campo é do nó (e não da própria estrutura)?
    pub fn do_no(self) -> bool {
        matches!(
            self,
            Papel::ValorDoNo | Papel::LigacaoDoNo | Papel::FilhosDoNo
        )
    }

    /// Como o tipo esperado aparece nas mensagens.
    pub fn descricao(self) -> &'static str {
        match self {
            Papel::Vetor => "um vetor",
            Papel::No => "um nó (objeto) ou nulo",
            Papel::Dicionario => "um dicionário",
            Papel::Logico => "um lógico",
            Papel::Inteiro => "um inteiro",
            Papel::VetorDeInteiros => "um vetor de inteiros",
            Papel::Matriz => "um vetor de vetores",
            Papel::ValorDoNo => "um valor",
            Papel::LigacaoDoNo => "um nó (objeto) ou nulo",
            Papel::FilhosDoNo => "um vetor de nós",
        }
    }
}

/// Uma opção nomeada do decorador.
#[derive(Debug, Clone, Copy)]
pub struct Opcao {
    /// Nome da opção, sem acento (`inicio`, `proximo`).
    pub nome: &'static str,
    /// Nome padrão do campo (vazio: a opção não tem padrão, como `rotulo`).
    pub padrao: &'static str,
    /// A forma não desenha sem esse campo.
    pub obrigatoria: bool,
    pub papel: Papel,
}

/// Uma forma de desenho.
#[derive(Debug, Clone, Copy)]
pub struct Forma {
    /// Nome canônico, como no contrato (`"árvore"`, `"lista_dupla"`).
    pub nome: &'static str,
    pub opcoes: &'static [Opcao],
    pub descricao: &'static str,
}

const fn op(nome: &'static str, padrao: &'static str, obrigatoria: bool, papel: Papel) -> Opcao {
    Opcao {
        nome,
        padrao,
        obrigatoria,
        papel,
    }
}

const ITENS: &[Opcao] = &[op("itens", "itens", true, Papel::Vetor)];

/// Todas as formas, na ordem em que aparecem na ajuda.
pub const FORMAS: &[Forma] = &[
    Forma {
        nome: "pilha",
        opcoes: ITENS,
        descricao: "vetor `itens` desenhado em pé, com o topo (o último) em cima",
    },
    Forma {
        nome: "fila",
        opcoes: ITENS,
        descricao: "vetor `itens` deitado, da frente (o primeiro) ao fim",
    },
    Forma {
        nome: "deque",
        opcoes: ITENS,
        descricao: "vetor `itens` deitado, com início e fim",
    },
    Forma {
        nome: "fila_circular",
        opcoes: &[
            op("itens", "itens", true, Papel::Vetor),
            op("inicio", "início", true, Papel::Inteiro),
            op("quantidade", "quantidade", true, Papel::Inteiro),
        ],
        descricao: "vetor de capacidade fixa `itens`, com a frente em `inicio` e `quantidade` lugares ocupados que dão a volta no fim",
    },
    Forma {
        nome: "lista",
        opcoes: &[
            op("inicio", "cabeca", true, Papel::No),
            op("valor", "valor", true, Papel::ValorDoNo),
            op("proximo", "próximo", true, Papel::LigacaoDoNo),
        ],
        descricao: "nós em caixas ligadas por setas, a partir de `cabeca`",
    },
    Forma {
        nome: "lista_dupla",
        opcoes: &[
            op("inicio", "cabeca", true, Papel::No),
            op("fim", "cauda", false, Papel::No),
            op("valor", "valor", true, Papel::ValorDoNo),
            op("proximo", "próximo", true, Papel::LigacaoDoNo),
            op("anterior", "anterior", true, Papel::LigacaoDoNo),
        ],
        descricao: "nós com setas para os dois lados, de `cabeca` a `cauda`",
    },
    Forma {
        nome: "árvore",
        opcoes: &[
            op("raiz", "raiz", true, Papel::No),
            op("valor", "valor", true, Papel::ValorDoNo),
            op("esquerda", "esquerda", false, Papel::LigacaoDoNo),
            op("direita", "direita", false, Papel::LigacaoDoNo),
            op("filhos", "filhos", false, Papel::FilhosDoNo),
            op("rotulo", "", false, Papel::ValorDoNo),
        ],
        descricao: "árvore de cima para baixo, a partir de `raiz` (binária com `esquerda` e `direita`, ou n-ária com `filhos`)",
    },
    Forma {
        nome: "heap",
        opcoes: ITENS,
        descricao: "vetor `itens` desenhado como árvore e como vetor com índices",
    },
    Forma {
        nome: "tabela_hash",
        opcoes: &[op("baldes", "baldes", true, Papel::Vetor)],
        descricao: "um balde por linha, com o que cada balde guarda",
    },
    Forma {
        nome: "grafo",
        opcoes: &[
            op("adjacencia", "adjacência", true, Papel::Dicionario),
            op("dirigido", "dirigido", false, Papel::Logico),
        ],
        descricao: "vértices e arestas a partir do dicionário `adjacencia` (com pesos em pares (vizinho, peso))",
    },
    Forma {
        nome: "união_busca",
        opcoes: &[op("pai", "pai", true, Papel::VetorDeInteiros)],
        descricao: "floresta desenhada a partir do vetor `pai`",
    },
    Forma {
        nome: "matriz",
        opcoes: &[op("dados", "dados", true, Papel::Matriz)],
        descricao: "grade com os índices das linhas e das colunas",
    },
    Forma {
        nome: "nó",
        opcoes: &[
            op("valor", "", false, Papel::ValorDoNo),
            op("proximo", "", false, Papel::LigacaoDoNo),
            op("anterior", "", false, Papel::LigacaoDoNo),
            op("esquerda", "", false, Papel::LigacaoDoNo),
            op("direita", "", false, Papel::LigacaoDoNo),
            op("filhos", "", false, Papel::FilhosDoNo),
            op("rotulo", "", false, Papel::ValorDoNo),
        ],
        descricao: "marca a classe do nó de uma lista ou árvore (sem desenho próprio)",
    },
];

impl PartialEq for Forma {
    fn eq(&self, outra: &Forma) -> bool {
        self.nome == outra.nome
    }
}

fn normal(s: &str) -> String {
    sem_acentos(s).to_lowercase().replace([' ', '-'], "_")
}

/// A forma de nome `nome` (sem diferença de acento nem de maiúsculas).
pub fn forma(nome: &str) -> Option<&'static Forma> {
    let n = normal(nome);
    FORMAS.iter().find(|f| normal(f.nome) == n)
}

impl Forma {
    /// A opção de nome `nome` (sem diferença de acento: `início` e `inicio`).
    pub fn opcao(&self, nome: &str) -> Option<&'static Opcao> {
        let n = normal(nome);
        self.opcoes.iter().find(|o| o.nome == n)
    }
}

/// Os argumentos de um `@visualizar`: a forma e o nome escolhido para cada
/// campo (o padrão quando a opção não foi dada).
#[derive(Debug, Clone, PartialEq)]
pub struct Visualizar {
    pub forma: &'static Forma,
    /// Opção (nome sem acento) e o campo que ela nomeia.
    pub campos: Vec<(&'static str, String)>,
    /// A forma veio dos nomes dos campos (sem `@visualizar` na classe).
    pub inferida: bool,
}

impl Visualizar {
    /// Monta a partir dos pares (opção, valor) já lidos do decorador. Erro:
    /// a mensagem do que está errado (forma desconhecida, opção desconhecida).
    pub fn de_pares(pares: &[(String, String)]) -> Result<Visualizar, String> {
        let como = pares
            .iter()
            .find(|(n, _)| normal(n) == "como")
            .map(|(_, v)| v.as_str())
            .ok_or("falta a forma: escreva @visualizar(como: \"lista\")")?;
        let f = forma(como).ok_or_else(|| format!("forma desconhecida \"{como}\""))?;
        let mut campos: Vec<(&'static str, String)> = f
            .opcoes
            .iter()
            .filter(|o| !o.padrao.is_empty())
            .map(|o| (o.nome, o.padrao.to_string()))
            .collect();
        for (n, v) in pares {
            if normal(n) == "como" {
                continue;
            }
            let o = f
                .opcao(n)
                .ok_or_else(|| format!("a forma \"{}\" não tem a opção `{n}`", f.nome))?;
            campos.retain(|(x, _)| *x != o.nome);
            campos.push((o.nome, v.clone()));
        }
        Ok(Visualizar {
            forma: f,
            campos,
            inferida: false,
        })
    }

    /// Lê o texto de um decorador como a reflexão guarda:
    /// `@visualizar(como = "lista", inicio = "primeiro")`. `None` se o
    /// decorador não for `@visualizar` ou não puder ser lido.
    pub fn de_texto(texto: &str) -> Option<Visualizar> {
        let resto = texto.strip_prefix("@visualizar")?.trim();
        let dentro = resto.strip_prefix('(')?.strip_suffix(')')?;
        let mut pares = Vec::new();
        let mut cs = dentro.chars().peekable();
        loop {
            while cs.peek().is_some_and(|c| c.is_whitespace() || *c == ',') {
                cs.next();
            }
            if cs.peek().is_none() {
                break;
            }
            let mut nome = String::new();
            while let Some(&c) = cs.peek() {
                if c == '=' || c == ':' || c.is_whitespace() {
                    break;
                }
                nome.push(c);
                cs.next();
            }
            while cs
                .peek()
                .is_some_and(|c| c.is_whitespace() || *c == '=' || *c == ':')
            {
                cs.next();
            }
            if cs.next()? != '"' {
                return None;
            }
            let mut valor = String::new();
            loop {
                match cs.next()? {
                    '"' => break,
                    '\\' => match cs.next()? {
                        'n' => valor.push('\n'),
                        't' => valor.push('\t'),
                        'u' => {
                            let mut hex = String::new();
                            for c in cs.by_ref() {
                                if c == '}' {
                                    break;
                                }
                                if c != '{' {
                                    hex.push(c);
                                }
                            }
                            valor.push(char::from_u32(u32::from_str_radix(&hex, 16).ok()?)?);
                        }
                        c => valor.push(c),
                    },
                    c => valor.push(c),
                }
            }
            pares.push((nome, valor));
        }
        Visualizar::de_pares(&pares).ok()
    }

    /// A forma de uma classe sem `@visualizar`, pelos nomes dela e dos
    /// campos: o nó de uma lista ou árvore (`valor` e `próximo`, `esquerda`,
    /// `direita`...), a lista ligada (`cabeça`), a árvore (`raiz`), a pilha, a
    /// fila, o deque e o heap (um vetor `itens` numa classe com esse nome), a
    /// tabela hash (`baldes`), o grafo (`adjacência`) e a união e busca. Sem
    /// sinal claro, nada: um desenho errado ensina mais errado que nenhum.
    pub fn inferir(classe: &str, campos: &[&str]) -> Option<Visualizar> {
        let junto = |s: &str| normal(s).replace('_', "");
        let nome = junto(classe);
        let achar = |opcoes: &[&str]| -> Option<String> {
            campos
                .iter()
                .find(|c| opcoes.contains(&junto(c).as_str()))
                .map(|c| c.to_string())
        };
        let monta = |forma_: &str, pares: Vec<(&str, String)>| -> Option<Visualizar> {
            let mut todos: Vec<(String, String)> = vec![("como".into(), forma_.into())];
            todos.extend(pares.into_iter().map(|(o, c)| (o.to_string(), c)));
            let mut v = Visualizar::de_pares(&todos).ok()?;
            v.inferida = true;
            Some(v)
        };
        let tem_no_nome = |partes: &[&str]| partes.iter().any(|p| nome.contains(p));

        // nó: pelo menos uma ligação para outro nó
        let proximo = achar(&["proximo", "prox", "next", "seguinte", "sucessor"]);
        let anterior = achar(&["anterior", "ant", "prev", "previous", "antecessor"]);
        let esquerda = achar(&["esquerda", "esq", "left", "filhoesquerdo", "filhoesq"]);
        let direita = achar(&["direita", "dir", "right", "filhodireito", "filhodir"]);
        let filhos = achar(&["filhos", "children"]);
        let ligacoes = [&proximo, &anterior, &esquerda, &direita, &filhos];
        if ligacoes.iter().any(|l| l.is_some()) {
            let valor = achar(&[
                "valor", "dado", "dados", "info", "chave", "item", "elemento", "conteudo", "val",
                "data", "key", "value",
            ])
            .or_else(|| {
                campos
                    .iter()
                    .find(|c| !ligacoes.iter().any(|l| l.as_deref() == Some(**c)))
                    .map(|c| c.to_string())
            });
            let mut pares = Vec::new();
            for (o, c) in [
                ("valor", valor),
                ("proximo", proximo),
                ("anterior", anterior),
                ("esquerda", esquerda),
                ("direita", direita),
                ("filhos", filhos),
            ] {
                if let Some(c) = c {
                    pares.push((o, c));
                }
            }
            return monta("nó", pares);
        }

        if let Some(raiz) = achar(&["raiz", "root"]) {
            return monta("árvore", vec![("raiz", raiz)]);
        }
        let lista = tem_no_nome(&["lista", "list", "encadead", "ligada"]);
        let cabeca = achar(&["cabeca", "head"]).or_else(|| {
            lista
                .then(|| achar(&["inicio", "primeiro", "first"]))
                .flatten()
        });
        if let Some(cabeca) = cabeca {
            if tem_no_nome(&["dupla", "duplamente", "double", "doubly"]) {
                let mut pares = vec![("inicio", cabeca)];
                if let Some(fim) = achar(&["cauda", "tail", "fim", "ultimo", "last"]) {
                    pares.push(("fim", fim));
                }
                return monta("lista_dupla", pares);
            }
            return monta("lista", vec![("inicio", cabeca)]);
        }
        if let Some(itens) = achar(&[
            "itens",
            "elementos",
            "dados",
            "valores",
            "vetor",
            "array",
            "items",
            "elements",
        ]) {
            let forma_ = if tem_no_nome(&["pilha", "stack"]) {
                "pilha"
            } else if tem_no_nome(&["deque"]) {
                "deque"
            } else if tem_no_nome(&["heap", "prioridade", "priority"]) {
                "heap"
            } else if tem_no_nome(&["fila", "queue"]) {
                "fila"
            } else {
                return None;
            };
            return monta(forma_, vec![("itens", itens)]);
        }
        if let Some(baldes) = achar(&["baldes", "buckets"]) {
            return monta("tabela_hash", vec![("baldes", baldes)]);
        }
        if let Some(adj) = achar(&[
            "adjacencia",
            "adj",
            "vizinhos",
            "listaadjacencia",
            "adjacency",
        ]) {
            let mut pares = vec![("adjacencia", adj)];
            if let Some(d) = achar(&["dirigido", "direcionado", "orientado", "directed"]) {
                pares.push(("dirigido", d));
            }
            return monta("grafo", pares);
        }
        if tem_no_nome(&["uniao", "union", "disjunt"]) {
            if let Some(pai) = achar(&["pai", "pais", "parent"]) {
                return monta("união_busca", vec![("pai", pai)]);
            }
        }
        None
    }

    /// O nome do campo da opção, se houver.
    pub fn campo(&self, opcao: &str) -> Option<&str> {
        self.campos
            .iter()
            .find(|(o, _)| crate::sem_acentos(o) == crate::sem_acentos(opcao))
            .map(|(_, c)| c.as_str())
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_o_texto_da_reflexao() {
        let v =
            Visualizar::de_texto("@visualizar(como = \"lista\", inicio = \"primeiro\")").unwrap();
        assert_eq!(v.forma.nome, "lista");
        assert_eq!(v.campo("inicio"), Some("primeiro"));
        assert_eq!(v.campo("proximo"), Some("próximo"));
        let a = Visualizar::de_texto("@visualizar(como = \"arvore\", rótulo = \"cor\")").unwrap();
        assert_eq!(a.forma.nome, "árvore");
        assert_eq!(a.campo("rotulo"), Some("cor"));
        assert!(Visualizar::de_texto("@visualizar(como = \"listinha\")").is_none());
        assert!(Visualizar::de_texto("@outro(como = \"lista\")").is_none());
    }

    #[test]
    fn opcao_desconhecida_e_erro() {
        let e =
            Visualizar::de_pares(&[("como".into(), "pilha".into()), ("raiz".into(), "x".into())])
                .unwrap_err();
        assert!(e.contains("não tem a opção"), "{e}");
    }

    #[test]
    fn infere_pelos_nomes_dos_campos() {
        let no = Visualizar::inferir("No", &["valor", "esquerda", "direita"]).unwrap();
        assert_eq!(no.forma.nome, "nó");
        assert!(no.inferida);
        assert_eq!(no.campo("esquerda"), Some("esquerda"));
        let cel = Visualizar::inferir("Celula", &["dado", "prox"]).unwrap();
        assert_eq!(
            (cel.campo("valor"), cel.campo("proximo")),
            (Some("dado"), Some("prox"))
        );
        let arv = Visualizar::inferir("ArvoreBusca", &["raiz", "tamanho"]).unwrap();
        assert_eq!(
            (arv.forma.nome, arv.campo("raiz")),
            ("árvore", Some("raiz"))
        );
        assert_eq!(
            Visualizar::inferir("MinhaLista", &["cabeça"])
                .unwrap()
                .forma
                .nome,
            "lista"
        );
        assert_eq!(
            Visualizar::inferir("ListaDupla", &["inicio", "fim"])
                .unwrap()
                .forma
                .nome,
            "lista_dupla"
        );
        assert_eq!(
            Visualizar::inferir("PilhaDeTexto", &["itens"])
                .unwrap()
                .forma
                .nome,
            "pilha"
        );
        assert_eq!(
            Visualizar::inferir("FilaDeEspera", &["elementos"])
                .unwrap()
                .forma
                .nome,
            "fila"
        );
        assert_eq!(
            Visualizar::inferir("HeapMinimo", &["dados"])
                .unwrap()
                .forma
                .nome,
            "heap"
        );
        assert_eq!(
            Visualizar::inferir("Tabela", &["baldes", "n"])
                .unwrap()
                .forma
                .nome,
            "tabela_hash"
        );
        assert_eq!(
            Visualizar::inferir("Mapa", &["adjacência"])
                .unwrap()
                .forma
                .nome,
            "grafo"
        );
        assert_eq!(
            Visualizar::inferir("UniaoBusca", &["pai"])
                .unwrap()
                .forma
                .nome,
            "união_busca"
        );
        // sem sinal claro, nada
        assert!(Visualizar::inferir("Evento", &["inicio", "fim"]).is_none());
        assert!(Visualizar::inferir("Pessoa", &["nome", "pai"]).is_none());
        assert!(Visualizar::inferir("Carrinho", &["itens"]).is_none());
    }
}
