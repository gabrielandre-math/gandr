// A área do aluno na turma: as notas com a média (e o motivo quando o
// professor mudou uma nota à mão), as entregas já feitas, que abrem no teste
// de mesa, as dicas que o professor mandou e a minha foto.
import { useCallback, useEffect, useState } from 'react';
import { AnimatePresence, motion } from 'motion/react';
import { ChevronDown, PlayCircle } from 'lucide-react';
import { Botao, ErroDeCarga, Esqueleto, Numero, Progresso, useAvisos, Vazio } from '../componentes/ui';
import { conta, dataHora, type Conta, type DetalhesDaTurma, type EntregaComCodigo, type MinhaEntrega, type MinhasNotas } from './api';
import { MinhaFoto, MOLA, Secao } from './comum';
import { MensagensDoAluno } from './MensagensDoAluno';
import { linkDoTesteDeMesa } from '../painel/comum';

const nota = (n: number) => n.toLocaleString('pt-BR', { maximumFractionDigits: 2 });

const MOMENTO: Record<MinhasNotas['notas'][number]['momento'], string> = {
  antes: 'Ainda não abriu',
  no_prazo: 'Aberta',
  atrasada: 'Prazo passou',
  encerrada: 'Encerrada',
};

/** Quantas entregas aparecem antes de "Mostrar todas". */
const PRIMEIRAS = 12;

export function AreaDoAluno({ t, eu }: { t: DetalhesDaTurma; eu: Conta }) {
  const id = t.id;
  const [d, setD] = useState<MinhasNotas | null>(null);
  const [erro, setErro] = useState('');
  const carregar = useCallback(() => {
    setErro('');
    conta<MinhasNotas>('GET', `turmas/${encodeURIComponent(id)}/minhas`).then(setD, (e: Error) => setErro(e.message));
  }, [id]);
  useEffect(carregar, [carregar]);
  return (
    <>
      {erro ? (
        <div className="tm-bloco">
          <ErroDeCarga mensagem={erro} tentar={carregar} />
        </div>
      ) : !d ? (
        <div className="tm-bloco">
          <Esqueleto linhas={1} alto={22} />
          <Esqueleto linhas={4} colunas={4} />
        </div>
      ) : (
        <>
          <MensagensDoAluno turma={id} eu={eu} />
          <MinhasNotasDaTurma d={d} />
          <MinhasEntregas id={id} entregas={d.entregas} />
          {d.dicas.length > 0 && (
            <Secao titulo="Dicas do professor" texto="O que o professor mandou sobre os seus exercícios, da mais nova para a mais antiga.">
              <ul className="tm-dicas">
                {d.dicas.map((x, i) => (
                  <motion.li key={x.id} initial={{ opacity: 0, y: 6 }} animate={{ opacity: 1, y: 0 }} transition={{ delay: Math.min(i, 8) * 0.04, duration: 0.24, ease: MOLA }}>
                    <span className="tm-dica-quando pn-texto-3">
                      {dataHora(x.quando)}, {x.autor}, sobre <span className="tm-mono">{x.exercicio}</span>
                    </span>
                    <p>{x.texto}</p>
                  </motion.li>
                ))}
              </ul>
            </Secao>
          )}
        </>
      )}
      <FotoNaTurma t={t} eu={eu} />
    </>
  );
}

function FotoNaTurma({ t, eu }: { t: DetalhesDaTurma; eu: Conta }) {
  const [foto, setFoto] = useState<string | null>(t.minha_foto?.endereco ?? null);
  const [colegas, setColegas] = useState(!!t.minha_foto?.colegas_veem);
  const turmaMostra = t.aparencia?.fotos_colegas !== false;
  return (
    <Secao titulo="Minha foto" texto="Ajuda o professor a saber quem é quem. A foto é opcional; sem ela aparecem as suas iniciais.">
      <MinhaFoto
        nome={eu.nome}
        chave={eu.id}
        foto={foto}
        colegas={colegas}
        mudou={(f, c) => {
          setFoto(f);
          setColegas(c);
        }}
        nota={turmaMostra ? undefined : 'Nesta turma, o professor não mostra as fotos para os colegas, com a chave ligada ou não.'}
      />
    </Secao>
  );
}

