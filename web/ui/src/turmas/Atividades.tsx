// As atividades da turma. O professor publica um exercício com prazo, nota e
// tentativas, ou uma prova com questões do banco da turma; o aluno vê o que
// tem para fazer, quanto tempo resta e a nota que já tirou, e abre no editor.
import { useEffect, useMemo, useState } from 'react';
import { AnimatePresence, motion } from 'motion/react';
import { ExternalLink, Pencil, Plus, Search, Trash2 } from 'lucide-react';
import { dataHora, type Atividade, type Catalogo, type ChamarTurma, type DetalhesDaTurma } from './api';
import { Botao, Campo, Chave, Dica, ErroDeCarga, Esqueleto, Janela, Numero, Progresso, Segmento, TextoDaAcao, useAcao, useAvisos, Vazio } from '../componentes/ui';
import { Erro, MOLA, Secao, useEnvio } from './comum';

const enderecoNoEditor = (a: Atividade) => `index.html?atividade=${a.id}`;

const nota = (n: number) => n.toLocaleString('pt-BR', { maximumFractionDigits: 2 });

/** Segundos para o valor de um `<input type="datetime-local">`, na hora local. */
function paraCampo(s: number | null): string {
  if (!s) return '';
  const d = new Date(s * 1000);
  const dois = (x: number) => String(x).padStart(2, '0');
  return `${d.getFullYear()}-${dois(d.getMonth() + 1)}-${dois(d.getDate())}T${dois(d.getHours())}:${dois(d.getMinutes())}`;
}

const doCampo = (v: string): number | null => (v ? Math.floor(new Date(v).getTime() / 1000) : null);

/** Em que pé a atividade está, numa frase. */
function situacaoDaAtividade(a: Atividade): string {
  switch (a.momento) {
    case 'antes':
      return a.abre ? `Abre ${dataHora(a.abre)}` : 'Ainda fechada';
    case 'no_prazo':
      return a.prazo ? `Aberta até ${dataHora(a.prazo)}` : 'Aberta, sem prazo';
    case 'atrasada':
      return a.desconto > 0 ? `Prazo passou, aceita com ${a.desconto}% a menos` : 'Prazo passou, ainda aceita';
    case 'encerrada':
      return a.prazo ? `Encerrada em ${dataHora(a.prazo)}` : 'Encerrada';
  }
}

function oQue(a: Atividade): string {
  if (a.tipo === 'prova') return `Prova, ${a.questoes ?? 0} ${a.questoes === 1 ? 'questão' : 'questões'}`;
  // sem título no catálogo, o servidor manda o caminho interno (turma-.../notas): esse não aparece
  const titulo = a.titulo_do_exercicio && !/[/\\]|^turma-/.test(a.titulo_do_exercicio) ? a.titulo_do_exercicio : '';
  return titulo && titulo !== a.titulo ? `Exercício ${titulo}` : 'Exercício';
}

// ----- aluno ---------------------------------------------------------------------------------

