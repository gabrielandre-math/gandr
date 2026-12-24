// O passo em palavras, para os cartões de objetos: "Criou Pessoa", "saldo
// passou de 100 para 80", "amiga agora guarda Pessoa "Bia"". Sai das peças do
// desenho, comparadas com as do passo anterior: a chave de cada casa diz o
// objeto e o campo (`o12.saldo`, `o12.notas[2]`).
interface Peca {
  tipo: string;
  chave?: string;
  texto?: string;
  uso?: string;
  papel?: string;
}

/** As formas desenhadas como cartões. */
export const DE_CARTOES = new Set(['objeto', 'registro', 'enumeração', 'função', 'resposta', 'correspondência', 'arquivo', 'cronômetro', 'clienteHttp', 'conexão', 'servidor']);

const numero = (t: string) => /^-?[\d.]+(e[+-]?\d+)?$/i.test(t);
const lista = (xs: string[]) => (xs.length < 2 ? xs.join('') : `${xs.slice(0, -1).join(', ')} e ${xs[xs.length - 1]}`);
/** Só o verbo ganha maiúscula: `saldo passou de 100 para 80` começa com o nome que o aluno escreveu. */
const maiuscula = (s: string) => (/^(criou|recebeu|saiu|entrou|leu|comparou|seguiu|pegou) /.test(s) ? s[0].toUpperCase() + s.slice(1) : s);

function ler(d: any) {
  const casas = new Map<string, Peca>();
  const ligas = new Map<string, Peca>();
  const titulos = new Map<string, string>();
  for (const p of (d?.cena?.pecas || []) as Peca[]) {
    if (!p.chave) continue;
    if (p.tipo === 'linha' && p.chave.includes('>')) {
      const [de, para] = p.chave.split('>');
      ligas.set(de, { ...p, texto: para });
    } else if (p.chave.endsWith('.titulo')) titulos.set(p.chave.slice(0, -7), p.texto || '');
    else if (p.tipo === 'caixa' && p.papel !== 'ponteiro' && /^o\d+\./.test(p.chave)) casas.set(p.chave, p);
  }
  return { casas, ligas, titulos, nomes: new Map<string, string>((d?.apontam || []).map(([n, k]: [string, string]) => [k.replace(/\.moldura$/, ''), n])) };
}

export function fraseDosCartoes(d: any, antes: any | null, comparou: boolean, criada: boolean): string {
  const agora = ler(d);
  const velho = antes ? ler(antes) : null;
  const objeto = (chave: string) => chave.match(/^o\d+/)?.[0] || '';
  // com mais de um cartão, o campo leva o nome de quem ele é
  const varios = agora.titulos.size > 1;
  const campo = (chave: string) => {
    const nome = chave.replace(/^o\d+\./, '').replace(/^guarda /, '').replace(/\.chave$/, '');
    if (!varios) return nome;
    const dono = agora.nomes.get(objeto(chave)) || agora.titulos.get(objeto(chave));
    return dono ? `${dono}.${nome}` : nome;
  };
  const quem = (o: string) => agora.nomes.get(o) || agora.titulos.get(o) || '';
  if (d.forma === 'função' && criada) return 'Função guardada neste passo.';
  if (criada && !varios) return `Criou ${agora.titulos.values().next().value || 'o objeto'}.`;
  const frases: string[] = [];
  if (velho) {
    const novos = [...agora.titulos.keys()].filter((o) => !velho.titulos.has(o));
    if (novos.length) frases.push(novos.length > 3 ? `criou ${novos.length} objetos` : `criou ${novos.map((o) => agora.titulos.get(o)).join(', ')}`);
    const daqui = (chave: string) => !novos.includes(objeto(chave));
    for (const [k, l] of agora.ligas) {
      if (daqui(k) && velho.ligas.get(k)?.texto !== l.texto) frases.push(`${campo(k)} agora aponta para ${quem(l.texto!)}`);
    }
    for (const [k, p] of agora.casas) {
      if (!daqui(k) || k.endsWith('.chave')) continue;
      const v = velho.casas.get(k);
      if (!v) {
        if (velho.ligas.has(k)) frases.push(`${campo(k)} ficou ${p.texto}`);
        else if (/\]$/.test(k)) frases.push(`${campo(k)} recebeu ${p.texto}`);
      } else if (v.texto !== p.texto) {
        const conta = numero(v.texto || '') && numero(p.texto || '');
        frases.push(v.papel === 'livre' ? `${campo(k)} recebeu ${p.texto}` : `${campo(k)} ${conta ? 'passou' : 'foi'} de ${v.texto} para ${p.texto}`);
      }
    }
    if (!frases.length) {
      const sairam = [...velho.casas].filter(([k]) => /\]$/.test(k) && agora.titulos.has(objeto(k)) && !agora.casas.has(k));
      if (sairam.length && sairam.length <= 3) frases.push(`saiu ${sairam.map(([, p]) => p.texto).join(', ')}`);
    }
  }
  if (!frases.length) {
    const lidas = [...agora.casas].filter(([k, p]) => p.uso === 'lida' && p.texto && !k.endsWith('.chave'));
    const verbo = comparou ? 'comparou' : 'leu';
    if (lidas.length === 1) frases.push(`${verbo} ${campo(lidas[0][0])}, que vale ${lidas[0][1].texto}`);
    else if (lidas.length && lidas.length <= 3) frases.push(`${verbo} ${lista(lidas.map(([k]) => campo(k)))}: ${lista(lidas.map(([, p]) => p.texto!))}`);
    const seguidas = [...agora.ligas].filter(([, l]) => l.uso === 'lida');
    if (!lidas.length && seguidas.length === 1) frases.push(`seguiu ${campo(seguidas[0][0])} até ${quem(seguidas[0][1].texto!)}`);
  }
  if (frases.length > 3) return `${maiuscula(frases.slice(0, 2).join('; '))}; e mais ${frases.length - 2} mudanças.`;
  return frases.length ? `${maiuscula(frases.join('; '))}.` : '';
}

