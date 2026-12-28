//! O que só o modo de assistir recebe: as variáveis que dizem posição, à vista
//! enquanto existem; o trecho em que a função trabalha; as casas que a volta
//! de agora já percorreu; e os textos lidos letra por letra.

use std::collections::{BTreeMap, HashMap, HashSet};

use gandr_diagnosticos::Span;
use gandr_sintaxe::ast::OpBin;
use gandr_vm::usos::Uso;
use gandr_vm::{
    Apontado, Caixa, LetrasVistas, Letreiro, ListaDaVolta, Numeracao, Reta, Retrato, Txt,
    UsosVistos, Valor, Visto, Vm,
};

use super::{Acesso, Acompanha, Caminho, Fontes, Tipo, MAXIMO_PASSADAS};
use crate::ponteiros::{Conta, Dobra, Escopo, Lugar, Ponto, Rotulo, Trecho};

type Montao<'a> = HashMap<u64, &'a Caixa>;

/// Objetos com ponteiros próprios (uma pilha com `topo`) que um passo mostra.
const MAXIMO_DE_OBJETOS: usize = 64;

/// Uma lista escrita no próprio laço, para aparecer: de quantos a quantos itens.
const DA_LISTA_ESCRITA: std::ops::RangeInclusive<usize> = 2..=20;

/// Rótulos de conta (`i + j`) numa estrutura ao mesmo tempo.
const MAXIMO_DE_ROTULOS: usize = 3;

