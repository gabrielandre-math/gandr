// Gandr em qualquer página HTML: <script type="text/gandr">.
//
//   <script src="gandr-script.js"></script>
//   <script type="text/gandr" data-entrada="Ana">
//     var nome = leia.texto()
//     escreva("Olá, " + nome + "!")
//   </script>
//
// Este arquivo procura os scripts Gandr da página, executa cada um no
// gandr.wasm (o mesmo do editor web, sem servidor) e mostra a saída logo
// depois do script, num <pre class="gandr-saida">. Erros aparecem formatados
// como no terminal, com o código (E2001...), o trecho, a explicação e a
// sugestão. Atributos de cada script:
//
//   data-entrada="2\n3"   entrada do programa, uma linha por leia (\n separa
//                         linhas; quebras de linha de verdade também valem)
//   data-saida="#id"      mostra a saída nesse elemento em vez de criar um
//   data-botao            só executa quando o botão é clicado; o valor do
//                         atributo é o texto do botão (padrão "Executar")
//   data-mostrar-codigo   mostra o código do programa antes da saída
//   data-limite="100000"  limite de instruções (padrão: o do editor)
//
// Atributos do próprio <script src="gandr-script.js">:
//
//   data-wasm="caminho/gandr.wasm"  onde está o .wasm (padrão: ao lado deste
//                                   arquivo)
//   data-manual                     não procura os scripts sozinho; chame
//                                   Gandr.rodarScripts()
//
// Também deixa a função global Gandr.executar(codigo, entrada) (uma promessa
// com {saida, erro, compilou, diagnosticos}) para quem quiser usar no próprio
// JavaScript. Sem bibliotecas; funciona em qualquer navegador com WebAssembly.

