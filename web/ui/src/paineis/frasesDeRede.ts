// O passo em palavras para grafo, tabela hash, união e busca, dicionário e
// conjunto: "Visitou C", "Olhou a ligação de A para D, peso 3", "7 caiu no
// balde 2, que já tinha 12", "3 e 1 agora estão no mesmo grupo". Sai das
// marcas que o núcleo põe nas peças e do desenho do passo anterior.
import { ehRef, mesmoValor, resumo as emPoucas, type DesenhoDeGrade, type Dizer, type Montao, type Valor } from './usosDaGrade';

interface Peca {
  tipo: string;
  chave?: string;
  texto?: string;
  uso?: string;
  papel?: string;
  seta?: boolean;
  x?: number;
  y?: number;
}

const juntar = (xs: string[]) => (xs.length > 1 ? `${xs.slice(0, -1).join(', ')} e ${xs[xs.length - 1]}` : xs[0] || '');
const frase = (partes: string[]) =>
  partes
    .filter(Boolean)
    .slice(0, 2)
    .map((p) => `${p[0].toUpperCase()}${p.slice(1)}.`)
    .join(' ');
const pecasDe = (d: any): Peca[] => d?.cena?.pecas || [];
/** Um, dois ou três nomes; mais que isso, a conta. */
const poucos = (xs: string[], muitos: string) => (xs.length > 3 ? `${xs.length} ${muitos}` : juntar(xs));

/** A frase das formas daqui; nulo nas outras. */
export function fraseDeRede(d: any, antes: any | null, criada: boolean, emGrade = false): string | null {
  if (d.forma === 'grafo') return doGrafo(d, antes, criada, emGrade);
  if (d.forma === 'tabela_hash') return criada ? 'Criada neste passo.' : daTabela(d, antes);
  if (d.forma === 'união_busca' || d.forma === 'floresta') return criada ? 'Criada neste passo.' : daFloresta(d, antes);
  return null;
}

// ----- grafo -----

interface Aresta {
  chave: string;
  de: string;
  para: string;
  uso?: string;
  seta?: boolean;
  peso?: string;
}

function lerGrafo(d: any) {
  const pecas = pecasDe(d);
  const nos = new Map<string, Peca>();
  for (const p of pecas) if ((p.tipo === 'circulo' || p.tipo === 'caixa') && p.papel !== 'etiqueta' && p.chave) nos.set(p.chave, p);
  const pesos = new Map<string, string>();
  for (const p of pecas) if (p.papel === 'etiqueta' && p.chave) pesos.set(p.chave.replace(/\.w$/, ''), p.texto || '');
  const arestas = new Map<string, Aresta>();
  for (const p of pecas) {
    if (p.tipo !== 'linha' || !p.chave) continue;
    // o texto de um vértice também pode ter um `>`
    for (let i = p.chave.indexOf('>'); i > 0; i = p.chave.indexOf('>', i + 1)) {
      const [de, para] = [p.chave.slice(0, i), p.chave.slice(i + 1)];
      if (nos.has(de) && nos.has(para)) {
        arestas.set(p.chave, { chave: p.chave, de, para, uso: p.uso, seta: p.seta, peso: pesos.get(p.chave) });
        break;
      }
    }
  }
  return { nos, arestas, nomes: new Map<string, string>(d?.apontam || []) };
}

