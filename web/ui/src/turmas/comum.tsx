// Peças comuns das telas de turmas: o tema, o campo de senha, o envio de
// formulário com o erro do servidor e o botão de copiar.
import { useEffect, useState, type FormEvent, type ReactNode } from 'react';
import { AnimatePresence, motion } from 'motion/react';
import { Moon, Sun } from 'lucide-react';

import { copiar } from '../util';
import { conta, infoDoServidor, type InfoDoServidor, type Termos } from './api';

export const SENHA_MINIMA = 8;

/** O que o servidor diz de si (`GET servidor`); `null` enquanto carrega. */
export function useServidor(): InfoDoServidor | null {
  const [s, setS] = useState<InfoDoServidor | null>(null);
  useEffect(() => {
    infoDoServidor().then(setS);
  }, []);
  return s;
}

/** A caixa de aceite dos termos de uso e da política de privacidade, com o
 *  texto dos dois aberto ali mesmo para ler antes de marcar. */
export function AceiteDosTermos({ aceito, mudar }: { aceito: boolean; mudar: (v: boolean) => void }) {
  const [aberto, setAberto] = useState(false);
  const [termos, setTermos] = useState<Termos | null>(null);
  const [erro, setErro] = useState('');
  const abrir = () => {
    setAberto((a) => !a);
    if (!termos) conta<Termos>('GET', 'termos').then(setTermos, (e: Error) => setErro(e.message));
  };
  return (
    <div className="tm-aceite">
      <label className="tm-aceite-linha">
        <input type="checkbox" checked={aceito} onChange={(e) => mudar(e.target.checked)} required />
        <span>Li e aceito os termos de uso e a política de privacidade deste servidor.</span>
      </label>
      <button type="button" className="tm-aceite-ler" aria-expanded={aberto} onClick={abrir}>
        {aberto ? 'Fechar os termos' : 'Ler os termos e a política'}
      </button>
      <AnimatePresence>
        {aberto && (
          <motion.div className="tm-termos" initial={{ opacity: 0, height: 0 }} animate={{ opacity: 1, height: 'auto' }} exit={{ opacity: 0, height: 0 }}>
            {erro ? (
              <p className="pn-erro">{erro}</p>
            ) : !termos ? (
              <p className="pn-texto-3">Carregando...</p>
            ) : (
              <div className="tm-termos-texto" tabIndex={0}>
                <h3>Termos de uso</h3>
                <p>{termos.termos}</p>
                <h3>Política de privacidade</h3>
                <p>{termos.politica}</p>
                <p className="pn-texto-3">
                  Versão {termos.versao}
                  {termos.contato ? `. Dúvidas sobre os seus dados: ${termos.contato}.` : '.'}
                </p>
              </div>
            )}
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  );
}

function trocarTema() {
  const el = document.documentElement;
  const novo = el.dataset.tema === 'escuro' ? 'claro' : 'escuro';
  el.dataset.tema = novo;
  try {
    localStorage.setItem('gandr.tema', novo);
  } catch {
    /* sem armazenamento */
  }
}

export function BotaoTema() {
  const [, setVez] = useState(0);
  const escuro = document.documentElement.dataset.tema === 'escuro';
  return (
    <button
      type="button"
      className="bt bt-fantasma bt-p pn-tema"
      aria-label={escuro ? 'Usar o tema claro' : 'Usar o tema escuro'}
      onClick={() => {
        trocarTema();
        setVez((x) => x + 1);
      }}
    >
      {escuro ? <Sun size={15} /> : <Moon size={15} />}
    </button>
  );
}

export function CampoSenha({ rotulo, valor, mudar, nova, id }: { rotulo: string; valor: string; mudar: (v: string) => void; nova?: boolean; id: string }) {
  const [ver, setVer] = useState(false);
  return (
    <label className="pn-campo" htmlFor={id}>
      <span>{rotulo}</span>
      <span className="tm-senha">
        <input
          id={id}
          type={ver ? 'text' : 'password'}
          value={valor}
          onChange={(e) => mudar(e.target.value)}
          autoComplete={nova ? 'new-password' : 'current-password'}
          minLength={nova ? SENHA_MINIMA : undefined}
          maxLength={256}
          required
        />
        <button type="button" className="tm-ver" onClick={() => setVer((v) => !v)} aria-pressed={ver}>
          {ver ? 'Esconder' : 'Mostrar'}
        </button>
      </span>
    </label>
  );
}

/** Envia o formulário mostrando "indo" e o erro do servidor. */
export function useEnvio() {
  const [indo, setIndo] = useState(false);
  const [erro, setErro] = useState('');
  const enviar = (f: () => Promise<void>) => async (e: FormEvent) => {
    e.preventDefault();
    setIndo(true);
    setErro('');
    try {
      await f();
    } catch (x) {
      setErro((x as Error).message);
    } finally {
      setIndo(false);
    }
  };
  return { indo, erro, setErro, enviar };
}

export function Erro({ texto }: { texto: string }) {
  return (
    <AnimatePresence>
      {texto && (
        <motion.p className="pn-erro tm-erro" role="alert" initial={{ opacity: 0, y: -4 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0 }}>
          {texto}
        </motion.p>
      )}
    </AnimatePresence>
  );
}

/** Copia um texto; o rótulo vira "Copiado" por 2 segundos. */
export function BotaoCopiar({ texto, rotulo = 'Copiar', primario }: { texto: string; rotulo?: string; primario?: boolean }) {
  const [copiado, setCopiado] = useState(false);
  return (
    <button
      type="button"
      className={`bt bt-p${primario ? ' bt-primario' : ''}`}
      onClick={() =>
        void copiar(texto).then((foi) => {
          if (!foi) return;
          setCopiado(true);
          setTimeout(() => setCopiado(false), 2000);
        })
      }
    >
      {copiado ? 'Copiado' : rotulo}
    </button>
  );
}

/** Um bloco da página da turma: título, texto curto, ação à direita. */
export function Secao({ titulo, texto, acao, children }: { titulo: string; texto?: ReactNode; acao?: ReactNode; children: ReactNode }) {
  return (
    <section className="tm-bloco">
      <div className="tm-bloco-cabeca">
        <div>
          <h2 className="tm-h2">{titulo}</h2>
          {texto && <p className="pn-texto-2">{texto}</p>}
        </div>
        {acao}
      </div>
      {children}
    </section>
  );
}
