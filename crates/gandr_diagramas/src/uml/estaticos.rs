//! Geradores que leem só o código: classes, pacotes, componentes, estrutura
//! composta, implantação, perfil, atividade, visão geral da interação e o
//! rascunho de casos de uso.

use super::medida::{altura_cabeca, altura_caixa, largura_caixa, largura_texto, TAMANHO};
use super::{dispor_camadas, Diagrama, Ligacao, Linha, No, Origem, Tipo};
use crate::classes::{ClasseM, Modelo, TipoRelacao};
use crate::fluxo::{self, Forma};
use gandr_sintaxe::ast::*;
use std::collections::{BTreeSet, HashMap};

const MARGEM: f64 = 40.0;

/// Um arquivo do projeto, para os diagramas de pacotes, componentes e
/// implantação.
pub struct Modulo<'a> {
    /// Nome do módulo (`banco`, `util/listas`).
    pub nome: String,
    /// Nome do arquivo (`banco.gandr`).
    pub arquivo: String,
    pub programa: &'a Programa,
    /// O módulo principal do projeto.
    pub principal: bool,
}

fn no(id: impl Into<String>, forma: &str, nome: impl Into<String>) -> No {
    No {
        id: id.into(),
        forma: forma.into(),
        nome: nome.into(),
        ..No::default()
    }
}

fn dimensionar(n: &mut No) {
    n.l = largura_caixa(&n.nome, n.estereotipo.as_deref(), &n.secoes);
    n.a = altura_caixa(n.estereotipo.is_some(), &n.secoes);
}

fn id_seguro(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_alphanumeric() { c } else { '_' })
        .collect()
}

// ===== classes =====================================================================

fn membro(m: &crate::classes::MembroM) -> Linha {
    let texto = if m.visibilidade == ' ' {
        m.texto.clone()
    } else {
        format!("{} {}", m.visibilidade, m.texto)
    };
    Linha {
        texto,
        sublinhado: m.estatico,
        italico: m.abstrato,
    }
}

fn no_da_classe(i: usize, c: &ClasseM, com_membros: bool) -> No {
    let forma = match c.tipo {
        TipoClasse::Interface => "interface",
        TipoClasse::Enumeracao => "enumeracao",
        TipoClasse::Registro => "tipo_dado",
        _ => "classe",
    };
    let mut n = no(format!("c{i}"), forma, c.titulo.clone());
    n.estereotipo = c
        .estereotipo
        .filter(|e| *e != "abstrata")
        .map(str::to_string);
    n.italico = c.abstrata || c.tipo == TipoClasse::Interface;
    if com_membros && !c.externa {
        n.secoes = vec![
            c.campos.iter().map(membro).collect(),
            c.metodos.iter().map(membro).collect(),
        ];
        if c.tipo == TipoClasse::Enumeracao && c.metodos.is_empty() {
            n.secoes.pop();
        }
    }
    dimensionar(&mut n);
    n
}

fn ligacao_da_relacao(k: usize, r: &crate::classes::Relacao) -> Ligacao {
    let (de, para) = (format!("c{}", r.de), format!("c{}", r.para));
    let mut g = match r.tipo {
        TipoRelacao::Heranca => Ligacao::nova(format!("r{k}"), "heranca", &de, &para),
        TipoRelacao::Implementacao => Ligacao::nova(format!("r{k}"), "realizacao", &de, &para),
        TipoRelacao::Mescla => {
            Ligacao::nova(format!("r{k}"), "heranca", &de, &para).com_rotulo("«mescla»")
        }
        TipoRelacao::Composicao => Ligacao::nova(format!("r{k}"), "composicao", &de, &para),
        TipoRelacao::Agregacao => Ligacao::nova(format!("r{k}"), "agregacao", &de, &para),
        TipoRelacao::Associacao => {
            Ligacao::nova(format!("r{k}"), "associacao_dirigida", &de, &para)
        }
        TipoRelacao::Aninhamento => Ligacao::nova(format!("r{k}"), "aninhamento", &de, &para),
    };
    if !r.tipo.generalizacao() {
        let ponta = [r.rotulo.clone(), r.multiplicidade.map(str::to_string)]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" ");
        g.mult_para = (!ponta.is_empty()).then_some(ponta);
    }
    g
}

/// Diagrama de classes de todo o programa.
pub fn classes(programa: &Programa, titulo: &str) -> Diagrama {
    let m = Modelo::de(programa);
    let mut d = Diagrama::novo(Tipo::Classes, titulo, Origem::Codigo);
    d.nos = m
        .classes
        .iter()
        .enumerate()
        .map(|(i, c)| no_da_classe(i, c, true))
        .collect();
    d.ligacoes = m
        .relacoes
        .iter()
        .enumerate()
        .map(|(k, r)| ligacao_da_relacao(k, r))
        .collect();
    let mut acima: Vec<(usize, usize)> = m
        .relacoes
        .iter()
        .filter(|r| r.tipo.generalizacao())
        .map(|r| (r.para, r.de))
        .collect();
    acima.extend(
        m.relacoes
            .iter()
            .filter(|r| !r.tipo.generalizacao())
            .map(|r| (r.de, r.para)),
    );
    let arestas: Vec<(usize, usize)> = m.relacoes.iter().map(|r| (r.de, r.para)).collect();
    aplicar_camadas(&mut d, &acima, &arestas, 48.0, 64.0, false);
    if d.nos.is_empty() {
        d.avisos
            .push("o programa não declara classes, interfaces, registros nem enumerações".into());
    }
    d
}

