// Visão geral: o que espera pelo professor agora e a grade aluno por
// atividade, com a situação escrita em cada célula. A legenda das marcas fica
// no botão de ajuda ao lado da busca.
import { useMemo, useState } from 'react';
import { motion } from 'motion/react';
import { CircleHelp, Search } from 'lucide-react';
import { Botao, Campo, MenuConteudo, MenuGatilho, MenuRaiz, Numero, Pessoa, Progresso, Segmento, Vazio } from '../componentes/ui';
import type { Inicio } from './api';
import { duracao, num, quando } from './comum';
import type { Destino } from './Mesa';
import { NOME_DO_ESTADO, type AtividadeDaMesa, type Estado, type EstadoDaCelula, type Mesa } from './mesaApi';

type Filtro = 'todos' | 'atencao' | 'avaliar' | 'travou' | 'sem_entrega';

const FILTROS: { id: Filtro; rotulo: string }[] = [
  { id: 'todos', rotulo: 'Todos' },
  { id: 'atencao', rotulo: 'Precisam de atenção' },
  { id: 'avaliar', rotulo: 'Avaliar à mão' },
  { id: 'travou', rotulo: 'Com erro' },
  { id: 'sem_entrega', rotulo: 'Sem entrega' },
];

/** A ordem das situações na barra de cada atividade. */
const ORDEM: Estado[] = ['completa', 'parcial', 'avaliar', 'fazendo', 'travou', 'abriu', 'faltou', 'nao_abriu'];

export const dataCurta = (s: number) => new Date(s * 1000).toLocaleDateString('pt-BR', { day: '2-digit', month: '2-digit' });
const hora = (s: number) => new Date(s * 1000).toLocaleTimeString('pt-BR', { hour: '2-digit', minute: '2-digit' });

/** "prazo 07/12", "aberta até 28/12", "prova 14/12, 18:54". */
export function prazoDaAtividade(a: AtividadeDaMesa, agora: number) {
  if (a.tipo === 'prova') return a.abre ? `prova em ${dataCurta(a.abre)}, ${hora(a.abre)}` : 'prova';
  if (a.momento === 'antes' && a.abre) return `abre em ${dataCurta(a.abre)}`;
  if (!a.prazo) return 'sem prazo';
  if (a.prazo > agora) return `até ${dataCurta(a.prazo)}, ${hora(a.prazo)}`;
  return a.momento === 'atrasada' ? `prazo passou em ${dataCurta(a.prazo)}, aceita atraso` : `encerrada em ${dataCurta(a.prazo)}`;
}

/** ", erro E2101 em 2 deles" quando um código se repete. */
function maisComum(codigos: string[]) {
  const c = new Map<string, number>();
  for (const x of codigos) c.set(x, (c.get(x) ?? 0) + 1);
  const [codigo, n] = [...c].sort((a, b) => b[1] - a[1])[0] ?? ['', 0];
  return n > 1 ? `, erro ${codigo} em ${n} deles` : '';
}

function precisaAtencao(e: EstadoDaCelula) {
  return e.estado === 'avaliar' || e.estado === 'travou' || e.estado === 'faltou' || (e.estado === 'parcial' && e.atrasada);
}

