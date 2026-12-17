// O livro de notas da turma: alunos nas linhas, atividades nas colunas, a
// média de cada aluno (de 0 a 10, pelos pesos) e a da turma. O professor muda
// uma nota à mão com o motivo, que fica no histórico; a entrega que deu a nota
// abre no teste de mesa. Daqui saem a planilha, o CSV, o PDF e o backup.
import { useState } from 'react';
import { AnimatePresence, motion } from 'motion/react';
import {
  api,
  baixar,
  type AlunoDoLivro,
  type AtividadeDoLivro,
  type CelulaDoLivro,
  type EntregaDoLivro,
  type Inicio,
  type LivroDeNotas,
} from './api';
import { Contador, linkDoTesteDeMesa, num, quando, Situacao, useDados } from './comum';

const MOMENTO: Record<AtividadeDoLivro['momento'], string> = {
  antes: 'ainda fechada',
  no_prazo: 'aberta',
  atrasada: 'prazo passou',
  encerrada: 'encerrada',
};

const nota = (n: number | null | undefined) => (n == null ? '' : num(n, 2));

/** O nome do arquivo baixado, sem caracteres que o sistema recusa. */
function nomeDoArquivo(titulo: string, ext: string, prefixo = 'notas') {
  const slug = titulo
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-|-$/g, '');
  const hoje = new Date().toISOString().slice(0, 10);
  return `${prefixo}-${slug || 'turma'}-${hoje}.${ext}`;
}

function tomDaCelula(c: CelulaDoLivro, a: AtividadeDoLivro) {
  if (c.nota === null) return a.momento === 'encerrada' && a.peso > 0 ? 'zero' : 'vazia';
  if (c.nota >= a.nota_maxima) return 'cheia';
  if (c.nota <= 0) return 'zero';
  return 'parcial';
}

type Escolhida = { i: number; k: number };

