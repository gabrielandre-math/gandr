// A área do aluno na turma: as notas com a média (e o motivo quando o
// professor mudou uma nota à mão), as entregas já feitas, que abrem no teste
// de mesa, e as dicas que o professor mandou.
import { useEffect, useState } from 'react';
import { conta, dataHora, type EntregaComCodigo, type MinhaEntrega, type MinhasNotas } from './api';
import { Erro, Secao } from './comum';
import { linkDoTesteDeMesa } from '../painel/comum';

const nota = (n: number) => n.toLocaleString('pt-BR', { maximumFractionDigits: 2 });

const MOMENTO: Record<MinhasNotas['notas'][number]['momento'], string> = {
  antes: 'Ainda não abriu',
  no_prazo: 'Aberta',
  atrasada: 'Prazo passou',
  encerrada: 'Encerrada',
};

/** Quantas entregas aparecem antes de "Mostrar todas". */
const PRIMEIRAS = 12;

export function AreaDoAluno({ id }: { id: string }) {
  const [d, setD] = useState<MinhasNotas | null>(null);
  const [erro, setErro] = useState('');
  useEffect(() => {
    conta<MinhasNotas>('GET', `turmas/${encodeURIComponent(id)}/minhas`).then(setD, (e: Error) => setErro(e.message));
  }, [id]);
  if (erro) return <p className="pn-erro">{erro}</p>;
  if (!d) return null;
  return (
    <>
      <MinhasNotasDaTurma d={d} />
      <MinhasEntregas id={id} entregas={d.entregas} />
      {d.dicas.length > 0 && (
        <Secao titulo="Dicas do professor" texto="O que o professor mandou sobre os seus exercícios, da mais nova para a mais antiga.">
          <ul className="tm-dicas">
            {d.dicas.map((x) => (
              <li key={x.id}>
                <span className="tm-dica-quando pn-texto-3">
                  {dataHora(x.quando)}, {x.autor}, sobre <span className="tm-mono">{x.exercicio}</span>
                </span>
                <p>{x.texto}</p>
              </li>
            ))}
          </ul>
        </Secao>
      )}
    </>
  );
}

function MinhasNotasDaTurma({ d }: { d: MinhasNotas }) {
  const notas = d.notas;
  return (
    <Secao
      titulo="Minhas notas"
      texto="A média vai de 0 a 10 e cada atividade pesa o que o professor definiu. Atividade sem entrega só conta zero depois que encerra."
      acao={
        <div className="tm-media" aria-live="polite">
          <span>Média</span>
          <strong>{d.media == null ? 'Sem nota' : nota(d.media)}</strong>
        </div>
      }
    >
      {notas.length === 0 ? (
        <p className="tm-vazio-curto">Nenhuma atividade publicada.</p>
      ) : (
        <div className="pn-tabela-rolagem">
          <table className="tm-tabela tm-notas-aluno">
            <thead>
              <tr>
                <th>Atividade</th>
                <th>Nota</th>
                <th>Peso</th>
                <th>Na média</th>
              </tr>
            </thead>
            <tbody>
              {notas.map((n) => (
                <tr key={n.atividade}>
                  <td>
                    <strong className="tm-atv-titulo">{n.titulo}</strong>
                    <span className="tm-atv-sub">
                      {n.tipo === 'prova' ? 'Prova' : 'Exercício'}, {MOMENTO[n.momento].toLowerCase()}
                      {n.prazo ? `, prazo ${dataHora(n.prazo)}` : ''}
                    </span>
                    {n.motivo && (
                      <span className="tm-motivo">
                        O professor mudou a nota{n.calculada != null ? ` de ${nota(n.calculada)}` : ''}: {n.motivo}
                      </span>
                    )}
                  </td>
                  <td>
                    {n.nota != null ? (
                      <>
                        <strong>{nota(n.nota)}</strong> <span className="pn-texto-3">de {nota(n.nota_maxima)}</span>
                      </>
                    ) : (
                      <span className="pn-texto-3">{n.tentativas > 0 ? 'Sem nota' : 'Sem entrega'}</span>
                    )}
                  </td>
                  <td>{n.peso > 0 ? nota(n.peso) : <span className="pn-texto-3">Fora da média</span>}</td>
                  <td className="pn-texto-2">{n.na_media ? (n.nota == null ? 'Conta zero' : 'Conta') : n.peso > 0 ? 'Ainda não' : 'Não'}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </Secao>
  );
}

function MinhasEntregas({ id, entregas }: { id: string; entregas: MinhaEntrega[] }) {
  const [todas, setTodas] = useState(false);
  const [abrindo, setAbrindo] = useState<number | null>(null);
  const [erro, setErro] = useState('');
  const lista = todas ? entregas : entregas.slice(0, PRIMEIRAS);
  const abrir = async (e: MinhaEntrega) => {
    setErro('');
    setAbrindo(e.id);
    try {
      const x = await conta<EntregaComCodigo>('GET', `turmas/${encodeURIComponent(id)}/entregas/${e.id}`);
      const link = await linkDoTesteDeMesa(x.codigo, '', `Entrega de ${e.titulo || e.titulo_do_exercicio}`);
      if (link) window.open(link, '_blank', 'noopener');
      else setErro('O editor não carregou o módulo do link. Recarregue a página e tente de novo.');
    } catch (x) {
      setErro((x as Error).message);
    } finally {
      setAbrindo(null);
    }
  };
  return (
    <Secao titulo="Minhas entregas" texto="Cada envio fica guardado com o código. Abra no teste de mesa para rever o que entregou, passo a passo.">
      <Erro texto={erro} />
      {entregas.length === 0 ? (
        <p className="tm-vazio-curto">Nenhuma entrega ainda.</p>
      ) : (
        <>
          <div className="pn-tabela-rolagem">
            <table className="tm-tabela">
              <thead>
                <tr>
                  <th>Quando</th>
                  <th>Atividade</th>
                  <th>Nota</th>
                  <th aria-label="Abrir" />
                </tr>
              </thead>
              <tbody>
                {lista.map((e) => {
                  const final = e.nota_final ?? e.nota;
                  const maximo = e.nota_maxima ?? e.maximo;
                  return (
                    <tr key={e.id}>
                      <td className="pn-texto-2">{dataHora(e.quando)}</td>
                      <td>
                        <strong className="tm-atv-titulo">{e.titulo || e.titulo_do_exercicio}</strong>
                        {e.resumo && <span className="tm-atv-sub">{e.resumo}</span>}
                      </td>
                      <td>
                        {final != null ? (
                          <>
                            <strong>{nota(final)}</strong>
                            {maximo != null && <span className="pn-texto-3"> de {nota(maximo)}</span>}
                          </>
                        ) : (
                          <span className="pn-texto-3">Sem nota</span>
                        )}
                      </td>
                      <td className="tm-acoes-linha">
                        <button type="button" className="bt bt-fantasma bt-p" disabled={abrindo === e.id} onClick={() => abrir(e)}>
                          {abrindo === e.id ? 'Abrindo...' : 'Abrir no teste de mesa'}
                        </button>
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          </div>
          {entregas.length > PRIMEIRAS && (
            <button type="button" className="bt bt-fantasma bt-p tm-mais" onClick={() => setTodas((t) => !t)}>
              {todas ? 'Mostrar só as mais novas' : `Mostrar todas as ${entregas.length}`}
            </button>
          )}
        </>
      )}
    </Secao>
  );
}
