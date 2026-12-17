// Extensão do Gandr para o VS Code.
//
// A extensão é fina de propósito: todo o trabalho de verdade fica no
// executável `gandr`. Aqui só ligamos as peças do editor a ele:
//
//   gandr lsp        servidor de linguagem (diagnósticos, formatação, etc.)
//   gandr dap        adaptador de depuração
//   gandr executar   comandos de execução no terminal
//   gandr testar     execução dos testes
//   gandr explicar   explicação longa de um código de erro
//   gandr rastrear   rastro da memória usado pelo painel de memória
//
// JavaScript puro, sem etapa de compilação.

'use strict';

const vscode = require('vscode');
const cp = require('child_process');
const os = require('os');
const path = require('path');
const {
  LanguageClient,
  State,
  CloseAction,
  ErrorAction,
} = require('vscode-languageclient/node');

const { PainelMemoria } = require('./lib/painel-memoria');
const { PainelExplicacao } = require('./lib/painel-explicacao');
const trechos = require('./lib/trechos');
const { criarTestes } = require('./lib/testes');

const IDIOMAS = ['gandr', 'visualg', 'portugol', 'compat'];
const CODIGO_VALIDO = /^[EWD]\d{4}$/;

/** @type {LanguageClient | undefined} */
let cliente;
/** @type {vscode.OutputChannel} */
let canal;
/** @type {vscode.ExtensionContext} */
let contextoGlobal;

// ---------------------------------------------------------------------------
// Configuração

function configuracao() {
  return vscode.workspace.getConfiguration('gandr');
}

function pastaDoArquivo(uri) {
  if (uri) {
    const pasta = vscode.workspace.getWorkspaceFolder(uri);
    if (pasta) return pasta.uri.fsPath;
    if (uri.scheme === 'file') return path.dirname(uri.fsPath);
  }
  const pastas = vscode.workspace.workspaceFolders;
  return pastas && pastas.length > 0 ? pastas[0].uri.fsPath : undefined;
}

/** Caminho do executável, com `~` e `${workspaceFolder}` expandidos. */
function caminhoGandr() {
  let caminho = String(configuracao().get('caminho') || '').trim() || 'gandr';
  if (caminho === '~' || caminho.startsWith('~/') || caminho.startsWith('~\\')) {
    caminho = path.join(os.homedir(), caminho.slice(1));
  }
  if (caminho.includes('${workspaceFolder}')) {
    caminho = caminho.split('${workspaceFolder}').join(pastaDoArquivo() || '');
  }
  return caminho;
}

function opcoesDoServidor() {
  const c = configuracao();
  const nivel = String(c.get('nivel') || '').trim();
  return {
    nivel: nivel || null,
    dicas: { ativas: c.get('dicas.ativas', true) },
  };
}

/** Mensagem amigável quando o executável não é encontrado. */
async function avisarExecutavelAusente(caminho) {
  const escolha = await vscode.window.showErrorMessage(
    `Não encontrei o executável do Gandr (${caminho}). Instale o Gandr ou ` +
      'informe o caminho na configuração "gandr.caminho".',
    'Abrir configuração',
  );
  if (escolha === 'Abrir configuração') {
    vscode.commands.executeCommand('workbench.action.openSettings', 'gandr.caminho');
  }
}

/**
 * Roda o `gandr` e devolve a saída. Nunca rejeita: o resultado diz se deu
 * certo. A entrada padrão é fechada logo de cara, para um programa que chama
 * `leia()` não ficar esperando para sempre.
 */
function rodarGandr(args, opcoes = {}) {
  const caminho = caminhoGandr();
  return new Promise((resolver) => {
    let filho;
    try {
      filho = cp.execFile(
        caminho,
        args,
        {
          cwd: opcoes.cwd,
          timeout: opcoes.tempoLimite || 30000,
          maxBuffer: 64 * 1024 * 1024,
          windowsHide: true,
          encoding: 'utf8',
        },
        (erro, saida, saidaErro) => {
          resolver({
            ok: !erro,
            ausente: Boolean(erro && erro.code === 'ENOENT'),
            esgotado: Boolean(erro && erro.killed),
            codigo: erro && typeof erro.code === 'number' ? erro.code : 0,
            saida: saida || '',
            saidaErro: saidaErro || (erro && !erro.code ? String(erro.message) : '') || '',
            caminho,
          });
        },
      );
    } catch (erro) {
      resolver({ ok: false, ausente: false, esgotado: false, codigo: -1, saida: '',
        saidaErro: String(erro && erro.message), caminho });
      return;
    }
    if (filho.stdin) filho.stdin.end();
  });
}

