// A mesa do professor: um lugar só para a turma inteira. A coluna da esquerda
// leva às partes (visão geral, correção, erros da turma, atividades, provas,
// notas, alunos, exercícios, registro e configurações), cada uma com a sua
// contagem. Ctrl+K (Command+K no Mac) abre a busca por parte, aluno ou atividade.
import { useCallback, useEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { AnimatePresence, motion } from 'motion/react';
import { Atalho, Pessoa, TECLA_CMD } from '../componentes/ui';
import { Moon, Search, Sun } from 'lucide-react';
import { ABRIR, api, TURMA, type Inicio } from './api';
import type { Mesa as DadosDaMesa } from './mesaApi';
import { Situacao, useDados } from './comum';
import { AbaExercicios } from './Exercicios';
import { AbaProvas } from './Provas';
import { AbaNotas } from './Notas';
import { AbaAlunos, AbaAtividades } from './Gestao';
import { AbaRegistro } from './Registro';
import { VisaoDaTurma } from './Visao';
import { Corrigir } from './Corrigir';
import { OndeTrava } from './OndeTrava';
import { ConfiguracoesDaTurma } from './Configuracoes';
import { AlunoDaTurma } from './AlunoDaTurma';
import { LogoDaTurma } from '../turmas/Capa';
import { AbaMensagens } from './Mensagens';
import { Sino } from '../turmas/Notificacoes';

export type Parte =
  | 'visao'
  | 'corrigir'
  | 'trava'
  | 'alunos'
  | 'atividades'
  | 'provas'
  | 'exercicios'
  | 'notas'
  | 'registro'
  | 'mensagens'
  | 'turma';

/** Para onde ir, com o que abrir lá (uma atividade, um aluno, um exercício). */
export interface Destino {
  parte: Parte;
  atividade?: number;
  conta?: number;
  exercicio?: string;
  /** Na parte de mensagens: a mensagem aberta; -1 é uma nova. */
  mensagem?: number;
}

const PARTES: { id: Parte; rotulo: string; grupo: string; atalho?: string }[] = [
  { id: 'visao', rotulo: 'Visão geral', grupo: 'Acompanhar', atalho: 'G V' },
  { id: 'corrigir', rotulo: 'Corrigir', grupo: 'Acompanhar', atalho: 'G C' },
  { id: 'trava', rotulo: 'Erros da turma', grupo: 'Acompanhar', atalho: 'G T' },
  { id: 'notas', rotulo: 'Notas', grupo: 'Acompanhar', atalho: 'G O' },
  { id: 'mensagens', rotulo: 'Mensagens', grupo: 'Acompanhar', atalho: 'G M' },
  { id: 'atividades', rotulo: 'Atividades', grupo: 'Preparar', atalho: 'G A' },
  { id: 'provas', rotulo: 'Provas', grupo: 'Preparar', atalho: 'G P' },
  { id: 'exercicios', rotulo: 'Exercícios', grupo: 'Preparar', atalho: 'G E' },
  { id: 'alunos', rotulo: 'Alunos', grupo: 'Turma', atalho: 'G L' },
  { id: 'turma', rotulo: 'Configurações', grupo: 'Turma' },
  { id: 'registro', rotulo: 'Registro', grupo: 'Turma' },
];

const TITULO: Record<Parte, string> = {
  visao: 'Visão geral',
  corrigir: 'Corrigir',
  trava: 'Erros da turma',
  alunos: 'Alunos',
  atividades: 'Atividades',
  provas: 'Provas',
  exercicios: 'Exercícios',
  notas: 'Notas',
  registro: 'Registro',
  mensagens: 'Mensagens',
  turma: 'Configurações da turma',
};

/** O endereço de cada parte fica no #, para voltar e mandar o link. */
function lerDestino(): Destino {
  const h = new URLSearchParams(location.hash.replace(/^#/, ''));
  const parte = (h.get('parte') as Parte) || (ABRIR.startsWith('prova:') ? 'provas' : ABRIR ? 'trava' : 'visao');
  const ok = PARTES.some((p) => p.id === parte) ? parte : 'visao';
  const n = (k: string) => (h.get(k) ? Number(h.get(k)) : undefined);
  return { parte: ok, atividade: n('atividade'), conta: n('conta'), exercicio: h.get('exercicio') || undefined, mensagem: n('mensagem') };
}

function escreverDestino(d: Destino) {
  const h = new URLSearchParams();
  h.set('parte', d.parte);
  if (d.atividade) h.set('atividade', String(d.atividade));
  if (d.conta) h.set('conta', String(d.conta));
  if (d.exercicio) h.set('exercicio', d.exercicio);
  if (d.mensagem) h.set('mensagem', String(d.mensagem));
  history.pushState(null, '', `#${h}`);
}

function trocarTema() {
  const el = document.documentElement;
  const novo = el.dataset.tema === 'escuro' ? 'claro' : 'escuro';
  el.dataset.tema = novo;
  try {
    localStorage.setItem('gandr.tema', novo);
  } catch {
    /* sem armazenamento */
  }
}

/** Com a aba à vista, de quanto em quanto tempo os números são pedidos de novo. */
const VOLTA_DA_MESA = 20_000;

export function MesaDoProfessor({ inicio, recarregarInicio, rodape }: { inicio: Inicio; recarregarInicio: () => void; rodape?: ReactNode }) {
  const mesa = useDados(() => api<DadosDaMesa>('GET', 'mesa'), []);
  const [destino, setDestino] = useState<Destino>(lerDestino);
  const [busca, setBusca] = useState(false);
  const [menu, setMenu] = useState(false);
  const [, setTema] = useState(0);
  const principal = useRef<HTMLElement>(null);

  const ir = useCallback((d: Destino) => {
    escreverDestino(d);
    setDestino(d);
    setMenu(false);
    principal.current?.scrollTo?.({ top: 0 });
    window.scrollTo({ top: 0 });
  }, []);

  useEffect(() => {
    const voltar = () => setDestino(lerDestino());
    addEventListener('popstate', voltar);
    return () => removeEventListener('popstate', voltar);
  }, []);

  // A aula anda com o painel aberto: um aluno entra na turma, outro entrega. Os
  // números são pedidos de novo ao trocar de parte, ao voltar para a aba e, com
  // ela à vista, a cada 20 segundos.
  const destinoAnterior = useRef(destino);
  useEffect(() => {
    if (destinoAnterior.current !== destino) mesa.recarregar();
    destinoAnterior.current = destino;
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [destino]);
  useEffect(() => {
    const pedir = () => {
      if (document.visibilityState === 'visible') mesa.recarregar();
    };
    const t = setInterval(pedir, VOLTA_DA_MESA);
    document.addEventListener('visibilitychange', pedir);
    return () => {
      clearInterval(t);
      document.removeEventListener('visibilitychange', pedir);
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  // Se o servidor parar de responder, os últimos números ficam na tela e um
  // aviso diz de quando eles são. O estado só muda com a resposta, para o aviso
  // não piscar a cada pedido.
  const [semResposta, setSemResposta] = useState('');
  useEffect(() => {
    if (!mesa.carregando) setSemResposta(mesa.erro);
  }, [mesa.carregando, mesa.erro]);

  // Ctrl+K (ou /) abre a busca; G e uma letra vão direto para a parte
  useEffect(() => {
    let g = 0;
    const tecla = (e: KeyboardEvent) => {
      const alvo = e.target as HTMLElement;
      const digitando = alvo.closest('input, textarea, select, [contenteditable="true"]');
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        setBusca((b) => !b);
        return;
      }
      if (digitando || e.ctrlKey || e.metaKey || e.altKey) return;
      if (e.key === '/') {
        e.preventDefault();
        setBusca(true);
        return;
      }
      if (e.key.toLowerCase() === 'g') {
        g = Date.now();
        return;
      }
      if (Date.now() - g < 1200) {
        if (e.key.toUpperCase() === 'N' && TURMA) {
          e.preventDefault();
          location.assign('turmas.html#notificacoes');
          g = 0;
          return;
        }
        const p = PARTES.find((x) => x.atalho?.endsWith(` ${e.key.toUpperCase()}`));
        if (p) {
          e.preventDefault();
          ir({ parte: p.id });
        }
        g = 0;
      }
    };
    addEventListener('keydown', tecla);
    return () => removeEventListener('keydown', tecla);
  }, [ir]);

  const m = mesa.dados;
  const contagem = useMemo(() => {
    const c: Partial<Record<Parte, number>> = {};
    if (m) {
      c.corrigir = m.pendencias.avaliar.length;
      c.alunos = m.alunos.length;
      c.atividades = m.atividades.length;
    }
    c.provas = inicio.provas.length;
    c.exercicios = inicio.exercicios.filter((e) => e.da_turma).length;
    return c;
  }, [m, inicio]);
  const urgente: Partial<Record<Parte, boolean>> = { corrigir: (contagem.corrigir ?? 0) > 0 };
  const escuro = document.documentElement.dataset.tema === 'escuro';
  const grupos = [...new Set(PARTES.map((p) => p.grupo))];
  const recarregar = () => {
    mesa.recarregar();
    recarregarInicio();
  };

  const nav = (
    <nav className="ms-nav" aria-label="Partes da turma">
      {grupos.map((g) => (
        <div key={g} className="ms-grupo">
          <span className="ms-grupo-nome">{g}</span>
          {PARTES.filter((p) => p.grupo === g)
            .filter((p) => p.id !== 'turma' || TURMA)
            .map((p) => (
              <a
                key={p.id}
                href={`#parte=${p.id}`}
                className={destino.parte === p.id ? 'ativa' : ''}
                aria-current={destino.parte === p.id ? 'page' : undefined}
                onClick={(e) => {
                  e.preventDefault();
                  ir({ parte: p.id });
                }}
              >
                <span>{p.rotulo}</span>
                {contagem[p.id] !== undefined && contagem[p.id]! > 0 && (
                  <span className={`ms-conta ${urgente[p.id] ? 'urgente' : ''}`}>{contagem[p.id]}</span>
                )}
              </a>
            ))}
        </div>
      ))}
    </nav>
  );

  return (
    <div className="ms">
      <aside className={`ms-lado ${menu ? 'aberto' : ''}`}>
        <div className="ms-topo-lado">
          <a href="index.html" className="ms-logo" aria-label="Abrir o editor">
            gandr<span>.</span>
          </a>
          <button type="button" className="ms-busca-lado" onClick={() => setBusca(true)}>
            <Search size={14} aria-hidden />
            <span>Ir para</span>
            <Atalho teclas={[TECLA_CMD, 'K']} />
          </button>
          {TURMA && <Sino verTudo={() => location.assign('turmas.html#notificacoes')} />}
        </div>
        <div className="ms-turma">
          <LogoDaTurma aparencia={m?.aparencia} altura={26} className="ms-turma-logo" />
          <strong>{inicio.turma.titulo}</strong>
          <span>Professor: {inicio.professor}</span>
        </div>
        {nav}
        <div className="ms-pe">
          {TURMA && (
            <a className="ms-pe-link" href="turmas.html">
              Minhas turmas
            </a>
          )}
          {rodape}
          <button
            type="button"
            className="ms-pe-link"
            onClick={() => {
              trocarTema();
              setTema((x) => x + 1);
            }}
          >
            {escuro ? <Sun size={14} aria-hidden /> : <Moon size={14} aria-hidden />}
            {escuro ? 'Tema claro' : 'Tema escuro'}
          </button>
        </div>
      </aside>
      <div className="ms-celular">
        <button type="button" className="ms-menu" aria-expanded={menu} onClick={() => setMenu((x) => !x)}>
          {TITULO[destino.parte]}
        </button>
        <button type="button" className="ms-busca-lado" onClick={() => setBusca(true)} aria-label="Ir para">
          <Search size={15} aria-hidden />
        </button>
        {TURMA && <Sino verTudo={() => location.assign('turmas.html#notificacoes')} compacto />}
      </div>
      <main className="ms-principal" ref={principal}>
        <Situacao carregando={mesa.carregando && !m} erro={m ? '' : mesa.erro} tentar={mesa.recarregar}>
          {m && semResposta && (
            <p className="ms-aviso-linha ms-sem-resposta" role="status">
              Números das {new Date(m.agora * 1000).toLocaleTimeString('pt-BR', { hour: '2-digit', minute: '2-digit' })}. Não foi possível atualizar: {semResposta}.
            </p>
          )}
          {m && (
            <AnimatePresence mode="wait" initial={false}>
              <motion.div key={destino.parte} initial={{ opacity: 0, y: 4 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0 }} transition={{ duration: 0.14 }}>
                {destino.parte === 'visao' && <VisaoDaTurma mesa={m} inicio={inicio} ir={ir} />}
                {destino.parte === 'corrigir' && <Corrigir mesa={m} destino={destino} ir={ir} mudou={mesa.recarregar} />}
                {destino.parte === 'trava' && <OndeTrava mesa={m} inicio={inicio} ir={ir} exercicio={destino.exercicio} />}
                {destino.parte === 'alunos' && destino.conta && <AlunoDaTurma mesa={m} conta={destino.conta} ir={ir} mudou={mesa.recarregar} />}
                {destino.parte === 'mensagens' && (
                  <section className="ms-parte">
                    <div className="ms-cabeca">
                      <div>
                        <h1>Mensagens</h1>
                        <p className="pn-texto-2">Os alunos recebem no Gandr e por e-mail.</p>
                      </div>
                    </div>
                    <AbaMensagens mesa={m} inicio={inicio} destino={destino} ir={ir} />
                  </section>
                )}
                {destino.parte !== 'visao' && destino.parte !== 'corrigir' && destino.parte !== 'trava' && destino.parte !== 'mensagens' && !(destino.parte === 'alunos' && destino.conta) && (
                  <section className="ms-parte">
                    <header className="ms-cabeca">
                      <div>
                        <h1>{TITULO[destino.parte]}</h1>
                      </div>
                    </header>
                    <div className="ms-antiga">
                      {destino.parte === 'notas' && <AbaNotas inicio={inicio} />}
                      {destino.parte === 'atividades' && <AbaAtividades mudou={mesa.recarregar} />}
                      {destino.parte === 'alunos' && <AbaAlunos mudou={mesa.recarregar} />}
                      {destino.parte === 'exercicios' && <AbaExercicios inicio={inicio} recarregar={recarregar} />}
                      {destino.parte === 'provas' && <AbaProvas inicio={inicio} recarregar={recarregar} />}
                      {destino.parte === 'registro' && <AbaRegistro />}
                      {destino.parte === 'turma' && <ConfiguracoesDaTurma mudou={mesa.recarregar} />}
                    </div>
                  </section>
                )}
              </motion.div>
            </AnimatePresence>
          )}
        </Situacao>
      </main>
      <AnimatePresence>{busca && m && <Busca mesa={m} fechar={() => setBusca(false)} ir={ir} />}</AnimatePresence>
      {menu && <button type="button" className="ms-veu" aria-label="Fechar o menu" onClick={() => setMenu(false)} />}
    </div>
  );
}

interface Item {
  id: string;
  texto: string;
  detalhe: string;
  teclas?: string[];
  destino: Destino;
}

/** Ctrl+K: ir para uma parte, um aluno ou uma atividade digitando. */
function Busca({ mesa, fechar, ir }: { mesa: DadosDaMesa; fechar: () => void; ir: (d: Destino) => void }) {
  const [q, setQ] = useState('');
  const [sel, setSel] = useState(0);
  const lista = useRef<HTMLUListElement>(null);
  const itens = useMemo<Item[]>(() => {
    const partes: Item[] = PARTES.filter((p) => p.id !== 'turma' || TURMA).map((p) => ({
      id: `p:${p.id}`,
      texto: p.rotulo,
      detalhe: '',
      teclas: p.atalho?.split(' '),
      destino: { parte: p.id },
    }));
    const alunos: Item[] = mesa.alunos.map((a) => ({
      id: `a:${a.conta}`,
      texto: a.nome,
      detalhe: a.matricula ? `aluno, matrícula ${a.matricula}` : 'aluno',
      destino: { parte: 'alunos', conta: a.conta },
    }));
    const atividades: Item[] = mesa.atividades.flatMap((a) => [
      { id: `c:${a.id}`, texto: `Corrigir ${a.titulo}`, detalhe: a.tipo === 'prova' ? 'prova' : 'atividade', destino: { parte: 'corrigir', atividade: a.id } as Destino },
    ]);
    const sem = (t: string) =>
      t
        .normalize('NFD')
        .replace(/[\u0300-\u036f]/g, '')
        .toLowerCase();
    const termo = sem(q.trim());
    const todos = [...partes, ...atividades, ...alunos];
    if (!termo) return todos.slice(0, 12);
    // primeiro o que começa uma palavra com o que foi digitado
    const nota = (i: Item) => {
      const t = sem(i.texto);
      if (t.startsWith(termo)) return 0;
      if (t.split(/\s+/).some((w) => w.startsWith(termo))) return 1;
      return sem(`${i.texto} ${i.detalhe}`).includes(termo) ? 2 : 9;
    };
    return todos
      .map((i) => [nota(i), i] as const)
      .filter(([n]) => n < 9)
      .sort((a, b) => a[0] - b[0])
      .map(([, i]) => i)
      .slice(0, 12);
  }, [q, mesa]);
  useEffect(() => setSel(0), [q]);
  useEffect(() => {
    lista.current?.children[sel]?.scrollIntoView({ block: 'nearest' });
  }, [sel]);
  const escolher = (i?: Item) => {
    if (!i) return;
    fechar();
    ir(i.destino);
  };
  return (
    <motion.div className="ms-janela-fundo" initial={{ opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0 }} onMouseDown={(e) => e.target === e.currentTarget && fechar()}>
      <motion.div
        className="ms-janela"
        role="dialog"
        aria-label="Ir para"
        initial={{ opacity: 0, y: -8, scale: 0.98 }}
        animate={{ opacity: 1, y: 0, scale: 1 }}
        exit={{ opacity: 0, y: -6 }}
        transition={{ duration: 0.14 }}
      >
        <label className="ms-busca-campo">
          <Search size={16} aria-hidden />
          <input
            autoFocus
            value={q}
            onChange={(e) => setQ(e.target.value)}
            placeholder="Buscar página, aluno ou atividade"
            aria-label="Buscar página, aluno ou atividade"
            onKeyDown={(e) => {
              if (e.key === 'Escape') fechar();
              else if (e.key === 'ArrowDown') (e.preventDefault(), setSel((s) => Math.min(itens.length - 1, s + 1)));
              else if (e.key === 'ArrowUp') (e.preventDefault(), setSel((s) => Math.max(0, s - 1)));
              else if (e.key === 'Enter') escolher(itens[sel]);
            }}
          />
          <kbd>Esc</kbd>
        </label>
        <ul ref={lista} className="ms-busca-lista" role="listbox">
          {itens.map((i, k) => (
            <li key={i.id} role="option" aria-selected={k === sel}>
              <button type="button" className={k === sel ? 'sel' : ''} onMouseEnter={() => setSel(k)} onClick={() => escolher(i)}>
                {k === sel && <motion.span layoutId="ms-busca-sel" className="ms-busca-fundo" transition={{ type: 'spring', stiffness: 700, damping: 46 }} />}
                <span className="ms-busca-texto">
                  {i.id.startsWith('a:') && <Pessoa nome={i.texto} chave={Number(i.id.slice(2))} foto={mesa.fotos?.[i.id.slice(2)]} tamanho={22} />}
                  {i.texto}
                </span>
                {i.teclas ? <Atalho teclas={i.teclas} /> : <span className="ms-mudo ms-busca-detalhe">{i.detalhe}</span>}
              </button>
            </li>
          ))}
          {!itens.length && <li className="ms-vazio-curto">Nada com "{q}".</li>}
        </ul>
      </motion.div>
    </motion.div>
  );
}