/// Dispõe os nós do diagrama em camadas e põe os pontos de passagem nas
/// ligações (na mesma ordem de `arestas`, que deve casar com `d.ligacoes`).
fn aplicar_camadas(
    d: &mut Diagrama,
    acima: &[(usize, usize)],
    arestas: &[(usize, usize)],
    folga: f64,
    entre: f64,
    deitado: bool,
) {
    let tamanhos: Vec<(f64, f64)> = d.nos.iter().map(|n| (n.l, n.a)).collect();
    let c = dispor_camadas(&tamanhos, acima, arestas, folga, entre, deitado);
    for (n, (x, y)) in d.nos.iter_mut().zip(c.posicoes) {
        n.x = x;
        n.y = y;
    }
    if arestas.len() == d.ligacoes.len() {
        for (g, p) in d.ligacoes.iter_mut().zip(c.passagens) {
            g.pontos = p;
        }
    }
    d.ancorar(MARGEM);
}

// ===== pacotes e componentes ======================================================

fn classes_do_programa(p: &Programa) -> Vec<&Classe> {
    let mut v = Vec::new();
    for i in &p.instrucoes {
        let t = match &i.tipo {
            InstrK::Exportar(dentro) => &dentro.tipo,
            t => t,
        };
        if let InstrK::Classe(c) = t {
            v.push(&**c);
        }
    }
    v
}

fn importacoes(p: &Programa) -> Vec<String> {
    let mut v = Vec::new();
    for i in &p.instrucoes {
        let t = match &i.tipo {
            InstrK::Exportar(dentro) => &dentro.tipo,
            t => t,
        };
        if let InstrK::Importar(imp) = t {
            let nome = imp
                .modulo
                .trim_end_matches(".gandr")
                .trim_start_matches("./")
                .to_string();
            if !v.contains(&nome) {
                v.push(nome);
            }
        }
    }
    v
}

/// Acha o módulo importado pelo nome (com ou sem pasta).
fn achar_modulo(modulos: &[Modulo], nome: &str) -> Option<usize> {
    modulos.iter().position(|m| m.nome == nome).or_else(|| {
        modulos
            .iter()
            .position(|m| m.nome.rsplit('/').next() == nome.rsplit('/').next())
    })
}

/// Diagrama de pacotes: um pacote por arquivo, com as classes dentro, e as
/// importações como dependências «importa». Módulos da biblioteca padrão
/// entram como pacotes vazios.
pub fn pacotes(modulos: &[Modulo], titulo: &str) -> Diagrama {
    let mut d = Diagrama::novo(Tipo::Pacotes, titulo, Origem::Codigo);
    let mut externos: Vec<String> = Vec::new();
    let mut deps: Vec<(usize, usize)> = Vec::new();
    for (i, m) in modulos.iter().enumerate() {
        for imp in importacoes(m.programa) {
            match achar_modulo(modulos, &imp) {
                Some(j) => deps.push((i, j)),
                None => {
                    let j = match externos.iter().position(|e| *e == imp) {
                        Some(k) => k,
                        None => {
                            externos.push(imp.clone());
                            externos.len() - 1
                        }
                    };
                    deps.push((i, modulos.len() + j));
                }
            }
        }
    }
    // tamanho de cada pacote pelas classes dentro (grade de até 3 colunas)
    let mut filhos: Vec<Vec<No>> = Vec::new();
    for (i, m) in modulos.iter().enumerate() {
        let mut v = Vec::new();
        for c in classes_do_programa(m.programa) {
            let forma = match c.tipo {
                TipoClasse::Interface => "interface",
                TipoClasse::Enumeracao => "enumeracao",
                TipoClasse::Registro => "tipo_dado",
                _ => "classe",
            };
            let mut n = no(
                format!("p{i}_{}", id_seguro(&c.nome.nome)),
                forma,
                c.nome.nome.clone(),
            );
            n.italico = c.abstrata || c.tipo == TipoClasse::Interface;
            n.estereotipo = match c.tipo {
                TipoClasse::Interface => Some("interface".into()),
                TipoClasse::Enumeracao => Some("enumeração".into()),
                TipoClasse::Registro => Some("registro".into()),
                _ => None,
            };
            n.pai = Some(format!("p{i}"));
            dimensionar(&mut n);
            v.push(n);
        }
        filhos.push(v);
    }
    let total = modulos.len() + externos.len();
    let mut tamanhos = Vec::with_capacity(total);
    let mut grades: Vec<Vec<(f64, f64)>> = Vec::new();
    for v in &filhos {
        let (w, h, pos) = grade(v, 3, 16.0);
        tamanhos.push(((w + 32.0).max(140.0), h + 56.0));
        grades.push(pos);
    }
    for e in &externos {
        tamanhos.push(((largura_texto(e, TAMANHO) + 48.0).max(120.0), 64.0));
    }
    let c = dispor_camadas(&tamanhos, &deps, &deps, 56.0, 72.0, false);
    for i in 0..total {
        let (x, y) = c.posicoes[i];
        let (l, a) = tamanhos[i];
        let (nome, id) = if i < modulos.len() {
            (modulos[i].nome.clone(), format!("p{i}"))
        } else {
            (externos[i - modulos.len()].clone(), format!("p{i}"))
        };
        let mut n = no(id, "pacote", nome);
        n.x = x;
        n.y = y;
        n.l = l;
        n.a = a;
        if i >= modulos.len() {
            n.estereotipo = Some("biblioteca".into());
        }
        d.nos.push(n);
        if i < modulos.len() {
            for (f, (fx, fy)) in filhos[i].iter().zip(&grades[i]) {
                let mut f = f.clone();
                f.x = x + 16.0 + fx;
                f.y = y + 40.0 + fy;
                d.nos.push(f);
            }
        }
    }
    for (k, (a, b)) in deps.iter().enumerate() {
        let mut g = Ligacao::nova(
            format!("d{k}"),
            "dependencia",
            &format!("p{a}"),
            &format!("p{b}"),
        )
        .com_rotulo("«importa»");
        g.pontos = c.passagens[k].clone();
        d.ligacoes.push(g);
    }
    d.ancorar(MARGEM);
    d
}