function doGrafo(d: any, antes: any | null, criada: boolean, emGrade: boolean): string {
  const agora = lerGrafo(d);
  if (criada) {
    const [v, a] = [agora.nos.size, agora.arestas.size];
    return v ? `Criado com ${v} ${v === 1 ? 'vértice' : 'vértices'} e ${a} ${a === 1 ? 'ligação' : 'ligações'}.` : 'Criado neste passo.';
  }
  const velho = antes ? lerGrafo(antes) : null;
  const nome = (k: string) => agora.nos.get(k)?.texto || velho?.nos.get(k)?.texto || '';
  const dizer = (a: Aresta) => (a.seta ? `${nome(a.de)} para ${nome(a.para)}` : `${nome(a.de)} com ${nome(a.para)}`);
  const comPeso = (a: Aresta) => (a.peso ? `, peso ${a.peso}` : '');
  const partes: string[] = [];
  if (velho) {
    const entraram = [...agora.nos.keys()].filter((k) => !velho.nos.has(k));
    const novas = [...agora.arestas.values()].filter((a) => !velho.arestas.has(a.chave));
    const sairam = [...velho.nos.keys()].filter((k) => !agora.nos.has(k));
    const desfeitas = [...velho.arestas.values()].filter((a) => !agora.arestas.has(a.chave));
    // um grafo grande mostra outro trecho: nada entrou nem saiu
    const outroTrecho = entraram.length > 3 && sairam.length > 3;
    if (!outroTrecho) {
      if (novas.length === 1) partes.push(`entrou a ligação de ${dizer(novas[0])}${comPeso(novas[0])}`);
      else if (novas.length) partes.push(novas.length > 2 ? `entraram ${novas.length} ligações` : `entraram as ligações de ${juntar(novas.map(dizer))}`);
      const sos = entraram.filter((k) => !novas.some((a) => a.de === k || a.para === k));
      if (sos.length) partes.push(`${sos.length > 1 ? 'entraram' : 'entrou'} ${poucos(sos.map(nome), 'vértices')}`);
      if (sairam.length) partes.push(`${sairam.length > 1 ? 'saíram' : 'saiu'} ${poucos(sairam.map(nome), 'vértices')}`);
      else if (desfeitas.length) partes.push(desfeitas.length > 2 ? `saíram ${desfeitas.length} ligações` : `desfez a ligação de ${juntar(desfeitas.map(dizer))}`);
      for (const a of agora.arestas.values()) {
        const v = velho.arestas.get(a.chave);
        if (v && v.peso !== a.peso && a.peso && partes.length < 2) partes.push(`a ligação de ${dizer(a)} agora tem peso ${a.peso}`);
      }
    }
    if (partes.length) return frase(partes);
  }
  const usoAntes = (k: string) => velho?.nos.get(k)?.uso || '';
  const visitados = [...agora.nos].filter(([k, p]) => p.uso === 'lida' && usoAntes(k) !== 'lida');
  const olhadas = [...agora.arestas.values()].filter((a) => a.uso === 'lida' && velho?.arestas.get(a.chave)?.uso !== 'lida');
  if (visitados.length === 1) {
    const [k] = visitados[0];
    if (!usoAntes(k)) partes.push(`visitou ${nome(k)}`);
    else if (!olhadas.length) partes.push(`voltou a ${nome(k)}`);
  }
  if (olhadas.length === 1) {
    const a = olhadas[0];
    // sem direção, quem olha é o vértice aceso
    const daPonta = !a.seta && agora.nos.get(a.para)?.uso === 'lida' && agora.nos.get(a.de)?.uso !== 'lida';
    const [de, para] = daPonta ? [a.para, a.de] : [a.de, a.para];
    // a ligação já olhada, de um vértice que não estava em uso: uma chamada
    // terminou e o programa está de volta ao laço dele
    if (!emGrade && usoAntes(de) === 'passada' && velho?.arestas.get(a.chave)?.uso === 'passada') partes.push(`voltou a ${nome(de)}`);
    else partes.push(`olhou a ligação de ${nome(de)} para ${nome(para)}${comPeso(a)}`);
  } else if (olhadas.length) {
    partes.push(`olhou ${olhadas.length} ligações`);
  }
  if (!partes.length && velho) {
    const mudaram = [...agora.nomes].filter(([v, k]) => velho.nomes.get(v) !== k && agora.nos.has(k));
    // várias aparecendo juntas são as da função para onde o programa voltou
    const deVolta = mudaram.length > 1 && mudaram.every(([v]) => !velho.nomes.has(v));
    // o nome da variável fica como está no código, sem maiúscula
    if (!deVolta && mudaram.length) return `${mudaram.slice(0, 2).map(([v, k]) => `${v} agora é ${nome(k)}`).join('; ')}.`;
  }
  return frase(partes);
}

// ----- tabela hash -----

