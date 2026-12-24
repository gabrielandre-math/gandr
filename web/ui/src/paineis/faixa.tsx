// Um vetor de dezenas de milhares de posições travava a tela por vários
// segundos se cada uma virasse uma caixinha. Ele aparece uma faixa por vez,
// aberta onde o passo mexeu, e dá para andar por todas.
import { useState } from 'react';
import { ChevronLeft, ChevronRight, ChevronsLeft, ChevronsRight } from 'lucide-react';
import { BotaoIcone } from '../componentes/ui';

export const FAIXA = 200;

export function useFaixa(total: number, mudou: number, passo: number, tamanho = FAIXA, nome = '') {
  const [faixa, setFaixa] = useState(() => (mudou >= 0 ? Math.floor(mudou / tamanho) : 0));
  const [vistoEm, setVistoEm] = useState(passo);
  let atual = faixa;
  if (passo !== vistoEm) {
    setVistoEm(passo);
    if (mudou >= 0 && Math.floor(mudou / tamanho) !== faixa) setFaixa((atual = Math.floor(mudou / tamanho)));
  }
  const ultima = Math.max(0, Math.ceil(total / tamanho) - 1);
  atual = Math.min(atual, ultima);
  const de = atual * tamanho;
  const ate = Math.min(total, de + tamanho);
  const num = (n: number) => n.toLocaleString('pt-BR');
  const itens = nome || 'itens';
  const primeiros = nome.endsWith('as') ? 'Primeiras' : 'Primeiros';
  const ultimos = nome.endsWith('as') ? 'Últimas' : 'Últimos';
  const proximos = nome.endsWith('as') ? 'Próximas' : 'Próximos';
  const controle =
    total > tamanho ? (
      <div className="faixa-de-itens">
        <span>{`${nome ? `${nome} ` : ''}${num(de)} a ${num(ate - 1)} de ${num(total)}`}</span>
        <BotaoIcone rotulo={`${primeiros} ${itens}`} icone={<ChevronsLeft size={14} />} onClick={() => setFaixa(0)} disabled={atual === 0} />
        <BotaoIcone rotulo={`${itens[0].toUpperCase()}${itens.slice(1)} anteriores`} icone={<ChevronLeft size={14} />} onClick={() => setFaixa(atual - 1)} disabled={atual === 0} />
        <BotaoIcone rotulo={`${proximos} ${itens}`} icone={<ChevronRight size={14} />} onClick={() => setFaixa(atual + 1)} disabled={atual === ultima} />
        <BotaoIcone rotulo={`${ultimos} ${itens}`} icone={<ChevronsRight size={14} />} onClick={() => setFaixa(ultima)} disabled={atual === ultima} />
      </div>
    ) : null;
  return { de, ate, controle };
}
