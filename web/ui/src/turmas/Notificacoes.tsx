// As notificações dentro do Gandr: o sino com a contagem (no topo das turmas
// e na coluna da mesa do professor), o painel que abre dele e a página com
// tudo, filtros e atalhos. A contagem chega sozinha: a página fica esperando
// a próxima novidade no servidor (até 25 s por pedido) e pede de novo.
import { useCallback, useEffect, useMemo, useRef, useState, type KeyboardEvent as TeclaReact } from 'react';
import { createPortal } from 'react-dom';
import { AnimatePresence, motion } from 'motion/react';
import { Archive, ArchiveRestore, Bell, BellOff, Check, CheckCheck, Settings2, X } from 'lucide-react';
import { Abas, Atalho, Botao, BotaoIcone, Chave, Esqueleto, ErroDeCarga, Pessoa, Selecao, useAvisos, Vazio } from '../componentes/ui';
import { conta } from './api';
import { arquivarNotificacoes, grupoDoDia, haQuanto, lerNotificacoes, notificacoes, type Aba, type ListaDeNotificacoes, type Notificacao } from './avisos';
import { MOLA } from './comum';

/** Avisar também pelo navegador (só quando a pessoa liga, nas preferências). */
export const CHAVE_DO_NAVEGADOR = 'gandr-avisos-no-navegador';
export const navegadorLigado = () => typeof Notification !== 'undefined' && Notification.permission === 'granted' && localStorage.getItem(CHAVE_DO_NAVEGADOR) === '1';

interface Contagem {
  ultima: number;
  nao_lidas: number;
  precisa: number;
}

const ouvintes = new Set<(c: Contagem) => void>();
let atual: Contagem | null = null;
let rodando = false;

/** Um laço só por página, mesmo com dois sinos na tela. */
async function escutar() {
  if (rodando) return;
  rodando = true;
  let falhas = 0;
  while (ouvintes.size > 0) {
    try {
      const c = await conta<Contagem>('GET', `notificacoes/esperar?ultima=${atual?.ultima ?? -1}&segundos=${atual ? 25 : 0}`);
      const nova = atual && c.ultima !== atual.ultima && c.nao_lidas > atual.nao_lidas;
      atual = c;
      ouvintes.forEach((f) => f(c));
      falhas = 0;
      if (nova && navegadorLigado() && document.hidden) void mostrarNoNavegador();
    } catch {
      falhas++;
      await new Promise((r) => setTimeout(r, Math.min(30_000, 2000 * falhas)));
    }
  }
  rodando = false;
}

async function mostrarNoNavegador() {
  const l = await notificacoes('tudo', { naoLidas: true }).catch(() => null);
  const n = l?.itens[0];
  if (!n) return;
  const aviso = new Notification(n.titulo, {
    body: n.texto,
    tag: `gandr-${n.id}`,
  });
  aviso.onclick = () => {
    window.focus();
    abrirNotificacao(n);
  };
}

/** A contagem de não lidas, sempre atual. `mudou()` pede uma nova na hora. */
export function useContagem() {
  const [c, setC] = useState<Contagem | null>(atual);
  useEffect(() => {
    ouvintes.add(setC);
    void escutar();
    return () => {
      ouvintes.delete(setC);
    };
  }, []);
  const mudou = useCallback(() => {
    conta<Contagem>('GET', 'notificacoes/esperar?segundos=0').then(
      (x) => {
        atual = x;
        ouvintes.forEach((f) => f(x));
      },
      () => {},
    );
  }, []);
  return { contagem: c, mudou };
}

/** Leva ao lugar exato: na mesma página só troca o #, em outra navega. */
export function abrirNotificacao(n: Notificacao) {
  if (!n.lida) void lerNotificacoes([n.id]);
  const destino = new URL(n.link, location.origin);
  if (destino.pathname === location.pathname && destino.search === location.search) location.hash = destino.hash;
  else location.assign(destino.toString());
}

// ----- o sino ----------------------------------------------------------------------------

