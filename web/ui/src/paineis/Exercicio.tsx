// Exercício aberto: enunciado, funções proibidas e testes públicos.
import { useMemo } from 'react';
import { motion } from 'motion/react';
import { Play, Download, X, Send, Ban, CircleCheck, CircleX, Circle } from 'lucide-react';
import { NIVEIS_IA } from '../ia';
import { useEstado, definir, type AtividadeAberta } from '../estado';
import * as c from '../controle';
import { GM } from '../legado';
import { Botao } from '../componentes/ui';
import { ComCodigo, LinkLinha } from './comum';
import { Detalhe } from './Testes';
import { BotaoIa, RespostaIa } from './RespostaIa';

const visivel = (s: string) => s.replace(/ /g, '·').replace(/\t/g, '→');

function Comparacao({ esperado, obtido }: { esperado: string; obtido: string }) {
  const a = esperado.split('\n');
  const b = obtido.split('\n');
  const n = Math.max(a.length, b.length);
  const linhas = [];
  for (let i = 0; i < n && linhas.length < 60; i++) {
    const ea = i < a.length ? a[i] : null;
    const ob = i < b.length ? b[i] : null;
    if (i === n - 1 && ea === '' && ob === '') continue;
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

export function Exercicio() {
  const ex = useEstado((s) => s.exercicio);
  const resultados = useEstado((s) => s.exResultados);
  const rodandoEx = useEstado((s) => s.exRodando);
  const rodando = useEstado((s) => s.rodando);
  const usos = useEstado((s) => s.exUsos);
  const entrega = useEstado((s) => s.exEntrega);
  const atividade = useEstado((s) => s.atividade);
  const provaTerminou = useEstado((s) => s.prova?.situacao === 'terminou');
  const dicas = useEstado((s) => s.exDicas);
  const enunciado = useMemo(() => (ex ? GM().renderizarMarkdown(ex.enunciado || '') : ''), [ex]);
  if (!ex) return null;

  const partes = [];
  if (ex.nivel) partes.push(`nível ${ex.nivel}`);
  if (ex.limite_passos) partes.push(`limite de ${Number(ex.limite_passos).toLocaleString('pt-BR')} instruções por teste`);
  if (ex.modo_prova) partes.push('modo prova, sem ajuda da IA');
  else if (ex.ia === 'nada') partes.push('sem ajuda da IA');
  else if (ex.ia && ex.ia !== 'completo') partes.push(`ajuda da IA só até o nível ${(NIVEIS_IA.find((n) => n.valor === ex.ia)?.rotulo || ex.ia).toLowerCase()}`);
  const proibidas = ex.funcoes_proibidas.join(', ');

  let resumo: string;
  let tom = '';
  if (rodandoEx) resumo = 'Rodando os testes...';
  else if (!ex.testes.length) resumo = 'Este exercício não traz testes públicos.';
  else if (!resultados) resumo = `${ex.testes.length} ${ex.testes.length === 1 ? 'teste' : 'testes'}. Clique em Testar para rodar.`;
  else {
    const passaram = resultados.filter((r) => r.passou).length;
    const pesoTotal = resultados.reduce((s, r) => s + r.peso, 0);
    const pesoOk = resultados.filter((r) => r.passou).reduce((s, r) => s + r.peso, 0);
    tom = passaram === resultados.length ? 'tudo-certo' : 'falhou';
    resumo = `${passaram} de ${resultados.length} testes passaram (peso ${pesoOk} de ${pesoTotal}).`;
  }

  return (
    <div className="painel-exercicio">
      <header className="cabeca-exercicio">
        <div>
          <h2 id="exTitulo">{ex.titulo}</h2>
          {partes.length > 0 && <p id="exNivel" className="nota">{partes.join(', ')}</p>}
          {atividade && <p id="exAtividade" className="nota">{linhaDaAtividade(atividade)}</p>}
        </div>
        <div className="acoes-exercicio">
          <Botao variante="primario" tamanho="p" icone={<Play size={13} fill="currentColor" />} carregando={rodandoEx} disabled={rodando} onClick={c.testarExercicio}>
            Testar
          </Botao>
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
              <Botao variante="secundario" tamanho="p" id="btBaixarResposta" icone={<Download size={14} />} onClick={() => definir({ dialogo: { tipo: 'aluno' } })}>
                Baixar resposta
              </Botao>
              <Botao variante="fantasma" tamanho="p" id="btFecharExercicio" icone={<X size={14} />} onClick={() => c.fecharExercicio()}>
                Fechar exercício
              </Botao>
            </>
          )}
        </div>
      </header>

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

      <h3 className="titulo-secao">Testes públicos</h3>
      <motion.div key={resumo} id="exResumo" className={`resumo-testes ${tom}`} aria-live="polite" initial={{ opacity: 0, y: -4 }} animate={{ opacity: 1, y: 0 }}>
        {resumo}
      </motion.div>
      <ol id="exTestes" className="lista-testes">
        {!resultados
          ? ex.testes.map((t, i) => (
              <li key={i} className="pendente">
                <div className="cabeca-teste">
                  <span className="icone-teste" aria-hidden><Circle size={15} /></span>
                  <strong>{t.nome || `teste ${i + 1}`}</strong>
                  <span className="nota">peso {t.peso ?? 1}</span>
                </div>
              </li>
            ))
          : resultados.map((r, i) => {
              let motivo = '';
              if (!r.passou) {
                if (!r.compilou) motivo = 'o programa tem erros de compilação';
                else if (r.erro) motivo = `o programa parou com o erro ${r.erro.codigo}: ${r.erro.mensagem}`;
                else motivo = c.primeiraDiferenca(r.esperado, r.obtido);
              }
              return (
                <motion.li key={i} className={r.passou ? 'passou' : 'falhou'} initial={{ opacity: 0, x: -8 }} animate={{ opacity: 1, x: 0, transition: { delay: i * 0.04 } }}>
                  <div className="cabeca-teste">
                    <span className="icone-teste" aria-hidden>{r.passou ? <CircleCheck size={15} /> : <CircleX size={15} />}</span>
                    <strong>{r.nome}</strong>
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
                  <Detalhe titulo="entrada e saídas" aberto={!r.passou}>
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