(function (raiz) {
  'use strict';

  const doc = raiz.document;
  const eu = doc && doc.currentScript;
  const codificador = new TextEncoder();
  const decodificador = new TextDecoder();

  function enderecoDoWasm() {
    const dado = eu && eu.getAttribute('data-wasm');
    if (dado) return new URL(dado, doc.baseURI).href;
    const src = eu && eu.src ? eu.src : doc.baseURI;
    return new URL('gandr.wasm', src).href;
  }

  // ----- ponte com o .wasm (o mesmo protocolo de nucleo.js) ------------------------------

  let modulo = null;
  let carregando = null;
  let ex = null;

  function carregar() {
    if (!carregando) {
      carregando = (async () => {
        const r = await raiz.fetch(enderecoDoWasm());
        if (!r.ok) throw new Error(`não foi possível baixar o gandr.wasm (HTTP ${r.status})`);
        modulo = await WebAssembly.compile(await r.arrayBuffer());
        return modulo;
      })();
    }
    return carregando;
  }

  function instancia() {
    if (!ex) {
      // o leia interativo não existe aqui: a entrada vem toda de data-entrada
      ex = new WebAssembly.Instance(modulo, { gandr: { pedir_linha: () => -1, transmitir: () => {}, agora_ms: () => Date.now() } }).exports;
    }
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

  function executarAgora(codigo, entrada, limite) {
    const e = instancia();
    const pares = [];
    try {
      e.definir_relogio(Date.now());
      e.definir_semente(Math.floor(Math.random() * 2 ** 52));
      pares.push(passar(e, codigo), passar(e, entrada));
      const r = JSON.parse(receber(e, e.executar(pares[0][0], pares[0][1], pares[1][0], pares[1][1], Number(limite) || 0)));
      if (r && typeof r.erro_interno === 'string') throw new Error(r.erro_interno);
      return r;
    } catch (erro) {
      ex = null; // a memória pode ter ficado num estado ruim: recomeça
      throw new Error(`erro interno do Gandr: ${erro && erro.message ? erro.message : erro}`);
    } finally {
      if (ex) for (const [p, n] of pares) e.liberar(p, n);
    }
  }

  /** Executa um programa; devolve {saida, erro, compilou, diagnosticos, figuras}. */
  async function executar(codigo, entrada = '', limite = 0) {
    await carregar();
    return executarAgora(String(codigo), String(entrada), limite);
  }

  // ----- texto do script e da entrada --------------------------------------------------

  /** Tira as linhas vazias das pontas e o recuo comum (o do HTML em volta). */
  function semRecuo(texto) {
    const linhas = String(texto).replace(/\r\n?/g, '\n').split('\n');
    while (linhas.length && !linhas[0].trim()) linhas.shift();
    while (linhas.length && !linhas[linhas.length - 1].trim()) linhas.pop();
    let menor = Infinity;
    for (const l of linhas) {
      if (!l.trim()) continue;
      menor = Math.min(menor, l.match(/^[ \t]*/)[0].length);
    }
    if (!Number.isFinite(menor)) menor = 0;
    return linhas.map((l) => l.slice(menor)).join('\n') + '\n';
  }

  function entradaDe(el) {
    const e = el.getAttribute('data-entrada');
    if (e === null) return '';
    const t = e.replace(/\\n/g, '\n');
    return t.endsWith('\n') || t === '' ? t : `${t}\n`;
  }

  // ----- erros didáticos ---------------------------------------------------------------

  /** Um diagnóstico como no terminal: cabeçalho, trecho com ^^^, explicação e sugestão. */
  function formatarDiagnostico(d, codigo) {
    const linhas = [];
    const titulo = d.titulo && d.titulo !== d.mensagem ? ` (${d.titulo})` : '';
    linhas.push(`${d.severidade || 'erro'}[${d.codigo}]: ${d.mensagem}${titulo}`);
    if (d.linha) {
      linhas.push(`  --> linha ${d.linha}, coluna ${d.coluna}`);
      const fonte = codigo.split('\n')[d.linha - 1];
      if (fonte !== undefined) {
        const num = String(d.linha);
        const margem = ' '.repeat(num.length);
        const fim = d.fim && d.fim.linha === d.linha ? d.fim.coluna : d.coluna + 1;
        const largura = Math.max(1, fim - d.coluna);
        linhas.push(`${margem} |`);
        linhas.push(`${num} | ${fonte}`);
        linhas.push(`${margem} | ${' '.repeat(Math.max(0, d.coluna - 1))}${'^'.repeat(largura)}`);
      }
    }
    for (const n of d.notas || []) linhas.push(`  nota: ${n}`);
    if (d.sugestao) linhas.push(`  sugestão: ${d.sugestao}`);
    if (d.explicacao) linhas.push('', ...String(d.explicacao).split('\n').map((l) => `  ${l}`));
    linhas.push(`  (gandr explicar ${d.codigo} mostra mais detalhes)`);
    return linhas.join('\n');
  }

  function erros(r) {
    return (r.diagnosticos || []).filter((d) => (d.severidade || 'erro') === 'erro');
  }

  // ----- mostrar na página -------------------------------------------------------------

  const ESTILO = `
.gandr-bloco{margin:.6em 0}
.gandr-codigo,.gandr-saida,.gandr-erro{font-family:ui-monospace,SFMono-Regular,Menlo,Consolas,monospace;font-size:.92em;white-space:pre-wrap;padding:.6em .8em;border-radius:6px;margin:.3em 0}
.gandr-codigo{background:#f2f4f8;color:#1d2330}
.gandr-saida{background:#11161f;color:#e4e8f0;min-height:1.2em}
.gandr-saida img{max-width:100%;display:block;background:#fff;border-radius:4px}
.gandr-erro{background:#fdecea;color:#7a1d14;border-left:4px solid #c0392b}
.gandr-botao{font:inherit;padding:.3em .9em;cursor:pointer}
`;

  function estilo() {
    if (!doc || doc.getElementById('gandr-script-estilo')) return;
    const s = doc.createElement('style');
    s.id = 'gandr-script-estilo';
    s.textContent = ESTILO;
    (doc.head || doc.documentElement).appendChild(s);
  }

  function criar(tag, classe, texto) {
    const el = doc.createElement(tag);
    if (classe) el.className = classe;
    if (texto !== undefined) el.textContent = texto;
    return el;
  }

  /** Escreve a saída no elemento, trocando as figuras SVG por imagens. */
  function mostrarSaida(alvo, r) {
    const saida = String(r.saida || '');
    const figuras = (r.figuras || []).filter((f) => f.formato === 'svg').sort((a, b) => a.inicio - b.inicio);
    let pos = 0;
    for (const f of figuras) {
      if (f.inicio < pos) continue;
      if (f.inicio > pos) alvo.appendChild(doc.createTextNode(saida.slice(pos, f.inicio)));
      const img = criar('img', 'gandr-figura');
      img.setAttribute('alt', 'figura desenhada pelo programa');
      img.setAttribute('src', `data:image/svg+xml;charset=utf-8,${encodeURIComponent(f.conteudo)}`);
      alvo.appendChild(img);
      pos = f.fim;
    }
    if (pos < saida.length) alvo.appendChild(doc.createTextNode(saida.slice(pos)));
  }

  function limpar(el) {
    while (el.firstChild) el.removeChild(el.firstChild);
  }

  async function rodar(script, bloco) {
    const codigo = semRecuo(script.textContent);
    const saidaDada = script.getAttribute('data-saida');
    let alvo = saidaDada ? doc.querySelector(saidaDada) : null;
    if (!alvo) {
      alvo = bloco.querySelector('.gandr-saida');
      if (!alvo) {
        alvo = criar('pre', 'gandr-saida');
        alvo.setAttribute('aria-live', 'polite');
        bloco.appendChild(alvo);
      }
    }
    limpar(alvo);
    for (const velho of bloco.querySelectorAll('.gandr-erro')) velho.parentNode.removeChild(velho);
    alvo.textContent = 'executando...';
    let r;
    try {
      r = await executar(codigo, entradaDe(script), script.getAttribute('data-limite'));
    } catch (e) {
      limpar(alvo);
      bloco.appendChild(criar('pre', 'gandr-erro', String(e.message || e)));
      return null;
    }
    limpar(alvo);
    mostrarSaida(alvo, r);
    const lista = erros(r);
    if (lista.length) {
      bloco.appendChild(criar('pre', 'gandr-erro', lista.map((d) => formatarDiagnostico(d, codigo)).join('\n\n')));
    }
    return r;
  }

  /** Prepara (e executa, se não tiver botão) cada <script type="text/gandr"> de `raizDom`. */
  async function rodarScripts(raizDom) {
    const onde = raizDom || doc;
    estilo();
    const resultados = [];
    for (const script of onde.querySelectorAll('script[type="text/gandr"]')) {
      if (script.getAttribute('data-gandr-pronto') !== null) continue;
      script.setAttribute('data-gandr-pronto', '');
      const bloco = criar('div', 'gandr-bloco');
      script.parentNode.insertBefore(bloco, script.nextSibling);
      if (script.getAttribute('data-mostrar-codigo') !== null) {
        bloco.appendChild(criar('pre', 'gandr-codigo', semRecuo(script.textContent)));
      }
      const textoBotao = script.getAttribute('data-botao');
      if (textoBotao !== null) {
        const b = criar('button', 'gandr-botao', textoBotao.trim() || 'Executar');
        b.setAttribute('type', 'button');
        b.addEventListener('click', async () => {
          b.disabled = true;
          try {
            await rodar(script, bloco);
          } finally {
            b.disabled = false;
          }
        });
        bloco.appendChild(b);
        resultados.push(null);
      } else {
        resultados.push(await rodar(script, bloco));
      }
    }
    return resultados;
  }

  const api = { executar, rodarScripts, formatarDiagnostico, semRecuo, versao: '1' };
  raiz.Gandr = Object.assign(raiz.Gandr || {}, api);

  if (doc && !(eu && eu.getAttribute('data-manual') !== null)) {
    const iniciar = () => {
      raiz.Gandr.pronto = rodarScripts();
      raiz.Gandr.pronto.catch((e) => console.error(e));
    };
    if (doc.readyState === 'loading') doc.addEventListener('DOMContentLoaded', iniciar);
    else iniciar();
  }
})(typeof self !== 'undefined' ? self : this);
