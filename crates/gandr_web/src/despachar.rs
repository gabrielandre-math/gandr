//! As funções do [`crate::abi`] chamadas pelo nome, para quem roda o núcleo
//! nativo (o app de computador em `desktop/`): os mesmos nomes, os mesmos
//! argumentos na mesma ordem (textos primeiro, depois números) e o mesmo JSON
//! de resposta. Assim o editor fala com o `gandr.wasm` no navegador e com o
//! processo nativo no computador sem mudar nenhum painel.
//!
//! Fora do navegador o relógio vem do sistema. A semente do aleatório também,
//! a não ser que quem chama fixe uma com [`com_semente`] (os testes de
//! exercício usam 12345, como no navegador).

use gandr_cli::json::Json;

use crate::ProjetoWeb;

fn numero(x: f64) -> Option<u64> {
    if x.is_finite() && x >= 1.0 {
        Some(x as u64)
    } else {
        None
    }
}

fn lista_de_textos(texto: &str) -> Vec<String> {
    Json::ler(texto)
        .ok()
        .and_then(|j| {
            j.lista().map(|xs| {
                xs.iter()
                    .filter_map(|x| x.texto().map(String::from))
                    .collect()
            })
        })
        .unwrap_or_default()
}

fn erro_interno(mensagem: impl Into<String>) -> String {
    Json::objeto()
        .com("erro_interno", mensagem.into())
        .escrever()
}

/// Roda `f` com a semente do aleatório fixa (`None`: a do relógio) e volta
/// ao relógio depois, mesmo se `f` entrar em pânico.
pub fn com_semente<R>(semente: Option<f64>, f: impl FnOnce() -> R) -> R {
    struct Voltar;
    impl Drop for Voltar {
        fn drop(&mut self) {
            gandr_vm::relogio::fixar_semente(None);
        }
    }
    let _voltar = Voltar;
    gandr_vm::relogio::fixar_semente(semente.filter(|s| s.is_finite()).map(|s| s.abs() as u64));
    f()
}

/// Número da página como índice (negativo ou inválido vale 0).
fn inteiro(x: f64) -> usize {
    if x.is_finite() && x > 0.0 {
        x as usize
    } else {
        0
    }
}

/// Chama a função `nome` com os `textos` e os `numeros` (o que faltar vale
/// texto vazio e zero) e devolve o texto JSON da resposta. Nome desconhecido
/// ou projeto ilegível respondem `{"erro_interno": mensagem}`, como no abi.
pub fn despachar(nome: &str, textos: &[String], numeros: &[f64]) -> String {
    let t = |i: usize| textos.get(i).map(String::as_str).unwrap_or("");
    let n = |i: usize| numeros.get(i).copied().unwrap_or(0.0);
    let projeto = || ProjetoWeb::ler(t(0));
    let r = match nome {
        "versao" => return crate::versao().to_string(),
        "verificar" => crate::verificar(t(0)),
        "executar" => crate::executar(t(0), t(1), numero(n(0))),
        "rastrear" => crate::rastrear(t(0), t(1), numero(n(0)).unwrap_or(0) as usize),
        "formatar" => crate::formatar(t(0)),
        "diagrama_classes" => crate::diagrama_classes(t(0)),
        "uml_tipos" => crate::uml_tipos(),
        "fluxograma" => crate::fluxograma(t(0), t(1)),
        "funcoes" => crate::funcoes(t(0)),
        "traduzir" => crate::traduzir(t(0), t(1)),
        "explicar" => crate::explicar(t(0)),
        "ia_provedores" => gandr_cli::ia::provedores_json(),
        "ia_requisicao" => return gandr_cli::ia::requisicao_json(t(0)),
        "ia_resposta" => return gandr_cli::ia::resposta_json(t(0), t(1), t(2), n(0), n(1) >= 1.0),
        "ia_modelos_requisicao" => return gandr_cli::ia::requisicao_modelos_json(t(0), t(1)),
        "ia_modelos_resposta" => return gandr_cli::ia::modelos_json(t(0), t(1), n(0)),
        "ia_sem_conexao" => return gandr_cli::ia::sem_conexao_json(t(0), t(1), n(0) >= 1.0),
        "usos_proibidos" => crate::usos_proibidos(t(0), &lista_de_textos(t(1))),
        "repl_avaliar" => crate::repl_avaliar(t(0), numero(n(0))),
        "repl_reiniciar" => {
            crate::repl_reiniciar();
            Json::objeto()
        }
        "viagem_passos" => crate::viagem_passos(inteiro(n(0)), inteiro(n(1))),
        "viagem_mesa" => crate::viagem_mesa(inteiro(n(0)), inteiro(n(1))),
        "viagem_csv" => crate::viagem_csv(),
        "viagem_fluxo" => crate::viagem_fluxo(inteiro(n(0)), t(0), t(1)),
        "viagem_fluxos" => crate::viagem_fluxos(inteiro(n(0)), t(0)),
        "viagem_procurar" => crate::viagem_procurar(inteiro(n(0)), n(1) >= 1.0, t(0)),
        "viagem_cenas" => crate::viagem_cenas(inteiro(n(0)), inteiro(n(1))),
        "viagem_partes" => crate::viagem_partes(inteiro(n(0))),
        "viagem_avaliar" => crate::viagem_avaliar(inteiro(n(0)), t(0)),
        "viagem_fechar" => {
            crate::viagem_fechar();
            Json::objeto()
        }
        "verificar_projeto"
        | "viagem_gravar"
        | "traduzir_projeto"
        | "executar_projeto"
        | "rastrear_projeto"
        | "testar_projeto"
        | "executar_interativo"
        | "arvore_chamadas"
        | "complexidade_funcoes"
        | "complexidade_medir"
        | "lsp"
        | "uml_gerar" => {
            let p = match projeto() {
                Ok(p) => p,
                Err(e) => return erro_interno(e),
            };
            match nome {
                "verificar_projeto" => crate::verificar_projeto(&p),
                "lsp" => crate::lsp(&p, t(1), t(2), t(3)),
                "traduzir_projeto" => crate::traduzir_para(&p, t(1)),
                "viagem_gravar" => crate::viagem_gravar(&p, t(1), inteiro(n(0))),
                "executar_projeto" => crate::executar_projeto(&p, t(1), numero(n(0))),
                "rastrear_projeto" => {
                    crate::rastrear_projeto(&p, t(1), numero(n(0)).unwrap_or(0) as usize)
                }
                "testar_projeto" => crate::testar_projeto(&p, Some(t(1)), Some(t(2)), numero(n(0))),
                "executar_interativo" => crate::executar_interativo(
                    &p,
                    t(1),
                    &lista_de_textos(t(2)),
                    n(0) >= 1.0,
                    numero(n(1)),
                ),
                "complexidade_funcoes" => crate::complexidade_funcoes(&p),
                "complexidade_medir" => crate::complexidade_medir(&p, t(1), t(2)),
                "uml_gerar" => crate::uml_gerar(&p, t(1), t(2), t(3)),
                _ => crate::arvore_chamadas(&p, t(1), numero(n(0)).unwrap_or(0) as usize),
            }
        }
        _ => return erro_interno(format!("operação desconhecida: {nome}")),
    };
    r.escrever()
}