export function AtividadesDoAluno({ t }: { t: DetalhesDaTurma }) {
  const atividades = t.atividades ?? [];
  return (
    <Secao titulo="Atividades" texto="Abra a atividade no editor, escreva o código e entregue. A nota sai na hora, pelos testes do professor.">
      {atividades.length === 0 ? (
        <Vazio titulo="Nenhuma atividade publicada">Quando o professor publicar um exercício ou uma prova, ele aparece aqui com o prazo e a nota.</Vazio>
      ) : (
        <div className="pn-tabela-rolagem">
          <table className="tm-tabela tm-atividades">
            <thead>
              <tr>
                <th>Atividade</th>
                <th>Situação</th>
                <th>Tentativas</th>
                <th>Nota</th>
                <th aria-label="Abrir" />
              </tr>
            </thead>
            <tbody>
              {atividades.map((a, i) => {
                const s = a.situacao;
                const fechada = a.momento === 'antes' || a.momento === 'encerrada' || (a.tipo === 'prova' && !!s?.terminou);
                const usadas = s?.tentativas ?? 0;
                return (
                  <motion.tr key={a.id} initial={{ opacity: 0, y: 4 }} animate={{ opacity: 1, y: 0 }} transition={{ delay: Math.min(i, 10) * 0.03, duration: 0.2 }}>
                    <td>
                      <strong className="tm-atv-titulo">{a.titulo}</strong>
                      <span className="tm-atv-sub">{oQue(a)}</span>
                    </td>
                    <td className={a.momento === 'atrasada' ? 'tm-atrasada' : 'pn-texto-2'}>{a.tipo === 'prova' && s?.terminou ? 'Prova entregue' : situacaoDaAtividade(a)}</td>
                    <td className="tm-nota-celula">
                      {a.tipo === 'prova' ? 'Uma' : a.tentativas === 0 ? `${usadas}, sem limite` : `${usadas} de ${a.tentativas}`}
                      {a.tipo !== 'prova' && a.tentativas > 0 && <Progresso rotulo={`Tentativas usadas em ${a.titulo}`} valor={usadas} maximo={a.tentativas} tom={usadas >= a.tentativas ? 'aviso' : 'neutro'} fina />}
                    </td>
                    <td className="tm-nota-celula">
                      {s?.nota != null ? (
                        <>
                          <span>
                            <strong>
                              <Numero valor={s.nota} casas={2} />
                            </strong>{' '}
                            <span className="pn-texto-3">de {nota(a.nota_maxima)}</span>
                          </span>
                          <Progresso rotulo={`Nota de ${a.titulo}`} valor={s.nota} maximo={a.nota_maxima || 1} tom={s.nota >= a.nota_maxima * 0.6 ? 'verde' : 'aviso'} fina />
                        </>
                      ) : (
                        <span className="pn-texto-3">Vale {nota(a.nota_maxima)}</span>
                      )}
                    </td>
                    <td className="tm-acoes-linha">
                      {fechada ? (
                        <span className="pn-texto-3">{a.momento === 'antes' ? 'Fechada' : 'Ver no editor'}</span>
                      ) : (
                        <a className="bt bt-p bt-primario" href={enderecoNoEditor(a)}>
                          <span className="bt-texto">Abrir</span>
                        </a>
                      )}
                    </td>
                  </motion.tr>
                );
              })}
            </tbody>
          </table>
        </div>
      )}
    </Secao>
  );
}

// ----- professor -----------------------------------------------------------------------------

/** Pesos na média: "peso 2", e "fora da média" para o peso 0. */
export const textoDoPeso = (p: number) => (p > 0 ? `peso ${nota(p)}` : 'fora da média');

/**
 * As atividades para o professor. Serve à página da turma e ao painel:
 * `chamar` leva a rota relativa à turma (`atividades/3/editar`).
 */