/// Posições de nós numa grade de `colunas`: (largura total, altura total, posições).
fn grade(nos: &[No], colunas: usize, vao: f64) -> (f64, f64, Vec<(f64, f64)>) {
    let mut pos = Vec::with_capacity(nos.len());
    let mut larg_col = vec![0.0f64; colunas.max(1)];
    let linhas = nos.len().div_ceil(colunas.max(1));
    let mut alt_lin = vec![0.0f64; linhas];
    for (i, n) in nos.iter().enumerate() {
        larg_col[i % colunas] = larg_col[i % colunas].max(n.l);
        alt_lin[i / colunas] = alt_lin[i / colunas].max(n.a);
    }
    for i in 0..nos.len() {
        let x: f64 = larg_col[..i % colunas].iter().map(|w| w + vao).sum();
        let y: f64 = alt_lin[..i / colunas].iter().map(|h| h + vao).sum();
        pos.push((x, y));
    }
    let w = larg_col
        .iter()
        .filter(|w| **w > 0.0)
        .map(|w| w + vao)
        .sum::<f64>()
        - vao;
    let h = alt_lin.iter().map(|h| h + vao).sum::<f64>() - vao;
    (w.max(0.0), h.max(0.0), pos)
}

/// Diagrama de componentes: um componente por arquivo, com as classes como
/// realizações, as interfaces que ele declara como interfaces fornecidas
/// (bola) e cada importação como interface requerida (soquete) ligada ao
/// componente que a fornece.
pub fn componentes(modulos: &[Modulo], titulo: &str) -> Diagrama {
    let mut d = Diagrama::novo(Tipo::Componentes, titulo, Origem::Codigo);
    let mut externos: Vec<String> = Vec::new();
    let mut deps: Vec<(usize, usize)> = Vec::new();
    for (i, m) in modulos.iter().enumerate() {
        for imp in importacoes(m.programa) {
            let j = match achar_modulo(modulos, &imp) {
                Some(j) => j,
                None => {
                    let k = externos.iter().position(|e| *e == imp).unwrap_or_else(|| {
                        externos.push(imp.clone());
                        externos.len() - 1
                    });
                    modulos.len() + k
                }
            };
            deps.push((i, j));
        }
    }
    let total = modulos.len() + externos.len();
    let mut comps: Vec<No> = Vec::with_capacity(total);
    let mut fornecidas: Vec<Vec<String>> = Vec::with_capacity(total);
    for i in 0..total {
        let (nome, secoes, interfaces) = if i < modulos.len() {
            let cs = classes_do_programa(modulos[i].programa);
            let interfaces: Vec<String> = cs
                .iter()
                .filter(|c| c.tipo == TipoClasse::Interface)
                .map(|c| c.nome.nome.clone())
                .collect();
            let realiza: Vec<Linha> = cs
                .iter()
                .filter(|c| c.tipo != TipoClasse::Interface)
                .map(|c| Linha::de(c.nome.nome.clone()))
                .collect();
            let secoes = if realiza.is_empty() {
                Vec::new()
            } else {
                let mut s = vec![Linha::de("«realizações»")];
                s.extend(realiza);
                vec![s]
            };
            (modulos[i].nome.clone(), secoes, interfaces)
        } else {
            (externos[i - modulos.len()].clone(), Vec::new(), Vec::new())
        };
        let mut n = no(format!("k{i}"), "componente", nome);
        n.estereotipo = Some(if i < modulos.len() {
            "componente".into()
        } else {
            "biblioteca".into()
        });
        n.secoes = secoes;
        dimensionar(&mut n);
        n.l += 24.0;
        comps.push(n);
        fornecidas.push(interfaces);
    }
    // cada componente reserva espaço à direita para as bolas
    let tamanhos: Vec<(f64, f64)> = comps
        .iter()
        .zip(&fornecidas)
        .map(|(n, f)| (n.l, n.a.max(f.len() as f64 * 44.0)))
        .collect();
    let c = dispor_camadas(&tamanhos, &deps, &deps, 120.0, 110.0, false);
    for (i, mut n) in comps.into_iter().enumerate() {
        n.x = c.posicoes[i].0;
        n.y = c.posicoes[i].1;
        let (x, y, l) = (n.x, n.y, n.l);
        d.nos.push(n);
        for (k, f) in fornecidas[i].iter().enumerate() {
            let mut b = no(format!("k{i}_f{k}"), "bola", f.clone());
            b.l = 18.0;
            b.a = 18.0;
            b.x = x + l + 44.0;
            b.y = y + 12.0 + k as f64 * 44.0;
            d.ligacoes.push(Ligacao::nova(
                format!("k{i}_fl{k}"),
                "conector",
                &format!("k{i}"),
                &b.id,
            ));
            d.nos.push(b);
        }
    }
    for (k, (a, b)) in deps.iter().enumerate() {
        // soquete pendurado embaixo do componente que requer
        let nome = d
            .no(&format!("k{b}"))
            .map(|n| n.nome.clone())
            .unwrap_or_default();
        let (sx, sy, sl, sa) = {
            let n = d.no(&format!("k{a}")).unwrap();
            (n.x, n.y, n.l, n.a)
        };
        let ja = d
            .nos
            .iter()
            .filter(|n| n.forma == "soquete" && n.id.starts_with(&format!("k{a}_r")))
            .count();
        let mut s = no(format!("k{a}_r{k}"), "soquete", nome);
        s.l = 20.0;
        s.a = 20.0;
        s.x = sx + sl / 2.0 - 10.0 + ja as f64 * 70.0 - 35.0 * (ja > 0) as i32 as f64;
        s.y = sy + sa + 30.0;
        d.ligacoes.push(Ligacao::nova(
            format!("k{a}_rl{k}"),
            "conector",
            &format!("k{a}"),
            &s.id,
        ));
        let mut g = Ligacao::nova(format!("u{k}"), "dependencia", &s.id, &format!("k{b}"))
            .com_rotulo("«usa»");
        g.pontos = c.passagens[k].clone();
        d.ligacoes.push(g);
        d.nos.push(s);
    }
    d.ancorar(MARGEM);
    d
}

