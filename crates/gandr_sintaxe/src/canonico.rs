//! Nomes embutidos sem acento e sem cedilha.
//!
//! As palavras reservadas já aceitam as duas grafias no lexador (`funcao` é
//! `função`), e os tipos, módulos, funções nativas e métodos de texto e de
//! vetor são procurados sem diferenciar acentos. Faltavam os nomes que o
//! programa usa como identificadores comuns: as classes de erro
//! (`ErroDeIndice`), as interfaces e registros embutidos (`Comparavel`,
//! `Reflexao`, os campos de `Medição`) e tudo o que os módulos `estruturas` e
//! `algoritmos` declaram (`ArvoreBinariaDeBusca`, `buscaBinaria`, `minimo`).
//!
//! A grafia canônica é a sem acento e sem cedilha (`ErroDeIndice`,
//! `buscaBinaria`), a forma oficial da linguagem; este passo troca, nos tokens,
//! a grafia com acento pela canônica, antes da análise. O texto do arquivo não muda: o formatador imprime o que o aluno
//! escreveu, e só as mensagens mostram a grafia canônica.
//!
//! Para não mexer nos nomes do próprio aluno, uma grafia que o arquivo declara
//! (`var minimo`, `função buscaBinaria`, um parâmetro `inicio: inteiro`) fica
//! como está, e os nomes dos módulos só valem nos arquivos que importam o
//! módulo.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use gandr_diagnosticos::{
    sem_acentos, CAMPOS_MEDICAO, CAMPOS_REFLEXAO, CLASSES_ERRO, CLASSES_EXTRAS,
};

use crate::token::{Tk, Token};

/// Onde vale uma grafia canônica.
#[derive(Clone)]
struct Entrada {
    canonico: String,
    /// `None`: vale em todo arquivo. `Some(m)`: só onde o módulo `m` é importado.
    modulo: Option<&'static str>,
    /// Métodos das interfaces embutidas (`temPróximo`, `próximo`): valem mesmo
    /// quando o arquivo os declara, porque a classe do aluno que implementa
    /// `Iterador` precisa da grafia da interface.
    sempre: bool,
}

/// Métodos das interfaces embutidas, trocados até nas declarações do aluno.
const DA_INTERFACE: &[&str] = &["temProximo", "proximo", "dispersao"];

/// Os nomes que valem em todo arquivo (classes de erro, interfaces e
/// registros embutidos). O primeiro que aparece fica.
fn tabela() -> &'static HashMap<String, Entrada> {
    static T: OnceLock<HashMap<String, Entrada>> = OnceLock::new();
    T.get_or_init(|| {
        let mut t: HashMap<String, Entrada> = HashMap::new();
        let nomes = CLASSES_ERRO
            .iter()
            .map(|(n, _)| *n)
            .chain(CLASSES_EXTRAS.iter().copied())
            .chain(CAMPOS_REFLEXAO.iter().copied())
            .chain(CAMPOS_MEDICAO.iter().copied())
            .chain(DA_INTERFACE.iter().copied());
        for nome in nomes {
            let chave = sem_acentos(nome);
            if t.contains_key(&chave) {
                continue;
            }
            t.insert(
                chave,
                Entrada {
                    canonico: nome.to_string(),
                    modulo: None,
                    sempre: DA_INTERFACE.contains(&nome),
                },
            );
        }
        t
    })
}

/// Os nomes que o módulo embutido de posição `i` declara, sem acento para a
/// grafia canônica (o primeiro que aparece fica). Cada módulo só é lido na
/// primeira vez que um arquivo o importa, para que um programa que não
/// importa nada não pague a leitura dos módulos ao começar.
fn do_modulo(i: usize) -> &'static HashMap<String, String> {
    static T: OnceLock<Vec<OnceLock<HashMap<String, String>>>> = OnceLock::new();
    let todos = T.get_or_init(|| {
        gandr_padrao_gandr::MODULOS
            .iter()
            .map(|_| OnceLock::new())
            .collect()
    });
    todos[i].get_or_init(|| {
        let mut t = HashMap::new();
        let (tokens, _) = crate::lexer::tokenizar(gandr_padrao_gandr::MODULOS[i].codigo, 0);
        for tk in tokens {
            if let Tk::Nome(n) = tk.tk {
                let chave = sem_acentos(&n);
                t.entry(chave).or_insert(n);
            }
        }
        t
    })
}

