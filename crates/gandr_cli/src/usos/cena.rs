//! O que só o modo de assistir recebe: as variáveis que dizem posição, à vista
//! enquanto existem; o trecho em que a função trabalha; as casas que a volta
//! de agora já percorreu; e os textos lidos letra por letra.

use std::collections::{BTreeMap, HashMap, HashSet};

use gandr_diagnosticos::Span;
use gandr_vm::usos::Uso;
use gandr_vm::{
    Apontado, Caixa, LetrasVistas, Numeracao, Retrato, Txt, UsosVistos, Valor, Visto, Vm,
};

use super::{Acesso, Acompanha, Caminho, Tipo, MAXIMO_PASSADAS};
use crate::ponteiros::{Escopo, Lugar, Trecho};

type Montao<'a> = HashMap<u64, &'a Caixa>;

/// Objetos com ponteiros próprios (uma pilha com `topo`) que um passo mostra.
const MAXIMO_DE_OBJETOS: usize = 64;

/// O valor a que o caminho leva a partir de `v`, campo por campo.
fn seguir<'a>(mut v: &'a Visto, campos: &[String], montao: &Montao<'a>) -> Option<&'a Visto> {
    for campo in campos {
        let Visto::Ref(id) = v else { return None };
        let Caixa::Objeto { campos, .. } = montao.get(id).copied()? else {
            return None;
        };
        v = campos.iter().find(|(n, _)| **n == **campo).map(|x| &x.1)?;
    }
    Some(v)
}

fn inteiro(v: &Visto) -> Option<i64> {
    match v {
        Visto::Simples { texto, .. } => texto.parse().ok(),
        Visto::Ref(_) => None,
    }
}

/// Quantas letras o texto tem.
fn letras(t: &str) -> usize {
    if t.is_ascii() && !t.contains('\r') {
        t.len()
    } else {
        gandr_diagnosticos::grafemas::grafemas(t).len()
    }
}

/// De onde vêm as casas já usadas de uma estrutura.
#[derive(Clone, Copy)]
enum De {
    /// O que uma recursão que volta atrás mudou e ainda não desfez.
    Escolhas,
    /// Só o que esta chamada usou.
    Chamada(usize),
    Todas,
}

/// Uma chamada da pilha, com o que ela enxerga.
#[derive(Clone, Copy)]
struct Olhar<'a, 'm> {
    k: usize,
    /// A linha em que a chamada está.
    linha: Option<Span>,
    r: &'a Retrato,
    montao: &'m Montao<'a>,
}

impl<'a> Olhar<'a, '_> {
    /// A variável `nome` da chamada (na sombra, a mais recente).
    fn da_chamada(&self, nome: &str) -> Option<&'a Visto> {
        let q = self.r.quadros.get(self.k)?;
        let v = q.variaveis.iter().rev().find(|(n, _)| &**n == nome)?;
        Some(&v.1)
    }

    fn global(&self, nome: &str) -> Option<&'a Visto> {
        let v = self.r.globais.iter().find(|(n, _)| &**n == nome)?;
        Some(&v.1)
    }

    /// A linha está dentro do bloco que declara a variável: em outro laço, um
    /// `i` é outro `i`.
    fn existe(&self, l: &Lugar) -> bool {
        l.onde
            .is_none_or(|(de, ate)| self.linha.is_some_and(|s| s.inicio >= de && s.fim <= ate))
    }

    /// O valor do lugar, visto da função `funcao`.
    fn valor(&self, funcao: usize, l: &Lugar) -> Option<&'a Visto> {
        if !self.existe(l) {
            return None;
        }
        match &l.escopo {
            Escopo::Classe(_) => seguir(self.da_chamada("isto")?, &l.caminho, self.montao),
            Escopo::Funcao(f) if *f != funcao => None,
            Escopo::Funcao(_) => seguir(
                self.da_chamada(&l.caminho[0])?,
                &l.caminho[1..],
                self.montao,
            ),
            Escopo::Global => {
                let raiz = &l.caminho[0];
                // as variáveis de dentro dos laços do programa principal são da chamada dele
                let v = if self.k == 0 {
                    self.da_chamada(raiz).or_else(|| self.global(raiz))
                } else {
                    self.global(raiz)
                };
                seguir(v?, &l.caminho[1..], self.montao)
            }
        }
    }

    /// O valor de um caminho como está no código da função.
    fn do_codigo(&self, c: &Caminho) -> Option<&'a Visto> {
        let v = self.da_chamada(&c.raiz).or_else(|| self.global(&c.raiz))?;
        seguir(v, &c.campos, self.montao)
    }
}

