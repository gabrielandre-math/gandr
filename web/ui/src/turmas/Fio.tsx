// A conversa de uma mensagem entre um aluno e o professor: as respostas em
// ordem e a caixa para responder. Cada aluno vê só a própria conversa.
import { useState, type KeyboardEvent } from 'react';
import { AnimatePresence, motion } from 'motion/react';
import { Send } from 'lucide-react';
import { AreaDeTexto, Atalho, Botao, Pessoa, TECLA_CMD, useAcao } from '../componentes/ui';
import { conta } from './api';
import { haQuanto, type Resposta } from './avisos';
import { MOLA } from './comum';

export function Fio({ mensagem, aluno, fio: inicial, eu, podeResponder = true, mudou }: { mensagem: number; aluno?: number; fio: Resposta[]; eu: number; podeResponder?: boolean; mudou?: () => void }) {
  const [fio, setFio] = useState(inicial);
  const [texto, setTexto] = useState('');
  const [falta, setFalta] = useState(false);
  const enviar = useAcao();
  const responder = () => {
    const t = texto.trim();
    if (enviar.andando) return;
    if (t.length < 2) {
      setFalta(true);
      return;
    }
    void enviar.rodar(async () => {
      const r = await conta<{ fio: Resposta[] }>('POST', `mensagens/${mensagem}/responder`, { texto: t, aluno });
      setFio(r.fio);
      setTexto('');
      mudou?.();
    });
  };
  const tecla = (e: KeyboardEvent) => {
    if (e.key === 'Enter' && (e.metaKey || e.ctrlKey)) {
      e.preventDefault();
      responder();
    }
  };
  return (
    <div className="fi">
      {fio.length > 0 && (
        <ol className="fi-lista">
          <AnimatePresence initial={false}>
            {fio.map((r) => (
              <motion.li key={r.id} className={`fi-item ${r.autor === eu ? 'meu' : ''}`} initial={{ opacity: 0, y: 6 }} animate={{ opacity: 1, y: 0 }} transition={{ duration: 0.22, ease: MOLA }}>
                <Pessoa nome={r.nome} chave={r.autor} tamanho={26} />
                <div className="fi-balao">
                  <span className="fi-quem">
                    {r.autor === eu ? 'Você' : r.nome}, {haQuanto(r.criada)}
                  </span>
                  <p>{r.texto}</p>
                </div>
              </motion.li>
            ))}
          </AnimatePresence>
        </ol>
      )}
      {podeResponder && (
        <div className="fi-caixa">
          <AreaDeTexto rotulo="Responder" linhas={2} value={texto} onChange={(e) => (setTexto(e.target.value), setFalta(false))} onKeyDown={tecla} placeholder="Escreva a resposta" maxLength={4000} />
          <div className="fi-caixa-pe">
            <span className="pn-texto-3">
              <Atalho teclas={[TECLA_CMD, 'Enter']} /> envia
            </span>
            {(enviar.erro || falta) && <span className="em-erro">{falta ? 'Escreva a resposta antes de enviar.' : enviar.erro}</span>}
            <Botao tamanho="p" variante="primario" icone={<Send size={14} />} carregando={enviar.andando} disabled={enviar.andando} onClick={responder}>
              {enviar.estado === 'certo' ? 'Enviada' : 'Responder'}
            </Botao>
          </div>
        </div>
      )}
    </div>
  );
}
