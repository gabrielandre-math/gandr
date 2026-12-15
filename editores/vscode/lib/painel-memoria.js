// Painel de memória: mostra, passo a passo, a pilha de chamadas e os objetos
// do montão de um programa, a partir do JSON de `gandr rastrear --json`.
//
// O desenho fica todo no webview (media/memoria.js). Este lado só roda o
// rastreamento, entrega o resultado ao webview e destaca no editor a linha do
// passo que está sendo mostrado.

'use strict';

const vscode = require('vscode');
const crypto = require('crypto');
const path = require('path');

class PainelMemoria {
  /** @type {PainelMemoria | undefined} */
  static atual;

  /**
   * @param {vscode.ExtensionContext} contexto
   * @param {vscode.Uri} arquivo
   * @param {() => Promise<{rastro?: unknown, erro?: string, aviso?: string}>} rastrear
   */
  static mostrar(contexto, arquivo, rastrear) {
    if (PainelMemoria.atual) {
      PainelMemoria.atual.trocarArquivo(arquivo, rastrear);
      PainelMemoria.atual.painel.reveal(vscode.ViewColumn.Beside, true);
    } else {
      PainelMemoria.atual = new PainelMemoria(contexto, arquivo, rastrear);
    }
    PainelMemoria.atual.atualizar();
  }

  constructor(contexto, arquivo, rastrear) {
    this.contexto = contexto;
    this.arquivo = arquivo;
    this.rastrear = rastrear;
    this.rodando = false;
    this.descartaveis = [];

    const raizMidia = vscode.Uri.joinPath(contexto.extensionUri, 'media');
    this.painel = vscode.window.createWebviewPanel(
      'gandr.memoria',
      this.titulo(),
      { viewColumn: vscode.ViewColumn.Beside, preserveFocus: true },
      { enableScripts: true, retainContextWhenHidden: true, localResourceRoots: [raizMidia] },
    );
    this.painel.iconPath = vscode.Uri.joinPath(raizMidia, 'icone.png');
    this.painel.webview.html = this.html(raizMidia);

    this.decoracao = vscode.window.createTextEditorDecorationType({
      isWholeLine: true,
      backgroundColor: 'rgba(31, 158, 102, 0.16)',
      borderColor: 'rgba(31, 158, 102, 0.7)',
      borderStyle: 'solid',
      borderWidth: '0 0 0 3px',
      overviewRulerColor: 'rgba(31, 158, 102, 0.9)',
      overviewRulerLane: vscode.OverviewRulerLane.Center,
    });

    this.descartaveis.push(
      this.decoracao,
      this.painel.onDidDispose(() => this.descartar()),
      this.painel.webview.onDidReceiveMessage((m) => this.receber(m)),
      vscode.window.onDidChangeVisibleTextEditors(() => this.destacar()),
    );
  }

  titulo() {
    return `Memória: ${path.basename(this.arquivo.fsPath)}`;
  }

  trocarArquivo(arquivo, rastrear) {
    this.arquivo = arquivo;
    this.rastrear = rastrear;
    this.linha = undefined;
    this.destacar();
    this.painel.title = this.titulo();
  }

  async atualizar() {
    if (this.rodando) return;
    this.rodando = true;
    this.enviar({ tipo: 'carregando', arquivo: path.basename(this.arquivo.fsPath) });
    try {
      const resultado = await this.rastrear();
      this.enviar({ tipo: 'dados', arquivo: path.basename(this.arquivo.fsPath), ...resultado });
    } catch (erro) {
      this.enviar({ tipo: 'dados', erro: String((erro && erro.message) || erro) });
    } finally {
      this.rodando = false;
    }
  }

  enviar(mensagem) {
    this.painel.webview.postMessage(mensagem);
  }

  receber(mensagem) {
    if (!mensagem || typeof mensagem !== 'object') return;
    switch (mensagem.tipo) {
      case 'passo':
        this.linha = Number.isInteger(mensagem.linha) && mensagem.linha > 0 ? mensagem.linha : undefined;
        // num passo dentro de um módulo importado, a linha é de outro arquivo
        if (
          typeof mensagem.arquivo === 'string' &&
          path.basename(mensagem.arquivo) !== path.basename(this.arquivo.fsPath)
        ) {
          this.linha = undefined;
        }
        this.destacar(true);
        break;
      case 'atualizar':
        this.atualizar();
        break;
      case 'abrir':
        vscode.window.showTextDocument(this.arquivo, { viewColumn: vscode.ViewColumn.One, preserveFocus: false });
        break;
      default:
        break;
    }
  }

  /** Destaca a linha do passo atual nos editores que mostram o arquivo. */
  destacar(rolar = false) {
    for (const editor of vscode.window.visibleTextEditors) {
      if (editor.document.uri.toString() !== this.arquivo.toString()) continue;
      if (this.linha === undefined || this.linha > editor.document.lineCount) {
        editor.setDecorations(this.decoracao, []);
        continue;
      }
      const intervalo = editor.document.lineAt(this.linha - 1).range;
      editor.setDecorations(this.decoracao, [intervalo]);
      if (rolar) editor.revealRange(intervalo, vscode.TextEditorRevealType.InCenterIfOutsideViewport);
    }
  }

  html(raizMidia) {
    const webview = this.painel.webview;
    const nonce = crypto.randomBytes(16).toString('base64');
    const script = webview.asWebviewUri(vscode.Uri.joinPath(raizMidia, 'memoria.js'));
    const estilo = webview.asWebviewUri(vscode.Uri.joinPath(raizMidia, 'memoria.css'));
    return `<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="UTF-8">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src ${webview.cspSource}; img-src ${webview.cspSource}; font-src ${webview.cspSource}; script-src 'nonce-${nonce}';">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<link rel="stylesheet" href="${estilo}">
<title>Memória</title>
</head>
<body>
<header id="barra">
  <div class="linha-titulo">
    <span id="titulo">Memória</span>
    <span id="situacao" aria-live="polite"></span>
    <button id="atualizar" type="button" title="Rodar o rastreamento de novo">Atualizar</button>
  </div>
  <div class="controles" id="controles" hidden>
    <button id="inicio" type="button" title="Primeiro passo (Home)" aria-label="Primeiro passo">&#x23EE;</button>
    <button id="anterior" type="button" title="Passo anterior (seta para a esquerda)" aria-label="Passo anterior">&#x25C0;</button>
    <button id="tocar" type="button" title="Tocar ou pausar (espaço)" aria-label="Tocar">&#x25B6;</button>
    <button id="proximo" type="button" title="Próximo passo (seta para a direita)" aria-label="Próximo passo">&#x25B6;&#x25B6;</button>
    <button id="fim" type="button" title="Último passo (End)" aria-label="Último passo">&#x23ED;</button>
    <input id="linhaDoTempo" type="range" min="0" max="0" value="0" aria-label="Linha do tempo">
    <span id="rotuloPasso"></span>
  </div>
  <div id="explicacao" aria-live="polite" hidden></div>
</header>
<main id="conteudo">
  <section id="pilha" aria-label="Pilha de chamadas"></section>
  <section id="montao" aria-label="Montão"></section>
  <svg id="setas" aria-hidden="true"></svg>
</main>
<div id="saida" hidden></div>
<script nonce="${nonce}" src="${script}"></script>
</body>
</html>`;
  }

  descartar() {
    if (PainelMemoria.atual === this) PainelMemoria.atual = undefined;
    for (const editor of vscode.window.visibleTextEditors) editor.setDecorations(this.decoracao, []);
    for (const d of this.descartaveis) d.dispose();
    this.descartaveis = [];
  }
}

module.exports = { PainelMemoria };
