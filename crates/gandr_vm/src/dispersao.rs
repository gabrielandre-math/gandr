//! Protocolo `dispersão()`: objetos de classes que definem `operador ==` e
//! `dispersão()` entram em conjuntos e viram chave de dicionário pela
//! igualdade de valor, não pela identidade.
//!
//! A chave guardada é `Chave::Dispersao(h, vaga)`: `h` é o inteiro que o
//! método devolveu e `vaga` separa objetos diferentes que caíram na mesma
//! dispersão. Para achar um objeto, a máquina percorre as vagas de `h`
//! chamando o `==` até achar um igual ou uma vaga livre.

use std::cell::RefCell;
use std::rc::Rc;

use crate::valor::{Chave, Dic, Objeto, Valor};
use crate::{ErroExec, Resultado, Vm};

/// O método `dispersão` da classe, se ela também define `operador ==`.
fn metodo_dispersao(o: &Objeto) -> Option<Valor> {
    let m = &o.classe.metodos;
    if !m.contains_key("operador ==") {
        return None;
    }
    m.get("dispersão").or_else(|| m.get("dispersao")).cloned()
}

/// `v` usa o protocolo de dispersão?
pub fn usa_dispersao(v: &Valor) -> bool {
    matches!(v, Valor::Objeto(o) if metodo_dispersao(o).is_some())
}

fn dispersao_invalida(classe: &str, r: &Valor) -> ErroExec {
    ErroExec::novo(
        "E3014",
        format!(
            "`dispersão()` de {classe} devolveu {} e devia devolver inteiro",
            r.nome_tipo()
        ),
    )
    .explicando("conjuntos e dicionários usam o inteiro de `dispersão()` para achar o objeto e o `operador ==` para confirmar")
    .sugerindo("devolva um inteiro calculado com os mesmos campos que o `operador ==` compara")
}

impl Vm {
    /// A chave de `v` dentro de `d`: a vaga onde está um objeto igual a
    /// `v` ou, se não houver, a primeira vaga livre da sua dispersão (então
    /// serve tanto para procurar quanto para inserir). Valores que não usam
    /// o protocolo caem em `Chave::de`.
    pub fn chave_em(&mut self, d: &Rc<RefCell<Dic>>, v: &Valor) -> Resultado<Chave> {
        let Valor::Objeto(o) = v else {
            return Chave::de(v).ok_or_else(|| crate::chave_invalida(v));
        };
        let Some(f) = metodo_dispersao(o) else {
            return Chave::de(v).ok_or_else(|| crate::chave_invalida(v));
        };
        let h = match self.chamar(&f, std::slice::from_ref(v))? {
            Valor::Inteiro(h) => h,
            r => return Err(dispersao_invalida(&o.classe.nome, &r)),
        };
        let mut vaga = 0u32;
        loop {
            let k = Chave::Dispersao(h, vaga);
            let guardada = d.borrow().chave_guardada(&k).cloned();
            match guardada {
                None => return Ok(k),
                Some(g) => {
                    if self.igual_valores(v, &g)? {
                        return Ok(k);
                    }
                }
            }
            vaga += 1;
        }
    }

    /// `item em colecao`, usando o `==` e a `dispersão()` dos objetos.
    pub fn contem_valor(&mut self, colecao: &Valor, item: &Valor) -> Resultado<bool> {
        match colecao {
            Valor::Dicionario(d) | Valor::Conjunto(d) if usa_dispersao(item) => {
                self.dic_contem(d, item)
            }
            Valor::Vetor(_) | Valor::Tupla(_) if self.operador(item, "operador ==").is_some() => {
                let itens: Vec<Valor> = match colecao {
                    Valor::Vetor(v) => v.borrow().to_vec(),
                    Valor::Tupla(t) => t.to_vec(),
                    _ => Vec::new(),
                };
                for x in &itens {
                    if self.igual_valores(item, x)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            _ => crate::contem(colecao, item),
        }
    }

    pub fn dic_contem(&mut self, d: &Rc<RefCell<Dic>>, v: &Valor) -> Resultado<bool> {
        if !usa_dispersao(v) {
            return Ok(Chave::de(v).is_some_and(|k| d.borrow().contem(&k)));
        }
        let k = self.chave_em(d, v)?;
        Ok(d.borrow().contem(&k))
    }

    pub fn dic_obter(&mut self, d: &Rc<RefCell<Dic>>, v: &Valor) -> Resultado<Option<Valor>> {
        let k = self.chave_em(d, v)?;
        Ok(d.borrow().obter(&k).cloned())
    }

    pub fn dic_inserir(&mut self, d: &Rc<RefCell<Dic>>, k: Valor, x: Valor) -> Resultado<()> {
        let c = self.chave_em(d, &k)?;
        d.borrow_mut().inserir(c, k, x);
        Ok(())
    }

    pub fn dic_remover(&mut self, d: &Rc<RefCell<Dic>>, v: &Valor) -> Resultado<Option<Valor>> {
        let k = self.chave_em(d, v)?;
        Ok(d.borrow_mut().remover(&k))
    }

    /// Monta um dicionário (ou conjunto, com valores nulos) a partir de
    /// pares, respeitando a dispersão dos objetos.
    pub fn dic_de_pares(&mut self, pares: Vec<(Valor, Valor)>) -> Resultado<Rc<RefCell<Dic>>> {
        let d: Rc<RefCell<Dic>> = Rc::default();
        for (k, x) in pares {
            self.dic_inserir(&d, k, x)?;
        }
        Ok(d)
    }
}
