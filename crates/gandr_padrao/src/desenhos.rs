//! Desenhos de estruturas (seção 12.2 da especificação): `desenhar(valor)`
//! e `destacar(estrutura, rótulo, valor)`. O motor do desenho está em
//! `gandr_vm::desenho`.

use std::rc::Rc;

use gandr_diagnosticos::sem_acentos;
use gandr_vm::{ErroExec, FnNativa, Valor};

pub(crate) fn nativa(nome: &str) -> Option<FnNativa> {
    Some(match nome {
        "desenhar" => |vm, a| {
            let v = a.first().cloned().unwrap_or(Valor::Nulo);
            let formato = match a.get(1) {
                None | Some(Valor::Nulo) | Some(Valor::Ausente) => "texto".to_string(),
                Some(Valor::Texto(t)) => sem_acentos(t).to_lowercase(),
                Some(outro) => {
                    return Err(ErroExec::new_tipo(format!(
                        "desenhar: o formato precisa ser um texto (\"texto\" ou \"svg\"), mas recebeu {}",
                        outro.nome_tipo()
                    )))
                }
            };
            if formato != "texto" && formato != "svg" {
                return Err(ErroExec::novo(
                    "E3080",
                    format!("desenhar: formato desconhecido \"{formato}\""),
                )
                .sugerindo("use desenhar(valor) para o texto ou desenhar(valor, formato: \"svg\") para o SVG"));
            }
            let d = vm.desenho_de_valor(&v)?;
            if formato == "svg" {
                return Ok(Valor::texto(&d.em_svg()));
            }
            let texto = d.em_texto();
            let svg = || d.em_svg();
            if !vm.ambiente.figura("svg", &svg, &texto) {
                vm.escrever(&texto);
            }
            if let Some(mut obs) = vm.observador.take() {
                obs.desenho(vm, &d);
                vm.observador = Some(obs);
            }
            Ok(Valor::Nulo)
        },
        "destacar" => |vm, a| {
            let estrutura = a.first().cloned().unwrap_or(Valor::Nulo);
            let rotulo: Rc<str> = match a.get(1) {
                Some(Valor::Texto(t)) => t.clone(),
                Some(outro) => Rc::from(vm.exibir(outro)),
                None => Rc::from("destaque"),
            };
            let valor = a.get(2).cloned().unwrap_or(Valor::Nulo);
            if !gandr_vm::desenho::desenhavel(&estrutura) {
                return Err(gandr_vm::desenho::erro_nao_desenhavel(&estrutura));
            }
            vm.destacar(estrutura, rotulo, valor);
            Ok(Valor::Nulo)
        },
        _ => return None,
    })
}