// ---------------------------------------------------------------------------
// Servidor de linguagem

function codigoDoDiagnostico(diagnostico) {
  const c = diagnostico.code;
  if (c === undefined || c === null) return undefined;
  if (typeof c === 'object') return String(c.value);
  return String(c);
}

async function iniciarCliente() {
  const executavel = caminhoGandr();

  // Verifica antes se o executável existe, para mostrar uma mensagem clara
  // em vez das tentativas repetidas do cliente.
  const teste = await rodarGandr(['--versão'], { tempoLimite: 10000 });
  if (teste.ausente) {
    canal.appendLine(`Executável não encontrado: ${executavel}`);
    avisarExecutavelAusente(executavel);
    return;
  }

  const servidor = {
    command: executavel,
    args: ['lsp'],
    options: { cwd: pastaDoArquivo() },
  };

  let quedas = [];
  const opcoes = {
    // Os dialetos (VisuAlg, Portugol Studio, outra linguagem) também recebem
    // diagnósticos: o servidor traduz e aponta os erros no arquivo original.
    documentSelector: [
      { scheme: 'file', language: 'gandr' },
      { scheme: 'untitled', language: 'gandr' },
      { scheme: 'file', language: 'visualg' },
      { scheme: 'file', language: 'portugol' },
      { scheme: 'file', language: 'compat' },
    ],
    initializationOptions: opcoesDoServidor(),
    synchronize: { configurationSection: 'gandr' },
    outputChannel: canal,
    errorHandler: {
      error: () => ({ action: ErrorAction.Continue }),
      closed: () => {
        const agora = Date.now();
        quedas = quedas.filter((t) => agora - t < 3 * 60 * 1000);
        quedas.push(agora);
        if (quedas.length <= 3) return { action: CloseAction.Restart };
        return {
          action: CloseAction.DoNotRestart,
          message:
            'O servidor de linguagem do Gandr parou várias vezes. Confira se a sua ' +
            'versão do gandr tem o comando "gandr lsp" e use "Gandr: Reiniciar ' +
            'servidor de linguagem" depois de corrigir.',
        };
      },
    },
    middleware: {
      // Garante que "gandr.dicas.ativas" desligado esconda as dicas (códigos
      // D0000) mesmo que o servidor ainda as envie.
      handleDiagnostics: (uri, diagnosticos, proximo) => {
        if (!configuracao().get('dicas.ativas', true)) {
          diagnosticos = diagnosticos.filter((d) => {
            const codigo = codigoDoDiagnostico(d);
            return !(codigo && /^D\d{4}$/i.test(codigo));
          });
        }
        proximo(uri, diagnosticos);
      },
    },
  };

  cliente = new LanguageClient('gandr', 'Gandr', servidor, opcoes);
  try {
    await cliente.start();
  } catch (erro) {
    canal.appendLine(`Falha ao iniciar o servidor de linguagem: ${erro && erro.message}`);
    vscode.window.showWarningMessage(
      'Não consegui iniciar o servidor de linguagem do Gandr ("gandr lsp"). ' +
        'O realce e os comandos continuam funcionando.',
    );
  }
}

async function pararCliente() {
  const atual = cliente;
  cliente = undefined;
  if (atual) {
    try {
      await atual.stop();
    } catch (_) {
      // O servidor pode já ter caído; não há o que fazer.
    }
  }
}

async function reiniciarCliente() {
  await pararCliente();
  await iniciarCliente();
}

// ---------------------------------------------------------------------------
// Execução em terminal (por meio de tarefas, que cuidam das aspas de cada
// shell e da pasta de trabalho)

/**
 * Descobre o arquivo alvo de um comando: o recebido do menu ou o do editor
 * ativo. Salva o documento antes de executar.
 */