/// Uma chamada vinda de fora do navegador: o que `web/chamadas.js` monta.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Chamada {
    pub nome: String,
    pub textos: Vec<String>,
    pub numeros: Vec<f64>,
    /// Semente pedida (`None`: a do relógio).
    pub semente: Option<f64>,
}

impl Chamada {
    /// Lê `{"nome", "textos", "numeros", "semente"}` (os três últimos são
    /// opcionais).
    pub fn de_json(texto: &str) -> Result<Chamada, String> {
        let j = Json::ler(texto).map_err(|e| format!("pedido ilegível: {e}"))?;
        let nome = j
            .obter("nome")
            .and_then(Json::texto)
            .ok_or("pedido sem nome")?
            .to_string();
        let textos = j
            .obter("textos")
            .and_then(Json::lista)
            .map(|xs| {
                xs.iter()
                    .map(|x| x.texto().unwrap_or("").to_string())
                    .collect()
            })
            .unwrap_or_default();
        let numeros = j
            .obter("numeros")
            .and_then(Json::lista)
            .map(|xs| xs.iter().map(|x| x.numero().unwrap_or(0.0)).collect())
            .unwrap_or_default();
        let semente = j.obter("semente").and_then(Json::numero);
        Ok(Chamada {
            nome,
            textos,
            numeros,
            semente,
        })
    }
}

/// Faz a chamada com a semente pedida e com `pagina` respondendo aos pedidos
/// de linha do `leia` interativo (`None`: fim da entrada). O programa roda com
/// a caixa fechada, como no navegador: sem disco, outros programas, rede nem
/// bibliotecas nativas. Um defeito interno (pânico) vira `{"erro_interno"}` e
/// a thread segue viva para a próxima.
pub fn chamar(c: &Chamada, pagina: Option<crate::entrada_web::Pagina>) -> String {
    use std::panic::{catch_unwind, AssertUnwindSafe};
    struct Limpar;
    impl Drop for Limpar {
        fn drop(&mut self) {
            crate::entrada_web::PAGINA.with(|p| *p.borrow_mut() = None);
            gandr_vm::ambiente::fechar_caixa(false);
        }
    }
    let _limpar = Limpar;
    crate::entrada_web::PAGINA.with(|p| *p.borrow_mut() = pagina);
    gandr_vm::ambiente::fechar_caixa(true);
    let r = catch_unwind(AssertUnwindSafe(|| {
        com_semente(c.semente, || despachar(&c.nome, &c.textos, &c.numeros))
    }));
    r.unwrap_or_else(|e| {
        let m = e
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| e.downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "pânico sem mensagem".into());
        erro_interno(format!(
            "defeito interno do Gandr ao chamar {}: {m}",
            c.nome
        ))
    })
}
