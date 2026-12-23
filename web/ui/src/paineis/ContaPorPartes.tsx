// A conta da linha que acabou de rodar, pedaço por pedaço, na ordem em que o
// Gandr calculou: `(a + b) / 2` mostra `a + b` com os valores no lugar dos
// nomes e quanto deu, depois a divisão. Os valores vêm da execução gravada,
// não de uma segunda conta: chamadas de função e leituras aparecem como foram.
import { useEffect, useState } from 'react';
import { useEstado } from '../estado';
import * as c from '../controle';

export function ContaPorPartes() {
  const rastro = useEstado((s) => s.rastro);
  const passo = useEstado((s) => s.passo);
  const [contas, setContas] = useState<c.ContaDaLinha[]>([]);

  useEffect(() => {
    let vivo = true;
    // quem anda depressa pelos passos não pede a conta de cada um
    const t = setTimeout(() => void c.contasDoPasso(passo).then((r) => vivo && setContas(r)), 60);
    return () => {
      vivo = false;
      clearTimeout(t);
    };
  }, [rastro?.id, passo]);

  if (!contas.length) return null;
  return (
    <section className="conta-partes" id="mConta" aria-label="Conta por partes">
      <h3>Conta por partes</h3>
      {contas.map((conta) => (
        <table key={`${conta.arquivo}:${conta.linha}`}>
          <caption>
            linha {conta.linha}
            {conta.arquivo && conta.arquivo !== rastroArquivo() ? ` de ${conta.arquivo}` : ''}
          </caption>
          <tbody>
            {conta.partes.map((p, i) => (
              <tr key={i}>
                <th>{p.texto}</th>
                <td className="conta-com">{p.com ?? ''}</td>
                <td className="conta-valor">{p.valor}</td>
              </tr>
            ))}
          </tbody>
        </table>
      ))}
    </section>
  );
}

const rastroArquivo = () => useEstado.getState().ativo;
