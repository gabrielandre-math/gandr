// Corrigir: a fila de uma atividade, aluno por aluno. À esquerda quem
// entregou, no meio o programa (com as tentativas, os testes e o Assistir do
// editor), à direita a nota e o retorno, com os comentários guardados. J e K
// passam de aluno; Ctrl+Enter (Command+Enter no Mac) salva e vai para o próximo.
import { useEffect, useMemo, useRef, useState } from 'react';
import { AnimatePresence, motion } from 'motion/react';
import { ChevronDown, Play, Rows3 } from 'lucide-react';
import { api } from './api';
import { linkDoTesteDeMesa, num, quando, useDados } from './comum';
import { linhaColorida } from './colorir';
import type { Destino } from './Mesa';
import type { AlunoNaFila, ComentarioGuardado, EntregaParaCorrigir, FilaDeCorrecao, Mesa } from './mesaApi';
import { AreaDeTexto, Atalho, Botao, Campo, Esqueleto, Estado, Marcar, Pessoa, Segmento, Selecao, TECLA_CMD, TextoDaAcao, useAcao, useAvisos, Vazio } from '../componentes/ui';

type Quem = 'avaliar' | 'entregaram' | 'todos';
const MOLA = [0.22, 1, 0.36, 1] as const;

export function Corrigir({ mesa, destino, ir, mudou }: { mesa: Mesa; destino: Destino; ir: (d: Destino) => void; mudou: () => void }) {
  const contaAvaliar = (id: number) => mesa.pendencias.avaliar.filter((p) => p.atividade === id).length;
  const inicial = destino.atividade ?? mesa.pendencias.avaliar[0]?.atividade ?? mesa.atividades.find((a) => a.tipo === 'exercicio')?.id ?? mesa.atividades[0]?.id;
  const atividade = mesa.atividades.find((a) => a.id === inicial);
  if (!atividade) {
    return (
      <section className="ms-parte">
        <header className="ms-cabeca">
          <h1>Corrigir</h1>
        </header>
        <Vazio
          titulo="Nenhuma atividade para corrigir"
          acao={
            <Botao variante="primario" tamanho="p" onClick={() => ir({ parte: 'atividades' })}>
              Publicar uma atividade
            </Botao>
          }
        >
          Quando a turma tiver uma atividade com entregas, a fila aparece aqui, aluno por aluno.
        </Vazio>
      </section>
    );
  }
  return (
    <section className="ms-parte ms-parte-larga">
      <header className="ms-cabeca">
        <div>
          <h1>Corrigir</h1>
          <p className="ms-sub">Confira a nota do corretor, mude se precisar e escreva o retorno.</p>
        </div>
        <Selecao
          rotulo="Atividade"
          valor={String(atividade.id)}
          aoMudar={(v) => ir({ parte: 'corrigir', atividade: Number(v) })}
          opcoes={mesa.atividades.map((a) => ({ valor: String(a.id), rotulo: a.titulo, nota: contaAvaliar(a.id) ? `${contaAvaliar(a.id)} para avaliar` : undefined }))}
        />
      </header>
      <Fila key={atividade.id} fotos={mesa.fotos ?? {}} atividadeId={atividade.id} maximo={atividade.nota_maxima} tipo={atividade.tipo} contaInicial={destino.conta} agora={mesa.agora} mudou={mudou} />
    </section>
  );
}

function situacaoNaFila(a: AlunoNaFila, maximo: number) {
  if (!a.entregas.length) return { texto: 'sem entrega', cls: 'ms-t-nao_abriu' };
  if (a.falta_avaliar) return { texto: 'avaliar à mão', cls: 'ms-t-avaliar' };
  const n = a.manual?.nota ?? a.calculada;
  if (a.manual) return { texto: `${num(n ?? 0)} de ${num(maximo)}, à mão`, cls: '' };
  return { texto: n === null ? 'sem nota' : `${num(n)} de ${num(maximo)}`, cls: n !== null && n >= maximo ? 'ms-t-completa' : '' };
}

