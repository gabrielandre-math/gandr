// O editor do texto da mensagem: parágrafos, negrito, itálico, lista, bloco
// de código, link e os campos (o nome do aluno, o prazo, a nota) como peças
// que não se quebram ao digitar. Guarda em blocos, não em HTML: o servidor
// monta o e-mail a partir deles, com cada campo trocado pelo dado do aluno.
import { forwardRef, useEffect, useImperativeHandle, useRef, useState, type ClipboardEvent, type KeyboardEvent } from 'react';
import { Bold, Braces, Code2, Italic, Link2, List } from 'lucide-react';
import { Botao, BotaoIcone, Campo, Janela, MenuConteudo, MenuGatilho, MenuItem, MenuRaiz, MenuRotulo, TECLA_CMD } from '../componentes/ui';
import { CAMPOS, nomeDoCampo, type Bloco, type Pedaco } from '../turmas/avisos';

const esc = (t: string) => t.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

function pedacosParaHtml(l: Pedaco[]) {
  return l
    .map((p) => {
      if (p.t === 'campo') return `<span class="ed-campo" contenteditable="false" data-campo="${esc(p.nome)}" data-reserva="${esc(p.reserva)}">${esc(nomeDoCampo(p.nome))}</span>`;
      if (p.t === 'link') return `<a href="${esc(p.href)}">${esc(p.v || p.href)}</a>`;
      let h = esc(p.v);
      if (p.b) h = `<b>${h}</b>`;
      if (p.i) h = `<i>${h}</i>`;
      return h;
    })
    .join('');
}

export function blocosParaHtml(blocos: Bloco[]) {
  if (!blocos.length) return '';
  return blocos
    .map((b) => {
      if (b.t === 'lista') return `<ul>${b.itens.map((i) => `<li>${pedacosParaHtml(i) || '<br>'}</li>`).join('')}</ul>`;
      if (b.t === 'codigo') return `<pre>${esc(b.texto)}</pre>`;
      return `<p>${pedacosParaHtml(b.c) || '<br>'}</p>`;
    })
    .join('');
}

function juntar(l: Pedaco[]): Pedaco[] {
  const r: Pedaco[] = [];
  for (const p of l) {
    const u = r[r.length - 1];
    if (p.t === 'texto' && u?.t === 'texto' && !!u.b === !!p.b && !!u.i === !!p.i) u.v += p.v;
    else if (!(p.t === 'texto' && p.v === '')) r.push({ ...p });
  }
  return r;
}

function pedacosDe(no: Node, b = false, i = false, saida: Pedaco[] = []): Pedaco[] {
  no.childNodes.forEach((n) => {
    if (n.nodeType === Node.TEXT_NODE) {
      saida.push({ t: 'texto', v: (n.textContent ?? '').replace(/\u00a0/g, ' '), b, i });
      return;
    }
    if (!(n instanceof HTMLElement)) return;
    const tag = n.tagName;
    if (n.dataset.campo) saida.push({ t: 'campo', nome: n.dataset.campo, reserva: n.dataset.reserva ?? '' });
    else if (tag === 'A') saida.push({ t: 'link', v: n.textContent ?? '', href: n.getAttribute('href') ?? '' });
    else if (tag === 'BR') saida.push({ t: 'texto', v: '\n', b, i });
    else {
      const peso = n.style.fontWeight;
      pedacosDe(n, b || tag === 'B' || tag === 'STRONG' || peso === 'bold' || Number(peso) >= 600, i || tag === 'I' || tag === 'EM' || n.style.fontStyle === 'italic', saida);
    }
  });
  return saida;
}