async function arquivoAlvo(uri, idiomas = IDIOMAS) {
  let documento;
  if (uri instanceof vscode.Uri) {
    documento = vscode.workspace.textDocuments.find((d) => d.uri.toString() === uri.toString());
    if (!documento && uri.scheme === 'file') return uri;
  } else if (vscode.window.activeTextEditor) {
    documento = vscode.window.activeTextEditor.document;
  }
  if (!documento) {
    vscode.window.showInformationMessage('Abra um arquivo do Gandr para usar este comando.');
    return undefined;
  }
  if (!idiomas.includes(documento.languageId)) {
    vscode.window.showInformationMessage('Este comando funciona com arquivos do Gandr (.gandr).');
    return undefined;
  }
  if (documento.isUntitled) {
    vscode.window.showInformationMessage('Salve o arquivo antes de executá-lo.');
    return undefined;
  }
  if (documento.isDirty && !(await documento.save())) return undefined;
  return documento.uri;
}

function criarTarefa(definicao, pastaTrabalho, escopo) {
  const args = [definicao.comando];
  if (definicao.comando === 'executar' && definicao.passoAPasso) args.push('--passo-a-passo');
  if (definicao.arquivo) args.push(definicao.arquivo);
  if (definicao.comando === 'testar' && definicao.filtro) args.push('--filtro', definicao.filtro);
  const nome = definicao.comando === 'testar'
    ? (definicao.filtro ? `testar ${definicao.filtro}` : 'testar')
    : `${definicao.passoAPasso ? 'passo a passo' : 'executar'} ${path.basename(definicao.arquivo || '')}`;
  const execucao = new vscode.ShellExecution(caminhoGandr(), args, { cwd: pastaTrabalho });
  const tarefa = new vscode.Task(definicao, escopo || vscode.TaskScope.Workspace, nome, 'Gandr', execucao);
  tarefa.presentationOptions = {
    reveal: vscode.TaskRevealKind.Always,
    focus: true, // o programa pode chamar leia()
    panel: vscode.TaskPanelKind.Dedicated,
    clear: true,
    showReuseMessage: false,
  };
  if (definicao.comando === 'testar') tarefa.group = vscode.TaskGroup.Test;
  return tarefa;
}

async function rodarTarefa(definicao, uri) {
  const pastaTrabalho = pastaDoArquivo(uri);
  const pasta = uri ? vscode.workspace.getWorkspaceFolder(uri) : undefined;
  try {
    await vscode.tasks.executeTask(criarTarefa(definicao, pastaTrabalho, pasta));
  } catch (erro) {
    vscode.window.showErrorMessage(`Não consegui executar o Gandr: ${erro && erro.message}`);
  }
}

/** As lentes do servidor mandam o endereço como texto. */
function comoUri(uri) {
  if (typeof uri === 'string') {
    try {
      return vscode.Uri.parse(uri, true);
    } catch (_) {
      return undefined;
    }
  }
  return uri;
}

async function comandoExecutar(uri, passoAPasso = false) {
  uri = comoUri(uri);
  const alvo = await arquivoAlvo(uri, passoAPasso ? ['gandr'] : IDIOMAS);
  if (!alvo) return;
  await rodarTarefa({ type: 'gandr', comando: 'executar', arquivo: alvo.fsPath, passoAPasso }, alvo);
}

async function comandoTestar(uri, filtro) {
  uri = comoUri(uri);
  let alvo;
  let referencia;
  if (uri instanceof vscode.Uri && uri.scheme === 'file') {
    referencia = uri;
    const pasta = vscode.workspace.getWorkspaceFolder(uri);
    // Testar a pasta inteira do projeto não precisa de argumento.
    if (!pasta || pasta.uri.fsPath !== uri.fsPath) alvo = uri.fsPath;
  } else if (vscode.window.activeTextEditor) {
    referencia = vscode.window.activeTextEditor.document.uri;
  }
  if (!pastaDoArquivo(referencia)) {
    vscode.window.showInformationMessage('Abra uma pasta com um projeto do Gandr para rodar os testes.');
    return;
  }
  await vscode.workspace.saveAll(false);
  const definicao = { type: 'gandr', comando: 'testar', arquivo: alvo };
  if (typeof filtro === 'string' && filtro) definicao.filtro = filtro;
  await rodarTarefa(definicao, referencia);
}

