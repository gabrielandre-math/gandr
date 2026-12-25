// Erros da turma: cada erro uma vez, com as atividades onde apareceu, quantos
// alunos tiveram e quem ainda não resolveu. A dica para quem não resolveu se
// escreve na própria linha.
import { useMemo, useState } from 'react';
import { api, type Inicio } from './api';
import { quando, useDados } from './comum';
import type { Destino } from './Mesa';
import type { ErrosDaTurma, GrupoDeErro, Mesa } from './mesaApi';
import { AbaTravas } from './Travas';
import { Botao, Estado, Marcar, Progresso, Selecao, useAcao, useAvisos, Vazio } from '../componentes/ui';

const maiuscula = (t: string) => (t ? t[0].toUpperCase() + t.slice(1) : t);

export function OndeTrava({ mesa, inicio, ir, exercicio }: { mesa: Mesa; inicio: Inicio; ir: (d: Destino) => void; exercicio?: string }) {
  const erros = useDados(() => api<ErrosDaTurma>('GET', 'erros'), []);
  const [atividade, setAtividade] = useState<number | 'todas'>('todas');
  const [aberto, setAberto] = useState<string | null>(null);
  const d = erros.dados;
  const grupos = useMemo(() => (d?.erros ?? []).filter((g) => atividade === 'todas' || g.atividades.some((a) => a.atividade === atividade)), [d, atividade]);
  const atividadesComErro = mesa.atividades.filter((a) => (d?.erros ?? []).some((g) => g.atividades.some((x) => x.atividade === a.id)));

  if (exercicio) {
    return (
      <section className="ms-parte">
        <header className="ms-cabeca">
          <div>
            <button type="button" className="ms-link ms-voltar" onClick={() => ir({ parte: 'trava' })}>
              Erros da turma
            </button>
            <h1>Erros por linha</h1>
            <p className="ms-sub">Os erros, os testes ocultos que mais falham e as linhas com mais erro num exercício.</p>
          </div>
        </header>
        <div className="ms-antiga">
          <AbaTravas inicio={inicio} inicial={exercicio} />
        </div>
      </section>
    );
  }

  return (
    <section className="ms-parte">
      <header className="ms-cabeca">
        <div>
          <h1>Erros da turma</h1>
          <p className="ms-sub">Os erros ao rodar ou entregar, do que mais alunos tiveram para o que menos.</p>
        </div>
        {atividadesComErro.length > 1 && (
          <Selecao
            rotulo="Atividade"
            valor={String(atividade)}
            aoMudar={(v) => setAtividade(v === 'todas' ? 'todas' : Number(v))}
            opcoes={[{ valor: 'todas', rotulo: 'Todas as atividades' }, ...atividadesComErro.map((a) => ({ valor: String(a.id), rotulo: a.titulo }))]}
          />
        )}
      </header>
      <Estado carregando={erros.carregando && !d} erro={erros.erro} tentar={erros.recarregar}>
        {d &&
          (!grupos.length ? (
            <Vazio titulo="Nenhum erro registrado">Os erros aparecem aqui quando os alunos rodam ou entregam um programa que não compila ou para no meio.</Vazio>
          ) : (
            <ol className="ms-erros">
              {grupos.map((g) => (
                <Grupo key={g.codigo} g={g} total={d.alunos} agora={mesa.agora} aberto={aberto === g.codigo} abrir={() => setAberto(aberto === g.codigo ? null : g.codigo)} ir={ir} mandou={erros.recarregar} />
              ))}
            </ol>
          ))}
      </Estado>
    </section>
  );
}

