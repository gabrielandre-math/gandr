// Inspetor do editor UML: os campos do que está selecionado (nome, estereótipo, compartimentos,
// operandos, multiplicidades...). Cada mudança passa por `mudar`, que guarda o desfazer; as
// edições de texto seguidas no mesmo campo viram um passo só.
import { useLayoutEffect, useRef, type ReactNode, type KeyboardEvent } from 'react';
import type React from 'react';
import { Plus, Trash2, Underline, Italic, ArrowLeftRight, Spline, LogOut } from 'lucide-react';
import { BotaoIcone, Botao } from '../componentes/ui';
import {
  type Diagrama,
  type No,
  type Ligacao,
  COM_SECOES,
  LIGACOES,
  OPERADORES,
  TAMANHO_FIXO,
  nomeDaForma,
  nomesDasSecoes,
  rotuloDaLigacao,
  ajustarTamanho,
  apagar,
  tipoDe,
} from './modelo';

export type Mudar = (fn: (d: Diagrama) => void, chave?: string) => void;
export type RefNome = React.RefObject<HTMLTextAreaElement | HTMLInputElement | null>;

const MULTILINHA = new Set(['nota', 'acao', 'acao_chamada', 'envio', 'recepcao', 'ref', 'moldura']);
/** Formas cujas linhas de operação aceitam "abstrato" (itálico) e "estático" (sublinhado). */
const OPERACOES = new Set(['classe', 'interface', 'tipo_dado', 'enumeracao']);
const SEM_NOME = new Set(['inicial', 'final', 'final_fluxo', 'barra', 'decisao', 'escolha', 'terminar', 'ativacao', 'porta']);
const COM_ESTEREOTIPO = new Set(['classe', 'interface', 'enumeracao', 'tipo_dado', 'componente', 'pacote', 'artefato', 'no_implantacao', 'estereotipo', 'metaclasse', 'caso_uso', 'ator']);

/** Um membro (`pagar(valor: real): logico`) numa linha que cresce: um comprido quebra em vez de ficar cortado.
 *  Enter não quebra o texto, cria o próximo membro. */
function CampoDeMembro({ value, ...resto }: React.TextareaHTMLAttributes<HTMLTextAreaElement> & { value: string }) {
  const ref = useRef<HTMLTextAreaElement>(null);
  useLayoutEffect(() => {
    const el = ref.current;
    if (!el) return;
    el.style.height = '0';
    el.style.height = `${el.scrollHeight + 2}px`;
  }, [value]);
  return <textarea ref={ref} rows={1} value={value} {...resto} className="insp-entrada insp-membro" />;
}

function Campo({ rotulo, children }: { rotulo: string; children: ReactNode }) {
  return (
    <label className="insp-campo">
      <span className="insp-rotulo">{rotulo}</span>
      {children}
    </label>
  );
}

function Numero({ rotulo, valor, aoMudar }: { rotulo: string; valor: number; aoMudar: (v: number) => void }) {
  return (
    <label className="insp-numero">
      <span>{rotulo}</span>
      <input
        type="number"
        value={Math.round(valor)}
        onChange={(e) => {
          const v = Number(e.target.value);
          if (Number.isFinite(v)) aoMudar(v);
        }}
      />
    </label>
  );
}

export function Inspetor({ d, sel, mudar, refNome }: { d: Diagrama; sel: string[]; mudar: Mudar; refNome: RefNome }) {
  const nos = d.nos.filter((n) => sel.includes(n.id));
  const ligs = d.ligacoes.filter((g) => sel.includes(g.id));
  if (nos.length === 1 && !ligs.length) return <InspetorNo d={d} n={nos[0]!} mudar={mudar} refNome={refNome} />;
  if (ligs.length === 1 && !nos.length) return <InspetorLigacao d={d} g={ligs[0]!} mudar={mudar} refNome={refNome} />;
  if (nos.length + ligs.length > 1) {
    return (
      <div className="insp">
        <p className="insp-titulo">{nos.length + ligs.length} selecionados</p>
        <p className="nota">
          {nos.length} {nos.length === 1 ? 'elemento' : 'elementos'} e {ligs.length} {ligs.length === 1 ? 'ligação' : 'ligações'}. Arraste para mover juntos; as setas
          andam 1 ponto, com Shift 10.
        </p>
        <Botao variante="perigo" tamanho="p" icone={<Trash2 size={14} />} onClick={() => mudar((x) => apagar(x, sel))}>
          Apagar
        </Botao>
      </div>
    );
  }
  return <InspetorDiagrama d={d} mudar={mudar} />;
}