export function AtividadesDoProfessor({
  atividades,
  arquivada,
  chamar,
  recarregar,
  linkDoPainel,
}: {
  atividades: Atividade[];
  arquivada: boolean;
  chamar: ChamarTurma;
  recarregar: () => void;
  /** Na página da turma, o endereço do painel; no painel, nada. */
  linkDoPainel?: string;
}) {
  const [editando, setEditando] = useState<Atividade | 'nova' | null>(null);
  const [apagando, setApagando] = useState<Atividade | null>(null);
  const apagar = useAcao();
  const avisar = useAvisos();
  return (
    <Secao
      titulo={linkDoPainel ? 'Atividades' : `${atividades.length} ${atividades.length === 1 ? 'publicada' : 'publicadas'}`}
      texto="Exercício com prazo, nota e tentativas, ou prova com questões do banco da turma. O aluno abre no editor e a nota sai pelos testes ocultos."
      acao={
        <div className="tm-linha">
          {linkDoPainel && (
            <a className="bt bt-p bt-fantasma" href={linkDoPainel}>
              <span className="bt-texto">Painel da turma</span>
            </a>
          )}
          {!arquivada && (
            <Botao variante="primario" tamanho="p" icone={<Plus size={14} />} disabled={editando !== null} onClick={() => setEditando('nova')}>
              Nova atividade
            </Botao>
          )}
        </div>
      }
    >
      <AnimatePresence initial={false}>
        {editando !== null && (
          <motion.div key={editando === 'nova' ? 'nova' : editando.id} initial={{ opacity: 0, height: 0 }} animate={{ opacity: 1, height: 'auto' }} exit={{ opacity: 0, height: 0 }} transition={{ duration: 0.26, ease: MOLA }} className="tm-secao">
            <FormularioDaAtividade
              chamar={chamar}
              atividade={editando === 'nova' ? null : editando}
              pronto={() => {
                setEditando(null);
                recarregar();
              }}
              cancelar={() => setEditando(null)}
            />
          </motion.div>
        )}
      </AnimatePresence>
      {atividades.length === 0 ? (
        <Vazio
          titulo="Nenhuma atividade publicada"
          acao={
            !arquivada && editando === null ? (
              <Botao variante="primario" tamanho="p" icone={<Plus size={14} />} onClick={() => setEditando('nova')}>
                Publicar a primeira
              </Botao>
            ) : undefined
          }
        >
          Escolha um exercício do banco da turma, dê um prazo e a nota máxima. Os alunos veem na hora.
        </Vazio>
      ) : (
        <div className="pn-tabela-rolagem">
          <table className="tm-tabela tm-atividades">
            <thead>
              <tr>
                <th>Atividade</th>
                <th>Situação</th>
                <th>Nota e peso</th>
                <th>Tentativas</th>
                <th aria-label="Ações" />
              </tr>
            </thead>
            <tbody>
              <AnimatePresence initial={false}>
                {atividades.map((a) => (
                  <motion.tr key={a.id} layout="position" initial={{ opacity: 0, y: 4 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0, transition: { duration: 0.12 } }} transition={{ duration: 0.2, ease: MOLA }}>
                    <td>
                      <strong className="tm-atv-titulo">{a.titulo}</strong>
                      <span className="tm-atv-sub">{oQue(a)}</span>
                    </td>
                    <td className={a.momento === 'atrasada' ? 'tm-atrasada' : 'pn-texto-2'}>{situacaoDaAtividade(a)}</td>
                    <td>
                      {nota(a.nota_maxima)} <span className="pn-texto-3 tm-peso">{textoDoPeso(a.peso ?? 1)}</span>
                    </td>
                    <td>{a.tipo === 'prova' ? 'Uma' : a.tentativas === 0 ? 'Sem limite' : a.tentativas}</td>
                    <td className="tm-acoes-linha">
                      <Dica texto="Abre como o aluno vê. O que você entregar não conta nota.">
                        <a className="bt bt-fantasma bt-p" href={enderecoNoEditor(a)}>
                          <ExternalLink size={14} />
                          <span className="bt-texto">Abrir como aluno</span>
                        </a>
                      </Dica>
                      {!arquivada && (
                        <>
                          <Botao variante="fantasma" tamanho="p" icone={<Pencil size={14} />} disabled={editando !== null} onClick={() => setEditando(a)}>
                            Editar
                          </Botao>
                          <Botao variante="fantasma" tamanho="p" icone={<Trash2 size={14} />} onClick={() => setApagando(a)}>
                            Apagar
                          </Botao>
                        </>
                      )}
                    </td>
                  </motion.tr>
                ))}
              </AnimatePresence>
            </tbody>
          </table>
        </div>
      )}
      <Janela
        aberta={!!apagando}
        aoFechar={() => setApagando(null)}
        titulo={`Apagar ${apagando?.titulo ?? ''}?`}
        descricao="Saem a atividade, as entregas feitas por ela e as notas. Não dá para desfazer."
        acoes={
          <>
            <Botao variante="fantasma" onClick={() => setApagando(null)}>
              Cancelar
            </Botao>
            <Botao
              variante="perigo"
              disabled={apagar.andando}
              onClick={() =>
                apagando &&
                void apagar.rodar(async () => {
                  await chamar('POST', `atividades/${apagando.id}/apagar`, {});
                  avisar({ texto: `${apagando.titulo} apagada`, tipo: 'certo' });
                  setApagando(null);
                  recarregar();
                })
              }
            >
              <TextoDaAcao estado={apagar.estado} certo="Apagada">
                Apagar com as entregas
              </TextoDaAcao>
            </Botao>
          </>
        }
      >
        {apagar.erro && <Erro texto={apagar.erro} />}
      </Janela>
    </Secao>
  );
}

type Tipo = 'exercicio' | 'prova';