function lerTabela(d: any) {
  const pecas = pecasDe(d);
  const baldes = new Map<string, Peca>();
  for (const p of pecas) if (p.tipo === 'caixa' && /^b\d+$/.test(p.chave || '')) baldes.set(p.chave!.slice(1), p);
  const aberta = String(d?.porque || '').startsWith('uma entrada');
  const notas = new Map<string, string>();
  for (const p of pecas) if (/^b\d+\.nota$/.test(p.chave || '')) notas.set(p.chave!.slice(1, -5), p.texto || '');
  const entradas = new Map<string, { texto: string; balde: string; uso?: string }>();
  for (const p of pecas) {
    if (p.tipo !== 'caixa' || !p.texto || !p.chave || /^b\d+$/.test(p.chave)) continue;
    const dono = [...baldes].find(([, b]) => b.y === p.y && (!aberta || b.x === p.x));
    // na tabela aberta a entrada cobre a casa: o que se usou foi ela
    if (dono && aberta && p.uso) baldes.set(dono[0], { ...dono[1], uso: p.uso });
    if (dono) entradas.set(p.chave, { texto: p.texto, balde: dono[0], uso: p.uso });
  }
  return { baldes, entradas, notas, aberta, nomes: new Map<string, string>(d?.apontam || []) };
}

function daTabela(d: any, antes: any | null): string {
  const agora = lerTabela(d);
  const velho = antes ? lerTabela(antes) : null;
  // o vetor de listas em que a conta não é a de um espalhamento (uma lista por linha da matriz) tem posições, e não baldes
  const [casa, na, da, casas, vazio] = agora.aberta ? ['a casa', 'na casa', 'da casa', 'casas', 'vazia'] : d.semResto ? ['a posição', 'na posição', 'da posição', 'posições', 'vazia'] : ['o balde', 'no balde', 'do balde', 'baldes', 'vazio'];
  const dentro = (t: typeof agora, b: string) => [...t.entradas.values()].filter((e) => e.balde === b).map((e) => e.texto);
  if (velho) {
    const [n, eram] = [agora.baldes.size, velho.baldes.size];
    if (eram && n !== eram && !agora.entradas.size) return `Agora são ${n} ${casas}, ${vazio === 'vazia' ? 'todas vazias' : 'todos vazios'}.`;
    if (eram && n !== eram) return `A tabela foi de ${eram} para ${n} ${casas}, e as entradas foram distribuídas de novo.`;
    const novas = [...agora.entradas].filter(([k]) => !velho.entradas.has(k)).map(([, e]) => e);
    const sairam = [...velho.entradas].filter(([k]) => !agora.entradas.has(k)).map(([, e]) => e);
    if (novas.length === 1 && sairam.length === 1 && novas[0].balde === sairam[0].balde) return `${sairam[0].texto} virou ${novas[0].texto} ${na} ${novas[0].balde}.`;
    if (novas.length === 1) {
      const e = novas[0];
      const primeira = [...agora.notas].find(([, t]) => t.includes('1ª'))?.[0];
      if (agora.aberta) return primeira && primeira !== e.balde ? `${e.texto} foi para a casa ${e.balde}: a ${primeira} já estava ocupada.` : `${e.texto} entrou na casa ${e.balde}.`;
      const la = dentro(velho, e.balde);
      return `${e.texto} entrou ${na} ${e.balde}, que ${la.length ? `já tinha ${poucos(la, 'entradas')}` : `estava ${vazio}`}.`;
    }
    if (novas.length) return `Entraram ${novas.length} entradas.`;
    if (sairam.length) return sairam.length > 2 ? `Saíram ${sairam.length} entradas.` : `Saiu ${juntar(sairam.map((e) => `${e.texto} ${da} ${e.balde}`))}.`;
  }
  const lidos = [...agora.baldes].filter(([, p]) => p.uso === 'lida').map(([k]) => k);
  if (agora.aberta && lidos.length > 1) {
    const vez = (k: string) => Number(agora.notas.get(k)?.match(/\d+/)?.[0] ?? 99);
    const ordem = lidos.sort((a, b) => vez(a) - vez(b));
    return `Procurou nas casas ${poucos(ordem, 'casas')}.`.replace(/casas (\d+) casas/, '$1 casas');
  }
  const olhadas = [...agora.entradas.values()].filter((e) => e.uso === 'lida');
  if (lidos.length === 1) {
    const la = dentro(agora, lidos[0]);
    const jaEstava = velho?.baldes.get(lidos[0])?.uso === 'lida';
    if (olhadas.length && jaEstava && !agora.aberta) return `Comparou com ${poucos(olhadas.map((e) => e.texto), 'entradas')}.`;
    if (olhadas.length && !agora.aberta) return `Olhou ${casa} ${lidos[0]} e comparou com ${poucos(olhadas.map((e) => e.texto), 'entradas')}.`;
    return `Olhou ${casa} ${lidos[0]}, ${la.length ? `que tem ${poucos(la, 'entradas')}` : vazio}.`;
  }
  if (olhadas.length) return `Comparou com ${poucos(olhadas.map((e) => e.texto), 'entradas')}.`;
  if (lidos.length) return `Passou por ${lidos.length} ${casas}.`;
  if (velho) for (const [v, k] of agora.nomes) if (velho.nomes.get(v) !== k) return `${v} aponta para ${casa} ${k.slice(1)}.`;
  return '';
}