function InspetorDiagrama({ d, mudar }: { d: Diagrama; mudar: Mudar }) {
  const t = tipoDe(d.tipo);
  const origem = d.origem === 'codigo' ? 'Gerado do código' : d.origem === 'execucao' ? 'Gerado de uma execução' : 'Desenhado à mão';
  return (
    <div className="insp">
      <p className="insp-titulo">{t.nome}</p>
      <Campo rotulo="Título">
        <input className="insp-entrada" value={d.titulo} onChange={(e) => { const v = e.target.value; mudar((x) => { x.titulo = v; }, 'titulo'); }} />
      </Campo>
      <dl className="insp-fatos">
        <dt>Origem</dt>
        <dd>{origem}</dd>
        <dt>Elementos</dt>
        <dd>{d.nos.length}</dd>
        <dt>Ligações</dt>
        <dd>{d.ligacoes.length}</dd>
      </dl>
      {d.avisos.length > 0 && (
        <div className="insp-avisos">
          {d.avisos.map((a) => (
            <p key={a} className="nota">{a}</p>
          ))}
        </div>
      )}
      <p className="insp-subtitulo">Atalhos</p>
      <dl className="insp-atalhos">
        <dt><kbd>V</kbd></dt><dd>Selecionar e mover</dd>
        <dt><kbd>L</kbd></dt><dd>Ligar dois elementos</dd>
        <dt><kbd>Del</kbd></dt><dd>Apagar a seleção</dd>
        <dt><kbd>Ctrl</kbd> <kbd>D</kbd></dt><dd>Duplicar</dd>
        <dt><kbd>Ctrl</kbd> <kbd>Z</kbd></dt><dd>Desfazer</dd>
        <dt><kbd>Alt</kbd></dt><dd>Mover sem a grade</dd>
        <dt><kbd>Espaço</kbd></dt><dd>Mover a área de desenho</dd>
        <dt><kbd>1</kbd> <kbd>0</kbd></dt><dd>Caber, tamanho original</dd>
      </dl>
    </div>
  );
}

function linhasDe(n: No, i: number) {
  while (n.secoes.length <= i) n.secoes.push([]);
  return n.secoes[i]!;
}