/** Uma linha da lista de exercícios: escolha única no exercício, várias na prova. */
function ItemDaEscolha({ marcado, varios, aoEscolher, titulo, nota: detalhe }: { marcado: boolean; varios: boolean; aoEscolher: () => void; titulo: string; nota: string }) {
  return (
    <button type="button" role={varios ? 'checkbox' : 'radio'} aria-checked={marcado} className={`tm-escolha ${marcado ? 'marcado' : ''}`} onClick={aoEscolher}>
      {marcado && <motion.span layoutId={varios ? undefined : 'tm-escolha-fundo'} className="tm-escolha-fundo" initial={varios ? { opacity: 0 } : false} animate={{ opacity: 1 }} transition={{ type: 'spring', stiffness: 560, damping: 42 }} />}
      <span className={`tm-escolha-sinal ${varios ? 'quadrado' : 'redondo'}`} aria-hidden>
        <AnimatePresence initial={false}>
          {marcado &&
            (varios ? (
              <motion.svg key="v" viewBox="0 0 16 16" width="12" height="12" exit={{ opacity: 0, scale: 0.6 }}>
                <motion.path d="M3.2 8.4 6.6 11.6 12.8 4.6" fill="none" stroke="currentColor" strokeWidth="2.4" strokeLinecap="round" strokeLinejoin="round" initial={{ pathLength: 0 }} animate={{ pathLength: 1 }} transition={{ duration: 0.2, ease: MOLA }} />
              </motion.svg>
            ) : (
              <motion.i key="r" initial={{ scale: 0 }} animate={{ scale: 1 }} exit={{ scale: 0 }} transition={{ type: 'spring', stiffness: 600, damping: 26 }} />
            ))}
        </AnimatePresence>
      </span>
      <span className="tm-escolha-titulo">{titulo}</span>
      <span className="tm-mono pn-texto-3">{detalhe}</span>
    </button>
  );
}

const numeroBr = (v: string) => Number(v.trim().replace(',', '.'));

