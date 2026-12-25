// Preferências de notificação: para cada tipo, onde avisar (no Gandr e por
// e-mail, só no Gandr, no resumo do dia ou não avisar); o que vale para uma
// turma só; turmas em silêncio; horário de descanso; hora do resumo; e o aviso
// do navegador, que só liga quando a pessoa pede. Os avisos essenciais (prova,
// prazo que mudou, comprovante de entrega) não desligam.
import { useEffect, useState } from 'react';
import { AnimatePresence, motion } from 'motion/react';
import { ChevronDown, Lock, X } from 'lucide-react';
import { Botao, BotaoIcone, Chave, ErroDeCarga, Esqueleto, Selecao, useAvisos } from '../componentes/ui';
import { conta } from './api';
import { CANAIS, type Preferencias as Prefs, type TipoDeAviso } from './avisos';
import { CHAVE_DO_NAVEGADOR, navegadorLigado } from './Notificacoes';
import { MOLA } from './comum';

const hora = (m: number) => `${String(Math.floor(m / 60)).padStart(2, '0')}:${String(m % 60).padStart(2, '0')}`;
const HORAS = Array.from({ length: 48 }, (_, i) => ({ valor: String(i * 30), rotulo: hora(i * 30) }));
const HORAS_CHEIAS = Array.from({ length: 24 }, (_, i) => ({ valor: String(i), rotulo: `${String(i).padStart(2, '0')}:00` }));

function opcoesDoCanal(t: TipoDeAviso, comPadrao?: boolean) {
  const base = CANAIS.filter((c) => !(t.essencial && c.id === 'nada')).map((c) => ({ valor: c.id, rotulo: c.rotulo, nota: c.nota }));
  return comPadrao ? [{ valor: '', rotulo: 'Igual ao geral', nota: 'Segue a escolha de cima.' }, ...base] : base;
}

