// As atividades da turma. O professor publica um exercício com prazo, nota e
// tentativas, ou uma prova com questões do banco da turma; o aluno vê o que
// tem para fazer, quanto tempo resta e a nota que já tirou, e abre no editor.
import { useEffect, useMemo, useState } from 'react';
import { AnimatePresence, motion } from 'motion/react';
import { dataHora, type Atividade, type Catalogo, type ChamarTurma, type DetalhesDaTurma } from './api';
import { Erro, Secao, useEnvio } from './comum';
import { Interruptor, Segmentos } from '../painel/comum';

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
  return a.titulo_do_exercicio && a.titulo_do_exercicio !== a.titulo ? `Exercício ${a.titulo_do_exercicio}` : 'Exercício';
}

// ----- aluno ---------------------------------------------------------------------------------

export function AtividadesDoAluno({ t }: { t: DetalhesDaTurma }) {
  const atividades = t.atividades ?? [];
  return (
    <Secao titulo="Atividades" texto="Abra a atividade no editor, escreva o código e entregue. A nota sai na hora, pelos testes do professor.">
      {atividades.length === 0 ? (
        <p className="tm-vazio-curto">Nenhuma atividade publicada.</p>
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
              {atividades.map((a) => {
                const s = a.situacao;
                const fechada = a.momento === 'antes' || a.momento === 'encerrada' || (a.tipo === 'prova' && !!s?.terminou);
                return (
                  <tr key={a.id}>
                    <td>
                      <strong className="tm-atv-titulo">{a.titulo}</strong>
                      <span className="tm-atv-sub">{oQue(a)}</span>
                    </td>
                    <td className="pn-texto-2">{a.tipo === 'prova' && s?.terminou ? 'Prova entregue' : situacaoDaAtividade(a)}</td>
                    <td>
                      {a.tipo === 'prova'
                        ? 'Uma'
                        : a.tentativas === 0
                          ? `${s?.tentativas ?? 0}, sem limite`
                          : `${s?.tentativas ?? 0} de ${a.tentativas}`}
                    </td>
                    <td>
                      {s?.nota != null ? (
                        <>
                          <strong>{nota(s.nota)}</strong> <span className="pn-texto-3">de {nota(a.nota_maxima)}</span>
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
                          Abrir
                        </a>
                      )}
                    </td>
                  </tr>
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
  const [apagando, setApagando] = useState<number | null>(null);
  const [erro, setErro] = useState('');
  const apagar = (a: Atividade) =>
    chamar('POST', `atividades/${a.id}/apagar`, {}).then(
      () => {
        setApagando(null);
        recarregar();
      },
      (e: Error) => setErro(e.message),
    );
  return (
    <Secao
      titulo="Atividades"
      texto="Exercício com prazo, nota e tentativas, ou prova com questões do banco da turma. O aluno abre no editor e a nota sai pelos testes ocultos."
      acao={
        <div className="tm-linha">
          {linkDoPainel && (
            <a className="bt bt-p bt-fantasma" href={linkDoPainel}>
              Painel da turma
            </a>
          )}
          {!arquivada && editando === null && (
            <button type="button" className="bt bt-p bt-primario" onClick={() => setEditando('nova')}>
              Nova atividade
            </button>
          )}
        </div>
      }
    >
      <AnimatePresence initial={false}>
        {editando !== null && (
          <motion.div key="form" initial={{ opacity: 0, height: 0 }} animate={{ opacity: 1, height: 'auto' }} exit={{ opacity: 0, height: 0 }} className="tm-secao">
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
      <Erro texto={erro} />
      {atividades.length === 0 ? (
        <p className="tm-vazio-curto">Nenhuma atividade publicada.</p>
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
              {atividades.map((a) => (
                <tr key={a.id}>
                  <td>
                    <strong className="tm-atv-titulo">{a.titulo}</strong>
                    <span className="tm-atv-sub">{oQue(a)}</span>
                  </td>
                  <td className="pn-texto-2">{situacaoDaAtividade(a)}</td>
                  <td>
                    {nota(a.nota_maxima)} <span className="pn-texto-3 tm-peso">{textoDoPeso(a.peso ?? 1)}</span>
                  </td>
                  <td>{a.tipo === 'prova' ? 'Uma' : a.tentativas === 0 ? 'Sem limite' : a.tentativas}</td>
                  <td className="tm-acoes-linha">
                    {apagando === a.id ? (
                      <>
                        <button type="button" className="bt bt-perigo bt-p" onClick={() => apagar(a)}>
                          Apagar com as entregas
                        </button>
                        <button type="button" className="bt bt-fantasma bt-p" onClick={() => setApagando(null)}>
                          Cancelar
                        </button>
                      </>
                    ) : (
                      <>
                        <a className="bt bt-fantasma bt-p" href={enderecoNoEditor(a)} title="Abre como o aluno vê; o que você entregar não conta nota">
                          Abrir como aluno
                        </a>
                        {!arquivada && (
                          <>
                            <button type="button" className="bt bt-fantasma bt-p" onClick={() => setEditando(a)}>
                              Editar
                            </button>
                            <button type="button" className="bt bt-fantasma bt-p" onClick={() => setApagando(a.id)}>
                              Apagar
                            </button>
                          </>
                        )}
                      </>
                    )}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </Secao>
  );
}

type Tipo = 'exercicio' | 'prova';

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
  const [notaMaxima, setNotaMaxima] = useState(String(atividade?.nota_maxima ?? 10));
  const [peso, setPeso] = useState(String(atividade?.peso ?? 1).replace('.', ','));
  const [tentativas, setTentativas] = useState(String(atividade?.tentativas ?? 0));
  const [atraso, setAtraso] = useState(atividade?.aceita_atraso ?? false);
  const [desconto, setDesconto] = useState(String(atividade?.desconto ?? 20));
  const [aleatoria, setAleatoria] = useState(true);
  const [bloquearColar, setBloquearColar] = useState(true);
  const [erroCatalogo, setErroCatalogo] = useState('');
  const { indo, erro, enviar } = useEnvio();

  useEffect(() => {
    if (editar) return;
    chamar<Catalogo>('GET', 'catalogo').then(setCatalogo, (e: Error) => setErroCatalogo(e.message));
  }, [chamar, editar]);

  const filtrados = useMemo(() => {
    const termo = busca.trim().toLowerCase();
    const lista = catalogo?.exercicios ?? [];
    return termo ? lista.filter((x) => x.titulo.toLowerCase().includes(termo) || x.id.toLowerCase().includes(termo)) : lista;
  }, [catalogo, busca]);

  const prova = tipo === 'prova';
  const salvar = async () => {
    const comum = {
      titulo: titulo.trim(),
      nota_maxima: Number(notaMaxima.replace(',', '.')),
      peso: Number(peso.replace(',', '.')),
    };
    const corpo = prova
      ? { ...comum, tipo, inicio: doCampo(abre), fim: doCampo(prazo), ...(editar ? {} : { questoes, aleatoria, bloquear_colar: bloquearColar }) }
      : {
          ...comum,
          tipo,
          ...(editar ? {} : { exercicio }),
          abre: doCampo(abre),
          prazo: doCampo(prazo),
          tentativas: Number(tentativas) || 0,
          aceita_atraso: atraso,
          desconto: atraso ? Number(desconto) || 0 : 0,
        };
    await chamar('POST', editar ? `atividades/${atividade.id}/editar` : 'atividades', corpo);
    pronto();
  };

  const podeSalvar = editar || (prova ? questoes.length > 0 && titulo.trim() !== '' && !!abre && !!prazo : exercicio !== '');

  return (
    <form className="tm-atv-form" onSubmit={enviar(salvar)}>
      <div className="tm-atv-form-cabeca">
        <strong>{editar ? `Editar ${atividade.titulo}` : 'Nova atividade'}</strong>
        {!editar && (
          <Segmentos<Tipo>
            rotulo="Tipo de atividade"
            valor={tipo}
            mudar={(t) => {
              setTipo(t);
              if ((catalogo?.exercicios ?? []).some((y) => y.titulo === titulo)) setTitulo('');
            }}
            opcoes={[
              { valor: 'exercicio', rotulo: 'Exercício' },
              { valor: 'prova', rotulo: 'Prova' },
            ]}
          />
        )}
      </div>

      {!editar && (
        <div className="tm-atv-escolha">
          <label className="pn-campo">
            <span>{prova ? `Questões da prova, ${questoes.length} ${questoes.length === 1 ? 'escolhida' : 'escolhidas'}` : 'Exercício'}</span>
            <input type="search" placeholder="Buscar pelo nome" value={busca} onChange={(e) => setBusca(e.target.value)} />
          </label>
          {erroCatalogo ? (
            <p className="pn-erro">{erroCatalogo}</p>
          ) : !catalogo ? (
            <p className="pn-texto-3">Carregando os exercícios...</p>
          ) : catalogo.exercicios.length === 0 ? (
            <p className="tm-vazio-curto">
              Nenhum exercício no banco. Crie um no painel da turma ou ponha os arquivos em <span className="tm-mono">{catalogo.pasta}</span>.
            </p>
          ) : (
            <ul className="tm-atv-lista" role={prova ? 'group' : 'radiogroup'} aria-label={prova ? 'Questões' : 'Exercício'}>
              {filtrados.map((x) => {
                const marcado = prova ? questoes.includes(x.id) : exercicio === x.id;
                return (
                  <li key={x.id}>
                    <label className={marcado ? 'marcado' : ''}>
                      <input
                        type={prova ? 'checkbox' : 'radio'}
                        name="exercicio"
                        checked={marcado}
                        onChange={() => {
                          if (prova) setQuestoes((q) => (q.includes(x.id) ? q.filter((y) => y !== x.id) : [...q, x.id]));
                          else {
                            setExercicio(x.id);
                            // o título que veio do exercício acompanha a troca; o que o professor escreveu fica
                            if (!titulo.trim() || (catalogo?.exercicios ?? []).some((y) => y.titulo === titulo)) setTitulo(x.titulo);
                          }
                        }}
                      />
                      <span>{x.titulo}</span>
                      <span className="tm-mono pn-texto-3">{x.da_turma ? `${x.id}, desta turma` : x.id}</span>
                    </label>
                  </li>
                );
              })}
              {filtrados.length === 0 && <li className="tm-vazio-curto">Nada com esse nome.</li>}
            </ul>
          )}
        </div>
      )}

      <div className="tm-atv-grade">
        <label className="pn-campo tm-largo">
          <span>Título que o aluno vê</span>
          <input value={titulo} onChange={(e) => setTitulo(e.target.value)} maxLength={120} required={prova} placeholder={prova ? 'Prova 1' : 'O nome do exercício, se ficar vazio'} />
        </label>
        <label className="pn-campo tm-data">
          <span>{prova ? 'Início' : 'Abre em'}</span>
          <input type="datetime-local" value={abre} onChange={(e) => setAbre(e.target.value)} required={prova} />
        </label>
        <label className="pn-campo tm-data">
          <span>{prova ? 'Fim' : 'Prazo'}</span>
          <input type="datetime-local" value={prazo} onChange={(e) => setPrazo(e.target.value)} required={prova} />
        </label>
        <label className="pn-campo">
          <span>Nota máxima</span>
          <input inputMode="decimal" value={notaMaxima} onChange={(e) => setNotaMaxima(e.target.value)} required />
        </label>
        <label className="pn-campo">
          <span>Peso na média, 0 deixa fora</span>
          <input inputMode="decimal" value={peso} onChange={(e) => setPeso(e.target.value)} required />
        </label>
        {!prova && (
          <label className="pn-campo">
            <span>Tentativas, 0 sem limite</span>
            <input type="number" min={0} max={100} value={tentativas} onChange={(e) => setTentativas(e.target.value)} />
          </label>
        )}
      </div>

      {!prova && (
        <div className="tm-atv-atraso">
          <Interruptor ligado={atraso} mudar={setAtraso}>
            Aceitar entrega depois do prazo
          </Interruptor>
          {atraso && (
            <label className="pn-campo pn-campo-linha">
              <span>Desconto</span>
              <input type="number" min={0} max={100} value={desconto} onChange={(e) => setDesconto(e.target.value)} className="tm-atv-pequeno" />
              <span className="pn-texto-3">% da nota</span>
            </label>
          )}
        </div>
      )}
      {prova && !editar && (
        <div className="tm-atv-atraso">
          <Interruptor ligado={aleatoria} mudar={setAleatoria}>
            Questões em ordem diferente para cada aluno
          </Interruptor>
          <Interruptor ligado={bloquearColar} mudar={setBloquearColar}>
            Bloquear colar código de fora
          </Interruptor>
        </div>
      )}
      {prova && editar && <p className="tm-dica">As questões, a ordem e o bloqueio de colar mudam na aba Provas do painel da turma.</p>}
      {!prova && !prazo && <p className="tm-dica">Sem prazo, a atividade fica aberta até você apagar.</p>}

      <Erro texto={erro} />
      <div className="tm-linha">
        <button type="submit" className="bt bt-primario" disabled={indo || !podeSalvar}>
          {indo ? 'Salvando...' : editar ? 'Salvar' : 'Publicar'}
        </button>
        <button type="button" className="bt bt-fantasma" onClick={cancelar}>
          Cancelar
        </button>
      </div>
    </form>
  );
}
