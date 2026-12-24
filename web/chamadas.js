// As operações do núcleo do Gandr, uma vez só, para os dois transportes:
// o gandr.wasm no navegador (nucleo.js) e o processo nativo do app de
// computador (web/ui/src/nativo.ts, que fala com desktop/src-tauri).
//
// Cada operação recebe os argumentos da página e devolve a chamada:
//   nome      função do núcleo (a exportação do .wasm, o nome em despachar.rs)
//   textos    textos, na ordem da exportação
//   numeros   números depois dos textos (0: use o padrão)
//   sorteia   a execução usa o relógio e a semente do aleatório
//   semente   semente pedida (null: uma nova a cada execução)
//   relogio   hora fixa em milissegundos (null: a hora atual)
//   texto     a resposta é texto puro, não JSON
//   perguntar o programa pede linhas à página durante o `leia`
//   transmitir a saída vem aos pedaços durante a execução (executarInterativo
//             com opcoes.transmitir); a resposta volta sem a saída
//
// Serve à página (<script>), ao Web Worker (importScripts) e aos testes no
// Node (require).

(function (raiz) {
  'use strict';

  /** Projeto como texto JSON: aceita o objeto do editor ou um texto já pronto. */
  const textoDoProjeto = (p) => (typeof p === 'string' ? p : JSON.stringify(p));
  const n = (x) => Number(x) || 0;
  const s = (x) => (x === undefined || x === null ? null : Number(x));

  function chamada(nome, textos, numeros, extra) {
    return Object.assign({ nome, textos: textos.map((t) => String(t ?? '')), numeros: numeros || [], sorteia: false, semente: null, relogio: null, texto: false, perguntar: false, transmitir: false }, extra || {});
  }
  const sorteio = (semente, relogio) => ({ sorteia: true, semente: s(semente), relogio: s(relogio) });

  const operacoes = {
    versao: () => chamada('versao', [], [], { texto: true }),
    verificar: (codigo) => chamada('verificar', [codigo]),
    executar: (codigo, entrada, limite, semente) => chamada('executar', [codigo, entrada], [n(limite)], sorteio(semente)),
    rastrear: (codigo, entrada, maxPassos, semente) => chamada('rastrear', [codigo, entrada], [n(maxPassos)], sorteio(semente)),
    formatar: (codigo) => chamada('formatar', [codigo]),
    diagramaClasses: (codigo) => chamada('diagrama_classes', [codigo]),
    fluxograma: (codigo, funcao) => chamada('fluxograma', [codigo, funcao || '']),
    funcoes: (codigo) => chamada('funcoes', [codigo]),
    traduzir: (dialeto, codigo) => chamada('traduzir', [dialeto, codigo]),
    explicar: (codigoErro) => chamada('explicar', [codigoErro]),
    usosProibidos: (codigo, nomes) => chamada('usos_proibidos', [codigo, JSON.stringify(nomes || [])]),
    // projetos de vários arquivos: {principal, arquivos: {caminho: texto}}
    verificarProjeto: (projeto) => chamada('verificar_projeto', [textoDoProjeto(projeto)]),
    // servidor de linguagem: completar, assinatura, hover, definição e
    // renomear no arquivo ativo; params é o do protocolo sem textDocument
    lsp: (projeto, ativo, metodo, params) =>
      chamada('lsp', [textoDoProjeto(projeto), ativo, metodo, JSON.stringify(params || {})]),
    // tradução para outra linguagem: alvo é 'python' ou 'javascript'
    traduzirProjeto: (projeto, alvo) => chamada('traduzir_projeto', [textoDoProjeto(projeto), alvo]),
    executarProjeto: (projeto, entrada, limite, semente) =>
      chamada('executar_projeto', [textoDoProjeto(projeto), entrada], [n(limite)], sorteio(semente)),
    rastrearProjeto: (projeto, entrada, maxPassos, semente) =>
      chamada('rastrear_projeto', [textoDoProjeto(projeto), entrada], [n(maxPassos)], sorteio(semente)),
    // linha do tempo de programas longos: grava uma vez e guarda no
    // trabalhador de execução; os passos e o teste de mesa vêm aos pedaços
    viagemGravar: (projeto, entrada, maxPassos, semente) =>
      chamada('viagem_gravar', [textoDoProjeto(projeto), entrada], [n(maxPassos)], sorteio(semente)),
    viagemPassos: (de, quantos) => chamada('viagem_passos', [], [n(de), n(quantos)]),
    viagemMesa: (de, maximo) => chamada('viagem_mesa', [], [n(de), n(maximo)]),
    viagemCsv: () => chamada('viagem_csv', []),
    // fluxograma vivo: funcao vazia segue a que está rodando; tenho é a
    // chave do desenho que a página já mostra (o svg só volta se mudar)
    viagemFluxo: (passo, funcao, tenho) => chamada('viagem_fluxo', [funcao || '', tenho || ''], [n(passo)]),
    // o quadro com todos os fluxogramas: tenho são as chaves dos desenhos
    // que a página já tem (o svg delas não volta)
    viagemFluxos: (passo, tenho) => chamada('viagem_fluxos', [(tenho || []).join('\n')], [n(passo)]),
    // próxima parada (linha marcada ou pausar()); alvos: [{linha, arquivo,
    // condicao?, contagem?, registro?}]; volta também as mensagens dos
    // pontos de registro do caminho
    viagemProcurar: (de, paraTras, alvos) =>
      chamada(
        'viagem_procurar',
        [(alvos || []).map((a) => [a.linha, a.arquivo, a.condicao, a.contagem, a.registro].map((x) => String(x ?? '').replace(/[\t\n]/g, ' ')).join('\t')).join('\n')],
        [n(de), paraTras ? 1 : 0],
      ),
    // o valor de expressões no passo (observação e valor sob o mouse)
    viagemAvaliar: (passo, expressoes) => chamada('viagem_avaliar', [(expressoes || []).map((e) => String(e).replace(/\n/g, ' ')).join('\n')], [n(passo)]),
    // os passos do aluno com as contas de cada um, para o modo de assistir
    viagemCenas: (de, quantos) => chamada('viagem_cenas', [], [n(de), n(quantos)]),
    // a conta da linha por partes: o valor de cada pedaço da expressão
    viagemPartes: (passo) => chamada('viagem_partes', [], [n(passo)]),
    viagemFechar: () => chamada('viagem_fechar', []),
    // `leia` interativo. opcoes: { respostas (linhas já respondidas), pedirLinha
    // (quem responde aos pedidos; sem ela o programa não pergunta), semente,
    // relogio (os dois fixos para a reexecução dar o mesmo resultado),
    // transmitir (a saída vem aos pedaços para aoPedaco(tipo, bytes)) }
    executarInterativo: (projeto, entrada, limite, opcoes = {}) =>
      chamada(
        'executar_interativo',
        [textoDoProjeto(projeto), entrada, JSON.stringify(opcoes.respostas || [])],
        [opcoes.pedirLinha ? 1 : 0, n(limite)],
        Object.assign(sorteio(opcoes.semente, opcoes.relogio), { perguntar: !!opcoes.pedirLinha, transmitir: !!opcoes.transmitir }),
      ),
    // árvore de chamadas de uma execução (SVG)
    arvoreChamadas: (projeto, entrada, maximo, semente) =>
      chamada('arvore_chamadas', [textoDoProjeto(projeto), entrada], [n(maximo)], sorteio(semente)),
    // aba Big O: as funções com o palpite pela leitura e a medida de uma
    // função num caso (aleatoria, ordenada, invertida, n ou gerada)
    complexidadeFuncoes: (projeto) => chamada('complexidade_funcoes', [textoDoProjeto(projeto)]),
    complexidadeMedir: (projeto, funcao, caso) =>
      chamada('complexidade_medir', [textoDoProjeto(projeto), funcao, caso]),
    // UML 2.5: os 14 diagramas e um diagrama gerado do código ou de uma
    // execução (foco: método, Classe.método, sacar#2, classe ou Classe.campo)
    umlTipos: () => chamada('uml_tipos', []),
    umlGerar: (projeto, tipo, foco, entrada, semente) =>
      chamada('uml_gerar', [textoDoProjeto(projeto), tipo, foco || '', entrada || ''], [], sorteio(semente)),
    // ajuda da IA: o núcleo monta o pedido HTTP e lê a resposta; quem envia
    // é o transporte (fetch na página, Rust no app), que guarda a chave
    iaProvedores: () => chamada('ia_provedores', []),
    iaRequisicao: (pedido) => chamada('ia_requisicao', [typeof pedido === 'string' ? pedido : JSON.stringify(pedido)]),
    iaResposta: (provedor, nivel, corpo, status, insistiu) =>
      chamada('ia_resposta', [provedor, nivel, corpo], [n(status), insistiu ? 1 : 0]),
    iaModelosRequisicao: (provedor, endereco) => chamada('ia_modelos_requisicao', [provedor, endereco || '']),
    iaModelosResposta: (provedor, corpo, status) => chamada('ia_modelos_resposta', [provedor, corpo], [n(status)]),
    iaSemConexao: (provedor, endereco, demorou) => chamada('ia_sem_conexao', [provedor, endereco || ''], [demorou ? 1 : 0]),
    // terminal: a sessão fica viva enquanto o trabalhador existir
    replAvaliar: (texto, limite) => chamada('repl_avaliar', [texto], [n(limite)], sorteio()),
    replReiniciar: () => chamada('repl_reiniciar', []),
    // `arquivo` vazio roda todos os *.teste.gandr do projeto
    testarProjeto: (projeto, arquivo, filtro, limite, semente) =>
      chamada('testar_projeto', [textoDoProjeto(projeto), arquivo || '', filtro || ''], [n(limite)], sorteio(semente)),
  };

  /**
   * Monta a API do núcleo sobre um transporte: chamar(c) recebe a chamada e
   * devolve o texto da resposta (ou uma Promise dele, no transporte nativo).
   * As respostas JSON com erro_interno viram exceção.
   */
  function criarApi(transporte) {
    const ler = (c, texto) => {
      if (c.texto) return texto;
      const r = JSON.parse(texto);
      if (r && typeof r === 'object' && !Array.isArray(r) && typeof r.erro_interno === 'string') throw new Error(r.erro_interno);
      return r;
    };
    const api = {};
    for (const [op, montar] of Object.entries(operacoes)) {
      api[op] = (...args) => {
        const c = montar(...args);
        const opcoes = op === 'executarInterativo' ? args[3] || {} : {};
        const r = transporte(c, opcoes.pedirLinha || null, opcoes.aoPedaco || null);
        return r && typeof r.then === 'function' ? r.then((t) => ler(c, t)) : ler(c, r);
      };
    }
    return api;
  }

  /**
   * Testes públicos de um exercício: a saída precisa ser exatamente a
   * esperada (espaços e quebras de linha contam) e o programa não pode parar
   * com erro. Todos rodam com a semente 12345, no navegador e no computador.
   */
  function resultadoDoTeste(t, i, r) {
    const esperado = String(t.saida ?? '');
    const obtido = r.saida || '';
    return {
      nome: t.nome || `teste ${i + 1}`,
      peso: Number.isFinite(Number(t.peso)) ? Number(t.peso) : 1,
      entrada: t.entrada || '',
      esperado,
      obtido,
      compilou: r.compilou,
      erro: r.erro,
      diagnosticos: (r.diagnosticos || []).filter((d) => d.severidade === 'erro'),
      passou: r.compilou && !r.erro && obtido === esperado,
    };
  }
  const SEMENTE_DOS_TESTES = 12345;

  const api = { operacoes, criarApi, textoDoProjeto, resultadoDoTeste, SEMENTE_DOS_TESTES };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  else raiz.GandrChamadas = api;
})(typeof self !== 'undefined' ? self : this);
