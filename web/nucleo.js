// Ponte entre o JavaScript e o gandr.wasm (sem bibliotecas).
//
// Protocolo do ABI (detalhes em crates/gandr_web/src/abi.rs):
//   - texto de entrada: alocar(n), copiar os n bytes UTF-8, passar (ptr, n),
//     liberar(ptr, n) depois da chamada;
//   - resposta: ponteiro r para [4 bytes de tamanho n, little-endian][n bytes UTF-8],
//     devolvido com liberar(r, 4 + n);
//   - números vão como f64 (0 ou negativo: use o padrão).
//
// Serve ao Web Worker (importScripts) e aos testes no Node (require).

(function (raiz) {
  'use strict';

  const codificador = new TextEncoder();
  const decodificador = new TextDecoder();

  /**
   * Cria a ponte a partir de um WebAssembly.Module já compilado.
   * Se o .wasm parar com um erro interno (armadilha), a instância é recriada
   * na próxima chamada, para um programa com problema não estragar os seguintes.
   */
  function criarGandr(modulo) {
    let ex = null;
    // Quem responde aos pedidos de linha do `leia` interativo durante uma
    // chamada a executarInterativo: (texto escrito desde o último pedido) ->
    // linha (texto), null (fim da entrada) ou undefined (ainda não há resposta).
    let pedirAtual = null;

    function pedirLinha(p, n, buf, cap) {
      const e = ex;
      const novo = decodificador.decode(new Uint8Array(e.memory.buffer, p, n).slice());
      const r = pedirAtual ? pedirAtual(novo) : null;
      if (r === undefined) return -2;
      if (r === null) return -1;
      const bytes = codificador.encode(String(r)).subarray(0, cap);
      new Uint8Array(e.memory.buffer, buf, bytes.length).set(bytes);
      return bytes.length;
    }

    function instancia() {
      if (!ex) ex = new WebAssembly.Instance(modulo, { gandr: { pedir_linha: pedirLinha } }).exports;
      return ex;
    }

    function passar(e, texto) {
      const bytes = codificador.encode(String(texto ?? ''));
      const p = e.alocar(bytes.length);
      new Uint8Array(e.memory.buffer, p, bytes.length).set(bytes);
      return [p, bytes.length];
    }

    function receber(e, r) {
      const n = new DataView(e.memory.buffer).getUint32(r, true);
      const texto = decodificador.decode(new Uint8Array(e.memory.buffer, r + 4, n).slice());
      e.liberar(r, 4 + n);
      return texto;
    }

    /** Chama uma exportação com textos e números; devolve o texto da resposta. */
    function chamarTexto(nome, textos, numeros = []) {
      const e = instancia();
      const pares = [];
      try {
        for (const t of textos) pares.push(passar(e, t));
        const args = [];
        for (const [p, n] of pares) args.push(p, n);
        for (const x of numeros) args.push(Number(x) || 0);
        return receber(e, e[nome](...args));
      } catch (erro) {
        ex = null; // a memória pode ter ficado num estado ruim: recomeça
        throw new Error(`erro interno do Gandr ao chamar ${nome}: ${erro && erro.message ? erro.message : erro}`);
      } finally {
        if (ex) for (const [p, n] of pares) e.liberar(p, n);
      }
    }

    function chamar(nome, textos, numeros) {
      const r = JSON.parse(chamarTexto(nome, textos, numeros));
      if (r && typeof r === 'object' && !Array.isArray(r) && typeof r.erro_interno === 'string') {
        throw new Error(r.erro_interno);
      }
      return r;
    }

    /** Projeto como texto JSON: aceita o objeto do editor ou um texto já pronto. */
    const textoDoProjeto = (p) => (typeof p === 'string' ? p : JSON.stringify(p));

    function prepararExecucao(semente, relogio) {
      const e = instancia();
      e.definir_relogio(relogio ?? Date.now());
      e.definir_semente(semente ?? Math.floor(Math.random() * 2 ** 52));
    }

    return {
      versao: () => {
        const e = instancia();
        return receber(e, e.versao());
      },
      verificar: (codigo) => chamar('verificar', [codigo]),
      executar: (codigo, entrada, limite, semente) => {
        prepararExecucao(semente);
        return chamar('executar', [codigo, entrada], [limite || 0]);
      },
      rastrear: (codigo, entrada, maxPassos, semente) => {
        prepararExecucao(semente);
        return chamar('rastrear', [codigo, entrada], [maxPassos || 0]);
      },
      formatar: (codigo) => chamar('formatar', [codigo]),
      diagramaClasses: (codigo) => chamar('diagrama_classes', [codigo]),
      fluxograma: (codigo, funcao) => chamar('fluxograma', [codigo, funcao || '']),
      funcoes: (codigo) => chamar('funcoes', [codigo]),
      traduzir: (dialeto, codigo) => chamar('traduzir', [dialeto, codigo]),
      explicar: (codigoErro) => chamar('explicar', [codigoErro]),
      usosProibidos: (codigo, nomes) => chamar('usos_proibidos', [codigo, JSON.stringify(nomes || [])]),
      // projetos de vários arquivos: {principal, arquivos: {caminho: texto}}
      verificarProjeto: (projeto) => chamar('verificar_projeto', [textoDoProjeto(projeto)]),
      // tradução para outra linguagem: alvo é 'python' ou 'javascript'
      traduzirProjeto: (projeto, alvo) => chamar('traduzir_projeto', [textoDoProjeto(projeto), alvo]),
      executarProjeto: (projeto, entrada, limite, semente) => {
        prepararExecucao(semente);
        return chamar('executar_projeto', [textoDoProjeto(projeto), entrada], [limite || 0]);
      },
      rastrearProjeto: (projeto, entrada, maxPassos, semente) => {
        prepararExecucao(semente);
        return chamar('rastrear_projeto', [textoDoProjeto(projeto), entrada], [maxPassos || 0]);
      },
      // `leia` interativo. opcoes: { respostas (linhas já respondidas),
      // pedirLinha (veja pedirAtual; sem ela o programa não pergunta),
      // semente, relogio (os dois fixos para a reexecução dar o mesmo resultado) }
      executarInterativo: (projeto, entrada, limite, opcoes = {}) => {
        prepararExecucao(opcoes.semente, opcoes.relogio);
        pedirAtual = opcoes.pedirLinha || null;
        try {
          return chamar(
            'executar_interativo',
            [textoDoProjeto(projeto), entrada, JSON.stringify(opcoes.respostas || [])],
            [opcoes.pedirLinha ? 1 : 0, limite || 0],
          );
        } finally {
          pedirAtual = null;
        }
      },
      // árvore de chamadas de uma execução (SVG)
      arvoreChamadas: (projeto, entrada, maximo, semente) => {
        prepararExecucao(semente);
        return chamar('arvore_chamadas', [textoDoProjeto(projeto), entrada], [maximo || 0]);
      },
      // terminal: a sessão fica viva enquanto esta instância do .wasm existir
      replAvaliar: (texto, limite) => {
        prepararExecucao();
        return chamar('repl_avaliar', [texto], [limite || 0]);
      },
      replReiniciar: () => chamar('repl_reiniciar', []),
      // `arquivo` vazio roda todos os *.teste.gandr do projeto
      testarProjeto: (projeto, arquivo, filtro, limite, semente) => {
        prepararExecucao(semente);
        return chamar('testar_projeto', [textoDoProjeto(projeto), arquivo || '', filtro || ''], [limite || 0]);
      },
    };
  }

  const api = { criarGandr };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  else raiz.GandrNucleo = api;
})(typeof self !== 'undefined' ? self : this);