/// O nome de um campo, sem o `isto`.
fn nome_de(l: &Lugar) -> Txt {
    Txt::from(l.caminho.join(".").as_str())
}

impl Acompanha {
    pub(super) fn da_cena(
        &self,
        vm: &Vm,
        r: &Retrato,
        numeracao: &Numeracao,
        montao: &Montao,
        u: &mut UsosVistos,
    ) {
        if r.quadros.is_empty() || r.quadros.len() != self.quadros.len() {
            return;
        }
        self.pontos_da_cena(r, montao, u);
        self.trechos_da_cena(r, montao, u);
        self.passadas_da_cena(r, numeracao, montao, u);
        self.letras_da_cena(vm, r, montao, u);
    }

    fn olhar<'a, 'm>(&self, k: usize, r: &'a Retrato, montao: &'m Montao<'a>) -> Olhar<'a, 'm> {
        Olhar {
            k,
            linha: self.quadros[k].linha,
            r,
            montao,
        }
    }

    /// O valor inteiro de uma variável; a de um `para` aberto vale também no
    /// passo entre uma volta e outra.
    fn posicao(&self, o: &Olhar, funcao: usize, l: &Lugar) -> Option<i64> {
        if let Some(v) = o.valor(funcao, l) {
            return inteiro(v);
        }
        let daqui = match &l.escopo {
            Escopo::Funcao(f) => *f == funcao,
            Escopo::Global => o.k == 0,
            Escopo::Classe(_) => false,
        };
        if !daqui || l.caminho.len() != 1 || !o.existe(l) {
            return None;
        }
        let q = &self.quadros[o.k];
        q.lacos.iter().rev().find_map(|(x, _)| {
            let vs = q.das_voltas.get(x)?;
            vs.iter().find(|(n, _)| *n == l.caminho[0]).map(|x| x.1)
        })
    }

    /// As chamadas abertas, da de agora para a primeira, cada função uma vez.
    fn chamadas<'a, 'm>(
        &'a self,
        r: &'a Retrato,
        montao: &'m Montao<'a>,
    ) -> impl Iterator<Item = (Olhar<'a, 'm>, usize)>
    where
        'a: 'm,
    {
        let mut vistas = HashSet::new();
        (0..self.quadros.len()).rev().filter_map(move |k| {
            let f = self.quadros[k].funcao?;
            vistas.insert(f).then_some((self.olhar(k, r, montao), f))
        })
    }

    /// As estruturas que a função usa pelo nome, na chamada `o`.
    fn usadas_por(&self, o: &Olhar, funcao: usize) -> HashSet<u64> {
        let do_codigo = self.leituras.acessos.iter().filter(|a| a.funcao == funcao);
        do_codigo
            .filter_map(|a| match o.do_codigo(&a.base)? {
                Visto::Ref(id) => Some(*id),
                Visto::Simples { .. } => None,
            })
            .collect()
    }

