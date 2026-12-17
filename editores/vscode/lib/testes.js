// Testes do Gandr no Gerenciador de Testes do VS Code: árvore por arquivo e
// grupo, rodar um teste, um grupo ou um arquivo, repetir os que falharam e ir
// para o teste. Usa `gandr testar --formato json` com `--filtro =nome`.
'use strict';

const vscode = require('vscode');
const cp = require('child_process');
const path = require('path');

const GLOB = '**/*.teste.gandr';
const FORA = '**/{node_modules,target,.git}/**';

/** Id de um nó: arquivo, depois o caminho de grupos e o nome. */
function idDe(uri, partes) {
  return `${uri.toString()}::${partes.join(' > ')}`;
}

/** Linha (contando de 1) vira posição do VS Code. */
function faixa(linha) {
  const l = Math.max(0, (linha || 1) - 1);
  return new vscode.Range(l, 0, l, 0);
}

/**
 * Cria o controlador de testes. `executavel` devolve o caminho do gandr e
 * `canal` recebe o comando rodado (para quem quiser conferir).
 */
function criarTestes(contexto, executavel, canal) {
  const ctrl = vscode.tests.createTestController('gandr', 'Gandr');
  contexto.subscriptions.push(ctrl);

  function itemDoArquivo(uri) {
    const id = uri.toString();
    let item = ctrl.items.get(id);
    if (!item) {
      item = ctrl.createTestItem(id, vscode.workspace.asRelativePath(uri), uri);
      item.range = faixa(1);
      ctrl.items.add(item);
    }
    return item;
  }

  async function descobrir() {
    const arquivos = await vscode.workspace.findFiles(GLOB, FORA);
    for (const uri of arquivos) itemDoArquivo(uri);
  }

  ctrl.resolveHandler = async (item) => {
    if (!item) await descobrir();
  };

  const vigia = vscode.workspace.createFileSystemWatcher(GLOB);
  contexto.subscriptions.push(
    vigia,
    vigia.onDidCreate((uri) => itemDoArquivo(uri)),
    vigia.onDidDelete((uri) => ctrl.items.delete(uri.toString())),
  );

  /** O arquivo (nó de cima) de qualquer nó. */
  function raiz(item) {
    let r = item;
    while (r.parent) r = r.parent;
    return r;
  }

  /** Folhas (testes) de um nó, ou o próprio nó quando ele é um teste. */
  function folhas(item, saida) {
    if (item.children.size === 0) {
      saida.push(item);
      return saida;
    }
    item.children.forEach((f) => folhas(f, saida));
    return saida;
  }

  /** Acha ou cria o nó de um teste dentro do arquivo, com os grupos no caminho. */
  function noDoTeste(arquivo, uri, grupos, nome) {
    let pai = arquivo;
    const caminho = [];
    for (const g of grupos) {
      caminho.push(g);
      const id = idDe(uri, ['g', ...caminho]);
      let no = pai.children.get(id);
      if (!no) {
        no = ctrl.createTestItem(id, g, uri);
        pai.children.add(no);
      }
      pai = no;
    }
    const id = idDe(uri, [...grupos, nome]);
    let no = pai.children.get(id);
    if (!no) {
      no = ctrl.createTestItem(id, nome, uri);
      no.description = '';
      pai.children.add(no);
    }
    return no;
  }

  function pastaDe(uri) {
    const p = vscode.workspace.getWorkspaceFolder(uri);
    return p ? p.uri.fsPath : path.dirname(uri.fsPath);
  }

  /** Roda `gandr testar` num arquivo e devolve o JSON. */
  function rodarGandr(uri, filtros, cancelar) {
    const cwd = pastaDe(uri);
    const args = ['testar', path.relative(cwd, uri.fsPath) || uri.fsPath, '--formato', 'json'];
    for (const f of filtros) args.push('--filtro', f);
    canal.appendLine(`gandr ${args.join(' ')}`);
    return new Promise((resolver, rejeitar) => {
      const filho = cp.execFile(executavel(), args, { cwd, maxBuffer: 256 * 1024 * 1024 }, (erro, saida, falhas) => {
        if (cancelar.isCancellationRequested) return resolver(null);
        try {
          resolver({ cwd, json: JSON.parse(saida) });
        } catch {
          rejeitar(new Error((falhas || (erro && erro.message) || 'o gandr não respondeu').trim()));
        }
      });
      cancelar.onCancellationRequested(() => filho.kill());
    });
  }

  async function rodar(pedido, cancelar) {
    const run = ctrl.createTestRun(pedido);
    const alvos = [];
    if (pedido.include) pedido.include.forEach((i) => alvos.push(i));
    else {
      if (ctrl.items.size === 0) await descobrir();
      ctrl.items.forEach((i) => alvos.push(i));
    }
    const fora = new Set((pedido.exclude || []).map((i) => i.id));
    // agrupa por arquivo: o arquivo inteiro ou só alguns testes
    const porArquivo = new Map();
    for (const a of alvos) {
      const arq = raiz(a);
      const atual = porArquivo.get(arq.id) || { arquivo: arq, todos: false, nomes: new Set(), itens: [] };
      if (a === arq && !fora.size) atual.todos = true;
      for (const f of folhas(a, [])) {
        if (fora.has(f.id)) continue;
        if (f !== arq) atual.nomes.add(f.id.slice(f.id.indexOf('::') + 2));
        atual.itens.push(f);
      }
      porArquivo.set(arq.id, atual);
    }
    for (const { arquivo, todos, nomes, itens } of porArquivo.values()) {
      if (cancelar.isCancellationRequested) break;
      for (const i of itens) if (i !== arquivo) run.started(i);
      const filtros = todos || !nomes.size ? [] : [...nomes].map((n) => `=${n}`);
      let r;
      try {
        r = await rodarGandr(arquivo.uri, filtros, cancelar);
      } catch (e) {
        for (const i of itens) run.errored(i, new vscode.TestMessage(e.message));
        continue;
      }
      if (!r) break;
      const vistos = new Set();
      for (const a of r.json.arquivos || []) {
        if (a.erro) run.errored(arquivo, new vscode.TestMessage(a.erro));
        for (const t of a.testes || []) {
          const no = noDoTeste(arquivo, arquivo.uri, t.grupos || [], t.nome);
          vistos.add(no.id);
          if (t.local_linha) no.range = faixa(t.local_linha);
          const tempo = t.duracao_ms;
          if (t.saida) run.appendOutput(t.saida.replace(/\r?\n/g, '\r\n'), undefined, no);
          if (t.situacao === 'passou') run.passed(no, tempo);
          else if (t.situacao === 'pulado') run.skipped(no);
          else {
            const msg = new vscode.TestMessage(t.mensagem || 'o teste falhou');
            if (t.linha && t.arquivo) {
              msg.location = new vscode.Location(vscode.Uri.file(path.resolve(r.cwd, t.arquivo)), faixa(t.linha));
            }
            run.failed(no, msg, tempo);
          }
        }
      }
      // testes que sumiram do arquivo saem da árvore quando ele roda inteiro
      if (todos) {
        const limpar = (pai) =>
          pai.children.forEach((f) => {
            if (f.children.size) {
              limpar(f);
              if (!f.children.size) pai.children.delete(f.id);
            } else if (!vistos.has(f.id)) pai.children.delete(f.id);
          });
        limpar(arquivo);
      }
    }
    run.end();
  }

  ctrl.createRunProfile('Rodar', vscode.TestRunProfileKind.Run, rodar, true);
  return ctrl;
}

module.exports = { criarTestes };
