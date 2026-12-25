// Mensagens da turma, na mesa do professor. A lista (enviadas, agendadas,
// rascunhos, conversas abertas pelos alunos e as automáticas), o editor com a
// prévia ao lado e o acompanhamento de cada mensagem, aluno por aluno.
//
// O editor guarda sozinho (rascunho), escolhe quem recebe pela situação na
// turma (quem não entregou, nota abaixo de, quem sumiu) mostrando os nomes, usa
// os campos que trocam pelo dado de cada aluno e mostra o e-mail como ele chega:
// no computador e no celular, claro e escuro, só o texto e a linha da caixa de
// entrada, aluno por aluno. Enviar mostra quantos recebem e dá 10 segundos
// para desfazer.
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { AnimatePresence, motion } from 'motion/react';
import {
  ArrowLeft,
  CalendarClock,
  ChevronLeft,
  ChevronRight,
  Clock,
  FlaskConical,
  Mail,
  Monitor,
  Moon,
  PenLine,
  Plus,
  RefreshCw,
  RotateCcw,
  Save,
  Send,
  Smartphone,
  Sun,
  Trash2,
  X,
} from 'lucide-react';
import { Abas, Botao, BotaoIcone, Campo, Chave, ErroDeCarga, Esqueleto, Janela, Marcar, MenuConteudo, MenuGatilho, MenuItem, MenuRaiz, MenuRotulo, MenuSeparador, Pessoa, Segmento, Selecao, useAcao, useAvisos, Vazio } from '../componentes/ui';
import { conta } from '../turmas/api';
import {
  acaoDaTurma,
  assuntoLegivel,
  nomeDoCampo,
  haQuanto,
  SITUACOES,
  textoDoCorpo,
  type Acompanhado,
  type Bloco,
  type Destinatario,
  type Destino as DestinoDaMensagem,
  type Mensagem,
  type Modelo,
  type Pedaco,
  type Previa,
  type Regra,
  type Resposta,
} from '../turmas/avisos';
import { CorpoLido } from '../turmas/Corpo';
import { Fio } from '../turmas/Fio';
import { MOLA } from '../turmas/comum';
import { TURMA, type Inicio } from './api';
import type { Mesa } from './mesaApi';
import { EditorDeTexto, type ControleDoEditor } from './EditorDeTexto';
import type { Destino } from './Mesa';

type Lista = 'enviadas' | 'agendadas' | 'rascunhos' | 'conversas' | 'automaticas';
const T = encodeURIComponent(TURMA);

export function AbaMensagens({ mesa, inicio, destino, ir }: { mesa: Mesa; inicio: Inicio; destino: Destino; ir: (d: Destino) => void }) {
  if (!TURMA)
    return (
      <Vazio titulo="Mensagens ficam na versão pelo navegador">
        Abra a turma pela página de turmas do servidor para mandar avisos e mensagens aos alunos.
      </Vazio>
    );
  if (destino.mensagem === -1) return <Compositor key="nova" mesa={mesa} inicio={inicio} ir={ir} atividade={destino.atividade} contas={destino.conta ? [destino.conta] : undefined} />;
  if (destino.mensagem) return <AbrirMensagem key={destino.mensagem} id={destino.mensagem} mesa={mesa} inicio={inicio} ir={ir} />;
  return <ListaDeMensagens ir={ir} mesa={mesa} />;
}

// ----- a lista ---------------------------------------------------------------------------

function useMensagens() {
  const [lista, setLista] = useState<Mensagem[] | null>(null);
  const [erro, setErro] = useState('');
  const carregar = useCallback(() => {
    setErro('');
    conta<{ mensagens: Mensagem[] }>('GET', `turmas/${T}/mensagens`).then((r) => setLista(r.mensagens), (e: Error) => setErro(e.message));
  }, []);
  useEffect(carregar, [carregar]);
  return { lista, erro, carregar };
}

function paraQuem(d: DestinoDaMensagem, mesa: Mesa, atividade?: number | null) {
  const s = SITUACOES.find((x) => x.id === d.tipo);
  if (d.tipo === 'escolhidos') {
    const nomes = (d.contas ?? []).map((c) => mesa.alunos.find((a) => a.conta === c)?.nome.split(' ')[0]).filter(Boolean);
    return nomes.length <= 3 ? nomes.join(', ') : `${nomes.slice(0, 2).join(', ')} e mais ${nomes.length - 2}`;
  }
  if (d.tipo === 'professores') return 'Professores da turma';
  if (!s) return 'Turma toda';
  const titulo = atividade ? mesa.atividades.find((a) => a.id === atividade)?.titulo.split(':')[0] : undefined;
  const base = s.valor ? `${s.rotulo} ${String(d.valor ?? '').replace('.', ',')}${s.valor === 'dias' ? ' dias' : ''}` : s.rotulo;
  return s.atividade && titulo ? `${base} na ${titulo}` : base;
}

function ListaDeMensagens({ ir, mesa }: { ir: (d: Destino) => void; mesa: Mesa }) {
  const { lista, erro, carregar } = useMensagens();
  const [aba, setAba] = useState<Lista>('enviadas');
  const grupos = useMemo(() => {
    const g: Record<Lista, Mensagem[]> = { enviadas: [], agendadas: [], rascunhos: [], conversas: [], automaticas: [] };
    for (const m of lista ?? []) {
      if (m.tipo === 'conversa') g.conversas.push(m);
      else if (m.estado === 'rascunho') g.rascunhos.push(m);
      else if (m.estado === 'agendada' || m.estado === 'enviando') g.agendadas.push(m);
      else if (m.estado === 'enviada') g.enviadas.push(m);
    }
    return g;
  }, [lista]);
  const conversasNovas = grupos.conversas.filter((m) => (m.respostas ?? 0) > 0).length;
  return (
    <div className="mg">
      <div className="mg-topo">
        <Abas
          rotulo="Quais mensagens"
          valor={aba}
          aoMudar={setAba}
          abas={[
            { valor: 'enviadas', rotulo: 'Enviadas', conta: grupos.enviadas.length || undefined },
            { valor: 'agendadas', rotulo: 'Agendadas', conta: grupos.agendadas.length || undefined },
            { valor: 'rascunhos', rotulo: 'Rascunhos', conta: grupos.rascunhos.length || undefined },
            { valor: 'conversas', rotulo: 'Conversas', conta: conversasNovas || undefined },
            { valor: 'automaticas', rotulo: 'Automáticas' },
          ]}
        />
        <Botao variante="primario" tamanho="p" icone={<Plus size={14} />} onClick={() => ir({ parte: 'mensagens', mensagem: -1 })}>
          Nova mensagem
        </Botao>
      </div>
      <AnimatePresence mode="wait">
        <motion.div key={aba} initial={{ opacity: 0, y: 4 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0 }} transition={{ duration: 0.14 }}>
          {aba === 'automaticas' ? (
            <Automaticas mesa={mesa} />
          ) : erro ? (
            <ErroDeCarga mensagem={erro} tentar={carregar} />
          ) : !lista ? (
            <Esqueleto linhas={5} alto={52} />
          ) : grupos[aba].length === 0 ? (
            <VazioDaLista aba={aba} nova={() => ir({ parte: 'mensagens', mensagem: -1 })} />
          ) : (
            <ul className="mg-lista">
              {grupos[aba].map((m, i) => (
                <motion.li key={m.id} initial={{ opacity: 0, y: 6 }} animate={{ opacity: 1, y: 0 }} transition={{ delay: Math.min(i, 10) * 0.025, duration: 0.2, ease: MOLA }}>
                  <button type="button" className="mg-linha" onClick={() => ir({ parte: 'mensagens', mensagem: m.id })}>
                    <span className="mg-linha-texto">
                      <strong>{m.assunto ? <ComCampos texto={m.assunto} m={m} mesa={mesa} /> : 'Sem assunto'}</strong>
                      <span className="mg-linha-resumo">{m.tipo === 'conversa' ? m.resumo || 'Conversa' : m.corpo.length ? <ResumoDoCorpo m={m} mesa={mesa} /> : 'Sem texto ainda'}</span>
                    </span>
                    <span className="mg-linha-para pn-texto-2">{m.tipo === 'conversa' ? m.autor_nome : paraQuem(m.destino, mesa, m.atividade)}</span>
                    <EstadoDaLinha m={m} />
                  </button>
                </motion.li>
              ))}
            </ul>
          )}
        </motion.div>
      </AnimatePresence>
    </div>
  );
}

