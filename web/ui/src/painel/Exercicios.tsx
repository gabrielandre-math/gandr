// O banco de exercícios da turma: criar e editar um exercício (enunciado,
// código inicial, gabarito, testes visíveis e ocultos, limites, nível de IA e
// funções proibidas), conferir no corretor do Gandr e salvar na pasta da
// turma. A IA escreve rascunhos (no servidor, com chave de API ou Ollama; no
// app, também pela conta do plano), e nada é salvo sem passar no corretor.
import { useEffect, useState } from 'react';
import { AnimatePresence, motion } from 'motion/react';
import { api, iaDoApp, PELO_APP, type Inicio, type Rascunho, type Validacao } from './api';
import { num, Segmentos, Situacao } from './comum';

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

const NIVEIS = [
  { valor: 'nada', rotulo: 'Nada' },
  { valor: 'pistas', rotulo: 'Pistas' },
  { valor: 'medio', rotulo: 'Médio' },
  { valor: 'completo', rotulo: 'Completo' },
];

type Modo = 'novo' | 'variacao' | 'testes';

export function AbaExercicios({ inicio, recarregar }: { inicio: Inicio; recarregar: () => void }) {
  const [sel, setSel] = useState<string | null>(null);
  const [form, setForm] = useState<Rascunho>(VAZIO);
  const [carregando, setCarregando] = useState(false);
  const [erro, setErro] = useState('');
  const [validacao, setValidacao] = useState<Validacao | null>(null);
  const [estado, setEstado] = useState('');
  const [ocupado, setOcupado] = useState(false);
  const daTurma = inicio.exercicios.filter((e) => e.da_turma);
  const doServidor = inicio.exercicios.filter((e) => !e.da_turma);

  const abrir = async (id: string | null) => {
    setSel(id);
    setValidacao(null);
    setEstado('');
    setErro('');
    if (!id) {
      setForm(VAZIO);
      return;
    }
    setCarregando(true);
    try {
      setForm({
        ...VAZIO,
        ...(await api<Rascunho>('GET', `exercicio?id=${encodeURIComponent(id)}`)),
      });
    } catch (e) {
      setErro((e as Error).message);
    } finally {
      setCarregando(false);
    }
  };

  const conferir = async () => {
    setOcupado(true);
    setEstado('Rodando o gabarito nos testes...');
    try {
      const v = await api<Validacao>('POST', 'exercicio/validar', form);
      setValidacao(v);
      setEstado('');
    } catch (e) {
      setEstado((e as Error).message);
    } finally {
      setOcupado(false);
    }
  };

  const salvar = async () => {
    setOcupado(true);
    setEstado('Conferindo e salvando...');
    try {
      const r = await api<{
        salvo: boolean;
        id?: string;
        validacao: Validacao;
      }>('POST', 'exercicio/salvar', {
        rascunho: form,
        id: form.editavel ? sel : undefined,
      });
      setValidacao(r.validacao);
      if (r.salvo && r.id) {
        setEstado(`Salvo no banco da turma como ${r.id}. Ele já aparece na lista de exercícios ao criar uma atividade na turma.`);
        setSel(r.id);
        setForm((f) => ({ ...f, id: r.id, editavel: true }));
        recarregar();
      } else setEstado('Não salvei: o gabarito precisa passar em todos os testes.');
    } catch (e) {
      setEstado((e as Error).message);
    } finally {
      setOcupado(false);
    }
  };

  const mudar = <K extends keyof Rascunho>(k: K, v: Rascunho[K]) => setForm((f) => ({ ...f, [k]: v }));

  return (
    <div className="pn-exercicios">
      <aside className="pn-banco" aria-label="Banco de exercícios">
        <button type="button" className={`bt bt-primario pn-novo ${sel === null ? 'ativo' : ''}`} onClick={() => abrir(null)}>
          Novo exercício
        </button>
        <h2 className="pn-h3">Desta turma</h2>
        {daTurma.length === 0 ? (
          <p className="pn-texto-3">Nenhum ainda.</p>
        ) : (
          <ul>
            {daTurma.map((e) => (
              <li key={e.id}>
                <button type="button" className={sel === e.id ? 'ativo' : ''} onClick={() => abrir(e.id)}>
                  {e.titulo}
                </button>
              </li>
            ))}
          </ul>
        )}
        <h2 className="pn-h3">Do servidor</h2>
        <p className="pn-texto-3 pn-nota">Editar um destes salva uma cópia na turma.</p>
        <ul>
          {doServidor.map((e) => (
            <li key={e.id}>
              <button type="button" className={sel === e.id ? 'ativo' : ''} onClick={() => abrir(e.id)}>
                {e.titulo}
              </button>
            </li>
          ))}
        </ul>
      </aside>
      <div className="pn-editor-ex">
        <Situacao carregando={carregando} erro={erro}>
          <ComIa
            inicio={inicio}
            base={sel ? form : null}
            receber={(r, v, modo) => {
              setForm((f) => ({
                ...VAZIO,
                ...r,
                id: modo === 'testes' ? f.id : undefined,
                editavel: modo === 'testes' ? f.editavel : false,
              }));
              if (modo !== 'testes') setSel(null);
              setValidacao(v);
            }}
          />
          <form className="pn-form" onSubmit={(e) => e.preventDefault()}>
            <label className="pn-campo">
              <span>Título</span>
              <input value={form.titulo} onChange={(e) => mudar('titulo', e.target.value)} />
            </label>
            <label className="pn-campo">
              <span>Enunciado</span>
              <textarea rows={6} value={form.enunciado} onChange={(e) => mudar('enunciado', e.target.value)} />
            </label>
            <div className="pn-duas">
              <label className="pn-campo">
                <span>Código inicial (o aluno começa com ele)</span>
                <textarea className="pn-mono" rows={10} spellCheck={false} value={form.arquivo_inicial} onChange={(e) => mudar('arquivo_inicial', e.target.value)} />
              </label>
              <label className="pn-campo">
                <span>Gabarito (só o professor vê; precisa passar nos testes)</span>
                <textarea className="pn-mono" rows={10} spellCheck={false} value={form.gabarito} onChange={(e) => mudar('gabarito', e.target.value)} />
              </label>
            </div>
            <fieldset className="pn-testes">
              <legend>Testes de entrada e saída</legend>
              <div className="pn-teste pn-teste-cabeca" aria-hidden>
                <span>Nome</span>
                <span>Entrada</span>
                <span>Saída esperada</span>
                <span>Oculto</span>
                <span />
              </div>
              <AnimatePresence initial={false}>
                {form.testes.map((t, i) => (
                  <motion.div key={i} className="pn-teste" initial={{ opacity: 0, height: 0 }} animate={{ opacity: 1, height: 'auto' }} exit={{ opacity: 0, height: 0 }}>
                    <input
                      aria-label={`Nome do teste ${i + 1}`}
                      value={t.nome}
                      onChange={(e) =>
                        mudar(
                          'testes',
                          form.testes.map((x, j) => (j === i ? { ...x, nome: e.target.value } : x)),
                        )
                      }
                    />
                    <textarea
                      aria-label={`Entrada do teste ${i + 1}`}
                      className="pn-mono"
                      rows={2}
                      spellCheck={false}
                      value={t.entrada}
                      onChange={(e) =>
                        mudar(
                          'testes',
                          form.testes.map((x, j) => (j === i ? { ...x, entrada: e.target.value } : x)),
                        )
                      }
                    />
                    <textarea
                      aria-label={`Saída esperada do teste ${i + 1}`}
                      className="pn-mono"
                      rows={2}
                      spellCheck={false}
                      value={t.saida}
                      onChange={(e) =>
                        mudar(
                          'testes',
                          form.testes.map((x, j) => (j === i ? { ...x, saida: e.target.value } : x)),
                        )
                      }
                    />
                    <input
                      type="checkbox"
                      aria-label={`Teste ${i + 1} oculto`}
                      checked={t.oculto}
                      onChange={(e) =>
                        mudar(
                          'testes',
                          form.testes.map((x, j) => (j === i ? { ...x, oculto: e.target.checked } : x)),
                        )
                      }
                    />
                    <button
                      type="button"
                      className="bt bt-fantasma bt-p"
                      onClick={() =>
                        mudar(
                          'testes',
                          form.testes.filter((_, j) => j !== i),
                        )
                      }
                    >
                      Tirar
                    </button>
                  </motion.div>
                ))}
              </AnimatePresence>
              <button
                type="button"
                className="bt bt-secundario bt-p"
                onClick={() =>
                  mudar('testes', [
                    ...form.testes,
                    {
                      nome: `teste ${form.testes.length + 1}`,
                      entrada: '',
                      saida: '',
                      oculto: true,
                    },
                  ])
                }
              >
                Mais um teste
              </button>
            </fieldset>
            <label className="pn-campo">
              <span>Testes em Gandr (opcional: funções de teste que chamam o código do aluno)</span>
              <textarea className="pn-mono" rows={4} spellCheck={false} value={form.testes_gandr || ''} onChange={(e) => mudar('testes_gandr', e.target.value)} />
            </label>
            <div className="pn-limites">
              <label className="pn-campo">
                <span>Tempo por teste (ms)</span>
                <input
                  type="number"
                  min={100}
                  max={60000}
                  placeholder="2000 (padrão)"
                  value={form.limite_tempo_ms ?? ''}
                  onChange={(e) => mudar('limite_tempo_ms', Number(e.target.value) || undefined)}
                />
              </label>
              <label className="pn-campo">
                <span>Memória (MB)</span>
                <input
                  type="number"
                  min={16}
                  max={4096}
                  placeholder="256 (padrão)"
                  value={form.limite_memoria_mb ?? ''}
                  onChange={(e) => mudar('limite_memoria_mb', Number(e.target.value) || undefined)}
                />
              </label>
              <label className="pn-campo">
                <span>Funções proibidas</span>
                <input
                  value={form.funcoes_proibidas.join(', ')}
                  spellCheck={false}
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
              </label>
            </div>
            <div className="pn-campo">
              <span>Ajuda da IA para o aluno neste exercício</span>
              <Segmentos rotulo="Ajuda da IA" valor={form.ia || 'pistas'} opcoes={NIVEIS} mudar={(v) => mudar('ia', v)} />
            </div>
            <div className="pn-linha-acoes">
              <button type="button" className="bt bt-secundario" disabled={ocupado} onClick={conferir}>
                Conferir no corretor
              </button>
              <button type="button" className="bt bt-primario" disabled={ocupado || !form.titulo.trim()} onClick={salvar}>
                {form.editavel ? 'Salvar' : 'Salvar na turma'}
              </button>
              {estado && (
                <span className="pn-texto-2" aria-live="polite">
                  {estado}
                </span>
              )}
            </div>
            {validacao && <ResultadoDaConferencia v={validacao} />}
          </form>
        </Situacao>
      </div>
    </div>
  );
}