export function Preferencias({ voltar }: { voltar: () => void }) {
  const [p, setP] = useState<Prefs | null>(null);
  const [erro, setErro] = useState('');
  const [aberta, setAberta] = useState<string | null>(null);
  const [navegador, setNavegador] = useState(navegadorLigado());
  const avisar = useAvisos();
  const carregar = () => {
    setErro('');
    conta<Prefs>('GET', 'preferencias').then(setP, (e: Error) => setErro(e.message));
  };
  useEffect(carregar, []);

  const salvo = (texto = 'Preferência salva') => avisar({ texto, tipo: 'certo' });
  const falhou = (e: Error) => {
    avisar({ texto: e.message, tipo: 'erro' });
    carregar();
  };
  const mudarCanal = (tipo: string, canal: string, turma = '') => {
    if (!p) return;
    setP(
      turma
        ? { ...p, por_turma: canal ? { ...p.por_turma, [`${turma}:${tipo}`]: canal } : Object.fromEntries(Object.entries(p.por_turma).filter(([k]) => k !== `${turma}:${tipo}`)) }
        : { ...p, tipos: p.tipos.map((t) => (t.id === tipo ? { ...t, canal } : t)) },
    );
    conta('POST', 'preferencias', { tipo, turma, canal: canal || null }).then(() => salvo(), falhou);
  };
  const geral = (mudanca: Partial<Prefs>) => {
    if (!p) return;
    setP({ ...p, ...mudanca });
    conta('POST', 'preferencias/geral', mudanca).then(() => salvo(), falhou);
  };
  const silenciar = (turma: string, silenciada: boolean) => {
    if (!p) return;
    setP({ ...p, silenciadas: silenciada ? [...p.silenciadas, turma] : p.silenciadas.filter((t) => t !== turma) });
    conta('POST', 'preferencias/silenciar', { turma, silenciada }).then(() => salvo(silenciada ? 'Turma em silêncio' : 'A turma volta a avisar'), falhou);
  };
  const ligarNavegador = async (v: boolean) => {
    if (!v) {
      localStorage.removeItem(CHAVE_DO_NAVEGADOR);
      setNavegador(false);
      return;
    }
    if (typeof Notification === 'undefined') {
      avisar({ texto: 'Este navegador não mostra avisos fora da página.', tipo: 'erro' });
      return;
    }
    const r = await Notification.requestPermission();
    if (r === 'granted') {
      localStorage.setItem(CHAVE_DO_NAVEGADOR, '1');
      setNavegador(true);
      new Notification('Pronto', { body: 'Os avisos do Gandr aparecem assim quando a página estiver em segundo plano.' });
    } else {
      avisar({ texto: 'O navegador não deixou. Libere as notificações para este site nas configurações dele e tente de novo.', tipo: 'erro', tempo: 9 });
    }
  };

  return (
    <section className="nt-pagina pf">
      <div className="nt-pagina-topo">
        <div>
          <h1>Notificações e e-mail</h1>
          <p className="pn-texto-2">Escolha onde cada aviso chega. Vale para todas as suas turmas, e dá para mudar uma turma só.</p>
        </div>
        <BotaoIcone rotulo="Fechar" variante="fantasma" tamanho="p" onClick={voltar} icone={<X size={15} />} />
      </div>
      {erro ? (
        <ErroDeCarga mensagem={erro} tentar={carregar} />
      ) : !p ? (
        <Esqueleto linhas={8} alto={40} />
      ) : (
        <>
          {!p.email_ligado && <p className="pf-aviso">Este servidor ainda não manda e-mail. Tudo continua chegando aqui no Gandr, e as escolhas de e-mail passam a valer quando ele for configurado.</p>}
          <div className="pf-bloco">
            <h2>O que avisar</h2>
            <ul className="pf-tipos">
              {p.tipos.map((t) => (
                <li key={t.id} className="pf-tipo">
                  <div className="pf-tipo-nome">
                    <strong>
                      {t.nome}
                      {t.essencial && (
                        <span className="pf-trava">
                          <Lock size={11} aria-hidden /> não desliga
                        </span>
                      )}
                    </strong>
                    <span className="pn-texto-3">{t.porque}</span>
                  </div>
                  <Selecao rotulo={`Onde avisar: ${t.nome}`} tamanho="p" valor={t.canal} opcoes={opcoesDoCanal(t)} aoMudar={(v) => mudarCanal(t.id, v)} />
                </li>
              ))}
            </ul>
          </div>

          {p.turmas.length > 0 && (
            <div className="pf-bloco">
              <h2>Por turma</h2>
              <ul className="pf-turmas">
                {p.turmas.map((t) => {
                  const silenciada = p.silenciadas.includes(t.id);
                  const mudadas = p.tipos.filter((x) => p.por_turma[`${t.id}:${x.id}`]).length;
                  const aberto = aberta === t.id;
                  return (
                    <li key={t.id} className={`pf-turma ${aberto ? 'aberta' : ''}`}>
                      <div className="pf-turma-linha">
                        <button type="button" className="pf-turma-abrir" aria-expanded={aberto} onClick={() => setAberta(aberto ? null : t.id)}>
                          <motion.span animate={{ rotate: aberto ? 180 : 0 }} transition={{ duration: 0.18 }} className="pf-seta">
                            <ChevronDown size={15} aria-hidden />
                          </motion.span>
                          <span>
                            <strong>{t.titulo}</strong>
                            <span className="pn-texto-3">{silenciada ? 'Em silêncio: só no Gandr, menos o que não desliga' : mudadas ? `${mudadas} ${mudadas === 1 ? 'aviso diferente' : 'avisos diferentes'} do geral` : 'Igual ao geral'}</span>
                          </span>
                        </button>
                        <Chave ligada={silenciada} aoMudar={(v) => silenciar(t.id, v)}>
                          Silenciar
                        </Chave>
                      </div>
                      <AnimatePresence initial={false}>
                        {aberto && (
                          <motion.ul className="pf-tipos pf-tipos-turma" initial={{ height: 0, opacity: 0 }} animate={{ height: 'auto', opacity: 1 }} exit={{ height: 0, opacity: 0 }} transition={{ duration: 0.22, ease: MOLA }}>
                            {p.tipos.map((x) => (
                              <li key={x.id} className="pf-tipo">
                                <div className="pf-tipo-nome">
                                  <strong>{x.nome}</strong>
                                </div>
                                <Selecao rotulo={`${x.nome} em ${t.titulo}`} tamanho="p" valor={p.por_turma[`${t.id}:${x.id}`] ?? ''} opcoes={opcoesDoCanal(x, true)} aoMudar={(v) => mudarCanal(x.id, v, t.id)} />
                              </li>
                            ))}
                          </motion.ul>
                        )}
                      </AnimatePresence>
                    </li>
                  );
                })}
              </ul>
            </div>
          )}

          <div className="pf-bloco">
            <h2>Quando</h2>
            <div className="pf-linha">
              <Chave ligada={p.descanso_ligado} aoMudar={(v) => geral({ descanso_ligado: v })} nota="Os e-mails esperam o fim do descanso. Prazo e prova chegam a qualquer hora.">
                Horário de descanso
              </Chave>
              <div className={`pf-horas ${p.descanso_ligado ? '' : 'desligado'}`}>
                <span className="pn-texto-3">das</span>
                <Selecao rotulo="Começa às" tamanho="p" valor={String(p.descanso_de)} opcoes={HORAS} desligada={!p.descanso_ligado} aoMudar={(v) => geral({ descanso_de: Number(v) })} />
                <span className="pn-texto-3">às</span>
                <Selecao rotulo="Termina às" tamanho="p" valor={String(p.descanso_ate)} opcoes={HORAS} desligada={!p.descanso_ligado} aoMudar={(v) => geral({ descanso_ate: Number(v) })} />
              </div>
            </div>
            <div className="pf-linha">
              <div className="pf-tipo-nome">
                <strong>Hora do resumo do dia</strong>
                <span className="pn-texto-3">Um e-mail só, com o que você deixou para o resumo. Não sai se não houver nada.</span>
              </div>
              <Selecao rotulo="Hora do resumo" tamanho="p" valor={String(p.resumo_hora)} opcoes={HORAS_CHEIAS} aoMudar={(v) => geral({ resumo_hora: Number(v) })} />
            </div>
            <div className="pf-linha">
              <Chave ligada={p.email_sempre} aoMudar={(v) => geral({ email_sempre: v })} nota="Sem isso, o e-mail só sai se o aviso ficar 10 minutos sem ler aqui.">
                Mandar o e-mail na hora
              </Chave>
            </div>
            <div className="pf-linha">
              <Chave ligada={navegador} aoMudar={(v) => void ligarNavegador(v)} nota="Mostra o aviso no canto da tela quando o Gandr estiver aberto em outra aba. Vale só para este navegador.">
                Avisar também pelo navegador
              </Chave>
            </div>
          </div>
          <div className="pf-pe">
            <Botao variante="fantasma" tamanho="p" onClick={voltar}>
              Voltar
            </Botao>
          </div>
        </>
      )}
    </section>
  );
}