export function Sino({ verTudo, compacto }: { verTudo: () => void; compacto?: boolean }) {
  const { contagem, mudou } = useContagem();
  const [aberto, setAberto] = useState(false);
  const [lugar, setLugar] = useState<{ top: number; left: number } | null>(null);
  const raiz = useRef<HTMLDivElement>(null);
  const painel = useRef<HTMLDivElement>(null);
  // o painel sai da coluna da mesa (que corta o que passa da borda): fica preso à janela
  const abrir = () => {
    const r = raiz.current?.getBoundingClientRect();
    if (r) {
      const largura = Math.min(400, innerWidth - 16);
      const left = compacto ? Math.max(8, r.right - largura) : Math.min(r.left, innerWidth - largura - 8);
      setLugar({ top: r.bottom + 8, left });
    }
    setAberto((a) => !a);
  };
  const n = contagem?.nao_lidas ?? 0;
  const anterior = useRef(n);
  const [pulso, setPulso] = useState(0);
  useEffect(() => {
    if (n > anterior.current) setPulso((p) => p + 1);
    anterior.current = n;
  }, [n]);
  useEffect(() => {
    if (!aberto) return;
    const fora = (e: MouseEvent) => {
      const alvo = e.target as Node;
      if (raiz.current?.contains(alvo) || painel.current?.contains(alvo)) return;
      // um menu ou janela aberta de dentro do painel fica num portal próprio
      if ((alvo as HTMLElement).closest?.('[role=menu], [role=dialog], .pc-avisos')) return;
      setAberto(false);
    };
    const esc = (e: KeyboardEvent) => e.key === 'Escape' && setAberto(false);
    document.addEventListener('mousedown', fora);
    document.addEventListener('keydown', esc);
    return () => {
      document.removeEventListener('mousedown', fora);
      document.removeEventListener('keydown', esc);
    };
  }, [aberto]);
  return (
    <div className={`nt-sino ${compacto ? 'compacto' : ''}`} ref={raiz}>
      <button type="button" className={`nt-sino-botao ${aberto ? 'aberto' : ''}`} aria-expanded={aberto} aria-label={n ? `Notificações, ${n} sem ler` : 'Notificações'} onClick={abrir}>
        <motion.span key={pulso} className="nt-sino-icone" animate={pulso ? { rotate: [0, -16, 13, -8, 5, 0] } : undefined} transition={{ duration: 0.6 }}>
          <Bell size={16} aria-hidden />
        </motion.span>
        {!compacto && <span className="nt-sino-rotulo">Notificações</span>}
        <AnimatePresence>
          {n > 0 && (
            <motion.span
              key="conta"
              className={`nt-sino-conta ${contagem?.precisa ? 'precisa' : ''}`}
              initial={{ scale: 0.4, opacity: 0 }}
              animate={{ scale: 1, opacity: 1 }}
              exit={{ scale: 0.4, opacity: 0 }}
              transition={{ type: 'spring', stiffness: 600, damping: 28 }}
            >
              {n > 99 ? '99+' : n}
            </motion.span>
          )}
        </AnimatePresence>
      </button>
      {createPortal(
        <AnimatePresence>
          {aberto && (
            <motion.div
              ref={painel}
              className="nt-painel"
              style={lugar ? { top: lugar.top, left: lugar.left } : undefined}
              role="dialog"
              aria-label="Notificações"
              initial={{ opacity: 0, y: -6, scale: 0.98 }}
              animate={{ opacity: 1, y: 0, scale: 1 }}
              exit={{
                opacity: 0,
                y: -4,
                scale: 0.98,
                transition: { duration: 0.12 },
              }}
              transition={{ duration: 0.2, ease: MOLA }}
            >
              <PainelDoSino
                mudou={mudou}
                verTudo={() => {
                  setAberto(false);
                  verTudo();
                }}
                fechar={() => setAberto(false)}
              />
            </motion.div>
          )}
        </AnimatePresence>,
        document.body,
      )}
    </div>
  );
}