function EstadoDaLinha({ m }: { m: Mensagem }) {
  // três células de largura fixa: leitura, respostas ou falhas, quando
  let leitura: React.ReactNode = null;
  let extra: React.ReactNode = null;
  let quando: React.ReactNode = null;
  if (m.estado === 'rascunho') quando = <span className="pn-texto-3">Mudado {haQuanto(m.atualizada)}</span>;
  else if (m.estado === 'agendada' || m.estado === 'enviando')
    leitura = (
      <span className="mg-agendada">
        <Clock size={12} aria-hidden /> {m.sai ? haQuantoFuturo(m.sai) : 'saindo'}
      </span>
    );
  else if (m.tipo === 'conversa') {
    extra = (m.respostas ?? 0) > 0 && <span className="mg-respostas">{m.respostas} {m.respostas === 1 ? 'mensagem' : 'mensagens'}</span>;
    quando = haQuanto(m.atualizada);
  } else {
    const para = m.para ?? 0;
    leitura = (
      <span className="mg-lidas">
        <span className="mg-lidas-barra" style={{ ['--p' as string]: para ? `${((m.lidas ?? 0) / para) * 100}%` : '0%' }} aria-hidden />
        Leram {m.lidas ?? 0} de {para}
      </span>
    );
    extra =
      (m.falhas ?? 0) > 0 ? (
        <span className="mg-falhas">{m.falhas} sem e-mail</span>
      ) : (m.respostas ?? 0) > 0 ? (
        <span className="mg-respostas">
          {m.respostas} {m.respostas === 1 ? 'resposta' : 'respostas'}
        </span>
      ) : null;
    quando = m.enviada ? haQuanto(m.enviada) : '';
  }
  return (
    <>
      <span className="mg-celula mg-celula-leitura">{leitura}</span>
      <span className="mg-celula mg-celula-extra">{extra}</span>
      <span className="mg-celula mg-celula-quando pn-texto-3">{quando}</span>
    </>
  );
}

/** Um campo trocado pelo que ele vale na mensagem toda (a atividade, a turma,
 *  o prazo); os que mudam de aluno para aluno aparecem como peça. */
function valorFixo(nome: string, m: Mensagem, mesa: Mesa): string | null {
  const a = m.atividade ? mesa.atividades.find((x) => x.id === m.atividade) : undefined;
  if (nome === 'atividade') return a?.titulo.split(':')[0] ?? null;
  if (nome === 'prazo' && a?.prazo)
    return new Date(a.prazo * 1000).toLocaleString('pt-BR', { weekday: 'long', day: '2-digit', month: '2-digit', hour: '2-digit', minute: '2-digit' }).replace(',', '');
  if (nome === 'professor') return m.autor_nome;
  if (nome === 'link') return 'link da atividade';
  return null;
}

function ComCampos({ texto, m, mesa }: { texto: string; m: Mensagem; mesa: Mesa }) {
  const partes = texto.split(/(\{\w+\})/g);
  return (
    <>
      {partes.map((p, i) => {
        const c = /^\{(\w+)\}$/.exec(p)?.[1];
        if (!c) return <span key={i}>{p}</span>;
        const v = valorFixo(c, m, mesa);
        return v ? <span key={i}>{v}</span> : <span key={i} className="cp-campo">{nomeDoCampo(c)}</span>;
      })}
    </>
  );
}

function ResumoDoCorpo({ m, mesa }: { m: Mensagem; mesa: Mesa }) {
  const pedacos: Pedaco[] = [];
  for (const b of m.corpo) {
    if (b.t === 'p') pedacos.push(...b.c, { t: 'texto', v: ' ' });
    else if (b.t === 'lista') b.itens.forEach((it) => pedacos.push(...it, { t: 'texto', v: ' ' }));
    else pedacos.push({ t: 'texto', v: `${b.texto} ` });
    if (pedacos.length > 40) break;
  }
  return (
    <>
      {pedacos.map((p, i) => {
        if (p.t === 'texto') return <span key={i}>{p.v}</span>;
        if (p.t === 'link') return <span key={i}>{p.v || p.href}</span>;
        const v = valorFixo(p.nome, m, mesa);
        return v ? <span key={i}>{v}</span> : <span key={i} className="cp-campo">{nomeDoCampo(p.nome)}</span>;
      })}
    </>
  );
}

function haQuantoFuturo(s: number) {
  const d = new Date(s * 1000);
  const hora = d.toLocaleTimeString('pt-BR', { hour: '2-digit', minute: '2-digit' });
  const hoje = new Date();
  if (d.toDateString() === hoje.toDateString()) return `sai hoje às ${hora}`;
  const amanha = new Date(hoje);
  amanha.setDate(hoje.getDate() + 1);
  if (d.toDateString() === amanha.toDateString()) return `sai amanhã às ${hora}`;
  return `sai ${d.toLocaleDateString('pt-BR', { weekday: 'short', day: '2-digit', month: '2-digit' })} às ${hora}`;
}

function VazioDaLista({ aba, nova }: { aba: Lista; nova: () => void }) {
  const t: Record<Lista, [string, string]> = {
    enviadas: ['Nenhuma mensagem enviada', 'Avisos para a turma toda ou para quem está numa situação, como quem não entregou a Lista 2. Cada aluno recebe a sua, com o próprio nome.'],
    agendadas: ['Nada agendado', 'Ao enviar, escolha Agendar para mandar amanhã cedo, na segunda ou na hora que quiser.'],
    rascunhos: ['Nenhum rascunho', 'O que você começa a escrever fica guardado aqui sozinho.'],
    conversas: ['Nenhuma conversa', 'Quando um aluno usar Falar com o professor, a conversa aparece aqui e no sino.'],
    automaticas: ['', ''],
  };
  return (
    <Vazio
      titulo={t[aba][0]}
      acao={
        aba !== 'conversas' ? (
          <Botao tamanho="p" icone={<Plus size={14} />} onClick={nova}>
            Nova mensagem
          </Botao>
        ) : undefined
      }
    >
      {t[aba][1]}
    </Vazio>
  );
}

// ----- abrir uma: rascunho vai para o editor, o resto para o acompanhamento ----------------

interface Detalhe extends Mensagem {
  destinatarios: Acompanhado[];
  fios: { aluno: number; nome: string; fio: Resposta[] }[];
}

function AbrirMensagem({ id, mesa, inicio, ir }: { id: number; mesa: Mesa; inicio: Inicio; ir: (d: Destino) => void }) {
  const [d, setD] = useState<Detalhe | null>(null);
  const [erro, setErro] = useState('');
  const carregar = useCallback(() => {
    setErro('');
    conta<Detalhe>('GET', `turmas/${T}/mensagens/${id}`).then(setD, (e: Error) => setErro(e.message));
  }, [id]);
  useEffect(carregar, [carregar]);
  if (erro) return <ErroDeCarga mensagem={erro} tentar={carregar} />;
  if (!d) return <Esqueleto linhas={6} alto={40} />;
  if (d.estado === 'rascunho') return <Compositor mesa={mesa} inicio={inicio} ir={ir} existente={d} />;
  return <Acompanhamento d={d} mesa={mesa} ir={ir} recarregar={carregar} />;
}

