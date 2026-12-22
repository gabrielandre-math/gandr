#!/usr/bin/env node
// Analisa com a gramática tree-sitter todos os programas de conformidade/ e
// exemplos/ e confere que só falham os que têm erro de sintaxe proposital
// (os mesmos que o compilador recusa antes de rodar).
//
// Uso, dentro de editores/tree-sitter-gandr:
//   node test/conformidade.js           (precisa do tree-sitter-cli: npm install)
//   node test/conformidade.js --gramatica
//
// Sem o tree-sitter-cli instalado (ou com --gramatica), só carrega o
// grammar.js com uma imitação das funções da DSL e confere que ele é
// JavaScript válido e que toda regra citada existe.

'use strict';

const fs = require('fs');
const path = require('path');
const { spawnSync } = require('child_process');

const PASTA = path.resolve(__dirname, '..');
const RAIZ = path.resolve(PASTA, '..', '..');

// Programas com erro de sintaxe ou de escrita proposital.
const ESPERADOS = new Set([
  'conformidade/08_erros_compilacao/078_atribuicao_em_condicao.gandr',
  'conformidade/08_erros_compilacao/079_bloco_nao_fechado.gandr',
  'conformidade/08_erros_compilacao/080_texto_nao_fechado.gandr',
  'conformidade/08_erros_compilacao/111_bloco_visualg_nao_fechado.gandr',
  'conformidade/08_erros_compilacao/engano_na_classe.gandr',
  'conformidade/08_erros_compilacao/engano_numero_e_vetor.gandr',
  'conformidade/08_erros_compilacao/engano_operadores.gandr',
  'conformidade/08_erros_compilacao/engano_tipo_na_frente.gandr',
  'conformidade/08_erros_compilacao/engano_visualg.gandr',
  'conformidade/16_operadores_iteradores/operador_invalido.gandr',
  'conformidade/26_padroes_modulos/palavras_estrangeiras_sintaxe.gandr',
  'conformidade/26_padroes_modulos/tendo_sem_como.gandr',
  'conformidade/29_expressoes/acento_solto.gandr',
  'conformidade/29_expressoes/desestruturacao_resto.gandr',
  'conformidade/29_expressoes/inteiro_grande_fracao.gandr',
  'conformidade/29_expressoes/regex_mal_escrito.gandr',
  'conformidade/37_externo/externo_sintaxe.gandr',
  'conformidade/42_aninhadas_e_propriedades/estatica_sintaxe.gandr',
  'conformidade/42_aninhadas_e_propriedades/propriedade_sintaxe.gandr',
]);

function arquivos(pasta) {
  const saida = [];
  for (const e of fs.readdirSync(pasta, { withFileTypes: true })) {
    const p = path.join(pasta, e.name);
    if (e.isDirectory()) saida.push(...arquivos(p));
    else if (e.name.endsWith('.gandr')) saida.push(p);
  }
  return saida;
}

function cli() {
  const local = path.join(PASTA, 'node_modules', '.bin', 'tree-sitter');
  if (fs.existsSync(local)) return local;
  const r = spawnSync('tree-sitter', ['--version'], { encoding: 'utf8' });
  return r.status === 0 ? 'tree-sitter' : null;
}

function conferirGramatica() {
  const regras = new Set();
  const citadas = new Set();
  const dsl = {};
  const no = (tipo, ...filhos) => ({ tipo, filhos });
  for (const f of ['seq', 'choice', 'repeat', 'repeat1', 'optional', 'token', 'field', 'alias', 'blank']) {
    dsl[f] = (...a) => no(f, ...a);
  }
  dsl.token.immediate = (...a) => no('immediate', ...a);
  const apelidos = new Set();
  dsl.alias = (regra, nome) => {
    if (nome && nome.tipo === 'simbolo') apelidos.add(String(nome.nome));
    return no('alias', regra, nome);
  };
  dsl.prec = (...a) => no('prec', ...a);
  for (const f of ['left', 'right', 'dynamic']) dsl.prec[f] = (...a) => no('prec', ...a);
  const sobra = new Proxy({}, {
    get: (_, nome) => {
      citadas.add(String(nome));
      return { tipo: 'simbolo', nome };
    },
  });
  dsl.grammar = (def) => {
    for (const nome of Object.keys(def.rules)) regras.add(nome);
    for (const r of Object.values(def.rules)) r(sobra);
    for (const chave of ['externals', 'extras', 'supertypes', 'inline', 'conflicts', 'word']) {
      if (typeof def[chave] === 'function') def[chave](sobra);
    }
    return def;
  };
  const fonte = fs.readFileSync(path.join(PASTA, 'grammar.js'), 'utf8');
  const modulo = { exports: {} };
  new Function('module', 'exports', 'require', ...Object.keys(dsl), fonte)(
    modulo, modulo.exports, require, ...Object.values(dsl));
  const externas = new Set(['_fim_automatico', 'comentario', '_conteudo_texto_duplo',
    '_conteudo_texto_simples', 'texto_multilinha', '_sentinela_erro']);
  const faltam = [...citadas].filter((n) => !regras.has(n) && !externas.has(n) && !apelidos.has(n));
  if (faltam.length) {
    console.error(`regras citadas e não definidas: ${faltam.join(', ')}`);
    process.exit(1);
  }
  console.log(`grammar.js válido: ${regras.size} regras.`);
}

function principal() {
  const so_gramatica = process.argv.includes('--gramatica');
  const ts = so_gramatica ? null : cli();
  if (!ts) {
    if (!so_gramatica) console.log('tree-sitter-cli não encontrado (rode npm install); conferindo só o grammar.js.');
    conferirGramatica();
    return;
  }
  const lista = [
    ...arquivos(path.join(RAIZ, 'conformidade')),
    ...arquivos(path.join(RAIZ, 'exemplos')),
  ].sort();
  const falhas = [];
  // em lotes, para não estourar o limite da linha de comando
  for (let i = 0; i < lista.length; i += 200) {
    const lote = lista.slice(i, i + 200);
    const r = spawnSync(ts, ['parse', '-q', ...lote], { cwd: PASTA, encoding: 'utf8', maxBuffer: 1 << 26 });
    for (const linha of (r.stdout + r.stderr).split('\n')) {
      if (!/\((ERROR|MISSING)/.test(linha)) continue;
      const arq = linha.trim().split(/\s+/)[0];
      falhas.push(path.relative(RAIZ, path.resolve(PASTA, arq)).split(path.sep).join('/'));
    }
  }
  const inesperadas = falhas.filter((f) => !ESPERADOS.has(f));
  const sumidas = [...ESPERADOS].filter((f) => !falhas.includes(f));
  console.log(`${lista.length - falhas.length} de ${lista.length} programas sem erro; ` +
    `${falhas.length - inesperadas.length} com erro proposital.`);
  for (const f of inesperadas) console.error(`erro inesperado: ${f}`);
  for (const f of sumidas) console.error(`devia ter erro (atualize a lista): ${f}`);
  if (inesperadas.length || sumidas.length) process.exit(1);
}

principal();
