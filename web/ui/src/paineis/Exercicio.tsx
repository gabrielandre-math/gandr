// Exercício aberto: enunciado, funções proibidas e testes públicos.
import { useMemo } from 'react';
import { motion } from 'motion/react';
import { Download, X, Send, Ban, CircleCheck, CircleX, Circle, ArrowRight, ListChecks, Link } from 'lucide-react';
import { abrirAprender } from '../aprender/estado';
import { andamentoDe, lugarDe, useBanco } from '../banco';
import { NIVEIS_IA } from '../ia';
import { useEstado, definir, type AtividadeAberta } from '../estado';
import * as c from '../controle';
import { GM } from '../legado';
import { Botao } from '../componentes/ui';
import { useTelefone } from '../telefone';
import { ComCodigo, LinkLinha } from './comum';
import { Detalhe } from './Testes';
import { BotaoIa, RespostaIa } from './RespostaIa';
import { MascoteAqui } from '../explicar/mascotes/Aqui';

const visivel = (s: string) => s.replace(/ /g, '·').replace(/\t/g, '→');

function Comparacao({ esperado, obtido }: { esperado: string; obtido: string }) {
  const a = esperado.split('\n');
  const b = obtido.split('\n');
  const n = Math.max(a.length, b.length);
  const linhas = [];
  for (let i = 0; i < n && linhas.length < 60; i++) {
    const ea = i < a.length ? a[i] : null;
    const ob = i < b.length ? b[i] : null;
    // a quebra de linha do fim não é uma linha
    if (i === n - 1 && !ea && !ob) continue;
    const mostrar = (x: string | null, todas: string[]) => (x === null ? '(nada)' : x === '' && i < todas.length - 1 ? '(linha vazia)' : visivel(x));
    linhas.push(
      <tr key={i} className={ea === ob ? '' : 'diferente'}>
        <td className="num">{i + 1}</td>
        <td className={`esp ${ea === null ? 'marca-invisivel' : ''}`}>{mostrar(ea, a)}</td>
        <td className={`obt ${ob === null ? 'marca-invisivel' : ''}`}>{mostrar(ob, b)}</td>
      </tr>,
    );
  }
  return (
    <table className="comparacao">
      <thead>
        <tr><th /><th>esperado</th><th>obtido</th></tr>
      </thead>
      <tbody>{linhas}</tbody>
    </table>
  );
}

const fmt = (n: number) => n.toLocaleString('pt-BR', { maximumFractionDigits: 2 });

/** A turma, o prazo, a nota e as tentativas da atividade, numa linha. */
function linhaDaAtividade(a: AtividadeAberta) {
  const partes = [a.turma];
  if (a.tipo === 'exercicio') {
    if (a.prazo) {
      const d = new Date(a.prazo * 1000);
      const dia = d.toLocaleDateString('pt-BR', { day: '2-digit', month: '2-digit' });
      const hora = d.toLocaleTimeString('pt-BR', { hour: '2-digit', minute: '2-digit' });
      partes.push(a.momento === 'atrasada' ? `prazo foi ${dia} às ${hora}, entrega atrasada vale ${100 - a.desconto}%` : a.momento === 'encerrada' ? `prazo acabou em ${dia} às ${hora}` : `prazo ${dia} às ${hora}`);
    }
    partes.push(`nota até ${fmt(a.notaMaxima)}`);
    if (!a.professor && a.restantes !== null) partes.push(a.restantes === 1 ? '1 tentativa restante' : `${a.restantes} tentativas restantes`);
    if (!a.professor && a.melhor !== null) partes.push(`melhor nota ${fmt(a.melhor)}`);
  }
  if (a.professor) partes.push('você é professor da turma: as entregas aqui não ficam guardadas');
  return partes.join(', ');
}

/** Exercício do banco: o lugar dele no livro e, depois de resolvido, para onde ir. */
function LugarNoBanco({ id }: { id: string }) {
  const lugar = useBanco((s) => s.capitulos && lugarDe(s.capitulos, id)?.capitulo);
  const posicao = lugar ? lugar.exercicios.findIndex((e) => e.id === id) + 1 : 0;
  if (!lugar) return null;
  return (
    <p id="exLugar" className="nota">
      Capítulo {lugar.numero}, exercício {posicao} de {lugar.exercicios.length}
      <button type="button" className="link-nota" onClick={() => abrirAprender(`livro/${lugar.livro}`)}>
        Ler o capítulo
      </button>
    </p>
  );
}

