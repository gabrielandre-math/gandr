// O plano do ChatGPT ou do Claude, visto do navegador: as mesmas linhas do app e um botão que leva o programa
// para lá. O login não pode ser aqui: no ChatGPT, a resposta volta para um endereço do próprio computador, que só
// o app recebe; o Claude só tem login pelos programas da Anthropic. Aparece no Explicar e nas Preferências.
import { useEffect, useMemo, useState } from 'react';
import { AnimatePresence, motion } from 'motion/react';
import { ArrowUpRight, Link2 } from 'lucide-react';
import * as c from '../controle';
import { marcaDoProvedor } from '../marcas/ia';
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

export function PlanoNoApp({ id }: { id: string }) {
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
  const copiarLink = async () => {
    const { link: daWeb } = await c.gerarLink(false, true);
    await c.copiarTexto(daWeb, 'Link copiado. Abra no computador.');
  };
  const grande = link === null && !SEM_APP;
  return (
    <div className="plano-app">
      <ul>
        {PLANOS.map((p) => <Linha key={p.id} {...p} />)}
      </ul>
      {SEM_APP ? (
        <Botao variante="primario" className="plano-app-botao" id={id} icone={<Link2 size={16} />} onClick={() => void copiarLink()}>Copiar link para o computador</Botao>
      ) : (
        <Botao variante="primario" className="plano-app-botao" id={id} icone={<ArrowUpRight size={16} />} disabled={!link}
          onClick={() => { c.chamarApp(link!); setChamou(true); }}>Abrir no app</Botao>
      )}
      <p className="plano-app-nota">{SEM_APP ? 'O login com o seu plano funciona no app de computador. Abra o link lá e escolha Abrir no app.' : 'O login com o seu plano funciona no app de computador.'}</p>
      <AnimatePresence initial={false}>
        {(chamou || grande) && !SEM_APP && (
          <motion.div className="plano-app-saida" role="status" initial={{ opacity: 0, height: 0 }} animate={{ opacity: 1, height: 'auto' }} transition={{ duration: 0.24, ease: [0.22, 1, 0.36, 1] }}>
            <p>{grande ? 'Este projeto é grande demais para ir pelo link. Baixe o projeto e importe no app.' : 'O app não abriu? Instale o Gandr e tente de novo, ou baixe o projeto e importe no app.'}</p>
            <div>
              <Botao variante="secundario" id={`${id}Pagina`} onClick={() => window.open(PAGINA_DO_APP, '_blank', 'noopener')}>Baixar o app</Botao>
              <Botao variante="secundario" id={`${id}Projeto`} onClick={() => c.exportarProjeto('zip')}>Baixar o projeto</Botao>
            </div>
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  );
}