function Fila({ fotos, atividadeId, maximo, tipo, contaInicial, agora, mudou }: { fotos: Record<string, string>; atividadeId: number; maximo: number; tipo: string; contaInicial?: number; agora: number; mudou: () => void }) {
  const fila = useDados(() => api<FilaDeCorrecao>('GET', `correcao?atividade=${atividadeId}`), [atividadeId]);
  const [quem, setQuem] = useState<Quem>('avaliar');
  const [conta, setConta] = useState<number | undefined>(contaInicial);
  const [direcao, setDirecao] = useState(1);
  // quem saiu de "avaliar" ao salvar fica na lista até trocar o filtro, para a lista não pular
  const [ficam, setFicam] = useState<Set<number>>(new Set());
  const d = fila.dados;
  const lista = useMemo(() => {
    // quem acabou de ser avaliado segue no mesmo lugar: a posição só anda para a frente
    const pesa = (a: AlunoNaFila) => Number(a.falta_avaliar || (quem === 'avaliar' && ficam.has(a.conta)));
    const todos = (d?.alunos ?? []).slice().sort((a, b) => pesa(b) - pesa(a) || a.nome.localeCompare(b.nome, 'pt-BR'));
    if (quem === 'avaliar') {
      const so = todos.filter((a) => a.falta_avaliar || ficam.has(a.conta));
      return so.length ? so : todos.filter((a) => a.entregas.length);
    }
    if (quem === 'entregaram') return todos.filter((a) => a.entregas.length);
    return todos;
  }, [d, quem, ficam]);
  const faltam = d?.alunos.filter((a) => a.falta_avaliar).length ?? 0;
  const entregaram = d?.alunos.filter((a) => a.entregas.length).length ?? 0;
  const atual = lista.find((a) => a.conta === conta) ?? (conta ? d?.alunos.find((a) => a.conta === conta) : undefined) ?? lista[0];
  const pos = atual ? lista.findIndex((a) => a.conta === atual.conta) : -1;
  const irPara = (c: number) => {
    const novo = lista.findIndex((a) => a.conta === c);
    setDirecao(novo >= pos ? 1 : -1);
    setConta(c);
  };
  const passar = (delta: number) => {
    if (!lista.length) return;
    const i = Math.max(0, Math.min(lista.length - 1, (pos < 0 ? 0 : pos) + delta));
    setDirecao(delta >= 0 ? 1 : -1);
    setConta(lista[i].conta);
  };
  const passarRef = useRef(passar);
  passarRef.current = passar;
  useEffect(() => {
    const tecla = (e: KeyboardEvent) => {
      if ((e.target as HTMLElement).closest('input, textarea, select, [role="combobox"]') || e.ctrlKey || e.metaKey || e.altKey) return;
      if (e.key === 'j' || e.key === 'ArrowDown') (e.preventDefault(), passarRef.current(1));
      if (e.key === 'k' || e.key === 'ArrowUp') (e.preventDefault(), passarRef.current(-1));
    };
    addEventListener('keydown', tecla);
    return () => removeEventListener('keydown', tecla);
  }, []);

  return (
    <Estado carregando={fila.carregando && !d} erro={fila.erro} tentar={fila.recarregar} esqueleto={<EsqueletoDaCorrecao />}>
      {d && (
        <div className="ms-correcao">
          <aside className="ms-quem">
            <Segmento
              rotulo="Quem mostrar"
              tamanho="p"
              valor={quem}
              aoMudar={(v) => {
                setQuem(v);
                setFicam(new Set());
              }}
              opcoes={[
                { valor: 'avaliar', rotulo: 'Avaliar', conta: faltam },
                { valor: 'entregaram', rotulo: 'Entregues', conta: entregaram },
                { valor: 'todos', rotulo: 'Todos', conta: d.alunos.length },
              ]}
            />
            <ol className="ms-quem-lista">
              <AnimatePresence initial={false}>
                {lista.map((a) => {
                  const s = situacaoNaFila(a, maximo);
                  const sel = atual?.conta === a.conta;
                  return (
                    <motion.li key={a.conta} layout="position" initial={{ opacity: 0, x: -6 }} animate={{ opacity: 1, x: 0 }} exit={{ opacity: 0, height: 0, transition: { duration: 0.18 } }} transition={{ duration: 0.22, ease: MOLA }}>
                      <button type="button" className={sel ? 'sel' : ''} aria-current={sel} onClick={() => irPara(a.conta)}>
                        {sel && <motion.span layoutId="ms-quem-sel" className="ms-quem-fundo" transition={{ type: 'spring', stiffness: 600, damping: 44 }} />}
                        <Pessoa nome={a.nome} chave={a.conta} foto={fotos[a.conta]} tamanho={26} />
                        <span className="ms-quem-texto">
                          <span>{a.nome}</span>
                          <motion.span key={s.texto} className={`ms-mudo ${s.cls}`} initial={{ opacity: 0, y: 3 }} animate={{ opacity: 1, y: 0 }}>
                            {s.texto}
                          </motion.span>
                        </span>
                      </button>
                    </motion.li>
                  );
                })}
              </AnimatePresence>
            </ol>
            <p className="ms-mudo ms-quem-teclas">
              <Atalho teclas={['J']} /> <Atalho teclas={['K']} /> passam de aluno
            </p>
          </aside>
          {atual ? (
            <AnimatePresence mode="popLayout" initial={false} custom={direcao}>
              <motion.div
                key={atual.conta}
                className="ms-correcao-aluno"
                custom={direcao}
                variants={{
                  entra: (dir: number) => ({ opacity: 0, y: dir * 18 }),
                  fica: { opacity: 1, y: 0 },
                  sai: (dir: number) => ({ opacity: 0, y: dir * -12, transition: { duration: 0.12 } }),
                }}
                initial="entra"
                animate="fica"
                exit="sai"
                transition={{ duration: 0.24, ease: MOLA }}
              >
                <UmAluno
                  foto={fotos[atual.conta]}
                  a={atual}
                  atividadeId={atividadeId}
                  maximo={maximo}
                  tipo={tipo}
                  agora={agora}
                  posicao={`${pos + 1} de ${lista.length}`}
                  proximo={() => passar(1)}
                  salvou={(c) => {
                    if (quem === 'avaliar') setFicam((f) => new Set(f).add(c));
                    fila.recarregar();
                    mudou();
                  }}
                />
              </motion.div>
            </AnimatePresence>
          ) : (
            <Vazio titulo="Ninguém entregou ainda">As entregas aparecem aqui assim que os alunos entregam pelo editor.</Vazio>
          )}
        </div>
      )}
    </Estado>
  );
}

