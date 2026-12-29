import { cloneElement, Component, useEffect, useRef, type ReactElement, type ReactNode } from 'react';
import { motion } from 'motion/react';
import { CircleAlert, Lightbulb } from 'lucide-react';
import { definir, useEstado, type CaixaDeErro, type Diagnostico } from '../estado';
import * as c from '../controle';
import { GD, type Trecho } from '../legado';
import { BotaoIa } from './RespostaIa';
import { Botao } from '../componentes/ui';
import { MascoteAqui } from '../explicar/mascotes/Aqui';

export function LinkLinha({ linha, coluna, arquivo, children }: { linha: number; coluna?: number; arquivo?: string; children?: ReactNode }) {
  const n = useEstado((s) => s.arquivos.length);
  const rotulo = children ?? (arquivo && n > 1 ? `${arquivo}, linha ${linha}` : `linha ${linha}`);
  return (
    <button type="button" className="link-linha" onClick={() => c.irPara(linha, coluna || 1, undefined, arquivo)}>
      {rotulo}
    </button>
  );
}

export function Vazio({ icone, titulo, children, mascote }: { icone: ReactNode; titulo: string; children?: ReactNode; /** Entra no lugar do ícone. */ mascote?: ReactElement<{ reserva?: ReactNode }> }) {
  const desenho = <span className="vazio-icone" aria-hidden>{icone}</span>;
  return (
    <motion.div className="vazio" initial={{ opacity: 0, y: 8 }} animate={{ opacity: 1, y: 0 }} transition={{ delay: 0.05, type: 'spring', stiffness: 300, damping: 30 }}>
      {mascote ? cloneElement(mascote, { reserva: desenho }) : desenho}
      <strong>{titulo}</strong>
      {children}
    </motion.div>
  );
}

/** As mensagens do Gandr começam em minúscula; sozinhas numa caixa, viram frase. */
export const maiuscula = (t: string) => (/^[a-zà-ú]/.test(t) ? t[0].toUpperCase() + t.slice(1) : t);

/** Texto com `trechos de código` entre crases virando <code>, sem as crases. */
export function ComCodigo({ texto }: { texto: string }) {
  return (
    <>
      {texto.split(/(`[^`]+`)/).map((p, i) => (/^`[^`]+`$/.test(p) ? <code key={i} className="trecho-codigo">{p.slice(1, -1)}</code> : p))}
    </>
  );
}

export function CaixaErro({ caixa }: { caixa: CaixaDeErro }) {
  if (caixa.tipo === 'compilacao') {
    const erros = caixa.erros.filter((d) => d.severidade === 'erro');
    return (
      <motion.div className="caixa-erro" role="alert" initial={{ opacity: 0, y: 8, scale: 0.98 }} animate={{ opacity: 1, y: 0, scale: 1 }} transition={{ type: 'spring', stiffness: 420, damping: 30 }}>
        <div className="titulo-erro">
          <CircleAlert size={15} />
          {caixa.titulo || (erros.length === 1 ? 'O programa tem 1 erro e não foi executado.' : `O programa tem ${erros.length} erros e não foi executado.`)}
        </div>
        <ul className="lista-erros">
          {erros.slice(0, 5).map((d, i) => (
            <li key={i}>
              {d.linha ? <><LinkLinha linha={d.linha} coluna={d.coluna} arquivo={d.arquivo} />: </> : null}
              <ComCodigo texto={d.mensagem} /> <span className="codigo-erro">{d.codigo}</span>
            </li>
          ))}
        </ul>
        {erros[0] && (
          <div className="acoes-erro">
            <BotaoIa id="btIaErro" aoClicar={() => c.explicarErroComIa(erros[0])}>Explicar com IA</BotaoIa>
          </div>
        )}
      </motion.div>
    );
  }
  const e = caixa.erro;
  const d: Diagnostico | undefined = caixa.diagnosticos.find((x) => x.severidade === 'erro' && x.codigo === e.codigo);
  return (
    <motion.div className="caixa-erro com-mascote" role="alert" initial={{ opacity: 0, y: 8, scale: 0.98 }} animate={{ opacity: 1, y: 0, scale: 1 }} transition={{ type: 'spring', stiffness: 420, damping: 30 }}>
      <MascoteAqui lado={64} gesto="surpreso" humor="preocupado" vez={e} />
      <div className="titulo-erro">
        <CircleAlert size={15} />
        <span><ComCodigo texto={caixa.titulo || maiuscula(e.mensagem)} /> {!caixa.titulo && <span className="codigo-erro">{e.codigo}</span>}</span>
      </div>
      {e.linha ? <p>O programa parou na <LinkLinha linha={e.linha} coluna={e.coluna} arquivo={e.arquivo} />.</p> : null}
      {d?.explicacao && <p><ComCodigo texto={maiuscula(d.explicacao)} /></p>}
      {d?.sugestao && <p className="sugestao"><Lightbulb size={13} /> <span>Sugestão: <ComCodigo texto={d.sugestao} /></span></p>}
      {d?.pilha && d.pilha.length > 1 && (
        <p className="pilha-chamadas">
          Chamadas:{' '}
          {d.pilha.map((q, i) => (
            <span key={i}>
              {i > 0 && <span className="sep-pilha"> ← </span>}
              <LinkLinha linha={q.linha} coluna={q.coluna} arquivo={q.arquivo}>
                {q.funcao} ({q.arquivo ? `${q.arquivo}, ` : ''}linha {q.linha})
              </LinkLinha>
            </span>
          ))}
        </p>
      )}
      <div className="acoes-erro">
        <Botao variante="secundario" tamanho="p" onClick={() => c.explicarCodigo(e.codigo)}>O que é este erro?</Botao>
        <BotaoIa id="btIaErro" aoClicar={() => c.explicarErroComIa({ ...e, explicacao: d?.explicacao, sugestao: d?.sugestao })}>Explicar com IA</BotaoIa>
      </div>
    </motion.div>
  );
}

/** Uma figura (desenhar, gráfico ou imagem) feita pelo desenhos.js. */
export function Figura({ trecho }: { trecho: Trecho }) {
  const alvo = useRef<HTMLSpanElement>(null);
  useEffect(() => {
    const el = alvo.current;
    if (!el) return;
    el.textContent = '';
    el.appendChild(GD().elementoDaFigura(document, trecho));
  }, [trecho]);
  return <span ref={alvo} className="figura-saida" />;
}

/** Se um painel quebrar, os outros continuam funcionando. */
export class Protecao extends Component<{ nome: string; children: ReactNode }, { erro: Error | null }> {
  state = { erro: null as Error | null };
  static getDerivedStateFromError(erro: Error) {
    return { erro };
  }
  componentDidCatch(erro: Error) {
    console.error(`painel ${this.props.nome}:`, erro);
  }
  render() {
    if (!this.state.erro) return this.props.children;
    return (
      <div className="rolagem">
        <div className="caixa-erro">
          <div className="titulo-erro">Este painel encontrou um problema e parou.</div>
          <p className="nota">{this.state.erro.message}</p>
          <div className="acoes-erro">
            <Botao tamanho="p" onClick={() => this.setState({ erro: null })}>Tentar de novo</Botao>
            <Botao tamanho="p" variante="fantasma" onClick={() => definir({ dialogo: { tipo: 'problema' } })}>Relatar o problema</Botao>
          </div>
        </div>
      </div>
    );
  }
}