/** Tarefas do Gandr no "Executar tarefa" e no tasks.json. */
const provedorTarefas = {
  provideTasks() {
    const tarefas = [];
    const pastas = vscode.workspace.workspaceFolders || [];
    for (const pasta of pastas) {
      tarefas.push(criarTarefa({ type: 'gandr', comando: 'testar' }, pasta.uri.fsPath, pasta));
    }
    const editor = vscode.window.activeTextEditor;
    if (editor && IDIOMAS.includes(editor.document.languageId) && !editor.document.isUntitled) {
      const uri = editor.document.uri;
      tarefas.push(criarTarefa(
        { type: 'gandr', comando: 'executar', arquivo: uri.fsPath },
        pastaDoArquivo(uri),
        vscode.workspace.getWorkspaceFolder(uri),
      ));
    }
    return tarefas;
  },
  resolveTask(tarefa) {
    const def = tarefa.definition;
    if (!def || (def.comando !== 'executar' && def.comando !== 'testar')) return undefined;
    const escopo = tarefa.scope;
    const pasta = escopo && typeof escopo === 'object' ? escopo.uri.fsPath : pastaDoArquivo();
    const nova = criarTarefa(def, pasta, escopo);
    nova.definition = def;
    return nova;
  },
};

// ---------------------------------------------------------------------------
// Formatação

async function comandoFormatar() {
  const editor = vscode.window.activeTextEditor;
  if (!editor || editor.document.languageId !== 'gandr') {
    vscode.window.showInformationMessage('Abra um arquivo .gandr para formatar.');
    return;
  }
  if (!cliente || cliente.state !== State.Running) {
    vscode.window.showWarningMessage(
      'A formatação usa o servidor de linguagem do Gandr, que não está rodando. ' +
        'Confira a configuração "gandr.caminho".',
    );
    return;
  }
  await vscode.commands.executeCommand('editor.action.formatDocument');
}

// ---------------------------------------------------------------------------
// Explicar erro

/** Código do diagnóstico do Gandr sob o cursor, se houver um. */
function codigoNoCursor() {
  const editor = vscode.window.activeTextEditor;
  if (!editor) return undefined;
  const posicao = editor.selection.active;
  const codigos = vscode.languages
    .getDiagnostics(editor.document.uri)
    .filter((d) => d.range.contains(posicao))
    .map(codigoDoDiagnostico)
    .filter((c) => c && CODIGO_VALIDO.test(c.toUpperCase()));
  return codigos.length > 0 ? codigos[0].toUpperCase() : undefined;
}

/** Pergunta o código, sugerindo a lista de `gandr explicar --todos`. */
async function perguntarCodigo(sugestao) {
  const lista = await rodarGandr(['explicar', '--todos'], { tempoLimite: 10000 });
  if (lista.ausente) {
    avisarExecutavelAusente(lista.caminho);
    return undefined;
  }
  const itens = lista.ok
    ? lista.saida
        .split(/\r?\n/)
        .map((linha) => /^\s*([EWD]\d{4})\s+(.*)$/i.exec(linha))
        .filter(Boolean)
        .map((m) => ({ label: m[1].toUpperCase(), description: m[2].trim() }))
    : [];

  if (itens.length === 0) {
    return vscode.window.showInputBox({
      title: 'Gandr: Explicar erro',
      prompt: 'Código do erro, aviso ou dica (por exemplo E2001)',
      value: sugestao || '',
      validateInput: (v) =>
        CODIGO_VALIDO.test(v.trim().toUpperCase()) ? undefined : 'Use o formato E2001, W0101 ou D0001.',
    });
  }

  return new Promise((resolver) => {
    const qp = vscode.window.createQuickPick();
    qp.title = 'Gandr: Explicar erro';
    qp.placeholder = 'Digite o código (por exemplo E2001) ou procure pelo título';
    qp.matchOnDescription = true;
    qp.items = itens;
    if (sugestao) {
      const item = itens.find((i) => i.label === sugestao);
      if (item) qp.activeItems = [item];
      qp.value = sugestao;
    }
    let resolvido = false;
    qp.onDidAccept(() => {
      const escolhido = qp.selectedItems[0] || qp.activeItems[0];
      const digitado = qp.value.trim().toUpperCase();
      resolvido = true;
      resolver(CODIGO_VALIDO.test(digitado) ? digitado : escolhido && escolhido.label);
      qp.hide();
    });
    qp.onDidHide(() => {
      if (!resolvido) resolver(undefined);
      qp.dispose();
    });
    qp.show();
  });
}