function PainelDoSino({ mudou, verTudo, fechar }: { mudou: () => void; verTudo: () => void; fechar: () => void }) {
  const [aba, setAba] = useState<Aba>('tudo');
  const { lista, erro, recarregar, ler, arquivar } = useLista(aba, {}, mudou);
  const itens = lista?.itens.slice(0, 12) ?? [];
  return (
    <>
      <div className="nt-painel-topo">
        <Abas
          rotulo="Quais notificações"
          valor={aba}
          aoMudar={setAba}
          abas={[
            {
              valor: 'tudo',
              rotulo: 'Tudo',
              conta: lista && aba === 'tudo' ? lista.nao_lidas : undefined,
            },
            {
              valor: 'precisa',
              rotulo: 'Precisa de você',
              conta: lista?.precisa || undefined,
            },
          ]}
        />
        <div className="nt-painel-acoes">
          <BotaoIcone
            rotulo="Marcar todas como lidas"
            variante="fantasma"
            tamanho="p"
            disabled={!lista?.nao_lidas}
            onClick={() =>
              ler(
                itens.filter((x) => !x.lida).map((x) => x.id),
                true,
              )
            }
            icone={<CheckCheck size={15} />}
          />
          <BotaoIcone rotulo="Preferências de notificação" variante="fantasma" tamanho="p" onClick={() => location.assign('turmas.html#preferencias')} icone={<Settings2 size={15} />} />
        </div>
      </div>
      {lista?.em_prova && <p className="nt-prova">Durante a prova, só aparece o que é da prova.</p>}
      <div className="nt-painel-lista">
        {erro ? (
          <ErroDeCarga mensagem={erro} tentar={recarregar} />
        ) : !lista ? (
          <div className="nt-esqueleto">
            <Esqueleto linhas={4} alto={34} />
          </div>
        ) : itens.length === 0 ? (
          <VazioDaAba aba={aba} />
        ) : (
          <Itens itens={itens} ler={ler} arquivar={arquivar} abrir={(n) => (fechar(), abrirNotificacao(n))} compacto />
        )}
      </div>
      <button type="button" className="nt-painel-pe" onClick={verTudo}>
        Ver todas as notificações
        <Atalho teclas={['G', 'N']} />
      </button>
    </>
  );
}

function VazioDaAba({ aba }: { aba: Aba }) {
  return (
    <Vazio titulo={aba === 'precisa' ? 'Nada esperando por você' : aba === 'arquivadas' ? 'Nenhuma arquivada' : 'Sem notificações por enquanto'}>
      {aba === 'precisa'
        ? 'Entregas para avaliar à mão, perguntas de alunos e e-mails que falharam aparecem aqui.'
        : aba === 'arquivadas'
          ? 'O que você arquivar fica aqui por 90 dias.'
          : 'Quando um aluno entregar, perguntar ou um prazo chegar perto, aparece aqui.'}
    </Vazio>
  );
}

// ----- a lista, com ler e arquivar --------------------------------------------------------

