// Um aluno da turma: a situação em cada atividade, a média e o que ele fez
// nos últimos dias (aberturas, execuções com erro e entregas), em ordem.
import { useMemo, useState } from 'react';
import { Trash2 } from 'lucide-react';
import { api, TURMA, type DoAluno } from './api';
import { conta as daConta } from '../turmas/api';
import { EnviarImagem } from '../turmas/EnviarImagem';
import { Botao, Numero, Pessoa, useAvisos, Vazio } from '../componentes/ui';
import { duracao, num, quando, useDados } from './comum';
import type { Destino } from './Mesa';
import { NOME_DO_ESTADO, type Mesa } from './mesaApi';
import { prazoDaAtividade } from './Visao';

export function AlunoDaTurma({ mesa, conta, ir, mudou }: { mesa: Mesa; conta: number; ir: (d: Destino) => void; mudou?: () => void }) {
  const i = mesa.alunos.findIndex((a) => a.conta === conta);
  const avisar = useAvisos();
  const [foto, setFoto] = useState<string | null | undefined>(undefined);
  const fotoAgora = foto === undefined ? mesa.fotos?.[conta] ?? null : foto;
  const fotoDoAluno = async (dados: string | null) => {
    const rota = `turmas/${encodeURIComponent(TURMA)}/alunos/foto${dados ? '' : '/apagar'}`;
    const r = await daConta<{ endereco?: string }>('POST', rota, dados ? { conta, dados } : { conta });
    setFoto(r.endereco ?? null);
    mudou?.();
  };
  const a = mesa.alunos[i];
  const usuario = `conta:${conta}`;
  const atividade = useDados(() => api<DoAluno>('GET', `aluno?usuario=${encodeURIComponent(usuario)}`).catch(() => null), [usuario]);
  const titulos = useMemo(() => new Map(mesa.atividades.map((x) => [x.exercicio ?? '', x.titulo])), [mesa]);
  if (!a) {
    return (
      <section className="ms-parte">
        <Vazio
          titulo="Aluno não encontrado nesta turma"
          acao={
            <Botao tamanho="p" onClick={() => ir({ parte: 'alunos' })}>
              Ver todos os alunos
            </Botao>
          }
        />
      </section>
    );
  }
  const estados = mesa.estados[i] ?? [];
  const celulas = mesa.celulas[i] ?? [];
  const entregas = atividade.dados?.entregas ?? [];
  const eventos = atividade.dados?.eventos ?? [];
  const erros = eventos.filter((e) => e.erro);
  const linhaDoTempo = [
    ...entregas.map((e) => ({ quando: e.quando, tipo: 'entrega' as const, texto: `Entregou ${titulos.get(e.exercicio) ?? e.exercicio}`, detalhe: `${num(e.nota)} de ${num(e.maximo)}. ${e.resumo}` })),
    ...erros.map((e) => ({ quando: e.quando, tipo: 'erro' as const, texto: `Rodou ${titulos.get(e.exercicio) ?? e.exercicio} com erro ${e.erro}`, detalhe: e.linha ? `na linha ${e.linha}` : '' })),
  ]
    .sort((x, y) => y.quando - x.quando)
    .slice(0, 30);
  const sem = estados.filter((e) => e.estado === 'faltou').length;
  return (
    <section className="ms-parte">
      <header className="ms-cabeca">
        <div className="ms-aluno-cabeca">
          <Pessoa nome={a.nome} chave={conta} foto={fotoAgora} tamanho={64} />
          <div>
          <button type="button" className="ms-link ms-voltar" onClick={() => ir({ parte: 'alunos' })}>
            Alunos
          </button>
          <h1>{a.nome}</h1>
          <p className="ms-sub">
            {[a.matricula && `matrícula ${a.matricula}`, a.email, `visto ${quando(mesa.vistos[usuario], mesa.agora)}`].filter(Boolean).join(', ')}
          </p>
          <div className="ms-aluno-foto">
            <EnviarImagem
              formato="foto"
              rotulo={fotoAgora ? 'Trocar a foto' : 'Pôr uma foto'}
              enviar={async (e) => {
                await fotoDoAluno(e.dados);
                avisar({ tipo: 'certo', texto: `Foto de ${a.nome.split(' ')[0]} salva` });
              }}
            />
            {fotoAgora && (
              <Botao
                tamanho="p"
                variante="fantasma"
                className="ap-tirar"
                icone={<Trash2 size={13} />}
                onClick={async () => {
                  await fotoDoAluno(null);
                  avisar({ texto: `A foto de ${a.nome.split(' ')[0]} foi removida` });
                }}
              >
                Tirar a foto
              </Botao>
            )}
          </div>
          </div>
        </div>
        <div className="ms-numeros">
          <span>
            <strong>{a.media === null ? 'sem nota' : <Numero valor={a.media} casas={1} />}</strong>
            <span className="ms-mudo">média</span>
          </span>
          <span>
            <strong><Numero valor={entregas.length} /></strong>
            <span className="ms-mudo">entregas</span>
          </span>
          <span>
            <strong className={erros.length ? 'ms-t-travou' : ''}><Numero valor={erros.length} /></strong>
            <span className="ms-mudo">execuções com erro</span>
          </span>
          <span>
            <strong className={sem ? 'ms-t-faltou' : ''}><Numero valor={sem} /></strong>
            <span className="ms-mudo">sem entrega</span>
          </span>
        </div>
      </header>
      <div className="ms-duas">
        <div>
          <h2 className="ms-h2">Atividades</h2>
          <ul className="ms-lista-linhas">
            {mesa.atividades.map((at, k) => {
              const e = estados[k];
              const c = celulas[k];
              return (
                <li key={at.id}>
                  <span className="ms-lista-texto">
                    <b>{at.titulo}</b>
                    <span className="ms-mudo">{prazoDaAtividade(at, mesa.agora)}</span>
                  </span>
                  <span className={`ms-lista-estado ms-t-${e?.estado}`}>
                    <i className={`ms-ponto ms-p-${e?.estado}${e?.atrasada ? ' atrasada' : ''}`} aria-hidden />
                    {c?.nota !== null && c?.nota !== undefined ? (
                      <span>
                        <b>{num(c.nota)}</b> de {num(at.nota_maxima)}
                        {c.manual ? ', à mão' : ''}
                        {e?.estado === 'avaliar' ? ', avaliar à mão' : ''}
                      </span>
                    ) : (
                      <span>{e ? NOME_DO_ESTADO[e.estado] : ''}</span>
                    )}
                  </span>
                  {(c?.tentativas ?? 0) > 0 && (
                    <Botao tamanho="p" variante="fantasma" onClick={() => ir({ parte: 'corrigir', atividade: at.id, conta })}>
                      Abrir
                    </Botao>
                  )}
                </li>
              );
            })}
          </ul>
          {celulas.some((c) => c.manual) && (
            <>
              <h2 className="ms-h2">Retornos dados</h2>
              <ul className="ms-lista-linhas">
                {mesa.atividades.map((at, k) =>
                  celulas[k]?.manual ? (
                    <li key={at.id}>
                      <span className="ms-lista-texto">
                        <b>{at.titulo}</b>
                        <span>{celulas[k].manual!.motivo}</span>
                        <span className="ms-mudo">
                          nota {num(celulas[k].manual!.nota)}, por {celulas[k].manual!.autor} {quando(celulas[k].manual!.quando, mesa.agora)}
                        </span>
                      </span>
                    </li>
                  ) : null,
                )}
              </ul>
            </>
          )}
        </div>
        <div>
          <h2 className="ms-h2">O que fez por último</h2>
          {atividade.carregando && !atividade.dados ? (
            <p className="ms-mudo">Carregando...</p>
          ) : !linhaDoTempo.length ? (
            <p className="ms-mudo">Ainda não rodou nem entregou nada nesta turma.</p>
          ) : (
            <ol className="ms-tempo">
              {linhaDoTempo.map((l, k) => (
                <li key={k} className={l.tipo}>
                  <span className="ms-mudo">{quando(l.quando, mesa.agora)}</span>
                  <span>
                    {l.texto}
                    {l.detalhe && <span className="ms-mudo"> {l.detalhe}</span>}
                  </span>
                </li>
              ))}
            </ol>
          )}
          {entregas.length > 1 && (
            <p className="ms-mudo">
              Primeira entrega {quando(Math.min(...entregas.map((e) => e.quando)), mesa.agora)}, a última {quando(Math.max(...entregas.map((e) => e.quando)), mesa.agora)}
              {erros.length > 0 && `, ${duracao(Math.max(...erros.map((e) => e.quando)) - Math.min(...erros.map((e) => e.quando))) || 'pouco tempo'} entre o primeiro e o último erro`}.
            </p>
          )}
        </div>
      </div>
    </section>
  );
}
