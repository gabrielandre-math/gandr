//! Árvore de chamadas de uma execução (`gandr diagrama chamadas`): cada nó é
//! uma chamada de função com os argumentos e o valor devolvido. Ótima para ver
//! a recursão de Fibonacci ou do merge sort.

use std::cell::RefCell;
use std::rc::Rc;

use gandr_bytecode::Proto;
use gandr_diagnosticos::Span;
use gandr_vm::{Captura, Controle, Observador, Valor, Vm};

use crate::{nova_vm, Projeto};

#[derive(Debug, Clone)]
pub struct No {
    pub funcao: String,
    pub argumentos: String,
    pub resultado: Option<String>,
    pub filhos: Vec<usize>,
    profundidade: usize,
}

#[derive(Debug, Clone, Default)]
pub struct Arvore {
    /// O nó 0 é o programa principal.
    pub nos: Vec<No>,
    /// Chamadas que não couberam no limite.
    pub omitidas: usize,
    pub saida: String,
}

struct Coletor {
    arvore: Rc<RefCell<Arvore>>,
    pilha: Vec<usize>,
    maximo: usize,
}

impl Observador for Coletor {
    fn passo(&mut self, _vm: &Vm, _t: Span) -> Controle {
        Controle::Continuar
    }

    fn chamada(&mut self, vm: &Vm, funcao: &Proto, argumentos: &[Valor]) {
        let d = vm.profundidade();
        let mut a = self.arvore.borrow_mut();
        // Quadros que saíram por exceção não avisaram o retorno.
        while self.pilha.len() > 1 && a.nos[*self.pilha.last().unwrap()].profundidade >= d {
            self.pilha.pop();
        }
        if a.nos.len() >= self.maximo {
            a.omitidas += 1;
            return;
        }
        let texto: Vec<String> = argumentos
            .iter()
            .map(|v| {
                let t = vm.exibir(v);
                if t.chars().count() > 24 {
                    format!("{}…", t.chars().take(23).collect::<String>())
                } else {
                    t
                }
            })
            .collect();
        let id = a.nos.len();
        a.nos.push(No {
            funcao: funcao.nome.to_string(),
            argumentos: texto.join(", "),
            resultado: None,
            filhos: Vec::new(),
            profundidade: d,
        });
        let pai = *self.pilha.last().unwrap();
        a.nos[pai].filhos.push(id);
        self.pilha.push(id);
    }

    fn retorno(&mut self, vm: &Vm, valor: &Valor) {
        let d = vm.profundidade() + 1;
        let mut a = self.arvore.borrow_mut();
        while self.pilha.len() > 1 {
            let topo = *self.pilha.last().unwrap();
            if a.nos[topo].profundidade > d {
                self.pilha.pop();
                continue;
            }
            if a.nos[topo].profundidade == d {
                a.nos[topo].resultado = Some(vm.exibir(valor));
                self.pilha.pop();
            }
            break;
        }
    }
}

/// Executa o projeto e devolve a árvore de chamadas (até `maximo` nós).
pub fn arvore_de_chamadas(p: &Projeto, entrada: &str, maximo: usize) -> Result<Arvore, String> {
    let captura = Captura::com_entrada(entrada);
    let saida = captura.saida.clone();
    let arvore = Rc::new(RefCell::new(Arvore {
        nos: vec![No {
            funcao: "programa".into(),
            argumentos: String::new(),
            resultado: None,
            filhos: Vec::new(),
            profundidade: 1,
        }],
        omitidas: 0,
        saida: String::new(),
    }));
    let mut vm = nova_vm(Box::new(captura));
    vm.limite_passos = Some(50_000_000);
    vm.observador = Some(Box::new(Coletor {
        arvore: arvore.clone(),
        pilha: vec![0],
        maximo,
    }));
    let r = crate::executar_projeto(&mut vm, p);
    vm.observador = None;
    drop(vm);
    let mut a = arvore.borrow().clone();
    a.saida = saida.borrow().clone();
    match r {
        Err(e) if e.codigo != "E0000" => Err(e.mensagem),
        _ => Ok(a),
    }
}

fn rotulo(n: &No) -> String {
    let mut s = format!("{}({})", n.funcao, n.argumentos);
    if let Some(r) = &n.resultado {
        if r != "nulo" {
            s.push_str(&format!(" = {r}"));
        }
    }
    s
}