export function VisaoDaTurma({ mesa, inicio, ir }: { mesa: Mesa; inicio: Inicio; ir: (d: Destino) => void }) {
  const [filtro, setFiltro] = useState<Filtro>('todos');
  const [busca, setBusca] = useState('');
  const { atividades, alunos, celulas, estados, pendencias, agora } = mesa;

  const linhas = useMemo(() => {
    const termo = busca.trim().toLowerCase();
    return alunos
      .map((a, i) => ({ a, i }))
      .filter(({ a }) => !termo || a.nome.toLowerCase().includes(termo) || (a.matricula ?? '').includes(termo))
      .filter(({ i }) => {
        const es = estados[i] || [];
        if (filtro === 'atencao') return es.some(precisaAtencao);
        if (filtro === 'avaliar') return es.some((e) => e.estado === 'avaliar');
        if (filtro === 'travou') return es.some((e) => e.estado === 'travou');
        if (filtro === 'sem_entrega') return es.some((e) => e.estado === 'faltou' || e.estado === 'nao_abriu' || e.estado === 'abriu');
        return true;
      })
      .sort((x, y) => x.a.nome.localeCompare(y.a.nome, 'pt-BR'));
  }, [alunos, estados, filtro, busca]);

  const porAtividade = useMemo(
    () =>
      atividades.map((_, k) => {
        const c: Partial<Record<Estado, number>> = {};
        for (const linha of estados) {
          const e = linha[k]?.estado;
          if (e) c[e] = (c[e] ?? 0) + 1;
        }
        const entregaram = (c.completa ?? 0) + (c.parcial ?? 0) + (c.avaliar ?? 0);
        return { c, entregaram };
      }),
    [atividades, estados],
  );

  const tituloDa = (id: number) => atividades.find((a) => a.id === id)?.titulo ?? '';
  const atrasados = estados.flat().filter((e) => e.estado === 'parcial' && e.atrasada).length;
  const contagem = useMemo(() => {
    const c = { todos: alunos.length, atencao: 0, avaliar: 0, travou: 0, sem_entrega: 0 } as Record<Filtro, number>;
    estados.forEach((es) => {
      if (es.some(precisaAtencao)) c.atencao++;
      if (es.some((e) => e.estado === 'avaliar')) c.avaliar++;
      if (es.some((e) => e.estado === 'travou')) c.travou++;
      if (es.some((e) => e.estado === 'faltou' || e.estado === 'nao_abriu' || e.estado === 'abriu')) c.sem_entrega++;
    });
    return c;
  }, [alunos, estados]);
  const semAtencao = !pendencias.avaliar.length && !pendencias.travados.length && !pendencias.provas.length;

  return (
    <section className="ms-parte">
      <header className="ms-cabeca">
        <div>
          <h1>{inicio.turma.titulo}</h1>
          <p className="ms-sub">
            {alunos.length} alunos, {atividades.length} {atividades.length === 1 ? 'atividade' : 'atividades'}
            {mesa.media !== null && `, média da turma ${num(mesa.media)}`}
          </p>
        </div>
        <div className="ms-acoes">
          <Botao tamanho="p" onClick={() => ir({ parte: 'atividades' })}>
            Nova atividade
          </Botao>
          {pendencias.avaliar.length > 0 && (
            <Botao tamanho="p" variante="primario" onClick={() => ir({ parte: 'corrigir', atividade: pendencias.avaliar[0]?.atividade })}>
              Corrigir <Numero valor={pendencias.avaliar.length} />
            </Botao>
          )}
        </div>
      </header>

      <div className="ms-agora" aria-label="Pendências">
        {semAtencao && <p className="ms-tudo-em-dia">Nenhuma pendência agora. Entregas para avaliar à mão e alunos com erro aparecem aqui.</p>}
        {pendencias.provas.map((p) => (
          <button key={`p${p.prova}`} type="button" className="ms-agora-item" onClick={() => ir({ parte: 'provas' })}>
            <strong className="ms-ao-vivo"><Numero valor={p.comecaram - p.terminaram} /></strong>
            <span>
              <b>fazendo {tituloDa(p.atividade)} agora</b>
              <span className="ms-mudo">
                {p.terminaram} de {p.comecaram} já terminaram, acaba às {hora(p.fim)}
              </span>
            </span>
          </button>
        ))}
        {pendencias.avaliar.length > 0 && (
          <button type="button" className="ms-agora-item" onClick={() => ir({ parte: 'corrigir', atividade: pendencias.avaliar[0].atividade })}>
            <strong className="ms-tom-avaliar"><Numero valor={pendencias.avaliar.length} /></strong>
            <span>
              <b>{pendencias.avaliar.length === 1 ? 'entrega para avaliar à mão' : 'entregas para avaliar à mão'}</b>
              <span className="ms-mudo">
                {[...new Set(pendencias.avaliar.map((p) => tituloDa(p.atividade)))].join(', ')}, a mais antiga {quando(pendencias.avaliar[0].quando, agora)}
              </span>
            </span>
          </button>
        )}
        {pendencias.travados.length > 0 && (
          <button type="button" className="ms-agora-item" onClick={() => ir({ parte: 'trava' })}>
            <strong className="ms-tom-travou"><Numero valor={pendencias.travados.length} /></strong>
            <span>
              <b>{pendencias.travados.length === 1 ? 'aluno com erro e sem entrega' : 'alunos com erro e sem entrega'}</b>
              <span className="ms-mudo">
                {pendencias.travados
                  .slice(0, 3)
                  .map((t) => t.nome.split(' ')[0])
                  .join(', ')}
                {pendencias.travados.length > 3 && ` e mais ${pendencias.travados.length - 3}`}
                {maisComum(pendencias.travados.map((t) => t.erro?.codigo).filter(Boolean) as string[])}
              </span>
            </span>
          </button>
        )}
        {pendencias.prazos.map((p) => (
          <button key={`z${p.atividade}`} type="button" className="ms-agora-item" onClick={() => setFiltro('sem_entrega')}>
            <strong><Numero valor={p.sem_entrega} /></strong>
            <span>
              <b>sem entrega em {tituloDa(p.atividade)}</b>
              <span className="ms-mudo">o prazo acaba em {duracao(p.prazo - agora)}, no dia {dataCurta(p.prazo)}</span>
            </span>
          </button>
        ))}
        {atrasados > 0 && (
          <button type="button" className="ms-agora-item" onClick={() => setFiltro('atencao')}>
            <strong className="ms-tom-atrasou"><Numero valor={atrasados} /></strong>
            <span>
              <b>{atrasados === 1 ? 'entrega chegou' : 'entregas chegaram'} depois do prazo</b>
              <span className="ms-mudo">já com o desconto da atividade</span>
            </span>
          </button>
        )}
      </div>

      <div className="ms-ferramentas">
        <Segmento rotulo="Quais alunos mostrar" valor={filtro} aoMudar={setFiltro} opcoes={FILTROS.map((f) => ({ valor: f.id, rotulo: f.rotulo, conta: contagem[f.id] }))} />
        <div className="ms-ferramentas-dir">
          <Campo className="ms-procurar" antes={<Search size={14} />} value={busca} onChange={(e) => setBusca(e.target.value)} placeholder="Procurar aluno ou matrícula" aria-label="Procurar aluno ou matrícula" />
          <MenuRaiz>
            <MenuGatilho asChild>
              <button type="button" className="bt bt-fantasma bt-icone" aria-label="O que cada marca quer dizer">
                <CircleHelp size={16} />
              </button>
            </MenuGatilho>
            <MenuConteudo alinhar="end" largo>
              <Legenda />
            </MenuConteudo>
          </MenuRaiz>
        </div>
      </div>

      {!alunos.length ? (
        <Vazio
          titulo="A turma ainda não tem alunos"
          acao={
            <Botao variante="primario" tamanho="p" onClick={() => ir({ parte: 'alunos' })}>
              Pôr alunos na turma
            </Botao>
          }
        >
          Mande o código de entrada ou importe a lista da secretaria. Cada aluno aparece aqui com a situação em cada atividade.
        </Vazio>
      ) : !atividades.length ? (
        <Vazio
          titulo="Nenhuma atividade publicada"
          acao={
            <Botao variante="primario" tamanho="p" onClick={() => ir({ parte: 'atividades' })}>
              Publicar a primeira atividade
            </Botao>
          }
        >
          Publique um exercício com prazo ou uma prova. A grade mostra quem abriu, quem errou e quem entregou.
        </Vazio>
      ) : (
        <div className="ms-grade-rolagem">
          <table className="ms-grade">
            <thead>
              <tr>
                <th scope="col" className="ms-col-aluno">
                  Aluno
                </th>
                {atividades.map((a, k) => (
                  <th key={a.id} scope="col">
                    <button type="button" className="ms-th" onClick={() => ir({ parte: 'corrigir', atividade: a.id })} title="Abrir a correção desta atividade">
                      <span className="ms-th-titulo">{a.titulo}</span>
                      <span className="ms-th-meta">
                        {prazoDaAtividade(a, agora)}
                        {a.peso !== 1 && `, peso ${num(a.peso)}`}
                      </span>
                      <BarraDeSituacao contagem={porAtividade[k].c} total={alunos.length} />
                      <span className="ms-th-meta">
                        {porAtividade[k].entregaram} de {alunos.length} entregaram
                        {a.media !== null && `, média ${num(a.media)}`}
                      </span>
                    </button>
                  </th>
                ))}
                <th scope="col" className="ms-col-media">
                  Média
                </th>
              </tr>
            </thead>
            <tbody>
              {linhas.map(({ a, i }) => (
                <motion.tr key={a.conta} layout="position" initial={{ opacity: 0 }} animate={{ opacity: 1 }} transition={{ duration: 0.2 }}>
                  <th scope="row" className="ms-col-aluno">
                    <button type="button" className="ms-aluno" onClick={() => ir({ parte: 'alunos', conta: a.conta })}>
                      <Pessoa nome={a.nome} chave={a.conta} foto={mesa.fotos?.[a.conta]} tamanho={28} />
                      <span className="ms-aluno-texto">
                        <span>{a.nome}</span>
                        <span className="ms-mudo">visto {quando(mesa.vistos[`conta:${a.conta}`], agora)}</span>
                      </span>
                    </button>
                  </th>
                  {atividades.map((at, k) => (
                    <Celula key={at.id} e={estados[i]?.[k]} nota={celulas[i]?.[k]?.nota ?? null} manual={!!celulas[i]?.[k]?.manual} maximo={at.nota_maxima} tentativas={celulas[i]?.[k]?.tentativas ?? 0} abrir={() => ir({ parte: 'corrigir', atividade: at.id, conta: a.conta })} />
                  ))}
                  <td className="ms-col-media">{a.media === null ? <span className="ms-mudo">sem nota</span> : <strong><Numero valor={a.media} casas={1} /></strong>}</td>
                </motion.tr>
              ))}
            </tbody>
          </table>
          {!linhas.length && (
            <p className="ms-vazio-curto">
              Nenhum aluno neste filtro.{' '}
              <button type="button" className="ms-link" onClick={() => setFiltro('todos')}>
                Mostrar todos
              </button>
            </p>
          )}
        </div>
      )}
    </section>
  );
}