    fn pontos_da_cena<'a>(&'a self, r: &'a Retrato, montao: &Montao<'a>, u: &mut UsosVistos) {
        let topo = self.quadros.len() - 1;
        let pontos = &self.leituras.ponteiros.pontos;
        let vetor = |v: &Visto, eixo: u8| -> Option<u64> {
            let Visto::Ref(id) = v else { return None };
            let Some(Caixa::Vetor(xs)) = montao.get(id) else {
                return None;
            };
            // uma coluna só existe quando cada casa é uma linha
            let linha = |x: &Visto| matches!(x, Visto::Ref(l) if matches!(montao.get(l), Some(Caixa::Vetor(_))));
            (eixo == 0 || xs.first().is_some_and(linha)).then_some(*id)
        };
        let mut donas: HashSet<u64> = HashSet::new();
        for (o, f) in self.chamadas(r, montao) {
            let mut destas: HashSet<u64> = HashSet::new();
            for p in pontos {
                // os campos que apontam para outro campo valem em qualquer lugar
                if matches!(
                    (&p.var.escopo, &p.base.escopo),
                    (Escopo::Classe(_), Escopo::Classe(_))
                ) {
                    continue;
                }
                if p.var.escopo == Escopo::Global && o.k != topo && o.k != 0 {
                    continue;
                }
                let nome = &p.var.caminho[0];
                // uma variável da função com o mesmo nome esconde a de fora
                let sombra = p.var.escopo == Escopo::Global && o.k > 0
                    || o.k != topo && !matches!(p.var.escopo, Escopo::Classe(_));
                if sombra && (Olhar { k: topo, ..o }).da_chamada(nome).is_some() {
                    continue;
                }
                let Some(id) = o.valor(f, &p.base).and_then(|v| vetor(v, p.eixo)) else {
                    continue;
                };
                if donas.contains(&id) {
                    continue;
                }
                let Some(valor) = self.posicao(&o, f, &p.var) else {
                    continue;
                };
                if p.sem_lugar && valor < 0 {
                    continue;
                }
                let campo = matches!(p.var.escopo, Escopo::Classe(_));
                por(u, id, p.eixo, nome_de(&p.var), valor, campo);
                destas.insert(id);
            }
            donas.extend(destas);
            donas.extend(self.usadas_por(&o, f));
        }
        // `topo` numa pilha feita com vetor: à vista também fora dos métodos
        let campos: Vec<_> = pontos
            .iter()
            .filter_map(|p| match (&p.var.escopo, &p.base.escopo) {
                (Escopo::Classe(a), Escopo::Classe(b)) if a == b => Some((p, a)),
                _ => None,
            })
            .collect();
        if campos.is_empty() {
            return;
        }
        let objetos = r.montao.iter().filter_map(|(id, c)| match &**c {
            Caixa::Objeto { classe, .. } => Some((Visto::Ref(*id), classe)),
            _ => None,
        });
        let mut quantos = 0;
        for (v, classe) in objetos {
            let mut tem = false;
            for (p, c) in &campos {
                if !self.leituras.vem_de(classe, c) {
                    continue;
                }
                let base = seguir_de(&v, &p.base.caminho, montao).and_then(|b| vetor(b, p.eixo));
                let valor = seguir_de(&v, &p.var.caminho, montao).and_then(inteiro);
                if let (Some(id), Some(valor)) = (base, valor) {
                    if !(p.sem_lugar && valor < 0) {
                        por(u, id, p.eixo, nome_de(&p.var), valor, true);
                        tem = true;
                    }
                }
            }
            quantos += usize::from(tem);
            if quantos >= MAXIMO_DE_OBJETOS {
                break;
            }
        }
    }

    /// Do menor começo ao maior fim, entre os pares que valem agora.
    fn juntar<'a>(
        &self,
        o: &Olhar,
        f: usize,
        trechos: impl Iterator<Item = &'a Trecho>,
    ) -> Option<(i64, i64)> {
        let q = &self.quadros[o.k];
        let mut junto: Option<(i64, i64)> = None;
        for t in trechos {
            if t.laco
                .is_some_and(|l| !q.lacos.iter().any(|(x, _)| *x == l))
            {
                continue;
            }
            let (Some(mut de), Some(mut ate)) =
                (self.posicao(o, f, &t.de), self.posicao(o, f, &t.ate))
            else {
                continue;
            };
            match &t.tamanho {
                Some(k) if t.de == *k => de = ate - de + 1,
                Some(_) => ate = de + ate - 1,
                None => {}
            }
            let ate = ate - i64::from(t.aberto);
            // um par ao contrário não limita nada, a não ser quando o trecho acabou
            if ate < de - 2 {
                continue;
            }
            junto = Some(junto.map_or((de, ate), |(a, b)| (a.min(de), b.max(ate))));
        }
        junto
    }

    fn trechos_da_cena<'a>(&'a self, r: &'a Retrato, montao: &Montao<'a>, u: &mut UsosVistos) {
        let trechos = &self.leituras.ponteiros.trechos;
        if trechos.is_empty() {
            return;
        }
        let mut vistas: HashSet<u64> = HashSet::new();
        for (o, f) in self.chamadas(r, montao) {
            let mut por_base: BTreeMap<(u64, u8), Vec<&Trecho>> = BTreeMap::new();
            for t in trechos.iter().filter(|t| t.funcao == f) {
                if let Some(Visto::Ref(id)) = o.valor(f, &t.base) {
                    por_base.entry((*id, t.eixo)).or_default().push(t);
                }
            }
            let mut destas: HashSet<u64> = HashSet::new();
            for ((id, eixo), ts) in por_base {
                let Some(Caixa::Vetor(xs)) = montao.get(&id) else {
                    continue;
                };
                if vistas.contains(&id) {
                    continue;
                }
                if let Some(t) = self.juntar(&o, f, ts.into_iter()) {
                    destas.insert(id);
                    let quantas = match (eixo, xs.first()) {
                        (0, _) => xs.len(),
                        (_, Some(Visto::Ref(l))) => match montao.get(l) {
                            Some(Caixa::Vetor(ys)) => ys.len(),
                            _ => 0,
                        },
                        _ => 0,
                    };
                    if let Some(t) = dentro_de(t, quantas) {
                        u.cena.trechos.insert((id, eixo), t);
                    }
                }
            }
            vistas.extend(destas);
            // quem percorre a estrutura inteira olha para ela toda
            let lacos: Vec<usize> = self.quadros[o.k].lacos.iter().map(|(l, _)| *l).collect();
            for a in self.leituras.acessos_de(f, &lacos) {
                if a.passada.is_some_and(|l| lacos.contains(&l)) {
                    if let Some(Visto::Ref(id)) = o.do_codigo(&a.base) {
                        vistas.insert(*id);
                    }
                }
            }
        }
    }

    /// Desde quando contar o que o laço `l`, aberto na chamada `k`, percorreu.
    fn comeco(&self, k: usize, l: usize) -> Option<u32> {
        let q = &self.quadros[k];
        let este = q.lacos.iter().find(|(x, _)| *x == l)?.1;
        let antes = self.leituras.continua.get(&l).into_iter().flatten();
        Some(
            antes
                .filter_map(|x| q.comecos.get(x).copied())
                .fold(este, u32::min),
        )
    }

    /// O começo da passada mais de dentro entre os acessos a uma estrutura.
    fn passada(&self, k: usize, acessos: &[&Acesso]) -> Option<u32> {
        let fundo = |l: usize| self.leituras.lacos[l].dentro_de.len();
        acessos
            .iter()
            .filter_map(|a| {
                let l = a.passada?;
                Some((fundo(l), self.comeco(k, l)?))
            })
            .max()
            .map(|(_, v)| v)
    }

    fn passadas_da_cena<'a>(
        &'a self,
        r: &'a Retrato,
        numeracao: &Numeracao,
        montao: &Montao<'a>,
        u: &mut UsosVistos,
    ) {
        let l = &self.leituras;
        let mut feitas: HashSet<u64> = HashSet::new();
        let mut marcar = |id: u64, desde: Option<(u32, De)>| {
            let Some(Caixa::Vetor(xs)) = montao.get(&id) else {
                return;
            };
            if !feitas.insert(id) {
                return;
            }
            let Some((desde, de)) = desde else {
                return;
            };
            let linhas = xs.iter().filter_map(|x| match x {
                Visto::Ref(i) if matches!(montao.get(i), Some(Caixa::Vetor(_))) => Some(*i),
                _ => None,
            });
            let mut sobra = MAXIMO_PASSADAS;
            for i in std::iter::once(id).chain(linhas) {
                let Some(e) = numeracao.lugar(i) else {
                    continue;
                };
                let e = e as usize;
                let mut casas = match de {
                    De::Escolhas => self.usos.escolhidas_desde(e, desde),
                    De::Chamada(k) => self.usos.casas_na_altura(e, desde, k + 1),
                    De::Todas => self.usos.casas_desde(e, desde),
                };
                casas.truncate(sobra);
                sobra -= casas.len();
                if !casas.is_empty() {
                    u.cena.passadas.insert(i, casas);
                }
            }
        };
        let id_de = |o: &Olhar, c: &Caminho| match o.do_codigo(c) {
            Some(Visto::Ref(id)) => Some(*id),
            _ => None,
        };
        let primeira = |f: usize| {
            let q = self.quadros.iter().find(|q| q.funcao == Some(f))?;
            Some(q.desde)
        };
        // uma recursão que volta atrás: o que está escolhido agora
        if !l.desfazem.is_empty() {
            for (o, f) in self.chamadas(r, montao) {
                let Some(mudadas) = l.desfazem.get(&f) else {
                    continue;
                };
                for c in mudadas {
                    if let Some(id) = id_de(&o, c) {
                        marcar(id, primeira(f).map(|v| (v, De::Escolhas)));
                    }
                }
                // o que ela só lê não diz nada do que foi escolhido
                for a in l.acessos.iter().filter(|a| a.funcao == f) {
                    if let Some(id) = id_de(&o, &a.base) {
                        marcar(id, None);
                    }
                }
            }
        }
        // o laço aberto que percorre a estrutura, na chamada mais de dentro
        for (o, f) in self.chamadas(r, montao) {
            let lacos: Vec<usize> = self.quadros[o.k].lacos.iter().map(|(l, _)| *l).collect();
            let mut por_id: BTreeMap<u64, Vec<&Acesso>> = BTreeMap::new();
            for a in l.acessos_de(f, &lacos) {
                if matches!(a.tipo, Tipo::Campo | Tipo::Metodo) {
                    continue;
                }
                if let Some(id) = id_de(&o, &a.base) {
                    por_id.entry(id).or_default().push(a);
                }
            }
            for (id, acessos) in por_id {
                if let Some(desde) = self.passada(o.k, &acessos) {
                    marcar(id, Some((desde, De::Chamada(o.k))));
                }
            }
        }
        // sem laço: o que a função, ou a recursão inteira, já olhou
        let topo = self.quadros.len() - 1;
        let q = &self.quadros[topo];
        let Some(f) = q.funcao else { return };
        if l.funcoes[f].principal {
            return;
        }
        let o = self.olhar(topo, r, montao);
        let lacos: Vec<usize> = q.lacos.iter().map(|(l, _)| *l).collect();
        for a in l.acessos_de(f, &lacos) {
            if matches!(a.tipo, Tipo::Campo | Tipo::Metodo) {
                continue;
            }
            if let Some(id) = id_de(&o, &a.base) {
                marcar(id, primeira(f).map(|v| (v, De::Todas)));
            }
        }
    }

    fn letras_da_cena<'a>(
        &'a self,
        vm: &Vm,
        r: &'a Retrato,
        montao: &Montao<'a>,
        u: &mut UsosVistos,
    ) {
        let l = &self.leituras;
        let k = self.quadros.len() - 1;
        let Some(funcao) = self.quadros[k].funcao else {
            return;
        };
        let o = self.olhar(k, r, montao);
        // os textos abertos em letras, com quem os lê
        let mut textos: Vec<(String, Txt, Vec<&Acesso>)> = Vec::new();
        for a in l.acessos.iter().filter(|a| a.funcao == funcao) {
            if matches!(a.tipo, Tipo::Campo | Tipo::Metodo) {
                continue;
            }
            let nome = a.base.nome();
            if let Some(x) = textos.iter_mut().find(|x| x.0 == nome) {
                x.2.push(a);
            } else if let Some(Valor::Texto(t)) = a.base.valor(vm) {
                textos.push((nome, t, vec![a]));
            }
        }
        for v in l.voltas.iter().filter(|v| v.chave.is_none()) {
            let Some(base) = v.base.as_ref().filter(|_| l.lacos[v.laco].funcao == funcao) else {
                continue;
            };
            let nome = base.nome();
            if textos.iter().all(|x| x.0 != nome) {
                if let Some(Valor::Texto(t)) = base.valor(vm) {
                    textos.push((nome, t, Vec::new()));
                }
            }
        }
        if textos.is_empty() {
            return;
        }
        let (usos, _) = self.usos.do_passo();
        for (nome, t, acessos) in textos {
            let total = letras(&t);
            let mut x = LetrasVistas {
                nome,
                total,
                ..Default::default()
            };
            let e = Txt::endereco(&t);
            for uso in &usos {
                if let Uso::Letra { texto, casa } = uso {
                    if *texto == e && *casa < total && !x.marcas.lidas.contains(casa) {
                        x.marcas.lidas.push(*casa);
                    }
                }
            }
            if let Some(desde) = self.passada(k, &acessos) {
                x.marcas.passadas = self.usos.casas_na_altura(e, desde, k + 1);
                x.marcas.passadas.truncate(MAXIMO_PASSADAS);
            }
            let eh_ele = |base: &Lugar| {
                let c = match &base.escopo {
                    Escopo::Classe(_) => format!("isto.{}", base.caminho.join(".")),
                    _ => base.caminho.join("."),
                };
                c == x.nome && matches!(o.valor(funcao, base), Some(Visto::Simples { .. }))
            };
            for p in &l.ponteiros.pontos {
                if p.eixo != 0 || !eh_ele(&p.base) {
                    continue;
                }
                let sombra = p.var.escopo == Escopo::Global
                    && k > 0
                    && o.da_chamada(&p.var.caminho[0]).is_some();
                if sombra {
                    continue;
                }
                if let Some(v) = self.posicao(&o, funcao, &p.var) {
                    let nome = nome_de(&p.var);
                    if !(p.sem_lugar && v < 0) && x.apontados.iter().all(|(n, _)| *n != nome) {
                        x.apontados.push((nome, v));
                    }
                }
            }
            // `para c em t`: `c` está na letra da volta
            for a in acessos.iter().filter(|a| matches!(a.tipo, Tipo::Volta)) {
                let Some(laco) = a.passada else { continue };
                let aberto = self.quadros[k].lacos.iter().find(|(y, _)| *y == laco);
                let onde = aberto.and_then(|(_, desde)| self.usos.letra_da_volta(&t, *desde));
                if let (Some(onde), [c]) = (onde, l.lacos[laco].dele.as_slice()) {
                    x.apontados.push((Txt::from(c.as_str()), onde as i64));
                }
            }
            let trechos = l.ponteiros.trechos.iter();
            let dela = trechos.filter(|t| t.funcao == funcao && t.eixo == 0 && eh_ele(&t.base));
            x.trecho = self
                .juntar(&o, funcao, dela)
                .and_then(|t| dentro_de(t, total));
            u.cena.letras.push(x);
        }
    }
}