function Resolvido({ id, agora }: { id: string; agora: boolean }) {
  const capitulos = useBanco((s) => s.capitulos);
  const lugar = lugarDe(capitulos, id);
  if (!lugar) return null;
  const { capitulo, proximo, proximoCapitulo } = lugar;
  return (
    <motion.section id="exResolvido" className="exercicio-resolvido" initial={{ opacity: 0, y: 6 }} animate={{ opacity: 1, y: 0 }}>
      <MascoteAqui lado={76} gesto={agora ? 'comemora' : 'orgulhoso'} />
      <div>
        <strong>{agora ? 'Resolvido: todos os testes passaram.' : 'Resolvido.'}</strong>
        <span>
          {proximoCapitulo
            ? `Este era o último do capítulo ${capitulo.numero}. O próximo é ${proximoCapitulo.titulo}.`
            : proximo
              ? `Próximo: ${proximo.titulo}.`
              : 'Este era o último exercício do livro.'}
        </span>
      </div>
      {proximoCapitulo && (
        <Botao variante="secundario" tamanho="p" onClick={() => abrirAprender(`livro/${proximoCapitulo.livro}`)}>
          Ler o capítulo {proximoCapitulo.numero}
        </Botao>
      )}
      {proximo && (
        <Botao variante="primario" tamanho="p" id="btProximoExercicio" icone={<ArrowRight size={14} />} onClick={() => void c.abrirDoBanco(proximo.id!)}>
          Próximo exercício
        </Botao>
      )}
    </motion.section>
  );
}

/** "exemplo 1" fica como está; os que o enunciado não mostra viram "caso extra 1". */
const nomeDoTeste = (nome: string, oculto?: boolean) => (oculto ? nome.replace(/^oculto/, 'caso extra') : nome);

const NOME_DO_NIVEL: Record<string, string> = { algoritmos1: 'Algoritmos 1', algoritmos2: 'Algoritmos 2', poo: 'POO', estruturas: 'Estruturas de dados' };

