// A turma: um aluno por linha e um exercício por coluna, com a nota, as
// tentativas, o tempo até a primeira entrega e a última atividade. Um clique
// no aluno abre as entregas dele, com o código, a saída e os testes.
import { useMemo, useState } from 'react';
import { AnimatePresence, motion } from 'motion/react';
import { api, type Celula, type DoAluno, type Entrega, type Inicio, type Turma } from './api';
import { Barra, Codigo, Contador, duracao, linkDoTesteDeMesa, num, quando, Situacao, useDados } from './comum';

function tomDaNota(c?: Celula) {
  if (!c || c.nota === null || c.maximo === null) return 'vazia';
  if (c.nota >= c.maximo) return 'cheia';
  if (c.nota <= 0) return 'zero';
  return 'parcial';
}

export function AbaTurma({ inicio }: { inicio: Inicio }) {
  const t = useDados(() => api<Turma>('GET', 'turma'), []);
  const [busca, setBusca] = useState('');
  const [aberto, setAberto] = useState<string | null>(null);
  const d = t.dados;
  const mapa = useMemo(() => {
    const m = new Map<string, Celula>();
    for (const c of d?.celulas || []) m.set(`${c.usuario}\n${c.exercicio}`, c);
    return m;
  }, [d]);
  const colunas = useMemo(() => (d?.exercicios || []).filter((e) => !e.so_prova), [d]);
  const resumo = useMemo(() => {
    if (!d) return null;
    const comNota = d.celulas.filter((c) => c.nota !== null && c.maximo);
    const media = comNota.length ? comNota.reduce((s, c) => s + (c.nota! / c.maximo!) * 10, 0) / comNota.length : 0;
    const entregas = d.celulas.reduce((s, c) => s + c.tentativas, 0);
    const porExercicio = colunas.map((e) => {
      const cs = d.celulas.filter((c) => c.exercicio === e.id);
      const completos = cs.filter((c) => c.nota !== null && c.maximo !== null && c.nota >= c.maximo).length;
      return { id: e.id, completos };
    });
    return { media, entregas, porExercicio, temNota: comNota.length > 0 };
  }, [d, colunas]);
  const alunos = (d?.alunos || [])
    .filter((a) => !busca.trim() || a.nome.toLowerCase().includes(busca.trim().toLowerCase()))
    .sort((a, b) => a.nome.localeCompare(b.nome, 'pt-BR'));
  return (
    <Situacao carregando={t.carregando && !d} erro={t.erro}>
      {d && resumo && (
        <>
          <section className="pn-numeros" aria-label="Resumo da turma">
            <div>
              <strong>
                <Contador valor={d.alunos.length} />
              </strong>
              <span>alunos abriram alguma atividade</span>
            </div>
            <div>
              <strong>
                <Contador valor={colunas.length} />
              </strong>
              <span>exercícios com atividade</span>
            </div>
            <div>
              <strong>
                <Contador valor={resumo.entregas} />
              </strong>
              <span>entregas corrigidas</span>
            </div>
            <div>
              <strong>{resumo.temNota ? <Contador valor={resumo.media} casas={1} /> : 'sem nota'}</strong>
              <span>média da turma, de 0 a 10</span>
            </div>
          </section>
          {d.alunos.length === 0 ? (
            <p className="pn-situacao">Ninguém abriu uma atividade desta turma ainda. Os alunos aparecem aqui quando abrem um exercício do Gandr pela plataforma.</p>
          ) : (
            <>
              <div className="pn-barra-de-busca">
                <input className="pn-busca" value={busca} onChange={(e) => setBusca(e.target.value)} placeholder="Procurar aluno" aria-label="Procurar aluno" />
                <span className="pn-texto-3">Clique no nome para ver as entregas.</span>
              </div>
              <div className="pn-tabela-rolagem">
                <table className="pn-tabela pn-matriz">
                  <thead>
                    <tr>
                      <th scope="col">Aluno</th>
                      {colunas.map((e, i) => {
                        const p = resumo.porExercicio[i];
                        return (
                          <th key={e.id} scope="col" title={e.id}>
                            <span className="pn-th-titulo">{e.titulo}</span>
                            <span className="pn-th-barra">
                              <Barra fracao={d.alunos.length ? p.completos / d.alunos.length : 0} ordem={i} />
                              <span>
                                {p.completos} de {d.alunos.length} com nota máxima
                              </span>
                            </span>
                          </th>
                        );
                      })}
                    </tr>
                  </thead>
                  <tbody>
                    {alunos.map((a) => (
                      <tr key={a.usuario} className={aberto === a.usuario ? 'aberta' : ''}>
                        <th scope="row">
                          <button
                            type="button"
                            className="pn-nome"
                            onClick={() => setAberto(aberto === a.usuario ? null : a.usuario)}
                            aria-expanded={aberto === a.usuario}
                          >
                            {a.nome || a.usuario}
                          </button>
                          <span className="pn-texto-3">visto {quando(a.visto, inicio.agora)}</span>
                        </th>
                        {colunas.map((e) => {
                          const c = mapa.get(`${a.usuario}\n${e.id}`);
                          const tom = tomDaNota(c);
                          return (
                            <td key={e.id} className={`pn-celula pn-${tom}`}>
                              {!c ? (
                                <span className="pn-texto-3">não abriu</span>
                              ) : (
                                <>
                                  <strong>{c.nota === null ? 'sem entrega' : `${num(c.nota)} de ${num(c.maximo || 0)}`}</strong>
                                  <span>
                                    {c.tentativas === 1 ? '1 tentativa' : `${c.tentativas} tentativas`}
                                    {c.ate_entregar !== null && c.tentativas > 0 ? `, 1ª entrega em ${duracao(c.ate_entregar)}` : ''}
                                  </span>
                                  <span className="pn-texto-3">{quando(c.ultima, inicio.agora)}</span>
                                </>
                              )}
                            </td>
                          );
                        })}
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
              <AnimatePresence>
                {aberto && (
                  <motion.div key={aberto} initial={{ opacity: 0, y: 8 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0 }}>
                    <DetalheDoAluno usuario={aberto} titulos={new Map(d.exercicios.map((e) => [e.id, e.titulo]))} agora={inicio.agora} fechar={() => setAberto(null)} />
                  </motion.div>
                )}
              </AnimatePresence>
            </>
          )}
        </>
      )}
    </Situacao>
  );
}

function DetalheDoAluno({ usuario, titulos, agora, fechar }: { usuario: string; titulos: Map<string, string>; agora: number; fechar: () => void }) {
  const r = useDados(() => api<DoAluno>('GET', `aluno?usuario=${encodeURIComponent(usuario)}`), [usuario]);
  const [sel, setSel] = useState<number | null>(null);
  const d = r.dados;
  const entregas = d ? [...d.entregas].sort((a, b) => b.quando - a.quando) : [];
  const atual = entregas.find((e) => e.id === sel) || entregas[0];
  const erros = d ? d.eventos.filter((e) => e.erro) : [];
  return (
    <section className="pn-aluno" aria-label="Entregas do aluno">
      <Situacao carregando={r.carregando && !d} erro={r.erro}>
        {d && (
          <>
            <header className="pn-aluno-topo">
              <div>
                <h2>{d.aluno.nome}</h2>
                <p className="pn-texto-2">
                  {entregas.length === 1 ? '1 entrega' : `${entregas.length} entregas`}, {erros.length === 1 ? '1 erro ao rodar' : `${erros.length} erros ao rodar`}
                  {erros.length > 0 && `, o mais comum ${maisComum(erros.map((e) => e.erro!))}`}
                </p>
              </div>
              <button type="button" className="bt bt-fantasma bt-p" onClick={fechar}>
                Fechar
              </button>
            </header>
            {entregas.length === 0 ? (
              <p className="pn-situacao">Nenhuma entrega ainda.</p>
            ) : (
              <div className="pn-aluno-corpo">
                <ol className="pn-entregas">
                  {entregas.map((e) => (
                    <li key={e.id}>
                      <button type="button" className={e.id === atual?.id ? 'ativa' : ''} onClick={() => setSel(e.id)}>
                        <span>{titulos.get(e.exercicio) || e.exercicio}</span>
                        <strong className={e.nota >= e.maximo ? 'pn-ok' : e.nota <= 0 ? 'pn-ruim' : ''}>
                          {num(e.nota)} de {num(e.maximo)}
                        </strong>
                        <span className="pn-texto-3">
                          {quando(e.quando, agora)}
                          {e.prova ? ', na prova' : ''}
                        </span>
                      </button>
                    </li>
                  ))}
                </ol>
                {atual && <UmaEntrega e={atual} nome={d.aluno.nome} />}
              </div>
            )}
          </>
        )}
      </Situacao>
    </section>
  );
}

function maisComum(v: string[]) {
  const c = new Map<string, number>();
  for (const x of v) c.set(x, (c.get(x) || 0) + 1);
  return [...c.entries()].sort((a, b) => b[1] - a[1])[0][0];
}

function UmaEntrega({ e, nome }: { e: Entrega; nome: string }) {
  const casos = e.detalhes?.casos || [];
  const falhou = casos.find((c) => !c.passou);
  const linhaComErro = e.detalhes?.erros?.[0]?.linha;
  const abrir = async (entrada: string) => {
    const link = await linkDoTesteDeMesa(e.codigo, entrada, `Entrega de ${nome}`);
    if (link) window.open(link, '_blank', 'noopener');
  };
  return (
    <div className="pn-entrega">
      <div className="pn-entrega-topo">
        <p>{e.resumo}</p>
        <button type="button" className="bt bt-secundario bt-p" onClick={() => abrir(falhou?.entrada || casos[0]?.entrada || '')}>
          Abrir no teste de mesa
        </button>
      </div>
      <Codigo texto={e.codigo} destaque={linhaComErro} />
      {(e.detalhes?.diagnosticos || []).length > 0 && <pre className="pn-diagnosticos">{e.detalhes!.diagnosticos!.join('\n\n')}</pre>}
      {casos.length > 0 && (
        <table className="pn-tabela pn-casos">
          <thead>
            <tr>
              <th scope="col">Teste</th>
              <th scope="col">Entrada</th>
              <th scope="col">Esperado</th>
              <th scope="col">Saiu</th>
            </tr>
          </thead>
          <tbody>
            {casos.map((c, i) => (
              <tr key={i} className={c.passou ? 'passou' : 'falhou'}>
                <th scope="row">
                  <span className={c.passou ? 'pn-ok' : 'pn-ruim'}>{c.passou ? 'passou' : 'falhou'}</span> {c.nome}
                  {c.oculto && <span className="pn-texto-3"> (oculto)</span>}
                  {c.motivo && <span className="pn-motivo">{c.motivo}</span>}
                </th>
                <td>
                  <pre>{c.entrada || ' '}</pre>
                </td>
                <td>
                  <pre>{c.esperado}</pre>
                </td>
                <td>
                  <pre>{c.obtido}</pre>
                  {!c.passou && (
                    <button type="button" className="bt bt-fantasma bt-p" onClick={() => abrir(c.entrada)}>
                      Repetir este no teste de mesa
                    </button>
                  )}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </div>
  );
}
