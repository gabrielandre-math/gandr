//! A aba Big O: as funções do arquivo principal com o palpite pela leitura do
//! código, e a medida de uma função num caso de entrada (uma chamada por caso,
//! para o painel ir preenchendo enquanto mede).

use gandr_cli::complexidade::{self, Caso, Parada};
use gandr_cli::json::Json;

use crate::{compilar_web, diagnosticos_no_mapa, ProjetoWeb};

/// 1234567 vira "1.234.567".
pub(crate) fn milhar(n: u64) -> String {
    let s = n.to_string();
    let mut saida = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            saida.push('.');
        }
        saida.push(c);
    }
    saida
}

fn caso_json(c: Caso) -> Json {
    Json::objeto()
        .com("chave", c.chave())
        .com("rotulo", c.rotulo())
}

/// `{"funcoes": [{nome, linha, parametros: [{nome, tipo, entrada}], casos:
/// [{chave, rotulo}], motivo, gerador, palpite: {notacao, nome, motivo,
/// linhas}, biblioteca}]}`. Só lê o texto do arquivo principal; não compila.
pub fn complexidade_funcoes(p: &ProjetoWeb) -> Json {
    let fs = complexidade::funcoes(p.texto_principal());
    Json::objeto().com(
        "funcoes",
        Json::Lista(
            fs.iter()
                .map(|f| {
                    Json::objeto()
                        .com("nome", f.nome.as_str())
                        .com("linha", f.linha)
                        .com(
                            "parametros",
                            Json::Lista(
                                f.parametros
                                    .iter()
                                    .map(|(nome, tipo, como)| {
                                        Json::objeto()
                                            .com("nome", nome.as_str())
                                            .com("tipo", tipo.as_str())
                                            .com("entrada", como.as_ref().map(|c| c.descricao()))
                                    })
                                    .collect(),
                            ),
                        )
                        .com(
                            "casos",
                            Json::Lista(f.casos.iter().map(|c| caso_json(*c)).collect()),
                        )
                        .com("motivo", f.motivo.as_deref())
                        .com("gerador", f.gerador.as_deref())
                        .com(
                            "palpite",
                            Json::objeto()
                                .com("notacao", f.palpite.notacao.as_str())
                                .com("nome", f.palpite.nome.as_str())
                                .com("motivo", f.palpite.motivo.as_str())
                                .com(
                                    "linhas",
                                    Json::Lista(
                                        f.palpite.linhas.iter().map(|l| Json::from(*l)).collect(),
                                    ),
                                ),
                        )
                        .com(
                            "biblioteca",
                            Json::Lista(
                                f.biblioteca
                                    .iter()
                                    .map(|b| Json::from(b.as_str()))
                                    .collect(),
                            ),
                        )
                })
                .collect(),
        ),
    )
}

fn parada_json(p: &Parada, orcamento: u64) -> Json {
    match p {
        Parada::Orcamento { n, previsto } => {
            Json::objeto().com("tipo", "orcamento").com("n", *n).com(
                "texto",
                format!(
                "parou antes de n = {}: a medida levaria uns {} passos, mais que o limite de {}",
                milhar(*n as u64),
                milhar(*previsto),
                milhar(orcamento)
            ),
            )
        }
        Parada::Estourou { n } => Json::objeto().com("tipo", "estourou").com("n", *n).com(
            "texto",
            format!(
                "parou em n = {}: passou do limite de {} passos",
                milhar(*n as u64),
                milhar(orcamento)
            ),
        ),
        Parada::Erro { n, mensagem } => Json::objeto().com("tipo", "erro").com("n", *n).com(
            "texto",
            format!("a função falhou com n = {}: {mensagem}", milhar(*n as u64)),
        ),
    }
}

/// Mede `funcao` no caso `caso` (`aleatoria`, `ordenada`, `invertida`, `n` ou
/// `gerada`). Devolve `{"compilou", "diagnosticos", "erro", "funcao", "caso",
/// "pontos": [{n, operacoes, comparacoes, atribuicoes, acessos, chamadas,
/// alocacoes, passos, ms}], "ajuste": null | {notacao, nome, indice, a, b,
/// erro}, "parada": null | {tipo, n, texto}, "funcoes": [{nome, proprias,
/// total, chamadas, ordem_propria, ordem_total}], "aviso_topo", "orcamento"}`.
pub fn complexidade_medir(p: &ProjetoWeb, funcao: &str, caso: &str) -> Json {
    let base = |erro: &str| {
        Json::objeto()
            .com("compilou", true)
            .com("erro", erro)
            .com("funcao", funcao)
    };
    let _pasta = p.abrir_pasta();
    let proj = match compilar_web(p) {
        Ok(proj) => proj,
        Err((mapa, ds)) => {
            return Json::objeto()
                .com("compilou", false)
                .com("diagnosticos", diagnosticos_no_mapa(&ds, &mapa))
                .com("erro", "o programa tem erros: corrija antes de medir")
                .com("funcao", funcao)
        }
    };
    let Some(c) = Caso::pela_chave(caso) else {
        return base(&format!("caso desconhecido: {caso}"));
    };
    let orcamento = complexidade::ORCAMENTO_PASSOS;
    let m = match complexidade::medir(&proj, p.texto_principal(), funcao, c, orcamento) {
        Ok(m) => m,
        Err(e) => return base(&e),
    };
    let pontos = Json::Lista(
        m.pontos
            .iter()
            .map(|pt| {
                let c = &pt.contadores;
                Json::objeto()
                    .com("n", pt.n)
                    .com("operacoes", pt.operacoes())
                    .com("comparacoes", c.comparacoes)
                    .com("atribuicoes", c.atribuicoes)
                    .com("acessos", c.acessos)
                    .com("chamadas", c.chamadas)
                    .com("alocacoes", c.alocacoes)
                    .com("passos", c.passos)
                    .com("ms", (pt.ms * 1000.0).round() / 1000.0)
            })
            .collect(),
    );
    let ajuste = m.ajuste.map(|a| {
        Json::objeto()
            .com("notacao", a.ordem.notacao)
            .com("nome", a.ordem.nome)
            .com("indice", a.indice)
            .com("a", a.a)
            .com("b", a.b)
            .com("erro", a.erro)
    });
    let numeros = |v: &[u64]| Json::Lista(v.iter().map(|x| Json::from(*x)).collect());
    let funcoes = Json::Lista(
        m.por_funcao
            .iter()
            .map(|f| {
                Json::objeto()
                    .com("nome", f.nome.as_str())
                    .com("proprias", numeros(&f.proprias))
                    .com("total", numeros(&f.total))
                    .com("chamadas", numeros(&f.chamadas))
                    .com(
                        "ordem_propria",
                        complexidade::ordem_das(&m.pontos, &f.proprias),
                    )
                    .com("ordem_total", complexidade::ordem_das(&m.pontos, &f.total))
            })
            .collect(),
    );
    Json::objeto()
        .com("compilou", true)
        .com("diagnosticos", Json::Lista(Vec::new()))
        .com("erro", Json::Nulo)
        .com("funcao", funcao)
        .com("caso", caso_json(c))
        .com("pontos", pontos)
        .com("ajuste", ajuste)
        .com(
            "parada",
            m.parada.as_ref().map(|p| parada_json(p, orcamento)),
        )
        .com("funcoes", funcoes)
        .com("aviso_topo", m.aviso_topo.as_deref())
        .com("orcamento", orcamento)
}