export function Exercicio() {
  const telefone = useTelefone();
  const progresso = useBanco((s) => s.progresso);
  const ex = useEstado((s) => s.exercicio);
  const resultados = useEstado((s) => s.exResultados);
  const rodandoEx = useEstado((s) => s.exRodando);
  const rodando = useEstado((s) => s.rodando);
  const usos = useEstado((s) => s.exUsos);
  const entrega = useEstado((s) => s.exEntrega);
  const atividade = useEstado((s) => s.atividade);
  const provaTerminou = useEstado((s) => s.prova?.situacao === 'terminou');
  const dicas = useEstado((s) => s.exDicas);
  // o título já está no alto do painel: o do enunciado, igual a ele, sai
  const enunciado = useMemo(() => {
    const t = (ex?.enunciado || '').trimStart();
    const [primeira, ...resto] = t.split('\n');
    return GM().renderizarMarkdown(ex && primeira.replace(/^#\s+/, '').trim() === ex.titulo.trim() && primeira.startsWith('#') ? resto.join('\n') : t);
  }, [ex]);
  if (!ex) return null;

  const partes = [];
  // nos exercícios do livro o capítulo já diz o nível
  if (ex.nivel && !ex.id) partes.push(`nível ${NOME_DO_NIVEL[ex.nivel] ?? ex.nivel}`);
  if (ex.limite_passos && !ex.id) partes.push(`limite de ${Number(ex.limite_passos).toLocaleString('pt-BR')} instruções por teste`);
  if (ex.modo_prova) partes.push('modo prova, sem ajuda da IA');
  else if (ex.ia === 'nada') partes.push('sem ajuda da IA');
  else if (ex.ia && ex.ia !== 'completo') partes.push(`ajuda da IA só até o nível ${(NIVEIS_IA.find((n) => n.valor === ex.ia)?.rotulo || ex.ia).toLowerCase()}`);
  const proibidas = ex.funcoes_proibidas.join(', ');

  // o peso só interessa quando um teste vale mais que o outro
  const pesosIguais = ex.testes.every((t) => (t.peso ?? 1) === (ex.testes[0].peso ?? 1));
  let resumo: string;
  let tom = '';
  if (rodandoEx) resumo = 'Rodando os testes...';
  else if (!ex.testes.length) resumo = 'Este exercício não tem testes públicos.';
  else if (!resultados) resumo = `${ex.testes.length} ${ex.testes.length === 1 ? 'teste' : 'testes'}. ${telefone ? 'Toque' : 'Clique'} em Testar, no alto da tela.`;
  else {
    const passaram = resultados.filter((r) => r.passou).length;
    const pesoTotal = resultados.reduce((s, r) => s + r.peso, 0);
    const pesoOk = resultados.filter((r) => r.passou).reduce((s, r) => s + r.peso, 0);
    tom = passaram === resultados.length ? 'tudo-certo' : 'falhou';
    resumo = `${passaram} de ${resultados.length} ${resultados.length === 1 ? 'teste' : 'testes'} ${passaram === 1 ? 'passou' : 'passaram'}${pesosIguais ? '' : ` (peso ${pesoOk} de ${pesoTotal})`}.`;
  }

  // acertou tudo num exercício do banco: quem comemora é o aviso lá de cima
  const reage = tom === 'falhou' || (tom === 'tudo-certo' && !ex.id);
  const oculto = (i: number) => ex.testes[i]?.oculto;
  return (
    <div className="painel-exercicio">
      <header className="cabeca-exercicio">
        <div>
          <h2 id="exTitulo">{ex.titulo}</h2>
          {ex.id && <LugarNoBanco id={ex.id} />}
          {partes.length > 0 && <p id="exNivel" className="nota">{partes.join(', ')}</p>}
          {atividade && <p id="exAtividade" className="nota">{linhaDaAtividade(atividade)}</p>}
        </div>
        <div className="acoes-exercicio">
          <BotaoIa id="btDicaIa" aoClicar={() => void c.pedirDica()}>Pedir uma dica</BotaoIa>
          {atividade ? (
            <Botao
              variante="primario"
              tamanho="p"
              id="btEntregar"
              icone={<Send size={14} />}
              disabled={rodando || provaTerminou || entrega === 'Corrigindo a resposta...' || (!atividade.professor && atividade.tipo === 'exercicio' && (atividade.restantes === 0 || atividade.momento === 'encerrada'))}
              onClick={c.entregarAtividade}
            >
              Entregar
            </Botao>
          ) : (
            <>
              {ex.id && telefone && (
                <Botao variante="secundario" tamanho="p" id="btListaExercicios" icone={<ListChecks size={14} />} onClick={() => abrirAprender('exercicios')}>
                  Todos
                </Botao>
              )}
              {ex.id && !c.noApp && (
                <Botao variante="fantasma" tamanho="p" id="btLinkExercicio" icone={<Link size={14} />} onClick={() => c.copiarLinkDoExercicio(ex.id!)}>
                  Copiar link
                </Botao>
              )}
              <Botao variante={ex.id ? 'fantasma' : 'secundario'} tamanho="p" id="btBaixarResposta" icone={<Download size={14} />} onClick={() => definir({ dialogo: { tipo: 'aluno' } })}>
                Baixar resposta
              </Botao>
              <Botao variante="fantasma" tamanho="p" id="btFecharExercicio" icone={<X size={14} />} onClick={() => c.fecharExercicio()}>
                Fechar exercício
              </Botao>
            </>
          )}
        </div>
      </header>

      {ex.id && (tom === 'tudo-certo' || (!resultados && andamentoDe(progresso, ex) === 'feito')) && <Resolvido id={ex.id} agora={tom === 'tudo-certo'} />}

      {entrega && (
        <motion.p id="exEntrega" className="nota entrega" aria-live="polite" initial={{ opacity: 0, y: -4 }} animate={{ opacity: 1, y: 0 }}>
          <ComCodigo texto={entrega} />
        </motion.p>
      )}

      {dicas.length > 0 && (
        <section id="exDicas" className="dicas-professor" aria-label="Dicas do professor">
          {dicas.map((d, i) => (
            <motion.div key={i} className="dica-professor" initial={{ opacity: 0, y: -6 }} animate={{ opacity: 1, y: 0 }} transition={{ delay: i * 0.06 }}>
              <p className="nota">
                Dica de {d.autor || 'professor'}, {new Date(d.quando * 1000).toLocaleTimeString('pt-BR', { hour: '2-digit', minute: '2-digit' })}
              </p>
              <p>{d.texto}</p>
            </motion.div>
          ))}
        </section>
      )}

      <RespostaIa lugar="Exercicio" />

      {ex.funcoes_proibidas.length > 0 && (
        <motion.div id="exProibidas" layout className={`aviso-proibidas ${usos.length ? 'violado' : ''}`}>
          <Ban size={15} aria-hidden />
          {!usos.length ? (
            <span>Este exercício não permite usar: {proibidas}.</span>
          ) : (
            <span>
              Atenção: o código usa função proibida neste exercício ({proibidas}). A resposta não deve usá-la. Veja{' '}
              {usos.slice(0, 5).map((u, i) => (
                <span key={i}>
                  {i ? ', ' : ''}
                  <LinkLinha linha={u.linha} coluna={u.coluna}>{`${u.nome} na linha ${u.linha}`}</LinkLinha>
                </span>
              ))}
              .
            </span>
          )}
        </motion.div>
      )}

      <article id="exEnunciado" className="enunciado" dangerouslySetInnerHTML={{ __html: enunciado }} />

      <h3 className="titulo-secao">{ex.id ? 'Testes' : 'Testes públicos'}</h3>
      <motion.div key={resumo} id="exResumo" className={`resumo-testes ${tom} ${reage ? 'com-mascote' : ''}`} aria-live="polite" initial={{ opacity: 0, y: -4 }} animate={{ opacity: 1, y: 0 }}>
        {reage && <MascoteAqui lado={60} gesto={tom === 'falhou' ? 'confuso' : 'comemora'} vez={resultados} />}
        <span>{resumo}</span>
      </motion.div>
      <ol id="exTestes" className="lista-testes">
        {!resultados
          ? ex.testes.map((t, i) => (
              <li key={i} className="pendente">
                <div className="cabeca-teste">
                  <span className="icone-teste" aria-hidden><Circle size={15} /></span>
                  <strong>{nomeDoTeste(t.nome || `teste ${i + 1}`, t.oculto)}</strong>
                  {!pesosIguais && <span className="nota">peso {t.peso ?? 1}</span>}
                </div>
              </li>
            ))
          : resultados.map((r, i) => {
              let motivo = '';
              if (!r.passou) {
                if (!r.compilou) motivo = 'o programa tem erros de compilação';
                else if (r.erro) motivo = `o programa parou com o erro ${r.erro.codigo}: ${r.erro.mensagem}`;
                else if (oculto(i)) motivo = 'este caso não está no enunciado. Teste com zero, números negativos, valores repetidos e listas com um item só';
                else motivo = c.primeiraDiferenca(r.esperado, r.obtido);
              }
              return (
                <motion.li key={i} className={r.passou ? 'passou' : 'falhou'} initial={{ opacity: 0, x: -8 }} animate={{ opacity: 1, x: 0, transition: { delay: i * 0.04 } }}>
                  <div className="cabeca-teste">
                    <span className="icone-teste" aria-hidden>{r.passou ? <CircleCheck size={15} /> : <CircleX size={15} />}</span>
                    <strong>{nomeDoTeste(r.nome, oculto(i))}</strong>
                    <span className="estado">{r.passou ? 'passou' : 'falhou'}</span>
                  </div>
                  {motivo && (
                    <p className="nota">
                      {motivo}
                      {r.erro?.linha ? (
                        <>
                          {' '}
                          <LinkLinha linha={r.erro.linha} coluna={r.erro.coluna}>{`(ir para a linha ${r.erro.linha})`}</LinkLinha>
                        </>
                      ) : null}
                    </p>
                  )}
                  <Detalhe titulo={oculto(i) && !r.passou ? 'ver a entrada e as saídas deste caso' : 'entrada e saídas'} aberto={!r.passou && !oculto(i)}>
                    <div className="nota">Entrada:</div>
                    <pre className="bloco-codigo">{r.entrada || '(nenhuma)'}</pre>
                    <Comparacao esperado={r.esperado} obtido={r.obtido} />
                    <p className="nota">Espaços aparecem como · e tabulações como →.</p>
                  </Detalhe>
                </motion.li>
              );
            })}
      </ol>
    </div>
  );
}
