// As abas Atividades e Alunos do painel: as mesmas telas da página da turma,
// falando com a API do painel. No app de computador elas saem pela chave do
// app; no navegador, pela sessão da conta.
import type { ChamarTurma, DetalhesDaTurma } from '../turmas/api';
import { AtividadesDoProfessor } from '../turmas/Atividades';
import { Alunos } from '../turmas/Turma';
import { api } from './api';
import { Situacao, useDados } from './comum';

const chamar: ChamarTurma = (metodo, rota, corpo) => api(metodo, rota, corpo);

function useDetalhes() {
  return useDados(() => api<DetalhesDaTurma>('GET', 'detalhes'), []);
}

export function AbaAtividades() {
  const r = useDetalhes();
  const t = r.dados;
  return (
    <Situacao carregando={r.carregando && !t} erro={r.erro}>
      {t && (
        <div className="tm-no-painel">
          <AtividadesDoProfessor atividades={t.atividades ?? []} arquivada={!!t.arquivada} chamar={chamar} recarregar={r.recarregar} />
        </div>
      )}
    </Situacao>
  );
}

export function AbaAlunos() {
  const r = useDetalhes();
  const t = r.dados;
  const alunos = (t?.membros ?? []).filter((m) => m.papel === 'aluno');
  return (
    <Situacao carregando={r.carregando && !t} erro={r.erro}>
      {t && (
        <div className="tm-no-painel">
          <Alunos chamar={chamar} alunos={alunos} arquivada={!!t.arquivada} recarregar={r.recarregar} />
        </div>
      )}
    </Situacao>
  );
}
