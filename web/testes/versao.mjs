// Confere o aviso de versão nova do app de computador: aparece quando há uma
// versão mais nova, abre a página de lançamentos, pergunta no máximo uma vez
// por dia, e não pergunta com a preferência desligada, no modo prova nem no
// navegador. O app é de mentira: conta os comandos que a página chama.
//
//   node web/testes/versao.mjs
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const web = join(dirname(fileURLToPath(import.meta.url)), '..');
const requireUi = createRequire(join(web, 'ui', 'package.json'));
const { build } = requireUi('esbuild');
const { JSDOM } = requireUi('jsdom');

let falhas = 0;
let total = 0;
function confere(cond, mensagem, detalhe) {
  total++;
  if (!cond) {
    falhas++;
    console.log(`FALHOU: ${mensagem}`, detalhe === undefined ? '' : JSON.stringify(detalhe));
  }
}

const { outputFiles } = await build({
  stdin: {
    contents: `
      import { toast } from 'sonner';
      import { definir, ler } from './estado';
      import { procurarVersaoNova } from './versaoNova';
      window.__t = { toast, definir, ler, procurarVersaoNova };
    `,
    resolveDir: join(web, 'ui', 'src'),
    loader: 'ts',
  },
  bundle: true, write: false, format: 'iife', jsx: 'automatic', logLevel: 'error',
  define: { 'process.env.NODE_ENV': '"production"' },
});

const DIA = 24 * 60 * 60 * 1000;
function abrir({ nativo = true, nova = '1.0.1' } = {}) {
  const w = new JSDOM('<!doctype html><body></body>', { url: 'http://localhost/', runScripts: 'outside-only' }).window;
  const chamadas = [];
  if (nativo) w.__TAURI_INTERNALS__ = { invoke: async (nome) => (chamadas.push(nome), nome === 'versao_nova' ? nova : null) };
  w.eval(outputFiles[0].text);
  const mudar = (m) => w.__t.definir({ preferencias: { ...w.__t.ler().preferencias, ...m } });
  return { ...w.__t, chamadas, mudar, avisos: () => w.__t.toast.getToasts() };
}

const hoje = 1_800_000_000_000;
{
  const a = abrir();
  await a.procurarVersaoNova(hoje);
  const [t] = a.avisos();
  confere(t?.title === 'Nova versão do Gandr: 1.0.1', 'o aviso diz o número da versão', t?.title);
  confere(t?.duration === Infinity, 'o aviso espera o aluno fechar');
  confere(a.chamadas.length === 1, 'só pergunta a versão', a.chamadas);
  t?.action?.onClick();
  confere(a.chamadas.at(-1) === 'versao_nova_abrir', 'Baixar abre a página de lançamentos', a.chamadas);
  await a.procurarVersaoNova(hoje + DIA - 1);
  confere(a.chamadas.filter((c) => c === 'versao_nova').length === 1, 'não pergunta duas vezes no mesmo dia');
  await a.procurarVersaoNova(hoje + DIA);
  confere(a.chamadas.filter((c) => c === 'versao_nova').length === 2, 'pergunta de novo no outro dia');
}
{
  const a = abrir({ nova: null });
  await a.procurarVersaoNova(hoje);
  confere(a.chamadas.length === 1 && a.avisos().length === 0, 'sem versão nova não há aviso');
}
{
  const a = abrir();
  a.mudar({ avisarVersaoNova: false });
  await a.procurarVersaoNova(hoje);
  confere(a.chamadas.length === 0, 'desligado nas Preferências, nem pergunta', a.chamadas);
}
{
  const a = abrir();
  a.definir({ iaProva: true });
  await a.procurarVersaoNova(hoje);
  confere(a.chamadas.length === 0, 'no modo prova, nem pergunta', a.chamadas);
}
{
  const a = abrir({ nativo: false });
  await a.procurarVersaoNova(hoje);
  confere(a.avisos().length === 0, 'no navegador não existe');
}

console.log(falhas ? `${falhas} de ${total} conferências falharam` : `versão nova: ${total} conferências certas`);
process.exit(falhas ? 1 : 0);
