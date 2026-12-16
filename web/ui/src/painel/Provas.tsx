// Provas: janela de início e fim, IA e Aprender desligados, colagem de fora
// recusada, ordem aleatória e entrega automática no fim (o editor cuida disso
// no aluno). Aqui o professor cria a prova, acompanha os alunos, vê as
// respostas parecidas lado a lado e baixa o relatório em CSV ou PDF.
import { useEffect, useMemo, useState } from 'react';
import { AnimatePresence, motion } from 'motion/react';
import { api, baixar, type DetalheDaProva, type Inicio, type Par, type Prova } from './api';
import { Barra, Codigo, duracao, Interruptor, num, Segmentos, Situacao, useDados } from './comum';

function situacao(p: Prova, agora: number) {
  if (agora < p.inicio) return { rotulo: 'agendada', tom: 'agendada' };
  if (agora < p.fim) return { rotulo: 'em andamento', tom: 'andamento' };
  return { rotulo: 'encerrada', tom: 'encerrada' };
}

const dataHora = (s: number) =>
  new Date(s * 1000).toLocaleString('pt-BR', {
    day: '2-digit',
    month: '2-digit',
    hour: '2-digit',
    minute: '2-digit',
  });

/** segundos -> valor de <input type="datetime-local"> no fuso do computador */
function paraCampo(s: number) {
  const d = new Date(s * 1000);
  const z = (n: number) => String(n).padStart(2, '0');
  return `${d.getFullYear()}-${z(d.getMonth() + 1)}-${z(d.getDate())}T${z(d.getHours())}:${z(d.getMinutes())}`;
}
const doCampo = (v: string) => Math.floor(new Date(v).getTime() / 1000);

export function AbaProvas({ inicio, recarregar }: { inicio: Inicio; recarregar: () => void }) {
  const [provas, setProvas] = useState(inicio.provas);
  const [sel, setSel] = useState<number | 'nova' | null>(() => {
    const m = /^prova:(\d+)$/.exec(new URLSearchParams(location.search).get('abrir') || '');
    return m ? Number(m[1]) : (inicio.provas[0]?.id ?? 'nova');
  });
  const [editando, setEditando] = useState(false);
  useEffect(() => setProvas(inicio.provas), [inicio.provas]);
  const atual = typeof sel === 'number' ? provas.find((p) => p.id === sel) : undefined;
  return (
    <div className="pn-provas">
      <aside className="pn-banco" aria-label="Provas da turma">
        <button type="button" className={`bt bt-primario pn-novo ${sel === 'nova' ? 'ativo' : ''}`} onClick={() => (setSel('nova'), setEditando(false))}>
          Nova prova
        </button>
        <ul>
          {[...provas]
            .sort((a, b) => b.inicio - a.inicio)
            .map((p) => {
              const s = situacao(p, inicio.agora);
              return (
                <li key={p.id}>
                  <button type="button" className={sel === p.id ? 'ativo' : ''} onClick={() => (setSel(p.id), setEditando(false))}>
                    <span>{p.titulo}</span>
                    <span className={`pn-situacao-prova pn-${s.tom}`}>
                      {s.rotulo}, {dataHora(p.inicio)}
                    </span>
                  </button>
                </li>
              );
            })}
        </ul>
      </aside>
      <div>
        {sel === 'nova' || (atual && editando) ? (
          <FormDaProva
            key={atual?.id ?? 'nova'}
            inicio={inicio}
            prova={editando ? atual : undefined}
            gravou={(p) => {
              setProvas((v) => [...v.filter((x) => x.id !== p.id), p]);
              setSel(p.id);
              setEditando(false);
              recarregar();
            }}
          />
        ) : atual ? (
          <DetalheDaProvaVista key={atual.id} prova={atual} agora={inicio.agora} editar={() => setEditando(true)} />
        ) : (
          <p className="pn-situacao">Nenhuma prova ainda.</p>
        )}
      </div>
    </div>
  );
}