function InspetorNo({ d, n, mudar, refNome }: { d: Diagrama; n: No; mudar: Mudar; refNome: RefNome }) {
  const lista = useRef<HTMLDivElement>(null);
  const mudarNo = (fn: (n: No) => void, chave?: string) =>
    mudar((x) => {
      const alvo = x.nos.find((m) => m.id === n.id);
      if (!alvo) return;
      fn(alvo);
      ajustarTamanho(alvo);
    }, chave);
  const pai = n.pai ? d.nos.find((m) => m.id === n.pai) : null;
  const secoes = nomesDasSecoes(n.forma);
  const multilinha = MULTILINHA.has(n.forma);

  /** Enter numa linha cria a seguinte e põe o cursor nela. */
  const aoTeclarLinha = (i: number, k: number) => (e: KeyboardEvent<HTMLTextAreaElement>) => {
    if (e.key === 'Enter') {
      e.preventDefault();
      mudarNo((m) => linhasDe(m, i).splice(k + 1, 0, { texto: '' }));
      requestAnimationFrame(() => lista.current?.querySelector<HTMLElement>(`[data-linha="${i}:${k + 1}"]`)?.focus());
    } else if (e.key === 'Backspace' && !(e.target as HTMLTextAreaElement).value) {
      e.preventDefault();
      mudarNo((m) => linhasDe(m, i).splice(k, 1));
      requestAnimationFrame(() => lista.current?.querySelector<HTMLElement>(`[data-linha="${i}:${Math.max(k - 1, 0)}"]`)?.focus());
    }
  };

  return (
    <div className="insp" ref={lista}>
      <p className="insp-titulo">{nomeDaForma(n.forma)}</p>
      {n.forma === 'fragmento' ? (
        <Campo rotulo="Operador">
          <select className="insp-entrada" value={n.nome} onChange={(e) => { const v = e.target.value; mudarNo((m) => { m.nome = v; }); }}>
            {OPERADORES.map((o) => <option key={o} value={o}>{o}</option>)}
          </select>
        </Campo>
      ) : !SEM_NOME.has(n.forma) || n.nome ? (
        <Campo rotulo={n.forma === 'nota' ? 'Texto' : 'Nome'}>
          {multilinha ? (
            <textarea
              id="umlNome"
              ref={refNome as React.RefObject<HTMLTextAreaElement>}
              className="insp-entrada"
              rows={Math.min(Math.max(n.nome.split('\n').length, 2), 8)}
              value={n.nome}
              onChange={(e) => { const v = e.target.value; mudarNo((m) => { m.nome = v; }, `nome:${n.id}`); }}
            />
          ) : (
            <input
              id="umlNome"
              ref={refNome as React.RefObject<HTMLInputElement>}
              className="insp-entrada"
              value={n.nome}
              spellCheck={false}
              onChange={(e) => { const v = e.target.value; mudarNo((m) => { m.nome = v; }, `nome:${n.id}`); }}
            />
          )}
        </Campo>
      ) : null}
      {COM_ESTEREOTIPO.has(n.forma) && (
        <Campo rotulo="Estereótipo">
          <input
            className="insp-entrada"
            value={n.estereotipo ?? ''}
            placeholder="sem estereótipo"
            spellCheck={false}
            onChange={(e) => { const v = e.target.value.replace(/[«»]/g, ''); mudarNo((m) => { m.estereotipo = v.trim() ? v : null; }, `est:${n.id}`); }}
          />
        </Campo>
      )}
      {(n.forma === 'classe' || n.forma === 'objeto') && (
        <div className="insp-marcas">
          {n.forma === 'classe' && (
            <label className="insp-marca">
              <input type="checkbox" checked={!!n.italico} onChange={(e) => { const v = e.target.checked; mudarNo((m) => { if (v) m.italico = true; else delete m.italico; }); }} />
              Abstrata
            </label>
          )}
          {n.forma === 'objeto' && (
            <label className="insp-marca">
              <input type="checkbox" checked={!!n.sublinhado} onChange={(e) => { const v = e.target.checked; mudarNo((m) => { if (v) m.sublinhado = true; else delete m.sublinhado; }); }} />
              Nome sublinhado (instância)
            </label>
          )}
        </div>
      )}
      {COM_SECOES.has(n.forma) && n.forma !== 'linha_tempo' &&
        secoes.map((titulo, i) => (
          <div className="insp-secao" key={titulo}>
            <div className="insp-secao-cabeca">
              <span className="insp-subtitulo">{titulo}</span>
              <BotaoIcone rotulo={`Nova linha em ${titulo.toLowerCase()}`} tamanho="p" icone={<Plus size={14} />} onClick={() => {
                const k = (n.secoes[i] ?? []).length;
                mudarNo((m) => linhasDe(m, i).push({ texto: '' }));
                requestAnimationFrame(() => lista.current?.querySelector<HTMLElement>(`[data-linha="${i}:${k}"]`)?.focus());
              }} />
            </div>
            {(n.secoes[i] ?? []).map((linha, k) => (
              <div className="insp-linha" key={k}>
                <CampoDeMembro
                  data-linha={`${i}:${k}`}
                  value={linha.texto}
                  spellCheck={false}
                  placeholder={n.forma === 'fragmento' ? '[condição]' : ''}
                  onChange={(e) => { const v = e.target.value.replace(/\n/g, ' '); mudarNo((m) => { linhasDe(m, i)[k]!.texto = v; }, `linha:${n.id}:${i}:${k}`); }}
                  onKeyDown={aoTeclarLinha(i, k)}
                />
                {OPERACOES.has(n.forma) && (
                  <>
                    <BotaoIcone
                      rotulo="Estático (sublinhado)"
                      tamanho="p"
                      aria-pressed={!!linha.sublinhado}
                      icone={<Underline size={13} />}
                      onClick={() => mudarNo((m) => { const l = linhasDe(m, i)[k]!; if (l.sublinhado) delete l.sublinhado; else l.sublinhado = true; })}
                    />
                    <BotaoIcone
                      rotulo="Abstrato (itálico)"
                      tamanho="p"
                      aria-pressed={!!linha.italico}
                      icone={<Italic size={13} />}
                      onClick={() => mudarNo((m) => { const l = linhasDe(m, i)[k]!; if (l.italico) delete l.italico; else l.italico = true; })}
                    />
                  </>
                )}
                <BotaoIcone rotulo="Apagar a linha" tamanho="p" icone={<Trash2 size={13} />} onClick={() => mudarNo((m) => { linhasDe(m, i).splice(k, 1); })} />
              </div>
            ))}
            {n.forma === 'fragmento' && (
              <p className="nota">
                Cada guarda abre um operando; as linhas tracejadas entre eles podem ser arrastadas no desenho.
              </p>
            )}
          </div>
        ))}
      {n.forma === 'fragmento' && <OperandosDoFragmento n={n} mudarNo={mudarNo} />}
      {n.forma === 'linha_tempo' && <LinhaDoTempo n={n} mudarNo={mudarNo} />}
      {pai && (
        <div className="insp-pai">
          <span className="nota">Dentro de <strong>{pai.nome || nomeDaForma(pai.forma)}</strong></span>
          {n.forma !== 'ativacao' && (
            <BotaoIcone rotulo="Tirar de dentro" tamanho="p" icone={<LogOut size={13} />} onClick={() => mudarNo((m) => { delete m.pai; })} />
          )}
        </div>
      )}
      <div className="insp-grade">
        <Numero rotulo="X" valor={n.x} aoMudar={(v) => mudarNo((m) => { m.x = v; }, `x:${n.id}`)} />
        <Numero rotulo="Y" valor={n.y} aoMudar={(v) => mudarNo((m) => { m.y = v; }, `y:${n.id}`)} />
        {!TAMANHO_FIXO.has(n.forma) && (
          <>
            <Numero rotulo="L" valor={n.l} aoMudar={(v) => mudarNo((m) => { m.l = Math.max(8, v); }, `l:${n.id}`)} />
            <Numero rotulo="A" valor={n.a} aoMudar={(v) => mudarNo((m) => { m.a = Math.max(8, v); }, `a:${n.id}`)} />
          </>
        )}
      </div>
      <Botao variante="perigo" tamanho="p" icone={<Trash2 size={14} />} onClick={() => mudar((x) => apagar(x, [n.id]))}>
        Apagar
      </Botao>
    </div>
  );
}