// ===== estrutura composta =========================================================

/// Diagrama de estrutura composta de uma classe: as partes são os campos cujo
/// tipo é outra classe do programa (linha cheia para composição, tracejada
/// para referência) e os conectores ligam partes cujos tipos se relacionam.
/// Sem `classe`, escolhe a classe com mais partes.
pub fn estrutura_composta(programa: &Programa, classe: Option<&str>, titulo: &str) -> Diagrama {
    let m = Modelo::de(programa);
    let mut d = Diagrama::novo(Tipo::EstruturaComposta, titulo, Origem::Codigo);
    let partes_de = |i: usize| -> Vec<&crate::classes::Relacao> {
        m.relacoes
            .iter()
            .filter(|r| r.de == i && !r.tipo.generalizacao() && r.tipo != TipoRelacao::Aninhamento)
            .collect()
    };
    let escolhida = match classe {
        Some(nome) => m.classes.iter().position(|c| c.chave == nome),
        None => (0..m.classes.len())
            .filter(|&i| !m.classes[i].externa)
            .max_by_key(|&i| (partes_de(i).len(), usize::MAX - i)),
    };
    let Some(ci) = escolhida else {
        d.avisos.push(match classe {
            Some(n) => format!("a classe `{n}` não existe no programa"),
            None => "o programa não declara classes".into(),
        });
        return d;
    };
    let alvo = &m.classes[ci];
    let partes = partes_de(ci);
    let mut filhos = Vec::new();
    for (k, r) in partes.iter().enumerate() {
        let tipo = &m.classes[r.para].titulo;
        let papel = r.rotulo.clone().unwrap_or_else(|| tipo.to_lowercase());
        let mult = r
            .multiplicidade
            .map(|m| format!(" [{m}]"))
            .unwrap_or_default();
        let forma = if r.tipo == TipoRelacao::Composicao {
            "parte"
        } else {
            "parte_ref"
        };
        let mut n = no(format!("p{k}"), forma, format!("{papel}: {tipo}{mult}"));
        n.pai = Some("todo".into());
        n.l = (largura_texto(&n.nome, TAMANHO) + 32.0).max(120.0);
        n.a = 44.0;
        filhos.push((n, r.para));
    }
    if filhos.is_empty() {
        d.avisos.push(format!(
            "a classe `{}` não tem campos cujo tipo seja outra classe do programa",
            alvo.titulo
        ));
    }
    // partes em duas colunas
    let colunas = if filhos.len() > 3 { 2 } else { 1 };
    let nos: Vec<No> = filhos.iter().map(|(n, _)| n.clone()).collect();
    let (w, h, pos) = grade(&nos, colunas, 36.0);
    let cab = altura_cabeca(false);
    let mut todo = no("todo", "classe", alvo.titulo.clone());
    todo.italico = alvo.abstrata;
    todo.x = 0.0;
    todo.y = 0.0;
    todo.l = (w + 80.0)
        .max(largura_texto(&alvo.titulo, TAMANHO) + 60.0)
        .max(220.0);
    todo.a = cab + h + 56.0;
    d.nos.push(todo);
    for ((n, _), (x, y)) in filhos.iter().zip(pos) {
        let mut n = n.clone();
        n.x = 40.0 + x;
        n.y = cab + 28.0 + y;
        d.nos.push(n);
    }
    // conectores entre partes cujos tipos se relacionam
    let mut k = 0;
    for (a, (na, ta)) in filhos.iter().enumerate() {
        for (nb, tb) in filhos.iter().skip(a + 1) {
            if let Some(r) = m
                .relacoes
                .iter()
                .find(|r| (r.de == *ta && r.para == *tb) || (r.de == *tb && r.para == *ta))
            {
                let rot = r.rotulo.clone().unwrap_or_default();
                d.ligacoes.push(
                    Ligacao::nova(format!("x{k}"), "conector", &na.id, &nb.id).com_rotulo(rot),
                );
                k += 1;
            }
        }
    }
    d.ancorar(MARGEM);
    d
}

// ===== implantação ================================================================