function FormDaProva({ inicio, prova, gravou }: { inicio: Inicio; prova?: Prova; gravou: (p: Prova) => void }) {
  const amanha = Math.ceil((inicio.agora + 86400) / 3600) * 3600;
  const [titulo, setTitulo] = useState(prova?.titulo || '');
  const [comeco, setComeco] = useState(paraCampo(prova?.inicio ?? amanha));
  const [fim, setFim] = useState(paraCampo(prova?.fim ?? amanha + 2 * 3600));
  const [questoes, setQuestoes] = useState<string[]>(prova?.exercicios || []);
  const [aleatoria, setAleatoria] = useState(prova?.aleatoria ?? true);
  const [bloquear, setBloquear] = useState(prova?.bloquear_colar ?? true);
  const [estado, setEstado] = useState('');
  const [indo, setIndo] = useState(false);
  const gravar = async () => {
    setIndo(true);
    setEstado('');
    try {
      const p = await api<Prova>('POST', 'prova', {
        id: prova?.id,
        titulo,
        inicio: doCampo(comeco),
        fim: doCampo(fim),
        exercicios: questoes,
        aleatoria,
        bloquear_colar: bloquear,
      });
      gravou(p);
    } catch (e) {
      setEstado((e as Error).message);
    } finally {
      setIndo(false);
    }
  };
  const minutos = Math.max(0, Math.round((doCampo(fim) - doCampo(comeco)) / 60));
  return (
    <form className="pn-form" onSubmit={(e) => (e.preventDefault(), gravar())}>
      <h2 className="pn-h2">{prova ? 'Editar a prova' : 'Nova prova'}</h2>
      <label className="pn-campo">
        <span>Título</span>
        <input value={titulo} onChange={(e) => setTitulo(e.target.value)} />
      </label>
      <div className="pn-limites">
        <label className="pn-campo">
          <span>Abre em</span>
          <input type="datetime-local" value={comeco} onChange={(e) => setComeco(e.target.value)} />
        </label>
        <label className="pn-campo">
          <span>Fecha em</span>
          <input type="datetime-local" value={fim} onChange={(e) => setFim(e.target.value)} />
        </label>
        <p className="pn-texto-2 pn-duracao">{minutos > 0 ? `${duracao(minutos * 60)} de prova` : 'o fim vem antes do começo'}</p>
      </div>
      <fieldset className="pn-questoes">
        <legend>Questões, na ordem da prova</legend>
        {inicio.exercicios.map((e) => (
          <label key={e.id} className="pn-marca-aluno">
            <input
              type="checkbox"
              checked={questoes.includes(e.id)}
              onChange={(x) => setQuestoes(x.target.checked ? [...questoes, e.id] : questoes.filter((q) => q !== e.id))}
            />
            <span>{e.titulo}</span>
            {questoes.includes(e.id) && <span className="pn-texto-3">questão {questoes.indexOf(e.id) + 1}</span>}
          </label>
        ))}
      </fieldset>
      <div className="pn-opcoes-prova">
        <Interruptor ligado={aleatoria} mudar={setAleatoria}>
          Ordem das questões diferente para cada aluno
        </Interruptor>
        <Interruptor ligado={bloquear} mudar={setBloquear}>
          Recusar colagem de texto de fora do editor
        </Interruptor>
      </div>
      <p className="pn-texto-3 pn-nota">
        Durante a prova a ajuda da IA e o Aprender ficam desligados, e a resposta de cada questão é entregue sozinha quando o tempo acaba. Sair da janela e colar de fora
        ficam registrados no relatório.
      </p>
      <div className="pn-linha-acoes">
        <button type="submit" className="bt bt-primario" disabled={indo || !titulo.trim() || !questoes.length || minutos <= 0}>
          {indo ? 'Gravando...' : prova ? 'Gravar as mudanças' : 'Criar a prova'}
        </button>
        {estado && <span className="pn-erro">{estado}</span>}
      </div>
    </form>
  );
}

