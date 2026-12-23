// Os exercícios do livro no Aprender: a lista inteira, por capítulo, e o fim de cada capítulo do livro
// com os exercícios dele. Um clique abre o exercício no editor.
import { useEffect } from 'react';
import { ArrowRight, Check, CircleDashed } from 'lucide-react';
import { andamentoDe, carregarBanco, DISCIPLINAS, feitosEm, ondeParou, useBanco, type Capitulo } from '../banco';
import type { DadosExercicio } from '../estado';
import { abrirDoBanco } from '../controle';
import { fecharAprender, irPara } from './estado';
import { Botao } from '../componentes/ui';

function abrir(d: DadosExercicio) {
  fecharAprender();
  void abrirDoBanco(d.id!);
}

function Linhas({ exercicios }: { exercicios: DadosExercicio[] }) {
  const progresso = useBanco((s) => s.progresso);
  return (
    <ol className="ap-exercicios">
      {exercicios.map((d, i) => {
        const a = andamentoDe(progresso, d);
        return (
          <li key={d.id}>
            <button type="button" className={`ap-exercicio ${a ?? ''}`} onClick={() => abrir(d)}>
              <span className="ap-exercicio-n" aria-hidden>
                {i + 1}
              </span>
              <span className="ap-exercicio-titulo">{d.titulo}</span>
              {a === 'feito' ? (
                <span className="ap-exercicio-estado">
                  <Check size={14} aria-hidden /> resolvido
                </span>
              ) : a === 'comecou' ? (
                <span className="ap-exercicio-estado">
                  <CircleDashed size={13} aria-hidden /> começado
                </span>
              ) : null}
            </button>
          </li>
        );
      })}
    </ol>
  );
}

const quantos = (feitos: number, total: number) => (feitos === total ? `${total} de ${total}, completo` : `${feitos} de ${total}`);

/** No fim de um capítulo do livro: os exercícios dele. */
export function ExerciciosDoCapitulo({ livro }: { livro: string }) {
  const capitulos = useBanco((s) => s.capitulos);
  const progresso = useBanco((s) => s.progresso);
  useEffect(() => void carregarBanco().catch(() => {}), []);
  const c = capitulos?.find((x) => x.livro === livro);
  if (!c) return null;
  return (
    <section className="ap-do-capitulo" aria-label="Exercícios deste capítulo">
      <header>
        <h2>Resolva no editor</h2>
        <span>{quantos(feitosEm(progresso, c.exercicios), c.exercicios.length)}</span>
      </header>
      <Linhas exercicios={c.exercicios} />
    </section>
  );
}

function BlocoDoCapitulo({ c }: { c: Capitulo }) {
  const progresso = useBanco((s) => s.progresso);
  return (
    <section className="ap-do-capitulo">
      <header>
        <h3>
          {c.numero}. {c.titulo}
        </h3>
        <span>{quantos(feitosEm(progresso, c.exercicios), c.exercicios.length)}</span>
        <button type="button" className="ap-link" onClick={() => irPara(`livro/${c.livro}`)}>
          Ler o capítulo
        </button>
      </header>
      <Linhas exercicios={c.exercicios} />
    </section>
  );
}

/** A página "Exercícios" do Aprender. */
export function PaginaExercicios() {
  const capitulos = useBanco((s) => s.capitulos);
  const erro = useBanco((s) => s.erro);
  const progresso = useBanco((s) => s.progresso);
  useEffect(() => void carregarBanco().catch(() => {}), []);
  if (!capitulos)
    return (
      <article className="ap-artigo">
        <h1>Exercícios</h1>
        <p className="ap-lead">{erro || 'Carregando os exercícios...'}</p>
        {erro && <Botao onClick={() => void carregarBanco().catch(() => {})}>Tentar de novo</Botao>}
      </article>
    );
  const todos = capitulos.flatMap((c) => c.exercicios);
  const feitos = feitosEm(progresso, todos);
  const proximo = ondeParou(capitulos, progresso);
  const mexeu = Object.keys(progresso).length > 0;
  const disciplinas = [...new Set(capitulos.map((c) => c.disciplina))];
  return (
    <article className="ap-artigo ap-pagina-exercicios">
      <h1>Exercícios</h1>
      <p className="ap-lead">
        São {todos.length} exercícios na ordem do livro. Cada um só usa o que já apareceu até o capítulo dele, abre no editor e é corrigido na hora.
        {feitos > 0 && ` Você já resolveu ${feitos}.`}
      </p>
      {proximo ? (
        <div className="ap-continuar">
          <Botao variante="primario" id="btContinuarExercicio" icone={<ArrowRight size={15} />} onClick={() => abrir(proximo)}>
            {mexeu ? 'Continuar' : 'Começar pelo primeiro'}
          </Botao>
          <span>{proximo.titulo}</span>
        </div>
      ) : (
        <p className="ap-lead">Todos resolvidos.</p>
      )}
      {disciplinas.map((d) => (
        <div key={d} className="ap-disciplina">
          <h2>{DISCIPLINAS[d] ?? d}</h2>
          {capitulos.filter((c) => c.disciplina === d).map((c) => (
            <BlocoDoCapitulo key={c.numero} c={c} />
          ))}
        </div>
      ))}
    </article>
  );
}