function EsqueletoDaCorrecao() {
  return (
    <div className="ms-correcao">
      <aside className="ms-quem">
        <Esqueleto linhas={8} alto={26} />
      </aside>
      <div className="ms-correcao-aluno">
        <div className="ms-programa">
          <Esqueleto linhas={12} alto={13} />
        </div>
        <aside className="ms-nota">
          <Esqueleto linhas={4} alto={30} />
        </aside>
      </div>
    </div>
  );
}

function UmAluno({ foto, a, atividadeId, maximo, tipo, agora, posicao, proximo, salvou }: { foto?: string; a: AlunoNaFila; atividadeId: number; maximo: number; tipo: string; agora: number; posicao: string; proximo: () => void; salvou: (conta: number) => void }) {
  const [entregaId, setEntregaId] = useState<number | null>(a.melhor ?? a.entregas[0]?.id ?? null);
  const e = useDados(() => (entregaId ? api<EntregaParaCorrigir>('GET', `corrigir?id=${entregaId}`) : Promise.resolve(null)), [entregaId]);
  const ent = e.dados;
  const indice = a.entregas.findIndex((x) => x.id === entregaId);
  return (
    <>
      <div className="ms-programa">
        <div className="ms-programa-topo">
          <Pessoa nome={a.nome} chave={a.conta} foto={foto} tamanho={36} />
          <div className="ms-programa-quem">
            <h2>{a.nome}</h2>
            <span className="ms-mudo">
              {a.matricula ? `matrícula ${a.matricula}, ` : ''}
              {posicao}
            </span>
          </div>
          {a.entregas.length > 1 && (
            <Segmento
              rotulo="Tentativas"
              tamanho="p"
              valor={String(entregaId)}
              aoMudar={(v) => setEntregaId(Number(v))}
              opcoes={a.entregas
                .slice()
                .reverse()
                .map((x, i) => ({ valor: String(x.id), rotulo: `${tipo === 'prova' ? 'Questão' : 'Tentativa'} ${i + 1}${x.id === a.melhor && tipo !== 'prova' ? ', vale' : ''}` }))}
            />
          )}
        </div>
        {!a.entregas.length ? (
          <Vazio titulo={`${a.nome.split(' ')[0]} não entregou`}>Não há programa para corrigir nesta atividade.</Vazio>
        ) : (
          <Estado carregando={e.carregando && !ent} erro={e.erro} tentar={e.recarregar} esqueleto={<Esqueleto linhas={12} alto={13} />}>
            {ent && <Programa key={ent.id} ent={ent} nome={a.nome} agora={agora} tentativa={a.entregas.length - indice} />}
          </Estado>
        )}
      </div>
      <Nota a={a} atividadeId={atividadeId} maximo={maximo} agora={agora} proximo={proximo} salvou={() => salvou(a.conta)} temEntrega={!!a.entregas.length} />
    </>
  );
}

