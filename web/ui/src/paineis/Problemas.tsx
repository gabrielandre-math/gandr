import { motion, AnimatePresence } from 'motion/react';
import { CircleAlert, TriangleAlert, Info, Check, X } from 'lucide-react';
import { useEstado, definir, type Diagnostico } from '../estado';
import * as c from '../controle';
import { ComCodigo, Vazio } from './comum';
import { BotaoIa, RespostaIa } from './RespostaIa';
import { Botao, BotaoIcone } from '../componentes/ui';

const ICONE = { erro: CircleAlert, aviso: TriangleAlert, dica: Info };

export function Problemas() {
  const ds = useEstado((s) => s.diagnosticos);
  const ativo = useEstado((s) => s.ativo);
  const explicacao = useEstado((s) => s.explicacao);
  const doAtivo = (d: Diagnostico) => !d.arquivo || d.arquivo === ativo;
  const todos = ds
    .slice()
    .sort((a, b) => Number(!doAtivo(a)) - Number(!doAtivo(b))
      || String(a.arquivo || '').localeCompare(String(b.arquivo || ''))
      || (a.linha || 1e9) - (b.linha || 1e9) || (a.coluna || 0) - (b.coluna || 0));
  const erros = todos.filter((d) => d.severidade === 'erro').length;
  const avisos = todos.filter((d) => d.severidade === 'aviso').length;

  return (
    <div className="painel-problemas">
      {todos.length > 0 && (
        <div className="barra-painel">
          <span className="barra-titulo">
            {[erros && `${erros} ${erros === 1 ? 'erro' : 'erros'}`, avisos && `${avisos} ${avisos === 1 ? 'aviso' : 'avisos'}`].filter(Boolean).join(' e ') || `${todos.length} ${todos.length === 1 ? 'dica' : 'dicas'}`}
          </span>
        </div>
      )}
      <div className="rolagem">
        <AnimatePresence>
          {explicacao && (
            <motion.div
              className="explicacao-longa"
              id="explicacaoLonga"
              key={explicacao.codigo}
              initial={{ opacity: 0, height: 0, y: -6 }}
              animate={{ opacity: 1, height: 'auto', y: 0 }}
              exit={{ opacity: 0, height: 0 }}
              transition={{ type: 'spring', stiffness: 360, damping: 34 }}
            >
              <div className="explicacao-cabeca">
                <h4><code>{explicacao.codigo}</code> {explicacao.titulo}</h4>
                <BotaoIcone rotulo="Fechar explicação" tamanho="p" icone={<X size={14} />} onClick={() => definir({ explicacao: null })} />
              </div>
              <p>{explicacao.texto}</p>
              <BotaoIa id="btIaExplicacao" aoClicar={() => {
                const d = ds.find((x) => x.codigo === explicacao.codigo && (!x.arquivo || x.arquivo === ativo));
                void c.explicarErroComIa({ codigo: explicacao.codigo, mensagem: d?.mensagem || explicacao.titulo, linha: d?.linha, explicacao: `${explicacao.titulo}. ${explicacao.texto}`, sugestao: d?.sugestao });
              }}>
                Explicar com IA neste programa
              </BotaoIa>
            </motion.div>
          )}
        </AnimatePresence>
        <AnimatePresence>
          <RespostaIa lugar="Problemas" />
        </AnimatePresence>
        {!todos.length ? (
          <Vazio icone={<Check size={22} />} titulo="Nenhum problema">
            <p id="semProblemas">O Gandr verifica o código enquanto você digita. Os erros e os avisos aparecem aqui e ficam sublinhados no editor.</p>
          </Vazio>
        ) : (
          <ul className="lista-problemas" id="listaProblemas">
            <AnimatePresence initial={false}>
              {todos.map((d, i) => {
                const Icone = ICONE[d.severidade];
                const outro = d.arquivo && d.arquivo !== ativo ? `${d.arquivo}, ` : '';
                const lugar = d.linha ? `${outro}linha ${d.linha}, coluna ${d.coluna}` : 'sem posição';
                return (
                  <motion.li
                    key={`${d.arquivo || ''}:${d.linha}:${d.coluna}:${d.codigo}:${d.mensagem}`}
                    layout
                    initial={{ opacity: 0, x: -8 }}
                    animate={{ opacity: 1, x: 0 }}
                    exit={{ opacity: 0, x: 8, transition: { duration: 0.12 } }}
                    transition={{ type: 'spring', stiffness: 500, damping: 38, delay: Math.min(i, 10) * 0.02 }}
                    className={`problema-item ${d.severidade}`}
                  >
                    <button
                      type="button"
                      className="problema"
                      disabled={!d.linha}
                      onClick={() => d.linha && c.irPara(d.linha, d.coluna, d.fim, d.arquivo)}
                      aria-label={`${d.severidade} na ${lugar}: ${d.mensagem}`}
                    >
                      <Icone size={15} className="icone-sev" />
                      <span className="problema-corpo">
                        <span className="msg"><ComCodigo texto={d.mensagem} /></span>
                        <span className="lugar">{lugar}, {d.codigo}</span>
                        {(d.sugestao || d.explicacao) && <span className="sug"><ComCodigo texto={d.sugestao ? `sugestão: ${d.sugestao}` : d.explicacao!} /></span>}
                      </span>
                    </button>
                    {/^[EWD]\d{4}$/.test(d.codigo) && (
                      <Botao variante="fantasma" tamanho="p" className="explicar" onClick={() => c.explicarCodigo(d.codigo)}>O que é este erro?</Botao>
                    )}
                  </motion.li>
                );
              })}
            </AnimatePresence>
          </ul>
        )}
      </div>
    </div>
  );
}
