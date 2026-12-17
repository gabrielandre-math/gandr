// Testes do projeto: arquivos *.teste.gandr com o módulo testes.
import { useState } from 'react';
import { motion, AnimatePresence } from 'motion/react';
import { Play, FileCheck2, FlaskConical, Search, ChevronRight, CircleCheck, CircleX, CircleSlash } from 'lucide-react';
import { useEstado } from '../estado';
import * as c from '../controle';
import { Botao } from '../componentes/ui';
import { CaixaErro, LinkLinha, Vazio } from './comum';

const ICONE: Record<string, React.ReactNode> = {
  passou: <CircleCheck size={15} />,
  falhou: <CircleX size={15} />,
  pulado: <CircleSlash size={15} />,
};

export function Testes() {
  const arquivos = useEstado((s) => s.arquivos);
  const ativo = useEstado((s) => s.ativo);
  const rodando = useEstado((s) => s.rodando);
  const r = useEstado((s) => s.testesResultado);
  const resumo = useEstado((s) => s.testesTexto);
  const tom = useEstado((s) => s.testesTom);
  const emExercicio = useEstado((s) => s.emExercicio);
  const [filtro, setFiltro] = useState('');
  const deTeste = arquivos.filter((a) => c.ehArquivoDeTeste(a));
  const tem = deTeste.length > 0;
  const textoResumo = resumo || (tem ? `${deTeste.length} ${deTeste.length === 1 ? 'arquivo' : 'arquivos'} de testes. Clique em Rodar testes.` : '');

  return (
    <div className="painel-testes">
      <div className="cabeca-painel">
        <Botao variante="primario" tamanho="p" id="btRodarTestes" title="Roda todos os arquivos .teste.gandr do projeto" icone={<Play size={13} fill="currentColor" />} carregando={rodando && resumo === 'Rodando os testes...'} disabled={rodando || !tem} onClick={() => c.rodarTestesDoProjeto(false, filtro)}>
          Rodar testes
        </Botao>
        <Botao variante="fantasma" tamanho="p" id="btRodarTestesArquivo" title="Roda só o arquivo de testes aberto" icone={<FileCheck2 size={14} />} disabled={rodando || !c.ehArquivoDeTeste(ativo)} onClick={() => c.rodarTestesDoProjeto(true, filtro)}>
          Só este arquivo
        </Botao>
        <label className="filtro">
          <Search size={13} aria-hidden />
          <input id="filtroTestes" type="search" placeholder="filtrar pelo nome" spellCheck={false} autoComplete="off" value={filtro} onChange={(e) => setFiltro(e.target.value)} onKeyDown={(e) => e.key === 'Enter' && tem && c.rodarTestesDoProjeto(false, filtro)} aria-label="Filtro" />
        </label>
      </div>

      {textoResumo && (
        <motion.div key={textoResumo} id="resumoTestesProjeto" className={`resumo-testes ${tom}`} aria-live="polite" initial={{ opacity: 0, y: -4 }} animate={{ opacity: 1, y: 0 }}>
          {textoResumo}
        </motion.div>
      )}

      {!tem && (
        <div id="testesVazio">
          <Vazio icone={<FlaskConical size={22} />} titulo="Escreva testes para as suas funções">
            <p>Os testes ficam em arquivos terminados em <code>.teste.gandr</code> e usam o módulo <code>testes</code>:</p>
            <pre className="bloco-codigo">{`importar { teste, afirmar } de testes;
importar { dobro } de "contas";

teste("o dobro de 21", função() {
    afirmar.igual(dobro(21), 42);
});`}</pre>
            <Botao id="btCriarTeste" variante="secundario" disabled={emExercicio} onClick={c.criarArquivoDeTeste}>
              Criar arquivo de testes
            </Botao>
          </Vazio>
        </div>
      )}

      <div id="resultadoTestes">
        <AnimatePresence initial={false}>
          {r &&
            r.arquivos.map((a: any, k: number) => {
              const ok = a.testes.filter((t: any) => t.situacao === 'passou').length;
              return (
                <motion.section key={`${a.arquivo}-${k}`} className="grupo-testes" initial={{ opacity: 0, y: 10 }} animate={{ opacity: 1, y: 0, transition: { delay: k * 0.05 } }} exit={{ opacity: 0 }}>
                  <h3 className="arquivo-testes">
                    <button type="button" className="link-linha" title="Abrir o arquivo" onClick={() => c.abrirAba(a.arquivo)}>{a.arquivo}</button>
                    <span className={`placar ${ok === a.testes.length && a.compilou && !a.erro ? 'bom' : 'ruim'}`}>{ok} de {a.testes.length}</span>
                  </h3>
                  {!a.compilou ? (
                    <CaixaErro caixa={{ tipo: 'compilacao', erros: a.diagnosticos || [], titulo: 'O arquivo de testes tem erros e não foi executado.' }} />
                  ) : a.erro ? (
                    <CaixaErro caixa={{ tipo: 'execucao', erro: a.erro, diagnosticos: a.diagnosticos || [], titulo: `fora dos testes, erro ${a.erro.codigo}: ${a.erro.mensagem}` }} />
                  ) : null}
                  {!a.testes.length && a.compilou && !a.erro && <p className="nota">Nenhum teste neste arquivo (ou nenhum passou no filtro).</p>}
                  {a.testes.length > 0 && (
                    <ol className="lista-testes">
                      {a.testes.map((t: any, i: number) => (
                        <motion.li key={i} className={t.situacao} initial={{ opacity: 0, x: -8 }} animate={{ opacity: 1, x: 0, transition: { delay: k * 0.05 + i * 0.025 } }}>
                          <div className="cabeca-teste">
                            <span className="icone-teste" aria-hidden>{ICONE[t.situacao]}</span>
                            <strong>{t.nome_completo}</strong>
                            <span className="estado">{t.situacao}</span>
                          </div>
                          {t.mensagem && <pre className="mensagem-teste">{t.mensagem}</pre>}
                          {t.linha ? (
                            <p className="nota">
                              <LinkLinha linha={t.linha} coluna={t.coluna} arquivo={t.arquivo}>{`${t.arquivo}, linha ${t.linha}`}</LinkLinha>
                            </p>
                          ) : null}
                          {t.saida && <Detalhe titulo="o que o teste escreveu"><pre className="bloco-codigo">{t.saida}</pre></Detalhe>}
                        </motion.li>
                      ))}
                    </ol>
                  )}
                </motion.section>
              );
            })}
        </AnimatePresence>
      </div>
    </div>
  );
}

/** Bloco que abre e fecha com animação de altura. */
export function Detalhe({ titulo, aberto = false, children }: { titulo: string; aberto?: boolean; children: React.ReactNode }) {
  const [abre, setAbre] = useState(aberto);
  return (
    <div className={`detalhe ${abre ? 'aberto' : ''}`}>
      <button type="button" className="detalhe-titulo" aria-expanded={abre} onClick={() => setAbre(!abre)}>
        <motion.span animate={{ rotate: abre ? 90 : 0 }} className="detalhe-seta"><ChevronRight size={13} /></motion.span>
        {titulo}
      </button>
      <AnimatePresence initial={false}>
        {abre && (
          <motion.div className="detalhe-corpo" initial={{ height: 0, opacity: 0 }} animate={{ height: 'auto', opacity: 1 }} exit={{ height: 0, opacity: 0 }} transition={{ type: 'spring', stiffness: 400, damping: 36 }}>
            <div className="detalhe-dentro">{children}</div>
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  );
}
