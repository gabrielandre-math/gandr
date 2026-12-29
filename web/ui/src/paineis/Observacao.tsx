// Observação do passo a passo: expressões que o aluno escolhe (como as do
// depurador de uma IDE), com o valor no passo atual, e as mensagens dos
// pontos de registro (paradas com mensagem, que escrevem e não param).
import { useEffect, useState } from 'react';
import { useEstado } from '../estado';
import * as c from '../controle';

type Valor = { expressao: string; valor?: string; erro?: string };

export function Observacao() {
  const rastro = useEstado((s) => s.rastro);
  const passo = useEstado((s) => s.passo);
  const lista = useEstado((s) => s.observar);
  const registros = useEstado((s) => s.registros);
  const [valores, setValores] = useState<Valor[]>([]);
  const [nova, setNova] = useState('');

  useEffect(() => {
    let vivo = true;
    if (!lista.length) setValores([]);
    else void c.avaliarNoPasso(lista).then((v) => vivo && v && setValores(v));
    return () => {
      vivo = false;
    };
  }, [rastro?.id, passo, lista]);

  if (!rastro) return null;
  const ate = registros.filter((r) => r.passo <= passo);
  const adicionar = (e: React.FormEvent) => {
    e.preventDefault();
    const t = nova.trim();
    if (t) c.mudarObservar([...lista.filter((x) => x !== t), t]);
    setNova('');
  };

  return (
    <section className="observacao" id="mObservacao" aria-label="Observação">
      <h3 className="titulo-memoria">Observar</h3>
      {lista.length > 0 && (
        <table className="observacao-lista">
          <tbody>
            {lista.map((e) => {
              const v = valores.find((x) => x.expressao === e);
              return (
                <tr key={e}>
                  <th>{e}</th>
                  <td className={v?.erro ? 'erro' : ''} title={v?.erro || v?.valor || ''}>
                    {v ? (v.erro ?? v.valor) : ''}
                  </td>
                  <td className="observacao-tirar">
                    <button type="button" onClick={() => c.mudarObservar(lista.filter((x) => x !== e))} aria-label={`Parar de observar ${e}`}>
                      Tirar
                    </button>
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      )}
      <form onSubmit={adicionar} className="observacao-nova">
        <input
          value={nova}
          onChange={(e) => setNova(e.target.value)}
          placeholder="Expressão, como total / n ou v[i]"
          spellCheck={false}
          autoCapitalize="off"
          aria-label="Expressão para observar"
          id="mObservarNova"
        />
      </form>
      {ate.length > 0 && (
        <>
          <h3 className="titulo-memoria">Registros</h3>
          <ol className="observacao-registros" id="mRegistros">
            {ate.slice(-200).map((r) => (
              <li key={`${r.passo}:${r.texto}`}>
                <button type="button" onClick={() => c.irParaPasso(r.passo)} title="Ir para este passo">
                  passo {r.passo + 1}
                </button>
                <span>{r.texto}</span>
              </li>
            ))}
          </ol>
        </>
      )}
    </section>
  );
}
