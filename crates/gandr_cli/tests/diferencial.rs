//! Teste diferencial da máquina: programas válidos gerados de uma semente
//! fixa rodam no interpretador, no nativo (compilando já na primeira volta)
//! e nos dois com a coleta dos objetos em todo ponto seguro. A saída, o
//! código e a mensagem do erro têm de ser iguais nos quatro.
//!
//! `GANDR_DIFERENCIAL=n` muda quantos programas (o padrão é a versão rápida
//! da bateria), `GANDR_DIFERENCIAL_SEMENTE=s` muda a semente e
//! `GANDR_DIFERENCIAL_PASTA=dir` guarda os programas gerados.

use gandr_cli::{compilar, executar, ligar_nativo, nova_vm};
use gandr_vm::Captura;

struct Gerador {
    estado: u64,
    fonte: String,
    /// Variáveis inteiras visíveis, por bloco.
    escopos: Vec<Vec<String>>,
    proximo_nome: usize,
    recuo: usize,
    /// O que as expressões podem usar: 0 só contas e `rec`, 1 também `f1`,
    /// 2 também os vetores, o dicionário e os objetos, 3 também `fs`.
    alcance: u8,
    /// Só o que o nativo compila bem: contas, vetor, campos e métodos.
    numerico: bool,
}

impl Gerador {
    fn novo(semente: u64) -> Gerador {
        Gerador {
            estado: semente.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1,
            fonte: String::new(),
            escopos: vec![vec!["s".into()]],
            proximo_nome: 0,
            recuo: 0,
            alcance: 3,
            numerico: false,
        }
    }

