#!/usr/bin/env node
// Gera as consultas tree-sitter de cada editor a partir das consultas de
// editores/tree-sitter-gandr/queries/ (a fonte de verdade), e a gramática
// do Sublime Text (Gandr.tmLanguage, em plist) a partir da gramática TextMate
// da extensão do VS Code (editores/vscode/syntaxes/gandr.tmLanguage.json).
//
// Os editores discordam em duas coisas:
//   - a ordem: no tree-sitter, no Helix e no GitHub vale o primeiro padrão
//     que casa; no Neovim e no Zed vale o último. As cópias do Neovim e do
//     Zed têm os padrões de highlights.scm em ordem invertida;
//   - os nomes das capturas: a fonte usa os nomes do nvim-treesitter
//     (@keyword.conditional, @variable.member, @number...). O Helix usa
//     @keyword.control.conditional, @variable.other.member,
//     @constant.numeric.integer...; o Zed tem uma lista curta (@keyword,
//     @property, @number...).
//
// Uso, na raiz do repositório:
//   node editores/gerar-consultas.js            escreve as cópias
//   node editores/gerar-consultas.js --conferir  só confere (falha se houver diferença)
//
// As consultas escritas à mão para um editor (indents.scm do Helix e do
// Zed, brackets.scm e outline.scm do Zed) não são tocadas.

'use strict';

const fs = require('fs');
const path = require('path');

const PASTA = __dirname;
const FONTE = path.join(PASTA, 'tree-sitter-gandr', 'queries');

const AVISO = '; Gerado por editores/gerar-consultas.js a partir de\n' +
  '; editores/tree-sitter-gandr/queries/%s. Não edite aqui: edite a fonte e rode\n' +
  '; `node editores/gerar-consultas.js`.\n\n';

// ---------------------------------------------------------------------------
// Leitura das consultas: separa os padrões de primeiro nível, cada um com os
// comentários que vêm logo antes dele.