/** Quantos operandos o fragmento tem: muda as guardas e espaça as divisões por igual. */
function OperandosDoFragmento({ n, mudarNo }: { n: No; mudarNo: (fn: (n: No) => void, chave?: string) => void }) {
  const total = (n.divisoes?.length ?? 0) + 1;
  const mudarTotal = (k: number) =>
    mudarNo((m) => {
      const q = Math.max(1, Math.min(k, 8));
      const topo = m.y + 28;
      const passo = (m.y + m.a - topo) / q;
      m.divisoes = Array.from({ length: q - 1 }, (_, i) => Math.round(topo + passo * (i + 1)));
      const guardas = linhasDe(m, 0);
      while (guardas.length < q) guardas.push({ texto: guardas.length === q - 1 && m.nome === 'alt' ? '[senão]' : '[condição]' });
      guardas.length = Math.min(guardas.length, q);
      if (!m.divisoes.length) delete m.divisoes;
    });
  return (
    <div className="insp-secao">
      <div className="insp-secao-cabeca">
        <span className="insp-subtitulo">Operandos</span>
        <span className="insp-contador">
          <BotaoIcone rotulo="Tirar um operando" tamanho="p" disabled={total <= 1} icone={<span className="insp-menos">-</span>} onClick={() => mudarTotal(total - 1)} />
          <span>{total}</span>
          <BotaoIcone rotulo="Mais um operando" tamanho="p" disabled={total >= 8} icone={<Plus size={14} />} onClick={() => mudarTotal(total + 1)} />
        </span>
      </div>
    </div>
  );
}

