// O Assistir do editor e o da landing (site/proposta) mostram a mesma coisa: cada programa da landing, aberto dos dois
// jeitos, no mesmo ponto, no computador e no telefone, no claro e no escuro. As imagens têm de ser iguais.
//
//   sh web/montar.sh
//   node web/testes/editor-e-landing.mjs [pasta-das-capturas]
import { execFileSync } from 'node:child_process';
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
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

// a landing como ela fica no ar, com o editor na pasta `editor`; a biblioteca de animação vem do npm, e não do endereço de fora
const raiz = join(import.meta.dirname, '../..');
const pasta = mkdtempSync(join(tmpdir(), 'landing-'));
cpSync(join(raiz, 'site/proposta'), pasta, { recursive: true, filter: (f) => !/\.(mp4)$|proposta\/editor/.test(f) });
cpSync(join(raiz, 'web/dist'), join(pasta, 'editor'), { recursive: true });
const html = readFileSync(join(pasta, 'index.html'), 'utf8');
const versao = /gsap@([\d.]+)/.exec(html)[1];
execFileSync('sh', ['-c', `npm pack gsap@${versao} --silent && tar xzf gsap-${versao}.tgz`], { cwd: pasta });
writeFileSync(join(pasta, 'index.html'), html.replace(/https:\/\/cdn\.jsdelivr\.net\/npm\/gsap@[\d.]+\//g, 'package/'));

const nav = await abrirNavegador({ capturas: process.argv[2] || '', porta: 8197, pasta });
const EXEMPLOS = await (async () => {
  await nav.abrir('/marca.html');
  return nav.rodar(`async () => { await new Promise((ok) => document.head.append(Object.assign(document.createElement('script'), { src: 'exemplos.js', onload: ok }))); return window.EXEMPLOS.map(({ arq, nome, codigo }) => ({ arq, nome, codigo })); }`);
})();
/** Em que ponto da execução cada um é visto, de 0 a 1. */
const PONTO = { ordenacao: 0.4, busca: 0.5, fatorial: 0.45, arvore: 0.72, grafo: 0.5, pilha: 0.45, objetos: 0.6 };
const TELAS = { computador: [1440, 860], telefone: [390, 780] };

const j = `document.getElementById('quadro').contentWindow`;
const no = (corpo, ...args) => nav.rodar(`(...a) => { const j = ${j}, d = j.document; return (${corpo})(j, d, ...a); }`, ...args);
const ate = (corpo, oQue, ...args) => nav.ate(`(...a) => { const j = ${j}, d = j.document; return (${corpo})(j, d, ...a); }`, oQue, 30000, ...args);
async function abrirEm(endereco, [w, h]) {
  await nav.abrir('/editor/versao.json');
  await nav.rodar(`(src, w, h) => { document.body.style.margin = 0; document.body.innerHTML = '<iframe id="quadro" style="border:0;display:block"></iframe>'; const q = document.getElementById('quadro'); q.style.width = w + 'px'; q.style.height = h + 'px'; q.src = src; }`, endereco, w, h);
}
/** Para a cena num ponto e devolve a imagem dela e as medidas da barra. */
async function ver(ponto, inteira) {
  await ate(`(j, d) => d.querySelector('.palco.aberto') && d.querySelector('.palco-espera').hidden`, 'a cena abrir');
  await no(`async (j, d, p) => {
    await d.fonts.ready;
    if (/Pausar/.test(d.querySelector('.palco-tocar').getAttribute('aria-label') + d.querySelector('.palco-tocar').title)) d.querySelector('.palco-tocar').click();
    const t = d.querySelector('.palco-tempo:not(.palco-onde)');
    t.value = Math.round(p * t.max);
    t.dispatchEvent(new j.Event('input', { bubbles: true }));
  }`, ponto);
  await esperar(700);
  // a execução, acontecimento por acontecimento: quando cada um começa e o que diz
  const execucao = !inteira ? [] : await no(`async (j, d) => {
    const t = d.querySelector('.palco-tempo:not(.palco-onde)'), aqui = t.value, l = [];
    for (let k = 0; k <= 40; k++) {
      t.value = Math.round((k / 40) * t.max);
      t.dispatchEvent(new j.Event('input', { bubbles: true }));
      await new Promise((r) => j.requestAnimationFrame(() => j.requestAnimationFrame(r)));
      const f = t.getAttribute('aria-valuetext');
      if (l.at(-1)?.[1] !== f) l.push([t.value, f]);
    }
    t.value = aqui;
    t.dispatchEvent(new j.Event('input', { bubbles: true }));
    return [t.max, ...l.map((x) => x.join(' '))];
  }`);
  if (inteira) await esperar(500);
  return { execucao, ...(await no(`(j, d) => {
    const estilo = (e) => { const s = j.getComputedStyle(e), r = e.getBoundingClientRect(); return [e.className?.baseVal ?? e.className, r.x, r.y, r.width, r.height, s.color, s.backgroundColor, s.fontFamily, s.fontSize, s.fontWeight, s.letterSpacing, s.lineHeight, s.borderRadius, s.opacity].join(' '); };
    return { imagem: d.querySelector('.palco-cena').toDataURL(), barra: [...d.querySelectorAll('.palco header *, .palco .palco-controles *')].filter((e) => !e.matches('.palco-nome') && !e.closest('.explicar-entrada')).map(estilo) };
  }`)) };
}
const trocarTema = () => no(`(j, d) => [...d.querySelectorAll('.palco-texto')].find((b) => /Tema/.test(b.textContent)).click()`);

try {
  for (const [onde, tela] of Object.entries(TELAS))
    for (const [i, e] of EXEMPLOS.entries()) {
      try {
        const vistas = {};
        await nav.abrir('/editor/versao.json');
        await nav.rodar(`() => { localStorage.clear(); localStorage.setItem('gandr.preferencias', JSON.stringify({ guiaVisto: true })); localStorage.setItem('gandr.tema', 'escuro'); }`);
        await abrirEm('/editor/index.html', tela);
        const guardado = `() => Object.keys(localStorage).find((k) => k.startsWith('gandr.projeto.'))`;
        await nav.ate(guardado, 'o projeto aparecer', 30000);
        const p = await nav.rodar(`(codigo) => { const k = (${guardado})(); const p = JSON.parse(localStorage[k]); p.arquivos[0].texto = codigo; return [k, JSON.stringify(p)]; }`, e.codigo);
        await nav.abrir('/editor/versao.json');
        await nav.rodar(`(k, p) => { localStorage[k] = p; }`, ...p);
        await abrirEm('/editor/index.html', tela);
        await ate(`(j, d) => !!d.querySelector('#btAssistir:not([disabled])')`, 'o editor abrir');
        await esperar(200);
        await no(`(j, d) => { const b = d.querySelector('#btAssistir'); b.focus(); b.click(); }`);
        // o botão Explicar é só do editor: precisa da conta ou da chave do aluno
        await no(`(j, d) => { const e = d.createElement('style'); e.textContent = '.explicar-entrada { display: none !important; }'; d.head.append(e); }`);
        vistas.editor = [await ver(PONTO[e.arq] ?? 0.5, true)];
        await nav.foto(`${e.arq}-${onde}-escuro-editor`);
        await trocarTema();
        vistas.editor.push(await ver(PONTO[e.arq] ?? 0.5));
        await nav.foto(`${e.arq}-${onde}-claro-editor`);

        await abrirEm('/index.html', tela);
        await ate(`(j, d) => d.querySelectorAll('.sua-nomes input').length > 0`, 'a landing abrir');
        await no(`(j, d, i) => { const r = d.querySelectorAll('.sua-nomes input')[i]; r.checked = true; r.dispatchEvent(new j.Event('change', { bubbles: true })); d.querySelector('.sua-rodar').click(); }`, i);
        vistas.landing = [await ver(PONTO[e.arq] ?? 0.5, true)];
        await nav.foto(`${e.arq}-${onde}-escuro-landing`);
        await trocarTema();
        vistas.landing.push(await ver(PONTO[e.arq] ?? 0.5));
        await nav.foto(`${e.arq}-${onde}-claro-landing`);

        for (const [n, tema] of ['escuro', 'claro'].entries()) {
          const [a, b] = [vistas.editor[n], vistas.landing[n]];
          const outra = a.execucao.findIndex((x, k) => x !== b.execucao[k]);
          if (!n) confere(outra < 0 && a.execucao.length === b.execucao.length, `${e.nome} (${onde}, ${tema}): a execução é a mesma`, [a.execucao[0], b.execucao[0], a.execucao.slice(outra, outra + 3), b.execucao.slice(outra, outra + 3)]);
          const muda = a.barra.map((x, k) => [x, b.barra[k]]).find(([x, y]) => x !== y);
          confere(!muda && a.barra.length === b.barra.length, `${e.nome} (${onde}, ${tema}): a barra é a mesma`, muda);
          const pontos = await nav.rodar(`async (a, b) => {
            const ler = async (u) => { const i = new Image(); i.src = u; await i.decode(); const c = document.createElement('canvas'); [c.width, c.height] = [i.width, i.height]; const x = c.getContext('2d'); x.drawImage(i, 0, 0); return [i.width, i.height, x.getImageData(0, 0, i.width, i.height).data]; };
            const [p, q] = [await ler(a), await ler(b)];
            if (p[0] !== q[0] || p[1] !== q[1]) return [p[0], p[1], q[0], q[1]];
            let n = 0;
            for (let k = 0; k < p[2].length; k += 4) if (Math.abs(p[2][k] - q[2][k]) + Math.abs(p[2][k + 1] - q[2][k + 1]) + Math.abs(p[2][k + 2] - q[2][k + 2]) > 24) n++;
            return n;
          }`, a.imagem, b.imagem);
          confere(pontos === 0, `${e.nome} (${onde}, ${tema}): a cena é a mesma`, pontos);
        }
      } catch (erro) {
        confere(false, `${e.nome} (${onde})`, String(erro.message || erro).slice(0, 300));
      }
    }
} finally {
  await nav.fechar();
  rmSync(pasta, { recursive: true, force: true });
}
console.log(`editor e landing: ${total - falhas} de ${total} conferências`);
process.exit(falhas ? 1 : 0);