impl Arvore {
    /// Mermaid `graph TD`.
    pub fn mermaid(&self) -> String {
        let mut s = String::from("graph TD\n");
        for (i, n) in self.nos.iter().enumerate() {
            let t = rotulo(n).replace('"', "#quot;");
            s.push_str(&format!("    n{i}[\"{t}\"]\n"));
        }
        for (i, n) in self.nos.iter().enumerate() {
            for f in &n.filhos {
                s.push_str(&format!("    n{i} --> n{f}\n"));
            }
        }
        if self.omitidas > 0 {
            s.push_str(&format!("    %% {} chamadas omitidas\n", self.omitidas));
        }
        s
    }

    /// Texto com recuo, um nó por linha.
    pub fn texto(&self) -> String {
        let mut s = String::new();
        fn andar(a: &Arvore, i: usize, nivel: usize, s: &mut String) {
            s.push_str(&"  ".repeat(nivel));
            s.push_str(&rotulo(&a.nos[i]));
            s.push('\n');
            for f in &a.nos[i].filhos {
                andar(a, *f, nivel + 1, s);
            }
        }
        for f in &self.nos[0].filhos {
            andar(self, *f, 0, &mut s);
        }
        if self.omitidas > 0 {
            s.push_str(&format!("({} chamadas omitidas)\n", self.omitidas));
        }
        s
    }

    /// SVG com a árvore em camadas (folhas lado a lado, pais centralizados).
    pub fn svg(&self) -> String {
        const ALT: f64 = 36.0;
        const VAO_V: f64 = 34.0;
        const VAO_H: f64 = 14.0;
        let largura = |i: usize| -> f64 {
            let t = rotulo(&self.nos[i]);
            (t.chars().count() as f64 * 7.4 + 20.0).max(40.0)
        };
        // posição x de cada nó por pós-ordem
        let mut x = vec![0.0; self.nos.len()];
        let mut nivel = vec![0usize; self.nos.len()];
        let mut cursor = 10.0;
        fn pos(
            a: &Arvore,
            i: usize,
            n: usize,
            x: &mut [f64],
            nivel: &mut [usize],
            cursor: &mut f64,
            largura: &dyn Fn(usize) -> f64,
        ) {
            nivel[i] = n;
            let filhos = &a.nos[i].filhos;
            if filhos.is_empty() {
                let w = largura(i);
                x[i] = *cursor + w / 2.0;
                *cursor += w + VAO_H;
                return;
            }
            for f in filhos {
                pos(a, *f, n + 1, x, nivel, cursor, largura);
            }
            let ini = x[filhos[0]];
            let fim = x[*filhos.last().unwrap()];
            x[i] = (ini + fim) / 2.0;
            let w = largura(i);
            if x[i] - w / 2.0 < 10.0 {
                x[i] = 10.0 + w / 2.0;
            }
        }
        let raizes = self.nos[0].filhos.clone();
        for r in &raizes {
            pos(self, *r, 0, &mut x, &mut nivel, &mut cursor, &largura);
        }
        let max_nivel = nivel.iter().copied().max().unwrap_or(0);
        let w_total = cursor.max(120.0);
        let h_total = (max_nivel as f64 + 1.0) * (ALT + VAO_V) + 10.0;
        let mut s = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w_total:.0}\" height=\"{h_total:.0}\" viewBox=\"0 0 {w_total:.0} {h_total:.0}\" font-family=\"Onest, sans-serif\" font-size=\"12\">\n<rect width=\"100%\" height=\"100%\" fill=\"#ffffff\"/>\n"
        );
        let y = |i: usize| 10.0 + nivel[i] as f64 * (ALT + VAO_V);
        let mut visitar: Vec<usize> = raizes.clone();
        let mut ordem = Vec::new();
        while let Some(i) = visitar.pop() {
            ordem.push(i);
            visitar.extend(self.nos[i].filhos.iter().copied());
        }
        for &i in &ordem {
            for &f in &self.nos[i].filhos {
                s.push_str(&format!(
                    "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#9a978f\"/>\n",
                    x[i],
                    y(i) + ALT,
                    x[f],
                    y(f)
                ));
            }
        }
        for &i in &ordem {
            let w = largura(i);
            let t = rotulo(&self.nos[i])
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;");
            s.push_str(&format!(
                "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{w:.1}\" height=\"{ALT}\" rx=\"8\" fill=\"#f4f2ee\" stroke=\"#1f9e66\"/>\n<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"#161614\">{t}</text>\n",
                x[i] - w / 2.0,
                y(i),
                x[i],
                y(i) + ALT / 2.0 + 4.0
            ));
        }
        s.push_str("</svg>\n");
        s
    }
}
