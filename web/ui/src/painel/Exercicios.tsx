// O banco de exercícios da turma: criar e editar um exercício (enunciado,
// código inicial, gabarito, testes visíveis e ocultos, limites, nível de IA e
// funções proibidas), conferir no corretor do Gandr e salvar na pasta da
// turma. A IA escreve rascunhos (no servidor, com chave de API ou Ollama; no
// app, também pela conta do plano), e nada é salvo sem passar no corretor.
import { useEffect, useMemo, useState } from 'react';
import { AnimatePresence, motion } from 'motion/react';
import { Check, Plus, Search, Trash2, X } from 'lucide-react';
import { AreaDeTexto, Botao, BotaoIcone, Campo, Esqueleto, ErroDeCarga, Marcar, Progresso, Segmento, TextoDaAcao, useAcao, useAvisos } from '../componentes/ui';
import { api, iaDoApp, PELO_APP, type Inicio, type Rascunho, type TesteDoRascunho, type Validacao } from './api';
import { ListaDeEscolha, num, Recolhivel, useBusca } from './comum';

const VAZIO: Rascunho = {
  titulo: '',
  enunciado: '',
  arquivo_inicial: '',
  gabarito: '',
  funcoes_proibidas: [],
  ia: 'pistas',
  testes: [
    { nome: 'exemplo', entrada: '', saida: '', oculto: false },
    { nome: 'oculto 1', entrada: '', saida: '', oculto: true },
  ],
  limite_tempo_ms: 2000,
  limite_memoria_mb: 256,
};

const NIVEIS: { valor: string; rotulo: string }[] = [
  { valor: 'nada', rotulo: 'Nada' },
  { valor: 'pistas', rotulo: 'Pistas' },
  { valor: 'medio', rotulo: 'Médio' },
  { valor: 'completo', rotulo: 'Completo' },
];

/** Até onde a IA do editor vai em cada nível (o mesmo texto das preferências do editor). */
const NIVEL_EXPLICADO: Record<string, string> = {
  nada: 'A ajuda da IA fica desligada neste exercício.',
  pistas: 'No máximo perguntas e pistas, sem código.',
  medio: 'No máximo a explicação e o caminho, com uma linha de código.',
  completo: 'Até a explicação inteira, com o trecho corrigido quando ajudar.',
};

type Modo = 'novo' | 'variacao' | 'testes';
const MOLA = [0.22, 1, 0.36, 1] as const;

/** Cada teste ganha uma chave fixa para a lista animar ao tirar e pôr. */
type TesteNaTela = TesteDoRascunho & { chave: number };
let proximaChave = 1;
const comChave = (t: TesteDoRascunho): TesteNaTela => ({ ...t, chave: proximaChave++ });
const semChave = ({ chave: _, ...t }: TesteNaTela): TesteDoRascunho => t;

