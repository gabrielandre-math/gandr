import { useEffect, useRef } from 'react';
import { motion, AnimatePresence, LayoutGroup } from 'motion/react';
import { Group, Panel, Separator, type PanelImperativeHandle } from 'react-resizable-panels';
import { Plus, Ellipsis, Star, Pencil, Trash2, ChevronDown, History } from 'lucide-react';
import { useEstado } from '../estado';
import * as c from '../controle';
import { montarEditor, desmontarEditor } from '../editor/editor';
import { ExplicarSelecao } from './ExplicarSelecao';
import { BotaoIcone, MenuRaiz, MenuGatilho, MenuConteudo, MenuItem, MenuSeparador } from './ui';

function AbasArquivos() {
  // os diagramas UML do projeto (diagramas/*.uml.json) abrem no painel Diagramas, não aqui
  const todos = useEstado((s) => s.arquivos);
  const arquivos = todos.filter((n) => !c.ehArquivoUml(n));
  const ativo = useEstado((s) => s.ativo);
  const principal = useEstado((s) => s.principal);
  const emExercicio = useEstado((s) => s.emExercicio);
  const caixa = useRef<HTMLDivElement>(null);

  useEffect(() => {
    caixa.current?.querySelector('[data-ativa="sim"]')?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  }, [ativo, todos.length]);

  const teclas = (e: React.KeyboardEvent, nome: string) => {
    if (e.key !== 'ArrowRight' && e.key !== 'ArrowLeft') return;
    const i = arquivos.indexOf(nome);
    const prox = arquivos[(i + (e.key === 'ArrowRight' ? 1 : arquivos.length - 1)) % arquivos.length];
    c.abrirAba(prox);
    requestAnimationFrame(() => (caixa.current?.querySelector(`[data-nome="${CSS.escape(prox)}"]`) as HTMLElement | null)?.focus());
    e.preventDefault();
  };

  return (
    <div className="abas-arquivos">
      <LayoutGroup id="arquivos">
        <div className="abas-trilho" role="tablist" aria-label="Arquivos do projeto" id="abasArquivos" ref={caixa}>
          <AnimatePresence initial={false}>
            {arquivos.map((nome) => {
              const ativa = nome === ativo;
              const ehPrincipal = nome === principal && arquivos.length > 1;
              const pasta = nome.includes('/') ? nome.slice(0, nome.lastIndexOf('/') + 1) : '';
              const base = nome.slice(pasta.length);
              return (
                <motion.div
                  key={nome}
                  layout
                  className="aba-arquivo"
                  data-ativa={ativa ? 'sim' : 'nao'}
                  initial={{ opacity: 0, y: 6, scale: 0.96 }}
                  animate={{ opacity: 1, y: 0, scale: 1 }}
                  exit={{ opacity: 0, scale: 0.9, transition: { duration: 0.15 } }}
                  transition={{ type: 'spring', stiffness: 520, damping: 38 }}
                >
                  {ativa && <motion.span layoutId="aba-arquivo-fundo" className="aba-fundo" transition={{ type: 'spring', stiffness: 520, damping: 40 }} />}
                  <button
                    type="button"
                    role="tab"
                    className="nome-aba"
                    data-nome={nome}
                    aria-selected={ativa}
                    tabIndex={ativa ? 0 : -1}
                    title={nome === principal ? `${nome} (principal)` : nome}
                    onClick={() => c.abrirAba(nome)}
                    onDoubleClick={() => c.renomearArquivo(nome)}
                    onKeyDown={(e) => teclas(e, nome)}
                  >
                    {ehPrincipal && <Star size={11} className="marca-principal" fill="currentColor" aria-label="arquivo principal" />}
                    {pasta && <span className="aba-pasta">{pasta}</span>}
                    {base}
                  </button>
                  {!emExercicio && (
                    <MenuRaiz>
                      <MenuGatilho asChild>
                        <button type="button" className="acoes-aba" aria-label={`Ações do arquivo ${nome}`}>
                          <Ellipsis size={14} />
                        </button>
                      </MenuGatilho>
                      <MenuConteudo>
                        <MenuItem icone={<Pencil size={15} />} aoEscolher={() => c.renomearArquivo(nome)}>Renomear</MenuItem>
                        <MenuItem icone={<Star size={15} />} aoEscolher={() => c.definirPrincipal(nome)} desligado={nome === principal || c.ehArquivoDeDados(nome)}>Definir como principal</MenuItem>
                        <MenuItem icone={<History size={15} />} aoEscolher={() => c.abrirHistorico(nome)}>Histórico local</MenuItem>
                        <MenuSeparador />
                        <MenuItem icone={<Trash2 size={15} />} aoEscolher={() => c.apagarArquivo(nome)} perigo desligado={c.ultimoPrograma(nome)}>Apagar</MenuItem>
                      </MenuConteudo>
                    </MenuRaiz>
                  )}
                </motion.div>
              );
            })}
          </AnimatePresence>
        </div>
      </LayoutGroup>
      {!emExercicio && <BotaoIcone rotulo="Novo arquivo" id="btNovoArquivo" icone={<Plus size={15} />} onClick={c.novoArquivo} />}
    </div>
  );
}