const ESTADO: Record<Acompanhado['estado'], { rotulo: string; tom: string }> = {
  enviado: { rotulo: 'E-mail entregue ao servidor', tom: 'ok' },
  lido_antes: { rotulo: 'Leu no Gandr antes do e-mail', tom: 'ok' },
  so_plataforma: { rotulo: 'Só no Gandr, pela escolha do aluno', tom: 'neutro' },
  sem_email: { rotulo: 'Sem e-mail cadastrado, só no Gandr', tom: 'neutro' },
  na_fila: { rotulo: 'Na fila para sair', tom: 'andando' },
  nova_tentativa: { rotulo: 'Tentando de novo', tom: 'andando' },
  falhou: { rotulo: 'O e-mail falhou', tom: 'erro' },
  faltou_dado: { rotulo: 'Não recebeu: faltou dado', tom: 'erro' },
};

function Acompanhamento({ d, mesa, ir, recarregar }: { d: Detalhe; mesa: Mesa; ir: (x: Destino) => void; recarregar: () => void }) {
  const avisar = useAvisos();
  const reenviar = useAcao();
  const cancelar = useAcao();
  const falhas = d.destinatarios.filter((x) => x.estado === 'falhou').length;
  const lidas = d.destinatarios.filter((x) => x.lida).length;
  const fotos = mesa.fotos ?? {};
  const [filtro, setFiltro] = useState<'todos' | 'lidos' | 'nao' | 'problema'>('todos');
  const lista = d.destinatarios.filter((x) =>
    filtro === 'lidos' ? x.lida : filtro === 'nao' ? !x.lida : filtro === 'problema' ? x.estado === 'falhou' || x.estado === 'faltou_dado' : true,
  );
  const agendada = d.estado === 'agendada' || d.estado === 'enviando';
  const eu = useEu();
  return (
    <div className="mg mg-detalhe">
      <div className="mg-detalhe-topo">
        <Botao variante="fantasma" tamanho="p" icone={<ArrowLeft size={14} />} onClick={() => ir({ parte: 'mensagens' })}>
          Mensagens
        </Botao>
        {agendada && (
          <div className="mg-detalhe-acoes">
            <Botao
              tamanho="p"
              icone={<PenLine size={14} />}
              carregando={cancelar.andando}
              onClick={() =>
                void cancelar.rodar(async () => {
                  await acaoDaTurma(TURMA, 'mensagens/cancelar', { id: d.id });
                  avisar({ texto: 'Envio cancelado. A mensagem voltou para os rascunhos.', tipo: 'certo' });
                  recarregar();
                })
              }
            >
              Cancelar o envio e editar
            </Botao>
          </div>
        )}
      </div>
      <header className="mg-cabeca">
        <h2>
          <ComCampos texto={d.assunto} m={d} mesa={mesa} />
        </h2>
        <p className="pn-texto-2">
          {d.tipo === 'conversa'
            ? `Conversa aberta por ${d.autor_nome} ${haQuanto(d.criada)}`
            : agendada
              ? `${d.sai ? haQuantoFuturo(d.sai) : 'Saindo'}. Para: ${paraQuem(d.destino, mesa, d.atividade)}`
              : `Enviada ${d.enviada ? haQuanto(d.enviada) : ''} por ${d.autor_nome}. Para: ${paraQuem(d.destino, mesa, d.atividade)}`}
        </p>
      </header>
      {d.tipo !== 'conversa' && (
        <div className="mg-numeros">
          <div>
            <strong>{d.destinatarios.length}</strong>
            <span>receberam</span>
          </div>
          <div>
            <strong>{lidas}</strong>
            <span>leram no Gandr</span>
          </div>
          <div className={falhas ? 'erro' : ''}>
            <strong>{falhas}</strong>
            <span>e-mails falharam</span>
          </div>
          <div>
            <strong>{d.fios.length}</strong>
            <span>{d.fios.length === 1 ? 'respondeu' : 'responderam'}</span>
          </div>
        </div>
      )}
      <div className="mg-detalhe-grade">
        <div className="mg-detalhe-texto">
          {d.tipo !== 'conversa' && (
            <div className="mg-papel">
              <CorpoLido corpo={d.corpo} marcar />
            </div>
          )}
          {d.fios.length > 0 && (
            <div className="mg-fios">
              <h3>{d.tipo === 'conversa' ? 'Conversa' : 'Respostas'}</h3>
              {d.fios.map((f) => (
                <div key={f.aluno} className="mg-fio">
                  {d.tipo !== 'conversa' && (
                    <div className="mg-fio-aluno">
                      <Pessoa nome={f.nome} foto={fotos[String(f.aluno)]} chave={f.aluno} tamanho={24} />
                      <strong>{f.nome}</strong>
                    </div>
                  )}
                  <Fio mensagem={d.id} aluno={f.aluno} fio={f.fio} eu={eu} mudou={recarregar} />
                </div>
              ))}
            </div>
          )}
        </div>
        {d.tipo !== 'conversa' && (
          <aside className="mg-quem">
            <div className="mg-quem-topo">
              <Segmento
                rotulo="Quais alunos"
                tamanho="p"
                valor={filtro}
                aoMudar={setFiltro}
                opcoes={[
                  { valor: 'todos', rotulo: 'Todos' },
                  { valor: 'lidos', rotulo: 'Leram' },
                  { valor: 'nao', rotulo: 'Não leram' },
                  { valor: 'problema', rotulo: 'Com problema' },
                ]}
              />
              {falhas > 0 && (
                <Botao
                  tamanho="p"
                  icone={<RefreshCw size={14} />}
                  carregando={reenviar.andando}
                  onClick={() =>
                    void reenviar.rodar(async () => {
                      const r = await acaoDaTurma<{ voltaram: number }>(TURMA, 'mensagens/reenviar', { id: d.id });
                      avisar({ texto: `${r.voltaram} ${r.voltaram === 1 ? 'e-mail voltou' : 'e-mails voltaram'} para a fila`, tipo: 'certo' });
                      recarregar();
                    })
                  }
                >
                  Reenviar para quem falhou
                </Botao>
              )}
            </div>
            <ul className="mg-quem-lista">
              {lista.map((x) => (
                <li key={x.conta} className={`mg-quem-item tom-${ESTADO[x.estado].tom}`}>
                  <Pessoa nome={x.nome} foto={fotos[String(x.conta)]} chave={x.conta} tamanho={28} anel={x.lida ? 'verde' : undefined} />
                  <span className="mg-quem-texto">
                    <strong>{x.nome}</strong>
                    <span>
                      {x.lida ? `Leu ${haQuanto(x.lida)}` : 'Ainda não abriu'}. {ESTADO[x.estado].rotulo}
                      {x.falta ? ` (${x.falta})` : ''}
                    </span>
                    {x.erro && <span className="mg-quem-erro">{x.erro}</span>}
                  </span>
                  {x.respostas > 0 && <span className="mg-respostas">{x.respostas}</span>}
                </li>
              ))}
            </ul>
            <p className="pn-texto-3 mg-quem-nota">Lida conta quando o aluno abre no Gandr. O Gandr não põe rastreador no e-mail.</p>
          </aside>
        )}
      </div>
    </div>
  );
}

