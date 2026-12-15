// Painel que mostra a explicação longa de um código de erro, aviso ou dica,
// exatamente como `gandr explicar CÓDIGO` imprime.

'use strict';

const vscode = require('vscode');

function escapar(texto) {
  return texto
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}

/** `código` entre crases vira <code>. Recebe texto já escapado. */
function trechos(texto) {
  return texto.replace(/`([^`\n]+)`/g, '<code>$1</code>');
}

/**
 * Converte a saída de `gandr explicar` em HTML simples: a primeira linha é o
 * título, blocos recuados são código, linhas que começam com "-" são listas e
 * o resto são parágrafos.
 */
function paraHtml(codigo, saida) {
  const linhas = saida.replace(/\r\n/g, '\n').replace(/\s+$/, '').split('\n');
  let titulo = linhas.shift() || codigo;
  const html = [];
  titulo = escapar(titulo);
  const separador = titulo.indexOf(':');
  if (separador > 0) {
    html.push(
      `<h1><span class="codigo">${titulo.slice(0, separador)}</span>${trechos(titulo.slice(separador + 1))}</h1>`,
    );
  } else {
    html.push(`<h1>${trechos(titulo)}</h1>`);
  }

  // Cada bloco separado por linha em branco pode misturar texto e código
  // recuado ("Errado:" seguido do exemplo), então agrupamos por recuo.
  const blocos = linhas.join('\n').split(/\n[ \t]*\n(?![ \t])/);
  for (const bloco of blocos) {
    if (!bloco.trim()) continue;
    let grupo = [];
    let tipo = '';
    const fechar = () => {
      if (tipo === 'codigo') {
        const ultimo = grupo.length - [...grupo].reverse().findIndex((l) => l.trim());
        grupo = grupo.slice(0, ultimo);
      } else {
        grupo = grupo.filter((l) => l.trim());
      }
      if (grupo.length === 0) return;
      if (tipo === 'codigo') {
        const recuo = Math.min(...grupo.filter((l) => l.trim()).map((l) => /^\s*/.exec(l)[0].length));
        html.push(`<pre>${escapar(grupo.map((l) => l.slice(recuo)).join('\n'))}</pre>`);
      } else if (tipo === 'lista') {
        html.push('<ul>' + grupo.map((l) => `<li>${trechos(escapar(l.replace(/^\s*[-*] /, '')))}</li>`).join('') + '</ul>');
      } else if (grupo.length === 1 && /^(Errado|Certo|Correto|Exemplo|Exemplos):$/i.test(grupo[0].trim())) {
        const classe = /^errado/i.test(grupo[0].trim()) ? 'errado' : 'certo';
        html.push(`<p class="rotulo ${classe}">${escapar(grupo[0].trim())}</p>`);
      } else {
        html.push(`<p>${grupo.map((l) => trechos(escapar(l))).join('<br>')}</p>`);
      }
      grupo = [];
    };
    for (const l of bloco.split('\n')) {
      let novo;
      if (/^( {4}|\t)/.test(l) || (tipo === 'codigo' && !l.trim())) novo = 'codigo';
      else if (/^\s*[-*] /.test(l)) novo = 'lista';
      else novo = 'texto';
      if (novo !== tipo) {
        fechar();
        tipo = novo;
      }
      grupo.push(l);
    }
    fechar();
  }
  return html.join('\n');
}

class PainelExplicacao {
  /** @type {vscode.WebviewPanel | undefined} */
  static atual;

  static mostrar(contexto, codigo, saida) {
    const raizMidia = vscode.Uri.joinPath(contexto.extensionUri, 'media');
    let painel = PainelExplicacao.atual;
    if (painel) {
      painel.reveal(vscode.ViewColumn.Beside, true);
    } else {
      painel = vscode.window.createWebviewPanel(
        'gandr.explicacao',
        'Gandr',
        { viewColumn: vscode.ViewColumn.Beside, preserveFocus: true },
        { enableScripts: false, localResourceRoots: [raizMidia] },
      );
      painel.iconPath = vscode.Uri.joinPath(raizMidia, 'icone.png');
      painel.onDidDispose(() => {
        PainelExplicacao.atual = undefined;
      });
      PainelExplicacao.atual = painel;
    }
    painel.title = `Gandr: ${codigo}`;
    const webview = painel.webview;
    const estilo = webview.asWebviewUri(vscode.Uri.joinPath(raizMidia, 'explicacao.css'));
    webview.html = `<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="UTF-8">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src ${webview.cspSource}; font-src ${webview.cspSource};">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<link rel="stylesheet" href="${estilo}">
<title>${escapar(codigo)}</title>
</head>
<body>
<main>
${paraHtml(codigo, saida)}
<footer>Saída de <code>gandr explicar ${escapar(codigo)}</code></footer>
</main>
</body>
</html>`;
  }
}

module.exports = { PainelExplicacao, paraHtml };
