// O texto de uma mensagem (blocos de parágrafo, lista e código), lido na
// tela. Os campos viram o valor de quem lê; sem valor, o texto de reserva; na
// prévia do professor, o nome do campo marcado.
import type { Bloco, Pedaco } from './avisos';
import { nomeDoCampo } from './avisos';

function Pedacos({ l, campos, marcar }: { l: Pedaco[]; campos?: Record<string, string>; marcar?: boolean }) {
  return (
    <>
      {l.map((p, i) => {
        if (p.t === 'link')
          return (
            <a key={i} href={p.href} target="_blank" rel="noopener noreferrer">
              {p.v || p.href}
            </a>
          );
        if (p.t === 'campo') {
          const v = campos?.[p.nome];
          if (p.nome === 'link' && v)
            return (
              <a key={i} href={v} target="_blank" rel="noopener noreferrer">
                Abrir a atividade
              </a>
            );
          if (v) return <span key={i}>{v}</span>;
          if (marcar) return <span key={i} className="cp-campo">{nomeDoCampo(p.nome)}</span>;
          return <span key={i}>{p.reserva}</span>;
        }
        let x: React.ReactNode = p.v;
        if (p.b) x = <strong>{x}</strong>;
        if (p.i) x = <em>{x}</em>;
        return <span key={i}>{x}</span>;
      })}
    </>
  );
}

export function CorpoLido({ corpo, campos, marcar }: { corpo: Bloco[]; campos?: Record<string, string>; marcar?: boolean }) {
  return (
    <div className="cp-corpo">
      {corpo.map((b, i) =>
        b.t === 'lista' ? (
          <ul key={i}>
            {b.itens.map((it, j) => (
              <li key={j}>
                <Pedacos l={it} campos={campos} marcar={marcar} />
              </li>
            ))}
          </ul>
        ) : b.t === 'codigo' ? (
          <pre key={i} className="cp-codigo">
            {b.texto}
          </pre>
        ) : (
          <p key={i}>
            <Pedacos l={b.c} campos={campos} marcar={marcar} />
          </p>
        ),
      )}
    </div>
  );
}
