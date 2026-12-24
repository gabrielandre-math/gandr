// A resposta da ajuda da IA e o botão que pede. Nenhum dos dois existe no
// modo prova nem com a ajuda desligada: o componente devolve null antes de
// montar qualquer coisa.
import type { ReactNode } from 'react';
import { motion } from 'motion/react';
import { X, LoaderCircle, Settings2 } from 'lucide-react';
import { useEstado, type RespostaIa as Resposta } from '../estado';
import { iaDisponivel, fecharResposta, NIVEIS_IA, abrirPreferenciasDaIa, esforcosDoModelo, esforcoAtual, mudarModelo, mudarEsforco, refazerPedido, buscarModelos, opcoesDeModelo, ROTULO_ESFORCO } from '../ia';
import { Escolha } from '../componentes/ui';

/** A ajuda pode aparecer agora (reage a Preferências e ao modo prova). */
export function useIaDisponivel() {
  return useEstado((s) => iaDisponivel(s));
}

/** O botão discreto que faz um dos três pedidos. */
export function BotaoIa({ children, aoClicar, id }: { children: ReactNode; aoClicar: () => void; id?: string }) {
  const pode = useIaDisponivel();
  const pensando = useEstado((s) => s.iaResposta?.estado === 'pensando');
  if (!pode) return null;
  return (
    <button type="button" id={id} className="bt bt-fantasma bt-p bt-ia" disabled={pensando} onClick={aoClicar}>
      <span className="bt-texto">{children}</span>
    </button>
  );
}

/** As palavras que não se acharam na execução ganham um traço embaixo. */
function comDuvidas(t: string, duvidas: string[], chave: string): ReactNode {
  if (!duvidas.length) return t;
  const cada = duvidas.map((d) => d.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')).sort((a, b) => b.length - a.length);
  return t.split(new RegExp(`(${cada.join('|')})`, 'giu')).map((p, i) => (i % 2 ? <mark key={`${chave}-${i}`} className="duvida">{p}</mark> : p));
}

/** Texto da IA: parágrafos, listas, `código` na linha e blocos ```gandr, sem HTML vindo de fora. */
export function TextoIa({ texto, duvidas = [] }: { texto: string; duvidas?: string[] }) {
  const blocos: ReactNode[] = [];
  const linhas = texto.split('\n');
  let i = 0;
  const naLinha = (t: string, k: number) =>
    t.split(/(`[^`\n]+`)/g).map((parte, j) =>
      parte.startsWith('`') && parte.endsWith('`') && parte.length > 2 ? <code key={`${k}-${j}`}>{comDuvidas(parte.slice(1, -1), duvidas, `${k}-${j}`)}</code> : comDuvidas(parte.replace(/\*\*([^*]+)\*\*/g, '$1'), duvidas, `${k}-${j}`),
    );
  while (i < linhas.length) {
    const l = linhas[i];
    if (l.trim().startsWith('```')) {
      const codigo: string[] = [];
      i++;
      while (i < linhas.length && !linhas[i].trim().startsWith('```')) codigo.push(linhas[i++]);
      i++;
      blocos.push(<pre key={blocos.length} className="codigo-ia"><code>{codigo.join('\n')}</code></pre>);
    } else if (/^\s*([-*]|\d+[.)])\s+/.test(l)) {
      const itens: string[] = [];
      while (i < linhas.length && /^\s*([-*]|\d+[.)])\s+/.test(linhas[i])) itens.push(linhas[i++].replace(/^\s*([-*]|\d+[.)])\s+/, ''));
      blocos.push(<ul key={blocos.length}>{itens.map((t, k) => <li key={k}>{naLinha(t, k)}</li>)}</ul>);
    } else if (!l.trim()) {
      i++;
    } else {
      const par: string[] = [];
      while (i < linhas.length && linhas[i].trim() && !linhas[i].trim().startsWith('```') && !/^\s*([-*]|\d+[.)])\s+/.test(linhas[i])) par.push(linhas[i++].replace(/^#+\s*/, ''));
      blocos.push(<p key={blocos.length}>{naLinha(par.join(' '), blocos.length)}</p>);
    }
  }
  return <>{blocos}</>;
}