function useLista(aba: Aba, filtros: { turma?: string; tipo?: string; naoLidas?: boolean }, mudou: () => void) {
  const [lista, setLista] = useState<ListaDeNotificacoes | null>(null);
  const [erro, setErro] = useState('');
  const avisar = useAvisos();
  const { contagem } = useContagem();
  const chave = `${aba}|${filtros.turma ?? ''}|${filtros.tipo ?? ''}|${filtros.naoLidas ? 1 : 0}`;
  const recarregar = useCallback(() => {
    setErro('');
    notificacoes(aba, filtros).then(setLista, (e: Error) => setErro(e.message));
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [chave]);
  useEffect(() => {
    setLista(null);
    recarregar();
  }, [recarregar]);
  // chegou novidade: a lista acompanha
  const ultima = contagem?.ultima;
  const primeira = useRef(true);
  useEffect(() => {
    if (primeira.current) {
      primeira.current = false;
      return;
    }
    recarregar();
  }, [ultima, recarregar]);
  const ler = useCallback(
    (ids: number[], lida: boolean) => {
      if (!ids.length) return;
      const agora = Date.now() / 1000;
      setLista(
        (l) =>
          l && {
            ...l,
            itens: l.itens.map((x) => (ids.includes(x.id) ? { ...x, lida: lida ? agora : null } : x)),
            nao_lidas: Math.max(0, l.nao_lidas + (lida ? -ids.length : ids.length)),
          },
      );
      lerNotificacoes(ids, lida).then(mudou, (e: Error) => {
        avisar({ texto: e.message, tipo: 'erro' });
        recarregar();
      });
    },
    [mudou, avisar, recarregar],
  );
  const arquivar = useCallback(
    (ids: number[], arquivada: boolean) => {
      if (!ids.length) return;
      setLista((l) => l && { ...l, itens: l.itens.filter((x) => !ids.includes(x.id)) });
      arquivarNotificacoes(ids, arquivada).then(
        () => {
          mudou();
          avisar({
            texto: arquivada ? (ids.length === 1 ? 'Notificação arquivada' : `${ids.length} arquivadas`) : 'Voltou para a lista',
            tipo: 'certo',
            desfazer: () => {
              arquivarNotificacoes(ids, !arquivada).then(() => {
                mudou();
                recarregar();
              });
            },
          });
        },
        (e: Error) => {
          avisar({ texto: e.message, tipo: 'erro' });
          recarregar();
        },
      );
    },
    [mudou, avisar, recarregar],
  );
  return { lista, erro, recarregar, ler, arquivar };
}

function Itens({
  itens,
  ler,
  arquivar,
  abrir,
  compacto,
  foco,
  arquivadas,
}: {
  itens: Notificacao[];
  ler: (ids: number[], lida: boolean) => void;
  arquivar: (ids: number[], arquivada: boolean) => void;
  abrir: (n: Notificacao) => void;
  compacto?: boolean;
  foco?: number;
  arquivadas?: boolean;
}) {
  const grupos = useMemo(() => {
    const g: { nome: string; itens: Notificacao[] }[] = [];
    for (const n of itens) {
      const nome = grupoDoDia(n.criada);
      const ultimo = g[g.length - 1];
      if (ultimo?.nome === nome) ultimo.itens.push(n);
      else g.push({ nome, itens: [n] });
    }
    return g;
  }, [itens]);
  return (
    <div className="nt-grupos">
      {grupos.map((g) => (
        <section key={g.nome} className="nt-grupo">
          <h3 className="nt-grupo-nome">{g.nome}</h3>
          <ul>
            <AnimatePresence initial={false}>
              {g.itens.map((n) => (
                <motion.li
                  key={n.id}
                  layout
                  initial={{ opacity: 0, y: -4 }}
                  animate={{ opacity: 1, y: 0 }}
                  exit={{
                    opacity: 0,
                    x: 24,
                    height: 0,
                    transition: { duration: 0.18 },
                  }}
                  transition={{ duration: 0.2, ease: MOLA }}
                >
                  <ItemDaLista n={n} ler={ler} arquivar={arquivar} abrir={abrir} compacto={compacto} focado={foco === n.id} arquivadas={arquivadas} />
                </motion.li>
              ))}
            </AnimatePresence>
          </ul>
        </section>
      ))}
    </div>
  );
}

const TOM: Record<string, string> = {
  avaliar: 'avaliar',
  envio_falhou: 'erro',
  prova_alerta: 'erro',
  erro_comum: 'erro',
  mensagem_aluno: 'precisa',
  prazo: 'prazo',
  prazo_mudou: 'prazo',
  prova: 'prazo',
};

function ItemDaLista({
  n,
  ler,
  arquivar,
  abrir,
  compacto,
  focado,
  arquivadas,
}: {
  n: Notificacao;
  ler: (ids: number[], lida: boolean) => void;
  arquivar: (ids: number[], arquivada: boolean) => void;
  abrir: (n: Notificacao) => void;
  compacto?: boolean;
  focado?: boolean;
  arquivadas?: boolean;
}) {
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (focado) ref.current?.scrollIntoView({ block: 'nearest' });
  }, [focado]);
  return (
    <div ref={ref} className={`nt-item ${n.lida ? 'lida' : 'nova'} ${focado ? 'focado' : ''} tom-${TOM[n.tipo] ?? 'normal'}`} data-id={n.id}>
      <button type="button" className="nt-item-abrir" onClick={() => abrir(n)}>
        <span className="nt-item-ponto" aria-hidden />
        {n.autor ? <Pessoa nome={n.autor} chave={n.autor} tamanho={compacto ? 26 : 30} /> : <span className="nt-item-sem-autor" aria-hidden />}
        <span className="nt-item-corpo">
          <span className="nt-item-titulo">
            {n.titulo}
            {n.quantos > 1 && <span className="nt-item-quantos">{n.quantos}</span>}
          </span>
          {n.texto && <span className="nt-item-texto">{n.texto}</span>}
          <span className="nt-item-meta">
            {n.turma_titulo ? `${n.turma_titulo}, ` : ''}
            {haQuanto(n.criada)}
            {n.essencial && <span className="nt-item-essencial">, aviso que não desliga</span>}
          </span>
        </span>
      </button>
      <div className="nt-item-acoes">
        <BotaoIcone
          rotulo={n.lida ? 'Marcar como não lida' : 'Marcar como lida'}
          teclas={compacto ? undefined : ['U']}
          variante="fantasma"
          tamanho="p"
          onClick={() => ler([n.id], !n.lida)}
          icone={n.lida ? <span className="nt-bola" aria-hidden /> : <Check size={14} />}
        />
        <BotaoIcone
          rotulo={arquivadas ? 'Tirar do arquivo' : 'Arquivar'}
          teclas={compacto ? undefined : ['E']}
          variante="fantasma"
          tamanho="p"
          onClick={() => arquivar([n.id], !arquivadas)}
          icone={arquivadas ? <ArchiveRestore size={14} /> : <Archive size={14} />}
        />
      </div>
    </div>
  );
}