function MinhasNotasDaTurma({ d }: { d: MinhasNotas }) {
  const notas = d.notas;
  return (
    <Secao
      titulo="Minhas notas"
      texto="A média vai de 0 a 10 e cada atividade pesa o que o professor definiu. Atividade sem entrega só conta zero depois que encerra."
      acao={
        <div className="tm-media" aria-live="polite">
          <span>Média</span>
          <strong>{d.media == null ? 'Sem nota' : <Numero valor={d.media} casas={2} />}</strong>
          {d.media != null && <Progresso rotulo="Média de 0 a 10" valor={d.media} maximo={10} tom={d.media >= 6 ? 'verde' : 'aviso'} fina />}
        </div>
      }
    >
      {notas.length === 0 ? (
        <Vazio titulo="Nenhuma atividade publicada">Quando o professor publicar uma atividade, a nota dela aparece aqui.</Vazio>
      ) : (
        <div className="pn-tabela-rolagem">
          <table className="tm-tabela tm-notas-aluno">
            <thead>
              <tr>
                <th>Atividade</th>
                <th>Nota</th>
                <th>Peso</th>
                <th>Na média</th>
              </tr>
            </thead>
            <tbody>
              {notas.map((n, i) => (
                <motion.tr key={n.atividade} initial={{ opacity: 0, y: 4 }} animate={{ opacity: 1, y: 0 }} transition={{ delay: Math.min(i, 10) * 0.03, duration: 0.2 }}>
                  <td>
                    <strong className="tm-atv-titulo">{n.titulo}</strong>
                    <span className="tm-atv-sub">
                      {n.tipo === 'prova' ? 'Prova' : 'Exercício'}, {MOMENTO[n.momento].toLowerCase()}
                      {n.prazo ? `, prazo ${dataHora(n.prazo)}` : ''}
                    </span>
                    {n.motivo && (
                      <span className="tm-motivo">
                        O professor mudou a nota{n.calculada != null ? ` de ${nota(n.calculada)}` : ''}: {n.motivo}
                      </span>
                    )}
                  </td>
                  <td className="tm-nota-celula">
                    {n.nota != null ? (
                      <>
                        <span>
                          <strong>
                            <Numero valor={n.nota} casas={2} />
                          </strong>{' '}
                          <span className="pn-texto-3">de {nota(n.nota_maxima)}</span>
                        </span>
                        <Progresso rotulo={`Nota de ${n.titulo}`} valor={n.nota} maximo={n.nota_maxima || 1} tom={n.nota >= n.nota_maxima * 0.6 ? 'verde' : 'aviso'} fina />
                      </>
                    ) : (
                      <span className="pn-texto-3">{n.tentativas > 0 ? 'Sem nota' : 'Sem entrega'}</span>
                    )}
                  </td>
                  <td>{n.peso > 0 ? nota(n.peso) : <span className="pn-texto-3">Fora da média</span>}</td>
                  <td className="pn-texto-2">{n.na_media ? (n.nota == null ? 'Conta zero' : 'Conta') : n.peso > 0 ? 'Ainda não' : 'Não'}</td>
                </motion.tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </Secao>
  );
}

function MinhasEntregas({ id, entregas }: { id: string; entregas: MinhaEntrega[] }) {
  const [todas, setTodas] = useState(false);
  const [abrindo, setAbrindo] = useState<number | null>(null);
  const avisar = useAvisos();
  const lista = todas ? entregas : entregas.slice(0, PRIMEIRAS);
  const abrir = async (e: MinhaEntrega) => {
    setAbrindo(e.id);
    try {
      const x = await conta<EntregaComCodigo>('GET', `turmas/${encodeURIComponent(id)}/entregas/${e.id}`);
      const link = await linkDoTesteDeMesa(x.codigo, '', `Entrega de ${e.titulo || e.titulo_do_exercicio}`);
      if (link) window.open(link, '_blank', 'noopener');
      else avisar({ texto: 'O editor não carregou o módulo do link. Recarregue a página e tente de novo.', tipo: 'erro' });
    } catch (x) {
      avisar({ texto: (x as Error).message, tipo: 'erro' });
    } finally {
      setAbrindo(null);
    }
  };
  return (
    <Secao titulo="Minhas entregas" texto="Cada envio fica guardado com o código. Abra no teste de mesa para rever o que entregou, passo a passo.">
      {entregas.length === 0 ? (
        <Vazio titulo="Nenhuma entrega ainda">Abra uma atividade no editor e entregue. Cada envio fica guardado aqui com o código e a nota.</Vazio>
      ) : (
        <>
          <div className="pn-tabela-rolagem">
            <table className="tm-tabela">
              <thead>
                <tr>
                  <th>Quando</th>
                  <th>Atividade</th>
                  <th>Nota</th>
                  <th aria-label="Abrir" />
                </tr>
              </thead>
              <tbody>
                <AnimatePresence initial={false}>
                  {lista.map((e) => {
                    const final = e.nota_final ?? e.nota;
                    const maximo = e.nota_maxima ?? e.maximo;
                    return (
                      <motion.tr key={e.id} layout="position" initial={{ opacity: 0, y: 4 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0 }} transition={{ duration: 0.2 }}>
                        <td className="pn-texto-2">{dataHora(e.quando)}</td>
                        <td>
                          <strong className="tm-atv-titulo">{e.titulo || e.titulo_do_exercicio}</strong>
                          {e.resumo && <span className="tm-atv-sub">{e.resumo}</span>}
                        </td>
                        <td>
                          {final != null ? (
                            <>
                              <strong>{nota(final)}</strong>
                              {maximo != null && <span className="pn-texto-3"> de {nota(maximo)}</span>}
                            </>
                          ) : (
                            <span className="pn-texto-3">Sem nota</span>
                          )}
                        </td>
                        <td className="tm-acoes-linha">
                          <Botao variante="fantasma" tamanho="p" icone={<PlayCircle size={14} />} carregando={abrindo === e.id} disabled={abrindo !== null} onClick={() => void abrir(e)}>
                            Abrir no teste de mesa
                          </Botao>
                        </td>
                      </motion.tr>
                    );
                  })}
                </AnimatePresence>
              </tbody>
            </table>
          </div>
          {entregas.length > PRIMEIRAS && (
            <Botao variante="fantasma" tamanho="p" className="tm-mais" icone={<ChevronDown size={14} className={todas ? 'tm-virada' : ''} />} onClick={() => setTodas((v) => !v)}>
              {todas ? 'Mostrar só as mais novas' : `Mostrar todas as ${entregas.length}`}
            </Botao>
          )}
        </>
      )}
    </Secao>
  );
}