export function AbaNotas({ inicio }: { inicio: Inicio }) {
  const r = useDados(() => api<LivroDeNotas>('GET', 'notas'), []);
  const [sel, setSel] = useState<Escolhida | null>(null);
  const [busca, setBusca] = useState('');
  const [erroBaixar, setErroBaixar] = useState('');
  const d = r.dados;
  const baixe = async (rota: string, nome: string) => {
    setErroBaixar('');
    try {
      await baixar(rota, nome);
    } catch (e) {
      setErroBaixar(String((e as Error).message || e));
    }
  };
  const titulo = inicio.turma.titulo;
  const termo = busca.trim().toLowerCase();
  const linhas = d ? d.alunos.map((a, i) => ({ a, i })).filter(({ a }) => !termo || `${a.nome} ${a.email} ${a.matricula ?? ''}`.toLowerCase().includes(termo)) : [];
  const naMedia = d ? d.atividades.filter((a) => a.peso > 0).length : 0;
  return (
    <Situacao carregando={r.carregando && !d} erro={r.erro}>
      {d && (
        <>
          <section className="pn-numeros" aria-label="Resumo das notas">
            <div>
              <strong>{d.media == null ? 'sem nota' : <Contador valor={d.media} casas={2} />}</strong>
              <span>média da turma, de 0 a 10</span>
            </div>
            <div>
              <strong>
                <Contador valor={d.alunos.length} />
              </strong>
              <span>{d.alunos.length === 1 ? 'aluno' : 'alunos'}</span>
            </div>
            <div>
              <strong>
                <Contador valor={naMedia} />
              </strong>
              <span>de {d.atividades.length} atividades entram na média</span>
            </div>
            <div>
              <strong>
                <Contador valor={d.alteracoes.length} />
              </strong>
              <span>{d.alteracoes.length === 1 ? 'nota mudada à mão' : 'notas mudadas à mão'}</span>
            </div>
          </section>

          <div className="pn-nt-baixar">
            <span className="pn-texto-2">Baixar</span>
            <button type="button" className="bt bt-secundario bt-p" onClick={() => baixe('notas.xlsx', nomeDoArquivo(titulo, 'xlsx'))}>
              Planilha do Excel
            </button>
            <button type="button" className="bt bt-secundario bt-p" onClick={() => baixe('notas.csv', nomeDoArquivo(titulo, 'csv'))}>
              CSV
            </button>
            <button type="button" className="bt bt-secundario bt-p" onClick={() => baixe('notas.pdf', nomeDoArquivo(titulo, 'pdf'))}>
              PDF para imprimir
            </button>
            <button
              type="button"
              className="bt bt-fantasma bt-p"
              title="Turma, alunos, atividades, notas, histórico, entregas com o código e exercícios, num zip"
              onClick={() => baixe('backup', nomeDoArquivo(titulo, 'zip', 'backup'))}
            >
              Backup da turma
            </button>
          </div>
          {erroBaixar && <p className="pn-erro">{erroBaixar}</p>}

          {d.alunos.length === 0 || d.atividades.length === 0 ? (
            <p className="pn-situacao">
              {d.atividades.length === 0
                ? 'Nenhuma atividade publicada. Publique na aba Atividades e as notas aparecem aqui.'
                : 'Nenhum aluno na turma ainda. Passe o código de entrada ou importe a lista na aba Alunos.'}
            </p>
          ) : (
            <>
              <div className="pn-barra-de-busca">
                <input className="pn-busca" value={busca} onChange={(e) => setBusca(e.target.value)} placeholder="Procurar aluno" aria-label="Procurar aluno" />
                <span className="pn-texto-3">Clique numa nota para mudar à mão ou abrir a entrega. O asterisco marca nota mudada à mão.</span>
              </div>
              <div className="pn-tabela-rolagem">
                <table className="pn-tabela pn-matriz pn-livro">
                  <thead>
                    <tr>
                      <th scope="col">Aluno</th>
                      {d.atividades.map((a) => (
                        <th key={a.id} scope="col">
                          <span className="pn-th-titulo">{a.titulo}</span>
                          <span className="pn-nt-sub">
                            de {num(a.nota_maxima, 2)}, {a.peso > 0 ? `peso ${num(a.peso, 2)}` : 'fora da média'}
                          </span>
                          <span className="pn-nt-sub">{MOMENTO[a.momento]}</span>
                        </th>
                      ))}
                      <th scope="col" className="pn-nt-media">
                        Média
                      </th>
                    </tr>
                  </thead>
                  <tbody>
                    {linhas.map(({ a, i }) => (
                      <tr key={a.conta} className={sel?.i === i ? 'aberta' : ''}>
                        <th scope="row">
                          <strong className="pn-nt-nome">{a.nome}</strong>
                          <span className="pn-texto-3">{a.matricula || a.email}</span>
                        </th>
                        {d.atividades.map((x, k) => {
                          const c = d.celulas[i][k];
                          const escolhida = sel?.i === i && sel.k === k;
                          return (
                            <td key={x.id} className={`pn-celula pn-${tomDaCelula(c, x)}${escolhida ? ' pn-nt-escolhida' : ''}`}>
                              <button
                                type="button"
                                className="pn-nt-botao"
                                aria-label={`Nota de ${a.nome} em ${x.titulo}`}
                                aria-expanded={escolhida}
                                onClick={() => setSel(escolhida ? null : { i, k })}
                              >
                                <strong>
                                  {c.nota == null ? (x.momento === 'encerrada' && x.peso > 0 ? 'sem entrega, 0' : 'sem nota') : nota(c.nota)}
                                  {c.manual && <span className="pn-nt-asterisco">*</span>}
                                </strong>
                                {c.tentativas > 0 && <span>{c.tentativas === 1 ? '1 tentativa' : `${c.tentativas} tentativas`}</span>}
                              </button>
                            </td>
                          );
                        })}
                        <td className="pn-nt-media pn-num-celula">
                          <strong>{a.media == null ? <span className="pn-texto-3">sem nota</span> : nota(a.media)}</strong>
                        </td>
                      </tr>
                    ))}
                  </tbody>
                  <tfoot>
                    <tr>
                      <th scope="row">Média da turma</th>
                      {d.atividades.map((x) => (
                        <td key={x.id} className="pn-num-celula">
                          {x.media == null ? <span className="pn-texto-3">sem nota</span> : nota(x.media)}
                        </td>
                      ))}
                      <td className="pn-nt-media pn-num-celula">
                        <strong>{d.media == null ? '' : nota(d.media)}</strong>
                      </td>
                    </tr>
                  </tfoot>
                </table>
              </div>
              <AnimatePresence>
                {sel && (
                  <motion.div key={`${sel.i}-${sel.k}`} initial={{ opacity: 0, y: 8 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0 }}>
                    <MudarNota
                      aluno={d.alunos[sel.i]}
                      atividade={d.atividades[sel.k]}
                      celula={d.celulas[sel.i][sel.k]}
                      agora={d.agora}
                      fechar={() => setSel(null)}
                      salvou={() => {
                        setSel(null);
                        r.recarregar();
                      }}
                    />
                  </motion.div>
                )}
              </AnimatePresence>
            </>
          )}

          <h2 className="pn-h2">Notas mudadas à mão</h2>
          {d.alteracoes.length === 0 ? (
            <p className="pn-texto-2">Nenhuma ainda. Cada mudança fica aqui com a nota de antes, a nova, o motivo e quem mudou, e vai junto na planilha e no backup.</p>
          ) : (
            <div className="pn-tabela-rolagem">
              <table className="pn-tabela">
                <thead>
                  <tr>
                    <th scope="col">Quando</th>
                    <th scope="col">Aluno</th>
                    <th scope="col">Atividade</th>
                    <th scope="col">Nota</th>
                    <th scope="col">Motivo</th>
                    <th scope="col">Quem mudou</th>
                  </tr>
                </thead>
                <tbody>
                  {d.alteracoes.map((x, n) => (
                    <tr key={n}>
                      <td className="pn-num-celula">{quando(x.quando, d.agora)}</td>
                      <td>{x.aluno}</td>
                      <td>{x.titulo}</td>
                      <td className="pn-num-celula">
                        {x.antes == null ? 'sem nota' : nota(x.antes)} para{' '}
                        <strong>{x.depois == null ? 'a do corretor' : nota(x.depois)}</strong>
                      </td>
                      <td>{x.motivo}</td>
                      <td>{x.autor}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </>
      )}
    </Situacao>
  );
}

function MudarNota({
  aluno,
  atividade,
  celula,
  agora,
  fechar,
  salvou,
}: {
  aluno: AlunoDoLivro;
  atividade: AtividadeDoLivro;
  celula: CelulaDoLivro;
  agora: number;
  fechar: () => void;
  salvou: () => void;
}) {
  const [valor, setValor] = useState(celula.nota == null ? '' : String(celula.nota).replace('.', ','));
  const [motivo, setMotivo] = useState('');
  const [indo, setIndo] = useState(false);
  const [erro, setErro] = useState('');
  const enviar = async (n: number | null) => {
    setIndo(true);
    setErro('');
    try {
      await api('POST', 'nota', { atividade: atividade.id, conta: aluno.conta, nota: n, motivo });
      salvou();
    } catch (e) {
      setErro((e as Error).message);
    } finally {
      setIndo(false);
    }
  };
  const abrirEntrega = async () => {
    if (celula.entrega == null) return;
    setErro('');
    try {
      const e = await api<EntregaDoLivro>('GET', `entrega?id=${celula.entrega}`);
      const link = await linkDoTesteDeMesa(e.codigo, '', `Entrega de ${aluno.nome}`);
      if (link) window.open(link, '_blank', 'noopener');
      else setErro('O módulo do link do editor não carregou. Recarregue a página.');
    } catch (x) {
      setErro((x as Error).message);
    }
  };
  const numero = Number(valor.replace(',', '.'));
  const valido = valor.trim() !== '' && Number.isFinite(numero) && numero >= 0 && numero <= atividade.nota_maxima;
  const motivoOk = motivo.trim().length >= 3;
  return (
    <section className="pn-aluno pn-nt-mudar" aria-label="Mudar a nota">
      <div className="pn-aluno-topo">
        <div>
          <h2>
            {aluno.nome}, {atividade.titulo}
          </h2>
          <p className="pn-texto-2">
            {celula.calculada == null ? 'O corretor ainda não deu nota' : `Nota do corretor: ${nota(celula.calculada)} de ${num(atividade.nota_maxima, 2)}`}
            {celula.tentativas > 0 && `, ${celula.tentativas === 1 ? '1 tentativa' : `${celula.tentativas} tentativas`}`}
            {celula.ultima ? `, última ${quando(celula.ultima, agora)}` : ''}.
          </p>
          {celula.manual && (
            <p className="pn-texto-2">
              Mudada à mão para <strong>{nota(celula.manual.nota)}</strong> por {celula.manual.autor}, {quando(celula.manual.quando, agora)}: {celula.manual.motivo}
            </p>
          )}
        </div>
        <button type="button" className="bt bt-fantasma bt-p" onClick={fechar}>
          Fechar
        </button>
      </div>
      <form
        className="pn-nt-form"
        onSubmit={(e) => {
          e.preventDefault();
          if (valido && motivoOk) enviar(numero);
        }}
      >
        <label className="pn-campo">
          <span>Nota nova, de 0 a {num(atividade.nota_maxima, 2)}</span>
          <input inputMode="decimal" value={valor} onChange={(e) => setValor(e.target.value)} autoFocus />
        </label>
        <label className="pn-campo pn-nt-motivo">
          <span>Motivo, que o aluno também vê</span>
          <textarea value={motivo} onChange={(e) => setMotivo(e.target.value)} maxLength={300} rows={2} placeholder="Revisão da prova pedida pelo aluno" />
        </label>
        {erro && <p className="pn-erro">{erro}</p>}
        <div className="pn-linha-acoes">
          <button type="submit" className="bt bt-primario bt-p" disabled={indo || !valido || !motivoOk}>
            {indo ? 'Salvando...' : 'Salvar nota'}
          </button>
          {celula.manual && (
            <button
              type="button"
              className="bt bt-secundario bt-p"
              disabled={indo || !motivoOk}
              title="Apaga a nota dada à mão; volta a valer a do corretor. Pede o motivo também."
              onClick={() => enviar(null)}
            >
              Voltar à nota do corretor
            </button>
          )}
          {celula.entrega != null && (
            <button type="button" className="bt bt-fantasma bt-p" onClick={abrirEntrega}>
              Abrir a entrega no teste de mesa
            </button>
          )}
        </div>
        {!motivoOk && <p className="pn-texto-3">O motivo é obrigatório e fica guardado no histórico com a nota de antes e a nova.</p>}
      </form>
    </section>
  );
}