/** O conteúdo do editor em blocos. Linhas soltas viram parágrafos. */
export function htmlParaBlocos(raiz: HTMLElement): Bloco[] {
  const blocos: Bloco[] = [];
  let solto: Pedaco[] = [];
  const fecharSolto = () => {
    const c = juntar(solto);
    if (c.length) blocos.push({ t: 'p', c });
    solto = [];
  };
  const paragrafo = (el: Node) => {
    // um <br> dentro do parágrafo separa em dois
    const ped = pedacosDe(el);
    let atual: Pedaco[] = [];
    for (const p of ped) {
      if (p.t === 'texto' && p.v.includes('\n')) {
        const partes = p.v.split('\n');
        partes.forEach((t, k) => {
          if (t) atual.push({ ...p, v: t });
          if (k < partes.length - 1) {
            blocos.push({ t: 'p', c: juntar(atual) });
            atual = [];
          }
        });
      } else atual.push(p);
    }
    blocos.push({ t: 'p', c: juntar(atual) });
  };
  raiz.childNodes.forEach((n) => {
    if (n instanceof HTMLElement && ['P', 'DIV', 'H1', 'H2', 'H3', 'BLOCKQUOTE'].includes(n.tagName)) {
      fecharSolto();
      paragrafo(n);
    } else if (n instanceof HTMLElement && (n.tagName === 'UL' || n.tagName === 'OL')) {
      fecharSolto();
      const itens = [...n.children].filter((li) => li.tagName === 'LI').map((li) => juntar(pedacosDe(li).filter((p) => !(p.t === 'texto' && p.v === '\n'))));
      blocos.push({ t: 'lista', itens });
    } else if (n instanceof HTMLElement && n.tagName === 'PRE') {
      fecharSolto();
      blocos.push({ t: 'codigo', texto: n.textContent ?? '' });
    } else {
      solto.push(...pedacosDe({ childNodes: [n] } as unknown as Node));
    }
  });
  fecharSolto();
  // tira parágrafos vazios do começo e do fim, mas guarda os do meio
  while (blocos.length && blocos[0].t === 'p' && !(blocos[0] as { c: Pedaco[] }).c.length) blocos.shift();
  while (blocos.length && blocos[blocos.length - 1].t === 'p' && !(blocos[blocos.length - 1] as { c: Pedaco[] }).c.length) blocos.pop();
  return blocos;
}

export interface ControleDoEditor {
  carregar: (b: Bloco[]) => void;
  focar: () => void;
}