export function AbaExercicios({ inicio, recarregar }: { inicio: Inicio; recarregar: () => void }) {
  const [sel, setSel] = useState<string | null>(null);
  const [form, setForm] = useState<Rascunho>(VAZIO);
  const [testes, setTestes] = useState<TesteNaTela[]>(() => VAZIO.testes.map(comChave));
  const [guardado, setGuardado] = useState(() => JSON.stringify(VAZIO));
  const [carregando, setCarregando] = useState(false);
  const [erro, setErro] = useState('');
  const [validacao, setValidacao] = useState<Validacao | null>(null);
  const [vez, setVez] = useState(0);
  const [aberturas, setAberturas] = useState(0);
  const [tentou, setTentou] = useState(false);
  const conferindo = useAcao();
  const salvando = useAcao();
  const avisar = useAvisos();
  const busca = useBusca();
  const daTurma = inicio.exercicios.filter((e) => e.da_turma && busca.bate(e.titulo, e.id));
  const doServidor = inicio.exercicios.filter((e) => !e.da_turma && busca.bate(e.titulo, e.id));
  const ocupado = conferindo.andando || salvando.andando;

  const rascunho = (): Rascunho => ({ ...form, testes: testes.map(semChave) });
  const mudado = JSON.stringify(rascunho()) !== guardado;

  const preencher = (r: Rascunho) => {
    setForm(r);
    setTestes(r.testes.map(comChave));
    setGuardado(JSON.stringify(r));
  };
  const conferido = (v: Validacao | null) => {
    setValidacao(v);
    setVez((n) => n + 1);
  };

  const abrir = async (id: string | null) => {
    setSel(id);
    setAberturas((n) => n + 1);
    conferido(null);
    setErro('');
    setTentou(false);
    if (!id) {
      preencher(VAZIO);
      return;
    }
    setCarregando(true);
    try {
      preencher({ ...VAZIO, ...(await api<Rascunho>('GET', `exercicio?id=${encodeURIComponent(id)}`)) });
    } catch (e) {
      setErro((e as Error).message);
    } finally {
      setCarregando(false);
    }
  };

  const conferir = () =>
    conferindo.rodar(async () => {
      const v = await api<Validacao>('POST', 'exercicio/validar', rascunho());
      conferido(v);
      if (!v.ok) throw new Error(v.erro || 'O gabarito ainda não passa em todos os testes.');
    });

  const salvar = async () => {
    setTentou(true);
    if (!form.titulo.trim()) return;
    const r = await salvando.rodar(async () => {
      const r = await api<{ salvo: boolean; id?: string; validacao: Validacao }>('POST', 'exercicio/salvar', {
        rascunho: rascunho(),
        id: form.editavel ? sel : undefined,
      });
      conferido(r.validacao);
      if (!r.salvo || !r.id) throw new Error('Não salvei: o gabarito precisa passar em todos os testes.');
      return r;
    });
    if (!r?.id) return;
    const novo = { ...rascunho(), id: r.id, editavel: true };
    setSel(r.id);
    setForm(novo);
    setGuardado(JSON.stringify(novo));
    avisar({ tipo: 'certo', texto: `Salvo no banco da turma como ${r.id}. Ele já aparece ao criar uma atividade.` });
    recarregar();
  };

  const mudar = <K extends keyof Rascunho>(k: K, v: Rascunho[K]) => setForm((f) => ({ ...f, [k]: v }));
  const mudarTeste = (chave: number, parte: Partial<TesteDoRascunho>) => setTestes((l) => l.map((t) => (t.chave === chave ? { ...t, ...parte } : t)));
  const tirarTeste = (t: TesteNaTela) => {
    const onde = testes.findIndex((x) => x.chave === t.chave);
    setTestes((l) => l.filter((x) => x.chave !== t.chave));
    avisar({
      texto: `Teste "${t.nome || 'sem nome'}" tirado`,
      desfazer: () => setTestes((l) => [...l.slice(0, onde), t, ...l.slice(onde)]),
    });
  };
  const ocultos = testes.filter((t) => t.oculto).length;
  const erroTitulo = tentou && !form.titulo.trim() ? 'Dê um título ao exercício.' : null;

  return (
    <div className="pt pt-dois">
      <aside className="pt-lado" aria-label="Banco de exercícios">
        <Botao icone={<Plus size={15} />} className={`pt-novo ${sel === null ? 'sel' : ''}`} onClick={() => void abrir(null)}>
          Novo exercício
        </Botao>
        {inicio.exercicios.length > 6 && (
          <Campo antes={<Search size={14} />} value={busca.termo} onChange={(e) => busca.setTermo(e.target.value)} placeholder="Procurar exercício" aria-label="Procurar exercício" />
        )}
        <h2 className="pt-lado-titulo">
          Desta turma <span>{daTurma.length}</span>
        </h2>
        <ListaDeEscolha
          rotulo="Exercícios desta turma"
          itens={daTurma.map((e) => ({ id: e.id, titulo: e.titulo }))}
          escolhido={sel}
          aoEscolher={(id) => void abrir(id)}
          vazio={busca.termo ? 'Nenhum com esse nome.' : 'Nenhum ainda. Os que você salvar aparecem aqui.'}
        />
        <h2 className="pt-lado-titulo">
          Do servidor <span>{doServidor.length}</span>
        </h2>
        <p className="pt-lado-nota">Editar um destes salva uma cópia na turma.</p>
        <ListaDeEscolha
          rotulo="Exercícios do servidor"
          itens={doServidor.map((e) => ({ id: e.id, titulo: e.titulo }))}
          escolhido={sel}
          aoEscolher={(id) => void abrir(id)}
          vazio={busca.termo ? 'Nenhum com esse nome.' : 'O servidor não tem exercícios próprios.'}
        />
      </aside>

      <div className="pt-principal">
        {erro ? (
          <ErroDeCarga mensagem={erro} tentar={() => void abrir(sel)} />
        ) : carregando ? (
          <EsqueletoDoFormulario />
        ) : (
          <motion.div key={aberturas} className="pt-form" initial={{ opacity: 0, y: 6 }} animate={{ opacity: 1, y: 0 }} transition={{ duration: 0.2, ease: MOLA }}>
            <ComIa
              inicio={inicio}
              base={sel ? rascunho() : null}
              receber={(r, v, modo) => {
                const novo = { ...VAZIO, ...r, id: modo === 'testes' ? form.id : undefined, editavel: modo === 'testes' ? form.editavel : false };
                setForm(novo);
                setTestes(novo.testes.map(comChave));
                if (modo !== 'testes') setSel(null);
                conferido(v);
              }}
            />

            <form className="pt-secoes" onSubmit={(e) => (e.preventDefault(), void salvar())}>
              <section className="pt-secao">
                <header>
                  <h2>Enunciado</h2>
                  <p>O que o aluno lê antes de começar.</p>
                </header>
                <div className="pt-secao-corpo">
                  <Campo rotulo="Título" value={form.titulo} erro={erroTitulo} onChange={(e) => mudar('titulo', e.target.value)} />
                  <AreaDeTexto rotulo="Enunciado" linhas={5} value={form.enunciado} onChange={(e) => mudar('enunciado', e.target.value)} />
                </div>
              </section>

              <section className="pt-secao">
                <header>
                  <h2>Código</h2>
                  <p>O começo que o aluno recebe e a sua solução.</p>
                </header>
                <div className="pt-secao-corpo pt-colunas">
                  <AreaDeTexto
                    rotulo="Código inicial"
                    ajuda="O aluno começa com ele no editor."
                    className="pt-mono"
                    linhas={8}
                    spellCheck={false}
                    value={form.arquivo_inicial}
                    onChange={(e) => mudar('arquivo_inicial', e.target.value)}
                  />
                  <AreaDeTexto
                    rotulo="Gabarito"
                    ajuda="Só você vê. Precisa passar em todos os testes."
                    className="pt-mono"
                    linhas={8}
                    spellCheck={false}
                    value={form.gabarito}
                    onChange={(e) => mudar('gabarito', e.target.value)}
                  />
                </div>
              </section>

              <section className="pt-secao">
                <header>
                  <h2>Testes</h2>
                  <p>
                    {testes.length === 1 ? '1 teste' : `${testes.length} testes`}, {ocultos === 1 ? '1 oculto' : `${ocultos} ocultos`}. O aluno vê a entrada e a saída só
                    dos visíveis.
                  </p>
                </header>
                <div className="pt-secao-corpo">
                  <ol className="pt-testes">
                    <AnimatePresence initial={false}>
                      {testes.map((t, i) => (
                        <motion.li
                          key={t.chave}
                          layout="position"
                          initial={{ opacity: 0, height: 0 }}
                          animate={{ opacity: 1, height: 'auto' }}
                          exit={{ opacity: 0, height: 0 }}
                          transition={{ duration: 0.2, ease: MOLA }}
                        >
                          <div className="pt-teste">
                            <span className="pt-teste-n" aria-hidden>
                              {i + 1}
                            </span>
                            <Campo rotulo="Nome" value={t.nome} onChange={(e) => mudarTeste(t.chave, { nome: e.target.value })} />
                            <AreaDeTexto rotulo="Entrada" className="pt-mono" linhas={2} spellCheck={false} value={t.entrada} onChange={(e) => mudarTeste(t.chave, { entrada: e.target.value })} />
                            <AreaDeTexto rotulo="Saída esperada" className="pt-mono" linhas={2} spellCheck={false} value={t.saida} onChange={(e) => mudarTeste(t.chave, { saida: e.target.value })} />
                            <div className="pt-teste-fim">
                              <Marcar marcado={t.oculto} aoMudar={(v) => mudarTeste(t.chave, { oculto: v })}>
                                Oculto
                              </Marcar>
                              <BotaoIcone rotulo={`Tirar o teste ${i + 1}`} icone={<Trash2 size={15} />} className="perigo" onClick={() => tirarTeste(t)} />
                            </div>
                          </div>
                        </motion.li>
                      ))}
                    </AnimatePresence>
                  </ol>
                  <Botao
                    icone={<Plus size={15} />}
                    variante="fantasma"
                    className="pt-mais"
                    onClick={() => setTestes((l) => [...l, comChave({ nome: `teste ${l.length + 1}`, entrada: '', saida: '', oculto: true })])}
                  >
                    Mais um teste
                  </Botao>
                  <AreaDeTexto
                    rotulo="Testes em Gandr"
                    ajuda="Opcional: funções de teste que chamam o código do aluno."
                    className="pt-mono"
                    linhas={3}
                    spellCheck={false}
                    value={form.testes_gandr || ''}
                    onChange={(e) => mudar('testes_gandr', e.target.value)}
                  />
                </div>
              </section>

              <section className="pt-secao">
                <header>
                  <h2>Regras</h2>
                  <p>Limites do corretor e o que o aluno pode usar.</p>
                </header>
                <div className="pt-secao-corpo">
                  <div className="pt-colunas pt-colunas-3">
                    <Campo
                      rotulo="Tempo por teste"
                      type="number"
                      inputMode="numeric"
                      min={100}
                      max={60000}
                      placeholder="2000"
                      depois="ms"
                      value={form.limite_tempo_ms ?? ''}
                      onChange={(e) => mudar('limite_tempo_ms', Number(e.target.value) || undefined)}
                    />
                    <Campo
                      rotulo="Memória"
                      type="number"
                      inputMode="numeric"
                      min={16}
                      max={4096}
                      placeholder="256"
                      depois="MB"
                      value={form.limite_memoria_mb ?? ''}
                      onChange={(e) => mudar('limite_memoria_mb', Number(e.target.value) || undefined)}
                    />
                    <Campo
                      rotulo="Funções proibidas"
                      ajuda="Separadas por vírgula."
                      spellCheck={false}
                      value={form.funcoes_proibidas.join(', ')}
                      onChange={(e) =>
                        mudar(
                          'funcoes_proibidas',
                          e.target.value
                            .split(',')
                            .map((x) => x.trim().replace(/\(\)$/, ''))
                            .filter((x, i, v) => x || i === v.length - 1),
                        )
                      }
                    />
                  </div>
                  <div className="pc-campo">
                    <span className="pc-rotulo">Ajuda da IA para o aluno</span>
                    <Segmento rotulo="Ajuda da IA para o aluno" valor={form.ia || 'pistas'} opcoes={NIVEIS} aoMudar={(v) => mudar('ia', v)} />
                    <AnimatePresence mode="wait" initial={false}>
                      <motion.p key={form.ia || 'pistas'} className="pc-ajuda" initial={{ opacity: 0, y: -3 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0 }} transition={{ duration: 0.14 }}>
                        {NIVEL_EXPLICADO[form.ia || 'pistas'] ?? ''}
                      </motion.p>
                    </AnimatePresence>
                  </div>
                </div>
              </section>

              <AnimatePresence>{validacao && <ResultadoDaConferencia key="conferencia" v={validacao} vez={vez} />}</AnimatePresence>

              <div className="pt-barra-acoes">
                <AnimatePresence initial={false}>
                  {mudado && (
                    <motion.span className="pt-mudou" initial={{ opacity: 0, x: -4 }} animate={{ opacity: 1, x: 0 }} exit={{ opacity: 0 }} transition={{ duration: 0.16 }}>
                      <i aria-hidden /> Mudanças sem salvar
                    </motion.span>
                  )}
                </AnimatePresence>
                <Botao disabled={ocupado} onClick={() => void conferir()}>
                  <TextoDaAcao estado={conferindo.estado} certo="Passou em tudo">
                    Conferir no corretor
                  </TextoDaAcao>
                </Botao>
                <Botao type="submit" variante="primario" disabled={ocupado}>
                  <TextoDaAcao estado={salvando.estado} certo="Salvo">
                    {form.editavel ? 'Salvar' : 'Salvar na turma'}
                  </TextoDaAcao>
                </Botao>
              </div>
              {(salvando.erro || conferindo.erro) && !validacao && (
                <p className="pt-erro" role="alert">
                  {salvando.erro || conferindo.erro}
                </p>
              )}
            </form>
          </motion.div>
        )}
      </div>
    </div>
  );
}