function Programa({ ent, nome, agora, tentativa }: { ent: EntregaParaCorrigir; nome: string; agora: number; tentativa: number }) {
  const [abrindo, setAbrindo] = useState('');
  const casos = ent.detalhes?.casos ?? [];
  const falhas = casos.filter((c) => !c.passou);
  const passaram = casos.length - falhas.length;
  const erros = ent.detalhes?.erros ?? [];
  const linhasComErro = new Map(erros.filter((x) => x.linha).map((x) => [x.linha!, x.codigo]));
  const linhas = ent.codigo.replace(/\n$/, '').split('\n');
  const falta = (ent.detalhes?.observacoes ?? []).find((o) => o.startsWith('falta avaliar à mão'));
  const abrir = async (aba: 'assistir' | 'mesa') => {
    setAbrindo(aba);
    const entrada = falhas[0]?.entrada ?? casos[0]?.entrada ?? '';
    const link = await linkDoTesteDeMesa(ent.codigo, entrada, `Entrega de ${nome}, tentativa ${tentativa}`);
    setAbrindo('');
    if (link) window.open(aba === 'assistir' ? `${link}&assistir=1` : link, '_blank', 'noopener');
  };
  return (
    <>
      <div className="ms-programa-meta">
        <span>
          Entregue {quando(ent.quando, agora)}
          {ent.nota !== null && (
            <>
              , corretor deu <b>{num(ent.nota)}</b> de {num(ent.maximo ?? 10)}
            </>
          )}
          {ent.nota_final !== null && ent.nota !== null && ent.nota_final < ent.nota - 1e-9 && <>, vale {num(ent.nota_final)} com o desconto do atraso</>}
        </span>
        <span className="ms-acoes">
          <Botao tamanho="p" icone={<Play size={13} fill="currentColor" />} carregando={abrindo === 'assistir'} onClick={() => void abrir('assistir')} title="Abre o programa no editor, já tocando no Assistir">
            Assistir
          </Botao>
          <Botao tamanho="p" variante="fantasma" icone={<Rows3 size={13} />} carregando={abrindo === 'mesa'} onClick={() => void abrir('mesa')}>
            Teste de mesa
          </Botao>
        </span>
      </div>
      {falta && <p className="ms-aviso-linha">Falta avaliar à mão: {falta.replace('falta avaliar à mão: ', '')}.</p>}
      <pre className="ms-codigo" aria-label={`Programa de ${nome}`}>
        {linhas.map((l, i) => (
          <div key={i} className={linhasComErro.has(i + 1) ? 'erro' : ''}>
            <span className="ms-num">{i + 1}</span>
            <code>{linhaColorida(l) as any}</code>
            {linhasComErro.has(i + 1) && <span className="ms-erro-na-linha">{linhasComErro.get(i + 1)}</span>}
          </div>
        ))}
      </pre>
      {casos.length > 0 && (
        <div className="ms-testes">
          <div className="ms-testes-topo">
            <h3>
              Testes: {passaram} de {casos.length} passaram
            </h3>
            <span className="ms-testes-barra">
              {casos.map((c, k) => (
                <motion.i key={c.nome} className={c.passou ? 'passou' : 'falhou'} initial={{ scaleY: 0 }} animate={{ scaleY: 1 }} transition={{ delay: 0.04 * k, duration: 0.2, ease: MOLA }} title={c.nome} />
              ))}
            </span>
          </div>
          <ul>
            {[...falhas, ...casos.filter((c) => c.passou)].map((c, k) => (
              <motion.li key={c.nome} className={c.passou ? 'passou' : 'falhou'} initial={{ opacity: 0, y: 6 }} animate={{ opacity: 1, y: 0 }} transition={{ delay: 0.05 * k, duration: 0.22, ease: MOLA }}>
                <Caso c={c} aberto={!c.passou && falhas.indexOf(c) < 2} />
              </motion.li>
            ))}
          </ul>
        </div>
      )}
      {erros.length > 0 && !casos.length && (
        <p className="ms-aviso-linha">
          Não compilou: {erros.map((x) => `${x.codigo}${x.linha ? ` na linha ${x.linha}` : ''}`).join(', ')}.
        </p>
      )}
    </>
  );
}

type CasoDeTeste = NonNullable<NonNullable<EntregaParaCorrigir['detalhes']>['casos']>[number];