/// O maior desenho de letras que vira grade: linhas e colunas.
const MAXIMO_DO_LETREIRO: (usize, usize) = (60, 80);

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
    /// A linha que ela acabou de rodar e as variáveis que saíram com ela.
    antes: Option<Span>,
    saindo: &'m [(Txt, Valor)],
    r: &'a Retrato,
    montao: &'m Montao<'a>,
    /// Onde cada nome é o de um bloco de dentro.
    de_dentro: &'m HashMap<String, Vec<(u32, u32)>>,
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
        let daqui = self.de_dentro.get(&l.caminho[0]).into_iter().flatten();
        let mut daqui =
            daqui.filter(|(de, ate)| self.linha.is_some_and(|s| s.inicio >= *de && s.fim <= *ate));
        // e o `i` de dentro de um laço esconde o de fora
        let menor = |(de, ate): &(u32, u32)| match l.onde {
            Some((a, b)) => *de >= a && *ate <= b && (*de, *ate) != (a, b),
            None => true,
        };
        if !matches!(l.escopo, Escopo::Classe(_)) && daqui.any(menor) {
            return false;
        }
        let Some((de, ate)) = l.onde else { return true };
        let em = |s: Option<Span>| s.is_some_and(|s| s.inicio >= de && s.fim <= ate);
        let saiu = || self.saindo.iter().any(|(n, _)| **n == *l.caminho[0]);
        em(self.linha) || em(self.antes) && saiu()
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
        self.letreiros_da_cena(vm, r, montao, u);
        self.pontos_da_cena(r, montao, u);
        self.indices_da_cena(r, montao, u);
        self.trechos_da_cena(r, montao, u);
        self.andares_da_cena(r, montao, u);
        self.aneis_da_cena(r, montao, u);
        self.passadas_da_cena(r, numeracao, montao, u);
        self.voltas_da_cena(r, montao, u);
        self.dentro_da_cena(numeracao, montao, u);
        self.letras_da_cena(vm, r, montao, u);
        self.listas_da_cena(vm, numeracao, montao, u);
        self.retas_da_cena(r, montao, u);
    }

    fn olhar<'a, 'm>(&'m self, k: usize, r: &'a Retrato, montao: &'m Montao<'a>) -> Olhar<'a, 'm> {
        Olhar {
            k,
            linha: self.quadros[k].linha,
            antes: self.quadros[k].antes,
            de_dentro: &self.leituras.ponteiros.de_dentro,
            saindo: if k + 1 == self.quadros.len() {
                &self.quadros[k].saindo
            } else {
                &[]
            },
            r,
            montao,
        }
    }

    /// O valor de um caminho na função que está rodando, também o que saiu
    /// com a linha de antes.
    fn valor_de(&self, vm: &Vm, c: &Caminho) -> Option<Valor> {
        c.valor(vm).or_else(|| {
            let saindo = &self.quadros.last()?.saindo;
            let v = saindo.iter().find(|(n, _)| **n == *c.raiz)?;
            c.campos.is_empty().then(|| v.1.clone())
        })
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
        let letreiros: HashSet<u64> = u.cena.letreiros.keys().copied().collect();
        let vetor = |v: &Visto, eixo: u8| -> Option<u64> {
            let Visto::Ref(id) = v else { return None };
            let Some(Caixa::Vetor(xs)) = montao.get(id) else {
                return None;
            };
            // uma coluna só existe quando cada casa é uma linha
            let linha = |x: &Visto| matches!(x, Visto::Ref(l) if matches!(montao.get(l), Some(Caixa::Vetor(_))));
            (eixo == 0 || letreiros.contains(id) || xs.first().is_some_and(linha)).then_some(*id)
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
                // uma função escrita dentro de outra lê o vetor dela: ele está na chamada de fora
                let de_fora = || {
                    let Escopo::Funcao(g) = p.base.escopo else {
                        return None;
                    };
                    let k = (0..o.k)
                        .rev()
                        .find(|k| self.quadros[*k].funcao == Some(g))?;
                    self.olhar(k, r, montao).valor(g, &p.base)
                };
                let base = o.valor(f, &p.base).or_else(de_fora);
                let Some(id) = base.and_then(|v| vetor(v, p.eixo)) else {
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
                // `folhas[no]` só na chamada que chega lá
                let entrou = |s: Span| {
                    p.so_em
                        .iter()
                        .any(|(de, ate)| s.inicio >= *de && s.fim <= *ate)
                };
                if !p.so_em.is_empty() && !o.linha.is_some_and(entrou) {
                    continue;
                }
                if !self.vive(&o, f, p) {
                    continue;
                }
                let nome = nome_de(&p.var);
                if p.guardada {
                    u.cena.guardados.push((id, nome.clone()));
                }
                if p.fraca {
                    u.cena.fracos.push((id, nome.clone()));
                }
                // dentro de uma busca, a posição que outra deixou numa variável de fora não conta
                if p.var.escopo == Escopo::Global
                    && o.k > 0
                    && !self.leituras.ponteiros.leem.contains(&(f, p.var.clone()))
                {
                    u.cena.longe.push((id, nome.clone()));
                }
                let campo = matches!(p.var.escopo, Escopo::Classe(_));
                por(u, id, p.eixo, nome, valor, campo);
                destas.insert(id);
            }
            self.rotulos_da_cena(&o, f, &vetor, montao, &donas, u);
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
        let agora = self.quadros[topo].funcao;
        let fora = &self.leituras.ponteiros.fora;
        let objetos = r.montao.iter().filter_map(|(id, c)| match &**c {
            Caixa::Objeto { classe, .. } => Some((Visto::Ref(*id), classe)),
            _ => None,
        });
        for (p, _) in &campos {
            if agora.is_some_and(|f| fora.contains(&(f, p.var.clone()))) {
                u.cena.de_outro.push(nome_de(&p.var));
            }
        }
        let mut quantos = 0;
        for (v, classe) in objetos {
            let mut tem = false;
            for (p, c) in &campos {
                if !self.leituras.vem_de(classe, c)
                    || agora.is_some_and(|f| fora.contains(&(f, p.var.clone())))
                {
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

    /// A variável, na vida em que está, é a que indexa a estrutura: num segundo
    /// `para (i = 0; ...)`, o `i` já não aponta para o vetor do primeiro.
    fn vive(&self, o: &Olhar, f: usize, p: &Ponto) -> bool {
        let Some(v) = &p.vida else { return true };
        let q = &self.quadros[o.k];
        let daqui = |k: &&usize| self.leituras.lacos[**k].funcao == f;
        let aberta = q.lacos.iter().rev().map(|(l, _)| l);
        let mut aberta = aberta.filter(|l| v.lacos.contains(l));
        let ultima = || {
            v.lacos
                .iter()
                .filter(daqui)
                .max_by_key(|l| (q.comecos.get(l), std::cmp::Reverse(**l)))
        };
        aberta
            .next()
            .or_else(ultima)
            .is_none_or(|l| v.com.contains(l))
    }

    /// `predio[a][c][s]`: a tabela do andar `a` é a que `c` e `s` percorrem.
    fn andares_da_cena<'a>(&'a self, r: &'a Retrato, montao: &Montao<'a>, u: &mut UsosVistos) {
        for (o, f) in self.chamadas(r, montao) {
            let q = &self.quadros[o.k];
            let lacos: Vec<usize> = q.lacos.iter().map(|(l, _)| *l).collect();
            for a in self.leituras.acessos_de(f, &lacos) {
                let Tipo::Indice(nomes) = &a.tipo else {
                    continue;
                };
                let [Some(andar), dentro @ ..] = nomes.as_slice() else {
                    continue;
                };
                if dentro.len() != 2 || !a.lacos.iter().all(|l| lacos.contains(l)) {
                    continue;
                }
                let valor = |n: &str| {
                    let v = o.da_chamada(n).or_else(|| o.global(n));
                    v.map_or_else(|| q.indices.get(n).copied(), inteiro)
                };
                let vetor = |v: &Visto| match v {
                    Visto::Ref(id) => match montao.get(id) {
                        Some(Caixa::Vetor(xs)) => Some((*id, xs)),
                        _ => None,
                    },
                    Visto::Simples { .. } => None,
                };
                let tabela = o.do_codigo(&a.base).and_then(vetor).and_then(|(_, xs)| {
                    let k = usize::try_from(valor(andar)?).ok()?;
                    vetor(xs.get(k)?)
                });
                let Some((id, xs)) = tabela else { continue };
                if !xs.first().is_some_and(|x| vetor(x).is_some()) {
                    continue;
                }
                for (eixo, n) in dentro.iter().enumerate() {
                    if let Some((n, v)) = n.as_ref().and_then(|n| Some((n, valor(n)?))) {
                        por(u, id, eixo as u8, Txt::from(n.as_str()), v, false);
                    }
                }
            }
        }
    }

    /// As casas vazias das filas que dão a volta. No meio de uma função que
    /// mexe nela, a conta ainda não fecha.
    fn aneis_da_cena<'a>(&'a self, r: &'a Retrato, montao: &Montao<'a>, u: &mut UsosVistos) {
        for x in &self.leituras.ponteiros.aneis {
            // antes da primeira linha dela, a função ainda não mudou nada
            let mexe = |q: &super::Quadro| {
                q.funcao.is_some_and(|f| x.mudam.contains(&f)) && q.antes.is_some()
            };
            if self.quadros.iter().any(mexe) {
                continue;
            }
            let Escopo::Classe(c) = &x.base.escopo else {
                continue;
            };
            for (id, caixa) in &r.montao {
                let dela = |classe: &str| self.leituras.vem_de(classe, c);
                if !matches!(&**caixa, Caixa::Objeto { classe, .. } if dela(classe)) {
                    continue;
                }
                let v = Visto::Ref(*id);
                let numero = |l: &Lugar| seguir_de(&v, &l.caminho, montao).and_then(inteiro);
                let Some(Visto::Ref(base)) = seguir_de(&v, &x.base.caminho, montao) else {
                    continue;
                };
                let Some(Caixa::Vetor(xs)) = montao.get(base) else {
                    continue;
                };
                let n = xs.len() as i64;
                if let (Some(i), Some(q)) = (numero(&x.inicio), numero(&x.quantos)) {
                    if n > 0 && (0..=n).contains(&q) && (0..n).contains(&i) {
                        let vaga = |k: &i64| (k - i).rem_euclid(n) >= q;
                        let vagas = (0..n).filter(vaga).map(|k| k as usize);
                        u.cena.vagas.insert(*base, vagas.collect());
                    }
                }
            }
        }
    }

    /// Quanto dá a conta de um índice agora.
    fn fazer(&self, o: &Olhar, f: usize, c: &Conta) -> Option<i64> {
        let itens = |l: &Lugar| match o.valor(f, l)? {
            Visto::Ref(id) => match o.montao.get(id).copied()? {
                Caixa::Vetor(xs) => Some(xs),
                _ => None,
            },
            Visto::Simples { .. } => None,
        };
        match c {
            Conta::Numero(n) => Some(*n),
            Conta::Var(l) => self.posicao(o, f, l),
            Conta::Tamanho(l) => match o.valor(f, l)? {
                Visto::Simples { texto, tipo } if *tipo == "texto" => {
                    let t = texto.trim_matches('"');
                    (!t.contains('\\')).then(|| letras(t) as i64)
                }
                _ => itens(l).map(|xs| xs.len() as i64),
            },
            Conta::Casa(l, i) => {
                let i = usize::try_from(self.fazer(o, f, i)?).ok()?;
                inteiro(itens(l)?.get(i)?)
            }
            Conta::Faz(op, a, b) => {
                let (a, b) = (self.fazer(o, f, a)?, self.fazer(o, f, b)?);
                match op {
                    OpBin::Soma => a.checked_add(b),
                    OpBin::Sub => a.checked_sub(b),
                    OpBin::Mul => a.checked_mul(b),
                    OpBin::Div | OpBin::DivInt => a.checked_div(b),
                    OpBin::Resto => a.checked_rem(b),
                    OpBin::DeslEsq => a.checked_shl(u32::try_from(b).ok()?),
                    OpBin::DeslDir => a.checked_shr(u32::try_from(b).ok()?),
                    _ => None,
                }
            }
        }
    }

    /// O rótulo vale agora: a chamada está nos laços dele, e no mais de dentro.
    fn em_uso(&self, o: &Olhar, r: &Rotulo) -> bool {
        let abertos = &self.quadros[o.k].lacos;
        let dentro = r.lacos.iter().all(|l| abertos.iter().any(|(x, _)| x == l));
        if r.vizinha && !self.na_linha(o, r) {
            return false;
        }
        dentro && (r.lacos.last() == abertos.last().map(|(l, _)| l) || self.na_linha(o, r))
    }

    /// A linha de agora, ou a que acabou de rodar, tem o acesso do rótulo.
    fn na_linha(&self, o: &Olhar, r: &Rotulo) -> bool {
        let q = &self.quadros[o.k];
        let linhas = [q.linha, q.antes];
        linhas.iter().flatten().any(|s| super::dentro(r.onde, *s))
    }

    /// As casas que uma conta dá, com a conta escrita embaixo: `mes - 1`.
    fn rotulos_da_cena(
        &self,
        o: &Olhar,
        f: usize,
        vetor: &dyn Fn(&Visto, u8) -> Option<u64>,
        montao: &Montao,
        donas: &HashSet<u64>,
        u: &mut UsosVistos,
    ) {
        let topo = self.quadros.len() - 1;
        let mut achados: Vec<(bool, u64, &Rotulo, i64)> = Vec::new();
        for x in self
            .leituras
            .ponteiros
            .rotulos
            .iter()
            .filter(|x| x.funcao == f)
        {
            if !self.em_uso(o, x) {
                continue;
            }
            // na chamada de cima, os mesmos nomes são de outras variáveis
            let outra = Olhar { k: topo, ..*o };
            if o.k != topo && x.conta.as_ref().is_none_or(|c| escondida(&outra, c)) {
                continue;
            }
            let Some(id) = o.valor(f, &x.base).and_then(|v| vetor(v, x.eixo)) else {
                continue;
            };
            if donas.contains(&id) {
                continue;
            }
            let valor = match &x.conta {
                Some(c) => self.fazer(o, f, c),
                None => self.casa_usada(o, x, id, u),
            };
            let Some(Caixa::Vetor(xs)) = montao.get(&id) else {
                continue;
            };
            let quantas = match (x.eixo, xs.first()) {
                (0, _) => xs.len(),
                (_, Some(Visto::Ref(l))) => match montao.get(l) {
                    Some(Caixa::Vetor(ys)) => ys.len(),
                    _ => 0,
                },
                (_, Some(Visto::Simples { texto, .. })) => letras(texto.trim_matches('"')),
                _ => 0,
            };
            if let Some(v) = valor.filter(|v| *v >= 0 && (*v as usize) < quantas) {
                achados.push((!self.na_linha(o, x), id, x, v));
            }
        }
        achados.sort_by_key(|(longe, ..)| *longe);
        let mut quantos: HashMap<(u64, u8), usize> = HashMap::new();
        for (_, id, x, v) in achados {
            let n = quantos.entry((id, x.eixo)).or_default();
            let ja = u
                .cena
                .apontados
                .iter()
                .any(|a| a.estrutura == id && a.eixo == x.eixo && *a.nome == *x.texto);
            if !ja && *n < MAXIMO_DE_ROTULOS {
                *n += 1;
                let saiu = |t: &&Trecho| {
                    t.funcao == f && t.desconta.is_some_and(|s| super::dentro(x.onde, s))
                };
                let mut trechos = self.leituras.ponteiros.trechos.iter().filter(saiu);
                if trechos.any(|t| self.descontou(o, t)) {
                    u.cena.guardados.push((id, Txt::from(x.texto.as_str())));
                }
                por(u, id, x.eixo, Txt::from(x.texto.as_str()), v, false);
            }
        }
    }

    /// `dados[lugar(i, j)]`: a única casa que a linha usou.
    fn casa_usada(&self, o: &Olhar, x: &Rotulo, id: u64, u: &UsosVistos) -> Option<i64> {
        let q = &self.quadros[o.k];
        if x.eixo != 0 || !q.antes.is_some_and(|s| super::dentro(x.onde, s)) {
            return None;
        }
        let m = u.casas.get(&id)?;
        match (m.lidas.as_slice(), m.escritas.as_slice()) {
            ([k], []) | ([], [k]) => Some(*k as i64),
            _ => None,
        }
    }

    /// `para cada x em [3, 1, 2]` e `para cada x em f(y)`: a lista que nenhuma
    /// variável segura e onde o laço está nela.
    fn listas_da_cena(&self, vm: &Vm, numeracao: &Numeracao, montao: &Montao, u: &mut UsosVistos) {
        let l = &self.leituras;
        if !l.voltas.iter().any(|v| v.escrita || v.de_chamada) {
            return;
        }
        for (k, q) in self.quadros.iter().enumerate() {
            // só o laço de fora: a lista curta de um de dentro começa de novo toda hora
            let Some((laco, desde)) = q.lacos.first() else {
                continue;
            };
            let sem_nome = |v: &&super::VoltaLida| (v.escrita || v.de_chamada) && v.laco == *laco;
            let Some(v) = l.voltas.iter().find(sem_nome) else {
                continue;
            };
            let nome = match v.nomes.as_slice() {
                [] => continue,
                [(None, nome)] => nome.clone(),
                ns => {
                    let ns: Vec<&str> = ns.iter().map(|(_, n)| n.as_str()).collect();
                    format!("({})", ns.join(", "))
                }
            };
            let Some((itens, onde, lugar)) =
                self.usos
                    .lista_da_volta(*desde, k + 1, DA_LISTA_ESCRITA.end() + 1)
            else {
                continue;
            };
            // a que uma variável ou uma estrutura também segura já está na tela
            let vista = lugar.and_then(|e| numeracao.numero(e));
            if vista.is_some_and(|id| montao.contains_key(&id)) {
                continue;
            }
            let ver = |x: &Valor| {
                let x = match x {
                    Valor::Tupla(par) if v.enumerada && par.len() == 2 => &par[1],
                    _ => x,
                };
                // a tupla escrita por extenso, mesmo quando já tem número
                match super::guardavel(x) {
                    true => vm.visto_por_extenso(x),
                    false => vm.visto_sem_seguir(x, numeracao),
                }
            };
            let itens: Vec<(Visto, bool)> = itens
                .iter()
                .map(|x| (ver(x), super::guardavel(x)))
                .collect();
            let serve = |(x, simples): &(Visto, bool)| match x {
                Visto::Ref(id) => matches!(montao.get(id), Some(Caixa::Objeto { .. })),
                _ => *simples,
            };
            if !DA_LISTA_ESCRITA.contains(&itens.len()) || !itens.iter().all(serve) {
                continue;
            }
            u.cena.listas.push(ListaDaVolta {
                laco: *laco,
                nome: Txt::from(nome.as_str()),
                itens: itens.into_iter().map(|(x, _)| x).collect(),
                onde,
                espera: k + 1 < self.quadros.len(),
            });
        }
    }

    /// A bissecção e o jogo de adivinhar: os limites da chamada mais de dentro
    /// que tem um intervalo desses.
    fn retas_da_cena(&self, r: &Retrato, montao: &Montao, u: &mut UsosVistos) {
        let retas = &self.leituras.ponteiros.retas;
        if retas.is_empty() {
            return;
        }
        for (o, f) in self.chamadas(r, montao) {
            for x in retas.iter().filter(|x| x.funcao == f) {
                let valor = |l: &Lugar| o.valor(f, l).cloned();
                let valores = [valor(&x.de), valor(&x.ate), valor(&x.meio)];
                if valores[0].is_none() || valores[1].is_none() {
                    continue;
                }
                u.cena.retas.push(Reta {
                    nomes: [nome_de(&x.de), nome_de(&x.ate), nome_de(&x.meio)],
                    valores,
                    espera: o.k + 1 < self.quadros.len(),
                });
                return;
            }
        }
    }

    /// Com que índices o programa lê cada vetor à vista.
    fn indices_da_cena<'a>(&'a self, r: &'a Retrato, montao: &Montao<'a>, u: &mut UsosVistos) {
        for (o, f) in self.chamadas(r, montao) {
            for (base, n) in &self.leituras.ponteiros.indices {
                if let Some(Visto::Ref(id)) = o.valor(f, base) {
                    let v = u.cena.indices.entry(*id).or_default();
                    if !v.contains(n) {
                        v.push(*n);
                    }
                }
            }
        }
        for (o, f) in self.chamadas(r, montao) {
            let dela = |x: &&Dobra| x.funcao == f;
            for d in self.leituras.ponteiros.dobras.iter().filter(dela) {
                let (Some(Visto::Ref(id)), Some(k)) =
                    (o.valor(f, &d.base), self.fazer(&o, f, &d.larg))
                else {
                    continue;
                };
                let Some(Caixa::Vetor(xs)) = montao.get(id) else {
                    continue;
                };
                let k = usize::try_from(k).unwrap_or(0);
                let minimo = if d.partida { 2 * k } else { k };
                if (2..=16).contains(&k) && xs.len() > minimo && xs.len() % k == 0 {
                    u.cena.dobras.insert(*id, k);
                }
            }
        }
        for v in u.cena.indices.values_mut() {
            v.sort_unstable();
        }
    }

    /// Os vetores de textos do mesmo tamanho que são um quadro de letras: o
    /// programa os lê como linha e coluna, ou eles são feitos de sinais.
    fn letreiros_da_cena<'a>(
        &'a self,
        vm: &Vm,
        r: &'a Retrato,
        montao: &Montao<'a>,
        u: &mut UsosVistos,
    ) {
        let quadros: Vec<(u64, usize, usize)> = {
            let mut com_coluna: HashSet<u64> = HashSet::new();
            for (o, f) in self.chamadas(r, montao) {
                for base in &self.leituras.ponteiros.com_coluna {
                    if let Some(Visto::Ref(id)) = o.valor(f, base) {
                        com_coluna.insert(*id);
                    }
                }
            }
            let vetores = r.montao.iter().filter_map(|(id, c)| match &**c {
                Caixa::Vetor(xs) => Some((*id, xs)),
                _ => None,
            });
            vetores
                .filter_map(|(id, xs)| {
                    let (l, c) = quadro_de_letras(xs, com_coluna.contains(&id))?;
                    Some((id, l, c))
                })
                .collect()
        };
        if quadros.is_empty() {
            return;
        }
        let (usos, _) = self.usos.do_passo();
        for (id, l, c) in quadros {
            let mut x = Letreiro::default();
            if let Some(linhas) = u.casas.get(&id).map(|m| m.lidas.clone()) {
                let textos = self.linhas_de_letras(vm, r, montao, id);
                for uso in &usos {
                    let Uso::Letra { texto, casa } = uso else {
                        continue;
                    };
                    let da_linha = |k: &&usize| textos.get(**k).is_some_and(|t| t == texto);
                    if let Some(k) = linhas.iter().find(da_linha) {
                        if *casa < c && !x.lidas.contains(&(*k, *casa)) {
                            x.lidas.push((*k, *casa));
                        }
                    }
                }
            }
            x.passadas = visitadas(r, montao, l, c);
            u.cena.letreiros.insert(id, x);
        }
    }

    /// O endereço de cada linha do quadro `id`, pelo nome que o segura agora.
    fn linhas_de_letras(&self, vm: &Vm, r: &Retrato, montao: &Montao, id: u64) -> Vec<usize> {
        let nomes = r.quadros.last().into_iter().flat_map(|q| &q.variaveis);
        for (nome, v) in nomes.chain(&r.globais) {
            let direto = matches!(v, Visto::Ref(x) if *x == id);
            let campo = match v {
                Visto::Ref(x) if !direto => match montao.get(x) {
                    Some(Caixa::Objeto { campos, .. }) => campos
                        .iter()
                        .find(|(_, y)| matches!(y, Visto::Ref(y) if *y == id))
                        .map(|(n, _)| n.to_string()),
                    _ => None,
                },
                _ => None,
            };
            if !direto && campo.is_none() {
                continue;
            }
            let c = Caminho {
                raiz: nome.to_string(),
                campos: campo.into_iter().collect(),
            };
            if let Some(Valor::Vetor(xs)) = c.valor(vm) {
                let endereco = |x: &Valor| match x {
                    Valor::Texto(t) => Txt::endereco(t),
                    _ => 0,
                };
                return xs.borrow().iter().map(endereco).collect();
            }
        }
        Vec::new()
    }

    /// Nesta volta, a casa que saiu da janela já foi tirada da soma.
    fn descontou(&self, o: &Olhar, t: &Trecho) -> bool {
        let corpo = t.laco.map(|x| self.leituras.lacos[x].corpo);
        t.desconta
            .zip(o.linha)
            .is_some_and(|(s, l)| l.inicio > s.fim || corpo.is_some_and(|c| !super::dentro(l, c)))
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
                // a casa que sai da janela também está em uso, até ser descontada
                Some(k) if t.de == *k => de = ate - de + i64::from(self.descontou(o, t)),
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
        let este = *q.comecos.get(&l)?;
        let antes = self.leituras.continua.get(&l).into_iter().flatten();
        Some(
            antes
                .filter_map(|x| q.comecos.get(x).copied())
                .fold(este, u32::min),
        )
    }

    /// O começo da passada mais de dentro entre os acessos a uma estrutura.
    /// A que terminou nesta volta do laço de fora continua à vista; quando a
    /// volta seguinte começa, o que ela percorreu se apaga.
    /// Sem nenhuma, quem decide é a função inteira.
    fn passada(&self, k: usize, acessos: &[&Acesso]) -> Option<Option<u32>> {
        let q = &self.quadros[k];
        let lacos = &self.leituras.lacos;
        let aberto = |l: usize| q.lacos.iter().find(|(x, _)| *x == l).map(|(_, v)| *v);
        let das = || acessos.iter().filter_map(|a| a.passada);
        let deste = das()
            .filter(|&l| aberto(l).is_some())
            .max_by_key(|&l| (lacos[l].dentro_de.len(), self.comeco(k, l)));
        // os laços de dentro deste que já fecharam
        let desde = deste.and_then(aberto).unwrap_or(0);
        let de_dentro = || {
            das().filter(|&l| {
                aberto(l).is_none()
                    && deste.is_none_or(|x| lacos[l].dentro_de.contains(&x))
                    && lacos[l].dentro_de.iter().any(|&x| aberto(x).is_some())
                    && q.comecos.get(&l).is_some_and(|&c| c >= desde)
            })
        };
        let desta_volta = de_dentro()
            .filter(|&l| {
                let fora = lacos[l].dentro_de.iter().rfind(|&&x| aberto(x).is_some());
                fora.and_then(|x| q.voltas.get(x)) <= q.comecos.get(&l)
            })
            .max_by_key(|l| q.comecos.get(l));
        if desta_volta.is_none() && de_dentro().next().is_some() {
            return Some(None);
        }
        Some(self.comeco(k, desta_volta.or(deste)?))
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
            let vetores = |xs: &[Visto]| -> Vec<u64> {
                let eh = |i: &u64| matches!(montao.get(i), Some(Caixa::Vetor(_)));
                xs.iter()
                    .filter_map(|x| match x {
                        Visto::Ref(i) if eh(i) => Some(*i),
                        _ => None,
                    })
                    .collect()
            };
            // e, numa tabela de tabelas, as linhas de cada uma
            let mut linhas = vetores(xs);
            for i in linhas.clone().iter().take(MAXIMO_DE_OBJETOS) {
                if let Some(Caixa::Vetor(ys)) = montao.get(i) {
                    linhas.extend(vetores(ys));
                }
            }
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
                if matches!(a.tipo, Tipo::Campo | Tipo::Metodo { .. }) {
                    continue;
                }
                if let Some(id) = id_de(&o, &a.base) {
                    por_id.entry(id).or_default().push(a);
                }
            }
            for (id, acessos) in por_id {
                if let Some(desde) = self.passada(o.k, &acessos) {
                    marcar(id, desde.map(|v| (v, De::Chamada(o.k))));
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
            if matches!(a.tipo, Tipo::Campo | Tipo::Metodo { .. }) {
                continue;
            }
            if let Some(id) = id_de(&o, &a.base) {
                marcar(id, primeira(f).map(|v| (v, De::Todas)));
            }
        }
    }

    /// O que um `para cada` já percorreu de estruturas que a linha não lê casa
    /// por casa: os pares de um dicionário e as partes de `a.concatenar(b)`.
    fn voltas_da_cena<'a>(&'a self, r: &'a Retrato, montao: &Montao<'a>, u: &mut UsosVistos) {
        for (o, f) in self.chamadas(r, montao) {
            for (laco, desde) in self.quadros[o.k].lacos.iter().rev() {
                let Some(v) = self.leituras.voltas.iter().find(|v| v.laco == *laco) else {
                    continue;
                };
                if self.leituras.lacos[*laco].funcao != f || v.fontes == Fontes::Nenhuma {
                    continue;
                }
                let Some((onde, total)) = self.usos.lugar_da_volta(*desde, o.k + 1) else {
                    continue;
                };
                let itens = |c: &Caminho| match o.do_codigo(c)? {
                    Visto::Ref(id) => Some((*id, montao.get(id).copied()?)),
                    Visto::Simples { .. } => None,
                };
                let mut passou = |id: u64, casas: Vec<usize>| {
                    if !casas.is_empty() {
                        u.cena.passadas.entry(id).or_insert(casas);
                    }
                };
                match &v.fontes {
                    Fontes::Uma(c) => match itens(c) {
                        Some((id, Caixa::Dicionario(xs))) if xs.len() == total => {
                            u.cena.da_vez.entry(id).or_insert(onde);
                        }
                        Some((id, Caixa::Conjunto(xs) | Caixa::Vetor(xs))) if xs.len() == total => {
                            u.cena.da_vez.entry(id).or_insert(onde);
                        }
                        _ => {}
                    },
                    Fontes::AoContrario(c) => {
                        if let Some((id, Caixa::Vetor(xs))) = itens(c) {
                            if xs.len() == total {
                                passou(id, (total - 1 - onde..total).collect());
                            }
                        }
                    }
                    Fontes::Juntas(cs) => {
                        let partes: Option<Vec<(u64, usize)>> = cs
                            .iter()
                            .map(|c| match itens(c)? {
                                (id, Caixa::Vetor(xs)) => Some((id, xs.len())),
                                _ => None,
                            })
                            .collect();
                        let partes = partes.unwrap_or_default();
                        if partes.iter().map(|x| x.1).sum::<usize>() != total {
                            continue;
                        }
                        let mut antes = 0;
                        for (id, n) in partes {
                            passou(id, (0..n).take_while(|k| antes + k <= onde).collect());
                            antes += n;
                        }
                    }
                    Fontes::Nenhuma => {}
                }
            }
        }
    }

    /// `para cada x em d[k]` e `para cada x em g.vizinhos(k)`: o que a volta
    /// já percorreu do vetor que a estrutura guarda.
    fn dentro_da_cena(&self, numeracao: &Numeracao, montao: &Montao, u: &mut UsosVistos) {
        for q in &self.quadros {
            for (laco, desde) in &q.lacos {
                let l = &self.leituras;
                if !l
                    .voltas
                    .iter()
                    .any(|v| v.laco == *laco && v.chave.is_some())
                {
                    continue;
                }
                let Some((e, onde)) = self.usos.vetor_da_volta(*desde) else {
                    continue;
                };
                let Some(id) = numeracao.numero(e) else {
                    continue;
                };
                if matches!(montao.get(&id), Some(Caixa::Vetor(xs)) if onde < xs.len()) {
                    u.cena
                        .passadas
                        .entry(id)
                        .or_insert_with(|| (0..=onde).collect());
                }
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
            if matches!(a.tipo, Tipo::Campo | Tipo::Metodo { procura: false }) {
                continue;
            }
            let nome = a.base.nome();
            if let Some(x) = textos.iter_mut().find(|x| x.0 == nome) {
                x.2.push(a);
            } else if let Some(Valor::Texto(t)) = self.valor_de(vm, &a.base) {
                textos.push((nome, t, vec![a]));
            }
        }
        for v in l.voltas.iter().filter(|v| v.chave.is_none()) {
            let Some(base) = v.base.as_ref().filter(|_| l.lacos[v.laco].funcao == funcao) else {
                continue;
            };
            let nome = base.nome();
            if textos.iter().all(|x| x.0 != nome) {
                if let Some(Valor::Texto(t)) = self.valor_de(vm, base) {
                    textos.push((nome, t, Vec::new()));
                }
            }
        }
        // `isto.fonte`, lido com `isto.i`: aberto em qualquer método da classe
        let classe = match o.da_chamada("isto") {
            Some(Visto::Ref(id)) => match montao.get(id) {
                Some(Caixa::Objeto { classe, .. }) => Some(classe.clone()),
                _ => None,
            },
            _ => None,
        };
        for p in l.ponteiros.pontos.iter().filter(|p| p.eixo == 0) {
            let (Escopo::Classe(_), Escopo::Classe(c)) = (&p.var.escopo, &p.base.escopo) else {
                continue;
            };
            let base = Caminho {
                raiz: "isto".to_string(),
                campos: p.base.caminho.clone(),
            };
            let nome = base.nome();
            let desta = classe.as_ref().is_some_and(|x| l.vem_de(x, c));
            if desta && textos.iter().all(|x| x.0 != nome) {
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
            if let Some(desde) = self.passada(k, &acessos).flatten() {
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
                if sombra || !self.vive(&o, funcao, p) {
                    continue;
                }
                if let Some(v) = self.posicao(&o, funcao, &p.var) {
                    let nome = nome_de(&p.var);
                    if p.guardada {
                        x.guardados.push(nome.clone());
                    }
                    if !(p.sem_lugar && v < 0) && x.apontados.iter().all(|(n, _)| *n != nome) {
                        x.apontados.push((nome, v));
                    }
                }
            }
            // `t[i - 1]`: a conta aponta para a letra que ela dá
            for r in l.ponteiros.rotulos.iter().filter(|r| r.funcao == funcao) {
                let quantos = x.apontados.len();
                if quantos >= MAXIMO_DE_ROTULOS + 2 || r.eixo != 0 || !eh_ele(&r.base) {
                    continue;
                }
                let conta = r.conta.as_ref().filter(|_| self.em_uso(&o, r));
                let Some(v) = conta.and_then(|c| self.fazer(&o, funcao, c)) else {
                    continue;
                };
                let ja = x.apontados.iter().any(|(n, _)| **n == *r.texto);
                if !ja && v >= 0 && (v as usize) < total {
                    x.apontados.push((Txt::from(r.texto.as_str()), v));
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
            // `para c em t.minusculo()`: as mesmas letras, uma por uma
            for (y, desde) in self.quadros[k].lacos.iter().rev() {
                let v = l.voltas.iter().find(|v| v.laco == *y);
                let dele = |c: &Caminho| c.nome() == x.nome;
                let Some(v) = v.filter(|v| matches!(&v.fontes, Fontes::Uma(c) if dele(c))) else {
                    continue;
                };
                let Some((onde, n)) = self.usos.lugar_da_volta(*desde, k + 1) else {
                    continue;
                };
                let nome = v.nomes.last().map(|(_, n)| n.as_str());
                let ja = |c: &str| x.apontados.iter().any(|(n, _)| **n == *c);
                if let Some(c) = nome.filter(|c| n == total && !ja(c)) {
                    x.apontados.push((Txt::from(c), onde as i64));
                    if x.marcas.passadas.is_empty() {
                        x.marcas.passadas = (0..=onde).collect();
                    }
                }
            }
            let trechos = l.ponteiros.trechos.iter();
            let dela = trechos.filter(|t| t.funcao == funcao && t.eixo == 0 && eh_ele(&t.base));
            x.trecho = self
                .juntar(&o, funcao, dela)
                .and_then(|t| dentro_de(t, total));
            // quem chamou lê o mesmo texto: as posições dele continuam ali
            let texto = o.do_codigo(&Caminho {
                raiz: x.nome.clone(),
                campos: Vec::new(),
            });
            for (de, f) in self.chamadas(r, montao).skip(1) {
                let Some(texto) = texto.filter(|_| f != funcao) else {
                    break;
                };
                let o_mesmo = |base: &Lugar| de.valor(f, base) == Some(texto);
                let mut algum = false;
                for p in &l.ponteiros.pontos {
                    if p.eixo != 0 || p.fraca || p.guardada || !o_mesmo(&p.base) {
                        continue;
                    }
                    let nome = nome_de(&p.var);
                    let v = self.posicao(&de, f, &p.var);
                    let livre = o.da_chamada(&nome).is_none();
                    if let Some(v) = v.filter(|v| livre && *v >= 0) {
                        if x.apontados.iter().all(|(n, _)| *n != nome) {
                            x.apontados.push((nome.clone(), v));
                            x.longe.push(nome);
                            algum = true;
                        }
                    }
                }
                if algum {
                    let trechos = l.ponteiros.trechos.iter();
                    let dele = trechos.filter(|t| t.funcao == f && t.eixo == 0 && o_mesmo(&t.base));
                    let t = self.juntar(&de, f, dele).and_then(|t| dentro_de(t, total));
                    x.trecho = x.trecho.or(t);
                    break;
                }
            }
            u.cena.letras.push(x);
        }
    }
}

/// Alguma variável da conta tem o nome de uma da chamada de cima.
fn escondida(topo: &Olhar, c: &Conta) -> bool {
    let sombra = |l: &Lugar| {
        !matches!(l.escopo, Escopo::Classe(_)) && topo.da_chamada(&l.caminho[0]).is_some()
    };
    match c {
        Conta::Numero(_) => false,
        Conta::Var(l) | Conta::Tamanho(l) => sombra(l),
        Conta::Casa(l, i) => sombra(l) || escondida(topo, i),
        Conta::Faz(_, a, b) => escondida(topo, a) || escondida(topo, b),
    }
}

/// As linhas e colunas de um vetor de textos do mesmo tamanho. Sem uma leitura
/// por linha e coluna, só quando metade das letras é sinal: `"#..#"`.
fn quadro_de_letras(xs: &[Visto], com_coluna: bool) -> Option<(usize, usize)> {
    let (max_l, max_c) = MAXIMO_DO_LETREIRO;
    if xs.len() < 2 || xs.len() > max_l {
        return None;
    }
    let mut tamanho = None;
    let (mut sinais, mut todas) = (0, 0);
    for x in xs {
        let Visto::Simples { texto, tipo } = x else {
            return None;
        };
        let t = texto.strip_prefix('"')?.strip_suffix('"')?;
        if *tipo != "texto" || t.contains('\\') {
            return None;
        }
        let n = letras(t);
        if *tamanho.get_or_insert(n) != n || n < 2 || n > max_c {
            return None;
        }
        todas += t.chars().count();
        // `(0,1)` e `10:30` são escrita, e não desenho
        let sinal = |c: &char| !c.is_alphanumeric() && !"(),:;[]{}'".contains(*c);
        sinais += t.chars().filter(sinal).count();
    }
    let n = tamanho?;
    (com_coluna || n >= 3 && sinais * 2 >= todas).then_some((xs.len(), n))
}

/// As casas de um quadro de `l` por `c` que uma tabela do mesmo tamanho, ou um
/// conjunto de posições, diz que já foram visitadas.
fn visitadas(r: &Retrato, montao: &Montao, l: usize, c: usize) -> Vec<(usize, usize)> {
    let sim = |x: &Visto| matches!(x, Visto::Simples { texto, .. } if texto == "verdadeiro");
    let logico = |x: &Visto| matches!(x, Visto::Simples { tipo, .. } if *tipo == "lógico");
    for (_, caixa) in &r.montao {
        let mut v = Vec::new();
        match &**caixa {
            // uma tabela de `verdadeiro` e `falso`
            Caixa::Vetor(xs) if xs.len() == l && xs.iter().all(|x| matches!(x, Visto::Ref(_))) => {
                for (i, x) in xs.iter().enumerate() {
                    let Visto::Ref(id) = x else { continue };
                    let Some(Caixa::Vetor(ys)) = montao.get(id) else {
                        continue;
                    };
                    if ys.len() == c && ys.iter().all(logico) {
                        v.extend((0..c).filter(|&k| sim(&ys[k])).map(|k| (i, k)));
                    }
                }
            }
            // a mesma tabela numa fileira só
            Caixa::Vetor(xs) if xs.len() == l * c && xs.iter().all(logico) => {
                v.extend((0..l * c).filter(|&k| sim(&xs[k])).map(|k| (k / c, k % c)));
            }
            _ => continue,
        }
        if !v.is_empty() {
            return v;
        }
    }
    Vec::new()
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