function Celula({ e, nota, manual, maximo, tentativas, abrir }: { e?: EstadoDaCelula; nota: number | null; manual: boolean; maximo: number; tentativas: number; abrir: () => void }) {
  if (!e) return <td />;
  const temNota = nota !== null && (e.estado === 'completa' || e.estado === 'parcial' || e.estado === 'avaliar');
  let linha2: string = NOME_DO_ESTADO[e.estado];
  if (e.estado === 'travou' && e.erro?.codigo) linha2 = `erro ${e.erro.codigo}`;
  if (e.estado === 'parcial' && e.atrasada) linha2 = 'entregou atrasado';
  if (e.estado === 'completa' && e.atrasada) linha2 = 'nota cheia, atrasado';
  if (temNota && tentativas > 1 && e.estado !== 'avaliar') linha2 += `, ${tentativas} tentativas`;
  if (e.erro?.saidas || e.erro?.colagens) linha2 += `, ${[e.erro.colagens ? `colou ${e.erro.colagens}x` : '', e.erro.saidas ? `saiu ${e.erro.saidas}x` : ''].filter(Boolean).join(', ')}`;
  const clicavel = tentativas > 0 || e.estado === 'travou';
  const conteudo = (
    <>
      <span className="ms-cel-nota">
        <i className={`ms-ponto ms-p-${e.estado}${e.atrasada ? ' atrasada' : ''}`} aria-hidden />
        {temNota ? (
          <>
            <strong>{num(nota!)}</strong>
            <span className="ms-mudo"> de {num(maximo)}</span>
            {manual && <span className="ms-mao" title="nota dada à mão"> à mão</span>}
          </>
        ) : (
          <span className={`ms-cel-estado ms-t-${e.estado}`}>{NOME_DO_ESTADO[e.estado]}</span>
        )}
      </span>
      {(temNota || e.estado === 'travou') && <span className={`ms-cel-linha ms-t-${e.estado}${e.atrasada ? ' atrasada' : ''}`}>{linha2}</span>}
    </>
  );
  const chave = `${e.estado}-${nota}`;
  return (
    <td className={`ms-cel ms-c-${e.estado}`}>
      <motion.div key={chave} className="ms-cel-dentro" initial={{ opacity: 0.2, scale: 0.96 }} animate={{ opacity: 1, scale: 1 }} transition={{ duration: 0.3, ease: [0.22, 1, 0.36, 1] }}>
        {clicavel ? <button type="button" onClick={abrir}>{conteudo}</button> : <div>{conteudo}</div>}
      </motion.div>
    </td>
  );
}