/// Diagrama de implantação: o computador do aluno com a máquina virtual do
/// Gandr e um artefato por arquivo do projeto, com as importações entre eles.
pub fn implantacao(modulos: &[Modulo], titulo: &str) -> Diagrama {
    let mut d = Diagrama::novo(Tipo::Implantacao, titulo, Origem::Codigo);
    let mut artefatos = Vec::new();
    for (i, m) in modulos.iter().enumerate() {
        let mut n = no(format!("a{i}"), "artefato", m.arquivo.clone());
        n.estereotipo = Some("artefato".into());
        n.pai = Some("vm".into());
        n.l = (largura_texto(&n.nome, TAMANHO) + 56.0).max(150.0);
        n.a = 56.0;
        artefatos.push(n);
    }
    let deps: Vec<(usize, usize)> = modulos
        .iter()
        .enumerate()
        .flat_map(|(i, m)| {
            importacoes(m.programa)
                .into_iter()
                .filter_map(move |imp| achar_modulo(modulos, &imp).map(|j| (i, j)))
        })
        .collect();
    let tamanhos: Vec<(f64, f64)> = artefatos.iter().map(|n| (n.l, n.a)).collect();
    let c = dispor_camadas(&tamanhos, &deps, &deps, 32.0, 48.0, false);
    let (mut w, mut h) = (0.0f64, 0.0f64);
    for (n, (x, y)) in artefatos.iter_mut().zip(&c.posicoes) {
        n.x = 64.0 + x;
        n.y = 128.0 + y;
        w = w.max(n.x + n.l);
        h = h.max(n.y + n.a);
    }
    let mut pc = no("pc", "no_implantacao", "Computador do aluno");
    pc.estereotipo = Some("dispositivo".into());
    pc.l = w + 64.0;
    pc.a = h + 48.0;
    let mut vm = no("vm", "no_implantacao", "Máquina virtual Gandr");
    vm.estereotipo = Some("ambiente de execução".into());
    vm.pai = Some("pc".into());
    vm.x = 32.0;
    vm.y = 64.0;
    vm.l = w + 0.0;
    vm.a = h - 40.0;
    let mut exe = no("exe", "artefato", "gandr");
    exe.estereotipo = Some("executável".into());
    exe.pai = Some("pc".into());
    exe.l = 130.0;
    exe.a = 56.0;
    exe.x = pc.l + 60.0;
    exe.y = 64.0;
    d.nos.push(pc);
    d.nos.push(vm);
    d.nos.extend(artefatos);
    let mut exe_fora = exe;
    exe_fora.pai = None;
    d.nos.push(exe_fora);
    d.ligacoes
        .push(Ligacao::nova("m0", "dependencia", "exe", "vm").com_rotulo("«manifesta»"));
    for (k, (a, b)) in deps.iter().enumerate() {
        let mut g = Ligacao::nova(
            format!("d{k}"),
            "dependencia",
            &format!("a{a}"),
            &format!("a{b}"),
        )
        .com_rotulo("«importa»");
        g.pontos = c
            .passagens
            .get(k)
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .map(|(x, y)| (x + 64.0, y + 128.0))
            .collect();
        d.ligacoes.push(g);
    }
    d.ancorar(MARGEM);
    d
}

// ===== perfil =====================================================================