function EsqueletoDoFormulario() {
  return (
    <div className="pt-form">
      <Esqueleto linhas={1} alto={52} />
      <Esqueleto linhas={2} alto={36} />
      <Esqueleto linhas={1} colunas={2} alto={160} />
      <Esqueleto linhas={3} colunas={3} alto={36} />
    </div>
  );
}

function ResultadoDaConferencia({ v, vez }: { v: Validacao; vez: number }) {
  const casos = v.casos || [];
  const passaram = casos.filter((c) => c.passou).length;
  return (
    <motion.section
      className={`pt-conferencia ${v.ok ? 'ok' : 'ruim'}`}
      initial={{ opacity: 0, height: 0 }}
      animate={{ opacity: 1, height: 'auto' }}
      exit={{ opacity: 0, height: 0 }}
      transition={{ duration: 0.24, ease: MOLA }}
      aria-live="polite"
    >
      <motion.div key={vez} className="pt-conferencia-dentro" initial={{ opacity: 0.35 }} animate={{ opacity: 1 }} transition={{ duration: 0.2 }}>
        <header>
          <h3>
            {v.ok
              ? `O gabarito passou nos ${casos.length} testes${v.nota !== undefined ? `, nota ${num(v.nota)} de ${num(v.maximo || 10)}` : ''}.`
              : v.erro || (casos.length ? `O gabarito passou em ${passaram} de ${casos.length} testes.` : 'O gabarito ainda não passa em tudo.')}
          </h3>
          {casos.length > 0 && (
            <Progresso
              rotulo="Testes do gabarito"
              maximo={casos.length}
              pedacos={[
                { valor: passaram, tom: 'verde', rotulo: 'passaram' },
                { valor: casos.length - passaram, tom: 'erro', rotulo: 'falharam' },
              ]}
            />
          )}
        </header>
        {(v.erros || []).length > 0 && (
          <ul className="pt-conferencia-erros">
            {v.erros!.map((e, i) => (
              <li key={i}>{e}</li>
            ))}
          </ul>
        )}
        {(v.avisos || []).length > 0 && (
          <ul className="pt-conferencia-avisos">
            {v.avisos!.map((e, i) => (
              <li key={i}>{e}</li>
            ))}
          </ul>
        )}
        {casos.length > 0 && (
          <ol className="pt-casos">
            {casos.map((c, i) => (
              <motion.li
                key={i}
                className={c.passou ? 'passou' : 'falhou'}
                initial={{ opacity: 0, x: -6 }}
                animate={{ opacity: 1, x: 0 }}
                transition={{ duration: 0.2, delay: Math.min(i, 12) * 0.035, ease: MOLA }}
              >
                <span className="pt-caso-sinal" aria-hidden>
                  {c.passou ? <Check size={13} strokeWidth={2.6} /> : <X size={13} strokeWidth={2.6} />}
                </span>
                <span className="pt-caso-nome">
                  {c.nome}
                  {c.oculto && <span className="pt-mudo"> oculto</span>}
                  <span className="so-leitor">{c.passou ? ', passou' : ', falhou'}</span>
                </span>
                {c.ms !== undefined && <span className="pt-mudo pt-num">{num(c.ms, 0)} ms</span>}
                {!c.passou && c.motivo && <span className="pt-caso-motivo">{c.motivo}</span>}
              </motion.li>
            ))}
          </ol>
        )}
      </motion.div>
    </motion.section>
  );
}

