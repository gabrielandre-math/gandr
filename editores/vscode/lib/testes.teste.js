// Confere o controlador de testes com um vscode de mentira e o gandr de verdade.
// Uso: node lib/testes.teste.js [caminho do gandr]
'use strict';

const Module = require('module');
const path = require('path');
const assert = require('assert');

const raiz = path.resolve(__dirname, '../../..');
const gandr = process.argv[2] || path.join(raiz, 'target/debug/gandr');
const arquivo = path.join(raiz, 'exemplos/testes/calculadora.teste.gandr');

class Itens {
  constructor() { this.m = new Map(); }
  get size() { return this.m.size; }
  get(id) { return this.m.get(id); }
  add(i) { i.parent = this.dono; this.m.set(i.id, i); }
  delete(id) { this.m.delete(id); }
  forEach(f) { [...this.m.values()].forEach(f); }
}
const uri = (p) => ({ fsPath: p, toString: () => `file://${p}` });
const estados = new Map();
let perfil;
const ctrl = {
  items: new Itens(),
  createTestItem(id, rotulo, u) { const c = new Itens(); const i = { id, label: rotulo, uri: u, children: c }; c.dono = i; return i; },
  createTestRun() {
    return {
      started() {}, appendOutput() {},
      passed(i) { estados.set(i.id, 'passou'); },
      failed(i, m) { estados.set(i.id, `falhou:${m.message}`); },
      skipped(i) { estados.set(i.id, 'pulado'); },
      errored(i, m) { estados.set(i.id, `erro:${m.message}`); },
      end() {},
    };
  },
  createRunProfile(_n, _k, f) { perfil = f; },
};
const falso = {
  tests: { createTestController: () => ctrl },
  workspace: {
    findFiles: async () => [uri(arquivo)],
    asRelativePath: (u) => path.relative(raiz, u.fsPath),
    createFileSystemWatcher: () => ({ onDidCreate() {}, onDidDelete() {} }),
    getWorkspaceFolder: () => ({ uri: { fsPath: raiz } }),
  },
  Range: class { constructor(l) { this.linha = l; } },
  Location: class { constructor(u, r) { this.uri = u; this.range = r; } },
  TestMessage: class { constructor(m) { this.message = m; } },
  Uri: { file: uri },
  TestRunProfileKind: { Run: 1 },
};
const carregar = Module._load;
Module._load = function (pedido, ...resto) {
  return pedido === 'vscode' ? falso : carregar.call(this, pedido, ...resto);
};
const { criarTestes } = require('./testes');
const nada = { isCancellationRequested: false, onCancellationRequested() {} };

(async () => {
  criarTestes({ subscriptions: { push() {} } }, () => gandr, { appendLine() {} });
  await ctrl.resolveHandler();
  assert.strictEqual(ctrl.items.size, 1, 'acha o arquivo de testes');
  await perfil({}, nada);
  const arq = ctrl.items.get(uri(arquivo).toString());
  const grupo = arq.children.get(`${uri(arquivo)}::g > fatorial`);
  assert.ok(grupo, 'cria o grupo fatorial');
  const t = grupo.children.get(`${uri(arquivo)}::fatorial > de 0 e de 1`);
  assert.ok(t && t.range.linha === 5, 'o teste aponta para a linha onde está escrito');
  const total = estados.size;
  estados.clear();
  await perfil({ include: [t] }, nada);
  assert.deepStrictEqual([...estados.keys()], [t.id], 'roda só o teste escolhido');
  assert.strictEqual(estados.get(t.id), 'passou');
  console.log(`testes do VS Code: ${total} testes na árvore, rodar um só ok`);
})().catch((e) => {
  console.error(e);
  process.exit(1);
});
