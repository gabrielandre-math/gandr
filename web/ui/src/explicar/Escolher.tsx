// Quem explica e como se chama. Aparece uma vez, com uma IA já conectada, e
// volta quando o aluno toca no nome do mascote.
import { useEffect, useRef, useState, type FormEvent } from 'react';
import { Volume2 } from 'lucide-react';
import { useEstado } from '../estado';
import * as c from '../controle';
import type { Quem } from './mascotes/formas';
import type { Mascote } from './mascotes/motor';
import { Firme } from './mascotes/frente';
import { MascoteVivo } from './mascotes/Vivo';
import { arrumarNome, escolhido, MAX_NOME, nomeDe, nomeServe, pessoaDe, TURMA } from './mascotes/turma';
import { falarFrase, pararLeitura } from './voz';

const PERGUNTA = { quem: 'Quem vai explicar?', nome: 'Como ele vai se chamar?' };

export function Escolher({ deLado, dizer, fim, voltar }: { deLado: boolean; /** Na folha, a pergunta fica no alto dela. */ dizer: (pergunta: string) => void; fim: () => void; /** Só quando já havia um escolhido. */ voltar?: () => void }) {
  const pref = useEstado((s) => s.preferencias);
  const [quem, setQuem] = useState<Quem>(() => escolhido(pref) || 'broto');
  const [passo, setPasso] = useState<'quem' | 'nome'>('quem');
  const palco = useRef<Mascote | null>(null);
  const grade = useRef<HTMLDivElement>(null);
  const pessoa = pessoaDe(quem);
  useEffect(() => {
    dizer(PERGUNTA[passo]);
    palco.current?.gesto('cumprimenta');
    return pararLeitura;
  }, [passo]);
  useEffect(() => { grade.current?.querySelector<HTMLElement>('[aria-checked="true"]')?.focus({ preventScroll: true }); }, [passo]);

  const guardar = (q: Quem, nome: string) => {
    pararLeitura();
    const n = arrumarNome(nome), nomes = { ...pref.mascoteNomes };
    if (n && n !== pessoaDe(q).nome) nomes[q] = n; else delete nomes[q];
    c.mudarPreferencias({ mascote: q, mascoteNomes: nomes });
    fim();
  };
  const marcar = (q: Quem) => {
    setQuem(q);
    palco.current?.trocar(q).gesto('cumprimenta');
    grade.current?.querySelector<HTMLElement>(`[data-quem="${q}"]`)?.focus({ preventScroll: true });
  };
  const teclas = (e: React.KeyboardEvent) => {
    const d = { ArrowRight: 1, ArrowLeft: -1, ArrowDown: 5, ArrowUp: -5 }[e.key];
    if (e.key === ' ' || e.key === 'Enter') e.stopPropagation();
    if (!d) return;
    // as setas aqui trocam de mascote, e não de passo
    e.preventDefault();
    e.stopPropagation();
    marcar(TURMA[(TURMA.findIndex((t) => t.id === quem) + d + TURMA.length) % TURMA.length].id);
  };

  if (passo === 'nome') return <Nome {...{ quem, deLado, palco }} inicial={pref.mascoteNomes[quem] ?? ''} voltar={() => setPasso('quem')} pronto={(n) => guardar(quem, n)} />;
  return (
    <section className="escolher" aria-label={PERGUNTA.quem}>
      <div className="escolher-rolo">
        {deLado && (
          <>
            <h3>{PERGUNTA.quem}</h3>
            <p className="explicar-miudo">Cada um explica de um jeito. Dá para trocar depois.</p>
            <Firme /><MascoteVivo quem={quem} alca={palco} className="escolher-palco" folga={1.22} />
          </>
        )}
        <div className="escolher-grade" role="radiogroup" aria-label={PERGUNTA.quem} ref={grade} onKeyDown={teclas}>
          {TURMA.map((t) => (
            <button key={t.id} type="button" role="radio" data-quem={t.id} aria-checked={t.id === quem} tabIndex={t.id === quem ? 0 : -1} aria-label={`${nomeDe(t.id, pref)}. ${t.oQueE}. ${t.resumo}`} onClick={() => marcar(t.id)}>
              <Ladrilho quem={t.id} ativo={t.id === quem} />
              <span>{nomeDe(t.id, pref)}</span>
            </button>
          ))}
        </div>
        <p className="escolher-jeito" aria-live="polite"><strong>{nomeDe(quem, pref)}</strong> {pessoa.resumo}</p>
      </div>
      <div className="escolher-pe">
        <button type="button" id="btPularMascote" className="explicar-botao" onClick={() => (voltar ? voltar() : guardar('broto', ''))}>{voltar ? 'Cancelar' : 'Pular'}</button>
        <button type="button" id="btEscolherMascote" className="explicar-botao forte" onClick={() => setPasso('nome')}>Escolher {nomeDe(quem, pref)}</button>
      </div>
    </section>
  );
}