// ----- união e busca -----

function daFloresta(d: any, antes: any | null): string {
  const ler = (x: any) => new Map(pecasDe(x).filter((p) => /^up\d+$/.test(p.chave || '')).map((p) => [p.chave!.slice(2), p]));
  const pais = ler(d);
  const velhos = antes ? ler(antes) : new Map<string, Peca>();
  const raiz = (k: string, m: Map<string, Peca>) => {
    const p = m.get(k)?.texto;
    return p === undefined || p === k || p.startsWith('-');
  };
  const chegar = (k: string) => {
    let x = k;
    for (let i = 0; i < pais.size && !raiz(x, pais); i++) x = pais.get(x)!.texto!;
    return x;
  };
  const mudaram = [...pais].filter(([k, p]) => velhos.has(k) && velhos.get(k)!.texto !== p.texto);
  if (velhos.size && pais.size > velhos.size) return pais.size - velhos.size === 1 ? `Entrou ${[...pais.keys()].pop()}, em um grupo só dele.` : `Entraram ${pais.size - velhos.size} itens, cada um em um grupo.`;
  const partes: string[] = [];
  for (const [k, p] of mudaram.filter(([k]) => raiz(k, velhos) && !raiz(k, pais)).slice(0, 2)) partes.push(`${k} e ${p.texto} agora estão no mesmo grupo: ${k} aponta para ${p.texto}`);
  const encurtaram = mudaram.filter(([k]) => !raiz(k, velhos)).map(([k]) => k);
  if (encurtaram.length) partes.push(encurtaram.length > 3 ? `${encurtaram.length} itens agora apontam direto para a raiz` : `${juntar(encurtaram)} ${encurtaram.length > 1 ? 'agora apontam' : 'agora aponta'} para ${pais.get(encurtaram[0])!.texto}`);
  if (partes.length) return frase(partes);
  const lidos = [...pais].filter(([, p]) => p.uso === 'lida').map(([k]) => k);
  if (lidos.length === 1) return raiz(lidos[0], pais) ? `${lidos[0]} é a raiz do grupo.` : `Olhou o pai de ${lidos[0]}: ${pais.get(lidos[0])!.texto}.`;
  if (lidos.length) {
    // de onde cada subida começou: ninguém entre os lidos aponta para lá
    const comecos = lidos.filter((k) => !lidos.some((x) => x !== k && pais.get(x)!.texto === k));
    return frase(comecos.slice(0, 2).map((k) => (raiz(k, pais) ? `${k} já é uma raiz` : `subiu de ${k} até a raiz ${chegar(k)}`)));
  }
  return '';
}

// ----- dicionário e conjunto -----