export const EditorDeTexto = forwardRef<ControleDoEditor, { inicial: Bloco[]; aoMudar: (b: Bloco[]) => void; rotulo: string; falta?: boolean }>(function EditorDeTexto({ inicial, aoMudar, rotulo, falta }, ref) {
  const area = useRef<HTMLDivElement>(null);
  const selecao = useRef<Range | null>(null);
  const [vazio, setVazio] = useState(!inicial.length);
  const [link, setLink] = useState<{ texto: string; href: string } | null>(null);
  const [ativos, setAtivos] = useState({ b: false, i: false, lista: false, codigo: false });

  const mudou = () => {
    if (!area.current) return;
    const b = htmlParaBlocos(area.current);
    setVazio(!b.length && !area.current.querySelector('.ed-campo'));
    aoMudar(b);
  };
  useImperativeHandle(ref, () => ({
    carregar: (b) => {
      if (!area.current) return;
      area.current.innerHTML = blocosParaHtml(b);
      setVazio(!b.length);
    },
    focar: () => area.current?.focus(),
  }));
  useEffect(() => {
    if (area.current) area.current.innerHTML = blocosParaHtml(inicial);
    try {
      document.execCommand('styleWithCSS', false, 'false');
      document.execCommand('defaultParagraphSeparator', false, 'p');
    } catch {
      /* navegador sem esses comandos */
    }
    // só no começo: depois o editor é a fonte
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  useEffect(() => {
    const guardar = () => {
      const s = getSelection();
      if (s && s.rangeCount && area.current?.contains(s.anchorNode)) {
        selecao.current = s.getRangeAt(0).cloneRange();
        const no = s.anchorNode instanceof HTMLElement ? s.anchorNode : s.anchorNode?.parentElement;
        setAtivos({
          b: document.queryCommandState('bold'),
          i: document.queryCommandState('italic'),
          lista: !!no?.closest('li'),
          codigo: !!no?.closest('pre'),
        });
      }
    };
    document.addEventListener('selectionchange', guardar);
    return () => document.removeEventListener('selectionchange', guardar);
  }, []);

  const voltarSelecao = () => {
    area.current?.focus();
    const s = getSelection();
    if (selecao.current && s) {
      s.removeAllRanges();
      s.addRange(selecao.current);
    }
  };
  const comando = (c: string, v?: string) => {
    voltarSelecao();
    document.execCommand(c, false, v);
    mudou();
  };
  const inserirCampo = (nome: string) => {
    voltarSelecao();
    const s = getSelection();
    if (!s || !s.rangeCount || !area.current) return;
    const r = s.getRangeAt(0);
    r.deleteContents();
    const span = document.createElement('span');
    span.className = 'ed-campo entrou';
    span.contentEditable = 'false';
    span.dataset.campo = nome;
    span.dataset.reserva = '';
    span.textContent = nomeDoCampo(nome);
    const espaco = document.createTextNode('\u00a0');
    r.insertNode(espaco);
    r.insertNode(span);
    r.setStartAfter(espaco);
    r.collapse(true);
    s.removeAllRanges();
    s.addRange(r);
    setTimeout(() => span.classList.remove('entrou'), 500);
    mudou();
  };
  const colar = (e: ClipboardEvent) => {
    e.preventDefault();
    const t = e.clipboardData.getData('text/plain');
    document.execCommand('insertText', false, t);
  };
  const tecla = (e: KeyboardEvent) => {
    const m = e.metaKey || e.ctrlKey;
    if (m && e.key.toLowerCase() === 'k') {
      e.preventDefault();
      setLink({ texto: getSelection()?.toString() ?? '', href: 'https://' });
    }
  };

  return (
    <div className={`ed ${falta ? 'falta' : ''}`}>
      <div className="ed-barra" role="toolbar" aria-label="Formatação">
        <BotaoIcone rotulo="Negrito" teclas={[TECLA_CMD, 'B']} tamanho="p" className={ativos.b ? 'ativo' : ''} onMouseDown={(e) => e.preventDefault()} onClick={() => comando('bold')} icone={<Bold size={14} />} />
        <BotaoIcone rotulo="Itálico" teclas={[TECLA_CMD, 'I']} tamanho="p" className={ativos.i ? 'ativo' : ''} onMouseDown={(e) => e.preventDefault()} onClick={() => comando('italic')} icone={<Italic size={14} />} />
        <BotaoIcone rotulo="Lista" tamanho="p" className={ativos.lista ? 'ativo' : ''} onMouseDown={(e) => e.preventDefault()} onClick={() => comando('insertUnorderedList')} icone={<List size={14} />} />
        <BotaoIcone rotulo="Bloco de código" tamanho="p" className={ativos.codigo ? 'ativo' : ''} onMouseDown={(e) => e.preventDefault()} onClick={() => comando('formatBlock', ativos.codigo ? 'p' : 'pre')} icone={<Code2 size={14} />} />
        <BotaoIcone rotulo="Link" teclas={[TECLA_CMD, 'K']} tamanho="p" onMouseDown={(e) => e.preventDefault()} onClick={() => setLink({ texto: getSelection()?.toString() ?? '', href: 'https://' })} icone={<Link2 size={14} />} />
        <span className="ed-sep" aria-hidden />
        <MenuRaiz>
          <MenuGatilho asChild>
            <Botao variante="fantasma" tamanho="p" icone={<Braces size={14} />} onMouseDown={(e) => e.preventDefault()}>
              Inserir campo
            </Botao>
          </MenuGatilho>
          <MenuConteudo>
            <MenuRotulo>Troca pelo dado de cada aluno</MenuRotulo>
            {CAMPOS.map((c) => (
              <MenuItem key={c.id} aoEscolher={() => inserirCampo(c.id)}>
                <span className="ed-menu-campo">
                  {c.nome}
                  <span className="pn-texto-3">{c.exemplo}</span>
                </span>
              </MenuItem>
            ))}
          </MenuConteudo>
        </MenuRaiz>
      </div>
      <div className="ed-area-moldura">
        {vazio && <span className="ed-vazio">Escreva a mensagem. Use Inserir campo para pôr o nome de cada aluno, o prazo ou a nota.</span>}
        <div ref={area} className="ed-area" contentEditable suppressContentEditableWarning role="textbox" aria-multiline="true" aria-label={rotulo} onInput={mudou} onPaste={colar} onKeyDown={tecla} spellCheck />
      </div>
      <Janela
        aberta={!!link}
        aoFechar={() => setLink(null)}
        titulo="Pôr um link"
        acoes={
          <>
            <Botao variante="fantasma" onClick={() => setLink(null)}>
              Cancelar
            </Botao>
            <Botao
              variante="primario"
              onClick={() => {
                if (!link) return;
                const href = link.href.trim();
                if (!/^(https?:\/\/|mailto:)./.test(href)) return;
                voltarSelecao();
                const texto = link.texto.trim() || href;
                document.execCommand('insertHTML', false, `<a href="${esc(href)}">${esc(texto)}</a>&nbsp;`);
                setLink(null);
                mudou();
              }}
            >
              Pôr o link
            </Botao>
          </>
        }
      >
        {link && (
          <div className="ed-link">
            <Campo rotulo="Texto" value={link.texto} onChange={(e) => setLink({ ...link, texto: e.target.value })} />
            <Campo rotulo="Endereço" value={link.href} onChange={(e) => setLink({ ...link, href: e.target.value })} spellCheck={false} ajuda="Começa com https://" autoFocus />
          </div>
        )}
      </Janela>
    </div>
  );
});