/// Diagrama de perfil: os decoradores usados no programa como estereótipos do
/// perfil Gandr, cada um estendendo a metaclasse em que pode aparecer.
pub fn perfil(programa: &Programa, titulo: &str) -> Diagrama {
    let mut d = Diagrama::novo(Tipo::Perfil, titulo, Origem::Codigo);
    // decorador -> (metaclasses, nomes dos argumentos)
    let mut usados: Vec<(String, BTreeSet<&'static str>, Vec<String>)> = Vec::new();
    let mut anotar = |dec: &Decorador, meta: &'static str| {
        let args: Vec<String> = dec
            .args
            .iter()
            .filter_map(|a| a.nome.as_ref().map(|n| n.0.clone()))
            .collect();
        match usados.iter_mut().find(|u| u.0 == dec.nome) {
            Some(u) => {
                u.1.insert(meta);
                for a in args {
                    if !u.2.contains(&a) {
                        u.2.push(a);
                    }
                }
            }
            None => usados.push((dec.nome.clone(), BTreeSet::from([meta]), args)),
        }
    };
    for i in &programa.instrucoes {
        let t = match &i.tipo {
            InstrK::Exportar(dentro) => &dentro.tipo,
            t => t,
        };
        match t {
            InstrK::Classe(c) => {
                for dec in &c.decoradores {
                    anotar(dec, "Classe");
                }
                for m in &c.membros {
                    let meta = match m.k {
                        MembroK::Campo { .. } => "Propriedade",
                        MembroK::Metodo { .. } => "Operação",
                    };
                    for dec in &m.decoradores {
                        anotar(dec, meta);
                    }
                    if let MembroK::Metodo { funcao, .. } = &m.k {
                        for dec in &funcao.decoradores {
                            anotar(dec, "Operação");
                        }
                    }
                }
            }
            InstrK::Funcao(f) => {
                for dec in &f.decoradores {
                    anotar(dec, "Operação");
                }
            }
            _ => {}
        }
    }
    if usados.is_empty() {
        d.avisos
            .push("o programa não usa decoradores; o perfil mostra os que o Gandr conhece".into());
        for (nome, meta, args) in [
            ("visualizar", "Classe", vec!["como"]),
            ("teste", "Operação", vec![]),
            ("memorizar", "Operação", vec![]),
            ("complexidade", "Operação", vec!["esperada"]),
            ("sobrescreve", "Operação", vec![]),
            ("obsoleto", "Operação", vec!["motivo"]),
        ] {
            usados.push((
                nome.into(),
                BTreeSet::from([meta]),
                args.into_iter().map(String::from).collect(),
            ));
        }
    }
    let metas: BTreeSet<&'static str> = usados.iter().flat_map(|u| u.1.iter().copied()).collect();
    let metas: Vec<&'static str> = metas.into_iter().collect();
    // estereótipos em cima, metaclasses embaixo
    let mut x = 32.0;
    let mut maior = 0.0f64;
    for (k, (nome, _, args)) in usados.iter().enumerate() {
        let mut n = no(format!("e{k}"), "estereotipo", nome.clone());
        n.estereotipo = Some("estereótipo".into());
        n.pai = Some("perfil".into());
        n.secoes = vec![args
            .iter()
            .map(|a| Linha::de(format!("{a}: texto")))
            .collect()];
        dimensionar(&mut n);
        n.x = x;
        n.y = 64.0;
        x += n.l + 28.0;
        maior = maior.max(n.a);
        d.nos.push(n);
    }
    let largura_estereotipos = x;
    let total_meta: f64 = metas
        .iter()
        .map(|m| largura_caixa(m, Some("metaclasse"), &[]) + 40.0)
        .sum();
    let mut mx = 32.0 + ((largura_estereotipos - 32.0 - total_meta) / 2.0).max(0.0);
    for (k, m) in metas.iter().enumerate() {
        let mut n = no(format!("m{k}"), "metaclasse", *m);
        n.estereotipo = Some("metaclasse".into());
        n.pai = Some("perfil".into());
        dimensionar(&mut n);
        n.x = mx;
        n.y = 64.0 + maior + 96.0;
        mx += n.l + 40.0;
        d.nos.push(n);
    }
    let mut g = 0;
    for (k, (_, ms, _)) in usados.iter().enumerate() {
        for m in ms {
            let j = metas.iter().position(|x| x == m).unwrap();
            d.ligacoes.push(Ligacao::nova(
                format!("x{g}"),
                "extensao_perfil",
                &format!("e{k}"),
                &format!("m{j}"),
            ));
            g += 1;
        }
    }
    let largura = largura_estereotipos.max(mx) + 4.0;
    let altura = 64.0 + maior + 96.0 + 48.0 + 32.0;
    let mut p = no("perfil", "pacote", "Gandr");
    p.estereotipo = Some("perfil".into());
    p.l = largura;
    p.a = altura;
    d.nos.insert(0, p);
    let mut prog = no("programa", "pacote", titulo.to_string());
    prog.x = largura + 80.0;
    prog.y = 24.0;
    prog.l = (largura_texto(titulo, TAMANHO) + 48.0).max(140.0);
    prog.a = 64.0;
    d.nos.push(prog);
    d.ligacoes
        .push(Ligacao::nova("ap", "dependencia", "programa", "perfil").com_rotulo("«aplica»"));
    d.ancorar(MARGEM);
    d
}

// ===== atividade e visão geral =====================================================

fn sem_interrogacao(s: &str) -> String {
    s.trim().trim_end_matches('?').trim().to_string()
}

/// Diagrama de atividade do programa principal (`funcao` vazia) ou de uma
/// função, a partir do mesmo grafo do fluxograma.
pub fn atividade(
    programa: &Programa,
    funcao: Option<&str>,
    titulo: &str,
) -> Result<Diagrama, String> {
    let g = fluxo::construir(programa, funcao)?;
    let mut d = Diagrama::novo(Tipo::Atividade, titulo, Origem::Codigo);
    let mut condicoes: HashMap<usize, String> = HashMap::new();
    let total_fins = g.nos.iter().filter(|n| n.forma == Forma::Terminal).count();
    let mut terminais = 0;
    for (i, n) in g.nos.iter().enumerate() {
        let texto = n.linhas.join("\n");
        let mut v = match n.forma {
            Forma::Terminal => {
                terminais += 1;
                let inicio = terminais == 1 && total_fins > 1 || i == 0;
                let mut v = no(
                    format!("n{i}"),
                    if inicio { "inicial" } else { "final" },
                    "",
                );
                v.l = 26.0;
                v.a = 26.0;
                v
            }
            Forma::Decisao => {
                condicoes.insert(i, sem_interrogacao(&texto));
                let mut v = no(format!("n{i}"), "decisao", "");
                v.l = 34.0;
                v.a = 34.0;
                v
            }
            Forma::EntradaSaida => {
                let leitura = texto.trim_start().starts_with("leia");
                let mut v = no(
                    format!("n{i}"),
                    if leitura { "recepcao" } else { "envio" },
                    texto.clone(),
                );
                tamanho_acao(&mut v);
                v.l += 24.0;
                v
            }
            Forma::Chamada => {
                let mut v = no(format!("n{i}"), "acao_chamada", texto.clone());
                tamanho_acao(&mut v);
                v.l += 18.0;
                v
            }
            Forma::Falha => {
                let mut v = no(format!("n{i}"), "envio", texto.clone());
                tamanho_acao(&mut v);
                v.l += 24.0;
                v
            }
            Forma::Processo => {
                let mut v = no(format!("n{i}"), "acao", texto.clone());
                tamanho_acao(&mut v);
                v
            }
        };
        v.id = format!("n{i}");
        d.nos.push(v);
    }
    for (k, a) in g.arestas.iter().enumerate() {
        let rot = match (a.rotulo.as_deref(), condicoes.get(&a.de)) {
            (Some("sim"), Some(c)) => format!("[{c}]"),
            (Some("não"), Some(_)) => "[senão]".into(),
            (Some(r), _) if !r.is_empty() => format!("[{r}]"),
            _ => String::new(),
        };
        d.ligacoes.push(
            Ligacao::nova(
                format!("f{k}"),
                "fluxo",
                &format!("n{}", a.de),
                &format!("n{}", a.para),
            )
            .com_rotulo(rot),
        );
    }
    dispor_fluxo(&mut d, &g);
    Ok(d)
}

