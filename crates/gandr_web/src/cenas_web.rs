//! Os passos do modo de assistir (web/ui/src/imersivo): só os do código do
//! aluno, cada um com o que a cena precisa para mostrar a linha que rodou. São
//! os dados do painel de memória mais as contas de todas as linhas que
//! terminaram ali e os objetos que a linha leu e escreveu.

use std::collections::HashMap;
use std::rc::Rc;

use gandr_cli::desenhos::{
    letras_da_cena_json, listas_da_cena_json, painel_da_cena_json, retas_da_cena_json,
};
use gandr_cli::json::Json;
use gandr_cli::leitura::funcoes_json;
use gandr_cli::mesa::Biblioteca;
use gandr_cli::rastreio::{passo_json, passo_json_sem};
use gandr_cli::viagem::{ContaFeita, Viagem};
use gandr_cli::Projeto;
use gandr_diagnosticos::Span;
use gandr_vm::{Marcas, Retrato};

use crate::viagem_web::com_sessao;
use crate::Mapa;

/// Máximo de passos da execução lidos por pedido.
pub const PASSOS_POR_CENA: usize = 256;

/// Os campos das classes do programa, fora as da biblioteca, que são da classe.
fn campos_das_classes(p: &Projeto, b: &Biblioteca) -> Vec<String> {
    let dele = |base: u32| !b.contem(Span::new(base as usize, base as usize));
    let meus = p.modulos.iter().filter(|m| dele(m.base));
    meus.flat_map(|m| m.campos_estaticos()).collect()
}

fn conta_json(mapa: &Mapa, c: &ContaFeita) -> Json {
    let partes = c.conta.partes.iter().map(|p| {
        Json::objeto()
            .com("texto", p.texto.as_str())
            .com("com", p.com.clone())
            .com("valor", p.valor.as_str())
    });
    let mut j = mapa
        .local_json(c.conta.trecho.inicio)
        .com("passo", c.comecou)
        .com("fundo", c.fundo)
        .com("partes", Json::Lista(partes.collect()));
    c.leitura.em_json(&mut j);
    j
}

/// `<No #4>` das contas, com o número que os retratos dão ao mesmo objeto
/// (`#0`: nenhum retrato o viu).
fn com_os_numeros(v: &Viagem<Rc<Projeto>>, j: &mut Json) {
    match j {
        Json::Texto(t) if t.contains(" #") => {
            let mut r = String::with_capacity(t.len());
            let mut resto = t.as_str();
            while let Some(i) = resto.find(" #") {
                let (antes, depois) = resto.split_at(i + 2);
                let fim = depois.bytes().take_while(u8::is_ascii_digit).count();
                r += antes;
                match depois[..fim].parse() {
                    Ok(n) if depois[fim..].starts_with('>') => {
                        r += &v.numero_do_objeto(n).unwrap_or(0).to_string();
                    }
                    _ => r += &depois[..fim],
                }
                resto = &depois[fim..];
            }
            r += resto;
            *t = r;
        }
        Json::Lista(xs) => xs.iter_mut().for_each(|x| com_os_numeros(v, x)),
        Json::Objeto(cs) => cs.iter_mut().for_each(|(_, x)| com_os_numeros(v, x)),
        _ => {}
    }
}

fn objetos_json(m: &Marcas<u64>) -> Json {
    let ids = |xs: &[u64]| Json::Lista(xs.iter().map(|&x| Json::from(x)).collect());
    Json::objeto()
        .com("lidas", ids(&m.lidas))
        .com("escritas", ids(&m.escritas))
        .com("passadas", ids(&m.passadas))
}

