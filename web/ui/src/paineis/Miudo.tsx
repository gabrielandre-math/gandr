// Um valor dentro de outro: uma casa ou, se for uma coleção pequena, as casas dela.
import { ehRef, type Montao, type Valor } from './usosDaGrade';
import { cabeInteira, emCasa } from './valores';

/** Um valor numa casa; a coleção pequena abre em casas menores no lugar dele. */
export function Miudo({ v, montao, marca = '' }: { v: Valor; montao: Montao; marca?: string }) {
  const o = cabeInteira(v, montao);
  if (!o) {
    const t = emCasa(v, montao);
    const nulo = !ehRef(v) && (!v || v.tipo === 'nulo');
    return <span className={`casa ${marca} ${nulo ? 'nula' : ''}`} title={t}>{t}</span>;
  }
  if (o.itens)
    return (
      <span className="miudos">
        {o.itens.map((x: Valor, i: number) => (
          <span key={i} className={`casa ${marca}`}>{emCasa(x, montao)}</span>
        ))}
      </span>
    );
  return (
    <span className="miudos">
      {o.entradas.map(([k, x]: [Valor, Valor], i: number) => (
        <span key={i} className="miudo-par">
          <span className={`casa chave ${marca}`}>{emCasa(k, montao)}</span>
          <span className={`casa ${marca}`}>{emCasa(x, montao)}</span>
        </span>
      ))}
    </span>
  );
}