/// O trecho, se ele deixa alguma casa de fora.
fn dentro_de((de, ate): (i64, i64), total: usize) -> Option<(i64, i64)> {
    let n = total as i64;
    (n > 0 && de >= 0 && de <= n && (de > 0 || ate < n - 1)).then_some((de, ate.min(n - 1)))
}

/// Como [`seguir`], a partir de uma referência feita aqui.
fn seguir_de<'a>(v: &Visto, campos: &[String], montao: &Montao<'a>) -> Option<&'a Visto> {
    let Visto::Ref(id) = v else { return None };
    let Caixa::Objeto { campos: cs, .. } = montao.get(id).copied()? else {
        return None;
    };
    let primeiro = campos.first()?;
    let x = cs.iter().find(|(n, _)| **n == **primeiro)?;
    seguir(&x.1, &campos[1..], montao)
}

fn por(u: &mut UsosVistos, estrutura: u64, eixo: u8, nome: Txt, valor: i64, campo: bool) {
    let ja = |a: &Apontado| a.estrutura == estrutura && a.eixo == eixo && a.nome == nome;
    if u.cena.apontados.iter().any(ja) {
        return;
    }
    if campo {
        u.cena.campos.push((estrutura, nome.clone()));
    }
    u.cena.apontados.push(Apontado {
        estrutura,
        eixo,
        nome,
        valor,
    });
}
