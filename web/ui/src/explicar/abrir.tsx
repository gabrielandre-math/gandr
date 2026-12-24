// A porta do painel de explicar: a cena entrega o que mostra, e isto põe nela
// o botão e o painel. Baixa junto com a cena, e só o editor usa.
import { createRoot } from 'react-dom/client';
import './explicar.css';
import type { CenaAberta } from '../imersivo/porta';
import { Explicacao } from './Painel';

/** `exercicio` diz o enunciado e os testes na hora do pedido. */
export const explicar = (exercicio: () => Record<string, unknown>) => (cena: CenaAberta) => {
  const topo = cena.raiz.querySelector('.palco-topo')!;
  const botao = document.createElement('span');
  botao.className = 'explicar-entrada';
  topo.insertBefore(botao, topo.querySelector('.palco-chave'));
  const lugar = document.createElement('div');
  lugar.className = 'explicar-lugar';
  // o ponteiro no painel não mexe na cena
  lugar.addEventListener('pointermove', (e) => e.stopPropagation());
  cena.raiz.append(lugar);
  const raiz = createRoot(lugar);
  raiz.render(<Explicacao cena={cena} entrada={botao} exercicio={exercicio} />);
  return () => raiz.unmount();
};