function Grupo({ g, total, agora, aberto, abrir, ir, mandou }: { g: GrupoDeErro; total: number; agora: number; aberto: boolean; abrir: () => void; ir: (d: Destino) => void; mandou: () => void }) {
  const presos = g.alunos.filter((a) => !a.resolveu);
  const [marcados, setMarcados] = useState<Set<string>>(() => new Set(presos.map((a) => a.usuario)));
  const [texto, setTexto] = useState('');
  const acao = useAcao();
  const avisar = useAvisos();
  const indo = acao.andando;
  const enviar = () =>
    acao.rodar(async () => {
      // a dica fica no exercício: uma por exercício onde o aluno marcado errou e ainda não resolveu
      const porExercicio = new Map<string, string[]>();
      for (const a of presos.filter((x) => marcados.has(x.usuario))) {
        for (const o of a.onde.filter((x) => !x.resolveu)) porExercicio.set(o.exercicio, [...(porExercicio.get(o.exercicio) ?? []), a.usuario]);
      }
      for (const [exercicio, usuarios] of porExercicio) await api('POST', 'dica', { exercicio, texto, usuarios });
      avisar({ tipo: 'certo', texto: marcados.size === 1 ? 'Dica enviada para 1 aluno. Ela aparece no editor, junto do exercício.' : `Dica enviada para ${marcados.size} alunos. Ela aparece no editor, junto do exercício.` });
      setTexto('');
      mandou();
    });
  const nomesCurtos = (l: typeof g.alunos) => l.map((a) => a.nome.split(' ')[0]).join(', ');
  return (
    <li className={`ms-erro ${aberto ? 'aberto' : ''}`}>
      <div className="ms-erro-linha">
        <button type="button" className="ms-erro-titulo" aria-expanded={aberto} onClick={abrir}>
          <b>{maiuscula(g.titulo) || 'Erro sem título'}</b>
          <span className="ms-mudo">
            <code>{g.codigo}</code>, {g.atividades.map((a) => a.titulo).join(' e ')}, última vez {quando(g.quando, agora)}
          </span>
        </button>
        <span className="ms-erro-numeros">
          <Progresso
            rotulo="Alunos com este erro"
            fina
            maximo={total}
            pedacos={[
              { valor: presos.length, tom: 'erro', rotulo: 'sem resolver' },
              { valor: g.alunos.length - presos.length, tom: 'verde', rotulo: 'resolveram' },
            ]}
          />
          <span>
            <b>{g.alunos.length}</b> de {total} alunos,{' '}
            <b className={presos.length ? 'ms-t-travou' : 'ms-t-completa'}>{presos.length ? `${presos.length} sem resolver` : 'todos resolveram'}</b>
          </span>
        </span>
      </div>
      {presos.length > 0 && (
        <form
          className="ms-dica-linha"
          onSubmit={(e) => {
            e.preventDefault();
            if (!texto.trim()) {
            (e.currentTarget.elements.namedItem('dica') as HTMLInputElement | null)?.focus();
            return;
          }
          if (marcados.size) void enviar();
          }}
        >
          <input name="dica" value={texto} maxLength={600} onChange={(e) => setTexto(e.target.value)} placeholder={`Dica para ${nomesCurtos(presos.filter((a) => marcados.has(a.usuario))) || 'ninguém marcado'}`} aria-label="Texto da dica" />
          <Botao type="submit" tamanho="p" carregando={indo} disabled={!marcados.size}>
            {marcados.size === 1 ? 'Mandar para 1' : `Mandar para ${marcados.size}`}
          </Botao>
          <button type="button" className="ms-link" onClick={abrir} aria-expanded={aberto}>
            {aberto ? 'Fechar' : 'Escolher alunos'}
          </button>
        </form>
      )}
      {acao.erro && <p className="ms-erro ms-erro-estado">{acao.erro}</p>}
      {aberto && (
        <div className="ms-erro-corpo">
          {presos.length > 0 && (
            <div>
              <span className="ms-mudo">Sem resolver, recebem a dica</span>
              <div className="ms-marcar-alunos">
                {presos.map((a) => (
                  <Marcar
                    key={a.usuario}
                    marcado={marcados.has(a.usuario)}
                    aoMudar={(v) => {
                      const n = new Set(marcados);
                      if (v) n.add(a.usuario);
                      else n.delete(a.usuario);
                      setMarcados(n);
                    }}
                    nota={`${a.vezes}x${a.linha ? `, linha ${a.linha}` : ''}`}
                  >
                    {a.nome}
                  </Marcar>
                ))}
              </div>
            </div>
          )}
          <div>
            {presos.length < g.alunos.length && (
              <p>
                <span className="ms-mudo">Já resolveram:</span> {nomesCurtos(g.alunos.filter((a) => a.resolveu))}
              </p>
            )}
            {g.atividades.map((a) => (
              <p key={a.atividade}>
                <button type="button" className="ms-link" onClick={() => ir({ parte: 'trava', exercicio: a.exercicio })}>
                  Erros por linha em {a.titulo}
                </button>
              </p>
            ))}
          </div>
        </div>
      )}
    </li>
  );
}
