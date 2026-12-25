// O plano do ChatGPT ou do Claude, visto do navegador. O login não pode ser nesta página: no ChatGPT, a resposta volta
// para um endereço do próprio computador; o Claude só tem login pelos programas da Anthropic. Quem faz isso é o Gandr
// aberto no computador, e o botão Conectar liga a página a ele (ponte.ts). Onde isso não dá, resta abrir o programa no
// app. Aparece no Explicar e nas Preferências, até a ligação ficar pronta.
import { useEffect, useMemo, useState, type ReactNode } from 'react';
import { AnimatePresence, motion } from 'motion/react';
import { ArrowUpRight, Link2, Plug } from 'lucide-react';
import * as c from '../controle';
import { conectarAoGandr } from '../ia';
import { marcaDoProvedor } from '../marcas/ia';
import { pararDeLigar, SEM_PONTE, usePonte, type EstadoDaPonte } from '../ponte';
import { Botao } from './ui';

export const PAGINA_DO_APP = 'https://github.com/gabrielandre-math/gandr/releases';

const PLANOS = [
  { id: 'chatgpt', nome: 'Plano do ChatGPT', nota: 'Para quem assina o Plus ou o Pro' },
  { id: 'claude-plano', nome: 'Plano do Claude', nota: 'Usa o Claude Code do seu computador' },
];

/** Telefone ou tablet, onde o app do Gandr não existe. */
const SEM_APP = /Android|iPhone|iPad|iPod/.test(navigator.userAgent) || (navigator.platform === 'MacIntel' && navigator.maxTouchPoints > 1);

function Linha({ id, nome, nota }: (typeof PLANOS)[number]) {
  const html = useMemo(() => marcaDoProvedor(id), [id]);
  return (
    <li>
      <span className="marca-ia" data-provedor={id} dangerouslySetInnerHTML={{ __html: html }} />
      <span>
        <strong>{nome}</strong>
        <small>{nota}</small>
      </span>
    </li>
  );
}

const RECADOS: Partial<Record<EstadoDaPonte, string>> = {
  procurando: 'Se o navegador perguntar, permita o acesso a este computador.',
  fechado: 'O Gandr não está aberto neste computador. Abra o app e tente de novo.',
  bloqueado: 'O navegador bloqueou o acesso a este computador. Libere nas permissões do site, ao lado do endereço, e tente de novo.',
  recusado: 'O pedido foi recusado na janela do Gandr.',
  prova: 'O Gandr está no modo prova, com a IA desligada.',
};

const DE_PARADA = 'O login é feito pelo Gandr aberto neste computador. Esta página não recebe a sua senha.';

function Recado({ chave, erro, children }: { chave: string; erro?: boolean; children: ReactNode }) {
  return (
    <motion.p key={chave} className={`plano-app-nota ${erro ? 'com-erro' : ''}`} role="status" initial={{ opacity: 0, y: -4 }} animate={{ opacity: 1, y: 0 }} transition={{ duration: 0.2, ease: [0.22, 1, 0.36, 1] }}>
      {children}
    </motion.p>
  );
}

export function PlanoNoApp({ id }: { id: string }) {
  const { estado, codigo } = usePonte();
  // `undefined` enquanto prepara; `null` quando o projeto não cabe num link
  const [link, setLink] = useState<string | null | undefined>(undefined);
  const [chamou, setChamou] = useState(false);
  useEffect(() => {
    let vale = true;
    // pronto antes do clique: alguns navegadores só chamam outro programa na hora do clique
    c.linkDoApp().then((l) => vale && setLink(l), () => vale && setLink(null));
    return () => {
      vale = false;
    };
  }, []);
  // fechar a tela no meio da pergunta desiste dela
  useEffect(() => () => {
    if (usePonte.getState().estado === 'perguntando') pararDeLigar();
  }, []);
  const copiarLink = async () => {
    const { link: daWeb } = await c.gerarLink(false, true);
    await c.copiarTexto(daWeb, 'Link copiado. Abra no computador.');
  };
  const chamar = () => {
    c.chamarApp(link!);
    setChamou(true);
  };
  const falhou = estado === 'fechado' || estado === 'bloqueado' || estado === 'recusado' || estado === 'prova';
  return (
    <div className="plano-app" data-estado={estado}>
      <ul>
        {PLANOS.map((p) => <Linha key={p.id} {...p} />)}
      </ul>
      {SEM_APP ? (
        <>
          <Botao variante="primario" className="plano-app-botao" id={id} icone={<Link2 size={16} />} onClick={() => void copiarLink()}>Copiar link para o computador</Botao>
          <p className="plano-app-nota">O login com o seu plano funciona no computador. Abra o link lá e escolha Conectar.</p>
        </>
      ) : SEM_PONTE ? (
        <>
          <Botao variante="primario" className="plano-app-botao" id={id} icone={<ArrowUpRight size={16} />} disabled={!link} onClick={chamar}>Abrir no app</Botao>
          <p className="plano-app-nota">O Safari não deixa esta página falar com o Gandr. Para usar o seu plano aqui, abra o editor no Chrome, no Edge ou no Firefox.</p>
        </>
      ) : estado === 'perguntando' ? (
        <motion.div className="plano-app-codigo" role="status" initial={{ opacity: 0, scale: 0.98 }} animate={{ opacity: 1, scale: 1 }} transition={{ duration: 0.24, ease: [0.22, 1, 0.36, 1] }}>
          <p>Na janela do Gandr, confira o código e clique em <strong>Permitir</strong>.</p>
          <output aria-label={`Código ${codigo.split('').join(' ')}`}>{codigo}</output>
          <Botao variante="secundario" id={`${id}Cancelar`} onClick={pararDeLigar}>Cancelar</Botao>
        </motion.div>
      ) : (
        <>
          <Botao variante="primario" className="plano-app-botao" id={`${id}Conectar`} icone={<Plug size={16} />} carregando={estado === 'procurando'} disabled={estado === 'procurando'} onClick={() => void conectarAoGandr()}>
            {estado === 'procurando' ? 'Procurando o Gandr' : falhou ? 'Tentar de novo' : 'Conectar'}
          </Botao>
          <Recado chave={estado} erro={falhou}>{RECADOS[estado] ?? DE_PARADA}</Recado>
          <Botao variante="fantasma" className="plano-app-outro" id={id} icone={<ArrowUpRight size={15} />} disabled={!link} onClick={chamar}>Abrir este programa no app</Botao>
        </>
      )}
      <AnimatePresence initial={false}>
        {(chamou || link === null || estado === 'fechado') && !SEM_APP && estado !== 'perguntando' && (
          <motion.div className="plano-app-saida" initial={{ opacity: 0, height: 0 }} animate={{ opacity: 1, height: 'auto' }} transition={{ duration: 0.24, ease: [0.22, 1, 0.36, 1] }}>
            <p>{link === null ? 'Este projeto é grande demais para ir pelo link. Baixe o projeto e importe no app.' : chamou ? 'O app não abriu? Instale o Gandr e tente de novo, ou baixe o projeto e importe no app.' : 'Ainda não tem o Gandr no computador?'}</p>
            <div>
              <Botao variante="secundario" id={`${id}Pagina`} onClick={() => window.open(PAGINA_DO_APP, '_blank', 'noopener')}>Baixar o app</Botao>
              {(chamou || link === null) && <Botao variante="secundario" id={`${id}Projeto`} onClick={() => c.exportarProjeto('zip')}>Baixar o projeto</Botao>}
            </div>
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  );
}
