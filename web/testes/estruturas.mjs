// As estruturas de dados desenhadas sozinhas no passo a passo, num navegador de verdade: a matriz e a diagonal, a
// troca na ordenação, o vetor enorme, a memória com referências e o tamanho de um telefone.
//
//   sh web/montar.sh
//   node web/testes/estruturas.mjs [pasta-das-capturas]
import { abrirNavegador, esperar } from './navegador-webkit.mjs';

let falhas = 0;
let total = 0;
function confere(cond, mensagem, detalhe) {
  total++;
  if (cond) return;
  falhas++;
  console.log(`FALHOU: ${mensagem}${detalhe === undefined ? '' : `\n  ${JSON.stringify(detalhe)}`}`);
}
async function cenario(nome, f) {
  try {
    await f();
  } catch (e) {
    confere(false, nome, String(e.message || e));
  }
}

const nav = await abrirNavegador({ capturas: process.argv[2] || '', porta: 8190 });

/** Abre o editor com o programa e grava o passo a passo. Com `telefone`, dentro de um quadro de 390 por 740. */
async function gravar(codigo, telefone = false) {
  await nav.abrir('/versao.json');
  await nav.rodar(`(codigo) => {
    localStorage.clear();
    localStorage.setItem('gandr.preferencias', JSON.stringify({ guiaVisto: true, reduzirAnimacoes: true }));
    sessionStorage.codigo = codigo;
  }`, codigo);
  await nav.abrir('/');
  const guardado = `() => Object.keys(localStorage).find((k) => k.startsWith('gandr.projeto.'))`;
  await nav.ate(guardado, 'o projeto aparecer', 30000);
  await nav.rodar(`() => {
    const k = (${guardado})();
    const p = JSON.parse(localStorage[k]);
    p.arquivos[0].texto = sessionStorage.codigo;
    sessionStorage.projeto = JSON.stringify([k, p]);
  }`);
  await nav.abrir('/versao.json');
  await nav.rodar(`() => { const [k, p] = JSON.parse(sessionStorage.projeto); localStorage[k] = JSON.stringify(p); }`);
  if (telefone) await nav.rodar(`() => { document.body.innerHTML = '<iframe id="telefone" src="index.html" style="border:0;width:390px;height:740px"></iframe>'; }`);
  else await nav.abrir('/');
  onde = telefone ? `document.getElementById('telefone').contentWindow` : 'window';
  await ate(`(j, d) => !!d.querySelector('#btPasso:not([disabled])')`, 'o editor abrir', 30000);
  await esperar(200);
  await no(`(j, d) => d.querySelector('#btPasso').click()`);
  await ate(`(j, d) => !!d.querySelector('#mExplicacao, #mEstruturas')`, 'a gravação', 60000);
}
let onde = 'window';
const no = (corpo, ...args) => nav.rodar(`(...a) => { const j = ${onde}, d = j.document; return (${corpo})(j, d, ...a); }`, ...args);
const ate = (corpo, oQue, ms = 15000, ...args) => nav.ate(`(...a) => { const j = ${onde}, d = j.document; return (${corpo})(j, d, ...a); }`, oQue, ms, ...args);
/** Anda passo a passo até a frase da estrutura conter o texto. */
const andarAte = (texto) => no(`async (j, d, texto) => {
  for (let i = 0; i < 2000; i++) {
    if ([...d.querySelectorAll('.estrutura-passo')].some((e) => e.textContent.includes(texto))) return true;
    const b = d.querySelector('#mAvancar');
    if (!b || b.disabled) return false;
    const antes = d.querySelector('#mRotulo').textContent;
    b.click();
    for (let k = 0; k < 400 && (d.querySelector('#mRotulo').textContent === antes || d.querySelector('.explicacao-passo.carregando')); k++) await new Promise((r) => j.setTimeout(r, 5));
    await new Promise((r) => j.setTimeout(r, 5));
  }
  return false;
}`, texto);
const casas = (classe) => no(`(j, d, c) => [...d.querySelectorAll('#mEstruturas .estrutura .casa.' + c)].map((e) => e.textContent)`, classe);

const DIAGONAL = `var m = [
    [3, 8, 1, 6, 2],
    [7, 5, 9, 4, 0],
    [2, 6, 4, 8, 1],
    [9, 0, 3, 7, 5],
    [1, 4, 8, 2, 6]
];
var soma = 0;
para i de 0 ate 4 {
    para j de 0 ate 4 {
        se i == j { soma += m[i][j]; }
    }
}
escreva("Soma:", soma);
`;

