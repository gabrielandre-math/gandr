// O rodapé do telefone: as partes do editor, uma por vez.
import { Code, Footprints, LayoutGrid, ListChecks, NotebookText, SquareTerminal } from 'lucide-react';
import { useEstado, definir, type Aba } from '../estado';
import * as c from '../controle';
import { abrirAprender } from '../aprender/estado';

/** As abas de cada botão: as do mesmo grupo aparecem juntas no alto do painel. */
export const GRUPOS: Record<'passos' | 'mais', Aba[]> = {
  passos: ['Memoria', 'Fluxo', 'Mesa'],
  mais: ['Problemas', 'Diagramas', 'Complexidade', 'Testes', 'Terminal'],
};

/** O grupo do painel aberto, com as abas que dividem o botão com ele. */
export const grupoDe = (aba: Aba): Aba[] => Object.values(GRUPOS).find((g) => g.includes(aba)) ?? [aba];

let ultimoDoMais: Aba = 'Problemas';
let ultimoDosPassos: Aba = 'Memoria';

export function BarraTelefone() {
  const visao = useEstado((s) => s.visao);
  const painel = useEstado((s) => s.painel);
  const exercicio = useEstado((s) => s.exercicio);
  const erros = useEstado((s) => s.diagnosticos.filter((d) => d.severidade === 'erro').length);
  const prova = useEstado((s) => s.prova !== null || s.atividade !== null);
  if (GRUPOS.mais.includes(painel)) ultimoDoMais = painel;
  if (GRUPOS.passos.includes(painel)) ultimoDosPassos = painel;
  const noPainel = (abas: Aba[]) => visao === 'painel' && abas.includes(painel);
  const itens = [
    { id: 'Codigo', rotulo: 'Código', icone: Code, aqui: visao === 'codigo', ir: () => definir({ visao: 'codigo' }) },
    exercicio
      ? { id: 'Enunciado', rotulo: 'Enunciado', icone: NotebookText, aqui: noPainel(['Exercicio']), ir: () => c.mostrarAba('Exercicio') }
      : !prova && { id: 'Exercicios', rotulo: 'Exercícios', icone: ListChecks, aqui: false, ir: () => abrirAprender('exercicios') },
    { id: 'Saida', rotulo: 'Saída', icone: SquareTerminal, aqui: noPainel(['Saida']), ir: () => c.mostrarAba('Saida') },
    { id: 'Passos', rotulo: 'Passos', icone: Footprints, aqui: noPainel(GRUPOS.passos), ir: () => c.mostrarAba(ultimoDosPassos) },
    { id: 'Mais', rotulo: 'Painéis', icone: LayoutGrid, aqui: noPainel(GRUPOS.mais), ir: () => c.mostrarAba(ultimoDoMais) },
  ].filter((x) => !!x);
  return (
    <nav className="barra-telefone" aria-label="Partes do editor">
      {itens.map(({ id, rotulo, icone: Icone, aqui, ir }) => (
        <button key={id} type="button" id={`ir${id}`} aria-current={aqui ? 'page' : undefined} onClick={ir}>
          <Icone size={20} aria-hidden />
          <span>{rotulo}</span>
          {id === 'Mais' && erros > 0 && <b className="conta" aria-label={`${erros} ${erros === 1 ? 'erro' : 'erros'}`}>{erros}</b>}
        </button>
      ))}
    </nav>
  );
}