let euCache: number | null = null;
function useEu() {
  const [eu, setEu] = useState(euCache ?? 0);
  useEffect(() => {
    if (euCache) return;
    conta<{ conta: { id: number } }>('GET', 'eu').then((s) => {
      euCache = s.conta.id;
      setEu(s.conta.id);
    }, () => {});
  }, []);
  return eu;
}

// ----- o editor --------------------------------------------------------------------------

interface Rascunho {
  id?: number;
  tipo: 'aviso' | 'mensagem';
  assunto: string;
  pre: string;
  corpo: Bloco[];
  destino: DestinoDaMensagem;
  atividade: number | null;
  nota_no_email: boolean;
  responder: boolean;
  modelo?: string | number;
}

type Vista = 'computador' | 'celular' | 'texto' | 'caixa';

function Compositor({
  mesa,
  inicio,
  ir,
  existente,
  atividade,
  contas,
}: {
  mesa: Mesa;
  inicio: Inicio;
  ir: (d: Destino) => void;
  existente?: Detalhe;
  atividade?: number;
  contas?: number[];
}) {
  const avisar = useAvisos();
  const editor = useRef<ControleDoEditor>(null);
  const [r, setR] = useState<Rascunho>(() =>
    existente
      ? { id: existente.id, tipo: existente.tipo === 'mensagem' ? 'mensagem' : 'aviso', assunto: existente.assunto, pre: existente.pre, corpo: existente.corpo, destino: existente.destino, atividade: existente.atividade, nota_no_email: existente.nota_no_email, responder: existente.responder }
      : {
          tipo: contas ? 'mensagem' : 'aviso',
          assunto: '',
          pre: '',
          corpo: [],
          destino: contas ? { tipo: 'escolhidos', contas } : atividade ? { tipo: 'nao_entregou' } : { tipo: 'turma' },
          atividade: atividade ?? null,
          nota_no_email: false,
          responder: !!contas,
        },
  );
  const [salvo, setSalvo] = useState<number | null>(existente?.atualizada ?? null);
  const [modelos, setModelos] = useState<Modelo[]>([]);
  const [original, setOriginal] = useState<Modelo | null>(null);
  const [falta, setFalta] = useState<{ assunto?: boolean; corpo?: boolean }>({});
  const [confirmar, setConfirmar] = useState(false);
  const [agendar, setAgendar] = useState(false);
  const [salvarModelo, setSalvarModelo] = useState(false);
  const versao = useRef(0);
  const salvando = useRef<Promise<number> | null>(null);

  useEffect(() => {
    conta<{ modelos: Modelo[] }>('GET', `turmas/${T}/modelos`).then((x) => setModelos(x.modelos), () => {});
  }, []);

  // guarda sozinho, um pouco depois da última mudança
  const salvar = useCallback(async (atual: Rascunho): Promise<number> => {
    const v = ++versao.current;
    const p = acaoDaTurma<{ id: number; salva: number }>(TURMA, 'mensagens/salvar', { ...atual, id: atual.id }).then((x) => {
      if (v === versao.current) setSalvo(x.salva);
      setR((y) => (y.id ? y : { ...y, id: x.id }));
      return x.id;
    });
    salvando.current = p;
    return p;
  }, []);
  const primeiro = useRef(true);
  useEffect(() => {
    if (primeiro.current) {
      primeiro.current = false;
      return;
    }
    const vazio = !r.assunto.trim() && !r.corpo.length;
    if (vazio && !r.id) return;
    const t = setTimeout(() => void salvar(r).catch((e: Error) => avisar({ texto: e.message, tipo: 'erro' })), 900);
    return () => clearTimeout(t);
  }, [r, salvar, avisar]);
  const garantirSalvo = async () => {
    const id = await salvar(r);
    return id;
  };

  const mudar = (m: Partial<Rascunho>) => setR((x) => ({ ...x, ...m }));
  const situacao = SITUACOES.find((s) => s.id === r.destino.tipo) ?? SITUACOES[0];
  const atividades = mesa.atividades;

  const usarModelo = (m: Modelo) => {
    const dirty = r.assunto.trim() || r.corpo.length;
    const antes = { assunto: r.assunto, corpo: r.corpo };
    mudar({ assunto: m.assunto, corpo: m.corpo, modelo: m.id });
    editor.current?.carregar(m.corpo);
    setOriginal(m);
    if (dirty)
      avisar({
        texto: `Modelo ${m.nome} aplicado`,
        tipo: 'certo',
        desfazer: () => {
          mudar(antes);
          editor.current?.carregar(antes.corpo);
          setOriginal(null);
        },
      });
  };
  const mudouDoOriginal = original && (original.assunto !== r.assunto || JSON.stringify(original.corpo) !== JSON.stringify(r.corpo));

  const validar = () => {
    const f = { assunto: !r.assunto.trim(), corpo: !textoDoCorpo(r.corpo) };
    setFalta(f);
    if (f.assunto || f.corpo) {
      avisar({ texto: f.assunto ? 'Falta o assunto.' : 'Falta o texto da mensagem.', tipo: 'erro' });
      return false;
    }
    return true;
  };

  return (
    <div className="mg mg-editor">
      <div className="mg-detalhe-topo">
        <Botao variante="fantasma" tamanho="p" icone={<ArrowLeft size={14} />} onClick={() => ir({ parte: 'mensagens' })}>
          Mensagens
        </Botao>
        <span className="mg-salvo pn-texto-3" aria-live="polite">
          {salvo ? (
            <>
              <Save size={12} aria-hidden /> Rascunho salvo às {new Date(salvo * 1000).toLocaleTimeString('pt-BR', { hour: '2-digit', minute: '2-digit' })}
            </>
          ) : (
            'O rascunho salva sozinho'
          )}
        </span>
      </div>
      <div className="mg-editor-grade">
        <div className="mg-editor-form">
          <Segmento
            rotulo="Tipo"
            valor={r.tipo}
            aoMudar={(t) => mudar({ tipo: t, responder: t === 'mensagem' ? true : r.responder })}
            opcoes={[
              { valor: 'aviso', rotulo: 'Aviso' },
              { valor: 'mensagem', rotulo: 'Mensagem que aceita resposta' },
            ]}
          />
          <Destinatarios r={r} mudar={mudar} mesa={mesa} situacao={situacao} atividades={atividades} />
          <div className="mg-campo-assunto">
            <Campo
              rotulo="Assunto"
              value={r.assunto}
              maxLength={140}
              onChange={(e) => (mudar({ assunto: e.target.value }), setFalta((f) => ({ ...f, assunto: false })))}
              placeholder="A Lista 2 fecha sexta às 23h"
              aria-invalid={falta.assunto || undefined}
              ajuda={<span className={r.assunto.length > 60 ? 'mg-longo' : ''}>{r.assunto.length > 60 ? `${r.assunto.length} de 140. No celular, a caixa de entrada mostra uns 40.` : `${r.assunto.length} de 140. Campos entram entre chaves, como {atividade}.`}</span>}
            />
          </div>
          <Campo rotulo="Linha de apoio (opcional)" value={r.pre} maxLength={140} onChange={(e) => mudar({ pre: e.target.value })} ajuda="Aparece ao lado do assunto na caixa de entrada. Sem ela, vai o começo do texto." />
          <div className="mg-texto">
            <div className="mg-texto-topo">
              <span className="pc-rotulo">Texto</span>
              <div className="mg-modelos">
                <AnimatePresence>
                  {mudouDoOriginal && original && (
                    <motion.span initial={{ opacity: 0, x: 6 }} animate={{ opacity: 1, x: 0 }} exit={{ opacity: 0 }}>
                      <Botao
                        variante="fantasma"
                        tamanho="p"
                        icone={<RotateCcw size={13} />}
                        onClick={() => {
                          mudar({ assunto: original.assunto, corpo: original.corpo });
                          editor.current?.carregar(original.corpo);
                        }}
                      >
                        Voltar ao original
                      </Botao>
                    </motion.span>
                  )}
                </AnimatePresence>
                <MenuRaiz>
                  <MenuGatilho asChild>
                    <Botao variante="fantasma" tamanho="p">
                      Usar modelo
                    </Botao>
                  </MenuGatilho>
                  <MenuConteudo alinhar="end" largo>
                    {modelos.some((m) => !m.pronto) && <MenuRotulo>Seus</MenuRotulo>}
                    {modelos
                      .filter((m) => !m.pronto)
                      .map((m) => (
                        <MenuItem key={m.id} aoEscolher={() => usarModelo(m)}>
                          {m.nome}
                        </MenuItem>
                      ))}
                    <MenuRotulo>Prontos do Gandr</MenuRotulo>
                    {modelos
                      .filter((m) => m.pronto)
                      .map((m) => (
                        <MenuItem key={m.id} aoEscolher={() => usarModelo(m)}>
                          {m.nome}
                        </MenuItem>
                      ))}
                    <MenuSeparador />
                    <MenuItem aoEscolher={() => setSalvarModelo(true)} desligado={!textoDoCorpo(r.corpo)}>
                      Salvar este texto como modelo
                    </MenuItem>
                  </MenuConteudo>
                </MenuRaiz>
              </div>
            </div>
            <EditorDeTexto ref={editor} inicial={r.corpo} rotulo="Texto da mensagem" falta={falta.corpo} aoMudar={(c) => (mudar({ corpo: c }), setFalta((f) => ({ ...f, corpo: false })))} />
          </div>
          <div className="mg-opcoes">
            <Chave ligada={r.nota_no_email} aoMudar={(v) => mudar({ nota_no_email: v })} nota="Sem isso, o campo Nota fica de fora do e-mail e o aluno vê a nota só no Gandr.">
              Mostrar a nota no e-mail
            </Chave>
            {r.tipo === 'aviso' && (
              <Chave ligada={r.responder} aoMudar={(v) => mudar({ responder: v })} nota="A resposta chega só para você, aqui e no seu e-mail.">
                Alunos podem responder
              </Chave>
            )}
          </div>
        </div>
        <PreviaDaMensagem r={r} inicio={inicio} />
      </div>
      <BarraDeEnvio
        r={r}
        mesa={mesa}
        validar={validar}
        garantirSalvo={garantirSalvo}
        ir={ir}
        confirmar={confirmar}
        setConfirmar={setConfirmar}
        agendar={agendar}
        setAgendar={setAgendar}
        apagar={async () => {
          if (r.id) await acaoDaTurma(TURMA, 'mensagens/apagar', { id: r.id });
          ir({ parte: 'mensagens' });
          avisar({ texto: 'Rascunho apagado', tipo: 'certo' });
        }}
      />
      <SalvarModelo
        aberta={salvarModelo}
        fechar={() => setSalvarModelo(false)}
        r={r}
        salvou={() => conta<{ modelos: Modelo[] }>('GET', `turmas/${T}/modelos`).then((x) => setModelos(x.modelos), () => {})}
      />
    </div>
  );
}