try {
  await cenario('a diagonal na matriz', async () => {
    await gravar(DIAGONAL);
    confere(await andarAte('Leu m[2][2], que vale 4.'), 'a frase diz a casa lida');
    confere((await casas('lida')).join() === '4', 'só a casa lida acende', await casas('lida'));
    confere((await casas('passada')).join() === '3,5', 'as que já entraram na soma continuam marcadas', await casas('passada'));
    const borda = await no(`(j, d) => [...d.querySelectorAll('#mEstruturas .grade-nome')].map((e) => e.textContent).filter(Boolean)`);
    confere(borda.sort().join() === 'i,j', 'os índices i e j aparecem na borda', borda);
    // a memória não repete o que está desenhado, e volta quando a pessoa pede
    confere(await no(`(j, d) => !d.querySelector('#mDesenho .caixa') && !d.querySelector('#mSetas path.seta')`), 'sem caixas nem setas da matriz embaixo');
    await nav.foto('diagonal');
    await no(`(j, d) => d.querySelector('#mReferencias').click()`);
    await ate(`(j, d) => d.querySelectorAll('#mDesenho .caixa').length === 6 && d.querySelectorAll('#mSetas path.seta').length === 6`, 'as referências aparecerem');
    await nav.foto('diagonal-referencias');
  });

  await cenario('a troca na ordenação', async () => {
    await gravar(`var v = [38, 5, 23];
para i de 0 ate 1 {
    para j de 0 ate 1 - i {
        se v[j] > v[j + 1] { v[j], v[j + 1] = v[j + 1], v[j]; }
    }
}
escreva(v);
`);
    confere(await andarAte('Comparou v[0] e v[1]: 38 e 5.'), 'a comparação em palavras');
    confere((await casas('lida')).join() === '38,5', 'as duas casas comparadas acendem', await casas('lida'));
    confere(await andarAte('Trocou v[0] e v[1]: agora 5 e 38.'), 'a troca em palavras');
    confere((await casas('escrita')).join() === '5,38', 'as duas casas trocadas mudam de cor', await casas('escrita'));
  });

  await cenario('um vetor de 50 mil casas não trava', async () => {
    await gravar(`var v = vetor(50000, 7);
var s = 0;
para i de 0 ate 49999 passo 9999 { s += v[i]; }
v[49999] = 1;
escreva(s);
`);
    const t = Date.now();
    confere(await andarAte('Leu v[29997], que vale 7.'), 'a leitura no meio do vetor');
    confere(Date.now() - t < 20000, 'anda sem travar', Date.now() - t);
    const r = await no(`(j, d) => ({ casas: d.querySelectorAll('#mEstruturas .estrutura .casa').length, faixa: d.querySelector('#mEstruturas .faixa-de-itens')?.innerText })`);
    confere(r.casas === 200 && /29\.800 a 29\.999 de 50\.000/.test(r.faixa || ''), 'a tela mostra a faixa em uso e diz quanto há', r);
    confere(await andarAte('v[49999] foi de 7 para 1.'), 'a escrita na última casa');
    confere((await casas('escrita')).join() === '1', 'a faixa acompanha a casa escrita', await casas('escrita'));
    await nav.foto('vetor-grande');
  });

  await cenario('a matriz no telefone', async () => {
    await gravar(DIAGONAL, true);
    confere(await andarAte('Leu m[2][2], que vale 4.'), 'no telefone: a frase diz a casa lida');
    const r = await no(`(j, d) => {
      const c = d.querySelector('.grade-matriz .casa.lida').getBoundingClientRect(), t = d.querySelector('.grade-matriz').getBoundingClientRect();
      return { sobra: d.documentElement.scrollWidth - j.innerWidth, casa: [c.left, c.right, c.width], tabela: t.right, tela: j.innerWidth };
    }`);
    confere(r.sobra <= 0 && r.tabela <= r.tela && r.casa[2] >= 32, 'no telefone: a matriz inteira cabe na largura', r);
    await nav.foto('telefone');
  });
} finally {
  await nav.fechar();
}
console.log(falhas ? `${falhas} de ${total} falharam` : `estruturas: ${total} conferências`);
process.exit(falhas ? 1 : 0);
