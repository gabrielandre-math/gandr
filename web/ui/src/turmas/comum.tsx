// Peças comuns das telas de turmas: o tema, o campo de senha, o envio de
// formulário com o erro do servidor, o botão de copiar, o link em meio ao
// texto e a minha foto. Tudo montado com as peças de componentes/ui.
import { useEffect, useState, type FormEvent, type ReactNode } from 'react';
import { AnimatePresence, motion } from 'motion/react';
import { Check, Copy, Eye, EyeOff, Moon, Sun, Trash2 } from 'lucide-react';

import { copiar } from '../util';
import { Botao, BotaoIcone, Campo, Chave, ErroDeCarga, Esqueleto, Marcar, Pessoa, useAcao, useAvisos } from '../componentes/ui';
import { conta, infoDoServidor, type InfoDoServidor, type Termos } from './api';
import { EnviarImagem } from './EnviarImagem';

export const SENHA_MINIMA = 8;
export const MOLA = [0.22, 1, 0.36, 1] as const;

/** O que o servidor diz de si (`GET servidor`); `null` enquanto carrega. */
export function useServidor(): InfoDoServidor | null {
  const [s, setS] = useState<InfoDoServidor | null>(null);
  useEffect(() => {
    infoDoServidor().then(setS);
  }, []);
  return s;
}

/** Um botão com cara de link, para usar no meio de uma frase. */
export function LinkDeTexto({ children, onClick, expandido }: { children: ReactNode; onClick: () => void; expandido?: boolean }) {
  return (
    <button type="button" className="tm-link-texto" onClick={onClick} aria-expanded={expandido}>
      {children}
    </button>
  );
}

/** A caixa de aceite dos termos de uso e da política de privacidade, com o
 *  texto dos dois aberto ali mesmo para ler antes de marcar. */
