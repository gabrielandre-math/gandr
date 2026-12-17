#!/usr/bin/env node
// Gera gramatica/gandr.ebnf, a gramática formal completa do Gandr, a partir da
// gramática tree-sitter (editores/tree-sitter-gandr/src/grammar.json), que é
// conferida contra o corpus de conformidade/ a cada mudança da linguagem.
//
// Cada regra do tree-sitter vira uma regra EBNF (ISO 14977): SEQ vira
// sequência, CHOICE vira alternativas (com BLANK, [ opcional ]), REPEAT vira
// { repetição } e PATTERN vira uma sequência especial ? /regex/ ?. Regras
// escondidas (_expressao) perdem o sublinhado. A precedência de cada
// alternativa das expressões entra como comentário, com o nome do nível.
//
// Uso, na raiz do repositório:
//   node editores/gerar-ebnf.js            escreve gramatica/gandr.ebnf
//   node editores/gerar-ebnf.js --conferir  só confere (falha se houver diferença)

'use strict';

const fs = require('fs');
const path = require('path');

const RAIZ = path.join(__dirname, '..');
const TS = path.join(__dirname, 'tree-sitter-gandr');
const SAIDA = path.join(RAIZ, 'gramatica', 'gandr.ebnf');
const LARGURA = 100;

const g = JSON.parse(fs.readFileSync(path.join(TS, 'src', 'grammar.json'), 'utf8'));

// Nomes dos níveis de precedência, lidos do objeto PREC de grammar.js.
const fonteJs = fs.readFileSync(path.join(TS, 'grammar.js'), 'utf8');
const nivelDe = new Map();
const blocoPrec = /const PREC = \{([\s\S]*?)\};/.exec(fonteJs);
if (blocoPrec) {
  for (const m of blocoPrec[1].matchAll(/([a-z_]+):\s*(-?\d+)/g)) {
    if (!nivelDe.has(Number(m[2]))) nivelDe.set(Number(m[2]), m[1]);
  }
}

// Tokens do analisador externo (src/scanner.c) e o que eles são.
const EXTERNOS = {
  _fim_automatico: '? quebra de linha que encerra a instrução (só no editor) ?',
  _conteudo_texto_duplo: '? caracteres de um texto entre aspas duplas, até \\, ${ ou " ?',
  _conteudo_texto_simples: "? caracteres de um texto entre aspas simples, até \\, ${ ou ' ?",
  _sentinela_erro: '? nunca aparece no código ?',
  comentario: '? "//" até o fim da linha, ou "/*" até o "*/" correspondente (aninhável) ?',
  texto_multilinha: '? três aspas duplas ou três aspas simples, o texto e as mesmas três aspas ?',
};

const nome = (n) => (n.startsWith('_') ? n.slice(1) : n);

function literal(v) {
  if (!v.includes('"')) return `"${v}"`;
  if (!v.includes("'")) return `'${v}'`;
  return `? o texto ${v} ?`;
}

// Converte uma regra em texto EBNF. `dentro` diz se o resultado vai ficar
// dentro de uma sequência (alternativas precisam de parênteses).
function ebnf(r, dentro) {
  switch (r.type) {
    case 'SEQ': {
      const partes = r.members.map((m) => ebnf(m, true)).filter((p) => p !== '');
      return partes.join(' ');
    }
    case 'CHOICE': {
      const vistos = new Set();
      const membros = [];
      let opcional = false;
      for (const m of r.members) {
        if (m.type === 'BLANK') {
          opcional = true;
          continue;
        }
        const t = ebnf(m, false).normalize('NFC');
        if (t === '' || vistos.has(t)) continue;
        vistos.add(t);
        membros.push(t);
      }
      if (membros.length === 0) return '';
      const alt = membros.join(' | ');
      if (opcional) return `[ ${alt} ]`;
      return dentro && membros.length > 1 ? `( ${alt} )` : alt;
    }
    case 'REPEAT':
      return `{ ${ebnf(r.content, false)} }`;
    case 'REPEAT1': {
      const c = ebnf(r.content, true);
      const simples = !/\s/.test(c) || /^\(.*\)$/.test(c);
      return simples ? `${c} { ${c} }` : `( ${c} ) { ${c} }`;
    }
    case 'STRING':
      return literal(r.value);
    case 'PATTERN':
      return `? /${r.value}/ ?`;
    case 'SYMBOL':
      if (r.name in EXTERNOS && r.name !== '_fim_automatico') return nome(r.name);
      return nome(r.name);
    case 'BLANK':
      return '';
    case 'FIELD':
    case 'TOKEN':
    case 'IMMEDIATE_TOKEN':
    case 'PREC':
    case 'PREC_LEFT':
    case 'PREC_RIGHT':
    case 'PREC_DYNAMIC':
      return ebnf(r.content, dentro);
    case 'ALIAS':
      return ebnf(r.content, dentro);
    default:
      throw new Error(`tipo de regra desconhecido: ${r.type}`);
  }
}

function precedencia(r) {
  if (!['PREC', 'PREC_LEFT', 'PREC_RIGHT'].includes(r.type) || typeof r.value !== 'number') {
    return '';
  }
  const lado = { PREC_LEFT: ', à esquerda', PREC_RIGHT: ', à direita' }[r.type] || '';
  const n = nivelDe.get(r.value);
  return n ? `(* ${n}${lado} *)` : `(* precedência ${r.value}${lado} *)`;
}