function padroes(texto) {
  const saida = [];
  let i = 0;
  let comentarios = [];
  const n = texto.length;
  const pularEspaco = () => {
    while (i < n && /\s/.test(texto[i])) i++;
  };
  const lerTexto = () => {
    // texto entre aspas, com escapes
    let j = i + 1;
    while (j < n && texto[j] !== '"') j += texto[j] === '\\' ? 2 : 1;
    const s = texto.slice(i, j + 1);
    i = j + 1;
    return s;
  };
  const lerGrupo = () => {
    // ( ... ) ou [ ... ], com aninhamento, textos e comentários dentro
    const ini = i;
    let prof = 0;
    while (i < n) {
      const c = texto[i];
      if (c === '"') {
        lerTexto();
        continue;
      }
      if (c === ';') {
        while (i < n && texto[i] !== '\n') i++;
        continue;
      }
      if (c === '(' || c === '[') prof++;
      if (c === ')' || c === ']') {
        prof--;
        if (prof === 0) {
          i++;
          break;
        }
      }
      i++;
    }
    return texto.slice(ini, i);
  };
  const lerAtomo = () => {
    const ini = i;
    while (i < n && !/[\s()[\]";]/.test(texto[i])) i++;
    return texto.slice(ini, i);
  };
  while (true) {
    pularEspaco();
    if (i >= n) break;
    if (texto[i] === ';') {
      const ini = i;
      while (i < n && texto[i] !== '\n') i++;
      comentarios.push(texto.slice(ini, i));
      continue;
    }
    // um item e as capturas e quantificadores que o seguem
    let item;
    if (texto[i] === '(' || texto[i] === '[') item = lerGrupo();
    else if (texto[i] === '"') item = lerTexto();
    else item = lerAtomo();
    let resto = '';
    while (true) {
      const salvo = i;
      while (i < n && (texto[i] === ' ' || texto[i] === '\t')) i++;
      if (texto[i] === '@' || /[?*+]/.test(texto[i])) {
        resto += (texto[i] === '@' ? ' ' : '') + lerAtomo();
      } else if (texto[i] === '\n') {
        // captura na linha seguinte também é do mesmo padrão
        let j = i;
        while (j < n && /\s/.test(texto[j])) j++;
        if (texto[j] === '@') {
          i = j;
          resto += ' ' + lerAtomo();
        } else {
          i = salvo;
          break;
        }
      } else {
        i = salvo;
        break;
      }
    }
    saida.push({ comentarios, texto: item + resto });
    comentarios = [];
  }
  return saida;
}

function juntar(lista) {
  return lista
    .map((p) => (p.comentarios.length ? p.comentarios.join('\n') + '\n' : '') + p.texto)
    .join('\n\n') + '\n';
}

// ---------------------------------------------------------------------------
// Nomes das capturas.

function trocarCapturas(texto, troca) {
  return texto.replace(/@([A-Za-z][\w.]*)/g, (todo, nome) => {
    const novo = troca(nome);
    return novo ? '@' + novo : todo;
  });
}

const HELIX = {
  'keyword.return': 'keyword.control.return',
  'keyword.conditional': 'keyword.control.conditional',
  'keyword.repeat': 'keyword.control.repeat',
  'keyword.exception': 'keyword.control.exception',
  'keyword.import': 'keyword.control.import',
  'keyword.type': 'keyword.storage.type',
  'keyword.modifier': 'keyword.storage.modifier',
  'function.call': 'function',
  'function.method.call': 'function.method',
  'variable.member': 'variable.other.member',
  'type.definition': 'type',
  module: 'namespace',
  boolean: 'constant.builtin.boolean',
  number: 'constant.numeric.integer',
  'number.float': 'constant.numeric.float',
  character: 'constant.character',
  'character.special': 'constant.character',
  'string.escape': 'constant.character.escape',
  'comment.documentation': 'comment.block.documentation',
};

// Capturas que o Zed conhece; as outras caem para a mais próxima.
const ZED_CONHECIDAS = new Set([
  'attribute', 'boolean', 'comment', 'comment.doc', 'constant', 'constructor',
  'embedded', 'emphasis', 'enum', 'function', 'keyword', 'label', 'number',
  'operator', 'preproc', 'property', 'punctuation', 'punctuation.bracket',
  'punctuation.delimiter', 'punctuation.special', 'string', 'string.escape',
  'string.regex', 'string.special', 'string.special.symbol', 'tag', 'title',
  'type', 'variable', 'variable.special', 'variant',
]);

const ZED = {
  'keyword.directive': 'preproc',
  'variable.member': 'property',
  'variable.builtin': 'variable.special',
  'variable.parameter': 'variable',
  'constant.builtin': 'constant',
  module: 'type',
  character: 'string.special',
  'character.special': 'string.special',
  'string.regexp': 'string.regex',
  'comment.documentation': 'comment.doc',
  'number.float': 'number',
};

function nomeZed(nome) {
  if (nome.startsWith('_') || nome.startsWith('injection') || nome.startsWith('local')) return null;
  if (Object.hasOwn(ZED, nome)) return ZED[nome];
  let n = nome;
  while (n && !ZED_CONHECIDAS.has(n)) n = n.includes('.') ? n.slice(0, n.lastIndexOf('.')) : '';
  return n || 'variable';
}

// Objetos de texto: o Helix e o Zed dizem `.around` e `.inside`.
function objetosHelixZed(nome) {
  if (nome.endsWith('.outer')) return nome.slice(0, -6) + '.around';
  if (nome.endsWith('.inner')) return nome.slice(0, -6) + '.inside';
  return null;
}

// ---------------------------------------------------------------------------

function ler(nome) {
  return fs.readFileSync(path.join(FONTE, nome), 'utf8');
}

function semCabecalho(texto) {
  // tira os comentários do começo do arquivo (o cabeçalho da fonte)
  const linhas = texto.split('\n');
  let i = 0;
  while (i < linhas.length && (linhas[i].startsWith(';') || linhas[i].trim() === '')) i++;
  return linhas.slice(i).join('\n');
}

function invertida(nome) {
  // Os títulos de seção (comentários terminados em ---) perdem o sentido
  // na ordem invertida; os outros comentários seguem o seu padrão.
  const lista = padroes(semCabecalho(ler(nome))).map((p) => ({
    comentarios: p.comentarios.filter((c) => !/-{3,}\s*$/.test(c)),
    texto: p.texto,
  }));
  return juntar(lista.reverse());
}

function saidas() {
  const s = {};
  const com = (fonte, corpo) => AVISO.replace('%s', fonte) + corpo;

  // Neovim: mesmos nomes, highlights invertido.
  const nvim = path.join('neovim', 'queries', 'gandr');
  s[path.join(nvim, 'highlights.scm')] = com('highlights.scm', invertida('highlights.scm'));
  for (const f of ['locals.scm', 'folds.scm', 'indents.scm', 'injections.scm', 'textobjects.scm']) {
    s[path.join(nvim, f)] = com(f, semCabecalho(ler(f)));
  }

  // Helix: mesma ordem, nomes do Helix.
  const hx = path.join('helix', 'runtime', 'queries', 'gandr');
  s[path.join(hx, 'highlights.scm')] = com('highlights.scm',
    trocarCapturas(semCabecalho(ler('highlights.scm')), (n) => (Object.hasOwn(HELIX, n) ? HELIX[n] : null)));
  s[path.join(hx, 'locals.scm')] = com('locals.scm', semCabecalho(ler('locals.scm')));
  s[path.join(hx, 'injections.scm')] = com('injections.scm', semCabecalho(ler('injections.scm')));
  s[path.join(hx, 'textobjects.scm')] = com('textobjects.scm',
    trocarCapturas(semCabecalho(ler('textobjects.scm')), objetosHelixZed));

  // Zed: highlights invertido e com os nomes do Zed.
  const zed = path.join('zed', 'languages', 'gandr');
  s[path.join(zed, 'highlights.scm')] = com('highlights.scm',
    trocarCapturas(invertida('highlights.scm'), nomeZed));
  s[path.join(zed, 'injections.scm')] = com('injections.scm', semCabecalho(ler('injections.scm')));
  s[path.join(zed, 'textobjects.scm')] = com('textobjects.scm',
    trocarCapturas(semCabecalho(ler('textobjects.scm')), objetosHelixZed));

  // Sublime Text: a gramática TextMate do VS Code, em plist.
  const tm = JSON.parse(fs.readFileSync(path.join(PASTA, 'vscode', 'syntaxes', 'gandr.tmLanguage.json'), 'utf8'));
  delete tm.$schema;
  s[path.join('sublime', 'Gandr.tmLanguage')] = plist(tm,
    'Gerado por editores/gerar-consultas.js a partir de editores/vscode/syntaxes/gandr.tmLanguage.json. Não edite aqui.');
  return s;
}

// Plist XML (o formato .tmLanguage do TextMate e do Sublime Text).
function plist(valor, aviso) {
  const esc = (t) => t.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
  const linhas = [];
  const escrever = (v, recuo) => {
    const r = '\t'.repeat(recuo);
    if (Array.isArray(v)) {
      linhas.push(r + '<array>');
      for (const x of v) escrever(x, recuo + 1);
      linhas.push(r + '</array>');
    } else if (v && typeof v === 'object') {
      linhas.push(r + '<dict>');
      for (const [k, x] of Object.entries(v)) {
        linhas.push(r + '\t<key>' + esc(k) + '</key>');
        escrever(x, recuo + 1);
      }
      linhas.push(r + '</dict>');
    } else if (typeof v === 'boolean') {
      linhas.push(r + (v ? '<true/>' : '<false/>'));
    } else if (typeof v === 'number') {
      linhas.push(r + '<integer>' + v + '</integer>');
    } else {
      linhas.push(r + '<string>' + esc(String(v)) + '</string>');
    }
  };
  escrever(valor, 0);
  return '<?xml version="1.0" encoding="UTF-8"?>\n' +
    '<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">\n' +
    '<!-- ' + aviso + ' -->\n' +
    '<plist version="1.0">\n' + linhas.join('\n') + '\n</plist>\n';
}

function principal() {
  const conferir = process.argv.includes('--conferir');
  let diferentes = 0;
  for (const [rel, conteudo] of Object.entries(saidas())) {
    const destino = path.join(PASTA, rel);
    const atual = fs.existsSync(destino) ? fs.readFileSync(destino, 'utf8') : null;
    if (atual === conteudo) continue;
    diferentes++;
    if (conferir) {
      console.error(`desatualizado: editores/${rel.split(path.sep).join('/')}`);
    } else {
      fs.mkdirSync(path.dirname(destino), { recursive: true });
      fs.writeFileSync(destino, conteudo);
      console.log(`escrito: editores/${rel.split(path.sep).join('/')}`);
    }
  }
  if (conferir && diferentes) {
    console.error('rode `node editores/gerar-consultas.js` e inclua os arquivos no commit');
    process.exit(1);
  }
  if (!diferentes) console.log('consultas dos editores em dia');
}

if (require.main === module) principal();

module.exports = { padroes, juntar, nomeZed, HELIX };