/// A grafia canônica de `chave` e se ela vale neste arquivo. Os nomes de
/// todo arquivo vêm primeiro; depois vale o primeiro módulo, na ordem de
/// `MODULOS`, que declara o nome, e só se o arquivo o importa.
fn procurar(chave: &str, importados: &[&'static str]) -> Option<Entrada> {
    if let Some(e) = tabela().get(chave) {
        return Some(e.clone());
    }
    // sem importar nenhum módulo, nome de módulo nenhum vale
    if importados.is_empty() {
        return None;
    }
    let mods = gandr_padrao_gandr::MODULOS;
    let ultimo = mods.iter().rposition(|m| importados.contains(&m.nome))?;
    for (i, m) in mods.iter().enumerate().take(ultimo + 1) {
        if let Some(c) = do_modulo(i).get(chave) {
            return Some(Entrada {
                canonico: c.clone(),
                modulo: Some(m.nome),
                sempre: DA_INTERFACE.contains(&c.as_str()),
            });
        }
    }
    None
}

/// O que um arquivo declara e importa, para decidir o que trocar.
#[derive(Default, Clone)]
pub struct Canonizador {
    declarados: HashSet<String>,
    modulos: Vec<&'static str>,
}

impl Canonizador {
    /// Lê as declarações e importações do arquivo inteiro.
    pub fn novo(tokens: &[Token]) -> Canonizador {
        let mut c = Canonizador::default();
        let nome = |i: usize| match tokens.get(i).map(|t| &t.tk) {
            Some(Tk::Nome(n)) => Some(n.as_str()),
            _ => None,
        };
        let reservada = |i: usize| match tokens.get(i).map(|t| &t.tk) {
            Some(Tk::Reservada(r)) => Some(sem_acentos(r)),
            _ => None,
        };
        for i in 0..tokens.len() {
            let Some(n) = nome(i) else { continue };
            let anterior = i.checked_sub(1).map(|j| &tokens[j].tk);
            let declara_antes = match anterior {
                Some(Tk::Var | Tk::Const | Tk::Funcao | Tk::Para) => true,
                Some(Tk::Reservada(_)) => matches!(
                    reservada(i - 1).as_deref(),
                    Some("classe" | "interface" | "enumeracao" | "registro" | "extensao")
                ),
                Some(Tk::Nome(c)) => c == "cada" || c == "como",
                _ => false,
            };
            let seguinte = tokens.get(i + 1).map(|t| &t.tk);
            let declara_depois = matches!(seguinte, Some(Tk::DoisPontos | Tk::SetaDupla))
                || (matches!(seguinte, Some(Tk::AbreParen)) && eh_metodo(tokens, i + 1));
            if declara_antes || declara_depois {
                c.declarados.insert(n.to_string());
            }
        }
        // importar m / importar m como x / importar { a, b } de m
        for i in 0..tokens.len() {
            if reservada(i).as_deref() != Some("importar") {
                continue;
            }
            let alvo = if matches!(tokens.get(i + 1).map(|t| &t.tk), Some(Tk::AbreChave)) {
                let mut j = i + 2;
                while j < tokens.len() && !matches!(tokens[j].tk, Tk::FechaChave) {
                    j += 1;
                }
                if nome(j + 1) == Some("de") {
                    nome(j + 2)
                } else {
                    None
                }
            } else {
                nome(i + 1)
            };
            if let Some(m) = alvo.and_then(gandr_padrao_gandr::modulo) {
                c.modulos.push(m.nome);
            }
        }
        c
    }

    /// Troca as grafias sem acento dos nomes embutidos pela canônica.
    pub fn aplicar(&self, tokens: &mut [Token]) {
        for tk in tokens.iter_mut() {
            let Tk::Nome(n) = &tk.tk else { continue };
            let Some(e) = procurar(&sem_acentos(n), &self.modulos) else {
                continue;
            };
            if *n == e.canonico {
                continue;
            }
            if !e.sempre && self.declarados.contains(n.as_str()) {
                continue;
            }
            if let Some(m) = e.modulo {
                if !self.modulos.contains(&m) {
                    continue;
                }
            }
            tk.tk = Tk::Nome(e.canonico.clone());
        }
    }
}

/// `nome(` abre a declaração de um método (o `)` correspondente é seguido de
/// `{`, `:` ou `=>`)? Chamadas como `se f() {` também passam, o que só deixa de
/// trocar uma grafia: o nome segue o que o aluno escreveu.
fn eh_metodo(tokens: &[Token], abre: usize) -> bool {
    let mut nivel = 0i32;
    for (j, t) in tokens.iter().enumerate().skip(abre) {
        match t.tk {
            Tk::AbreParen => nivel += 1,
            Tk::FechaParen => {
                nivel -= 1;
                if nivel == 0 {
                    return matches!(
                        tokens.get(j + 1).map(|t| &t.tk),
                        Some(Tk::AbreChave | Tk::DoisPontos | Tk::SetaDupla)
                    );
                }
            }
            Tk::NovaLinha | Tk::Fim => return false,
            _ => {}
        }
    }
    false
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::lexer::tokenizar;

    fn nomes(fonte: &str) -> Vec<String> {
        let (mut tokens, _) = tokenizar(fonte, 0);
        Canonizador::novo(&tokens).aplicar(&mut tokens);
        tokens
            .into_iter()
            .filter_map(|t| match t.tk {
                Tk::Nome(n) => Some(n),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn classes_de_erro_e_interfaces_valem_sem_acento() {
        let n = nomes("pegue (e: ErroDeIndice) { }\nclasse A implementa Comparavel<A> { }");
        assert!(n.contains(&"ErroDeIndice".to_string()));
        assert!(n.contains(&"Comparavel".to_string()));
    }

    #[test]
    fn nomes_dos_modulos_so_valem_com_o_importar() {
        let sem = nomes("var a = estruturas.ArvoreBinariaDeBusca();");
        assert!(sem.contains(&"ArvoreBinariaDeBusca".to_string()));
        let com = nomes(
            "importar estruturas;\nvar a = novo estruturas.ArvoreBinariaDeBusca();\na.minimo();",
        );
        assert!(com.contains(&"ArvoreBinariaDeBusca".to_string()));
        assert!(com.contains(&"minimo".to_string()));
        let lista = nomes("importar { buscaBinaria } de algoritmos;\nbuscaBinaria([1], 1);");
        assert_eq!(lista.iter().filter(|n| *n == "buscaBinaria").count(), 2);
    }

    #[test]
    fn nomes_declarados_pelo_aluno_ficam_como_estao() {
        let n = nomes("importar estruturas;\nvar mínimo = 1;\nfunção início(último: inteiro) { }\nescreva(mínimo);");
        assert!(n.contains(&"mínimo".to_string()));
        assert!(n.contains(&"início".to_string()));
        assert!(n.contains(&"último".to_string()));
        assert!(!n
            .iter()
            .any(|x| x == "minimo" || x == "inicio" || x == "ultimo"));
    }

    #[test]
    fn metodos_do_iterador_seguem_a_interface() {
        let n = nomes("classe C implementa Iterador<inteiro> {\n    temProximo(): logico { retorna falso; }\n    proximo(): inteiro { retorna 0; }\n}");
        assert!(n.contains(&"temProximo".to_string()));
        assert!(n.contains(&"proximo".to_string()));
        assert!(n.contains(&"Iterador".to_string()));
    }
}