/** Linha do tempo: estados (os níveis), e cada mudança com o instante, o estado e o evento. */
function LinhaDoTempo({ n, mudarNo }: { n: No; mudarNo: (fn: (n: No) => void, chave?: string) => void }) {
  const estados = n.secoes[0] ?? [];
  const eventos = n.secoes[1] ?? [];
  const serie = n.serie ?? [];
  return (
    <>
      <div className="insp-secao">
        <div className="insp-secao-cabeca">
          <span className="insp-subtitulo">Estados</span>
          <BotaoIcone rotulo="Novo estado" tamanho="p" icone={<Plus size={14} />} onClick={() => mudarNo((m) => linhasDe(m, 0).push({ texto: 'Estado' }))} />
        </div>
        {estados.map((e, k) => (
          <div className="insp-linha" key={k}>
            <input className="insp-entrada" value={e.texto} onChange={(ev) => { const v = ev.target.value; mudarNo((m) => { linhasDe(m, 0)[k]!.texto = v; }, `estado:${n.id}:${k}`); }} />
            <BotaoIcone rotulo="Apagar o estado" tamanho="p" disabled={estados.length <= 1} icone={<Trash2 size={13} />} onClick={() => mudarNo((m) => {
              linhasDe(m, 0).splice(k, 1);
              m.serie = (m.serie ?? []).map(([x, s]) => [x, s > k ? s - 1 : s === k ? 0 : s]);
            })} />
          </div>
        ))}
      </div>
      <div className="insp-secao">
        <div className="insp-secao-cabeca">
          <span className="insp-subtitulo">Mudanças</span>
          <BotaoIcone rotulo="Nova mudança" tamanho="p" icone={<Plus size={14} />} onClick={() => mudarNo((m) => {
            const s = (m.serie ??= []);
            const ultimo = s[s.length - 1];
            s.push([ultimo ? ultimo[0] + 80 : 0, ultimo ? (ultimo[1] + 1) % Math.max(estados.length, 1) : 0]);
            const ev = linhasDe(m, 1);
            while (ev.length < s.length) ev.push({ texto: '' });
          })} />
        </div>
        {serie.map(([x, s], k) => (
          <div className="insp-linha insp-linha-tempo" key={k}>
            <input type="number" className="insp-entrada insp-curta" aria-label="Instante" value={x} onChange={(ev) => { const v = Number(ev.target.value); if (Number.isFinite(v)) mudarNo((m) => { m.serie![k]![0] = v; }, `serie:${n.id}:${k}`); }} />
            <select className="insp-entrada" aria-label="Estado" value={s} onChange={(ev) => { const v = Number(ev.target.value); mudarNo((m) => { m.serie![k]![1] = v; }); }}>
              {estados.map((e, i) => <option key={i} value={i}>{e.texto || `estado ${i + 1}`}</option>)}
            </select>
            <input className="insp-entrada" aria-label="Evento" placeholder={k === 0 ? 'início' : 'evento'} disabled={k === 0} value={eventos[k]?.texto ?? ''} onChange={(ev) => { const v = ev.target.value; mudarNo((m) => { const l = linhasDe(m, 1); while (l.length <= k) l.push({ texto: '' }); l[k]!.texto = v; }, `evento:${n.id}:${k}`); }} />
            <BotaoIcone rotulo="Apagar a mudança" tamanho="p" disabled={serie.length <= 1} icone={<Trash2 size={13} />} onClick={() => mudarNo((m) => { m.serie!.splice(k, 1); linhasDe(m, 1).splice(k, 1); })} />
          </div>
        ))}
      </div>
    </>
  );
}

