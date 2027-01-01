// As abas Atividades e Alunos do painel: as mesmas telas da página da turma,
// falando com a API do painel. No app de computador elas saem pela chave do
// app; no navegador, pela sessão da conta. Enquanto carrega, um esqueleto do
// tamanho da lista; se falhar, o erro com Tentar de novo.
import type { ChamarTurma, DetalhesDaTurma } from '../turmas/api';
import { AtividadesDoProfessor } from '../turmas/Atividades';
import { Alunos } from '../turmas/Turma';
import { api } from './api';
import { EsqueletoDeTabela, Situacao, useDados } from './comum';

const chamar: ChamarTurma = (metodo, rota, corpo) => api(metodo, rota, corpo);

/** A lista da aba. `mudou` avisa a mesa, que tem as contagens da turma. */
function useDetalhes(mudou: () => void) {
  const r = useDados(() => api<DetalhesDaTurma>('GET', 'detalhes'), []);
  return {
    ...r,
    recarregar: () => {
      r.recarregar();
      mudou();
    },
  };
}

export function AbaAtividades({ mudou }: { mudou: () => void }) {
  const r = useDetalhes(mudou);
  const t = r.dados;
  return (
    <Situacao carregando={r.carregando && !t} erro={r.erro} tentar={r.recarregar} esqueleto={<EsqueletoDeTabela linhas={5} colunas={3} />}>
      {t && (
        <div className="tm-no-painel">
          <AtividadesDoProfessor atividades={t.atividades ?? []} arquivada={!!t.arquivada} chamar={chamar} recarregar={r.recarregar} />
        </div>
      )}
    </Situacao>
  );
}

export function AbaAlunos({ mudou }: { mudou: () => void }) {
  const r = useDetalhes(mudou);
  const t = r.dados;
  const alunos = (t?.membros ?? []).filter((m) => m.papel === 'aluno');
  return (
    <Situacao carregando={r.carregando && !t} erro={r.erro} tentar={r.recarregar} esqueleto={<EsqueletoDeTabela linhas={5} colunas={3} />}>
      {t && (
        <div className="tm-no-painel">
          <Alunos chamar={chamar} alunos={alunos} arquivada={!!t.arquivada} recarregar={r.recarregar} />
        </div>
      )}
    </Situacao>
  );
}