async function comandoExplicarErro(argumento) {
  let codigo = typeof argumento === 'string' ? argumento : undefined;
  if (!codigo) codigo = await perguntarCodigo(codigoNoCursor());
  if (!codigo) return;
  codigo = codigo.trim().toUpperCase();
  if (!CODIGO_VALIDO.test(codigo)) {
    vscode.window.showErrorMessage(`"${codigo}" não é um código do Gandr. Use o formato E2001, W0101 ou D0001.`);
    return;
  }
  const r = await rodarGandr(['explicar', codigo], { tempoLimite: 10000 });
  if (r.ausente) {
    avisarExecutavelAusente(r.caminho);
    return;
  }
  if (!r.ok) {
    vscode.window.showErrorMessage((r.saidaErro || r.saida).trim() || `O Gandr não explicou o código ${codigo}.`);
    return;
  }
  PainelExplicacao.mostrar(contextoGlobal, codigo, r.saida);
}

/** Ação rápida "Explicar E2001" nos diagnósticos do Gandr. */
const provedorAcoes = {
  provideCodeActions(_documento, _intervalo, contexto) {
    const vistos = new Set();
    const acoes = [];
    for (const d of contexto.diagnostics) {
      const codigo = codigoDoDiagnostico(d);
      if (!codigo || !CODIGO_VALIDO.test(codigo.toUpperCase()) || vistos.has(codigo)) continue;
      vistos.add(codigo);
      const acao = new vscode.CodeAction(`Explicar ${codigo.toUpperCase()}`, vscode.CodeActionKind.QuickFix);
      acao.command = { command: 'gandr.explicarErro', title: 'Explicar erro', arguments: [codigo.toUpperCase()] };
      acao.diagnostics = [d];
      acao.isPreferred = false;
      acoes.push(acao);
    }
    return acoes;
  },
};

// ---------------------------------------------------------------------------
// Trechos prontos por nível

let todosOsTrechos;

/** Os trechos do nível do arquivo (diretiva, configuração ou turma). */
const provedorTrechos = {
  provideCompletionItems(documento) {
    if (!todosOsTrechos) {
      try {
        todosOsTrechos = trechos.carregar(path.join(contextoGlobal.extensionPath, 'snippets'));
      } catch (_) {
        todosOsTrechos = {};
      }
    }
    const configurado = vscode.workspace.getConfiguration('gandr', documento.uri).get('nivel', '');
    const caminho = documento.uri.scheme === 'file' ? documento.uri.fsPath : undefined;
    const nivel = trechos.nivelDoArquivo(documento.getText(), caminho, configurado);
    const itens = [];
    for (const t of trechos.trechosDoNivel(nivel, todosOsTrechos)) {
      for (const prefixo of t.prefixos) {
        const item = new vscode.CompletionItem(
          { label: prefixo, description: t.descricao },
          vscode.CompletionItemKind.Snippet,
        );
        item.insertText = new vscode.SnippetString(t.corpo);
        item.detail = `${t.descricao} (nível ${t.nivel})`;
        item.documentation = new vscode.MarkdownString().appendCodeblock(trechos.previa(t.corpo), 'gandr');
        item.filterText = prefixo;
        item.sortText = `~${prefixo}`;
        itens.push(item);
      }
    }
    return itens;
  },
};

// ---------------------------------------------------------------------------
// Painel de memória

async function comandoMostrarMemoria(uri) {
  const alvo = await arquivoAlvo(uri, ['gandr']);
  if (!alvo) return;
  PainelMemoria.mostrar(contextoGlobal, alvo, async () => {
    const r = await rodarGandr(['rastrear', '--json', alvo.fsPath], {
      cwd: path.dirname(alvo.fsPath),
      tempoLimite: 60000,
    });
    if (r.ausente) {
      avisarExecutavelAusente(r.caminho);
      return { erro: `Executável não encontrado: ${r.caminho}` };
    }
    if (r.esgotado) {
      return { erro: 'O rastreamento demorou demais e foi interrompido (o programa espera entrada ou não termina?).' };
    }
    const texto = r.saida.trim();
    if (!texto) {
      return { erro: (r.saidaErro || 'O comando "gandr rastrear --json" não produziu nada.').trim() };
    }
    try {
      return { rastro: JSON.parse(texto), aviso: r.ok ? undefined : r.saidaErro.trim() };
    } catch (_) {
      return {
        erro: 'A saída de "gandr rastrear --json" não é um JSON válido.' +
          (r.saidaErro ? `\n\n${r.saidaErro.trim()}` : ''),
      };
    }
  });
}

