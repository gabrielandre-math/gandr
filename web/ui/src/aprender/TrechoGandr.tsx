// Um programa do Aprender: o código realçado, a entrada e a saída esperadas, e três ações em texto
// (Rodar, Abrir no editor, Copiar). Rodar executa aqui mesmo, com a mesma semente dos testes, e diz se
// o resultado bate com o texto. Quando o bloco pede, o diagrama vem logo abaixo.
import { useEffect, useMemo, useRef, useState } from 'react';
import { AnimatePresence, motion } from 'motion/react';
import { Play, Copy, Check, SquareArrowOutUpRight, X } from 'lucide-react';
import type { Trecho } from './conteudo';
import { linhasRealcadas } from './realce';
import { rodar, confere, desenhar, retratoFinal, PRINCIPAL, type Rodada, type Retrato } from './trabalho';
import { DesenhoMemoria } from './Memoria';
import { abrirTrechoNoEditor } from '../controle';
import { copiar } from '../util';
import { fecharAprender } from './estado';

function Codigo({ codigo }: { codigo: string }) {
  const linhas = useMemo(() => linhasRealcadas(codigo), [codigo]);
  return (
    <pre className="ap-codigo" tabIndex={0}>
      <code>
        {linhas.map((l, i) => (
          <span className="ap-linha" key={i} data-n={i + 1}>
            {l.length ? l : '​'}
            {'\n'}
          </span>
        ))}
      </code>
    </pre>
  );
}

const LEGENDA: Record<string, string> = {
  classes: 'Diagrama de classes (UML) deste programa, desenhado pelo Gandr.',
  fluxo: 'Fluxograma desenhado pelo Gandr a partir do código.',
  chamadas: 'Árvore de chamadas desta execução: cada caixa é uma chamada, com o valor que ela devolveu.',
  memoria: 'Memória no fim do programa: as variáveis à esquerda, os objetos à direita. Cada seta é uma referência.',
};

/** Só pede o desenho quando o trecho chega perto da tela. */
function useVisivel<T extends Element>() {
  const ref = useRef<T>(null);
  const [visivel, setVisivel] = useState(typeof IntersectionObserver === 'undefined');
  useEffect(() => {
    if (visivel || !ref.current) return;
    const o = new IntersectionObserver((es) => es.some((e) => e.isIntersecting) && setVisivel(true), { rootMargin: '400px 0px' });
    o.observe(ref.current);
    return () => o.disconnect();
  }, [visivel]);
  return [ref, visivel] as const;
}

function Diagrama({ trecho }: { trecho: Trecho }) {
  const [ref, visivel] = useVisivel<HTMLElement>();
  const [svg, setSvg] = useState('');
  const [retrato, setRetrato] = useState<Retrato | null>(null);
  const [falha, setFalha] = useState('');
  useEffect(() => {
    if (!visivel) return;
    let vivo = true;
    const p = trecho.diagrama === 'memoria' ? retratoFinal(trecho).then((r) => vivo && setRetrato(r)) : desenhar(trecho).then((s) => vivo && setSvg(s));
    p.catch((e) => vivo && setFalha((e as Error).message));
    return () => {
      vivo = false;
    };
  }, [visivel, trecho]);
  const pronto = !!svg || !!retrato;
  return (
    <figure className="ap-diagrama" ref={ref} data-tipo={trecho.diagrama}>
      <div className={`ap-diagrama-tela ${trecho.diagrama === 'memoria' ? '' : 'diagrama-svg'}`} aria-busy={!pronto && !falha}>
        {falha ? (
          <p className="ap-diagrama-falha">Não foi possível desenhar: {falha}</p>
        ) : retrato ? (
          <DesenhoMemoria retrato={retrato} />
        ) : svg ? (
          <motion.div initial={{ opacity: 0 }} animate={{ opacity: 1 }} transition={{ duration: 0.3 }} dangerouslySetInnerHTML={{ __html: svg }} />
        ) : (
          <span className="ap-diagrama-espera">Desenhando...</span>
        )}
      </div>
      <figcaption>{LEGENDA[trecho.diagrama!]}</figcaption>
    </figure>
  );
}

function Resultado({ rotulo, texto, tom }: { rotulo: string; texto: string; tom?: 'erro' }) {
  return (
    <div className={`ap-res ${tom ? `ap-res-${tom}` : ''}`}>
      <span className="ap-res-rotulo">{rotulo}</span>
      <pre className="ap-res-texto">{texto === '' ? <span className="ap-res-vazio">nada</span> : texto}</pre>
    </div>
  );
}