// ----- a página --------------------------------------------------------------------------

export function CentralDeNotificacoes({ voltar }: { voltar: () => void }) {
  const { mudou } = useContagem();
  const [aba, setAba] = useState<Aba>('tudo');
  const [turma, setTurma] = useState('');
  const [tipo, setTipo] = useState('');
  const [naoLidas, setNaoLidas] = useState(false);
  const [foco, setFoco] = useState<number | undefined>();
  const [opcoes, setOpcoes] = useState<{
    turmas: { id: string; titulo: string }[];
    tipos: { id: string; nome: string }[];
  } | null>(null);
  useEffect(() => {
    conta<{
      turmas: { id: string; titulo: string }[];
      tipos: { id: string; nome: string }[];
    }>('GET', 'preferencias').then(setOpcoes, () => {});
  }, []);
  const { lista, erro, recarregar, ler, arquivar } = useLista(aba, { turma, tipo, naoLidas }, mudou);
  const itens = lista?.itens ?? [];
  const indice = itens.findIndex((x) => x.id === foco);
  const teclas = (e: TeclaReact) => {
    if ((e.target as HTMLElement).closest('input, textarea, [role=combobox], [role=listbox]')) return;
    const n = itens[indice];
    const mover = (d: number) => {
      const i = Math.max(0, Math.min(itens.length - 1, (indice < 0 ? (d > 0 ? -1 : itens.length) : indice) + d));
      setFoco(itens[i]?.id);
    };
    if (e.key === 'j' || e.key === 'ArrowDown') mover(1);
    else if (e.key === 'k' || e.key === 'ArrowUp') mover(-1);
    else if (e.key === 'Enter' && n) abrirNotificacao(n);
    else if ((e.key === 'e' || e.key === 'E') && n) {
      mover(1);
      arquivar([n.id], aba !== 'arquivadas');
    } else if (e.key === 'u' && n) ler([n.id], !n.lida);
    else if (e.key === 'U' && e.shiftKey)
      ler(
        itens.filter((x) => !x.lida).map((x) => x.id),
        true,
      );
    else return;
    e.preventDefault();
  };
  return (
    <section className="nt-pagina" tabIndex={-1} onKeyDown={teclas}>
      <div className="nt-pagina-topo">
        <div>
          <h1>Notificações</h1>
          <p className="pn-texto-2">
            {lista ? (lista.nao_lidas ? `${lista.nao_lidas} sem ler` : 'Tudo lido') : ' '}
            {lista?.precisa ? `, ${lista.precisa} ${lista.precisa === 1 ? 'precisa' : 'precisam'} de você` : ''}
          </p>
        </div>
        <div className="nt-pagina-acoes">
          <Botao
            variante="fantasma"
            tamanho="p"
            icone={<CheckCheck size={14} />}
            disabled={!lista?.nao_lidas}
            onClick={() =>
              ler(
                itens.filter((x) => !x.lida).map((x) => x.id),
                true,
              )
            }
          >
            Marcar todas como lidas
          </Botao>
          <Botao variante="secundario" tamanho="p" icone={<Settings2 size={14} />} onClick={() => (location.hash = 'preferencias')}>
            Preferências
          </Botao>
          <BotaoIcone rotulo="Fechar" variante="fantasma" tamanho="p" onClick={voltar} icone={<X size={15} />} />
        </div>
      </div>
      <div className="nt-filtros">
        <Abas
          rotulo="Quais notificações"
          valor={aba}
          aoMudar={(a) => {
            setAba(a);
            setFoco(undefined);
          }}
          abas={[
            { valor: 'tudo', rotulo: 'Tudo' },
            {
              valor: 'precisa',
              rotulo: 'Precisa de você',
              conta: lista?.precisa || undefined,
            },
            { valor: 'arquivadas', rotulo: 'Arquivadas' },
          ]}
        />
        <div className="nt-filtros-dir">
          <Selecao
            rotulo="Turma"
            tamanho="p"
            valor={turma || 'todas'}
            aoMudar={(v) => setTurma(v === 'todas' ? '' : v)}
            opcoes={[
              { valor: 'todas', rotulo: 'Todas as turmas' },
              ...(opcoes?.turmas ?? []).map((t) => ({
                valor: t.id,
                rotulo: t.titulo,
              })),
            ]}
          />
          <Selecao
            rotulo="Tipo"
            tamanho="p"
            valor={tipo || 'todos'}
            aoMudar={(v) => setTipo(v === 'todos' ? '' : v)}
            opcoes={[
              { valor: 'todos', rotulo: 'Todos os tipos' },
              ...(opcoes?.tipos ?? []).map((t) => ({
                valor: t.id,
                rotulo: t.nome,
              })),
            ]}
          />
          <Chave ligada={naoLidas} aoMudar={setNaoLidas}>
            Só sem ler
          </Chave>
        </div>
      </div>
      {lista?.em_prova && <p className="nt-prova">Você está numa prova: até ela acabar, só aparece o que é da prova.</p>}
      <div className="nt-pagina-lista">
        {erro ? (
          <ErroDeCarga mensagem={erro} tentar={recarregar} />
        ) : !lista ? (
          <Esqueleto linhas={6} alto={44} />
        ) : itens.length === 0 ? (
          <VazioDaAba aba={aba} />
        ) : (
          <Itens itens={itens} ler={ler} arquivar={arquivar} abrir={abrirNotificacao} foco={foco} arquivadas={aba === 'arquivadas'} />
        )}
      </div>
      <p className="nt-teclas pn-texto-3">
        <Atalho teclas={['J']} /> <Atalho teclas={['K']} /> para andar, <Atalho teclas={['Enter']} /> abre, <Atalho teclas={['E']} /> arquiva, <Atalho teclas={['U']} /> marca como lida ou não,{' '}
        <Atalho teclas={['Shift', 'U']} /> lê todas.
      </p>
    </section>
  );
}

/** Mostra "silenciada" no lugar do sino quando a turma está em silêncio. */
export function SinoSilenciado() {
  return <BellOff size={14} aria-label="Turma silenciada" />;
}