/** Um da grade: fica quieto, e se mexe quando o mouse passa ou quando é o escolhido. */
function Ladrilho({ quem, ativo }: { quem: Quem; ativo: boolean }) {
  const m = useRef<Mascote | null>(null);
  useEffect(() => { if (ativo) m.current?.gesto('cumprimenta'); }, [ativo]);
  return (
    <span className="escolher-bicho" onPointerEnter={(e) => { if (e.pointerType === 'mouse') m.current?.humor('curioso'); }} onPointerLeave={() => m.current?.humor('parado')}>
      <MascoteVivo quem={quem} alca={m} sombra={false} folga={1.06} />
    </span>
  );
}

function Nome({ quem, deLado, palco, inicial, voltar, pronto }: { quem: Quem; deLado: boolean; palco: React.RefObject<Mascote | null>; inicial: string; voltar: () => void; pronto: (n: string) => void }) {
  const pessoa = pessoaDe(quem);
  const [nome, setNome] = useState(inicial);
  const [semVoz, setSemVoz] = useState('');
  const campo = useRef<HTMLInputElement>(null);
  const serve = nomeServe(nome), atual = arrumarNome(nome) || pessoa.nome;
  useEffect(() => {
    // no telefone, o teclado abrindo sozinho taparia as sugestões
    if (matchMedia('(pointer: fine)').matches) campo.current?.focus({ preventScroll: true });
  }, []);
  const ouvir = async () => {
    palco.current?.humor('falando');
    const r = await falarFrase(`Oi! Pode me chamar de ${atual}.`, pessoa.jeito, palco.current);
    palco.current?.humor('parado');
    setSemVoz(r === 'sem_voz' ? AVISO_SEM_VOZ : r === 'falhou' ? 'A voz deste aparelho não respondeu. Tente de novo.' : '');
  };
  const enviar = (e: FormEvent) => {
    e.preventDefault();
    if (serve) pronto(nome); else { campo.current?.focus(); palco.current?.gesto('confuso'); }
  };
  const aviso = !serve ? 'O nome precisa ter pelo menos uma letra.' : semVoz || (nome.length >= MAX_NOME ? `O nome pode ter até ${MAX_NOME} letras.` : arrumarNome(nome) ? '' : `Se você deixar em branco, o nome fica ${pessoa.nome}.`);
  return (
    <form className="escolher do-nome" onSubmit={enviar} noValidate>
      <div className="escolher-rolo">
        <Firme /><MascoteVivo quem={quem} alca={palco} className="escolher-palco" folga={1.22} />
        {deLado && <h3><label htmlFor="nomeDoMascote">{PERGUNTA.nome}</label></h3>}
        <div className="escolher-nomes" role="group" aria-label="Sugestões de nome">
          {[pessoa.nome, ...pessoa.nomes].map((n) => (
            <button key={n} type="button" className="explicar-botao" aria-pressed={!!arrumarNome(nome) && atual.toLowerCase() === n.toLowerCase()} onClick={() => { setNome(n); setSemVoz(''); palco.current?.gesto('orgulhoso'); }}>{n}</button>
          ))}
        </div>
        <div className="escolher-campo">
          <input ref={campo} id="nomeDoMascote" type="text" aria-label={PERGUNTA.nome} value={nome} maxLength={MAX_NOME} placeholder={pessoa.nome} autoComplete="off" spellCheck={false} aria-invalid={!serve} aria-describedby="nomeDoMascoteAviso" enterKeyHint="done"
            onChange={(e) => { setNome(e.target.value); setSemVoz(''); palco.current?.humor('ouvindo'); palco.current?.olharPara(e.target.getBoundingClientRect()); palco.current?.toque(); }}
            onBlur={() => { palco.current?.humor('parado'); palco.current?.olhar(); }} />
          <button type="button" className="explicar-acao" aria-label="Ouvir o nome" disabled={!serve} onClick={() => void ouvir()}><Volume2 size={19} aria-hidden /></button>
        </div>
        <p id="nomeDoMascoteAviso" className={`explicar-miudo ${serve ? '' : 'ruim'}`} role="status">{aviso}</p>
      </div>
      <div className="escolher-pe">
        <button type="button" className="explicar-botao" data-voltar onClick={voltar}>Voltar</button>
        <button type="submit" id="btGuardarNome" className="explicar-botao forte">Ficar com {atual}</button>
      </div>
    </form>
  );
}

export const AVISO_SEM_VOZ = 'Não achei uma voz em português neste aparelho. Instale uma nas configurações de voz ou de acessibilidade do sistema e abra o Gandr de novo.';
