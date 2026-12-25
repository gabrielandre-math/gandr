// Na página da turma do aluno: os avisos e as mensagens do professor, da mais
// nova para a mais antiga, com a conversa de cada uma, e o botão para falar
// com o professor. Abrir uma mensagem conta como lida para o professor.
import { useCallback, useEffect, useState } from 'react';
import { AnimatePresence, motion } from 'motion/react';
import { MessageSquarePlus } from 'lucide-react';
import { AreaDeTexto, Botao, Campo, ErroDeCarga, Esqueleto, Janela, useAcao, useAvisos } from '../componentes/ui';
import { conta, type Conta } from './api';
import { assuntoLegivel, haQuanto, textoDoCorpo, type Mensagem, type Resposta } from './avisos';
import { CorpoLido } from './Corpo';
import { Fio } from './Fio';
import { MOLA, Secao } from './comum';

type MensagemDoAluno = Mensagem & { lida: number | null; fio: Resposta[]; campos: Record<string, string> };

const ROTULO: Record<string, string> = { aviso: 'Aviso', mensagem: 'Mensagem', retorno: 'Retorno da entrega', conversa: 'Conversa' };

export function MensagensDoAluno({ turma, eu }: { turma: string; eu: Conta }) {
  const [lista, setLista] = useState<MensagemDoAluno[] | null>(null);
  const [erro, setErro] = useState('');
  const [aberta, setAberta] = useState<number | null>(() => Number(new URLSearchParams(location.hash.slice(1)).get('mensagem')) || null);
  const [nova, setNova] = useState(false);
  const carregar = useCallback(() => {
    setErro('');
    conta<{ mensagens: MensagemDoAluno[] }>('GET', `turmas/${encodeURIComponent(turma)}/mensagens`).then((r) => setLista(r.mensagens), (e: Error) => setErro(e.message));
  }, [turma]);
  useEffect(carregar, [carregar]);
  useEffect(() => {
    const mudou = () => {
      const m = Number(new URLSearchParams(location.hash.slice(1)).get('mensagem'));
      if (m) {
        setAberta(m);
        carregar();
      }
    };
    addEventListener('hashchange', mudou);
    return () => removeEventListener('hashchange', mudou);
  }, [carregar]);
  const abrir = (m: MensagemDoAluno) => {
    const fechar = aberta === m.id;
    setAberta(fechar ? null : m.id);
    if (!fechar && !m.lida) {
      setLista((l) => l && l.map((x) => (x.id === m.id ? { ...x, lida: Date.now() / 1000 } : x)));
      void conta('GET', `mensagens/${m.id}`).catch(() => {});
    }
  };
  const naoLidas = lista?.filter((m) => !m.lida).length ?? 0;
  return (
    <Secao
      titulo="Avisos e mensagens"
      texto={naoLidas ? `${naoLidas} sem ler. As respostas vão só para o professor.` : 'O que o professor mandou para a turma e para você. As respostas vão só para o professor.'}
      acao={
        <Botao tamanho="p" icone={<MessageSquarePlus size={14} />} onClick={() => setNova(true)}>
          Falar com o professor
        </Botao>
      }
    >
      {erro ? (
        <ErroDeCarga mensagem={erro} tentar={carregar} />
      ) : !lista ? (
        <Esqueleto linhas={3} alto={40} />
      ) : lista.length === 0 ? (
        <p className="ma-vazio pn-texto-2">Nada por aqui ainda. Quando o professor mandar um aviso, ele aparece aqui e no sino.</p>
      ) : (
        <ul className="ma-lista">
          {lista.map((m, i) => {
            const aberto = aberta === m.id;
            const podeResponder = m.tipo === 'conversa' || m.tipo === 'retorno' || m.responder;
            return (
              <motion.li key={m.id} className={`ma-item ${aberto ? 'aberta' : ''} ${m.lida ? '' : 'nova'}`} initial={{ opacity: 0, y: 6 }} animate={{ opacity: 1, y: 0 }} transition={{ delay: Math.min(i, 8) * 0.03, duration: 0.22, ease: MOLA }}>
                <button type="button" className="ma-cabeca" aria-expanded={aberto} onClick={() => abrir(m)}>
                  <span className="ma-ponto" aria-hidden />
                  <span className="ma-texto">
                    <strong>{assuntoLegivel(m.assunto, m.campos)}</strong>
                    {!aberto && <span className="ma-resumo">{m.tipo === 'conversa' ? m.fio[m.fio.length - 1]?.texto : textoDoCorpo(m.corpo, m.campos).replace(/\s+/g, ' ')}</span>}
                  </span>
                  <span className="ma-meta pn-texto-3">
                    {ROTULO[m.tipo]}, {m.tipo === 'conversa' ? 'você' : m.autor_nome}, {haQuanto(m.enviada ?? m.criada)}
                    {m.fio.length > 0 && m.tipo !== 'conversa' ? `, ${m.fio.length} ${m.fio.length === 1 ? 'resposta' : 'respostas'}` : ''}
                  </span>
                </button>
                <AnimatePresence initial={false}>
                  {aberto && (
                    <motion.div className="ma-aberta" initial={{ height: 0, opacity: 0 }} animate={{ height: 'auto', opacity: 1 }} exit={{ height: 0, opacity: 0 }} transition={{ duration: 0.24, ease: MOLA }}>
                      {m.tipo !== 'conversa' && <CorpoLido corpo={m.corpo} campos={m.campos} />}
                      {(podeResponder || m.fio.length > 0) && <Fio mensagem={m.id} fio={m.fio} eu={eu.id} podeResponder={podeResponder} mudou={carregar} />}
                    </motion.div>
                  )}
                </AnimatePresence>
              </motion.li>
            );
          })}
        </ul>
      )}
      <NovaConversa
        aberta={nova}
        turma={turma}
        fechar={() => setNova(false)}
        criou={(id) => {
          setNova(false);
          setAberta(id);
          carregar();
        }}
      />
    </Secao>
  );
}

