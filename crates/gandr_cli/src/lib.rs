//! O caminho completo de um programa Gandr: texto, árvore, tipos, bytecode e execução.
//!
//! A linha de comando (`main.rs`), os testes de conformidade e, mais tarde,
//! o editor web usam estas funções.

use gandr_diagnosticos::{ordenar, Diagnostico, Fonte};
use gandr_semantica::{Contexto, METODOS};
use gandr_vm::{Ambiente, Captura, ErroExec, Valor, Vm};
use std::rc::Rc;

pub use gandr_bytecode::Proto;

/// Programa pronto para rodar.
pub struct Compilado {
    pub principal: Rc<Proto>,
    pub nglobais: usize,
    /// Avisos e dicas (não impedem a execução).
    pub avisos: Vec<Diagnostico>,
}

/// Analisa, verifica e compila. Em caso de erro devolve todos os diagnósticos.
pub fn compilar(texto: &str) -> Result<Compilado, Vec<Diagnostico>> {
    let mut ctx = Contexto::new();
    compilar_com(texto, &mut ctx, 0, false).map(|(c, _)| c)
}

/// Como `compilar`, mas com um contexto que sobrevive entre chamadas (REPL).
/// Devolve também o próximo id livre para a árvore da entrada seguinte.
pub fn compilar_com(
    texto: &str,
    ctx: &mut Contexto,
    primeiro_id: u32,
    repl: bool,
) -> Result<(Compilado, u32), Vec<Diagnostico>> {
    let r = gandr_sintaxe::analisar_a_partir(texto, primeiro_id);
    let mut diags = r.diagnosticos;
    if diags.iter().any(|d| d.eh_erro()) {
        ordenar(&mut diags);
        return Err(diags);
    }
    let analise = gandr_semantica::verificar(&r.programa, ctx);
    diags.extend(analise.diagnosticos.iter().cloned());
    ordenar(&mut diags);
    // o mesmo problema achado por dois caminhos aparece uma vez só
    diags.dedup_by(|a, b| {
        a.codigo == b.codigo && a.mensagem == b.mensagem && a.span_principal() == b.span_principal()
    });
    if diags.iter().any(|d| d.eh_erro()) {
        return Err(diags);
    }
    let principal = gandr_compilador::compilar(&r.programa, &analise, repl);
    Ok((
        Compilado {
            principal,
            nglobais: ctx.globais.len(),
            avisos: diags,
        },
        r.proximo_id,
    ))
}

/// Máquina virtual com a biblioteca padrão.
pub fn nova_vm(ambiente: Box<dyn Ambiente>) -> Vm {
    gandr_padrao::nova_vm(ambiente)
}

/// Executa um programa já compilado.
pub fn executar(vm: &mut Vm, c: &Compilado) -> Result<Valor, ErroExec> {
    vm.executar(c.principal.clone(), c.nglobais)
}

/// Bytecode legível de um programa.
pub fn desmontar(c: &Compilado) -> String {
    let nomes: Vec<&str> = gandr_semantica::NATIVAS.iter().map(|n| n.nome).collect();
    gandr_bytecode::desmontar(
        &c.principal,
        &|i| {
            nomes
                .get(i as usize)
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("#{i}"))
        },
        &|i| {
            METODOS
                .get(i as usize)
                .map(|m| format!("{}.{}", m.receptor.nome(), m.nome))
                .unwrap_or_else(|| format!("#{i}"))
        },
    )
}

/// Resultado de rodar um programa inteiro em memória (testes, editor web).
pub struct Rodada {
    pub saida: String,
    /// Erros de compilação, ou o erro de execução convertido em diagnóstico.
    pub diagnosticos: Vec<Diagnostico>,
    pub fonte: Fonte,
}

impl Rodada {
    pub fn ok(&self) -> bool {
        !self.diagnosticos.iter().any(|d| d.eh_erro())
    }

    /// Códigos dos erros, na ordem em que aparecem.
    pub fn codigos(&self) -> Vec<&'static str> {
        self.diagnosticos
            .iter()
            .filter(|d| d.eh_erro())
            .map(|d| d.codigo)
            .collect()
    }
}

/// Compila e roda `texto` com a entrada dada, capturando a saída.
/// `limite_passos` evita laços infinitos em testes e no editor web.
pub fn rodar(nome: &str, texto: &str, entrada: &str, limite_passos: Option<u64>) -> Rodada {
    let fonte = Fonte::new(nome, texto);
    match compilar(texto) {
        Err(diagnosticos) => Rodada {
            saida: String::new(),
            diagnosticos,
            fonte,
        },
        Ok(c) => {
            let captura = Captura::com_entrada(entrada);
            let saida = captura.saida.clone();
            let mut vm = nova_vm(Box::new(captura));
            vm.limite_passos = limite_passos;
            let mut diagnosticos = c.avisos.clone();
            if let Err(e) = executar(&mut vm, &c) {
                diagnosticos.push(e.para_diagnostico());
            }
            drop(vm);
            let saida = saida.borrow().clone();
            Rodada {
                saida,
                diagnosticos,
                fonte,
            }
        }
    }
}