// ---------------------------------------------------------------------------
// Depurador

const fabricaAdaptador = {
  createDebugAdapterDescriptor(sessao) {
    const pasta = sessao.workspaceFolder ? sessao.workspaceFolder.uri.fsPath : pastaDoArquivo();
    return new vscode.DebugAdapterExecutable(caminhoGandr(), ['dap'], { cwd: pasta });
  },
};

function configuracaoInicial() {
  return {
    type: 'gandr',
    request: 'launch',
    name: 'Gandr: executar arquivo atual',
    program: '${file}',
    stopOnEntry: false,
  };
}

const LINGUAGENS_DEPURAVEIS = ['gandr', 'visualg', 'portugol', 'compat'];

const provedorDepuracao = {
  provideDebugConfigurations() {
    return [configuracaoInicial()];
  },
  resolveDebugConfiguration(_pasta, config) {
    // F5 sem launch.json: depura o arquivo aberto.
    if (!config.type && !config.request && !config.name) {
      const editor = vscode.window.activeTextEditor;
      if (editor && LINGUAGENS_DEPURAVEIS.includes(editor.document.languageId)) {
        Object.assign(config, configuracaoInicial());
      }
    }
    // Sem "nivel" no launch.json, vale a configuração gandr.nivel.
    if (config.nivel === undefined) {
      const nivel = configuracao().get('nivel', '');
      if (nivel) config.nivel = nivel;
    }
    if (!config.program) {
      vscode.window.showInformationMessage('Abra um arquivo .gandr (ou indique "program" no launch.json) para depurar.');
      return undefined;
    }
    return config;
  },
};

// ---------------------------------------------------------------------------
// Ativação

async function activate(contexto) {
  contextoGlobal = contexto;
  canal = vscode.window.createOutputChannel('Gandr');
  contexto.subscriptions.push(canal);

  const registrar = (nome, funcao) =>
    contexto.subscriptions.push(vscode.commands.registerCommand(nome, funcao));

  registrar('gandr.executar', (uri) => comandoExecutar(uri, false));
  registrar('gandr.executarPassoAPasso', (uri) => comandoExecutar(uri, true));
  registrar('gandr.testar', (uri, filtro) => comandoTestar(uri, filtro));
  registrar('gandr.explicarErro', (codigo) => comandoExplicarErro(codigo));
  registrar('gandr.formatar', () => comandoFormatar());
  registrar('gandr.mostrarMemoria', (uri) => comandoMostrarMemoria(uri));
  registrar('gandr.reiniciarServidor', () => reiniciarCliente());
  criarTestes(contexto, caminhoGandr, canal);

  contexto.subscriptions.push(
    vscode.tasks.registerTaskProvider('gandr', provedorTarefas),
    vscode.languages.registerCompletionItemProvider({ language: 'gandr' }, provedorTrechos),
    vscode.languages.registerCodeActionsProvider({ language: 'gandr' }, provedorAcoes, {
      providedCodeActionKinds: [vscode.CodeActionKind.QuickFix],
    }),
    vscode.debug.registerDebugAdapterDescriptorFactory('gandr', fabricaAdaptador),
    vscode.debug.registerDebugConfigurationProvider('gandr', provedorDepuracao),
    vscode.debug.registerDebugConfigurationProvider(
      'gandr',
      { provideDebugConfigurations: () => [configuracaoInicial()] },
      vscode.DebugConfigurationProviderTriggerKind.Dynamic,
    ),
    vscode.workspace.onDidChangeConfiguration((e) => {
      if (
        e.affectsConfiguration('gandr.caminho') ||
        e.affectsConfiguration('gandr.nivel') ||
        e.affectsConfiguration('gandr.dicas.ativas')
      ) {
        reiniciarCliente();
      }
    }),
  );

  await iniciarCliente();
}

function deactivate() {
  return pararCliente();
}

module.exports = { activate, deactivate };