export function FormularioDaAtividade({
  chamar,
  atividade,
  pronto,
  cancelar,
}: {
  chamar: ChamarTurma;
  atividade: Atividade | null;
  pronto: () => void;
  cancelar: () => void;
}) {
  const editar = atividade !== null;
  const [catalogo, setCatalogo] = useState<Catalogo | null>(null);
  const [tipo, setTipo] = useState<Tipo>(atividade?.tipo ?? 'exercicio');
  const [busca, setBusca] = useState('');
  const [exercicio, setExercicio] = useState(atividade?.exercicio ?? '');
  const [questoes, setQuestoes] = useState<string[]>([]);
  const [titulo, setTitulo] = useState(atividade?.titulo ?? '');
  const [abre, setAbre] = useState(paraCampo(atividade?.abre ?? null));
  const [prazo, setPrazo] = useState(paraCampo(atividade?.prazo ?? null));
  const [notaMaxima, setNotaMaxima] = useState(String(atividade?.nota_maxima ?? 10).replace('.', ','));
  const [peso, setPeso] = useState(String(atividade?.peso ?? 1).replace('.', ','));
  const [tentativas, setTentativas] = useState(String(atividade?.tentativas ?? 0));
  const [atraso, setAtraso] = useState(atividade?.aceita_atraso ?? false);
  const [desconto, setDesconto] = useState(String(atividade?.desconto ?? 20));
  const [aleatoria, setAleatoria] = useState(true);
  const [bloquearColar, setBloquearColar] = useState(true);
  const [erroCatalogo, setErroCatalogo] = useState('');
  const [tentou, setTentou] = useState(false);
  const { estado, erro, enviar } = useEnvio();
  const avisar = useAvisos();

  const buscarCatalogo = () => {
    setErroCatalogo('');
    chamar<Catalogo>('GET', 'catalogo').then(setCatalogo, (e: Error) => setErroCatalogo(e.message));
  };
  useEffect(() => {
    if (editar) return;
    buscarCatalogo();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [chamar, editar]);

  const filtrados = useMemo(() => {
    const termo = busca.trim().toLowerCase();
    const lista = catalogo?.exercicios ?? [];
    return termo ? lista.filter((x) => x.titulo.toLowerCase().includes(termo) || x.id.toLowerCase().includes(termo)) : lista;
  }, [catalogo, busca]);

  const prova = tipo === 'prova';

  // o que está errado no formulário, mostrado depois da primeira tentativa de salvar
  const nm = numeroBr(notaMaxima);
  const ps = numeroBr(peso);
  const tt = Number(tentativas);
  const ds = Number(desconto);
  const erros = {
    titulo: prova && !titulo.trim() ? 'A prova precisa de um título.' : null,
    abre: prova && !abre ? 'Diga quando a prova começa.' : null,
    prazo: prova && !prazo ? 'Diga quando a prova termina.' : abre && prazo && doCampo(prazo)! <= doCampo(abre)! ? 'O fim precisa vir depois da abertura.' : null,
    nota: !(nm > 0) ? 'Use um número maior que zero, como 10 ou 7,5.' : null,
    peso: !(ps >= 0) || Number.isNaN(ps) ? 'Use 0 ou um número positivo, como 1 ou 2,5.' : null,
    tentativas: !prova && (!Number.isInteger(tt) || tt < 0 || tt > 100) ? 'De 0 a 100. O 0 deixa sem limite.' : null,
    desconto: !prova && atraso && (!Number.isFinite(ds) || ds < 0 || ds > 100) ? 'De 0 a 100.' : null,
  };
  const temErro = Object.values(erros).some(Boolean);
  const mostrar = (e: string | null) => (tentou ? e : null);

  const salvar = async () => {
    const comum = { titulo: titulo.trim(), nota_maxima: nm, peso: ps };
    const corpo = prova
      ? { ...comum, tipo, inicio: doCampo(abre), fim: doCampo(prazo), ...(editar ? {} : { questoes, aleatoria, bloquear_colar: bloquearColar }) }
      : {
          ...comum,
          tipo,
          ...(editar ? {} : { exercicio }),
          abre: doCampo(abre),
          prazo: doCampo(prazo),
          tentativas: tt || 0,
          aceita_atraso: atraso,
          desconto: atraso ? ds || 0 : 0,
        };
    await chamar('POST', editar ? `atividades/${atividade.id}/editar` : 'atividades', corpo);
    const nome = titulo.trim() || catalogo?.exercicios.find((x) => x.id === exercicio)?.titulo || 'Atividade';
    avisar({ texto: editar ? `${nome} salva` : `${nome} publicada para a turma`, tipo: 'certo' });
    pronto();
  };

  const escolheu = editar || (prova ? questoes.length > 0 : exercicio !== '');

  return (
    <form
      className="tm-atv-form"
      noValidate
      onSubmit={(e) => {
        e.preventDefault();
        setTentou(true);
        if (temErro || !escolheu) return;
        void enviar(salvar)();
      }}
    >
      <div className="tm-atv-form-cabeca">
        <strong>{editar ? `Editar ${atividade.titulo}` : 'Nova atividade'}</strong>
        {!editar && (
          <Segmento<Tipo>
            rotulo="Tipo de atividade"
            valor={tipo}
            aoMudar={(t) => {
              setTipo(t);
              if ((catalogo?.exercicios ?? []).some((y) => y.titulo === titulo)) setTitulo('');
            }}
            opcoes={[
              { valor: 'exercicio', rotulo: 'Exercício' },
              { valor: 'prova', rotulo: 'Prova', conta: questoes.length || undefined },
            ]}
          />
        )}
      </div>

      {!editar && (
        <div className="tm-atv-escolha">
          <div className="tm-atv-escolha-topo">
            <span className="pc-rotulo">{prova ? `Questões da prova, ${questoes.length} ${questoes.length === 1 ? 'escolhida' : 'escolhidas'}` : 'Exercício'}</span>
            <Campo type="search" antes={<Search size={14} />} placeholder="Buscar pelo nome" value={busca} onChange={(e) => setBusca(e.target.value)} aria-label="Buscar exercício pelo nome" />
          </div>
          {erroCatalogo ? (
            <ErroDeCarga mensagem={erroCatalogo} tentar={buscarCatalogo} />
          ) : !catalogo ? (
            <div className="tm-atv-lista">
              <Esqueleto linhas={5} alto={16} />
            </div>
          ) : catalogo.exercicios.length === 0 ? (
            <Vazio titulo="Nenhum exercício no banco">
              Crie um no painel da turma ou ponha os arquivos em <span className="tm-mono">{catalogo.pasta}</span>.
            </Vazio>
          ) : (
            <div className={`tm-atv-lista ${tentou && !escolheu ? 'com-erro' : ''}`} role={prova ? 'group' : 'radiogroup'} aria-label={prova ? 'Questões' : 'Exercício'}>
              {filtrados.map((x) => {
                const marcado = prova ? questoes.includes(x.id) : exercicio === x.id;
                return (
                  <ItemDaEscolha
                    key={x.id}
                    marcado={marcado}
                    varios={prova}
                    titulo={x.titulo}
                    nota={x.da_turma ? `${x.id}, desta turma` : x.id}
                    aoEscolher={() => {
                      if (prova) setQuestoes((q) => (q.includes(x.id) ? q.filter((y) => y !== x.id) : [...q, x.id]));
                      else {
                        setExercicio(x.id);
                        // o título que veio do exercício acompanha a troca; o que o professor escreveu fica
                        if (!titulo.trim() || (catalogo?.exercicios ?? []).some((y) => y.titulo === titulo)) setTitulo(x.titulo);
                      }
                    }}
                  />
                );
              })}
              {filtrados.length === 0 && <p className="tm-vazio-curto">Nada com esse nome.</p>}
            </div>
          )}
          <Erro texto={tentou && !escolheu ? (prova ? 'Escolha ao menos uma questão.' : 'Escolha o exercício.') : ''} />
        </div>
      )}

      <div className="tm-atv-grade">
        <div className="tm-largo">
          <Campo larga rotulo="Título que o aluno vê" value={titulo} onChange={(e) => setTitulo(e.target.value)} maxLength={120} placeholder={prova ? 'Prova 1' : 'O nome do exercício, se ficar vazio'} erro={mostrar(erros.titulo)} />
        </div>
        <div className="tm-data">
          <Campo larga rotulo={prova ? 'Início' : 'Abre em'} type="datetime-local" value={abre} onChange={(e) => setAbre(e.target.value)} erro={mostrar(erros.abre)} ajuda={!prova && !abre ? 'Vazio abre agora.' : undefined} />
        </div>
        <div className="tm-data">
          <Campo larga rotulo={prova ? 'Fim' : 'Prazo'} type="datetime-local" value={prazo} onChange={(e) => setPrazo(e.target.value)} erro={mostrar(erros.prazo)} />
        </div>
        <div>
          <Campo larga rotulo="Nota máxima" inputMode="decimal" value={notaMaxima} onChange={(e) => setNotaMaxima(e.target.value)} erro={mostrar(erros.nota)} />
        </div>
        <div>
          <Campo larga rotulo="Peso na média" inputMode="decimal" value={peso} onChange={(e) => setPeso(e.target.value)} erro={mostrar(erros.peso)} ajuda="0 deixa fora da média." />
        </div>
        {!prova && (
          <div>
            <Campo larga rotulo="Tentativas" type="number" min={0} max={100} value={tentativas} onChange={(e) => setTentativas(e.target.value)} erro={mostrar(erros.tentativas)} ajuda="0 deixa sem limite." />
          </div>
        )}
      </div>

      {!prova && (
        <div className="tm-atv-atraso">
          <Chave ligada={atraso} aoMudar={setAtraso}>
            Aceitar entrega depois do prazo
          </Chave>
          <AnimatePresence initial={false}>
            {atraso && (
              <motion.div className="tm-atv-desconto" initial={{ opacity: 0, x: -8 }} animate={{ opacity: 1, x: 0 }} exit={{ opacity: 0, x: -8 }} transition={{ duration: 0.18 }}>
                <Campo rotulo="Desconto" type="number" min={0} max={100} value={desconto} onChange={(e) => setDesconto(e.target.value)} depois="% da nota" className="tm-atv-pequeno" erro={mostrar(erros.desconto)} />
              </motion.div>
            )}
          </AnimatePresence>
        </div>
      )}
      {prova && !editar && (
        <div className="tm-atv-atraso">
          <Chave ligada={aleatoria} aoMudar={setAleatoria}>
            Questões em ordem diferente para cada aluno
          </Chave>
          <Chave ligada={bloquearColar} aoMudar={setBloquearColar}>
            Bloquear colar código de fora
          </Chave>
        </div>
      )}
      {prova && editar && <p className="tm-dica">As questões, a ordem e o bloqueio de colar mudam na aba Provas do painel da turma.</p>}
      {!prova && !prazo && <p className="tm-dica">Sem prazo, a atividade fica aberta até você apagar.</p>}

      <Erro texto={erro} />
      <div className="tm-linha">
        <Botao type="submit" variante="primario" disabled={estado === 'andando'}>
          <TextoDaAcao estado={estado} certo={editar ? 'Salva' : 'Publicada'}>
            {editar ? 'Salvar' : 'Publicar'}
          </TextoDaAcao>
        </Botao>
        <Botao variante="fantasma" onClick={cancelar}>
          Cancelar
        </Botao>
      </div>
    </form>
  );
}