function Codigo() {
  const pai = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!pai.current) return;
    montarEditor(pai.current, c.ganchosDoEditor);
    c.comecar();
    return () => desmontarEditor();
  }, []);
  return (
    <div className="codigo-caixa">
      <div className="codigo" ref={pai} />
      <ExplicarSelecao />
    </div>
  );
}

function Entrada({ painel, aoMexer }: { painel: React.RefObject<PanelImperativeHandle | null>; aoMexer: () => void }) {
  const entrada = useEstado((s) => s.entrada);
  const linhas = entrada ? entrada.split('\n').length - (entrada.endsWith('\n') ? 1 : 0) : 0;
  return (
    <div className="caixa-entrada" id="caixaEntrada">
      <div className="entrada-cabeca">
        <button type="button" className="entrada-titulo" onClick={() => { aoMexer(); if (painel.current?.isCollapsed()) painel.current.expand(); else painel.current?.collapse(); }}>
          <ChevronDown size={14} className="entrada-seta" />
          <label htmlFor="entrada">Entrada</label>
          <span className="entrada-nota">{linhas ? `${linhas} ${linhas === 1 ? 'linha' : 'linhas'} para o leia()` : 'respostas para o leia(), uma por linha. Se faltar, o programa pergunta'}</span>
        </button>
      </div>
      <textarea id="entrada" spellCheck={false} value={entrada} onChange={(e) => c.mudarEntrada(e.target.value)} placeholder={'Maria\n8.5'} />
    </div>
  );
}

export function AreaEditor({ telefone = false }: { telefone?: boolean }) {
  const mostrarEntrada = useEstado((s) => s.preferencias.mostrarEntrada);
  const painelEntrada = useRef<PanelImperativeHandle | null>(null);
  // fechada enquanto o programa não lê nada, e no telefone, onde o leia() pergunta na Saída; abre quando o aluno
  // escreve o primeiro leia(). Depois que ele abre ou fecha com a mão, fica como ele deixou.
  const usaLeia = useEstado((s) => s.usaLeia);
  const temEntrada = useEstado((s) => s.entrada !== '');
  const naMao = useRef(false);
  useEffect(() => {
    if (naMao.current && !telefone) return;
    if (telefone || (!usaLeia && !temEntrada)) painelEntrada.current?.collapse();
    else painelEntrada.current?.expand();
  }, [telefone, usaLeia, temEntrada]);
  return (
    <section className="area-editor" aria-label="Editor">
      <AbasArquivos />
      <Group orientation="vertical" className="grupo-editor">
        <Panel id="codigo" minSize="25%">
          <Codigo />
        </Panel>
        {mostrarEntrada !== false && (
          <>
            <Separator className="divisor divisor-h" />
            <Panel id="entrada" defaultSize="22%" minSize="90px" collapsible collapsedSize="38px" panelRef={painelEntrada}>
              <Entrada painel={painelEntrada} aoMexer={() => (naMao.current = true)} />
            </Panel>
          </>
        )}
      </Group>
    </section>
  );
}