/** A frase de um dicionário ou conjunto; vazia quando a de sempre serve. */
export function fraseDeChaves(d: DesenhoDeGrade, montao: Montao, antes: Montao | null, naCena = false, resumo: Dizer = emPoucas): string {
  const nome = d.nomes[0];
  const [em, dela] = nome ? [` em ${nome}`, ` de ${nome}`] : ['', ''];
  const obj = montao[String(d.id)];
  const velho = antes?.[String(d.id)];
  if (!obj) return '';
  const chaves = (o: any): Valor[] => (o?.entradas ? o.entradas.map(([k]: [Valor, Valor]) => k) : o?.itens || []);
  const dic = !!obj.entradas;
  const tinha = (k: Valor) => !velho || chaves(velho).some((x) => mesmoValor(x, k));
  const escritas = d.marcas.escritas.flatMap(([de, ate]) => Array.from({ length: Math.min(ate - de + 1, 4) }, (_, i) => de + i));
  if (velho) {
    const agora = new Set(chaves(obj).map((k) => resumo(k, montao)));
    const sairam = chaves(velho).map((k) => resumo(k, antes!)).filter((t) => !agora.has(t));
    if (sairam.length && naCena) return `Remove ${poucos(sairam, 'itens')}${dela}${agora.size ? '' : nome ? `, e ${nome} fica vazio` : ', que fica vazio'}.`;
    if (sairam.length) return agora.size ? `${sairam.length > 1 ? 'Saíram' : 'Saiu'} ${poucos(sairam, 'itens')}.` : `Ficou vazio: ${sairam.length > 1 ? 'saíram' : 'saiu'} ${poucos(sairam, 'itens')}.`;
  }
  if (escritas.length === 1) {
    const [k, v] = dic ? obj.entradas[escritas[0]] : [obj.itens[escritas[0]], null];
    const t = resumo(k, montao);
    if (naCena && !tinha(k)) return dic ? `Adiciona a chave ${t}${em}, com ${ehRef(v) ? '' : 'o valor '}${valorEmPalavras(v, montao, resumo)}.` : `Adiciona ${t}${em}.`;
    if (!tinha(k)) return dic ? `Entrou a chave ${t}, com ${valorEmPalavras(v, montao, resumo)}.` : `Entrou ${t}.`;
    if (!dic) return naCena && nome ? `${t} já estava${em}, então nada muda.` : `${t} já estava aqui, então nada mudou.`;
    return '';
  }
  // um valor de dentro cresceu: `turmas["A"].adicionar(x)`
  if (dic && velho && antes) {
    for (const [k, v] of obj.entradas as [Valor, Valor][]) {
      if (!ehRef(v)) continue;
      const [novo, era] = [montao[String(v.ref)]?.itens, antes[String(v.ref)]?.itens];
      if (!novo || !era || novo.length === era.length) continue;
      const mudou = novo.length > era.length ? novo.slice(era.length) : era.slice(novo.length);
      const quem = poucos(mudou.map((x: Valor) => resumo(x, novo.length > era.length ? montao : antes)), 'itens');
      if (naCena) return `${novo.length > era.length ? 'Adiciona' : 'Remove'} ${quem} ${novo.length > era.length ? 'em' : 'de'} ${nome}[${resumo(k, montao)}].`;
      return novo.length > era.length ? `${nome}[${resumo(k, montao)}] ganhou ${quem}.` : `Saiu um item de ${nome}[${resumo(k, montao)}].`;
    }
  }
  const faltam = d.faltam || [];
  if (faltam.length && !escritas.length) return `Procurou ${poucos(faltam, 'chaves')}, que não está aqui.`.replace(/, que não está aqui/, faltam.length > 1 ? ', que não estão aqui' : ', que não está aqui');
  const lidas = d.marcas.lidas.flatMap(([de, ate]) => Array.from({ length: Math.min(ate - de + 1, 4) }, (_, i) => de + i));
  if (!escritas.length && !dic && lidas.length === 1) return `Procurou ${resumo(obj.itens[lidas[0]], montao)}, que já está aqui.`;
  return '';
}

function valorEmPalavras(v: Valor, montao: Montao, resumo: Dizer): string {
  if (!ehRef(v)) return resumo(v, montao);
  const o = montao[String(v.ref)];
  const xs = o?.itens || o?.entradas;
  if (xs && !xs.length) return `${o.tipo === 'vetor' ? 'um vetor' : 'uma coleção'} ${o.tipo === 'vetor' ? 'vazio' : 'vazia'}`;
  return resumo(v, montao);
}
