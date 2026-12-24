// Configurações da turma, no mesmo lugar do resto: o código de entrada, os
// dados, os professores, as chaves do app e o arquivamento. Usa a conta da
// tela de turmas (só no navegador).
import { useCallback, useEffect, useState } from 'react';
import { conta, type DetalhesDaTurma } from '../turmas/api';
import { ChavesDoApp, CodigoDeEntrada, DadosDaTurma, Professores } from '../turmas/Turma';
import { TURMA } from './api';
import { Situacao } from './comum';
import { AparenciaDaTurma } from './Aparencia';

export function ConfiguracoesDaTurma({ mudou }: { mudou?: () => void }) {
  const [t, setT] = useState<DetalhesDaTurma | null>(null);
  const [erro, setErro] = useState('');
  const recarregar = useCallback(() => {
    conta<DetalhesDaTurma>('GET', `turmas/${encodeURIComponent(TURMA)}`).then(setT, (e: Error) => setErro(e.message));
  }, []);
  useEffect(recarregar, [recarregar]);
  const arquivada = !!t?.arquivada;
  return (
    <Situacao carregando={!t && !erro} erro={erro}>
      {t && (
        <div className="ms-config">
          <AparenciaDaTurma t={t} mudou={() => mudou?.()} />
          {!arquivada && <CodigoDeEntrada id={t.id} codigo={t.codigo ?? null} />}
          <Professores id={t.id} professores={(t.membros ?? []).filter((m) => m.papel === 'professor')} arquivada={arquivada} recarregar={recarregar} />
          {!arquivada && <ChavesDoApp id={t.id} chaves={t.chaves ?? []} recarregar={recarregar} />}
          <DadosDaTurma t={t} recarregar={recarregar} voltar={() => (location.href = 'turmas.html')} />
        </div>
      )}
    </Situacao>
  );
}
