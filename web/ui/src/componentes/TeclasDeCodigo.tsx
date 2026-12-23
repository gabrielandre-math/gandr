// A fileira de teclas em cima do teclado do aparelho: os sinais que no celular ficam escondidos em duas ou três
// telas do teclado, o Tab, as setas e o desfazer. Aparece com o cursor no código.
import { ArrowDown, ArrowLeft, ArrowRight, ArrowUp, IndentIncrease, KeyboardOff, Undo2 } from 'lucide-react';
import * as ed from '../editor/editor';

const SINAIS = ['{', '}', '(', ')', '"', ';', '=', '[', ']', '<', '>', '+', '-', '*', '/', '%', '.', ',', ':', '!', '$'];
const NOMES: Record<string, string> = {
  '{': 'Abre chaves', '}': 'Fecha chaves', '(': 'Abre parênteses', ')': 'Fecha parênteses', '"': 'Aspas', ';': 'Ponto e vírgula', '=': 'Igual',
  '[': 'Abre colchetes', ']': 'Fecha colchetes', '<': 'Menor', '>': 'Maior', '+': 'Mais', '-': 'Menos', '*': 'Vezes', '/': 'Barra', '%': 'Por cento',
  '.': 'Ponto', ',': 'Vírgula', ':': 'Dois pontos', '!': 'Exclamação', $: 'Cifrão',
};

export function TeclasDeCodigo() {
  // o toque não pode tirar o cursor do código: o teclado do aparelho fecharia
  const segurar = (e: React.SyntheticEvent) => e.preventDefault();
  const tecla = (rotulo: string, conteudo: React.ReactNode, fazer: () => void, id?: string) => (
    <button key={rotulo} type="button" id={id} aria-label={rotulo} tabIndex={-1} onPointerDown={segurar} onMouseDown={segurar} onClick={fazer}>
      {conteudo}
    </button>
  );
  return (
    <div className="teclas-codigo" role="toolbar" aria-label="Teclas de código">
      <div className="teclas-trilho">
        {tecla('Tab', <IndentIncrease size={18} aria-hidden />, () => ed.apertar('Tab'), 'teclaTab')}
        {SINAIS.map((s) => tecla(NOMES[s], s, () => ed.digitar(s)))}
        {tecla('Esquerda', <ArrowLeft size={18} aria-hidden />, () => ed.apertar('ArrowLeft'))}
        {tecla('Direita', <ArrowRight size={18} aria-hidden />, () => ed.apertar('ArrowRight'))}
        {tecla('Para cima', <ArrowUp size={18} aria-hidden />, () => ed.apertar('ArrowUp'))}
        {tecla('Para baixo', <ArrowDown size={18} aria-hidden />, () => ed.apertar('ArrowDown'))}
      </div>
      <div className="teclas-fixas">
        {tecla('Desfazer', <Undo2 size={18} aria-hidden />, ed.desfazer, 'teclaDesfazer')}
        <button type="button" id="teclaFechar" aria-label="Fechar o teclado" tabIndex={-1} onMouseDown={segurar} onClick={() => ed.editor()?.contentDOM.blur()}>
          <KeyboardOff size={18} aria-hidden />
        </button>
      </div>
    </div>
  );
}