    fn num(&mut self) -> u64 {
        // xorshift64*
        let mut x = self.estado;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.estado = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn ate(&mut self, n: u64) -> u64 {
        self.num() % n
    }

    fn chance(&mut self, em: u64) -> bool {
        self.ate(em) == 0
    }

    fn nome(&mut self, prefixo: &str) -> String {
        self.proximo_nome += 1;
        format!("{prefixo}{}", self.proximo_nome)
    }

    fn linha(&mut self, s: &str) {
        for _ in 0..self.recuo {
            self.fonte.push_str("    ");
        }
        self.fonte.push_str(s);
        self.fonte.push('\n');
    }

    fn var_inteira(&mut self) -> Option<String> {
        let todas: Vec<String> = self.escopos.iter().flatten().cloned().collect();
        if todas.is_empty() {
            return None;
        }
        let i = self.ate(todas.len() as u64) as usize;
        Some(todas[i].clone())
    }

    fn literal(&mut self) -> String {
        match self.ate(60) {
            0 => "4611686018427387904".into(),
            1 => "3037000500".into(),
            2 => "-9".into(),
            3 => "0".into(),
            _ => format!("{}", self.ate(100)),
        }
    }

    /// Posição segura num vetor de tamanho `t` (uma expressão).
    fn posicao(&mut self, t: &str, prof: u32) -> String {
        // na função numérica, o mínimo que o vetor e os objetos sempre têm
        let t = match (self.numerico, t) {
            (true, "tamanho(v)") => "3",
            (true, _) => "2",
            (false, t) => t,
        };
        let e = self.expr(prof + 1);
        format!("(({e}) % {t} + {t}) % {t}")
    }

    fn expr(&mut self, prof: u32) -> String {
        if prof > 3 || self.chance(3) {
            return match self.var_inteira() {
                Some(v) if self.chance(2) => v,
                _ => self.literal(),
            };
        }
        let arm = self.ate(16);
        let pode = match arm {
            7 => self.alcance >= 1,
            8 => self.alcance >= 3,
            9..=11 | 13 | 14 => self.alcance >= 2,
            _ => true,
        } && !(self.numerico && matches!(arm, 8 | 11 | 14 | 15));
        if !pode {
            return format!("({} + {})", self.expr(prof + 1), self.literal());
        }
        match arm {
            0..=5 => {
                let op = ["+", "-", "*", "+", "-"][self.ate(5) as usize];
                format!("({} {op} {})", self.expr(prof + 1), self.expr(prof + 1))
            }
            6 => {
                // divisor que raramente é zero
                let op = if self.chance(2) { "/" } else { "%" };
                let d = if self.chance(12) {
                    self.expr(prof + 1)
                } else {
                    format!("({} % 7 + 9)", self.expr(prof + 1))
                };
                format!("({} {op} {d})", self.expr(prof + 1))
            }
            7 => format!("f1({}, {})", self.expr(prof + 1), self.expr(prof + 1)),
            8 => {
                let i = self.ate(3);
                format!("fs[{i}]({})", self.expr(prof + 1))
            }
            9 => {
                let p = self.posicao("tamanho(objs)", prof);
                format!("objs[{p}].valor({})", self.expr(prof + 1))
            }
            10 => {
                let p = self.posicao("tamanho(v)", prof);
                format!("v[{p}]")
            }
            11 => {
                let k = self.ate(5);
                format!("d[\"k{k}\"]")
            }
            12 => format!("rec({})", self.ate(12)),
            13 => {
                let p = self.posicao("tamanho(objs)", prof);
                format!("objs[{p}].a")
            }
            14 => "tamanho(v) + tamanho(d)".to_string(),
            _ => {
                let a = self.expr(prof + 1);
                format!("tamanho(\"n${{{a}}}\")")
            }
        }
    }

    fn bloco(&mut self, prof: u32, n: u64) {
        self.recuo += 1;
        self.escopos.push(Vec::new());
        for _ in 0..n {
            self.comando(prof + 1);
        }
        self.escopos.pop();
        self.recuo -= 1;
    }

    fn comando(&mut self, prof: u32) {
        let fundo = prof > 2;
        let mut escolha = self.ate(if fundo { 14 } else { 26 });
        if (19..=21).contains(&escolha) && !self.chance(4) {
            // os erros de propósito ficam raros, para o programa ir longe
            escolha = 2;
        }
        match escolha {
            0 | 1 => {
                let n = self.nome("t");
                let e = self.expr(0);
                self.linha(&format!("var {n} = {e};"));
                self.escopos.last_mut().unwrap().push(n);
            }
            2 | 3 => {
                let e = self.expr(0);
                self.linha(&format!("s = s + {e};"));
            }
            4 => {
                let e = self.expr(0);
                if self.chance(2) {
                    self.linha(&format!("escreva({e});"));
                } else {
                    self.linha(&format!("escreva(\"valor ${{{e}}}\");"));
                }
            }
            5 => {
                let a = self.ate(5);
                let b = self.ate(15);
                self.linha(&format!("objs.adicionar(novo Filha({a} + s % 5, {b}));"));
            }
            6 => {
                let a = self.expr(1);
                self.linha(&format!("objs.adicionar(novo Base({a}));"));
            }
            7 => {
                let i = self.posicao("tamanho(objs)", 2);
                let j = self.posicao("tamanho(objs)", 2);
                self.linha(&format!("objs[{i}].prox = objs[{j}];"));
            }
            8 => {
                let i = self.posicao("tamanho(objs)", 2);
                let q = self.nome("q");
                self.linha(&format!("se var {q} = objs[{i}].prox {{ s = s + {q}.a; }}"));
            }
            9 => {
                let e = self.expr(1);
                if self.chance(2) {
                    self.linha(&format!("v.adicionar({e});"));
                } else {
                    let i = self.posicao("tamanho(v)", 2);
                    self.linha(&format!("v[{i}] = {e};"));
                }
            }
            10 => {
                self.escopos.push(vec!["x".into()]);
                let e = self.expr(1);
                self.escopos.pop();
                self.linha(&format!(
                    "v = v.mapear(funcao(x: inteiro): inteiro {{ retorna {e}; }});"
                ));
            }
            11 => {
                let k = self.ate(7);
                let e = self.expr(1);
                self.linha(&format!("d[\"k{k}\"] = {e};"));
            }
            12 => {
                let g = self.nome("g");
                let i = self.ate(3);
                let e = self.expr(1);
                self.linha(&format!("var {g} = fs[{i}];"));
                self.linha(&format!("s = s + {g}({e});"));
            }
            13 => {
                // uma função que captura uma variável do bloco
                let c = self.nome("c");
                let alvo = self.var_inteira().unwrap_or_else(|| "s".into());
                self.linha(&format!(
                    "var {c} = funcao(x: inteiro): inteiro {{ retorna x + {alvo}; }};"
                ));
                let e = self.expr(1);
                self.linha(&format!("s = s + {c}({e});"));
            }
            14 | 15 => {
                let i = self.nome("i");
                let a = self.ate(4);
                let b = a + self.ate(25);
                self.linha(&format!("para {i} de {a} ate {b} {{"));
                self.escopos.push(vec![i]);
                let n = 1 + self.ate(4);
                self.bloco(prof, n);
                self.escopos.pop();
                self.linha("}");
            }
            16 => {
                let w = self.nome("w");
                let k = 1 + self.ate(20);
                self.linha(&format!("var {w} = 0;"));
                self.linha(&format!("enquanto {w} < {k} {{"));
                self.recuo += 1;
                self.linha(&format!("{w} += 1;"));
                self.recuo -= 1;
                self.escopos.push(vec![w]);
                let n = 1 + self.ate(3);
                self.bloco(prof, n);
                self.escopos.pop();
                self.linha("}");
            }
            17 => {
                let a = self.expr(1);
                let b = self.expr(1);
                self.linha(&format!("se {a} > {b} {{"));
                let n = 1 + self.ate(3);
                self.bloco(prof, n);
                self.linha("} senao {");
                let n = 1 + self.ate(2);
                self.bloco(prof, n);
                self.linha("}");
            }
            18 => {
                // lixo com ciclos para o coletor
                let n = 50 + self.ate(400);
                self.linha(&format!("para j de 1 ate {n} {{"));
                self.linha("    var lx = novo Base(j);");
                self.linha("    lx.prox = novo Filha(j, 1);");
                self.linha("    lx.prox!.prox = lx;");
                self.linha("    se j % 97 == 0 { objs.adicionar(lx); }");
                self.linha("}");
            }
            19 => {
                // posição sem conferir: às vezes fora do vetor
                let e = self.expr(2);
                self.linha(&format!("escreva(v[({e}) % 6]);"));
            }
            20 => {
                // chave que às vezes não existe
                let e = self.expr(2);
                self.linha(&format!("escreva(d[\"k${{({e}) % 8}}\"]);"));
            }
            21 => {
                // desembrulhar um prox que às vezes é nulo
                let i = self.posicao("tamanho(objs)", 2);
                self.linha(&format!("s = s + objs[{i}].prox!.a;"));
            }
            22 => {
                // texto e conversão
                let e = self.expr(1);
                self.linha(&format!("s = s + inteiro(\"${{{e}}}\") % 10;"));
            }
            _ => {
                self.linha("para cada (k, x) em d { s = s + x % 1000; }");
                self.linha("para cada o em objs { s = s + o.valor(1) % 1000; }");
            }
        }
    }

    /// Comandos para a função numérica (a que o nativo compila inteira).
    fn comando_num(&mut self, prof: u32) {
        let fundo = prof > 2;
        let mut escolha = self.ate(if fundo { 6 } else { 9 });
        if escolha == 5 && !self.chance(4) {
            // escrever campo deixa a função de fora do nativo: só às vezes
            escolha = 2;
        }
        match escolha {
            0 | 1 => {
                let n = self.nome("t");
                let e = self.expr(0);
                self.linha(&format!("var {n} = {e};"));
                self.escopos.last_mut().unwrap().push(n);
            }
            2 | 3 => {
                let e = self.expr(0);
                self.linha(&format!("acc = acc + {e};"));
            }
            4 => {
                let i = self.posicao("tamanho(v)", 2);
                let e = self.expr(1);
                self.linha(&format!("v[{i}] = {e};"));
            }
            5 => {
                let i = self.posicao("tamanho(objs)", 2);
                let e = self.expr(1);
                self.linha(&format!("objs[{i}].a = {e} % 1000;"));
            }
            6 => {
                let i = self.nome("i");
                let a = self.ate(4);
                let b = a + self.ate(40);
                self.linha(&format!("para {i} de {a} ate {b} {{"));
                self.escopos.push(vec![i]);
                self.recuo += 1;
                self.escopos.push(Vec::new());
                for _ in 0..1 + self.ate(4) {
                    self.comando_num(prof + 1);
                }
                self.escopos.pop();
                self.recuo -= 1;
                self.escopos.pop();
                self.linha("}");
            }
            7 => {
                let w = self.nome("w");
                let k = 1 + self.ate(30);
                self.linha(&format!("var {w} = 0;"));
                self.linha(&format!("enquanto {w} < {k} {{"));
                self.escopos.push(vec![w.clone()]);
                self.recuo += 1;
                self.linha(&format!("{w} += 1;"));
                self.escopos.push(Vec::new());
                for _ in 0..1 + self.ate(3) {
                    self.comando_num(prof + 1);
                }
                self.escopos.pop();
                self.recuo -= 1;
                self.escopos.pop();
                self.linha("}");
            }
            _ => {
                let a = self.expr(1);
                let b = self.expr(1);
                self.linha(&format!("se {a} > {b} {{"));
                self.recuo += 1;
                self.escopos.push(Vec::new());
                for _ in 0..1 + self.ate(3) {
                    self.comando_num(prof + 1);
                }
                self.escopos.pop();
                self.recuo -= 1;
                self.linha("}");
            }
        }
    }

    fn programa(&mut self) -> String {
        self.alcance = 0;
        let ef = {
            self.escopos.push(vec!["x".into(), "y".into()]);
            let e = self.expr(2);
            self.escopos.pop();
            e
        };
        self.alcance = 1;
        let ea = {
            self.escopos.push(vec!["x".into(), "isto.a".into()]);
            let e = self.expr(1);
            self.escopos.pop();
            e
        };
        let eb = {
            self.escopos.push(vec!["x".into(), "isto.b".into()]);
            let e = self.expr(1);
            self.escopos.pop();
            e
        };
        self.alcance = 2;
        let lambdas: Vec<String> = (0..3)
            .map(|_| {
                self.escopos.push(vec!["x".into()]);
                let e = self.expr(2);
                self.escopos.pop();
                format!("funcao(x: inteiro): inteiro {{ retorna {e}; }}")
            })
            .collect();
        self.alcance = 3;
        let mut s = String::new();
        s.push_str(&format!(
            "var s = 0;
funcao rec(n: inteiro): inteiro {{
    se n <= 0 {{ retorna 1; }}
    retorna rec(n - 1) + n % 3;
}}
funcao f1(x: inteiro, y: inteiro): inteiro {{ retorna {ef}; }}
classe Base {{
    a: inteiro;
    prox: Base? = nulo;
    construtor(a: inteiro) {{ isto.a = a; }}
    valor(x: inteiro): inteiro {{ retorna {ea}; }}
}}
classe Filha herda Base {{
    b: inteiro;
    construtor(a: inteiro, b: inteiro) {{ super.construtor(a); isto.b = b; }}
    @sobrescreve
    valor(x: inteiro): inteiro {{ retorna ({eb}) % 100000 + super.valor(x) % 100000; }}
}}
var v: inteiro[] = [3, 1, 4];
var d: dicionario<texto, inteiro> = {{\"k0\": 0, \"k1\": 1, \"k2\": 2, \"k3\": 3, \"k4\": 4}};
var objs: Base[] = [novo Base(1), novo Filha(2, 3)];
var fs: ((inteiro) => inteiro)[] = [{}];
",
            lambdas.join(", ")
        ));
        self.fonte = s;
        // o corpo vai numa função chamada mais de uma vez (o nativo compila
        // a função e os laços dela)
        self.linha("funcao corpo(r: inteiro) {");
        self.escopos = vec![vec!["s".into(), "r".into()]];
        let n = 4 + self.ate(10);
        self.bloco(0, n);
        self.linha("}");
        // uma função só de contas, vetor e campos, chamada várias vezes
        self.linha("funcao numerica(r: inteiro): inteiro {");
        self.recuo += 1;
        self.linha("var acc = r;");
        self.escopos = vec![vec!["acc".into(), "r".into()]];
        self.numerico = true;
        for _ in 0..3 + self.ate(6) {
            self.comando_num(1);
        }
        self.numerico = false;
        self.linha("retorna acc;");
        self.recuo -= 1;
        self.linha("}");
        self.escopos = vec![vec!["s".into()]];
        let vezes = 1 + self.ate(3);
        self.linha(&format!(
            "para rodada de 1 ate {vezes} {{ corpo(rodada); s = s + numerica(rodada) % 100000; }}"
        ));
        self.linha("para rodada de 1 ate 30 { s = s + numerica(rodada) % 7; }");
        self.linha("escreva(s, tamanho(v), tamanho(d), tamanho(objs));");
        std::mem::take(&mut self.fonte)
    }
}

type Resultado = (String, Option<(String, String)>);

fn rodar(c: &gandr_cli::Compilado, nativo: bool, sempre: bool) -> Resultado {
    let cap = Captura::default();
    let saida = cap.saida.clone();
    let mut vm = nova_vm(Box::new(cap));
    if nativo {
        assert!(ligar_nativo(&mut vm), "o nativo não ligou");
        vm.limiar_acelerador = 1;
    }
    gandr_vm::monte::coletar_sempre(sempre);
    let r = executar(&mut vm, c);
    gandr_vm::monte::coletar_sempre(false);
    drop(vm);
    let s = saida.borrow().clone();
    (
        s,
        r.err().map(|e| (e.codigo.to_string(), e.mensagem.clone())),
    )
}

#[test]
fn interpretador_nativo_e_coleta_dao_o_mesmo() {
    let total: u64 = std::env::var("GANDR_DIFERENCIAL")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(150);
    let semente: u64 = std::env::var("GANDR_DIFERENCIAL_SEMENTE")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(20261222);
    let mut erros_por_codigo = std::collections::BTreeMap::<String, usize>::new();
    // programas da semente padrão que já acharam defeitos (rodam sempre)
    let regressoes: &[u64] = if semente == 20261222 { &[3830] } else { &[] };
    for k in (0..total).chain(regressoes.iter().copied().filter(|r| *r >= total)) {
        let prog = Gerador::novo(semente.wrapping_add(k)).programa();
        if let Ok(pasta) = std::env::var("GANDR_DIFERENCIAL_PASTA") {
            let _ = std::fs::create_dir_all(&pasta);
            let _ = std::fs::write(format!("{pasta}/p{k}.gandr"), &prog);
        }
        let c =
            compilar(&prog).unwrap_or_else(|d| panic!("programa {k} não compilou: {d:?}\n{prog}"));
        let base = rodar(&c, false, false);
        for (nativo, sempre) in [(true, false), (false, true), (true, true)] {
            let r = rodar(&c, nativo, sempre);
            assert_eq!(
                r, base,
                "programa {k} (semente {semente}): nativo {nativo}, coleta sempre {sempre} \
                 difere do interpretador\n{prog}"
            );
        }
        let codigo = base.1.map(|e| e.0).unwrap_or_else(|| "ok".into());
        *erros_por_codigo.entry(codigo).or_default() += 1;
    }
    eprintln!("{total} programas: {erros_por_codigo:?}");
}