/** O vetor de objetos de classes diferentes: `Pegou formas[1], que é Retangulo`, `formas[0].raio passou de 2 para 3`. */
export function fraseDaFila(d: any, antes: any | null, criada: boolean): string {
  if (criada) return 'Criada neste passo.';
  const nome = d.nomes?.[0] ?? 'vetor';
  const pecas: Peca[] = d.cena?.pecas || [];
  const velhas = new Map(((antes?.cena?.pecas || []) as Peca[]).map((p) => [p.chave, p]));
  const lugar = (chave: string) => chave.match(/@(\d+)/)?.[1] ?? '';
  const titulo = (i: string) => pecas.find((p) => p.chave?.endsWith(`@${i}.titulo`))?.texto || '';
  const frases: string[] = [];
  for (const p of pecas) {
    const m = p.chave?.match(/@(\d+)\.(.+)$/);
    const v = velhas.get(p.chave);
    if (p.tipo !== 'caixa' || !m || !v || v.texto === p.texto) continue;
    const conta = numero(v.texto || '') && numero(p.texto || '');
    frases.push(`${nome}[${m[1]}].${m[2]} ${conta ? 'passou' : 'foi'} de ${v.texto} para ${p.texto}`);
  }
  const quantos = (x: any) => ((x?.cena?.pecas || []) as Peca[]).filter((p) => p.tipo === 'moldura').length;
  const dif = antes ? quantos(d) - quantos(antes) : 0;
  if (!frases.length && dif) frases.push(dif > 0 ? `entrou ${dif === 1 ? titulo(String(quantos(d) - 1)) : `${dif} itens`}` : `saiu ${dif === -1 ? 'um item' : `${-dif} itens`}`);
  if (!frases.length) {
    const lidas = pecas.filter((p) => p.tipo === 'moldura' && p.uso === 'lida').map((p) => lugar(p.chave || ''));
    if (lidas.length && lidas.length <= 3) frases.push(`pegou ${lista(lidas.map((i) => `${nome}[${i}], que é ${titulo(i)}`))}`);
    const campos = pecas.filter((p) => p.tipo === 'caixa' && p.uso === 'lida' && /@\d+\./.test(p.chave || ''));
    if (!lidas.length && campos.length && campos.length <= 3) frases.push(`leu ${lista(campos.map((p) => `${nome}[${lugar(p.chave!)}].${p.chave!.replace(/^.*?@\d+\./, '')}`))}: ${lista(campos.map((p) => p.texto!))}`);
  }
  return frases.length ? `${maiuscula(frases.slice(0, 2).join('; '))}.` : '';
}