// Palavras de uma linha, sem separar o que está entre aspas ou entre ? ?.
function pedacos(linha) {
  const out = [];
  let atual = '';
  let dentro = null;
  for (const c of linha) {
    if (dentro) {
      atual += c;
      if (c === dentro) dentro = null;
    } else if (c === ' ') {
      if (atual) out.push(atual);
      atual = '';
    } else {
      if (c === '"' || c === "'" || c === '?') dentro = c;
      atual += c;
    }
  }
  if (atual) out.push(atual);
  return out;
}

// Quebra uma linha longa em várias, recuadas.
function quebrar(linha, recuo) {
  if (linha.length <= LARGURA) return linha;
  const saida = [];
  let atual = linha.match(/^ */)[0];
  for (const p of pedacos(linha)) {
    if (atual.trim() && (atual + ' ' + p).length > LARGURA) {
      saida.push(atual);
      atual = recuo + p;
    } else {
      atual = atual.trim() ? `${atual} ${p}` : atual + p;
    }
  }
  if (atual) saida.push(atual);
  return saida.join('\n');
}

// Quebra uma regra longa nas alternativas do nível de cima.
function regra(n, r) {
  const cabeca = `${nome(n)} = `;
  const recuo = ' '.repeat(Math.min(cabeca.length, 18) - 2);
  let alternativas;
  if (r.type === 'CHOICE' && !r.members.some((m) => m.type === 'BLANK')) {
    const vistos = new Set();
    alternativas = [];
    for (const m of r.members) {
      const t = ebnf(m, false).normalize('NFC');
      if (t === '' || vistos.has(t)) continue;
      vistos.add(t);
      alternativas.push([t, precedencia(m)]);
    }
  } else {
    alternativas = [[ebnf(r, false).normalize('NFC'), precedencia(r)]];
  }
  const umaLinha = cabeca + alternativas.map((a) => a[0]).join(' | ') + ' ;';
  if (alternativas.length === 1 && alternativas[0][1] === '') return quebrar(umaLinha, recuo + '  ');
  if (umaLinha.length <= LARGURA && alternativas.every((a) => a[1] === '')) return umaLinha;
  const linhas = alternativas.map(([t, p], i) => {
    const inicio = i === 0 ? cabeca : `${recuo}| `;
    const fim = i === alternativas.length - 1 ? ' ;' : '';
    const corpo = quebrar(`${inicio}${t}${fim}`, `${recuo}  `);
    if (!p) return corpo;
    const ultima = corpo.split('\n').pop();
    return ultima.length + 3 + p.length <= LARGURA ? `${corpo}   ${p}` : `${corpo}\n${recuo}  ${p}`;
  });
  return linhas.join('\n');
}

const CABECALHO = `(* Gramática formal do Gandr (EBNF, ISO 14977).

   Gerada por editores/gerar-ebnf.js a partir da gramática tree-sitter de
   editores/tree-sitter-gandr, que é conferida contra os programas de
   conformidade/ (o mesmo corpus que testa o parser de crates/gandr_sintaxe).
   Não edite à mão: mude grammar.js, rode "npx tree-sitter generate" e
   "node editores/gerar-ebnf.js".

   Notação: a , b em sequência é escrito "a b"; { x } repete zero ou mais
   vezes; [ x ] é opcional; ( a | b ) agrupa alternativas; "x" é texto
   literal; ? /regex/ ? é um token descrito por expressão regular (sintaxe do
   JavaScript, \\p{L} é qualquer letra).

   Fim de instrução: a regra "fim" aceita ";" e, só no editor, a quebra de
   linha (fim_automatico), para o realce não quebrar enquanto se digita. O
   compilador exige o ";" no fim de cada instrução simples, como em C# e
   Java; sem ele, o erro é E1011 (gandr migrar põe os que faltam).

   Precedência: as alternativas de expressao_binaria, expressao_unaria e
   companhia trazem o nível como comentário. Do mais fraco ao mais forte:
${[...nivelDe.entries()]
  .sort((a, b) => a[0] - b[0])
  .map(([, n]) => n)
  .join(', ')
  .replace(/(.{1,70})(, |$)/g, '     $1$2\n')
  .trimEnd()}

   Espaços e comentários (// linha, /* bloco */, /// e /** */ de
   documentação) podem aparecer entre quaisquer dois tokens.
   Palavras reservadas: identificador não casa com nenhuma delas. A forma
   oficial é sem acento e sem cedilha (funcao, senao); a forma com acento
   continua aceita (função e funcao são a mesma palavra). *)
`;

function gerar() {
  const linhas = [CABECALHO];
  for (const [n, r] of Object.entries(g.rules)) {
    if (n === '_fim') {
      linhas.push('fim = ";" | fim_automatico ;   (* o compilador exige ";" *)');
      continue;
    }
    linhas.push(regra(n, r));
  }
  linhas.push('');
  linhas.push('(* Tokens do analisador externo (editores/tree-sitter-gandr/src/scanner.c). *)');
  for (const e of g.externals) {
    if (e.type !== 'SYMBOL') continue;
    linhas.push(`${nome(e.name)} = ${EXTERNOS[e.name] || '? token externo ?'} ;`);
  }
  return linhas.join('\n') + '\n';
}

const texto = gerar();
if (process.argv.includes('--conferir')) {
  const atual = fs.existsSync(SAIDA) ? fs.readFileSync(SAIDA, 'utf8') : '';
  if (atual !== texto) {
    console.error('gramatica/gandr.ebnf está desatualizada: rode node editores/gerar-ebnf.js');
    process.exit(1);
  }
  console.log('gramatica/gandr.ebnf em dia');
} else {
  fs.writeFileSync(SAIDA, texto);
  console.log(`gramatica/gandr.ebnf: ${Object.keys(g.rules).length} regras`);
}