function ResultadoDaConferencia({ v }: { v: Validacao }) {
  const casos = v.casos || [];
  return (
    <motion.section className={`pn-conferencia ${v.ok ? 'ok' : 'ruim'}`} initial={{ opacity: 0, y: 6 }} animate={{ opacity: 1, y: 0 }} aria-live="polite">
      <h3>
        {v.ok
          ? `O gabarito passou em todos os ${casos.length} testes${v.nota !== undefined ? `, nota ${num(v.nota)} de ${num(v.maximo || 10)}` : ''}.`
          : v.erro || 'O gabarito ainda não passa em tudo.'}
      </h3>
      {(v.erros || []).length > 0 && (
        <ul className="pn-lista-erros">
          {v.erros!.map((e, i) => (
            <li key={i}>{e}</li>
          ))}
        </ul>
      )}
      {(v.avisos || []).length > 0 && (
        <ul className="pn-lista-avisos">
          {v.avisos!.map((e, i) => (
            <li key={i}>{e}</li>
          ))}
        </ul>
      )}
      {casos.length > 0 && (
        <ol className="pn-casos-curtos">
          {casos.map((c, i) => (
            <li key={i} className={c.passou ? 'passou' : 'falhou'}>
              <span className={c.passou ? 'pn-ok' : 'pn-ruim'}>{c.passou ? 'passou' : 'falhou'}</span> {c.nome}
              {c.oculto ? ' (oculto)' : ''}
              {c.ms !== undefined && <span className="pn-texto-3"> em {num(c.ms, 0)} ms</span>}
              {!c.passou && c.motivo && <span className="pn-motivo">{c.motivo}</span>}
            </li>
          ))}
        </ol>
      )}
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
  const [estado, setEstado] = useState('');
  const [indo, setIndo] = useState(false);
  const prefs = preferenciasDoEditor();
  const [provedor, setProvedor] = useState<string>(PLANO.some((p) => p.valor === prefs.iaProvedor) ? prefs.iaProvedor : 'chatgpt');
  useEffect(() => {
    if (!base && modo !== 'novo') setModo('novo');
  }, [base, modo]);
  const disponivel = PELO_APP || !!inicio.ia;
  const modos: { valor: Modo; rotulo: string }[] = base
    ? [
        { valor: 'novo', rotulo: 'Exercício novo' },
        { valor: 'variacao', rotulo: 'Variação deste' },
        { valor: 'testes', rotulo: 'Mais testes para este' },
      ]
    : [{ valor: 'novo', rotulo: 'Exercício novo' }];

  const gerar = async () => {
    setIndo(true);
    try {
      const baseJson = modo !== 'novo' && base ? base : undefined;
      if (!PELO_APP) {
        setEstado('A IA do servidor está escrevendo; o corretor confere o gabarito a cada tentativa...');
        const r = await api<{
          rascunho: Rascunho;
          validacao: Validacao;
          tentativas: number;
        }>('POST', 'ia/exercicio', {
          modo,
          descricao,
          base: baseJson,
        });
        receber(r.rascunho, r.validacao, modo);
        setEstado(
          r.validacao.ok
            ? `Rascunho pronto em ${r.tentativas === 1 ? '1 tentativa' : `${r.tentativas} tentativas`}; o gabarito passou nos testes. Revise antes de salvar.`
            : 'A IA não acertou o gabarito em 3 tentativas. O rascunho está no formulário com o que falhou.',
        );
        return;
      }
      let anterior: Rascunho | undefined;
      let problemas: string[] | undefined;
      for (let t = 1; t <= 3; t++) {
        setEstado(t === 1 ? 'Pedindo o rascunho à IA da sua conta...' : `O gabarito falhou; pedindo a correção (tentativa ${t} de 3)...`);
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
          setEstado(
            v.ok
              ? `Rascunho pronto em ${t === 1 ? '1 tentativa' : `${t} tentativas`}; o gabarito passou nos testes. Revise antes de salvar.`
              : 'A IA não acertou o gabarito em 3 tentativas. O rascunho está no formulário com o que falhou.',
          );
          return;
        }
        anterior = r;
        problemas = v.erros || [v.erro || 'o gabarito falhou'];
      }
    } catch (e) {
      setEstado((e as Error).message);
    } finally {
      setIndo(false);
    }
  };

  return (
    <section className={`pn-ia ${aberto ? 'aberta' : ''}`}>
      <button type="button" className="pn-ia-abrir" aria-expanded={aberto} onClick={() => setAberto(!aberto)}>
        <strong>Escrever com IA</strong>
        <span className="pn-texto-2">
          {PELO_APP
            ? 'Pela sua conta do ChatGPT ou do Claude, neste computador.'
            : inicio.ia
              ? `${inicio.ia.nome}${inicio.ia.modelo ? `, ${inicio.ia.modelo}` : ''}, configurada no servidor.`
              : 'Desligada neste servidor.'}
        </span>
      </button>
      <AnimatePresence initial={false}>
        {aberto && (
          <motion.div className="pn-ia-corpo" initial={{ opacity: 0, height: 0 }} animate={{ opacity: 1, height: 'auto' }} exit={{ opacity: 0, height: 0 }}>
            {!disponivel ? (
              <p className="pn-texto-2">
                Para usar a sua conta do ChatGPT ou do Claude, abra este painel no app do Gandr no seu computador (botão Ligar o app do computador, no alto). No servidor,
                a TI liga a IA na parte [ia] do turmas.toml, com uma chave de API ou um Ollama da faculdade.
              </p>
            ) : (
              <>
                {PELO_APP && <Segmentos rotulo="Conta da IA" valor={provedor} opcoes={PLANO} mudar={setProvedor} />}
                {modos.length > 1 && <Segmentos rotulo="O que pedir" valor={modo} opcoes={modos} mudar={setModo} />}
                <label className="pn-campo">
                  <span>
                    {modo === 'testes' ? 'Que casos faltam (opcional)' : modo === 'variacao' ? 'O que muda na variação (opcional)' : 'O que o exercício treina'}
                  </span>
                  <textarea rows={3} value={descricao} onChange={(e) => setDescricao(e.target.value)} />
                </label>
                <div className="pn-linha-acoes">
                  <button type="button" className="bt bt-primario" disabled={indo || (modo === 'novo' && !descricao.trim())} onClick={gerar}>
                    {indo ? 'Escrevendo...' : 'Gerar rascunho'}
                  </button>
                  {estado && (
                    <span className="pn-texto-2" aria-live="polite">
                      {estado}
                    </span>
                  )}
                </div>
                <p className="pn-texto-3 pn-nota">
                  A IA escreve o enunciado, o código inicial, os testes e o gabarito. O corretor do Gandr roda o gabarito nos testes antes de o rascunho chegar aqui; se
                  falhar, a IA recebe o erro e tenta de novo, até 3 vezes. Nada é salvo sem você revisar.
                </p>
              </>
            )}
          </motion.div>
        )}
      </AnimatePresence>
    </section>
  );
}
