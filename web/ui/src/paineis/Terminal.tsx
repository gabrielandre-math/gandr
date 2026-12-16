// Terminal do Gandr: declarações continuam valendo de um comando para o outro.
import { useEffect, useRef, useState } from 'react';
import { motion } from 'motion/react';
import { Square, RotateCcw, Eraser } from 'lucide-react';
import { useEstado } from '../estado';
import * as c from '../controle';
import { Botao } from '../componentes/ui';

export function Terminal() {
  const linhas = useEstado((s) => s.terminalLinhas);
  const ocupado = useEstado((s) => s.terminalOcupado);
  const [texto, setTexto] = useState('');
  const historico = useRef<HTMLDivElement>(null);
  const campo = useRef<HTMLTextAreaElement>(null);

  useEffect(() => {
    c.abrirTerminal();
  }, []);
  useEffect(() => {
    const h = historico.current;
    if (h) h.scrollTop = h.scrollHeight;
  }, [linhas]);
  useEffect(() => {
    const t = campo.current;
    if (!t) return;
    t.style.height = 'auto';
    t.style.height = `${Math.min(t.scrollHeight, 220)}px`;
  }, [texto]);

  const continuacao = texto.includes('\n');
  const situacao = ocupado ? 'Avaliando...' : continuacao ? 'Continue o bloco; Enter numa linha que fecha avalia.' : 'Digite uma expressão ou declaração e tecle Enter.';

  const aoTeclar = async (e: React.KeyboardEvent<HTMLTextAreaElement>) => {
    const t = e.currentTarget;
    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault();
      const novo = await c.enviarTerminal(texto);
      setTexto(novo);
      requestAnimationFrame(() => {
        campo.current?.focus();
        const n = novo.length;
        campo.current?.setSelectionRange(n, n);
      });
      return;
    }
    if (e.key === 'Tab' && !e.shiftKey) {
      e.preventDefault();
      const ini = t.selectionStart;
      const novo = `${texto.slice(0, ini)}    ${texto.slice(t.selectionEnd)}`;
      setTexto(novo);
      requestAnimationFrame(() => t.setSelectionRange(ini + 4, ini + 4));
      return;
    }
    const naPrimeira = !texto.slice(0, t.selectionStart).includes('\n');
    const naUltima = !texto.slice(t.selectionEnd).includes('\n');
    if ((e.key === 'ArrowUp' && naPrimeira) || (e.key === 'ArrowDown' && naUltima)) {
      const r = c.historicoTerminal(e.key === 'ArrowUp' ? -1 : 1, texto);
      if (r !== null) {
        e.preventDefault();
        setTexto(r);
        requestAnimationFrame(() => t.setSelectionRange(r.length, r.length));
      }
    }
    if (e.key === 'c' && e.ctrlKey && ocupado) {
      e.preventDefault();
      c.pararTerminal();
    }
  };

  return (
    <div className="painel-terminal" onClick={(e) => {
      if ((e.target as HTMLElement).closest('button, a, textarea') || window.getSelection()?.toString()) return;
      campo.current?.focus();
    }}>
      <div className="cabeca-painel">
        <span id="situacaoTerminal" className={`situacao ${ocupado ? 'ocupado' : ''}`} aria-live="polite">
          {ocupado && <span className="giro giro-p" aria-hidden />}
          {situacao}
        </span>
        <span className="espaco" />
        <Botao variante="fantasma" tamanho="p" id="btPararTerminal" icone={<Square size={12} fill="currentColor" />} disabled={!ocupado} onClick={c.pararTerminal}>
          Parar
        </Botao>
        <Botao variante="fantasma" tamanho="p" id="btReiniciarTerminal" title="Esquece tudo o que foi declarado (:limpar)" icone={<RotateCcw size={14} />} onClick={c.reiniciarTerminal}>
          Recomeçar
        </Botao>
        <Botao variante="fantasma" tamanho="p" id="btLimparTerminal" title="Limpa a tela; as declarações continuam valendo" icone={<Eraser size={14} />} onClick={c.limparTelaTerminal}>
          Limpar tela
        </Botao>
      </div>
      <div className="terminal" ref={historico} id="terminalHistorico" role="log" aria-live="polite" tabIndex={0} aria-label="Histórico do terminal">
        {linhas.map((l) => (
          <motion.pre
            key={l.id}
            className={`linha-terminal ${l.classe}`}
            initial={{ opacity: 0, y: 6 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.18, ease: 'easeOut' }}
          >
            {l.classe === 'comando' ? l.texto.split('\n').map((t, i) => <span key={i} data-prompt={i ? '..' : '>>'}>{t}{'\n'}</span>) : l.texto}
          </motion.pre>
        ))}
        <div className="terminal-linha">
          <span className="terminal-prompt" aria-hidden>
            {texto.split('\n').map((_, i) => <span key={i}>{i ? '..' : '>>'}</span>)}
          </span>
          <textarea
            ref={campo}
            id="terminalEntrada"
            rows={1}
            spellCheck={false}
            autoCapitalize="off"
            autoComplete="off"
            aria-label="Comando do terminal"
            placeholder="por exemplo: var x = 3 * 7"
            value={texto}
            onChange={(e) => setTexto(e.target.value)}
            onKeyDown={aoTeclar}
            readOnly={ocupado}
          />
        </div>
      </div>
      <p className="nota dica-terminal">
        Enter avalia; Shift+Enter quebra a linha; blocos com <code>{'{'}</code> continuam até fechar; setas trazem os comandos anteriores. <code>:ajuda</code> mostra os comandos.
      </p>
    </div>
  );
}