export function TrechoGandr({ trecho, titulo }: { trecho: Trecho; titulo: string }) {
  const [arquivo, setArquivo] = useState(PRINCIPAL);
  const [rodada, setRodada] = useState<Rodada | null>(null);
  const [rodando, setRodando] = useState(false);
  const [falha, setFalha] = useState('');
  const [copiado, setCopiado] = useState(false);
  const arquivos = [{ nome: PRINCIPAL, codigo: trecho.codigo }, ...trecho.modulos];
  const codigo = arquivos.find((a) => a.nome === arquivo)?.codigo ?? trecho.codigo;

  const aoRodar = async () => {
    setRodando(true);
    setFalha('');
    try {
      setRodada(await rodar(trecho));
    } catch (e) {
      setFalha((e as Error).message);
    } finally {
      setRodando(false);
    }
  };
  const aoCopiar = async () => {
    if (await copiar(codigo)) {
      setCopiado(true);
      setTimeout(() => setCopiado(false), 1600);
    } else {
      setFalha('O navegador bloqueou a cópia. Selecione o código e copie com Ctrl+C.');
    }
  };
  const aoAbrir = async () => {
    const abriu = await abrirTrechoNoEditor(titulo, arquivos.map((a) => ({ nome: a.nome, texto: a.codigo })), trecho.entrada ?? '');
    if (abriu) fecharAprender();
  };

  const bate = rodada ? confere(trecho, rodada) : false;
  return (
    <figure className={`ap-trecho ${trecho.erro ? 'ap-trecho-erro' : ''}`} data-trecho={trecho.indice}>
      <div className="ap-trecho-barra">
        <div className="ap-arquivos" role={arquivos.length > 1 ? 'tablist' : undefined}>
          {arquivos.map((a) =>
            arquivos.length > 1 ? (
              <button key={a.nome} type="button" role="tab" aria-selected={a.nome === arquivo} className="ap-arquivo" onClick={() => setArquivo(a.nome)}>
                {a.nome}
              </button>
            ) : (
              <span key={a.nome} className="ap-arquivo ap-arquivo-unico">{a.nome}</span>
            ),
          )}
        </div>
        <div className="ap-acoes">
          <button type="button" className="ap-acao ap-acao-rodar" onClick={aoRodar} disabled={rodando}>
            {rodando ? <span className="giro" aria-hidden /> : <Play size={13} fill="currentColor" aria-hidden />}
            Rodar
          </button>
          <button type="button" className="ap-acao" onClick={aoAbrir}>
            <SquareArrowOutUpRight size={13} aria-hidden />
            Abrir no editor
          </button>
          <button type="button" className="ap-acao" onClick={aoCopiar} aria-label={copiado ? 'Copiado' : 'Copiar o código'}>
            {copiado ? <Check size={13} aria-hidden /> : <Copy size={13} aria-hidden />}
            {copiado ? 'Copiado' : 'Copiar'}
          </button>
        </div>
      </div>
      <Codigo codigo={codigo} />
      <div className="ap-resultados">
        {trecho.entrada !== undefined && <Resultado rotulo="Entrada" texto={trecho.entrada.replace(/\n$/, '')} />}
        <AnimatePresence mode="wait" initial={false}>
          {rodada ? (
            <motion.div key="rodou" className="ap-rodada" initial={{ opacity: 0, y: 4 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0 }} transition={{ duration: 0.2 }}>
              {rodada.falhou ? <Resultado rotulo="Erro" texto={rodada.erros} tom="erro" /> : <Resultado rotulo="Saída" texto={rodada.saida.replace(/\n$/, '')} />}
              {rodada.falhou && rodada.saida && <Resultado rotulo="Saída antes do erro" texto={rodada.saida.replace(/\n$/, '')} />}
              <p className={`ap-confere ${bate ? 'ap-confere-sim' : 'ap-confere-nao'}`} role="status">
                {bate ? <Check size={14} aria-hidden /> : <X size={14} aria-hidden />}
                {bate ? (trecho.erro ? 'O erro é o mesmo do texto.' : 'Igual à saída do texto.') : 'Diferente do texto. Veja abaixo o resultado esperado.'}
                <button type="button" className="ap-limpar" onClick={() => setRodada(null)}>
                  Limpar resultado
                </button>
              </p>
              {!bate && (trecho.erro ? <Resultado rotulo="Esperado" texto={trecho.erroEsperado ?? ''} tom="erro" /> : <Resultado rotulo="Esperado" texto={trecho.saida ?? ''} />)}
            </motion.div>
          ) : (
            <motion.div key="esperado" initial={{ opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0 }} transition={{ duration: 0.15 }}>
              {trecho.erro ? (
                <Resultado rotulo="Erro" texto={trecho.erroEsperado ?? ''} tom="erro" />
              ) : (
                trecho.saida !== undefined && <Resultado rotulo="Saída" texto={trecho.saida} />
              )}
            </motion.div>
          )}
        </AnimatePresence>
        {falha && <p className="ap-confere ap-confere-nao" role="alert">{falha}</p>}
      </div>
      {trecho.diagrama && <Diagrama trecho={trecho} />}
    </figure>
  );
}
