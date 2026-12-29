// Testes do projeto: arquivos *.teste.gandr com o módulo testes.
import { useState } from 'react';
import { motion, AnimatePresence } from 'motion/react';
import { Play, FileCheck2, FlaskConical, Search, ChevronRight, CircleCheck, CircleX, CircleSlash, RotateCcw, ListFilter, LoaderCircle, FilePlus } from 'lucide-react';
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
  const rodandoNomes = useEstado((s) => s.testesRodandoNomes);
  const [filtro, setFiltro] = useState('');
  const [soFalhas, setSoFalhas] = useState(false);
  const [abertos, setAbertos] = useState<Record<string, boolean>>({});
  const alternar = (k: string, atual: boolean) => setAbertos((v) => ({ ...v, [k]: !atual }));
  const falhas = r ? r.falhou : 0;
  const deTeste = arquivos.filter((a) => c.ehArquivoDeTeste(a));
  const tem = deTeste.length > 0;
  const textoResumo = resumo || (tem ? `${deTeste.length} ${deTeste.length === 1 ? 'arquivo' : 'arquivos'} de testes. Clique em Rodar testes.` : '');

  return (
    <div className="painel-testes">
      {tem && <div className="cabeca-painel">
        <Botao variante="primario" tamanho="p" id="btRodarTestes" title="Roda todos os arquivos .teste.gandr do projeto" icone={<Play size={13} fill="currentColor" />} carregando={rodando && resumo === 'Rodando os testes...'} disabled={rodando || !tem} onClick={() => c.rodarTestesDoProjeto(false, filtro)}>
          Rodar testes
        </Botao>
        <Botao variante="fantasma" tamanho="p" id="btRodarTestesArquivo" title="Roda só o arquivo de testes aberto" icone={<FileCheck2 size={14} />} disabled={rodando || !c.ehArquivoDeTeste(ativo)} onClick={() => c.rodarTestesDoProjeto(true, filtro)}>
          Só este arquivo
        </Botao>
        <Botao variante="fantasma" tamanho="p" id="btRepetirFalhas" title="Roda de novo só os testes que falharam" icone={<RotateCcw size={13} />} disabled={rodando || !falhas} onClick={() => c.repetirFalhas()}>
          Repetir falhas
        </Botao>
        <Botao variante="fantasma" tamanho="p" id="btSoFalhas" title="Mostra só os testes que falharam" aria-pressed={soFalhas} icone={<ListFilter size={13} />} disabled={!r} onClick={() => setSoFalhas(!soFalhas)}>
          {soFalhas ? 'Mostrar todos' : 'Só falhas'}
        </Botao>
        <label className="filtro">
          <Search size={13} aria-hidden />
          <input id="filtroTestes" type="search" placeholder="filtrar pelo nome" spellCheck={false} autoComplete="off" value={filtro} onChange={(e) => setFiltro(e.target.value)} onKeyDown={(e) => e.key === 'Enter' && tem && c.rodarTestesDoProjeto(false, filtro)} aria-label="Filtro" />
        </label>
      </div>}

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

teste("o dobro de 21", funcao() {
    afirmar.igual(dobro(21), 42);
});`}</pre>
            <Botao id="btCriarTeste" variante="primario" icone={<FilePlus size={14} />} disabled={emExercicio} onClick={c.criarArquivoDeTeste}>
              Criar arquivo de testes
            </Botao>
          </Vazio>
        </div>
      )}

      <div id="resultadoTestes" role="tree" aria-label="Testes">
        <AnimatePresence initial={false}>
          {r &&
            r.arquivos.map((a: any, k: number) => {
              const testes = soFalhas ? a.testes.filter((t: any) => t.situacao === 'falhou') : a.testes;
              const ok = a.testes.filter((t: any) => t.situacao === 'passou').length;
              const raiz = montarArvore(testes);
              const chave = `arq:${a.arquivo}`;
              const aberto = abertos[chave] ?? true;
              if (soFalhas && !testes.length && a.compilou && !a.erro) return null;
              return (
                <motion.section key={`${a.arquivo}-${k}`} className="grupo-testes" role="treeitem" aria-expanded={aberto} initial={{ opacity: 0, y: 10 }} animate={{ opacity: 1, y: 0, transition: { delay: k * 0.05 } }} exit={{ opacity: 0 }}>
                  <h3 className="arquivo-testes">
                    <button type="button" className="alternar-no" aria-label={aberto ? 'Recolher' : 'Expandir'} onClick={() => alternar(chave, aberto)}>
                      <ChevronRight size={13} className={aberto ? 'girado' : ''} />
                    </button>
                    <button type="button" className="link-linha" title="Abrir o arquivo" onClick={() => c.abrirAba(a.arquivo)}>{a.arquivo}</button>
                    <span className={`placar ${ok === a.testes.length && a.compilou && !a.erro ? 'bom' : 'ruim'}`}>{ok} de {a.testes.length}</span>
                    <BotaoRodar titulo="Rodar os testes deste arquivo" desligado={rodando || !a.testes.length} onClick={() => c.rodarTestesEscolhidos(a.testes.map((t: any) => ({ arquivo: a.arquivo, nome_completo: t.nome_completo })))} />
                  </h3>
                  {!a.compilou ? (
                    <CaixaErro caixa={{ tipo: 'compilacao', erros: a.diagnosticos || [], titulo: 'O arquivo de testes tem erros e não foi executado.' }} />
                  ) : a.erro ? (
                    <CaixaErro caixa={{ tipo: 'execucao', erro: a.erro, diagnosticos: a.diagnosticos || [], titulo: `fora dos testes, erro ${a.erro.codigo}: ${a.erro.mensagem}` }} />
                  ) : null}
                  {!a.testes.length && a.compilou && !a.erro && <p className="nota">Nenhum teste neste arquivo (ou nenhum passou no filtro).</p>}
                  {aberto && testes.length > 0 && (
                    <ol className="arvore-testes" role="group">
                      <Ramo no={raiz} arquivo={a.arquivo} prefixo={chave} abertos={abertos} alternar={alternar} rodandoNomes={rodandoNomes} rodando={rodando} />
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

interface NoTeste {
  nome: string;
  grupos: NoTeste[];
  testes: any[];
}

/** Agrupa os testes pelos grupos (`grupo` dentro de `grupo`), na ordem em que vieram. */
function montarArvore(testes: any[]): NoTeste {
  const raiz: NoTeste = { nome: '', grupos: [], testes: [] };
  for (const t of testes) {
    let no = raiz;
    for (const g of t.grupos ?? []) {
      let filho = no.grupos.find((x) => x.nome === g);
      if (!filho) {
        filho = { nome: g, grupos: [], testes: [] };
        no.grupos.push(filho);
      }
      no = filho;
    }
    no.testes.push(t);
  }
  return raiz;
}

function todosDe(no: NoTeste): any[] {
  return [...no.testes, ...no.grupos.flatMap(todosDe)];
}

function situacaoDe(lista: any[]): string {
  if (lista.some((t) => t.situacao === 'falhou')) return 'falhou';
  if (lista.every((t) => t.situacao === 'pulado')) return 'pulado';
  return 'passou';
}

function duracao(ms: number | undefined) {
  if (ms == null) return '';
  return ms < 1 ? '<1 ms' : ms < 1000 ? `${Math.round(ms)} ms` : `${(ms / 1000).toFixed(1).replace('.', ',')} s`;
}

function BotaoRodar({ titulo, desligado, onClick }: { titulo: string; desligado: boolean; onClick: () => void }) {
  return (
    <button type="button" className="rodar-no" title={titulo} aria-label={titulo} disabled={desligado} onClick={onClick}>
      <Play size={12} fill="currentColor" />
    </button>
  );
}

function Ramo({ no, arquivo, prefixo, abertos, alternar, rodandoNomes, rodando }: { no: NoTeste; arquivo: string; prefixo: string; abertos: Record<string, boolean>; alternar: (k: string, atual: boolean) => void; rodandoNomes: string[]; rodando: boolean }) {
  return (
    <>
      {no.grupos.map((g) => {
        const chave = `${prefixo} > ${g.nome}`;
        const lista = todosDe(g);
        const ok = lista.filter((t) => t.situacao === 'passou').length;
        const sit = situacaoDe(lista);
        const aberto = abertos[chave] ?? true;
        return (
          <li key={chave} className={`no-grupo ${sit}`} role="treeitem" aria-expanded={aberto}>
            <div className="linha-no">
              <button type="button" className="alternar-no" aria-label={aberto ? 'Recolher' : 'Expandir'} onClick={() => alternar(chave, aberto)}>
                <ChevronRight size={13} className={aberto ? 'girado' : ''} />
              </button>
              <span className="icone-teste" aria-hidden>{ICONE[sit]}</span>
              <strong className="nome-no">{g.nome}</strong>
              <span className="tempo-no">{ok} de {lista.length}</span>
              <BotaoRodar titulo={`Rodar o grupo ${g.nome}`} desligado={rodando} onClick={() => c.rodarTestesEscolhidos(lista.map((t) => ({ arquivo, nome_completo: t.nome_completo })))} />
            </div>
            {aberto && (
              <ol role="group">
                <Ramo no={g} arquivo={arquivo} prefixo={chave} abertos={abertos} alternar={alternar} rodandoNomes={rodandoNomes} rodando={rodando} />
              </ol>
            )}
          </li>
        );
      })}
      {no.testes.map((t, i) => {
        const agora = rodandoNomes.includes(`${arquivo}\u0000${t.nome_completo}`);
        return (
          <li key={`${t.nome_completo}-${i}`} className={`no-teste ${t.situacao}`} role="treeitem">
            <div className="linha-no">
              <span className="alternar-no vazio" aria-hidden />
              <span className="icone-teste" aria-hidden>{agora ? <LoaderCircle size={15} className="girando" /> : ICONE[t.situacao]}</span>
              <button type="button" className="nome-no ir-teste" title="Ir para o teste" onClick={() => c.irParaTeste(t, arquivo)}>{t.nome}</button>
              <span className="tempo-no">{duracao(t.duracao_ms)}</span>
              <BotaoRodar titulo={`Rodar o teste ${t.nome}`} desligado={rodando} onClick={() => c.rodarTestesEscolhidos([{ arquivo, nome_completo: t.nome_completo }])} />
            </div>
            {t.mensagem && <pre className="mensagem-teste">{t.mensagem}</pre>}
            {t.situacao === 'falhou' && t.linha ? (
              <p className="nota">
                <LinkLinha linha={t.linha} coluna={t.coluna} arquivo={t.arquivo}>{`falhou em ${t.arquivo}, linha ${t.linha}`}</LinkLinha>
              </p>
            ) : null}
            {t.saida && <Detalhe titulo="o que o teste escreveu"><pre className="bloco-codigo">{t.saida}</pre></Detalhe>}
          </li>
        );
      })}
    </>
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