const NOME_NIVEL = Object.fromEntries(NIVEIS_IA.map((n) => [n.valor, n.rotulo]));

/** Trocar o modelo e o esforço ali mesmo; a troca pede de novo a mesma ajuda. */
function AjustesDaResposta({ pensando }: { pensando: boolean }) {
  const p = useEstado((s) => s.preferencias);
  const modelos = useEstado((s) => s.iaModelos);
  const lista = modelos.provedor === p.iaProvedor ? modelos.lista : [];
  const esforcos = esforcosDoModelo(p.iaProvedor, p.iaModelo);
  if (!p.iaModelo && !esforcos) return null;
  const opcoes = opcoesDeModelo(lista, modelos.sugerido, p.iaModelo);
  return (
    <div className="resposta-ia-ajustes">
      {p.iaModelo && (
        <Escolha id="respostaIaModelo" rotulo="Modelo da resposta" compacta desligada={pensando} valor={p.iaModelo} opcoes={opcoes}
          aoAbrir={() => { if (modelos.provedor !== p.iaProvedor && !modelos.buscando) void buscarModelos(); }}
          aoMudar={(v) => { if (v !== p.iaModelo) { mudarModelo(v); void refazerPedido(); } }} />
      )}
      {esforcos && (
        <Escolha id="respostaIaEsforco" rotulo="Esforço do modelo" compacta desligada={pensando} valor={esforcoAtual()}
          opcoes={esforcos.opcoes.map((e) => ({ valor: e, rotulo: e === 'desligado' ? 'Sem pensar antes' : `Esforço ${ROTULO_ESFORCO[e].toLowerCase()}`, nota: e === esforcos.padrao ? 'padrão' : undefined }))}
          aoMudar={(v) => { if (v !== esforcoAtual()) { mudarEsforco(v); void refazerPedido(); } }} />
      )}
    </div>
  );
}

/** A resposta da IA, no painel em que foi pedida. */
export function RespostaIa({ lugar }: { lugar: Resposta['lugar'] }) {
  const r = useEstado((s) => s.iaResposta);
  const pode = useIaDisponivel();
  if (!pode || !r || r.lugar !== lugar) return null;
  return (
    <motion.section
      className={`resposta-ia ${r.estado}`}
      id="respostaIa"
      aria-live="polite"
      aria-busy={r.estado === 'pensando'}
      key={r.id}
      initial={{ opacity: 0, y: -6 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ type: 'spring', stiffness: 360, damping: 34 }}
    >
      <header className="resposta-ia-cabeca">
        <h4>{r.titulo}</h4>
        <button type="button" className="fechar-explicacao" aria-label="Fechar a resposta da IA" onClick={fecharResposta}>
          <X size={14} />
        </button>
      </header>
      {r.estado === 'pensando' ? (
        <p className="resposta-ia-espera">
          <LoaderCircle size={13} className="girando" aria-hidden />
          Esperando a resposta de {r.origem}
        </p>
      ) : r.estado === 'erro' ? (
        <div className="resposta-ia-falha">
          <p className="resposta-ia-erro" role="alert">{r.texto}</p>
          {r.acao === 'preferencias' && (
            <button type="button" className="bt bt-secundario bt-p" id="btAbrirPreferenciasIa" onClick={abrirPreferenciasDaIa}>
              <Settings2 size={13} aria-hidden />
              <span className="bt-texto">Abrir Preferências da IA</span>
            </button>
          )}
        </div>
      ) : (
        <div className="resposta-ia-texto"><TextoIa texto={r.texto} /></div>
      )}
      <footer className="resposta-ia-rodape">
        <AjustesDaResposta pensando={r.estado === 'pensando'} />
        <span>Resposta de {r.origem}, nível {NOME_NIVEL[r.nivel]}. A IA pode errar: confira com o código e com o Gandr.</span>
      </footer>
    </motion.section>
  );
}