fn tamanho_acao(v: &mut No) {
    let linhas: Vec<&str> = v.nome.lines().collect();
    let w = linhas
        .iter()
        .map(|l| largura_texto(l, TAMANHO))
        .fold(0.0, f64::max);
    v.l = (w + 32.0).max(110.0).ceil();
    v.a = (linhas.len().max(1) as f64 * 18.0 + 20.0).max(40.0);
}

/// Camadas pelo fluxo; arestas que voltam (laços) contornam pela direita.
fn dispor_fluxo(d: &mut Diagrama, g: &fluxo::Grafo) {
    let arestas: Vec<(usize, usize)> = g.arestas.iter().map(|a| (a.de, a.para)).collect();
    // arestas que voltam: as que fecham ciclo numa busca em profundidade a partir do 0
    let n = g.nos.len();
    let mut volta = vec![false; arestas.len()];
    let mut estado = vec![0u8; n];
    let mut pilha: Vec<(usize, usize)> = vec![(0, 0)];
    if n > 0 {
        estado[0] = 1;
    }
    while let Some(&mut (u, ref mut k)) = pilha.last_mut() {
        let saidas: Vec<usize> = (0..arestas.len()).filter(|&e| arestas[e].0 == u).collect();
        if *k < saidas.len() {
            let e = saidas[*k];
            *k += 1;
            let v = arestas[e].1;
            if estado[v] == 1 {
                volta[e] = true;
            } else if estado[v] == 0 {
                estado[v] = 1;
                pilha.push((v, 0));
            }
        } else {
            estado[u] = 2;
            pilha.pop();
        }
    }
    let acima: Vec<(usize, usize)> = arestas
        .iter()
        .zip(&volta)
        .filter(|(_, v)| !**v)
        .map(|(a, _)| *a)
        .collect();
    let so_frente: Vec<(usize, usize)> = acima.clone();
    let tamanhos: Vec<(f64, f64)> = d.nos.iter().map(|n| (n.l, n.a)).collect();
    let c = dispor_camadas(&tamanhos, &acima, &so_frente, 40.0, 44.0, false);
    for (no, (x, y)) in d.nos.iter_mut().zip(&c.posicoes) {
        no.x = *x;
        no.y = *y;
    }
    let mut frente = 0;
    for (k, l) in d.ligacoes.iter_mut().enumerate() {
        if volta[k] {
            continue;
        }
        l.pontos = c.passagens.get(frente).cloned().unwrap_or_default();
        frente += 1;
    }
    // contorno das voltas
    let direita = d.nos.iter().map(|n| n.x + n.l).fold(0.0, f64::max);
    let mut desvio = 0.0;
    for k in 0..d.ligacoes.len() {
        if !volta[k] {
            continue;
        }
        let (a, b) = (arestas[k].0, arestas[k].1);
        let (na, nb) = (&d.nos[a], &d.nos[b]);
        let x = direita + 28.0 + desvio;
        desvio += 14.0;
        // sai por baixo, no vão abaixo da camada da origem, para não cortar os
        // nós que estão ao lado dela
        let fundo = d
            .nos
            .iter()
            .filter(|o| o.y < na.y + na.a && na.y < o.y + o.a)
            .map(|o| o.y + o.a)
            .fold(na.y + na.a, f64::max);
        let ys = fundo + 14.0 + desvio / 2.0;
        let cx = na.x + na.l / 2.0;
        let yb = nb.y + nb.a / 2.0;
        d.ligacoes[k].pontos = vec![(cx, ys), (x, ys), (x, yb)];
    }
    d.ancorar(MARGEM);
}

/// Diagrama de visão geral da interação do programa principal: cada passo que
/// chama métodos vira uma referência (`ref`) à interação daquele método e os
/// outros passos viram interações em linha; decisões e laços ficam como no
/// diagrama de atividade.
pub fn visao_geral(programa: &Programa, titulo: &str) -> Result<Diagrama, String> {
    let mut d = atividade(programa, None, titulo)?;
    d.tipo = Tipo::VisaoGeral;
    let g = fluxo::construir(programa, None)?;
    for (i, n) in g.nos.iter().enumerate() {
        let no = &mut d.nos[i];
        match n.forma {
            Forma::Chamada => {
                let nome = n
                    .linhas
                    .iter()
                    .map(|l| chamada_principal(l))
                    .collect::<Vec<_>>()
                    .join("\n");
                no.forma = "ref".into();
                no.nome = nome;
                tamanho_acao(no);
                no.l += 40.0;
                no.a += 18.0;
            }
            Forma::Processo | Forma::EntradaSaida | Forma::Falha => {
                no.forma = "moldura".into();
                no.estereotipo = None;
                tamanho_acao(no);
                no.l += 30.0;
                no.a += 24.0;
            }
            _ => {}
        }
    }
    dispor_fluxo(&mut d, &g);
    Ok(d)
}

/// `ana.transferir(bia, Dinheiro(50))` vira `transferir`.
fn chamada_principal(linha: &str) -> String {
    let sem_args = linha.split('(').next().unwrap_or(linha);
    let nome = sem_args
        .rsplit(['.', ' ', '='])
        .next()
        .unwrap_or(sem_args)
        .trim();
    if nome.is_empty() {
        linha.to_string()
    } else {
        nome.to_string()
    }
}

