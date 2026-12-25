// A faixa da prova de uma atividade da turma: o relógio até o fim, as questões na ordem sorteada para este
// aluno (com as já entregues marcadas) e o botão de terminar.
import { MascoteAqui } from '../explicar/mascotes/Aqui';
import { useEffect, useState } from 'react';
import { motion } from 'motion/react';
import { Check } from 'lucide-react';
import { useEstado } from '../estado';
import * as c from '../controle';
import { abrirQuestao, terminarProva } from '../turma';
import { Botao } from './ui';

function falta(segundos: number) {
  const s = Math.max(0, Math.floor(segundos));
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  const ss = s % 60;
  if (h) return `${h} h ${String(m).padStart(2, '0')} min`;
  if (m >= 10) return `${m} min`;
  return `${m}:${String(ss).padStart(2, '0')}`;
}

const hora = (t: number) => new Date(t * 1000).toLocaleTimeString('pt-BR', { hour: '2-digit', minute: '2-digit' });
const dia = (t: number) => new Date(t * 1000).toLocaleDateString('pt-BR', { day: '2-digit', month: '2-digit' });

export function FaixaProva() {
  const prova = useEstado((s) => s.prova);
  const [agora, setAgora] = useState(() => Date.now() / 1000);
  useEffect(() => {
    const t = window.setInterval(() => setAgora(Date.now() / 1000), 1000);
    return () => window.clearInterval(t);
  }, []);
  if (!prova) return null;
  const relogio = agora + prova.desvio;
  const restam = prova.fim - relogio;
  const entregues = prova.questoes.filter((q) => q.entregue).length;

  async function terminar() {
    const faltam = prova!.questoes.length - entregues;
    const texto = faltam
      ? `${faltam === 1 ? 'Uma questão ainda não foi entregue. O que você escreveu nela será enviado.' : `${faltam} questões ainda não foram entregues. O que você escreveu nelas será enviado.`} Depois de terminar você não pode mais mudar as respostas.`
      : 'Depois de terminar você não pode mais mudar as respostas.';
    if (await c.confirmar('Terminar a prova?', texto, 'Terminar e entregar', false)) void terminarProva();
  }

  return (
    <motion.section className={`faixa-prova ${prova.situacao}`} aria-label="Prova" initial={{ opacity: 0, y: -6 }} animate={{ opacity: 1, y: 0 }}>
      {prova.situacao === 'terminou' && <MascoteAqui lado={64} gesto="orgulhoso" depoisDaProva />}
      <div className="faixa-prova-titulo">
        <strong>{prova.titulo}</strong>
        {prova.situacao === 'espera' && (
          <span>
            Começa {dia(prova.inicio)} às {hora(prova.inicio)}, daqui a {falta(prova.inicio - relogio)}. As questões aparecem nesse horário.
          </span>
        )}
        {prova.situacao === 'aberta' && (
          <span>
            {entregues} de {prova.questoes.length} entregues. {prova.bloquearColar ? 'IA, Aprender e colar estão desligados' : 'IA e Aprender estão desligados'}. Entrega automática às {hora(prova.fim)}.
          </span>
        )}
        {prova.situacao === 'terminou' && <span>Prova encerrada. As respostas entregues já estão com o professor; pode fechar esta aba.</span>}
      </div>
      {prova.situacao === 'aberta' && (
        <>
          <ol className="faixa-prova-questoes">
            {prova.questoes.map((q, i) => (
              <li key={q.id}>
                <button
                  type="button"
                  className={q.id === prova.atual ? 'atual' : ''}
                  aria-current={q.id === prova.atual ? 'true' : undefined}
                  onClick={() => void abrirQuestao(q.id)}
                >
                  <span className="numero">{i + 1}</span>
                  {q.titulo}
                  {q.entregue && <Check size={14} aria-label="entregue" />}
                </button>
              </li>
            ))}
          </ol>
          <div className={`faixa-prova-relogio ${restam < 300 ? 'pouco' : ''}`} aria-live={restam < 60 ? 'polite' : 'off'}>
            <span>falta</span>
            <strong>{falta(restam)}</strong>
          </div>
          <Botao variante="primario" tamanho="p" carregando={prova.entregando} onClick={() => void terminar()}>
            Terminar prova
          </Botao>
        </>
      )}
    </motion.section>
  );
}