/// Os passos do aluno entre `de` e `de + quantos` (até [`PASSOS_POR_CENA`]),
/// no formato de `viagem_passos`, com `contas` e `objetos`. Responde também
/// `ate` (de onde pedir o resto) e, no último pedaço, `fim`: as contas que o
/// fim do programa terminou, e `depois`: a memória depois da última linha.
pub fn viagem_cenas(de: usize, quantos: usize) -> Json {
    com_sessao(|s| {
        let v = &s.viagem;
        let p = v.projeto();
        let total = v.total();
        let ate = de
            .saturating_add(quantos.clamp(1, PASSOS_POR_CENA))
            .min(total);
        let b = Biblioteca::do_projeto(p);
        let mapa = Mapa::de_modulos(&p.modulos);
        let das_classes = campos_das_classes(p, &b);
        let acabou = ate >= total;
        // o passo `ate` é do próximo pedaço, a não ser quando é o fim
        let contas = match (de < total, acabou) {
            (false, _) => Vec::new(),
            (_, true) => v.contas_entre(&b, de, total),
            _ => v.contas_entre(&b, de, ate - 1),
        };
        let mut contas = contas.into_iter().peekable();
        let mut da_biblioteca = Vec::new();
        let mut anterior = v.vizinho_do_aluno(&b, de, true);
        let mut antes: Option<Retrato> = None;
        let mut corpos = HashMap::new();
        let mut passos = Vec::new();
        for k in de..ate {
            while let Some(c) = contas.next_if(|c| c.passo <= k) {
                da_biblioteca.push(conta_json(&mapa, &c));
            }
            if b.contem(v.marcos[k].trecho) {
                continue;
            }
            let Some(mut r) = v.retrato_com_usos(k) else {
                continue;
            };
            r.com_estaticos(&das_classes);
            r.com_os_no_ar();
            let saindo = r.com_saindo();
            r.com_em_conta();
            // depois do retrato: é ele que numera os objetos
            da_biblioteca.iter_mut().for_each(|c| com_os_numeros(v, c));
            // a pilha vai pela diferença: `mesmos` quadros são os do passo de antes
            let mesmos = antes.as_ref().map_or(0, |a| {
                let pares = a.quadros.iter().zip(&r.quadros);
                pares.take_while(|(x, y)| x == y).count()
            });
            let mut j = passo_json_sem(
                p,
                v.marcos[k].trecho,
                v.saida_ate(k),
                v.explicar_ao_aluno(&b, k, anterior),
                &r,
                antes.as_ref(),
                mesmos,
            );
            if mesmos > 0 {
                j.inserir("mesmos", mesmos);
            }
            if !saindo.is_empty() {
                let nomes = saindo.iter().map(|n| Json::from(&**n));
                j.inserir("saindo", Json::Lista(nomes.collect()));
            }
            s.com_formas(&r);
            let (desenhos, cobertas) = painel_da_cena_json(&r);
            j.inserir("desenhos", desenhos);
            j.inserir("cobertas", cobertas);
            com_ninguem(&mut j, &r);
            j.inserir("objetos", objetos_json(&r.usos.objetos));
            j.inserir("contas", Json::Lista(std::mem::take(&mut da_biblioteca)));
            if let Some(f) = funcoes_json(p, &r, &mut corpos) {
                j.inserir("funcoes", f);
            }
            if r.quadros.iter().any(|q| q.valor.is_some()) {
                let quem = r
                    .quadros
                    .iter()
                    .map(|q| q.valor.map_or(Json::Nulo, Json::from));
                j.inserir("valores", Json::Lista(quem.collect()));
            }
            if r.usos.comparou {
                j.inserir("comparou", true);
            }
            if let Some(ls) = letras_da_cena_json(&r) {
                j.inserir("letras", ls);
            }
            if let Some(ls) = listas_da_cena_json(&r) {
                j.inserir("listas", ls);
            }
            if let Some(x) = retas_da_cena_json(&r) {
                j.inserir("reta", x);
            }
            j.inserir("passo", k);
            passos.push(j);
            anterior = Some(k);
            antes = Some(r);
        }
        let mut j = Json::objeto()
            .com("total", total)
            .com("ate", ate)
            .com("passos", Json::Lista(passos));
        // contas que terminaram na biblioteca depois do último passo do aluno
        // seguem no pedaço seguinte
        if acabou {
            da_biblioteca.extend(contas.map(|c| conta_json(&mapa, &c)));
            da_biblioteca.iter_mut().for_each(|c| com_os_numeros(v, c));
            j.inserir("fim", Json::Lista(da_biblioteca));
            if let (Some(k), Some(mut r)) = (anterior, v.retrato_do_fim()) {
                r.com_estaticos(&das_classes);
                let trecho = v.marcos[k].trecho;
                let mut f = passo_json(p, trecho, &v.saida, String::new(), &r, antes.as_ref());
                s.com_formas(&r);
                let (desenhos, cobertas) = painel_da_cena_json(&r);
                f.inserir("desenhos", desenhos);
                f.inserir("cobertas", cobertas);
                com_ninguem(&mut f, &r);
                if let Some(fs) = funcoes_json(p, &r, &mut corpos) {
                    f.inserir("funcoes", fs);
                }
                j.inserir("depois", f);
            }
        } else {
            da_biblioteca.iter_mut().for_each(|c| com_os_numeros(v, c));
            j.inserir("resto", Json::Lista(da_biblioteca));
        }
        j
    })
}

/// O nome dos nós que o programa usa no lugar do nulo: `{"4": "NADA"}`.
fn com_ninguem(j: &mut Json, r: &Retrato) {
    let achados = r.classes.indicios.ninguem_no_retrato(r);
    if achados.is_empty() {
        return;
    }
    let mut nomes = Json::objeto();
    for (id, nome) in achados {
        nomes.inserir(&id.to_string(), nome.as_str());
    }
    j.inserir("ninguem", nomes);
}