function Destinatarios({ r, mudar, mesa, situacao, atividades }: { r: Rascunho; mudar: (m: Partial<Rascunho>) => void; mesa: Mesa; situacao: (typeof SITUACOES)[number]; atividades: Mesa['atividades'] }) {
  const [lista, setLista] = useState<Destinatario[] | null>(null);
  const [escolher, setEscolher] = useState(false);
  const fotos = mesa.fotos ?? {};
  const chave = JSON.stringify([r.destino, r.atividade]);
  useEffect(() => {
    const t = setTimeout(() => {
      acaoDaTurma<{ destinatarios: Destinatario[] }>(TURMA, 'mensagens/destinatarios', { destino: r.destino, atividade: r.atividade }).then((x) => setLista(x.destinatarios), () => {});
    }, 150);
    return () => clearTimeout(t);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [chave]);
  const tirar = (c: number) => {
    if (r.destino.tipo === 'escolhidos') mudar({ destino: { ...r.destino, contas: (r.destino.contas ?? []).filter((x) => x !== c) } });
    else mudar({ destino: { ...r.destino, tirados: [...(r.destino.tirados ?? []), c] } });
  };
  const semEmail = lista?.filter((d) => d.sem_email).length ?? 0;
  const tirados = r.destino.tirados ?? [];
  return (
    <div className="mg-para">
      <span className="pc-rotulo">Para</span>
      <div className="mg-para-linha">
        <Selecao
          rotulo="Quem recebe"
          valor={situacao.id}
          opcoes={SITUACOES.map((s) => ({ valor: s.id, rotulo: s.rotulo }))}
          aoMudar={(v) => {
            const s = SITUACOES.find((x) => x.id === v)!;
            mudar({
              destino: { tipo: v, valor: s.valor === 'nota' ? 6 : s.valor === 'dias' ? 7 : undefined, contas: v === 'escolhidos' ? r.destino.contas ?? [] : undefined },
              atividade: s.atividade ? r.atividade ?? atividades.find((a) => a.momento !== 'antes')?.id ?? atividades[0]?.id ?? null : r.atividade,
            });
            if (v === 'escolhidos' && !(r.destino.contas ?? []).length) setEscolher(true);
          }}
        />
        {(situacao.atividade || r.atividade) && atividades.length > 0 && (
          <Selecao
            rotulo="Atividade"
            valor={String(r.atividade ?? '')}
            opcoes={[...(situacao.atividade ? [] : [{ valor: '', rotulo: 'Nenhuma atividade' }]), ...atividades.map((a) => ({ valor: String(a.id), rotulo: a.titulo }))]}
            aoMudar={(v) => mudar({ atividade: v ? Number(v) : null })}
          />
        )}
        {situacao.valor && (
          <div className="mg-para-valor">
            <Campo
              rotulo={situacao.valor === 'nota' ? 'Nota' : 'Dias'}
              value={String(r.destino.valor ?? '').replace('.', ',')}
              inputMode="decimal"
              onChange={(e) => {
                const n = Number(e.target.value.replace(',', '.'));
                if (!Number.isNaN(n)) mudar({ destino: { ...r.destino, valor: n } });
              }}
            />
          </div>
        )}
        {situacao.id === 'escolhidos' && (
          <Botao tamanho="p" onClick={() => setEscolher(true)}>
            Escolher alunos
          </Botao>
        )}
      </div>
      <div className="mg-para-nomes" aria-live="polite">
        {!lista ? (
          <Esqueleto linhas={1} alto={28} />
        ) : lista.length === 0 ? (
          <span className="mg-para-ninguem">Ninguém está nessa situação agora{situacao.atividade && !r.atividade ? ': escolha a atividade' : ''}.</span>
        ) : (
          <>
            <span className="mg-para-conta">
              <strong>{lista.length}</strong> {lista.length === 1 ? 'recebe' : 'recebem'}
              {semEmail ? `, ${semEmail} só no Gandr (sem e-mail)` : ''}
            </span>
            <ul>
              <AnimatePresence initial={false}>
                {lista.map((d) => (
                  <motion.li key={d.conta} layout initial={{ opacity: 0, scale: 0.9 }} animate={{ opacity: 1, scale: 1 }} exit={{ opacity: 0, scale: 0.8, transition: { duration: 0.12 } }} className={d.sem_email ? 'sem-email' : ''}>
                    <Pessoa nome={d.nome} foto={fotos[String(d.conta)]} chave={d.conta} tamanho={22} />
                    <span>{d.nome}</span>
                    <button type="button" aria-label={`Tirar ${d.nome}`} onClick={() => tirar(d.conta)}>
                      <X size={12} />
                    </button>
                  </motion.li>
                ))}
              </AnimatePresence>
            </ul>
            {tirados.length > 0 && (
              <button type="button" className="mg-para-devolver" onClick={() => mudar({ destino: { ...r.destino, tirados: [] } })}>
                Devolver {tirados.length} {tirados.length === 1 ? 'tirado' : 'tirados'}
              </button>
            )}
          </>
        )}
      </div>
      <Janela aberta={escolher} aoFechar={() => setEscolher(false)} titulo="Escolher alunos" descricao="Cada um recebe a sua mensagem, sem ver quem mais recebeu." acoes={<Botao variante="primario" onClick={() => setEscolher(false)}>Pronto</Botao>}>
        <ul className="mg-escolher">
          {mesa.alunos.map((a) => {
            const marcado = (r.destino.contas ?? []).includes(a.conta);
            return (
              <li key={a.conta}>
                <Marcar
                  marcado={marcado}
                  aoMudar={(v) => mudar({ destino: { ...r.destino, tipo: 'escolhidos', contas: v ? [...(r.destino.contas ?? []), a.conta] : (r.destino.contas ?? []).filter((x) => x !== a.conta) } })}
                >
                  <span className="mg-escolher-nome">
                    <Pessoa nome={a.nome} foto={fotos[String(a.conta)]} chave={a.conta} tamanho={22} />
                    {a.nome}
                  </span>
                </Marcar>
              </li>
            );
          })}
        </ul>
      </Janela>
    </div>
  );
}

function PreviaDaMensagem({ r, inicio }: { r: Rascunho; inicio: Inicio }) {
  const [vista, setVista] = useState<Vista>('computador');
  const [escuro, setEscuro] = useState(false);
  const [aluno, setAluno] = useState<number | undefined>();
  const [p, setP] = useState<Previa | null>(null);
  const [erro, setErro] = useState('');
  const [lista, setLista] = useState<Destinatario[]>([]);
  const teste = useAcao();
  const avisar = useAvisos();
  const chave = JSON.stringify([r.tipo, r.assunto, r.pre, r.corpo, r.destino, r.atividade, r.nota_no_email, aluno, escuro]);
  useEffect(() => {
    const t = setTimeout(() => {
      acaoDaTurma<Previa>(TURMA, 'mensagens/previa', { ...r, conta: aluno, escuro }).then(
        (x) => {
          setP(x);
          setErro('');
        },
        (e: Error) => setErro(e.message),
      );
    }, 350);
    return () => clearTimeout(t);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [chave]);
  useEffect(() => {
    acaoDaTurma<{ destinatarios: Destinatario[] }>(TURMA, 'mensagens/destinatarios', { destino: r.destino, atividade: r.atividade }).then((x) => setLista(x.destinatarios), () => {});
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [JSON.stringify([r.destino, r.atividade])]);
  const i = lista.findIndex((d) => d.conta === (aluno ?? p?.aluno.conta));
  const andar = (d: number) => {
    if (!lista.length) return;
    const n = lista[(Math.max(0, i) + d + lista.length) % lista.length];
    setAluno(n.conta);
  };
  const remetente = p?.remetente ?? inicio.professor;
  return (
    <aside className="mg-previa">
      <div className="mg-previa-topo">
        <Segmento
          rotulo="Como ver"
          tamanho="p"
          valor={vista}
          aoMudar={setVista}
          opcoes={[
            { valor: 'computador', rotulo: <span className="mg-ico" title="Computador"><Monitor size={14} aria-label="Computador" /></span> },
            { valor: 'celular', rotulo: <span className="mg-ico" title="Celular"><Smartphone size={14} aria-label="Celular" /></span> },
            { valor: 'texto', rotulo: 'Texto' },
            { valor: 'caixa', rotulo: 'Caixa de entrada' },
          ]}
        />
        {(vista === 'computador' || vista === 'celular') && (
          <BotaoIcone rotulo={escuro ? 'Ver no tema claro' : 'Ver no tema escuro'} tamanho="p" onClick={() => setEscuro((e) => !e)} icone={escuro ? <Sun size={14} /> : <Moon size={14} />} />
        )}
      </div>
      <div className="mg-previa-aluno">
        <BotaoIcone rotulo="Aluno anterior" tamanho="p" disabled={lista.length < 2} onClick={() => andar(-1)} icone={<ChevronLeft size={14} />} />
        <span>
          Como chega para <strong>{p?.aluno.nome ?? 'o aluno'}</strong>
          {lista.length > 1 && i >= 0 && <span className="pn-texto-3"> ({i + 1} de {lista.length})</span>}
        </span>
        <BotaoIcone rotulo="Próximo aluno" tamanho="p" disabled={lista.length < 2} onClick={() => andar(1)} icone={<ChevronRight size={14} />} />
      </div>
      {p && p.faltam.length > 0 && (
        <p className="mg-previa-falta">
          {p.faltam.length === 1 ? `${p.faltam[0].nome} fica sem receber` : `${p.faltam.length} alunos ficam sem receber`}: falta {p.faltam.map((f) => f.campos).filter((v, k, a) => a.indexOf(v) === k).join(', ')}. Ponha um texto de reserva no campo ou tire o campo.
        </p>
      )}
      <div className={`mg-previa-palco vista-${vista} ${escuro ? 'escuro' : ''}`}>
        {erro ? (
          <p className="em-erro">{erro}</p>
        ) : !p ? (
          <Esqueleto linhas={6} alto={20} />
        ) : p.falta ? (
          <p className="mg-previa-falta">Para {p.aluno.nome}, falta: {p.falta}.</p>
        ) : vista === 'texto' ? (
          <pre className="mg-previa-texto">{p.texto}</pre>
        ) : vista === 'caixa' ? (
          <div className="mg-caixa" aria-label="Como aparece na caixa de entrada">
            {[0, 1, 2].map((k) =>
              k === 1 ? (
                <div key={k} className="mg-caixa-linha nova">
                  <span className="mg-caixa-de">{remetente}</span>
                  <span className="mg-caixa-assunto">
                    <strong>{p.assunto}</strong> <span>{p.pre}</span>
                  </span>
                  <span className="mg-caixa-hora">agora</span>
                </div>
              ) : (
                <div key={k} className="mg-caixa-linha fantasma" aria-hidden>
                  <span className="mg-caixa-de" />
                  <span className="mg-caixa-assunto" />
                  <span className="mg-caixa-hora" />
                </div>
              ),
            )}
            <p className="pn-texto-3">
              De: {remetente} {p.endereco_remetente ? `<${p.endereco_remetente}>` : ''}
            </p>
          </div>
        ) : (
          <div className="mg-moldura">
            <div className="mg-moldura-cabeca">
              <span>
                <strong>{remetente}</strong>
                {p.endereco_remetente && <span className="pn-texto-3"> &lt;{p.endereco_remetente}&gt;</span>}
              </span>
              <span className="mg-moldura-assunto">{p.assunto}</span>
            </div>
            <iframe title="Prévia do e-mail" className="mg-iframe" sandbox="" srcDoc={p.html} />
          </div>
        )}
      </div>
      <div className="mg-previa-pe">
        <Botao
          tamanho="p"
          variante="fantasma"
          icone={<FlaskConical size={14} />}
          carregando={teste.andando}
          onClick={() =>
            void teste.rodar(async () => {
              const x = await acaoDaTurma<{ para: string }>(TURMA, 'mensagens/teste', { ...r, conta: aluno });
              avisar({ texto: `Teste mandado para ${x.para}, como se fosse para ${p?.aluno.nome ?? 'o aluno'}`, tipo: 'certo' });
            })
          }
        >
          Mandar um teste para mim
        </Botao>
        {teste.erro && <span className="em-erro">{teste.erro}</span>}
      </div>
    </aside>
  );
}

function sugestoes() {
  const agora = new Date();
  const em = (dias: number, h: number) => {
    const d = new Date(agora);
    d.setDate(d.getDate() + dias);
    d.setHours(h, 0, 0, 0);
    return d;
  };
  const lista: { rotulo: string; quando: Date }[] = [];
  if (agora.getHours() < 18) lista.push({ rotulo: 'Hoje às 18h', quando: em(0, 18) });
  lista.push({ rotulo: 'Amanhã às 8h', quando: em(1, 8) });
  const segunda = (8 - agora.getDay()) % 7 || 7;
  lista.push({ rotulo: 'Segunda às 8h', quando: em(segunda, 8) });
  return lista;
}

function BarraDeEnvio({
  r,
  mesa,
  validar,
  garantirSalvo,
  ir,
  confirmar,
  setConfirmar,
  agendar,
  setAgendar,
  apagar,
}: {
  r: Rascunho;
  mesa: Mesa;
  validar: () => boolean;
  garantirSalvo: () => Promise<number>;
  ir: (d: Destino) => void;
  confirmar: boolean;
  setConfirmar: (v: boolean) => void;
  agendar: boolean;
  setAgendar: (v: boolean) => void;
  apagar: () => Promise<void>;
}) {
  const avisar = useAvisos();
  const enviar = useAcao();
  const [quando, setQuando] = useState<Date | null>(null);
  const [livre, setLivre] = useState('');
  const [quantos, setQuantos] = useState<{ total: number; semEmail: number } | null>(null);
  const [apagarAberto, setApagarAberto] = useState(false);
  const abrirConfirmacao = async (q: Date | null) => {
    if (!validar()) return;
    setQuando(q);
    const x = await acaoDaTurma<{ destinatarios: Destinatario[] }>(TURMA, 'mensagens/destinatarios', { destino: r.destino, atividade: r.atividade }).catch(() => null);
    setQuantos(x ? { total: x.destinatarios.length, semEmail: x.destinatarios.filter((d) => d.sem_email).length } : null);
    setAgendar(false);
    setConfirmar(true);
  };
  const mandar = () =>
    void enviar.rodar(async () => {
      const id = await garantirSalvo();
      const res = await acaoDaTurma<{ id: number; sai: number; para: number }>(TURMA, 'mensagens/enviar', quando ? { id, quando: Math.floor(quando.getTime() / 1000) } : { id, desfazer: 10 });
      setConfirmar(false);
      ir({ parte: 'mensagens', mensagem: quando ? id : undefined });
      if (quando) avisar({ texto: `Agendada para ${res.para} ${res.para === 1 ? 'aluno' : 'alunos'}, ${haQuantoFuturo(res.sai)}`, tipo: 'certo' });
      else
        avisar({
          texto: `Saindo para ${res.para} ${res.para === 1 ? 'aluno' : 'alunos'} em 10 segundos`,
          tipo: 'andamento',
          tempo: 10,
          desfazer: () => {
            acaoDaTurma(TURMA, 'mensagens/cancelar', { id }).then(
              () => {
                avisar({ texto: 'Não saiu. A mensagem voltou para os rascunhos.', tipo: 'certo' });
                ir({ parte: 'mensagens', mensagem: id });
              },
              (e: Error) => avisar({ texto: e.message, tipo: 'erro' }),
            );
          },
        });
    });
  return (
    <div className="mg-barra">
      <Botao variante="fantasma" tamanho="p" className="ap-tirar" icone={<Trash2 size={14} />} onClick={() => setApagarAberto(true)}>
        Descartar
      </Botao>
      <div className="mg-barra-dir">
        <Botao icone={<CalendarClock size={14} />} onClick={() => (validar() ? setAgendar(true) : undefined)}>
          Agendar
        </Botao>
        <Botao variante="primario" icone={<Send size={14} />} onClick={() => void abrirConfirmacao(null)}>
          Enviar
        </Botao>
      </div>
      <Janela
        aberta={agendar}
        aoFechar={() => setAgendar(false)}
        titulo="Quando mandar?"
        descricao="A mensagem fica em Agendadas e dá para cancelar até a hora."
        acoes={
          <>
            <Botao variante="fantasma" onClick={() => setAgendar(false)}>
              Cancelar
            </Botao>
            <Botao
              variante="primario"
              onClick={() => {
                const d = livre ? new Date(livre) : null;
                if (!d || Number.isNaN(d.getTime()) || d.getTime() < Date.now() + 60_000) {
                  avisar({ texto: 'Escolha uma data e hora no futuro.', tipo: 'erro' });
                  return;
                }
                void abrirConfirmacao(d);
              }}
            >
              Agendar nessa hora
            </Botao>
          </>
        }
      >
        <div className="mg-agendar">
          {sugestoes().map((s) => (
            <button key={s.rotulo} type="button" className="mg-sugestao" onClick={() => void abrirConfirmacao(s.quando)}>
              <strong>{s.rotulo}</strong>
              <span className="pn-texto-3">{s.quando.toLocaleDateString('pt-BR', { weekday: 'long', day: '2-digit', month: 'long' })}</span>
            </button>
          ))}
          <Campo rotulo="Outra data e hora" type="datetime-local" value={livre} onChange={(e) => setLivre(e.target.value)} />
        </div>
      </Janela>
      <Janela
        aberta={confirmar}
        aoFechar={() => setConfirmar(false)}
        titulo={quando ? 'Agendar a mensagem?' : 'Mandar agora?'}
        descricao={
          quantos
            ? `${quantos.total} ${quantos.total === 1 ? 'aluno recebe' : 'alunos recebem'}, cada um com o próprio nome e sem ver os outros${quantos.semEmail ? `. ${quantos.semEmail} sem e-mail cadastrado ${quantos.semEmail === 1 ? 'vê' : 'veem'} só no Gandr` : ''}.`
            : 'Cada aluno recebe a sua mensagem.'
        }
        acoes={
          <>
            <Botao variante="fantasma" onClick={() => setConfirmar(false)}>
              Voltar
            </Botao>
            <Botao variante="primario" icone={<Mail size={14} />} carregando={enviar.andando} disabled={enviar.andando} onClick={mandar}>
              {quando ? `Agendar para ${quantos?.total ?? ''}` : `Mandar para ${quantos?.total ?? ''}`}
            </Botao>
          </>
        }
      >
        <div className="mg-confirma">
          <p>
            <strong>{assuntoLegivel(r.assunto)}</strong>
          </p>
          <p className="pn-texto-2">Para: {paraQuem(r.destino, mesa, r.atividade)}{quando ? `, ${haQuantoFuturo(Math.floor(quando.getTime() / 1000))}` : ', com 10 segundos para desfazer'}</p>
          {enviar.erro && <p className="em-erro">{enviar.erro}</p>}
        </div>
      </Janela>
      <Janela
        aberta={apagarAberto}
        aoFechar={() => setApagarAberto(false)}
        titulo="Descartar o rascunho?"
        descricao="O texto some e não dá para recuperar."
        acoes={
          <>
            <Botao variante="fantasma" onClick={() => setApagarAberto(false)}>
              Manter
            </Botao>
            <Botao variante="perigo" onClick={() => void apagar()}>
              Descartar
            </Botao>
          </>
        }
      />
    </div>
  );
}

function SalvarModelo({ aberta, fechar, r, salvou }: { aberta: boolean; fechar: () => void; r: Rascunho; salvou: () => void }) {
  const [nome, setNome] = useState('');
  const [daTurma, setDaTurma] = useState(true);
  const acao = useAcao();
  const avisar = useAvisos();
  return (
    <Janela
      aberta={aberta}
      aoFechar={fechar}
      titulo="Salvar como modelo"
      descricao="O assunto e o texto, com os campos. Para usar de novo em Usar modelo."
      acoes={
        <>
          <Botao variante="fantasma" onClick={fechar}>
            Cancelar
          </Botao>
          <Botao
            variante="primario"
            carregando={acao.andando}
            onClick={() =>
              void acao.rodar(async () => {
                await acaoDaTurma(TURMA, 'modelos/salvar', { nome: nome.trim() || r.assunto, assunto: r.assunto, corpo: r.corpo, da_turma: daTurma });
                avisar({ texto: 'Modelo salvo', tipo: 'certo' });
                salvou();
                fechar();
              })
            }
          >
            Salvar
          </Botao>
        </>
      }
    >
      <div className="ma-nova">
        <Campo rotulo="Nome do modelo" value={nome} onChange={(e) => setNome(e.target.value)} placeholder={r.assunto || 'Lembrete da lista'} />
        <Chave ligada={!daTurma} aoMudar={(v) => setDaTurma(!v)} nota="Ligado, o modelo aparece em todas as suas turmas; desligado, só nesta.">
          Usar em todas as minhas turmas
        </Chave>
        {acao.erro && <span className="em-erro">{acao.erro}</span>}
      </div>
    </Janela>
  );
}

// ----- automáticas -----------------------------------------------------------------------

function Automaticas({ mesa }: { mesa: Mesa }) {
  const [d, setD] = useState<{ regras: Regra[]; teto: number } | null>(null);
  const [erro, setErro] = useState('');
  const [aberta, setAberta] = useState<string | null>(null);
  const [ensaio, setEnsaio] = useState<{ regra: string; lista: { conta: number; nome: string; atividade: string | null; teto: boolean }[] } | null>(null);
  const avisar = useAvisos();
  const carregar = useCallback(() => {
    setErro('');
    conta<{ regras: Regra[]; teto: number }>('GET', `turmas/${T}/regras`).then(setD, (e: Error) => setErro(e.message));
  }, []);
  useEffect(carregar, [carregar]);
  const salvar = (regra: Regra, m: Partial<Regra>) => {
    setD((x) => x && { ...x, regras: x.regras.map((y) => (y.id === regra.id ? { ...y, ...m } : y)) });
    acaoDaTurma<{ regras: Regra[]; teto: number }>(TURMA, 'regras/salvar', { tipo: regra.id, ligada: m.ligada ?? regra.ligada, assunto: m.assunto ?? regra.assunto, corpo: m.corpo ?? regra.corpo }).then(
      (x) => {
        setD(x);
        if (m.ligada !== undefined) avisar({ texto: m.ligada ? `${regra.nome}: ligada` : `${regra.nome}: desligada`, tipo: 'certo' });
      },
      (e: Error) => {
        avisar({ texto: e.message, tipo: 'erro' });
        carregar();
      },
    );
  };
  const ensaiar = (regra: Regra) =>
    acaoDaTurma<{ receberiam: { conta: number; nome: string; atividade: string | null; teto: boolean }[] }>(TURMA, 'regras/ensaiar', { tipo: regra.id }).then(
      (x) => setEnsaio({ regra: regra.nome, lista: x.receberiam }),
      (e: Error) => avisar({ texto: e.message, tipo: 'erro' }),
    );
  if (erro) return <ErroDeCarga mensagem={erro} tentar={carregar} />;
  if (!d) return <Esqueleto linhas={4} alto={56} />;
  return (
    <div className="mg-regras">
      <p className="pn-texto-2 mg-regras-nota">Começam desligadas. Cada aluno recebe no máximo {d.teto} automáticas por dia, e nenhuma sai no horário de descanso dele.</p>
      <ul>
        {d.regras.map((g) => (
          <li key={g.id} className={`mg-regra ${g.ligada ? 'ligada' : ''}`}>
            <div className="mg-regra-linha">
              <div className="mg-regra-texto">
                <strong>{g.nome}</strong>
                <span className="pn-texto-2">{g.quando}</span>
                <span className="pn-texto-3">{g.enviadas ? `${g.enviadas} ${g.enviadas === 1 ? 'enviada' : 'enviadas'}${g.ultima ? `, a última ${haQuanto(g.ultima)}` : ''}` : 'Nenhuma enviada ainda'}</span>
              </div>
              <div className="mg-regra-acoes">
                <Botao variante="fantasma" tamanho="p" onClick={() => void ensaiar(g)}>
                  Ensaiar
                </Botao>
                <Botao variante="fantasma" tamanho="p" icone={<PenLine size={13} />} aria-expanded={aberta === g.id} onClick={() => setAberta(aberta === g.id ? null : g.id)}>
                  Editar texto
                </Botao>
                <Chave ligada={g.ligada} aoMudar={(v) => salvar(g, { ligada: v })}>
                  <span className="sr">{g.nome}</span>
                </Chave>
              </div>
            </div>
            <AnimatePresence initial={false}>
              {aberta === g.id && (
                <motion.div className="mg-regra-editar" initial={{ height: 0, opacity: 0 }} animate={{ height: 'auto', opacity: 1 }} exit={{ height: 0, opacity: 0 }} transition={{ duration: 0.22, ease: MOLA }}>
                  <TextoDaRegra regra={g} salvar={(a, c) => salvar(g, { assunto: a, corpo: c })} />
                </motion.div>
              )}
            </AnimatePresence>
          </li>
        ))}
      </ul>
      <Janela
        aberta={!!ensaio}
        aoFechar={() => setEnsaio(null)}
        titulo={ensaio ? `${ensaio.regra}: quem receberia agora` : ''}
        descricao="Ensaio: nada é mandado."
        acoes={<Botao onClick={() => setEnsaio(null)}>Fechar</Botao>}
      >
        {ensaio && (
          <ul className="mg-ensaio">
            {ensaio.lista.length === 0 && <li className="pn-texto-2">Ninguém, agora.</li>}
            {ensaio.lista.map((x) => (
              <li key={`${x.conta}-${x.atividade}`}>
                <Pessoa nome={x.nome} foto={(mesa.fotos ?? {})[String(x.conta)]} chave={x.conta} tamanho={22} />
                <span>{x.nome}</span>
                <span className="pn-texto-3">{x.atividade ?? ''}{x.teto ? ', já recebeu o máximo do dia' : ''}</span>
              </li>
            ))}
          </ul>
        )}
      </Janela>
    </div>
  );
}

function TextoDaRegra({ regra, salvar }: { regra: Regra; salvar: (assunto: string, corpo: Bloco[]) => void }) {
  const [assunto, setAssunto] = useState(regra.assunto);
  const [corpo, setCorpo] = useState(regra.corpo);
  const acao = useAcao();
  return (
    <div className="mg-regra-form">
      <Campo rotulo="Assunto" value={assunto} onChange={(e) => setAssunto(e.target.value)} maxLength={140} />
      <EditorDeTexto inicial={regra.corpo} aoMudar={setCorpo} rotulo={`Texto de ${regra.nome}`} />
      <div className="mg-regra-salvar">
        <Botao tamanho="p" variante="primario" carregando={acao.andando} onClick={() => void acao.rodar(async () => salvar(assunto, corpo))}>
          {acao.estado === 'certo' ? 'Salvo' : 'Salvar texto'}
        </Botao>
      </div>
    </div>
  );
}
