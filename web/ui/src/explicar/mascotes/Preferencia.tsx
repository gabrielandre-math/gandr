// Quem é o mascote, como se chama e se ele aparece nas telas: dentro das
// Preferências, para valer também sem a ajuda da IA.
import { useRef, useState } from 'react';
import * as c from '../../controle';
import { useEstado } from '../../estado';
import { Campo } from '../../componentes/pecas';
import type { Quem } from './formas';
import { Firme } from './frente';
import type { Mascote } from './motor';
import { arrumarNome, escolhido, MAX_NOME, nomeDe, nomeServe, pessoaDe, TURMA } from './turma';
import { MascoteVivo } from './Vivo';

export default function EscolherMascote() {
  const p = useEstado((s) => s.preferencias);
  const quem = escolhido(p) || 'broto';
  const [nome, setNome] = useState(p.mascoteNomes[quem] ?? '');
  const grade = useRef<HTMLDivElement>(null);
  const escolher = (q: Quem) => {
    c.mudarPreferencias({ mascote: q });
    setNome(p.mascoteNomes[q] ?? '');
    grade.current?.querySelector<HTMLElement>(`[data-quem="${q}"]`)?.focus({ preventScroll: true });
  };
  const chamar = (t: string) => {
    setNome(t);
    if (!nomeServe(t)) return;
    const n = arrumarNome(t), nomes = { ...p.mascoteNomes };
    if (n && n !== pessoaDe(quem).nome) nomes[quem] = n; else delete nomes[quem];
    c.mudarPreferencias({ mascoteNomes: nomes });
  };
  return (
    <>
      <Firme />
      <div className="mascotes-pref" role="radiogroup" aria-label="Mascote" ref={grade}
        onKeyDown={(e) => {
          const d = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[e.key];
          if (!d) return;
          e.preventDefault();
          escolher(TURMA[(TURMA.findIndex((t) => t.id === quem) + d + TURMA.length) % TURMA.length].id);
        }}>
        {TURMA.map((t) => <Um key={t.id} quem={t.id} nome={nomeDe(t.id, p)} oQueE={t.oQueE} ativo={t.id === quem} escolher={() => escolher(t.id)} />)}
      </div>
      <Campo id="prefNomeMascote" rotulo="Nome dele" value={nome} placeholder={pessoaDe(quem).nome} maxLength={MAX_NOME} autoComplete="off" spellCheck={false}
        erro={nomeServe(nome) ? undefined : 'O nome precisa ter pelo menos uma letra.'} ajuda={`Em branco, ele se chama ${pessoaDe(quem).nome}.`} onChange={(e) => chamar(e.target.value)} />
    </>
  );
}

function Um({ quem, nome, oQueE, ativo, escolher }: { quem: Quem; nome: string; oQueE: string; ativo: boolean; escolher: () => void }) {
  const m = useRef<Mascote | null>(null);
  return (
    <button type="button" role="radio" data-quem={quem} aria-checked={ativo} tabIndex={ativo ? 0 : -1} aria-label={`${nome}. ${oQueE}.`}
      onPointerEnter={(e) => { if (e.pointerType === 'mouse') m.current?.humor('curioso').toque(); }} onPointerLeave={() => m.current?.humor('parado')}
      onClick={() => { escolher(); m.current?.gesto('cumprimenta'); }}>
      <span><MascoteVivo quem={quem} alca={m} sombra={false} seguir={false} descansa={2.5} folga={1.06} /></span>
      <span>{nome}</span>
    </button>
  );
}