function DetalheDaProvaVista({ prova, agora, editar }: { prova: Prova; agora: number; editar: () => void }) {
  const r = useDados(() => api<DetalheDaProva>('GET', `prova?id=${prova.id}`), [prova.id]);
  const [erroBaixar, setErroBaixar] = useState('');
  const d = r.dados;
  const s = situacao(prova, agora);
  const rel = async (tipo: 'csv' | 'pdf') => {
    setErroBaixar('');
    try {
      await baixar(`prova/relatorio.${tipo}?id=${prova.id}`, `${prova.titulo.replace(/[^\p{L}\p{N} -]/gu, '').trim() || 'prova'}.${tipo}`);
    } catch (e) {
      setErroBaixar(String((e as Error).message || e));
    }
  };
  const media = d && d.alunos.length ? d.alunos.reduce((x, a) => x + a.total, 0) / d.alunos.length : 0;
  const suspeitos = d ? d.alunos.filter((a) => a.suspeitas.length).length : 0;
  return (
    <Situacao carregando={r.carregando && !d} erro={r.erro}>
      {d && (
        <div className="pn-prova">
          <header className="pn-prova-topo">
            <div>
              <h2>{prova.titulo}</h2>
              <p className="pn-texto-2">
                <span className={`pn-situacao-prova pn-${s.tom}`}>{s.rotulo}</span>, de {dataHora(prova.inicio)} a {dataHora(prova.fim)}.{' '}
                {d.questoes.length === 1 ? '1 questão' : `${d.questoes.length} questões`}
                {prova.aleatoria ? ' em ordem aleatória' : ''}.
              </p>
              <p className="pn-texto-3">
                No Moodle, adicione uma atividade do Gandr e escolha esta prova na lista, ou ponha o parâmetro <code>exercicio=prova:{prova.id}</code>.
              </p>
            </div>
            <div className="pn-linha-acoes">
              <button type="button" className="bt bt-secundario bt-p" onClick={editar}>
                Editar
              </button>
              <button type="button" className="bt bt-secundario bt-p" onClick={() => rel('csv')}>
                Relatório CSV
              </button>
              <button type="button" className="bt bt-secundario bt-p" onClick={() => rel('pdf')}>
                Relatório PDF
              </button>
            </div>
          </header>
          {erroBaixar && <p className="pn-erro">{erroBaixar}</p>}
          <section className="pn-numeros pn-numeros-p">
            <div>
              <strong>{d.alunos.length}</strong>
              <span>alunos começaram</span>
            </div>
            <div>
              <strong>{d.alunos.filter((a) => a.terminou).length}</strong>
              <span>entregaram tudo</span>
            </div>
            <div>
              <strong>{d.alunos.length ? num(media) : 'sem nota'}</strong>
              <span>média, de 0 a 10</span>
            </div>
            <div>
              <strong className={suspeitos ? 'pn-ruim' : ''}>{suspeitos}</strong>
              <span>{suspeitos === 1 ? 'caso para olhar' : 'casos para olhar'}</span>
            </div>
          </section>
          {d.alunos.length === 0 ? (
            <p className="pn-situacao">Ninguém começou a prova ainda.</p>
          ) : (
            <div className="pn-tabela-rolagem">
              <table className="pn-tabela">
                <thead>
                  <tr>
                    <th scope="col">Aluno</th>
                    {d.questoes.map((q, i) => (
                      <th key={q.id} scope="col" title={q.titulo}>
                        Q{i + 1}
                      </th>
                    ))}
                    <th scope="col">Nota</th>
                    <th scope="col">Tempo</th>
                    <th scope="col">Para olhar</th>
                  </tr>
                </thead>
                <tbody>
                  {d.alunos.map((a) => (
                    <tr key={a.usuario}>
                      <th scope="row">{a.nome}</th>
                      {a.notas.map((n, i) => (
                        <td key={i} className="pn-num-celula">
                          {n ? `${num(n.nota)} de ${num(n.maximo)}` : <span className="pn-texto-3">sem entrega</span>}
                        </td>
                      ))}
                      <td className="pn-num-celula">
                        <strong>{num(a.total)}</strong>
                      </td>
                      <td>{a.comecou && a.terminou ? duracao(a.terminou - a.comecou) : a.comecou ? 'não terminou' : ''}</td>
                      <td>{a.suspeitas.length ? <span className="pn-ruim">{a.suspeitas.join('; ')}</span> : <span className="pn-texto-3">nada</span>}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
          <Similaridade prova={prova.id} questoes={d.questoes} />
        </div>
      )}
    </Situacao>
  );
}

export function Similaridade({ prova, questoes }: { prova?: number; questoes: { id: string; titulo: string }[] }) {
  const [q, setQ] = useState(questoes[0]?.id || '');
  const r = useDados(
    () => api<{ pares: Par[]; respostas: number }>('GET', `similaridade?exercicio=${encodeURIComponent(q)}${prova ? `&prova=${prova}` : ''}`),
    [q, prova],
  );
  const [par, setPar] = useState(0);
  useEffect(() => setPar(0), [q]);
  const d = r.dados;
  const atual = d?.pares[par];
  const marcasA = useMemo(() => atual?.trechos.map((t) => [t.inicio_a, t.fim_a] as [number, number]), [atual]);
  const marcasB = useMemo(() => atual?.trechos.map((t) => [t.inicio_b, t.fim_b] as [number, number]), [atual]);
  if (!questoes.length) return null;
  return (
    <section className="pn-similaridade">
      <h2 className="pn-h2">Respostas parecidas</h2>
      {questoes.length > 1 && (
        <Segmentos
          rotulo="Questão"
          valor={q}
          opcoes={questoes.map((x, i) => ({
            valor: x.id,
            rotulo: `Q${i + 1} ${x.titulo}`,
          }))}
          mudar={setQ}
        />
      )}
      <Situacao carregando={r.carregando && !d} erro={r.erro}>
        {d &&
          (d.pares.length === 0 ? (
            <p className="pn-texto-2">
              {d.respostas < 2 ? 'Menos de duas respostas entregues nesta questão.' : `Nenhum par passa de 50% de semelhança entre as ${d.respostas} respostas.`} O código
              inicial da questão não conta.
            </p>
          ) : (
            <div className="pn-pares">
              <ol className="pn-lista-pares">
                {d.pares.map((p, i) => (
                  <li key={i}>
                    <button type="button" className={i === par ? 'ativo' : ''} onClick={() => setPar(i)}>
                      <span>
                        {p.a.nome} e {p.b.nome}
                      </span>
                      <Barra fracao={p.semelhanca} ordem={i} tom={p.como_gabarito ? 'neutro' : p.semelhanca >= 0.8 ? 'erro' : 'aviso'} />
                      <span className="pn-texto-2">
                        {Math.round(p.semelhanca * 100)}% parecidas{p.como_gabarito ? ', as duas iguais à solução de referência' : ''}
                      </span>
                    </button>
                  </li>
                ))}
              </ol>
              <AnimatePresence mode="wait">
                {atual && (
                  <motion.div key={par} className="pn-lado-a-lado" initial={{ opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0 }}>
                    <div>
                      <h3>{atual.a.nome}</h3>
                      <Codigo texto={atual.a.codigo} marcas={marcasA} />
                    </div>
                    <div>
                      <h3>{atual.b.nome}</h3>
                      <Codigo texto={atual.b.codigo} marcas={marcasB} />
                    </div>
                    <p className="pn-texto-3 pn-nota">
                      {atual.como_gabarito &&
                        'As duas respostas se parecem com a solução de referência tanto quanto uma com a outra, então este par não entra nos casos para olhar. '}
                      Os trechos marcados têm a mesma sequência de símbolos, mesmo com nomes de variáveis trocados. Semelhança alta é um motivo para conversar com os
                      alunos, não uma prova de cópia.
                    </p>
                  </motion.div>
                )}
              </AnimatePresence>
            </div>
          ))}
      </Situacao>
    </section>
  );
}
