// O mascote de uma tela: faz o gesto quando aparece de verdade (quem está mais
// embaixo espera a rolagem), fica um pouco por ali e para.
import { useEffect, useRef, useState } from 'react';
import { useEstado } from '../../estado';
import type { PropsAqui } from './Aqui';
import { entrar, novoLugar, sair, useAtras } from './frente';
import { ehGesto, type Gesto, type Humor } from './jeitos';
import type { Mascote } from './motor';
import { escolhido, nomeDe } from './turma';
import { MascoteVivo } from './Vivo';

/** Segundos sem novidade até ele parar de se mexer. */
const DESCANSA = 7;

export default function EmCena({ lado = 96, gesto, humor = 'parado', vez, comNome, className = '' }: PropsAqui) {
  const pref = useEstado((s) => s.preferencias);
  const quem = escolhido(pref) || 'broto';
  const lugar = useRef<HTMLSpanElement>(null);
  const m = useRef<Mascote | null>(null);
  const chegou = useRef(false);
  const [meu] = useState(() => novoLugar());
  const atras = useAtras(meu);
  // está em cena enquanto dá para ver: quem rolou para fora ou está num painel fechado não esconde ninguém
  useEffect(() => {
    if (typeof IntersectionObserver !== 'function') { entrar(meu); return () => sair(meu); }
    const olho = new IntersectionObserver((es) => (es[es.length - 1].isIntersecting ? entrar(meu) : sair(meu)), { threshold: 0.2 });
    olho.observe(lugar.current!);
    return () => { olho.disconnect(); sair(meu); };
  }, [meu]);
  useEffect(() => {
    let t = 0;
    const atuar = async () => {
      const eu = m.current;
      if (eu && !chegou.current) { chegou.current = true; await eu.entrar(); if (m.current !== eu) return; } // na primeira vez, sai de trás da linha do chão
      m.current?.humor(humor as Humor);
      if (gesto && ehGesto(gesto)) m.current?.gesto(gesto as Gesto);
    };
    if (typeof IntersectionObserver !== 'function') return void atuar();
    if (!chegou.current) m.current?.acao('surgir', 0);
    const olho = new IntersectionObserver((es) => {
      if (!es.some((e) => e.isIntersecting)) return;
      olho.disconnect();
      t = window.setTimeout(atuar, 160); // depois que a tela terminou de entrar
    }, { threshold: 0.35 });
    olho.observe(lugar.current!);
    return () => { olho.disconnect(); clearTimeout(t); };
  }, [vez, gesto, humor]);
  const dado = comNome && pref.mascoteNomes[quem] ? nomeDe(quem, pref) : '';
  return (
    <span ref={lugar} className={`mascote-aqui ${atras ? 'atras' : ''} ${className}`} style={{ width: lado }} aria-hidden
      onPointerEnter={(e) => { if (e.pointerType === 'mouse') m.current?.toque(); }}
      onPointerDown={() => m.current?.gesto('cumprimenta')}>
      <span style={{ height: lado }}><MascoteVivo quem={quem} alca={m} seguir={false} descansa={DESCANSA} folga={1.16} /></span>
      {dado && <span className="mascote-aqui-nome">{dado}</span>}
    </span>
  );
}