function InspetorLigacao({ d, g, mudar, refNome }: { d: Diagrama; g: Ligacao; mudar: Mudar; refNome: RefNome }) {
  const mudarLig = (fn: (g: Ligacao) => void, chave?: string) =>
    mudar((x) => {
      const alvo = x.ligacoes.find((m) => m.id === g.id);
      if (alvo) fn(alvo);
    }, chave);
  const tipos = LIGACOES[d.tipo] ?? [];
  const de = d.nos.find((n) => n.id === g.de);
  const para = d.nos.find((n) => n.id === g.para);
  const idx = tipos.findIndex((t) => t.id === g.tipo && (t.padrao ?? null) === (g.rotulo ?? null));
  const atual = idx >= 0 ? idx : tipos.findIndex((t) => t.id === g.tipo);
  const comMultiplicidade = ['associacao', 'associacao_dirigida', 'agregacao', 'composicao', 'ligacao_objeto'].includes(g.tipo) && d.tipo !== 'comunicacao';
  const ehMensagem = g.y !== undefined;
  const nomeDe = (n: No | undefined) => (n ? n.nome || nomeDaForma(n.forma) : '?');
  return (
    <div className="insp">
      <p className="insp-titulo">{rotuloDaLigacao(g.tipo)}</p>
      <p className="nota insp-trajeto">{nomeDe(de)} para {nomeDe(para)}</p>
      {tipos.length > 1 && (
        <Campo rotulo="Tipo">
          <select
            className="insp-entrada"
            value={atual}
            onChange={(e) => {
              const t = tipos[Number(e.target.value)];
              if (!t) return;
              mudarLig((m) => {
                const antigo = tipos.find((x) => x.id === m.tipo && x.padrao && x.padrao === m.rotulo);
                m.tipo = t.id;
                if (t.padrao && (!m.rotulo || antigo)) m.rotulo = t.padrao;
                else if (!t.padrao && antigo) m.rotulo = null;
              });
            }}
          >
            {tipos.map((t, i) => <option key={`${t.id}${i}`} value={i}>{t.rotulo}</option>)}
          </select>
        </Campo>
      )}
      {d.tipo !== 'comunicacao' && (
        <Campo rotulo={ehMensagem ? 'Mensagem' : d.tipo === 'estados' ? 'Gatilho [guarda] / efeito' : 'Rótulo'}>
          <input
            id="umlNome"
            ref={refNome as React.RefObject<HTMLInputElement>}
            className="insp-entrada"
            value={g.rotulo ?? ''}
            spellCheck={false}
            onChange={(e) => { const v = e.target.value; mudarLig((m) => { m.rotulo = v || null; }, `rotulo:${g.id}`); }}
          />
        </Campo>
      )}
      {comMultiplicidade && (
        <div className="insp-grade">
          <Campo rotulo={`Ponta em ${nomeDe(de)}`}>
            <input className="insp-entrada" value={g.multDe ?? ''} placeholder="1" onChange={(e) => { const v = e.target.value; mudarLig((m) => { m.multDe = v || null; }, `md:${g.id}`); }} />
          </Campo>
          <Campo rotulo={`Ponta em ${nomeDe(para)}`}>
            <input className="insp-entrada" value={g.multPara ?? ''} placeholder="0..*" onChange={(e) => { const v = e.target.value; mudarLig((m) => { m.multPara = v || null; }, `mp:${g.id}`); }} />
          </Campo>
        </div>
      )}
      {d.tipo === 'comunicacao' && (
        <div className="insp-secao">
          <div className="insp-secao-cabeca">
            <span className="insp-subtitulo">Mensagens</span>
            <BotaoIcone rotulo="Nova mensagem" tamanho="p" icone={<Plus size={14} />} onClick={() => mudarLig((m) => {
              const total = d.ligacoes.reduce((s, x) => s + (x.mensagens?.length ?? 0), 0);
              (m.mensagens ??= []).push({ texto: `${total + 1}: mensagem()`, ida: true });
            })} />
          </div>
          {(g.mensagens ?? []).map((msg, k) => (
            <div className="insp-linha" key={k}>
              <input className="insp-entrada" value={msg.texto} spellCheck={false} onChange={(e) => { const v = e.target.value; mudarLig((m) => { m.mensagens![k]!.texto = v; }, `msg:${g.id}:${k}`); }} />
              <BotaoIcone
                rotulo={msg.ida ? `De ${nomeDe(de)} para ${nomeDe(para)}; trocar o sentido` : `De ${nomeDe(para)} para ${nomeDe(de)}; trocar o sentido`}
                tamanho="p"
                icone={<ArrowLeftRight size={13} />}
                onClick={() => mudarLig((m) => { m.mensagens![k]!.ida = !m.mensagens![k]!.ida; })}
              />
              <BotaoIcone rotulo="Apagar a mensagem" tamanho="p" icone={<Trash2 size={13} />} onClick={() => mudarLig((m) => { m.mensagens!.splice(k, 1); })} />
            </div>
          ))}
        </div>
      )}
      {ehMensagem && (
        <div className="insp-grade">
          <Numero rotulo="Y" valor={g.y!} aoMudar={(v) => mudarLig((m) => { m.y = v; }, `ym:${g.id}`)} />
        </div>
      )}
      <div className="insp-acoes">
        {g.de !== g.para && (
          <Botao variante="fantasma" tamanho="p" icone={<ArrowLeftRight size={14} />} onClick={() => mudarLig((m) => {
            [m.de, m.para] = [m.para, m.de];
            [m.multDe, m.multPara] = [m.multPara, m.multDe];
            if (m.pontos) m.pontos.reverse();
            if (m.mensagens) for (const x of m.mensagens) x.ida = !x.ida;
          })}>
            Inverter o sentido
          </Botao>
        )}
        {!!g.pontos?.length && (
          <Botao variante="fantasma" tamanho="p" icone={<Spline size={14} />} onClick={() => mudarLig((m) => { delete m.pontos; })}>
            Tirar as dobras
          </Botao>
        )}
        <Botao variante="perigo" tamanho="p" icone={<Trash2 size={14} />} onClick={() => mudar((x) => apagar(x, [g.id]))}>
          Apagar
        </Botao>
      </div>
    </div>
  );
}