const TOM: Partial<Record<Estado, 'verde' | 'erro' | 'aviso' | 'dica' | 'neutro'>> = { completa: 'verde', parcial: 'verde', avaliar: 'dica', fazendo: 'aviso', travou: 'erro', abriu: 'neutro' };

function BarraDeSituacao({ contagem, total }: { contagem: Partial<Record<Estado, number>>; total: number }) {
  if (!total) return null;
  return (
    <span className="ms-barra-th">
      <Progresso
        rotulo="Situação da turma nesta atividade"
        fina
        maximo={total}
        pedacos={ORDEM.filter((e) => contagem[e] && TOM[e]).map((e) => ({ valor: contagem[e]!, tom: TOM[e]!, rotulo: `${contagem[e]} ${NOME_DO_ESTADO[e]}` }))}
      />
    </span>
  );
}

export function Legenda() {
  return (
    <div className="ms-legenda">
      <span className="ms-legenda-grupo">
        <span className="ms-mudo">Do aluno</span>
        {(['completa', 'parcial', 'travou', 'abriu', 'faltou', 'nao_abriu'] as Estado[]).map((e) => (
          <span key={e}>
            <i className={`ms-ponto ms-p-${e}`} aria-hidden /> {NOME_DO_ESTADO[e]}
          </span>
        ))}
        <span>
          <i className="ms-ponto ms-p-parcial atrasada" aria-hidden /> atrasado
        </span>
      </span>
      <span className="ms-legenda-grupo">
        <span className="ms-mudo">Do professor</span>
        <span>
          <i className="ms-ponto ms-p-avaliar" aria-hidden /> {NOME_DO_ESTADO.avaliar}
        </span>
      </span>
    </div>
  );
}