function NovaConversa({ aberta, turma, fechar, criou }: { aberta: boolean; turma: string; fechar: () => void; criou: (id: number) => void }) {
  const [assunto, setAssunto] = useState('');
  const [texto, setTexto] = useState('');
  const [falta, setFalta] = useState(false);
  const enviar = useAcao();
  const avisar = useAvisos();
  return (
    <Janela
      aberta={aberta}
      aoFechar={fechar}
      titulo="Falar com o professor"
      descricao="Só o professor da turma lê. Ele recebe aqui no Gandr e, se quiser, por e-mail."
      acoes={
        <>
          <Botao variante="fantasma" onClick={fechar}>
            Cancelar
          </Botao>
          <Botao
            variante="primario"
            carregando={enviar.andando}
            disabled={enviar.andando}
            onClick={() => {
              if (texto.trim().length < 2) {
                setFalta(true);
                return;
              }
              void enviar.rodar(async () => {
                const r = await conta<{ mensagem: number }>('POST', `turmas/${encodeURIComponent(turma)}/conversa`, { assunto, texto });
                setAssunto('');
                setTexto('');
                avisar({ texto: 'Mensagem enviada ao professor', tipo: 'certo' });
                criou(r.mensagem);
              });
            }}
          >
            Enviar
          </Botao>
        </>
      }
    >
      <div className="ma-nova">
        <Campo rotulo="Assunto (opcional)" value={assunto} onChange={(e) => setAssunto(e.target.value)} maxLength={140} placeholder="Dúvida na Lista 2" />
        <AreaDeTexto rotulo="Mensagem" linhas={5} value={texto} onChange={(e) => (setTexto(e.target.value), setFalta(false))} maxLength={4000} />
        {(falta || enviar.erro) && <span className="em-erro">{falta ? 'Escreva a mensagem antes de enviar.' : enviar.erro}</span>}
      </div>
    </Janela>
  );
}
