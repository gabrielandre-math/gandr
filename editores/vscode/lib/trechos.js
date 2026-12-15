'use strict';
// Trechos prontos (snippets) separados por nível da disciplina. Cada nível
// mostra os seus trechos e os dos níveis de baixo; o nível vem da diretiva
// `#nível` do arquivo, da configuração `gandr.nivel` ou do `pacote.toml` da
// turma (um nível próprio da turma vale pelo nível `base` dele).

const fs = require('fs');
const path = require('path');

const NIVEIS = ['algoritmos1', 'algoritmos2', 'poo', 'estruturas', 'completo'];

function semAcentos(s) {
  return s.normalize('NFD').replace(/[̀-ͯ]/g, '');
}

/** O nível escrito na diretiva `#nível` do começo do texto, se houver. */
function nivelDoTexto(texto) {
  const linhas = texto.split(/\r?\n/, 40);
  for (const linha of linhas) {
    const t = linha.trim();
    if (t === '' || t.startsWith('//')) continue;
    const m = /^#n[ií]vel\s+(\S+)/.exec(t);
    return m ? m[1] : undefined;
  }
  return undefined;
}

/** O `pacote.toml` mais próximo, subindo a partir da pasta. */
function acharPacote(pasta) {
  let atual = pasta;
  for (let i = 0; i < 30 && atual; i++) {
    const p = path.join(atual, 'pacote.toml');
    if (fs.existsSync(p)) return p;
    const acima = path.dirname(atual);
    if (acima === atual) break;
    atual = acima;
  }
  return undefined;
}

/** Lê `[turma] nivel` e o `base` de cada `[niveis.nome]` de um pacote.toml. */
function lerPacote(texto) {
  const r = { nivel: undefined, bases: {} };
  let secao = '';
  for (const bruta of texto.split(/\r?\n/)) {
    const linha = bruta.replace(/#.*$/, '').trim();
    const s = /^\[([^\]]+)\]$/.exec(linha);
    if (s) {
      secao = s[1].trim();
      continue;
    }
    const kv = /^([\wÀ-ÿ]+)\s*=\s*"([^"]*)"/.exec(linha);
    if (!kv) continue;
    const [, chave, valor] = kv;
    if (secao === 'turma' && semAcentos(chave) === 'nivel') r.nivel = valor;
    const n = /^n[ií]veis\.(.+)$/.exec(secao);
    if (n && chave === 'base') r.bases[n[1].replace(/"/g, '').trim()] = valor;
  }
  return r;
}

/** Um nome de nível (da linguagem ou da turma) no nível da linguagem que ele usa. */
function nivelDaLinguagem(nome, pacote) {
  if (!nome) return undefined;
  const n = semAcentos(nome).toLowerCase();
  if (NIVEIS.includes(n)) return n;
  const base = pacote && pacote.bases[nome];
  if (base && NIVEIS.includes(semAcentos(base).toLowerCase())) return semAcentos(base).toLowerCase();
  return undefined;
}

/**
 * O nível de um arquivo: a diretiva, depois a configuração, depois o
 * pacote da turma; sem nada disso, `completo`.
 */
function nivelDoArquivo(texto, caminho, configurado) {
  let pacote;
  const arquivoPacote = caminho ? acharPacote(path.dirname(caminho)) : undefined;
  if (arquivoPacote) {
    try {
      pacote = lerPacote(fs.readFileSync(arquivoPacote, 'utf8'));
    } catch (_) {
      pacote = undefined;
    }
  }
  return (
    nivelDaLinguagem(nivelDoTexto(texto), pacote) ||
    nivelDaLinguagem(configurado, pacote) ||
    nivelDaLinguagem(pacote && pacote.nivel, pacote) ||
    'completo'
  );
}

/** Lê os arquivos `<nível>.json` da pasta: { nível: { nome: trecho } }. */
function carregar(pasta) {
  const todos = {};
  for (const nivel of NIVEIS) {
    const p = path.join(pasta, `${nivel}.json`);
    if (!fs.existsSync(p)) continue;
    todos[nivel] = JSON.parse(fs.readFileSync(p, 'utf8'));
  }
  return todos;
}

/** Os trechos que valem num nível (os dele e os dos níveis de baixo). */
function trechosDoNivel(nivel, todos) {
  const ate = NIVEIS.indexOf(nivel);
  const lista = [];
  NIVEIS.forEach((n, i) => {
    if (i > (ate < 0 ? NIVEIS.length - 1 : ate)) return;
    for (const [nome, t] of Object.entries(todos[n] || {})) {
      lista.push({
        nome,
        nivel: n,
        prefixos: Array.isArray(t.prefix) ? t.prefix : [t.prefix],
        corpo: Array.isArray(t.body) ? t.body.join('\n') : t.body,
        descricao: t.description || nome,
      });
    }
  });
  return lista;
}

/** O texto do trecho com o padrão de cada marcador (para a prévia). */
function previa(corpo) {
  let t = corpo.replace(/\$\{\d+\|([^,|}]*)[^}]*\}/g, '$1');
  let antes;
  do {
    antes = t;
    t = t.replace(/\$\{\d+:([^${}]*)\}/g, '$1');
  } while (t !== antes);
  return t.replace(/\$\{\d+\}|\$\d+/g, '').replace(/\\(.)/g, '$1');
}

module.exports = { NIVEIS, previa, nivelDoTexto, lerPacote, nivelDoArquivo, carregar, trechosDoNivel };