// ===== casos de uso ===============================================================

const NAO_CASO: &[&str] = &[
    "paraTexto",
    "construtor",
    "comparar",
    "igual",
    "hash",
    "iterador",
    "temPróximo",
    "próximo",
];

fn maiuscula(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(p) => p.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

/// `fecharMês` vira `Fechar mês`.
fn frase(nome: &str) -> String {
    let mut s = String::new();
    for (i, c) in nome.chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            s.push(' ');
            s.extend(c.to_lowercase());
        } else if c == '_' {
            s.push(' ');
        } else {
            s.push(c);
        }
    }
    maiuscula(&s)
}

/// Rascunho de casos de uso: um ator, a fronteira do sistema e um caso de
/// uso por método público das classes concretas. Quando um método chama
/// outro que também virou caso de uso, a ligação é «inclui».
/// `base` é a posição do arquivo no projeto (os trechos da árvore são globais).
pub fn casos_de_uso(programa: &Programa, fonte: &str, base: u32, titulo: &str) -> Diagrama {
    let mut d = Diagrama::novo(Tipo::CasosDeUso, titulo, Origem::Rascunho);
    d.avisos.push(
        "casos de uso vêm dos requisitos, não do código: este é um rascunho tirado dos métodos públicos; ajuste os atores e os nomes"
            .into(),
    );
    let mut casos: Vec<(String, String)> = Vec::new(); // (nome do método, corpo)
    for c in classes_do_programa(programa) {
        if c.tipo != TipoClasse::Classe || c.abstrata && c.membros.is_empty() {
            continue;
        }
        for m in &c.membros {
            if let MembroK::Metodo {
                tipo,
                funcao,
                sem_corpo,
                ..
            } = &m.k
            {
                let nome = m.nome().to_string();
                if *tipo != TipoMetodo::Normal
                    || m.visibilidade != Visibilidade::Publico
                    || NAO_CASO.contains(&nome.as_str())
                    || nome.starts_with("obter")
                    || casos.iter().any(|(n, _)| *n == nome)
                {
                    continue;
                }
                let corpo = if *sem_corpo {
                    String::new()
                } else {
                    let s = funcao.span;
                    fonte
                        .get(
                            s.inicio.saturating_sub(base) as usize
                                ..s.fim.saturating_sub(base) as usize,
                        )
                        .unwrap_or("")
                        .to_string()
                };
                casos.push((nome, corpo));
            }
        }
    }
    casos.truncate(12);
    if casos.is_empty() {
        d.avisos.push(
            "nenhum método público para virar caso de uso; desenhe os casos no editor".into(),
        );
    }
    let mut ator = no("ator", "ator", "Usuário");
    ator.l = 44.0;
    ator.a = 78.0;
    ator.x = 0.0;
    d.nos.push(ator);
    // inclusões: o corpo de A cita B(
    let mut inclui: Vec<(usize, usize)> = Vec::new();
    for (a, (_, corpo)) in casos.iter().enumerate() {
        let sem_cabeca = corpo.split_once('{').map_or("", |x| x.1);
        for (b, (nome_b, _)) in casos.iter().enumerate() {
            if a != b && sem_cabeca.contains(&format!(".{nome_b}(")) {
                inclui.push((a, b));
            }
        }
    }
    let incluidos: BTreeSet<usize> = inclui.iter().map(|x| x.1).collect();
    let principais: Vec<usize> = (0..casos.len())
        .filter(|i| !incluidos.contains(i))
        .collect();
    let secundarios: Vec<usize> = (0..casos.len()).filter(|i| incluidos.contains(i)).collect();
    let mut y = 56.0;
    let col1 = 180.0;
    let mut posicoes = vec![(0.0, 0.0); casos.len()];
    for &i in &principais {
        posicoes[i] = (col1, y);
        y += 76.0;
    }
    let mut y2 = 56.0;
    for &i in &secundarios {
        posicoes[i] = (col1 + 280.0, y2);
        y2 += 76.0;
    }
    let mut maior_x: f64 = col1 + 200.0;
    for (i, (nome, _)) in casos.iter().enumerate() {
        let mut n = no(format!("u{i}"), "caso_uso", frase(nome));
        n.pai = Some("sistema".into());
        n.l = (largura_texto(&n.nome, TAMANHO) + 56.0).max(150.0);
        n.a = 50.0;
        n.x = posicoes[i].0;
        n.y = posicoes[i].1;
        maior_x = maior_x.max(n.x + n.l);
        d.nos.push(n);
    }
    let altura = y.max(y2).max(180.0) + 16.0;
    let mut s = no("sistema", "sistema", titulo.to_string());
    s.x = col1 - 40.0;
    s.y = 0.0;
    s.l = maior_x - s.x + 40.0;
    s.a = altura;
    d.nos.insert(0, s);
    if let Some(a) = d.nos.iter_mut().find(|n| n.id == "ator") {
        a.y = (altura - a.a) / 2.0;
    }
    for (k, &i) in principais.iter().enumerate() {
        d.ligacoes.push(Ligacao::nova(
            format!("a{k}"),
            "associacao",
            "ator",
            &format!("u{i}"),
        ));
    }
    for (k, (a, b)) in inclui.iter().enumerate() {
        d.ligacoes.push(
            Ligacao::nova(
                format!("i{k}"),
                "inclusao",
                &format!("u{a}"),
                &format!("u{b}"),
            )
            .com_rotulo("«inclui»"),
        );
    }
    d.ancorar(MARGEM);
    d
}
