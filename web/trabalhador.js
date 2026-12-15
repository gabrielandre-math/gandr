// Web Worker que carrega o gandr.wasm e faz o trabalho pesado fora da página.
//
// Os programas dos alunos rodam aqui: um laço infinito trava só este
// trabalhador, e o botão Parar da página encerra o trabalhador e cria outro.
//
// Mensagens da página:
//   {tipo: 'iniciar', modulo, canal}
//                               modulo: WebAssembly.Module já compilado
//                               (opcional; sem ele o trabalhador baixa o
//                               gandr.wasm); canal: SharedArrayBuffer para o
//                               `leia` interativo (só com isolamento de origem)
//   {id, op, args}              chama gandr[op](...args) ou 'testar'
// Respostas:
//   {tipo: 'pronto', versao} | {tipo: 'falhou', erro}
//   {id, ok: true, resultado} | {id, ok: false, erro}
//   {tipo: 'pedirEntrada', id, saida}
//                               o programa pediu uma linha (modo 'bloquear'):
//                               o trabalhador fica parado em Atomics.wait até a
//                               página escrever a resposta no canal
//
// O canal: Int32 [0] = estado (0 esperando, 1 linha, 2 fim da entrada),
// Int32 [1] = tamanho da linha em bytes, e a linha em UTF-8 a partir do byte 8.

/* global GandrNucleo */
importScripts('nucleo.js');

let gandr = null;
let canal = null;

/** Pede uma linha à página e espera a resposta (Atomics.wait). */
function esperarLinha(id, saida) {
  const ctl = new Int32Array(canal, 0, 2);
  Atomics.store(ctl, 0, 0);
  postMessage({ tipo: 'pedirEntrada', id, saida });
  Atomics.wait(ctl, 0, 0);
  if (Atomics.load(ctl, 0) === 2) return null;
  const n = Atomics.load(ctl, 1);
  return new TextDecoder().decode(new Uint8Array(canal, 8, n).slice());
}

/**
 * Executa com `leia` interativo. modo 'bloquear' espera cada resposta pelo
 * canal; 'reexecutar' para no primeiro pedido sem resposta (a página roda de
 * novo com as respostas acumuladas); qualquer outro não pergunta.
 */
function executarInterativo(id, projeto, entrada, limite, opcoes = {}) {
  let pedirLinha = null;
  if (opcoes.modo === 'bloquear' && canal) pedirLinha = (saida) => esperarLinha(id, saida);
  else if (opcoes.modo === 'reexecutar') pedirLinha = () => undefined;
  return gandr.executarInterativo(projeto, entrada, limite, { ...opcoes, pedirLinha });
}
let avisarPronto;
const pronto = new Promise((resolver) => {
  avisarPronto = resolver;
});

async function carregar(modulo) {
  try {
    if (!(modulo instanceof WebAssembly.Module)) {
      const resposta = await fetch('gandr.wasm');
      if (!resposta.ok) throw new Error(`não consegui baixar gandr.wasm (HTTP ${resposta.status})`);
      modulo = await WebAssembly.compile(await resposta.arrayBuffer());
    }
    gandr = GandrNucleo.criarGandr(modulo);
    const versao = gandr.versao();
    postMessage({ tipo: 'pronto', versao });
  } catch (e) {
    postMessage({ tipo: 'falhou', erro: String((e && e.message) || e) });
  }
  avisarPronto();
}

/**
 * Roda os testes públicos de um exercício. A saída precisa ser exatamente a
 * esperada (espaços e quebras de linha contam) e o programa não pode parar
 * com erro.
 */
function testar(codigo, testes, limite) {
  return (testes || []).map((t, i) => {
    const r = gandr.executar(codigo, t.entrada || '', limite || 0, 12345);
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
  });
}

onmessage = async (evento) => {
  const m = evento.data || {};
  if (m.tipo === 'iniciar') {
    if (typeof SharedArrayBuffer === 'function' && m.canal instanceof SharedArrayBuffer) canal = m.canal;
    carregar(m.modulo);
    return;
  }
  await pronto;
  if (!gandr) {
    postMessage({ id: m.id, ok: false, erro: 'o Gandr não carregou neste navegador' });
    return;
  }
  try {
    let resultado;
    if (m.op === 'testar') resultado = testar(...m.args);
    else if (m.op === 'executarInterativo') resultado = executarInterativo(m.id, ...m.args);
    else if (typeof gandr[m.op] === 'function') resultado = gandr[m.op](...m.args);
    else throw new Error(`operação desconhecida: ${m.op}`);
    postMessage({ id: m.id, ok: true, resultado });
  } catch (e) {
    postMessage({ id: m.id, ok: false, erro: String((e && e.message) || e) });
  }
};