function Caso({ c, aberto: inicial }: { c: CasoDeTeste; aberto: boolean }) {
  const [aberto, setAberto] = useState(inicial);
  return (
    <>
      <button type="button" className="ms-caso-linha" aria-expanded={aberto} onClick={() => setAberto(!aberto)}>
        <span className={c.passou ? 'ms-t-completa' : 'ms-t-travou'}>{c.passou ? 'passou' : 'falhou'}</span>
        <span className="ms-caso-nome">{c.nome}</span>
        {c.oculto && <span className="ms-mudo">oculto</span>}
        <motion.span className="ms-caso-seta" animate={{ rotate: aberto ? 180 : 0 }} transition={{ duration: 0.2 }}>
          <ChevronDown size={14} />
        </motion.span>
      </button>
      <AnimatePresence initial={false}>
        {aberto && (
          <motion.div className="ms-caso-corpo" initial={{ height: 0, opacity: 0 }} animate={{ height: 'auto', opacity: 1 }} exit={{ height: 0, opacity: 0 }} transition={{ duration: 0.22, ease: MOLA }}>
            <div className="ms-caso">
              <div>
                <span className="ms-mudo">Entrada</span>
                <pre>{c.entrada || '(nenhuma)'}</pre>
              </div>
              <div>
                <span className="ms-mudo">Esperado</span>
                <pre>{c.esperado}</pre>
              </div>
              <div>
                <span className="ms-mudo">Saiu</span>
                <pre>{c.obtido || c.motivo || '(nada)'}</pre>
              </div>
            </div>
            {!c.passou && c.motivo && <p className="ms-mudo">{c.motivo}</p>}
          </motion.div>
        )}
      </AnimatePresence>
    </>
  );
}