// ===== IA ===================================================================

const PLANO = [
  { valor: 'chatgpt', rotulo: 'ChatGPT pela sua conta' },
  { valor: 'claude-plano', rotulo: 'Claude pelo Claude Code' },
];

function preferenciasDoEditor() {
  try {
    return JSON.parse(localStorage.getItem('gandr.preferencias') || '{}') || {};
  } catch {
    return {};
  }
}

function ComIa({ inicio, base, receber }: { inicio: Inicio; base: Rascunho | null; receber: (r: Rascunho, v: Validacao, modo: Modo) => void }) {
  const [aberto, setAberto] = useState(false);
  const [modo, setModo] = useState<Modo>('novo');
  const [descricao, setDescricao] = useState('');
  const [andamento, setAndamento] = useState('');
  const [tentou, setTentou] = useState(false);
  const gerando = useAcao();
  const avisar = useAvisos();
  const prefs = useMemo(preferenciasDoEditor, []);
  const [provedor, setProvedor] = useState<string>(PLANO.some((p) => p.valor === prefs.iaProvedor) ? prefs.iaProvedor : 'chatgpt');
  useEffect(() => {
    if (!base && modo !== 'novo') setModo('novo');
  }, [base, modo]);
  const disponivel = PELO_APP || !!inicio.ia;
  const modos: { valor: Modo; rotulo: string }[] = base
    ? [
        { valor: 'novo', rotulo: 'Exercício novo' },
        { valor: 'variacao', rotulo: 'Variação deste' },
        { valor: 'testes', rotulo: 'Mais testes' },
      ]
    : [{ valor: 'novo', rotulo: 'Exercício novo' }];
  const falta = modo === 'novo' && !descricao.trim();

  const pronto = (tentativas: number, v: Validacao) => {
    avisar(
      v.ok
        ? { tipo: 'certo', texto: `Rascunho pronto em ${tentativas === 1 ? '1 tentativa' : `${tentativas} tentativas`}. O gabarito passou nos testes; revise antes de salvar.` }
        : { tipo: 'erro', texto: 'A IA não acertou o gabarito em 3 tentativas. O rascunho está no formulário com o que falhou.' },
    );
  };

  const gerar = () =>
    gerando.rodar(async () => {
      try {
        const baseJson = modo !== 'novo' && base ? base : undefined;
        if (!PELO_APP) {
          setAndamento('A IA do servidor está escrevendo. O corretor confere o gabarito a cada tentativa.');
          const r = await api<{ rascunho: Rascunho; validacao: Validacao; tentativas: number }>('POST', 'ia/exercicio', { modo, descricao, base: baseJson });
          receber(r.rascunho, r.validacao, modo);
          pronto(r.tentativas, r.validacao);
          return;
        }
        let anterior: Rascunho | undefined;
        let problemas: string[] | undefined;
        for (let t = 1; t <= 3; t++) {
          setAndamento(t === 1 ? 'Pedindo o rascunho à IA da sua conta.' : `O gabarito falhou. Pedindo a correção, tentativa ${t} de 3.`);
          const r = await iaDoApp({
            tipo: 'exercicio',
            nivel: 'completo',
            provedor,
            endereco: provedor === prefs.iaProvedor ? prefs.iaEndereco || '' : '',
            modelo: provedor === prefs.iaProvedor ? prefs.iaModelo || '' : '',
            exercicio: { modo, descricao, base: baseJson, anterior, problemas },
          });
          const v = await api<Validacao>('POST', 'exercicio/validar', r);
          if (v.ok || t === 3) {
            receber(r, v, modo);
            pronto(t, v);
            return;
          }
          anterior = r;
          problemas = v.erros || [v.erro || 'o gabarito falhou'];
        }
      } finally {
        setAndamento('');
      }
    });

  return (
    <Recolhivel
      titulo="Escrever com IA"
      sub={
        PELO_APP
          ? 'Pela sua conta do ChatGPT ou do Claude, neste computador.'
          : inicio.ia
            ? `${inicio.ia.nome}${inicio.ia.modelo ? `, ${inicio.ia.modelo}` : ''}, configurada no servidor.`
            : 'Desligada neste servidor.'
      }
      aberto={aberto}
      aoMudar={setAberto}
    >
      {!disponivel ? (
        <p className="pt-texto">
          Para usar a sua conta do ChatGPT ou do Claude, abra este painel no app do Gandr no seu computador. No servidor, a TI liga a IA na parte [ia] do turmas.toml, com
          uma chave de API ou um Ollama da faculdade.
        </p>
      ) : (
        <div className="pt-ia">
          {(PELO_APP || modos.length > 1) && (
            <div className="pt-ia-escolhas">
              {PELO_APP && <Segmento rotulo="Conta da IA" valor={provedor} opcoes={PLANO} aoMudar={setProvedor} />}
              {modos.length > 1 && <Segmento rotulo="O que pedir" valor={modo} opcoes={modos} aoMudar={setModo} />}
            </div>
          )}
          <AreaDeTexto
            rotulo={modo === 'testes' ? 'Que casos faltam' : modo === 'variacao' ? 'O que muda na variação' : 'O que o exercício treina'}
            ajuda={modo === 'novo' ? 'Uma frase basta: o assunto e o tipo de entrada.' : 'Opcional.'}
            erro={tentou && falta ? 'Diga o que o exercício treina.' : null}
            linhas={3}
            value={descricao}
            onChange={(e) => setDescricao(e.target.value)}
          />
          <div className="pt-ia-fim">
            <Botao
              disabled={gerando.andando}
              onClick={() => {
                setTentou(true);
                if (!falta) void gerar();
              }}
            >
              <TextoDaAcao estado={gerando.estado} certo="Rascunho pronto">
                {gerando.andando ? 'Escrevendo' : 'Gerar rascunho'}
              </TextoDaAcao>
            </Botao>
            <AnimatePresence mode="wait">
              {andamento ? (
                <motion.span key={andamento} className="pt-mudo" initial={{ opacity: 0, y: 3 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0 }} aria-live="polite">
                  {andamento}
                </motion.span>
              ) : gerando.erro ? (
                <motion.span key="erro" className="pt-erro" initial={{ opacity: 0 }} animate={{ opacity: 1 }} role="alert">
                  {gerando.erro}
                </motion.span>
              ) : null}
            </AnimatePresence>
          </div>
          <p className="pt-mudo pt-nota">
            A IA escreve o enunciado, o código inicial, os testes e o gabarito. O corretor roda o gabarito antes de o rascunho chegar aqui; se falhar, a IA tenta de novo, até 3
            vezes. Nada é salvo sem você revisar.
          </p>
        </div>
      )}
    </Recolhivel>
  );
}
