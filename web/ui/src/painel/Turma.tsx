// A turma: um aluno por linha e um exercício por coluna, com a nota, as
// tentativas, o tempo até a primeira entrega e a última atividade. Um clique
// no aluno abre as entregas dele, com o código, a saída e os testes.
import { useMemo, useState } from 'react';
import { motion } from 'motion/react';
import { ExternalLink, Search, X } from 'lucide-react';
import { Botao, BotaoIcone, Campo, Pessoa, Progresso, useAcao, Vazio } from '../componentes/ui';
import { api, type Celula, type DoAluno, type Entrega, type Inicio, type Turma } from './api';
import { Abre, CelulaClicavel, Codigo, duracao, EsqueletoDeTabela, Link, linkDoTesteDeMesa, ListaDeEscolha, num, quando, Resumo, Situacao, useBusca, useDados } from './comum';

function tomDaNota(c?: Celula) {
  if (!c || c.nota === null || c.maximo === null) return 'vazia';
  if (c.nota >= c.maximo) return 'cheia';
  if (c.nota <= 0) return 'zero';
  return 'parcial';
}

export function AbaTurma({ inicio }: { inicio: Inicio }) {
  const t = useDados(() => api<Turma>('GET', 'turma'), []);
  const busca = useBusca();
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
    const media = comNota.length ? comNota.reduce((s, c) => s + (c.nota! / c.maximo!) * 10, 0) / comNota.length : null;
    const entregas = d.celulas.reduce((s, c) => s + c.tentativas, 0);
    const porExercicio = colunas.map((e) => {
      const cs = d.celulas.filter((c) => c.exercicio === e.id);
      const completos = cs.filter((c) => c.nota !== null && c.maximo !== null && c.nota >= c.maximo).length;
      return { id: e.id, completos };
    });
    return { media, entregas, porExercicio };
  }, [d, colunas]);
  const alunos = (d?.alunos || []).filter((a) => busca.bate(a.nome, a.usuario)).sort((a, b) => a.nome.localeCompare(b.nome, 'pt-BR'));
  return (
    <div className="pt">
      <Situacao carregando={t.carregando && !d} erro={t.erro} tentar={t.recarregar} esqueleto={<EsqueletoDeTabela resumo colunas={5} />}>
        {d && resumo && (
          <>
            <Resumo
              rotulo="Resumo da turma"
              itens={[
                { valor: d.alunos.length, rotulo: 'alunos abriram alguma atividade' },
                { valor: colunas.length, rotulo: 'exercícios com atividade' },
                { valor: resumo.entregas, rotulo: 'entregas corrigidas' },
                { valor: resumo.media, casas: 1, rotulo: 'média da turma, de 0 a 10' },
              ]}
            />
            {d.alunos.length === 0 ? (
              <Vazio titulo="Ninguém abriu uma atividade ainda">Os alunos aparecem aqui quando abrem um exercício do Gandr pela plataforma.</Vazio>
            ) : (
              <>
                <div className="pt-ferramentas">
                  <Campo antes={<Search size={14} />} value={busca.termo} onChange={(e) => busca.setTermo(e.target.value)} placeholder="Procurar aluno" aria-label="Procurar aluno" />
                  <span className="pt-mudo">Clique no nome para ver as entregas.</span>
                </div>
                <div className="pt-grade-rolagem">
                  <table className="pt-grade">
                    <thead>
                      <tr>
                        <th scope="col" className="pt-col-aluno">
                          Aluno
                        </th>
                        {colunas.map((e, i) => {
                          const p = resumo.porExercicio[i];
                          return (
                            <th key={e.id} scope="col" title={e.id}>
                              <span className="pt-th-titulo">{e.titulo}</span>
                              <Progresso rotulo={`Alunos com nota máxima em ${e.titulo}`} fina valor={p.completos} maximo={Math.max(1, d.alunos.length)} />
                              <span className="pt-th-meta">
                                {p.completos} de {d.alunos.length} com nota máxima
                              </span>
                            </th>
                          );
                        })}
                      </tr>
                    </thead>
                    <tbody>
                      {alunos.map((a) => (
                        <motion.tr key={a.usuario} layout="position" initial={{ opacity: 0 }} animate={{ opacity: 1 }} transition={{ duration: 0.18 }} className={aberto === a.usuario ? 'aberta' : ''}>
                          <th scope="row" className="pt-col-aluno pt-col-clicavel">
                            <CelulaClicavel rotulo={`Entregas de ${a.nome || a.usuario}`} escolhida={aberto === a.usuario} expande={aberto === a.usuario} aoClicar={() => setAberto(aberto === a.usuario ? null : a.usuario)}>
                              <span className="pt-aluno">
                                <Pessoa nome={a.nome || a.usuario} chave={a.usuario.replace(/^conta:/, '')} tamanho={28} />
                                <span className="pt-aluno-texto">
                                  <span>{a.nome || a.usuario}</span>
                                  <span className="pt-mudo">visto {quando(a.visto, inicio.agora)}</span>
                                </span>
                              </span>
                            </CelulaClicavel>
                          </th>
                          {colunas.map((e) => {
                            const c = mapa.get(`${a.usuario}\n${e.id}`);
                            return (
                              <td key={e.id} className={`pt-nota pt-nota-${tomDaNota(c)}`}>
                                <span className="pt-celula-dentro">
                                  {!c ? (
                                    <span className="pt-mudo">não abriu</span>
                                  ) : (
                                    <>
                                      <strong>{c.nota === null ? 'sem entrega' : `${num(c.nota)} de ${num(c.maximo || 0)}`}</strong>
                                      <span>
                                        {c.tentativas === 1 ? '1 tentativa' : `${c.tentativas} tentativas`}
                                        {c.ate_entregar !== null && c.tentativas > 0 ? `, 1ª entrega em ${duracao(c.ate_entregar)}` : ''}
                                      </span>
                                      <span className="pt-mudo">{quando(c.ultima, inicio.agora)}</span>
                                    </>
                                  )}
                                </span>
                              </td>
                            );
                          })}
                        </motion.tr>
                      ))}
                    </tbody>
                  </table>
                  {!alunos.length && (
                    <p className="pt-vazio-curto">
                      Nenhum aluno com "{busca.termo}". <Link aoClicar={() => busca.setTermo('')}>Limpar a busca</Link>
                    </p>
                  )}
                </div>
                <Abre aberto={!!aberto}>
                  {aberto && <DetalheDoAluno key={aberto} usuario={aberto} titulos={new Map(d.exercicios.map((e) => [e.id, e.titulo]))} agora={inicio.agora} fechar={() => setAberto(null)} />}
                </Abre>
              </>
            )}
          </>
        )}
      </Situacao>
    </div>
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
    <section className="pt-detalhe" aria-label="Entregas do aluno">
      <Situacao carregando={r.carregando && !d} erro={r.erro} tentar={r.recarregar} esqueleto={<EsqueletoDeTabela linhas={4} colunas={2} />}>
        {d && (
          <>
            <header className="pt-detalhe-topo">
              <span className="pt-aluno">
                <Pessoa nome={d.aluno.nome} chave={usuario.replace(/^conta:/, '')} tamanho={36} />
                <span className="pt-aluno-texto">
                  <span className="pt-titulo">{d.aluno.nome}</span>
                  <span className="pt-mudo">
                    {entregas.length === 1 ? '1 entrega' : `${entregas.length} entregas`}, {erros.length === 1 ? '1 erro ao rodar' : `${erros.length} erros ao rodar`}
                    {erros.length > 0 && `, o mais comum ${maisComum(erros.map((e) => e.erro!))}`}
                  </span>
                </span>
              </span>
              <BotaoIcone rotulo="Fechar" icone={<X size={16} />} onClick={fechar} />
            </header>
            {entregas.length === 0 ? (
              <Vazio titulo="Nenhuma entrega ainda">As entregas aparecem aqui assim que o aluno entrega pelo editor.</Vazio>
            ) : (
              <div className="pt-detalhe-corpo">
                <ListaDeEscolha
                  rotulo="Entregas"
                  escolhido={atual ? String(atual.id) : null}
                  aoEscolher={(id) => setSel(Number(id))}
                  itens={entregas.map((e) => ({
                    id: String(e.id),
                    titulo: titulos.get(e.exercicio) || e.exercicio,
                    nota: (
                      <>
                        <b className={e.nota >= e.maximo ? 'pt-tom-verde' : e.nota <= 0 ? 'pt-tom-erro' : ''}>
                          {num(e.nota)} de {num(e.maximo)}
                        </b>
                        , {quando(e.quando, agora)}
                        {e.prova ? ', na prova' : ''}
                      </>
                    ),
                  }))}
                />
                {atual && (
                  <motion.div key={atual.id} initial={{ opacity: 0, y: 4 }} animate={{ opacity: 1, y: 0 }} transition={{ duration: 0.16 }}>
                    <UmaEntrega e={atual} nome={d.aluno.nome} />
                  </motion.div>
                )}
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
  const abrindo = useAcao();
  const abrir = (entrada: string) =>
    abrindo.rodar(async () => {
      const link = await linkDoTesteDeMesa(e.codigo, entrada, `Entrega de ${nome}`);
      if (!link) throw new Error('O módulo do link do editor não carregou. Recarregue a página.');
      window.open(link, '_blank', 'noopener');
    });
  return (
    <div className="pt-entrega">
      <div className="pt-entrega-topo">
        <p>{e.resumo}</p>
        <Botao icone={<ExternalLink size={14} />} carregando={abrindo.andando} onClick={() => void abrir(falhou?.entrada || casos[0]?.entrada || '')}>
          Abrir no teste de mesa
        </Botao>
      </div>
      {abrindo.erro && (
        <p className="pt-erro" role="alert">
          {abrindo.erro}
        </p>
      )}
      <Codigo texto={e.codigo} destaque={linhaComErro} />
      {(e.detalhes?.diagnosticos || []).length > 0 && <pre className="pn-diagnosticos">{e.detalhes!.diagnosticos!.join('\n\n')}</pre>}
      {casos.length > 0 && (
        <div className="pt-grade-rolagem">
          <table className="pt-grade pt-grade-casos">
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
                    <span className={c.passou ? 'pt-tom-verde' : 'pt-tom-erro'}>{c.passou ? 'passou' : 'falhou'}</span> {c.nome}
                    {c.oculto && <span className="pt-mudo"> oculto</span>}
                    {c.motivo && <span className="pt-caso-motivo">{c.motivo}</span>}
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
                      <Botao tamanho="p" variante="fantasma" onClick={() => void abrir(c.entrada)}>
                        Repetir no teste de mesa
                      </Botao>
                    )}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}