function Nota({ a, atividadeId, maximo, agora, proximo, salvou, temEntrega }: { a: AlunoNaFila; atividadeId: number; maximo: number; agora: number; proximo: () => void; salvou: () => void; temEntrega: boolean }) {
  const comentarios = useDados(() => api<{ comentarios: ComentarioGuardado[] }>('GET', 'comentarios'), []);
  const [nota, setNota] = useState(a.manual ? String(a.manual.nota).replace('.', ',') : a.calculada !== null ? String(num(a.calculada, 2)) : '');
  const [retorno, setRetorno] = useState('');
  const [guardar, setGuardar] = useState(false);
  const [tentou, setTentou] = useState(false);
  const acao = useAcao();
  const voltando = useAcao();
  const avisar = useAvisos();
  const campo = useRef<HTMLTextAreaElement>(null);
  const valor = Number(nota.replace(',', '.'));
  const notaValida = nota.trim() !== '' && Number.isFinite(valor) && valor >= 0 && valor <= maximo;
  const retornoValido = retorno.trim().length >= 3;
  const muda = a.manual ? valor !== a.manual.nota : a.calculada === null || Math.abs(valor - a.calculada) > 1e-9;
  const termo = retorno.trim().toLowerCase();
  const sugestoes = (comentarios.dados?.comentarios ?? []).filter((c) => !termo || c.texto.toLowerCase().includes(termo.split(/\s+/).pop() || '')).slice(0, 5);
  const primeiro = a.nome.split(' ')[0];

  const salvar = async (ir: boolean) => {
    if (!temEntrega) return;
    setTentou(true);
    if (!notaValida || !retornoValido) return;
    const antes = a.manual;
    const ok = await acao.rodar(async () => {
      await api('POST', 'nota', { atividade: atividadeId, conta: a.conta, nota: valor, motivo: retorno.trim() });
      if (guardar) await api('POST', 'comentarios', { texto: retorno.trim() }).catch(() => {});
      return true;
    });
    if (!ok) return;
    avisar({
      tipo: 'certo',
      texto: (
        <>
          Nota <b>{num(valor)}</b> salva para {primeiro}
        </>
      ),
      desfazer: async () => {
        await api('POST', 'nota', antes ? { atividade: atividadeId, conta: a.conta, nota: antes.nota, motivo: antes.motivo } : { atividade: atividadeId, conta: a.conta, nota: null, motivo: 'Desfeito: voltou para a nota do corretor.' });
        avisar({ texto: `A nota de ${primeiro} voltou a ser a de antes.` });
        salvou();
      },
    });
    salvou();
    if (ir) setTimeout(proximo, 260);
  };
  const voltar = () =>
    voltando.rodar(async () => {
      await api('POST', 'nota', { atividade: atividadeId, conta: a.conta, nota: null, motivo: retorno.trim().length >= 3 ? retorno.trim() : 'Voltei para a nota do corretor.' });
      salvou();
      avisar({ tipo: 'certo', texto: `${primeiro} voltou para a nota do corretor` });
    });
  const usar = (c: ComentarioGuardado) => {
    setRetorno((r) => (r.trim() ? `${r.trim()} ${c.texto}` : c.texto));
    void api('POST', 'comentarios/usar', { id: c.id }).catch(() => {});
    campo.current?.focus();
  };

  return (
    <aside className="ms-nota">
      <div className="ms-nota-corretor">
        <span className="ms-mudo">Pelo corretor</span>
        <strong>{a.calculada === null ? 'sem nota' : `${num(a.calculada)} de ${num(maximo)}`}</strong>
      </div>
      <AnimatePresence initial={false}>
        {a.manual && (
          <motion.div className="ms-nota-manual" initial={{ opacity: 0, height: 0 }} animate={{ opacity: 1, height: 'auto' }} exit={{ opacity: 0, height: 0 }} transition={{ duration: 0.22, ease: MOLA }}>
            <span className="ms-mudo">
              Valendo, à mão: <b>{num(a.manual.nota)}</b>, por {a.manual.autor} {quando(a.manual.quando, agora)}
            </span>
            <p>{a.manual.motivo}</p>
            <button type="button" className="ms-link" onClick={() => void voltar()} disabled={voltando.andando}>
              {voltando.andando ? 'Voltando...' : 'Voltar para a nota do corretor'}
            </button>
          </motion.div>
        )}
      </AnimatePresence>
      <form
        className="ms-nota-form"
        onSubmit={(ev) => {
          ev.preventDefault();
          void salvar(true);
        }}
        onKeyDown={(ev) => {
          if ((ev.ctrlKey || ev.metaKey) && ev.key === 'Enter') {
            ev.preventDefault();
            void salvar(true);
          }
        }}
      >
        <Campo
          rotulo="Nota"
          inputMode="decimal"
          value={nota}
          onChange={(ev) => setNota(ev.target.value)}
          disabled={!temEntrega}
          depois={`de ${num(maximo)}`}
          erro={nota.trim() !== '' && !notaValida ? `Uma nota de 0 a ${num(maximo)}.` : tentou && !nota.trim() ? 'Falta a nota.' : null}
        />
        <AreaDeTexto
          ref={campo}
          rotulo="Retorno para o aluno"
          linhas={4}
          maxLength={300}
          contador
          value={retorno}
          onChange={(ev) => setRetorno(ev.target.value)}
          disabled={!temEntrega}
          placeholder="O que está bom, o que mudar e onde olhar no código"
          erro={tentou && !retornoValido ? `Escreva o retorno para ${primeiro}: ele aparece junto com a nota.` : null}
          ajuda="O aluno lê nas notas dele."
        />
        {sugestoes.length > 0 && temEntrega && (
          <div className="ms-guardados">
            <span className="ms-mudo">Comentários guardados</span>
            <ul>
              {sugestoes.map((c) => (
                <li key={c.id}>
                  <button type="button" onClick={() => usar(c)}>
                    {c.texto}
                    {c.usos > 0 && <span className="ms-mudo"> {c.usos}x</span>}
                  </button>
                </li>
              ))}
            </ul>
          </div>
        )}
        <Marcar marcado={guardar} aoMudar={setGuardar} desligado={!temEntrega}>
          Guardar este retorno para outros alunos
        </Marcar>
        <div className="ms-nota-botoes">
          <Botao type="submit" variante="primario" disabled={!temEntrega || acao.andando} className={acao.estado === 'certo' ? 'certo' : ''}>
            <TextoDaAcao estado={acao.estado} certo="Salvo">
              Salvar e ir para o próximo
            </TextoDaAcao>
          </Botao>
          <Botao tamanho="p" variante="fantasma" disabled={!temEntrega || acao.andando} onClick={() => void salvar(false)}>
            Só salvar
          </Botao>
        </div>
        {acao.erro && <p className="ms-erro">{acao.erro}</p>}
        <p className="ms-mudo ms-dica-tecla">
          <Atalho teclas={[TECLA_CMD, 'Enter']} />
          <span>salva e passa{!muda && notaValida ? '. A nota é a mesma do corretor.' : ''}</span>
        </p>
      </form>
    </aside>
  );
}
