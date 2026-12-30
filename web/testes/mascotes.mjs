// O mascote nas telas do editor, num navegador de verdade: a abertura, a saída vazia, o erro, a busca sem resultado, o
// Aprender, o exercício certo e errado, a prova, a queda da internet e a escolha nas Preferências. E que ele some quando
// a pessoa desliga ou está em prova, e para de gastar quando não há novidade.
//
//   sh web/montar.sh
//   node web/testes/mascotes.mjs [pasta-das-capturas]
import { readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { abrirNavegador, esperar } from './navegador-webkit.mjs';

let falhas = 0;
let total = 0;
function confere(cond, mensagem, detalhe) {
  total++;
  if (cond) return;
  falhas++;
  console.log(`FALHOU: ${mensagem}${detalhe === undefined ? '' : `\n  ${JSON.stringify(detalhe)}`}`);
}
const dist = join(import.meta.dirname, '../dist');
// PARTE=1/3 roda só um terço dos lugares, para três rodarem ao mesmo tempo
const [parte, partes] = (process.env.PARTE || '1/1').split('/').map(Number);
const PAGINA = join(dist, `teste-mascotes-${parte}.html`);
const LENTA = join(dist, `teste-mascotes-lenta-${parte}.html`);

/** A prova de mentira, a rede que cai, e um contador do que os mascotes desenham. Roda dentro da página. */
function deMentira() {
  window.desenhos = 0;
  const limpa = CanvasRenderingContext2D.prototype.clearRect;
  CanvasRenderingContext2D.prototype.clearRect = function (...a) {
    if (this.canvas.closest('.mascote')) window.desenhos++;
    return limpa.apply(this, a);
  };
  window.semRede = (sim) => {
    Object.defineProperty(navigator, 'onLine', { configurable: true, get: () => !sim });
    dispatchEvent(new Event(sim ? 'offline' : 'online'));
  };
  if (!/atividade=/.test(location.search)) return;
  const deVerdade = window.fetch;
  const agora = () => Date.now() / 1000;
  const inicio = agora() - 600;
  let acabou = false;
  const questao = { formato: 'gandr-exercicio-1', titulo: 'Troca de valores', nivel: 'algoritmos1', enunciado: 'Leia dois inteiros `a` e `b`, troque os valores e escreva os dois.', funcoes_proibidas: [], modo_prova: true, testes: [{ nome: 'exemplo 1', entrada: '3\n8\n', saida: '8 3\n', peso: 1 }] };
  window.fetch = async (url, o) => {
    const u = String(url?.url || url);
    const sai = (j) => new Response(JSON.stringify(j), { status: 200 });
    if (/\/conta\/api\/eu/.test(u)) return sai({ csrf: 'x' });
    if (!/\/atividade|\/a\//.test(u)) return deVerdade(url, o);
    if (/terminar/.test(u)) { acabou = true; return sai({}); }
    if (/info/.test(u)) return sai({ id: 7, tipo: 'prova', titulo: 'Prova 1', prazo: null, nota_maxima: 10, tentativas: 1, aceita_atraso: false, desconto: 0, papel: 'aluno', momento: 'aberta', agora: agora(), turma: { id: 't', titulo: 'Algoritmos 1' } });
    if (/exercicio/.test(u)) return sai(questao);
    if (/entregar/.test(u)) return sai({ nota: 10, maximo: 10, mensagem: '', guardada: true });
    if (/dicas/.test(u)) return sai({ dicas: [] });
    if (/evento/.test(u)) return sai({});
    return sai({ titulo: 'Prova 1', agora: agora(), inicio, fim: inicio + 4200, aberta: !acabou, terminou: acabou, bloquear_colar: false, questoes: [{ id: 'q1', titulo: 'Troca de valores' }] });
  };
}
// sem barra de rolagem: a do WebKit do Linux fica um segundo por cima do que abrir na frente dela
const html = readFileSync(join(dist, 'index.html'), 'utf8').replace('<head>', `<head><script>(${deMentira})()</script><style>::-webkit-scrollbar{display:none}</style>`);
writeFileSync(PAGINA, html);
// a mesma página, com um editor que nunca chega: só a abertura
writeFileSync(LENTA, html.replace(/<script[^>]*src="\.?\/?app\.js"[^>]*><\/script>/, ''));

const pasta = process.argv[2] || '';
const nav = await abrirNavegador({ capturas: pasta, porta: 8207 + parte });
let onde = 'window';
const no = (corpo, ...args) => nav.rodar(`(...a) => { const j = ${onde}, d = j.document; return (${corpo})(j, d, ...a); }`, ...args);
const ate = (corpo, oQue, ms = 15000, ...args) => nav.ate(`(...a) => { const j = ${onde}, d = j.document; return (${corpo})(j, d, ...a); }`, oQue, ms, ...args);
const tem = (q) => no(`(j, d, q) => !!d.querySelector(q)`, q);
const quantos = () => no(`(j, d) => d.querySelectorAll('.mascote-aqui canvas').length`);
const clicar = async (q) => {
  await ate(`(j, d, q) => !!d.querySelector(q)`, `achar ${q}`, 8000, q);
  await no(`(j, d, q) => { const b = d.querySelector(q); b.focus?.(); b.click(); }`, q);
};
/** O botão com este texto. */
const apertar = (t) => ate(`(j, d, t) => { const b = [...d.querySelectorAll('button, [role=menuitem]')].find((x) => x.offsetParent && x.textContent.trim() === t && !x.disabled); if (b) { b.focus(); b.click(); } return !!b; }`, `o botão ${t}`, 8000, t);
const escrever = (q, v) => no(`(j, d, q, v) => { const i = d.querySelector(q); i.focus(); Object.getOwnPropertyDescriptor(i.constructor.prototype, 'value').set.call(i, v); i.dispatchEvent(new j.Event('input', { bubbles: true })); }`, q, v);

let opcoes = {};
/** Abre o editor: `guarda` são as chaves do navegador que o cenário precisa. */
async function abrir({ telefone = false, tema = 'claro', pref = {}, busca = '', guarda = {}, animado = false, manter = false } = {}) {
  opcoes = { telefone, tema };
  onde = 'window';
  await nav.abrir('/versao.json');
  await nav.rodar(`(tema, pref, guarda, manter) => {
    if (!manter) localStorage.clear();
    localStorage.setItem('gandr.preferencias', JSON.stringify({ guiaVisto: true, ...pref }));
    localStorage.setItem('gandr.tema', tema);
    for (const [k, v] of Object.entries(guarda)) localStorage.setItem(k, v);
  }`, tema, { reduzirAnimacoes: !animado, ...pref }, guarda, manter);
  const endereco = `teste-mascotes-${parte}.html${busca}`;
  if (telefone) {
    await nav.rodar(`(e) => { document.body.innerHTML = '<iframe id="telefone" src="' + e + '" style="border:0;width:390px;height:780px"></iframe>'; document.body.style.margin = 0; }`, endereco);
    onde = `document.getElementById('telefone').contentWindow`;
  } else await nav.abrir(`/${endereco}`);
  await ate(`(j, d) => !!d.querySelector('.app') && !!d.querySelector('#btExecutar:not([disabled]), .bt-executar:not([disabled])')`, 'o editor abrir', 30000);
  await esperar(400);
}
/** O programa do projeto aberto, pela próxima carga da página. */
async function comCodigo(codigo, op) {
  await abrir(op);
  const guarda = await no(`(j, d, codigo) => { const k = Object.keys(j.localStorage).find((k) => k.startsWith('gandr.projeto.')); const p = JSON.parse(j.localStorage[k]); p.arquivos[0].texto = codigo; return { [k]: JSON.stringify(p) }; }`, codigo);
  await abrir({ ...op, guarda, manter: true });
}
const executar = () => no(`(j, d) => { d.body.dispatchEvent(new j.KeyboardEvent('keydown', { key: 'Enter', ctrlKey: true, bubbles: true, cancelable: true })); }`);
const paleta = () => no(`(j, d) => { d.body.dispatchEvent(new j.KeyboardEvent('keydown', { key: 'k', ctrlKey: true, bubbles: true, cancelable: true })); }`);
const foto = (nome) => nav.foto(`${nome}-${opcoes.telefone ? 'celular' : 'computador'}-${opcoes.tema}${opcoes.fora ? '-desligado' : ''}`);
async function cenario(nome, f) {
  try {
    await f();
  } catch (e) {
    confere(false, nome, String(e.message || e));
    await nav.foto(`falha-${nome.replace(/[^a-z]+/gi, '-').slice(0, 30)}`);
  }
}

const PARA = 'var nota = 7;\nvar alunos = 0;\nescreva(nota / alunos);\n';
const TROCA = 'var a = inteiro(leia());\nvar b = inteiro(leia());\nescreva("${b} ${a}");\n';
const EXERCICIO = '?exercicio=algoritmos1/01_variaveis/01_troca';
/** Cada lugar: como chegar, e o que ele mostra lá. */
const LUGARES = {
  async 'saida-vazia'(op) {
    await abrir(op);
    if (op.telefone) await no(`(j, d) => [...d.querySelectorAll('.barra-telefone button')].find((b) => /Saída|Resultado/.test(b.textContent))?.click()`);
    await ate(`(j, d) => /Nenhuma saída ainda/.test(d.body.textContent)`, 'a saída vazia');
  },
  async erro(op) {
    await comCodigo(PARA, op);
    await executar();
    await ate(`(j, d) => !!d.querySelector('#erroExecucao .caixa-erro')`, 'o erro', 20000);
  },
  async busca(op) {
    await abrir(op);
    await paleta();
    await ate(`(j, d) => !!d.querySelector('.paleta input')`, 'a paleta');
    await escrever('.paleta input', 'zzzzqq');
    await ate(`(j, d) => !!d.querySelector('.paleta-vazio')`, 'nada encontrado');
  },
  async aprender(op) {
    await abrir(op);
    await no(`(j, d) => d.body.dispatchEvent(new j.KeyboardEvent('keydown', { key: 'F1', bubbles: true, cancelable: true }))`);
    await ate(`(j, d) => !!d.querySelector('.ap-inicio')`, 'o Aprender', 20000);
  },
  async 'aprender-busca'(op) {
    await LUGARES.aprender(op);
    await escrever('.ap-busca input', 'zzzzqq');
    await ate(`(j, d) => !!d.querySelector('.ap-achados-vazio')`, 'nada no Aprender');
  },
  async 'fim-do-capitulo'(op) {
    await LUGARES.aprender(op);
    await clicar('.ap-sumario-parte li button');
    await ate(`(j, d) => !!d.querySelector('.ap-fim')`, 'o fim do tópico');
    await esperar(300);
    await no(`(j, d) => d.querySelector('.ap-fim').scrollIntoView({ block: 'center', behavior: 'instant' })`);
  },
  async 'exercicio-errado'(op) {
    await abrir({ ...op, busca: EXERCICIO });
    await ate(`(j, d) => !!d.querySelector('#exTitulo')`, 'o exercício');
    await apertar('Testar');
    await ate(`(j, d) => !!d.querySelector('#exResumo.falhou')`, 'os testes falharem', 20000);
    await no(`(j, d) => d.querySelector('#exResumo').scrollIntoView({ block: 'center', behavior: 'instant' })`);
  },
  async 'exercicio-certo'(op) {
    await abrir({ ...op, busca: EXERCICIO });
    await ate(`(j, d) => !!d.querySelector('#exTitulo')`, 'o exercício');
    if (op.telefone) await no(`(j, d) => [...d.querySelectorAll('.barra-telefone button')].find((b) => /Código/.test(b.textContent))?.click()`);
    await no(`(j, d, t) => { const v = d.querySelector('.cm-content').cmView?.view ?? d.querySelector('.cm-content').cmTile?.view; v.dispatch({ changes: { from: 0, to: v.state.doc.length, insert: t } }); }`, TROCA);
    if (op.telefone) await no(`(j, d) => [...d.querySelectorAll('.barra-telefone button')].find((b) => /Exercício/.test(b.textContent))?.click()`);
    await apertar('Testar');
    await ate(`(j, d) => !!d.querySelector('#exResolvido')`, 'resolver', 20000);
    await no(`(j, d) => d.querySelector('#exResolvido').scrollIntoView({ block: 'center', behavior: 'instant' })`);
  },
  async 'sem-internet'(op) {
    await abrir(op);
    await no(`(j) => j.semRede(true)`);
    await ate(`(j, d) => /Você está sem internet/.test(d.querySelector('[data-sonner-toaster]')?.textContent || '')`, 'o aviso');
  },
  async preferencias(op) {
    await abrir(op);
    await paleta();
    await escrever('.paleta input', 'preferências');
    await esperar(150);
    await no(`(j, d) => [...d.querySelectorAll('.paleta-item')].find((x) => /Preferências/.test(x.textContent)).click()`);
    await ate(`(j, d) => !!d.querySelector('#secaoMascote .mascotes-pref')`, 'a seção do mascote');
    await no(`(j, d) => d.querySelector('#secaoMascote').scrollIntoView({ block: 'start', behavior: 'instant' })`);
  },
};

try {
  const todos = Object.keys(LUGARES).filter((_, i) => i % partes === parte - 1);
  const pref = { mascote: 'balao', mascoteNomes: { balao: 'Caju' } };
  for (const nome of todos) {
    for (const op of [{ pref }, { pref, tema: 'escuro' }, { pref, telefone: true }, ...(pasta ? [{ pref, telefone: true, tema: 'escuro' }] : [])]) {
      await cenario(`${nome} ${op.telefone ? 'no celular' : ''}`, async () => {
        await LUGARES[nome](op);
        await ate(`(j, d) => [...d.querySelectorAll('.mascote canvas')].some((x) => x.offsetParent && x.width > 60)`, 'o mascote desenhar', 8000);
        await esperar(500);
        await foto(nome);
        const fora = await no(`(j, d) => [...d.querySelectorAll('.mascote-aqui')].filter((x) => x.offsetParent).map((x) => x.getBoundingClientRect()).filter((r) => r.left < 0 || r.right > j.innerWidth + 1).length`);
        const naAreaDoCodigo = await tem('.cm-editor .mascote');
        const rolaDeLado = await no(`(j, d) => { for (let e = d.querySelector('.mascote-aqui'); e; e = e.parentElement) if (/auto|scroll/.test(j.getComputedStyle(e).overflowX) && e.scrollWidth > e.clientWidth + 1) return e.className; return ''; }`);
        const aVista = await no(`(j, d) => [...d.querySelectorAll('.mascote-aqui')].filter((x) => x.offsetParent && j.getComputedStyle(x).opacity > 0.05).length`);
        confere(aVista === (nome === 'preferencias' ? 0 : 1), `${nome}: um mascote por vez`, aVista);
        if (nome === 'erro') confere(await no(`(j, d) => d.querySelector('.sugestao svg').getBoundingClientRect().width >= 13`), 'a lâmpada da sugestão tem o tamanho dela');
        if (op.telefone && /exercicio|saida/.test(nome)) {
          const bts = await no(`(j, d) => [...d.querySelectorAll('.topo-meio .bt')].map((b) => { const r = b.getBoundingClientRect(), e = j.getComputedStyle(b); return { e: r.left, d: r.right, cantos: [e.borderTopLeftRadius, e.borderTopRightRadius, e.borderBottomRightRadius] }; })`);
          const solto = bts.slice(2);
          confere(solto.every((b, i) => b.cantos.every((c) => parseFloat(c) >= 4) && b.e - bts[i + 1].d >= 4), `${nome}: os botões do alto ficam separados e redondos`, bts);
        }
        confere(!rolaDeLado, `${nome}: a tela não rola para o lado`, rolaDeLado);
        confere(!fora && !naAreaDoCodigo, `${nome}: cabe na tela e fica fora do código`, { fora, naAreaDoCodigo });
      });
    }
    if (nome === 'preferencias') continue;
    await cenario(`${nome} desligado`, async () => {
      const telas = pasta ? [{}, { tema: 'escuro' }, { telefone: true }, { telefone: true, tema: 'escuro' }] : [{}];
      for (const op of telas) {
        await LUGARES[nome]({ ...op, pref: { ...pref, mascoteNoEditor: false } });
        opcoes.fora = true;
        await esperar(300);
        confere((await quantos()) === 0, `${nome}: desligado, ele não aparece`);
        await foto(nome);
      }
    });
  }

  if (parte === 1) {
    await cenario('a abertura', async () => {
      onde = 'window';
      for (const [tema, liga, quem = pref] of [['claro', true, {}], ['claro', true], ['escuro', true], ['claro', false]]) {
        await nav.abrir('/versao.json');
        await nav.rodar(`(tema, p) => { localStorage.clear(); localStorage.setItem('gandr.tema', tema); localStorage.setItem('gandr.preferencias', JSON.stringify(p)); }`, tema, { guiaVisto: true, ...quem, mascoteNoEditor: liga });
        await nav.abrir(`/teste-mascotes-lenta-${parte}.html`);
        await esperar(1600);
        const achou = await tem('.partida .partida-mascote');
        confere(achou === liga, liga ? 'quem espera vê o mascote' : 'desligado, a abertura fica como era', achou);
        if (liga) confere(await nav.rodar(`() => { const t = document.querySelector('.partida-mascote'); return t.getContext('2d').getImageData(0, 0, t.width, t.height).data.some((v) => v); }`), `ele está desenhado ${quem === pref ? '' : 'mesmo para quem ainda não escolheu'}`);
        opcoes = { tema, fora: !liga };
        await foto('abertura');
      }
      await nav.rodar(`() => window.gandrSemRede()`);
      await esperar(500);
      confere(/não terminou de baixar/.test(await nav.rodar(`() => document.body.textContent`)), 'a falha da abertura continua dizendo o que houve');
    });

    await cenario('na prova ele não aparece, e depois sim', async () => {
      for (const tema of ['claro', 'escuro']) {
        await abrir({ pref, tema, busca: '?atividade=7' });
        await ate(`(j, d) => !!d.querySelector('.faixa-prova.aberta')`, 'a prova');
        await esperar(500);
        await no(`(j, d) => [...d.querySelectorAll('[role=tab]')].find((x) => /Saída/.test(x.textContent))?.dispatchEvent(new j.MouseEvent('mousedown', { bubbles: true, button: 0 }))`);
        await esperar(500);
        confere((await quantos()) === 0, 'nenhum mascote durante a prova', await quantos());
        await foto('prova-aberta');
        await no(`(j) => j.semRede(true)`);
        await esperar(300);
        confere(!(await no(`(j, d) => /Você está sem internet/.test(d.querySelector('[data-sonner-toaster]')?.textContent || '')`)), 'na prova o aviso da internet fica só no rodapé');
        await no(`(j) => j.semRede(false)`);
        await apertar('Terminar prova');
        await apertar('Terminar e entregar');
        await ate(`(j, d) => !!d.querySelector('.faixa-prova.terminou .mascote canvas')`, 'o mascote depois da prova');
        await esperar(700);
        await foto('prova-entregue');
      }
    });

    await cenario('sem escolher ninguém, é o Broto, e o nome só aparece quando há um', async () => {
      await LUGARES['saida-vazia']({});
      await ate(`(j, d) => !!d.querySelector('.vazio .mascote canvas')`, 'o mascote');
      confere(!(await tem('.mascote-aqui-nome')), 'sem nome dado, nada escrito embaixo');
      await LUGARES['saida-vazia']({ pref });
      await ate(`(j, d) => d.querySelector('.vazio .mascote-aqui-nome')?.textContent === 'Caju'`, 'o nome que o aluno deu');
    });

    await cenario('escolher e dar nome nas Preferências', async () => {
      await LUGARES.preferencias({});
      await no(`(j, d) => d.querySelector('.mascotes-pref [data-quem=pilha]').click()`);
      await escrever('#prefNomeMascote', 'Panqueca');
      const p = () => no(`(j) => JSON.parse(j.localStorage['gandr.preferencias'])`);
      confere((await p()).mascote === 'pilha' && (await p()).mascoteNomes.pilha === 'Panqueca', 'guarda quem e o nome', await p());
      await escrever('#prefNomeMascote', '123');
      confere((await p()).mascoteNomes.pilha === 'Panqueca' && (await tem('#prefNomeMascote[aria-invalid=true]')), 'nome sem letra não entra');
      await clicar('#prefMascoteNoEditor');
      confere((await p()).mascoteNoEditor === false && (await quantos()) === 0, 'desliga na hora');
    });

    await cenario('parado, ele não gasta', async () => {
      await LUGARES['saida-vazia']({ animado: true, pref });
      await ate(`(j) => j.desenhos > 20`, 'ele se mexer');
      await esperar(12500);
      // descansando, ele só faz uma graça curta de vez em quando: na maior parte do tempo, nenhum desenho
      let quieto = 0, antes = await no(`(j) => j.desenhos`);
      for (let k = 0; k < 24; k++) {
        await esperar(500);
        const agora = await no(`(j) => j.desenhos`);
        if (agora === antes) quieto++;
        antes = agora;
      }
      confere(quieto >= 12, 'depois de uns segundos sem novidade, ele fica quieto mais da metade do tempo', quieto);
    });

    await cenario('no exercício, o aviso de internet não deixa um buraco', async () => {
      await LUGARES['exercicio-certo']({ pref });
      const esquerda = () => no(`(j, d) => { const c = d.querySelector('#exResolvido'); return [...c.children].find((x) => !x.matches('.mascote-aqui')).getBoundingClientRect().left - c.getBoundingClientRect().left; }`);
      const antes = await esquerda();
      await no(`(j) => j.semRede(true)`);
      await ate(`(j, d) => !!d.querySelector('.torrada-mascote canvas')`, 'o aviso');
      await esperar(900);
      await foto('exercicio-sem-internet');
      const depois = await esquerda();
      confere(antes > 60 && depois < 24, 'o texto ocupa o lugar dele', [antes, depois]);
    });

    await cenario('dois mascotes encostam e nenhum passa por cima', async () => {
      await LUGARES.busca({ pref });
      const r = await no(`async (j, d) => {
        if (!j.Mascotes) await new Promise((ok, nao) => { const s = d.createElement('script'); s.src = 'mascotes.js'; s.onload = ok; s.onerror = nao; d.body.append(s); });
        const nasce = (quem, x) => { const c = d.createElement('canvas'); c.style.cssText = 'position:fixed;top:0;width:240px;height:220px;left:' + x + 'px'; d.body.append(c); return j.Mascotes.criar(c, { quem, quieto: true }); };
        const a = nasce('broto', 0), b = nasce('gomo', 130), passa = () => { a.m.desenhar(); b.m.desenhar(); const dpr = Math.min(j.devicePixelRatio || 1, 3), A = a.m.quadro.corpo, B = b.m.quadro.corpo; let pior = 0;
          for (const [x, y] of A) { let e = Infinity; for (let i = 0; i < B.length; i++) { const p = B[i], q = B[(i + 1) % B.length]; if ((p[1] - y) * (q[1] - y) <= 0 && p[1] !== q[1]) e = Math.min(e, p[0] + ((q[0] - p[0]) * (y - p[1])) / (q[1] - p[1]) + 130 * dpr); } if (e < Infinity) pior = Math.max(pior, (x - e) / dpr); } return pior; };
        const solto = passa(); a.encosta(b); const junto = passa(); a.encosta(null); const depois = passa();
        for (const m of [a, b]) { m.destruir(); m.canvas.remove(); }
        return { solto, junto, depois };
      }`);
      confere(r.solto > 8 && r.depois > 8, 'sem encostar, os canvas se cruzam', r);
      confere(r.junto < 1.5, 'encostados, um amassa no outro e para ali', r);
    });

    await cenario('o de trás volta quando a janela fecha', async () => {
      await LUGARES.busca({ pref });
      await esperar(500);
      const atras = `(j, d) => +j.getComputedStyle(d.querySelector('.vazio .mascote-aqui')).opacity`;
      confere((await no(atras)) === 0, 'com a busca aberta, o da saída some');
      await no(`(j, d) => d.querySelector('.paleta input').dispatchEvent(new j.KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))`);
      await ate(`(j, d) => !d.querySelector('.paleta')`, 'a busca fechar');
      await esperar(500);
      confere((await no(atras)) === 1, 'fechada, ele volta', await no(atras));
    });
  }
} finally {
  rmSync(PAGINA, { force: true });
  rmSync(LENTA, { force: true });
  await nav.fechar();
}
console.log(`mascotes: ${total - falhas} de ${total} conferências`);
process.exit(falhas ? 1 : 0);