export function AceiteDosTermos({ aceito, mudar }: { aceito: boolean; mudar: (v: boolean) => void }) {
  const [aberto, setAberto] = useState(false);
  const [termos, setTermos] = useState<Termos | null>(null);
  const [erro, setErro] = useState('');
  const buscar = () => {
    setErro('');
    conta<Termos>('GET', 'termos').then(setTermos, (e: Error) => setErro(e.message));
  };
  const abrir = () => {
    setAberto((a) => !a);
    if (!termos) buscar();
  };
  return (
    <div className="tm-aceite">
      <Marcar marcado={aceito} aoMudar={mudar}>
        Li e aceito os termos de uso e a política de privacidade deste servidor.
      </Marcar>
      <div className="tm-aceite-ler">
        <LinkDeTexto onClick={abrir} expandido={aberto}>
          {aberto ? 'Fechar os termos' : 'Ler os termos e a política'}
        </LinkDeTexto>
      </div>
      <AnimatePresence initial={false}>
        {aberto && (
          <motion.div className="tm-termos" initial={{ opacity: 0, height: 0 }} animate={{ opacity: 1, height: 'auto' }} exit={{ opacity: 0, height: 0 }} transition={{ duration: 0.22, ease: MOLA }}>
            {erro ? (
              <ErroDeCarga mensagem={erro} tentar={buscar} />
            ) : !termos ? (
              <div className="tm-termos-texto">
                <Esqueleto linhas={6} alto={11} />
              </div>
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
    <BotaoIcone
      rotulo={escuro ? 'Usar o tema claro' : 'Usar o tema escuro'}
      className="tm-tema"
      icone={
        <AnimatePresence mode="popLayout" initial={false}>
          <motion.span key={escuro ? 'sol' : 'lua'} className="tm-tema-icone" initial={{ rotate: -90, scale: 0.4, opacity: 0 }} animate={{ rotate: 0, scale: 1, opacity: 1 }} exit={{ rotate: 90, scale: 0.4, opacity: 0 }} transition={{ type: 'spring', stiffness: 520, damping: 28 }}>
            {escuro ? <Sun size={15} /> : <Moon size={15} />}
          </motion.span>
        </AnimatePresence>
      }
      onClick={() => {
        trocarTema();
        setVez((x) => x + 1);
      }}
    />
  );
}

export function CampoSenha({ rotulo, valor, mudar, nova, id, erro, foco, placeholder, ajuda, opcional, autoComplete }: { rotulo: string; valor: string; mudar: (v: string) => void; nova?: boolean; id: string; erro?: string | null; foco?: boolean; placeholder?: string; ajuda?: string; opcional?: boolean; autoComplete?: string }) {
  const [ver, setVer] = useState(false);
  return (
    <Campo
      id={id}
      rotulo={rotulo}
      type={ver ? 'text' : 'password'}
      value={valor}
      onChange={(e) => mudar(e.target.value)}
      autoComplete={autoComplete ?? (nova ? 'new-password' : 'current-password')}
      minLength={nova ? SENHA_MINIMA : undefined}
      maxLength={256}
      required={!opcional}
      placeholder={placeholder}
      autoFocus={foco}
      erro={erro}
      certo={!!nova && valor.length >= SENHA_MINIMA && !erro}
      ajuda={nova && valor.length > 0 && valor.length < SENHA_MINIMA ? `Faltam ${SENHA_MINIMA - valor.length} caracteres.` : ajuda}
      depois={
        <Botao variante="fantasma" tamanho="p" className="tm-ver" icone={ver ? <EyeOff size={14} /> : <Eye size={14} />} onClick={() => setVer((v) => !v)} aria-pressed={ver} aria-controls={id}>
          {ver ? 'Esconder' : 'Mostrar'}
        </Botao>
      }
    />
  );
}

/**
 * Envia o formulário: o botão gira enquanto vai, mostra o certo quando
 * volta, e o erro do servidor fica embaixo. `estado` vai para TextoDaAcao.
 */
export function useEnvio() {
  const acao = useAcao();
  const [erro, setErro] = useState('');
  const enviar = (f: () => Promise<void>) => async (e?: FormEvent) => {
    e?.preventDefault();
    setErro('');
    let falha = '';
    await acao.rodar(async () => {
      try {
        await f();
      } catch (x) {
        falha = (x as Error).message;
        throw x;
      }
    });
    if (falha) setErro(falha);
  };
  return { indo: acao.andando, estado: acao.estado, erro, setErro, enviar };
}

/** O erro do servidor embaixo do formulário; treme quando muda. */
export function Erro({ texto }: { texto: string | null | undefined }) {
  return (
    <AnimatePresence initial={false}>
      {texto && (
        <motion.p key={texto} className="tm-erro" role="alert" initial={{ opacity: 0 }} animate={{ opacity: 1, x: [0, -5, 4, -2, 0] }} exit={{ opacity: 0, transition: { duration: 0.12 } }} transition={{ duration: 0.3 }}>
          {texto}
        </motion.p>
      )}
    </AnimatePresence>
  );
}

/** Copia um texto; o rótulo vira "Copiado" com o sinal de certo por 2 segundos. */
export function BotaoCopiar({ texto, rotulo = 'Copiar', primario, aviso }: { texto: string; rotulo?: string; primario?: boolean; aviso?: string }) {
  const [copiado, setCopiado] = useState(false);
  const avisar = useAvisos();
  return (
    <Botao
      variante={primario ? 'primario' : 'secundario'}
      tamanho="p"
      className={`tm-copiar ${copiado ? 'copiado' : ''}`}
      onClick={() =>
        void copiar(texto).then((foi) => {
          if (!foi) {
            avisar({ texto: 'Não foi possível copiar. Selecione o texto e copie.', tipo: 'erro' });
            return;
          }
          setCopiado(true);
          if (aviso) avisar({ texto: aviso, tipo: 'certo' });
          setTimeout(() => setCopiado(false), 2000);
        })
      }
    >
      <span className="pc-acao">
        <AnimatePresence mode="popLayout" initial={false}>
          <motion.span key={copiado ? 'sim' : 'nao'} className="pc-acao-dentro" initial={{ y: 10, opacity: 0 }} animate={{ y: 0, opacity: 1 }} exit={{ y: -10, opacity: 0 }} transition={{ duration: 0.18, ease: MOLA }}>
            {copiado ? <Check size={14} strokeWidth={2.6} /> : <Copy size={13} />}
            {copiado ? 'Copiado' : rotulo}
          </motion.span>
        </AnimatePresence>
      </span>
    </Botao>
  );
}

/** Um bloco da página da turma: título, texto curto, ação à direita. */
export function Secao({ titulo, texto, acao, children }: { titulo: string; texto?: ReactNode; acao?: ReactNode; children: ReactNode }) {
  return (
    <motion.section className="tm-bloco" initial={{ opacity: 0, y: 8 }} animate={{ opacity: 1, y: 0 }} transition={{ duration: 0.3, ease: MOLA }}>
      <div className="tm-bloco-cabeca">
        <div>
          <h2 className="tm-h2">{titulo}</h2>
          {texto && <p className="pn-texto-2">{texto}</p>}
        </div>
        {acao && <div className="tm-bloco-acao">{acao}</div>}
      </div>
      {children}
    </motion.section>
  );
}

/**
 * A minha foto: grande, com enviar, tirar e a chave dos colegas. Serve à
 * página da conta (Meus dados) e à área do aluno na turma. A foto é opcional;
 * sem ela aparecem as iniciais.
 */
export function MinhaFoto({ nome, chave, foto, colegas, mudou, nota }: { nome: string; chave: number; foto: string | null; colegas: boolean; mudou: (foto: string | null, colegas: boolean) => void; nota?: ReactNode }) {
  const avisar = useAvisos();
  const tirar = useAcao();
  const [chaveIndo, setChaveIndo] = useState(false);
  const mudarColegas = async (ligada: boolean, desfazendo = false) => {
    mudou(foto, ligada);
    setChaveIndo(true);
    try {
      await conta('POST', 'eu/foto/colegas', { ligada });
      if (!desfazendo)
        avisar({
          texto: ligada ? 'Colegas podem ver sua foto' : 'Só os professores veem sua foto',
          tipo: 'certo',
          desfazer: () => void mudarColegas(!ligada, true),
        });
    } catch (e) {
      mudou(foto, !ligada);
      avisar({ texto: (e as Error).message, tipo: 'erro' });
    } finally {
      setChaveIndo(false);
    }
  };
  return (
    <div className="tm-foto">
      <motion.div className="tm-foto-quadro" key={foto ?? 'sem'} initial={{ scale: 0.85, opacity: 0 }} animate={{ scale: 1, opacity: 1 }} transition={{ type: 'spring', stiffness: 420, damping: 26 }}>
        <Pessoa nome={nome} chave={chave} foto={foto} tamanho={84} />
      </motion.div>
      <div className="tm-foto-lado">
        <EnviarImagem
          formato="foto"
          rotulo={foto ? 'Trocar a foto' : 'Escolher uma foto'}
          enviar={async ({ dados }) => {
            const r = await conta<{ endereco: string }>('POST', 'eu/foto', { dados });
            mudou(r.endereco, colegas);
            avisar({ texto: 'Foto salva', tipo: 'certo' });
          }}
        />
        {foto && (
          <Botao
            variante="fantasma"
            tamanho="p"
            className="tm-foto-tirar"
            icone={<Trash2 size={14} />}
            carregando={tirar.andando}
            disabled={tirar.andando}
            onClick={() =>
              void tirar.rodar(async () => {
                await conta('POST', 'eu/foto/apagar', {});
                mudou(null, colegas);
                avisar({ texto: 'Foto removida', tipo: 'certo' });
              })
            }
          >
            Tirar a foto
          </Botao>
        )}
        <Erro texto={tirar.erro} />
        <Chave ligada={colegas} aoMudar={(v) => void mudarColegas(v)} desligada={chaveIndo} nota="Os professores sempre veem. Os colegas só veem se a turma permitir.">
          Colegas podem ver minha foto
        </Chave>
        {nota && <p className="tm-dica">{nota}</p>}
      </div>
    </div>
  );
}
