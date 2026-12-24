// Provas: janela de início e fim, IA e Aprender desligados, colagem de fora
// recusada, ordem aleatória e entrega automática no fim (o editor cuida disso
// no aluno). Aqui o professor cria a prova, acompanha os alunos, vê as
// respostas parecidas lado a lado e baixa o relatório em CSV ou PDF.
import { useEffect, useMemo, useState } from 'react';
import { AnimatePresence, motion } from 'motion/react';
import { ChevronDown, Download, FileText, Pencil, Plus, Sheet } from 'lucide-react';
import {
  Botao,
  Campo,
  Chave,
  Marcar,
  MenuConteudo,
  MenuGatilho,
  MenuItem,
  MenuRaiz,
  Pessoa,
  Progresso,
  Selecao,
  TextoDaAcao,
  useAcao,
  useAvisos,
  Vazio,
} from '../componentes/ui';
import { api, type DetalheDaProva, type Inicio, type Par, type Prova } from './api';
import { Codigo, duracao, EsqueletoDeTabela, irParaParte, ListaDeEscolha, num, Resumo, Situacao, useBaixar, useDados } from './comum';

type Tom = 'agendado' | 'vivo' | 'encerrado';

function situacao(p: Prova, agora: number): { rotulo: string; tom: Tom } {
  if (agora < p.inicio) return { rotulo: 'agendada', tom: 'agendado' };
  if (agora < p.fim) return { rotulo: 'em andamento', tom: 'vivo' };
  return { rotulo: 'encerrada', tom: 'encerrado' };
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
const MOLA = [0.22, 1, 0.36, 1] as const;

export function AbaProvas({ inicio, recarregar }: { inicio: Inicio; recarregar: () => void }) {
  const [provas, setProvas] = useState(inicio.provas);
  const [sel, setSel] = useState<number | 'nova' | null>(() => {
    const m = /^prova:(\d+)$/.exec(new URLSearchParams(location.search).get('abrir') || '');
    return m ? Number(m[1]) : (inicio.provas[0]?.id ?? 'nova');
  });
  const [editando, setEditando] = useState(false);
  useEffect(() => setProvas(inicio.provas), [inicio.provas]);
  const atual = typeof sel === 'number' ? provas.find((p) => p.id === sel) : undefined;
  const ordem = [...provas].sort((a, b) => b.inicio - a.inicio);
  const abrir = (s: number | 'nova') => {
    setSel(s);
    setEditando(false);
  };
  return (
    <div className="pt pt-dois">
      <aside className="pt-lado" aria-label="Provas da turma">
        <Botao icone={<Plus size={15} />} className={`pt-novo ${sel === 'nova' ? 'sel' : ''}`} onClick={() => abrir('nova')}>
          Nova prova
        </Botao>
        <h2 className="pt-lado-titulo">
          Provas <span>{provas.length}</span>
        </h2>
        <ListaDeEscolha
          rotulo="Provas da turma"
          itens={ordem.map((p) => {
            const s = situacao(p, inicio.agora);
            return { id: String(p.id), titulo: p.titulo, ponto: s.tom, nota: `${s.rotulo}, ${dataHora(p.inicio)}` };
          })}
          escolhido={typeof sel === 'number' ? String(sel) : null}
          aoEscolher={(id) => abrir(Number(id))}
          vazio="Nenhuma prova ainda."
        />
      </aside>
      <div className="pt-principal">
        <AnimatePresence mode="wait" initial={false}>
          <motion.div key={`${sel}-${editando}`} initial={{ opacity: 0, y: 6 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0 }} transition={{ duration: 0.16, ease: MOLA }}>
            {sel === 'nova' || (atual && editando) ? (
              <FormDaProva
                inicio={inicio}
                prova={editando ? atual : undefined}
                cancelar={editando ? () => setEditando(false) : undefined}
                gravou={(p) => {
                  setProvas((v) => [...v.filter((x) => x.id !== p.id), p]);
                  setSel(p.id);
                  setEditando(false);
                  recarregar();
                }}
              />
            ) : atual ? (
              <DetalheDaProvaVista prova={atual} agora={inicio.agora} editar={() => setEditando(true)} />
            ) : (
              <Vazio
                titulo="Escolha uma prova"
                acao={
                  <Botao variante="primario" tamanho="p" onClick={() => abrir('nova')}>
                    Criar uma prova
                  </Botao>
                }
              >
                Ou crie uma nova, com a janela de início e fim e as questões do banco.
              </Vazio>
            )}
          </motion.div>
        </AnimatePresence>
      </div>
    </div>
  );
}

function FormDaProva({ inicio, prova, gravou, cancelar }: { inicio: Inicio; prova?: Prova; gravou: (p: Prova) => void; cancelar?: () => void }) {
  const amanha = Math.ceil((inicio.agora + 86400) / 3600) * 3600;
  const [titulo, setTitulo] = useState(prova?.titulo || '');
  const [comeco, setComeco] = useState(paraCampo(prova?.inicio ?? amanha));
  const [fim, setFim] = useState(paraCampo(prova?.fim ?? amanha + 2 * 3600));
  const [questoes, setQuestoes] = useState<string[]>(prova?.exercicios || []);
  const [aleatoria, setAleatoria] = useState(prova?.aleatoria ?? true);
  const [bloquear, setBloquear] = useState(prova?.bloquear_colar ?? true);
  const [tentou, setTentou] = useState(false);
  const gravando = useAcao();
  const avisar = useAvisos();
  const minutos = Math.max(0, Math.round((doCampo(fim) - doCampo(comeco)) / 60));
  const erroTitulo = tentou && !titulo.trim() ? 'Dê um título à prova.' : null;
  const erroFim = minutos <= 0 ? 'O fim vem antes do começo.' : null;
  const erroQuestoes = tentou && !questoes.length;

  const gravar = async () => {
    setTentou(true);
    if (!titulo.trim() || !questoes.length || minutos <= 0) return;
    const p = await gravando.rodar(() =>
      api<Prova>('POST', 'prova', {
        id: prova?.id,
        titulo: titulo.trim(),
        inicio: doCampo(comeco),
        fim: doCampo(fim),
        exercicios: questoes,
        aleatoria,
        bloquear_colar: bloquear,
      }),
    );
    if (!p) return;
    avisar({ tipo: 'certo', texto: prova ? `Mudanças em ${p.titulo} gravadas` : `Prova ${p.titulo} criada para ${dataHora(p.inicio)}` });
    gravou(p);
  };

  return (
    <form className="pt-secoes" onSubmit={(e) => (e.preventDefault(), void gravar())}>
      <h2 className="pt-titulo">{prova ? `Editar ${prova.titulo}` : 'Nova prova'}</h2>
      <section className="pt-secao">
        <header>
          <h2>Quando</h2>
          <p>A prova abre e fecha sozinha nesses horários, no fuso deste computador.</p>
        </header>
        <div className="pt-secao-corpo">
          <Campo rotulo="Título" value={titulo} erro={erroTitulo} onChange={(e) => setTitulo(e.target.value)} />
          <div className="pt-colunas">
            <Campo rotulo="Abre em" type="datetime-local" value={comeco} onChange={(e) => setComeco(e.target.value)} />
            <Campo rotulo="Fecha em" type="datetime-local" value={fim} erro={erroFim} ajuda={`${duracao(minutos * 60)} de prova.`} onChange={(e) => setFim(e.target.value)} />
          </div>
        </div>
      </section>

      <section className="pt-secao">
        <header>
          <h2>Questões</h2>
          <p>{questoes.length ? `${questoes.length === 1 ? '1 marcada' : `${questoes.length} marcadas`}, na ordem em que você marcou.` : 'Marque os exercícios do banco, na ordem da prova.'}</p>
        </header>
        <div className="pt-secao-corpo">
          {inicio.exercicios.length === 0 ? (
            <Vazio
              titulo="O banco não tem exercícios"
              acao={
                <Botao tamanho="p" onClick={() => irParaParte('exercicios')}>
                  Criar um exercício
                </Botao>
              }
            >
              Cada questão da prova é um exercício do banco.
            </Vazio>
          ) : (
            <ul className={`pt-questoes ${erroQuestoes ? 'com-erro' : ''}`}>
              {inicio.exercicios.map((e) => {
                const n = questoes.indexOf(e.id);
                return (
                  <li key={e.id}>
                    <Marcar
                      marcado={n >= 0}
                      aoMudar={(v) => setQuestoes(v ? [...questoes, e.id] : questoes.filter((q) => q !== e.id))}
                      nota={
                        <AnimatePresence initial={false}>
                          {n >= 0 && (
                            <motion.span key={n} initial={{ opacity: 0, y: -3 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0 }} transition={{ duration: 0.14 }}>
                              questão {n + 1}
                            </motion.span>
                          )}
                        </AnimatePresence>
                      }
                    >
                      {e.titulo}
                    </Marcar>
                  </li>
                );
              })}
            </ul>
          )}
          <AnimatePresence>
            {erroQuestoes && (
              <motion.p className="pt-erro" role="alert" initial={{ opacity: 0, y: -3 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0 }}>
                Marque pelo menos uma questão.
              </motion.p>
            )}
          </AnimatePresence>
        </div>
      </section>

      <section className="pt-secao">
        <header>
          <h2>Regras</h2>
          <p>A IA e o Aprender ficam desligados durante a prova.</p>
        </header>
        <div className="pt-secao-corpo pt-chaves">
          <Chave ligada={aleatoria} aoMudar={setAleatoria} nota="Cada aluno recebe as questões numa ordem.">
            Ordem das questões diferente para cada aluno
          </Chave>
          <Chave ligada={bloquear} aoMudar={setBloquear}>
            Recusar colagem de texto de fora do editor
          </Chave>
          <p className="pt-mudo pt-nota">A resposta de cada questão é entregue sozinha quando o tempo acaba. Sair da janela e colar de fora ficam no relatório.</p>
        </div>
      </section>

      <div className="pt-barra-acoes">
        {cancelar && (
          <Botao variante="fantasma" onClick={cancelar}>
            Cancelar
          </Botao>
        )}
        <Botao type="submit" variante="primario" disabled={gravando.andando}>
          <TextoDaAcao estado={gravando.estado} certo={prova ? 'Gravado' : 'Criada'}>
            {prova ? 'Gravar as mudanças' : 'Criar a prova'}
          </TextoDaAcao>
        </Botao>
      </div>
      {gravando.erro && (
        <p className="pt-erro" role="alert">
          {gravando.erro}
        </p>
      )}
    </form>
  );
}

function DetalheDaProvaVista({ prova, agora, editar }: { prova: Prova; agora: number; editar: () => void }) {
  const r = useDados(() => api<DetalheDaProva>('GET', `prova?id=${prova.id}`), [prova.id]);
  const baixe = useBaixar();
  const d = r.dados;
  const s = situacao(prova, Math.max(agora, Date.now() / 1000));
  // durante a prova, a lista se atualiza sozinha a cada 20 segundos
  useEffect(() => {
    if (s.tom !== 'vivo') return;
    const t = setInterval(r.recarregar, 20000);
    return () => clearInterval(t);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [s.tom]);
  const nomeDoRelatorio = (tipo: string) => `${prova.titulo.replace(/[^\p{L}\p{N} -]/gu, '').trim() || 'prova'}.${tipo}`;
  const media = d && d.alunos.length ? d.alunos.reduce((x, a) => x + a.total, 0) / d.alunos.length : null;
  const suspeitos = d ? d.alunos.filter((a) => a.suspeitas.length).length : 0;
  const terminaram = d ? d.alunos.filter((a) => a.terminou).length : 0;
  return (
    <div className="pt-prova">
      <header className="pt-prova-topo">
        <div>
          <h2 className="pt-titulo">{prova.titulo}</h2>
          <p className="pt-texto">
            <i className={`pt-ponto pt-ponto-${s.tom}`} aria-hidden /> <b>{s.rotulo}</b>, de {dataHora(prova.inicio)} a {dataHora(prova.fim)}.{' '}
            {prova.exercicios.length === 1 ? '1 questão' : `${prova.exercicios.length} questões`}
            {prova.aleatoria ? ' em ordem aleatória' : ''}.
          </p>
          <p className="pt-mudo">Os alunos veem esta prova nas atividades da turma.{s.tom === 'vivo' && ' A lista se atualiza sozinha a cada 20 segundos.'}</p>
        </div>
        <div className="pt-acoes">
          <Botao icone={<Pencil size={14} />} onClick={editar}>
            Editar
          </Botao>
          <MenuRaiz>
            <MenuGatilho asChild>
              <Botao icone={<Download size={15} />} className="pt-menu-bt">
                Relatório
                <ChevronDown size={14} className="pt-menu-seta" />
              </Botao>
            </MenuGatilho>
            <MenuConteudo alinhar="end">
              <MenuItem icone={<Sheet size={15} />} aoEscolher={() => void baixe(`prova/relatorio.csv?id=${prova.id}`, nomeDoRelatorio('csv'))}>
                CSV, para a planilha
              </MenuItem>
              <MenuItem icone={<FileText size={15} />} aoEscolher={() => void baixe(`prova/relatorio.pdf?id=${prova.id}`, nomeDoRelatorio('pdf'))}>
                PDF, para imprimir
              </MenuItem>
            </MenuConteudo>
          </MenuRaiz>
        </div>
      </header>
      <Situacao carregando={r.carregando && !d} erro={r.erro} tentar={r.recarregar} esqueleto={<EsqueletoDeTabela resumo colunas={5} linhas={5} />}>
        {d && (
          <>
            <Resumo
              rotulo="Resumo da prova"
              itens={[
                { valor: d.alunos.length, rotulo: 'alunos começaram' },
                { valor: terminaram, rotulo: 'entregaram tudo' },
                { valor: media, casas: 1, rotulo: 'média, de 0 a 10' },
                { valor: suspeitos, rotulo: suspeitos === 1 ? 'caso para olhar' : 'casos para olhar', tom: suspeitos ? 'erro' : undefined },
              ]}
            />
            {s.tom === 'vivo' && d.alunos.length > 0 && (
              <div className="pt-andamento">
                <Progresso rotulo="Alunos que entregaram tudo" valor={terminaram} maximo={d.alunos.length} />
                <span className="pt-mudo pt-num">
                  {terminaram} de {d.alunos.length} entregaram tudo
                </span>
              </div>
            )}
            {d.alunos.length === 0 ? (
              <Vazio titulo="Ninguém começou a prova ainda">
                {s.tom === 'agendado' ? `Ela abre em ${dataHora(prova.inicio)}. Os alunos aparecem aqui assim que abrem.` : s.tom === 'vivo' ? 'Os alunos aparecem aqui assim que abrem a prova.' : 'A prova acabou sem nenhum aluno.'}
              </Vazio>
            ) : (
              <div className="pt-grade-rolagem">
                <table className="pt-grade">
                  <thead>
                    <tr>
                      <th scope="col" className="pt-col-aluno">
                        Aluno
                      </th>
                      {d.questoes.map((q, i) => (
                        <th key={q.id} scope="col" className="pt-col-num" title={q.titulo}>
                          <span className="pt-th-titulo">Q{i + 1}</span>
                          <span className="pt-th-meta pt-th-corta">{q.titulo}</span>
                        </th>
                      ))}
                      <th scope="col" className="pt-col-num">
                        Nota
                      </th>
                      <th scope="col">Tempo</th>
                      <th scope="col">Para olhar</th>
                    </tr>
                  </thead>
                  <tbody>
                    {d.alunos.map((a) => (
                      <motion.tr key={a.usuario} layout="position" initial={{ opacity: 0 }} animate={{ opacity: 1 }} transition={{ duration: 0.18 }}>
                        <th scope="row" className="pt-col-aluno">
                          <span className="pt-aluno">
                            <Pessoa nome={a.nome} chave={a.usuario.replace(/^conta:/, '')} tamanho={26} anel={a.suspeitas.length ? 'erro' : undefined} />
                            <span>{a.nome}</span>
                          </span>
                        </th>
                        {a.notas.map((n, i) => (
                          <td key={i} className="pt-col-num">
                            {n ? (
                              <>
                                <strong className={n.nota >= n.maximo ? 'pt-tom-verde' : ''}>{num(n.nota)}</strong>
                                <span className="pt-mudo"> de {num(n.maximo)}</span>
                              </>
                            ) : (
                              <span className="pt-mudo">sem entrega</span>
                            )}
                          </td>
                        ))}
                        <td className="pt-col-num">
                          <strong>{num(a.total)}</strong>
                        </td>
                        <td className="pt-num pt-sem-quebra">{a.comecou && a.terminou ? duracao(a.terminou - a.comecou) : a.comecou ? <span className="pt-mudo">não terminou</span> : ''}</td>
                        <td className="pt-texto-longo">{a.suspeitas.length ? <span className="pt-tom-erro">{a.suspeitas.join('; ')}</span> : <span className="pt-mudo">nada</span>}</td>
                      </motion.tr>
                    ))}
                  </tbody>
                </table>
              </div>
            )}
            <Similaridade prova={prova.id} questoes={d.questoes} />
          </>
        )}
      </Situacao>
    </div>
  );
}

export function Similaridade({ prova, questoes }: { prova?: number; questoes: { id: string; titulo: string }[] }) {
  const [q, setQ] = useState(questoes[0]?.id || '');
  const r = useDados(() => api<{ pares: Par[]; respostas: number }>('GET', `similaridade?exercicio=${encodeURIComponent(q)}${prova ? `&prova=${prova}` : ''}`), [q, prova]);
  const [par, setPar] = useState(0);
  useEffect(() => setPar(0), [q]);
  const d = r.dados;
  const atual = d?.pares[par];
  const marcasA = useMemo(() => atual?.trechos.map((t) => [t.inicio_a, t.fim_a] as [number, number]), [atual]);
  const marcasB = useMemo(() => atual?.trechos.map((t) => [t.inicio_b, t.fim_b] as [number, number]), [atual]);
  if (!questoes.length) return null;
  return (
    <section className="pt-similaridade">
      <header className="pt-similaridade-topo">
        <div>
          <h2 className="pt-h2">Respostas parecidas</h2>
          <p className="pt-mudo">Pares com mais de 50% de semelhança. O código inicial da questão não conta.</p>
        </div>
        {questoes.length > 1 && <Selecao rotulo="Questão" valor={q} aoMudar={setQ} opcoes={questoes.map((x, i) => ({ valor: x.id, rotulo: `Q${i + 1}, ${x.titulo}` }))} />}
      </header>
      <Situacao carregando={r.carregando && !d} erro={r.erro} tentar={r.recarregar} esqueleto={<EsqueletoDeTabela linhas={4} colunas={2} />}>
        {d &&
          (d.pares.length === 0 ? (
            <p className="pt-texto">{d.respostas < 2 ? 'Menos de duas respostas entregues nesta questão.' : `Nenhum par passa de 50% de semelhança entre as ${d.respostas} respostas.`}</p>
          ) : (
            <div className="pt-pares">
              <ListaDeEscolha
                rotulo="Pares de respostas parecidas"
                escolhido={String(par)}
                aoEscolher={(id) => setPar(Number(id))}
                itens={d.pares.map((p, i) => ({
                  id: String(i),
                  antes: (
                    <span className="pt-dupla" aria-hidden>
                      <Pessoa nome={p.a.nome} chave={p.a.usuario.replace(/^conta:/, '')} tamanho={22} />
                      <Pessoa nome={p.b.nome} chave={p.b.usuario.replace(/^conta:/, '')} tamanho={22} />
                    </span>
                  ),
                  titulo: `${p.a.nome} e ${p.b.nome}`,
                  nota: (
                    <span className="pt-par-nota">
                      <Progresso rotulo="Semelhança" fina valor={p.semelhanca} maximo={1} tom={p.como_gabarito ? 'neutro' : p.semelhanca >= 0.8 ? 'erro' : 'aviso'} />
                      <span>
                        {Math.round(p.semelhanca * 100)}% parecidas{p.como_gabarito ? ', as duas iguais à solução de referência' : ''}
                      </span>
                    </span>
                  ),
                }))}
              />
              <AnimatePresence mode="wait">
                {atual && (
                  <motion.div key={par} className="pt-lado-a-lado" initial={{ opacity: 0, y: 4 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0 }} transition={{ duration: 0.16 }}>
                    <div>
                      <h3>{atual.a.nome}</h3>
                      <Codigo texto={atual.a.codigo} marcas={marcasA} />
                    </div>
                    <div>
                      <h3>{atual.b.nome}</h3>
                      <Codigo texto={atual.b.codigo} marcas={marcasB} />
                    </div>
                    <p className="pt-mudo pt-nota">
                      {atual.como_gabarito && 'As duas respostas se parecem com a solução de referência tanto quanto uma com a outra, então este par não entra nos casos para olhar. '}
                      Os trechos marcados têm a mesma sequência de símbolos, mesmo com nomes de variáveis trocados. Semelhança alta é um motivo para conversar com os alunos, não
                      uma prova de cópia.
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
