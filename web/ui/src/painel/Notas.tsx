// O livro de notas da turma: alunos nas linhas, atividades nas colunas, a
// média de cada aluno (de 0 a 10, pelos pesos) e a da turma. O professor muda
// uma nota à mão com o motivo, que fica no histórico; a entrega que deu a nota
// abre no teste de mesa. Daqui saem a planilha, o CSV, o PDF e o backup.
import { useId, useState } from 'react';
import { motion } from 'motion/react';
import { ChevronDown, Download, ExternalLink, FileSpreadsheet, FileText, Archive, Search, Sheet } from 'lucide-react';
import {
  AreaDeTexto,
  Botao,
  Campo,
  Janela,
  MenuConteudo,
  MenuGatilho,
  MenuItem,
  MenuRaiz,
  MenuSeparador,
  Pessoa,
  TextoDaAcao,
  useAcao,
  useAvisos,
  Vazio,
} from '../componentes/ui';
import { api, type AlunoDoLivro, type AtividadeDoLivro, type CelulaDoLivro, type EntregaDoLivro, type Inicio, type LivroDeNotas } from './api';
import { CelulaClicavel, EsqueletoDeTabela, irParaParte, Link, linkDoTesteDeMesa, num, quando, Resumo, Situacao, useBaixar, useBusca, useDados } from './comum';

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
  const [aberta, setAberta] = useState(false);
  const [acesa, setAcesa] = useState<{ i: number; k: number; n: number } | null>(null);
  const busca = useBusca();
  const baixe = useBaixar();
  const d = r.dados;
  const titulo = inicio.turma.titulo;
  const linhas = d ? d.alunos.map((a, i) => ({ a, i })).filter(({ a }) => busca.bate(a.nome, a.email, a.matricula)) : [];
  const naMedia = d ? d.atividades.filter((a) => a.peso > 0).length : 0;
  const escolher = (e: Escolhida) => {
    setSel(e);
    setAberta(true);
  };
  const salvou = (e: Escolhida) => {
    setAberta(false);
    setAcesa((x) => ({ ...e, n: (x?.n ?? 0) + 1 }));
    r.recarregar();
  };

  return (
    <div className="pt">
      <Situacao carregando={r.carregando && !d} erro={r.erro} tentar={r.recarregar} esqueleto={<EsqueletoDeTabela resumo colunas={5} />}>
        {d && (
          <>
            <div className="pt-topo">
              <Resumo
                rotulo="Resumo das notas"
                itens={[
                  { valor: d.media, casas: 2, rotulo: 'média da turma, de 0 a 10' },
                  { valor: d.alunos.length, rotulo: d.alunos.length === 1 ? 'aluno' : 'alunos' },
                  { valor: naMedia, rotulo: `de ${d.atividades.length} atividades entram na média` },
                  { valor: d.alteracoes.length, rotulo: d.alteracoes.length === 1 ? 'nota mudada à mão' : 'notas mudadas à mão' },
                ]}
              />
              <MenuRaiz>
                <MenuGatilho asChild>
                  <Botao icone={<Download size={15} />} className="pt-menu-bt">
                    Baixar
                    <ChevronDown size={14} className="pt-menu-seta" />
                  </Botao>
                </MenuGatilho>
                <MenuConteudo alinhar="end">
                  <MenuItem icone={<FileSpreadsheet size={15} />} aoEscolher={() => void baixe('notas.xlsx', nomeDoArquivo(titulo, 'xlsx'))}>
                    Planilha do Excel
                  </MenuItem>
                  <MenuItem icone={<Sheet size={15} />} aoEscolher={() => void baixe('notas.csv', nomeDoArquivo(titulo, 'csv'))}>
                    CSV
                  </MenuItem>
                  <MenuItem icone={<FileText size={15} />} aoEscolher={() => void baixe('notas.pdf', nomeDoArquivo(titulo, 'pdf'))}>
                    PDF para imprimir
                  </MenuItem>
                  <MenuSeparador />
                  <MenuItem icone={<Archive size={15} />} aoEscolher={() => void baixe('backup', nomeDoArquivo(titulo, 'zip', 'backup'))}>
                    Backup da turma, com entregas e exercícios
                  </MenuItem>
                </MenuConteudo>
              </MenuRaiz>
            </div>

            {d.atividades.length === 0 ? (
              <Vazio
                titulo="Nenhuma atividade publicada"
                acao={
                  <Botao variante="primario" tamanho="p" onClick={() => irParaParte('atividades')}>
                    Publicar uma atividade
                  </Botao>
                }
              >
                As notas aparecem aqui assim que a turma tiver uma atividade.
              </Vazio>
            ) : d.alunos.length === 0 ? (
              <Vazio
                titulo="A turma ainda não tem alunos"
                acao={
                  <Botao variante="primario" tamanho="p" onClick={() => irParaParte('alunos')}>
                    Pôr alunos na turma
                  </Botao>
                }
              >
                Passe o código de entrada ou importe a lista da secretaria.
              </Vazio>
            ) : (
              <>
                <div className="pt-ferramentas">
                  <Campo antes={<Search size={14} />} value={busca.termo} onChange={(e) => busca.setTermo(e.target.value)} placeholder="Procurar aluno ou matrícula" aria-label="Procurar aluno ou matrícula" />
                  <span className="pt-mudo">Clique numa nota para mudar à mão. O asterisco marca nota mudada à mão.</span>
                </div>
                <div className="pt-grade-rolagem">
                  <table className="pt-grade pt-grade-notas">
                    <thead>
                      <tr>
                        <th scope="col" className="pt-col-aluno">
                          Aluno
                        </th>
                        {d.atividades.map((a) => (
                          <th key={a.id} scope="col">
                            <span className="pt-th-titulo">{a.titulo}</span>
                            <span className="pt-th-meta">
                              de {num(a.nota_maxima, 2)}, {a.peso > 0 ? `peso ${num(a.peso, 2)}` : 'fora da média'}
                            </span>
                            <span className="pt-th-meta">{MOMENTO[a.momento]}</span>
                          </th>
                        ))}
                        <th scope="col" className="pt-col-num">
                          Média
                        </th>
                      </tr>
                    </thead>
                    <tbody>
                      {linhas.map(({ a, i }) => (
                        <motion.tr key={a.conta} layout="position" initial={{ opacity: 0 }} animate={{ opacity: 1 }} transition={{ duration: 0.18 }} className={sel?.i === i && aberta ? 'aberta' : ''}>
                          <th scope="row" className="pt-col-aluno">
                            <span className="pt-aluno">
                              <Pessoa nome={a.nome} chave={a.conta} tamanho={28} />
                              <span className="pt-aluno-texto">
                                <span>{a.nome}</span>
                                <span className="pt-mudo">{a.matricula || a.email}</span>
                              </span>
                            </span>
                          </th>
                          {d.atividades.map((x, k) => {
                            const c = d.celulas[i][k];
                            const escolhida = aberta && sel?.i === i && sel.k === k;
                            return (
                              <td key={x.id} className={`pt-nota pt-nota-${tomDaCelula(c, x)}`}>
                                <CelulaClicavel
                                  rotulo={`Nota de ${a.nome} em ${x.titulo}`}
                                  escolhida={escolhida}
                                  pulso={acesa && acesa.i === i && acesa.k === k ? acesa.n : undefined}
                                  aoClicar={() => escolher({ i, k })}
                                >
                                  <strong>
                                    {c.nota == null ? (x.momento === 'encerrada' && x.peso > 0 ? 'sem entrega, 0' : 'sem nota') : nota(c.nota)}
                                    {c.manual && (
                                      <span className="pt-asterisco" title="nota dada à mão">
                                        *
                                      </span>
                                    )}
                                  </strong>
                                  {c.tentativas > 0 && <span>{c.tentativas === 1 ? '1 tentativa' : `${c.tentativas} tentativas`}</span>}
                                </CelulaClicavel>
                              </td>
                            );
                          })}
                          <td className="pt-col-num">{a.media == null ? <span className="pt-mudo">sem nota</span> : <strong>{nota(a.media)}</strong>}</td>
                        </motion.tr>
                      ))}
                    </tbody>
                    <tfoot>
                      <tr>
                        <th scope="row" className="pt-col-aluno">
                          Média da turma
                        </th>
                        {d.atividades.map((x) => (
                          <td key={x.id} className="pt-col-num pt-pe">
                            {x.media == null ? <span className="pt-mudo">sem nota</span> : nota(x.media)}
                          </td>
                        ))}
                        <td className="pt-col-num">
                          <strong>{d.media == null ? '' : nota(d.media)}</strong>
                        </td>
                      </tr>
                    </tfoot>
                  </table>
                  {!linhas.length && (
                    <p className="pt-vazio-curto">
                      Nenhum aluno com "{busca.termo}". <Link aoClicar={() => busca.setTermo('')}>Limpar a busca</Link>
                    </p>
                  )}
                </div>
              </>
            )}

            <h2 className="pt-h2">
              Notas mudadas à mão <span>{d.alteracoes.length}</span>
            </h2>
            {d.alteracoes.length === 0 ? (
              <p className="pt-texto">Nenhuma ainda. Cada mudança fica aqui com a nota de antes, a nova, o motivo e quem mudou, e vai junto na planilha e no backup.</p>
            ) : (
              <div className="pt-grade-rolagem">
                <table className="pt-grade">
                  <thead>
                    <tr>
                      <th scope="col" className="pt-col-aluno">
                        Aluno
                      </th>
                      <th scope="col">Atividade</th>
                      <th scope="col">Nota</th>
                      <th scope="col">Motivo</th>
                      <th scope="col">Quem mudou</th>
                      <th scope="col">Quando</th>
                    </tr>
                  </thead>
                  <tbody>
                    {d.alteracoes.map((x, n) => (
                      <tr key={n}>
                        <th scope="row" className="pt-col-aluno">
                          <span className="pt-aluno">
                            <Pessoa nome={x.aluno} chave={x.usuario.replace(/^conta:/, '')} tamanho={24} />
                            <span>{x.aluno}</span>
                          </span>
                        </th>
                        <td>{x.titulo}</td>
                        <td className="pt-num pt-sem-quebra">
                          {x.antes == null ? 'sem nota' : nota(x.antes)} para <strong>{x.depois == null ? 'a do corretor' : nota(x.depois)}</strong>
                        </td>
                        <td className="pt-texto-longo">{x.motivo}</td>
                        <td>{x.autor}</td>
                        <td className="pt-mudo pt-sem-quebra" title={new Date(x.quando * 1000).toLocaleString('pt-BR')}>
                          {quando(x.quando, d.agora)}
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            )}

            {sel && d.alunos[sel.i] && d.atividades[sel.k] && (
              <MudarNota
                key={`${sel.i}-${sel.k}`}
                aberta={aberta}
                aluno={d.alunos[sel.i]}
                atividade={d.atividades[sel.k]}
                celula={d.celulas[sel.i][sel.k]}
                agora={d.agora}
                fechar={() => setAberta(false)}
                salvou={() => salvou(sel)}
                desfeito={r.recarregar}
              />
            )}
          </>
        )}
      </Situacao>
    </div>
  );
}

function MudarNota({
  aberta,
  aluno,
  atividade,
  celula,
  agora,
  fechar,
  salvou,
  desfeito,
}: {
  aberta: boolean;
  aluno: AlunoDoLivro;
  atividade: AtividadeDoLivro;
  celula: CelulaDoLivro;
  agora: number;
  fechar: () => void;
  salvou: () => void;
  desfeito: () => void;
}) {
  const formulario = useId();
  const [valor, setValor] = useState(celula.nota == null ? '' : String(celula.nota).replace('.', ','));
  const [motivo, setMotivo] = useState('');
  const [tentou, setTentou] = useState(false);
  const salvando = useAcao();
  const voltando = useAcao();
  const abrindo = useAcao();
  const avisar = useAvisos();
  const primeiro = aluno.nome.split(' ')[0];
  const numero = Number(valor.replace(',', '.'));
  const valido = valor.trim() !== '' && Number.isFinite(numero) && numero >= 0 && numero <= atividade.nota_maxima;
  const motivoOk = motivo.trim().length >= 3;
  const antes = celula.manual;

  const desfazer = async () => {
    await api(
      'POST',
      'nota',
      antes
        ? { atividade: atividade.id, conta: aluno.conta, nota: antes.nota, motivo: antes.motivo }
        : { atividade: atividade.id, conta: aluno.conta, nota: null, motivo: 'Desfeito: voltou para a nota do corretor.' },
    );
    avisar({ texto: `A nota de ${primeiro} voltou a ser a de antes.` });
    desfeito();
  };

  const enviar = async (n: number | null) => {
    setTentou(true);
    if (!motivoOk || (n !== null && !valido)) return;
    const acao = n === null ? voltando : salvando;
    const ok = await acao.rodar(async () => {
      await api('POST', 'nota', { atividade: atividade.id, conta: aluno.conta, nota: n, motivo: motivo.trim() });
      return true;
    });
    if (!ok) return;
    avisar({
      tipo: 'certo',
      texto:
        n === null ? (
          `${primeiro} voltou para a nota do corretor em ${atividade.titulo}`
        ) : (
          <>
            Nota <b>{num(n, 2)}</b> salva para {primeiro} em {atividade.titulo}
          </>
        ),
      desfazer: () => void desfazer(),
    });
    salvou();
  };

  const abrirEntrega = () =>
    abrindo.rodar(async () => {
      if (celula.entrega == null) return;
      const e = await api<EntregaDoLivro>('GET', `entrega?id=${celula.entrega}`);
      const link = await linkDoTesteDeMesa(e.codigo, '', `Entrega de ${aluno.nome}`);
      if (!link) throw new Error('O módulo do link do editor não carregou. Recarregue a página.');
      window.open(link, '_blank', 'noopener');
    });

  const erroNota = tentou && !valido ? `Use um número de 0 a ${num(atividade.nota_maxima, 2)}.` : null;
  const erroMotivo = tentou && !motivoOk ? 'Escreva o motivo, com pelo menos 3 letras.' : null;
  const ocupado = salvando.andando || voltando.andando;

  return (
    <Janela
      aberta={aberta}
      aoFechar={fechar}
      titulo={`${aluno.nome}, ${atividade.titulo}`}
      descricao={
        <>
          {celula.calculada == null ? 'O corretor ainda não deu nota' : `Nota do corretor: ${nota(celula.calculada)} de ${num(atividade.nota_maxima, 2)}`}
          {celula.tentativas > 0 && `, ${celula.tentativas === 1 ? '1 tentativa' : `${celula.tentativas} tentativas`}`}
          {celula.ultima ? `, última ${quando(celula.ultima, agora)}` : ''}.
        </>
      }
      acoes={
        <span className="pt-janela-acoes">
          {celula.entrega != null && (
            <Botao variante="fantasma" icone={<ExternalLink size={14} />} carregando={abrindo.andando} onClick={() => void abrirEntrega()}>
              Abrir no teste de mesa
            </Botao>
          )}
          {celula.manual && (
            <Botao disabled={ocupado} onClick={() => void enviar(null)}>
              <TextoDaAcao estado={voltando.estado} certo="Feito">
                Voltar à nota do corretor
              </TextoDaAcao>
            </Botao>
          )}
          <Botao type="submit" form={formulario} variante="primario" disabled={ocupado}>
            <TextoDaAcao estado={salvando.estado} certo="Salvo">
              Salvar nota
            </TextoDaAcao>
          </Botao>
        </span>
      }
    >
      <form
        id={formulario}
        className="pt-janela-form"
        onSubmit={(e) => {
          e.preventDefault();
          void enviar(numero);
        }}
      >
        {celula.manual && (
          <p className="pt-janela-nota">
            Mudada à mão para <strong>{nota(celula.manual.nota)}</strong> por {celula.manual.autor}, {quando(celula.manual.quando, agora)}: {celula.manual.motivo}
          </p>
        )}
        <Campo rotulo="Nota nova" inputMode="decimal" depois={`de ${num(atividade.nota_maxima, 2)}`} value={valor} erro={erroNota} onChange={(e) => setValor(e.target.value)} autoFocus />
        <AreaDeTexto
          rotulo="Motivo"
          ajuda="O aluno também vê. Fica no histórico com a nota de antes e a nova."
          erro={erroMotivo}
          value={motivo}
          maxLength={300}
          contador
          linhas={2}
          onChange={(e) => setMotivo(e.target.value)}
        />
        {(salvando.erro || voltando.erro || abrindo.erro) && (
          <p className="pt-erro" role="alert">
            {salvando.erro || voltando.erro || abrindo.erro}
          </p>
        )}
      </form>
    </Janela>
  );
}
