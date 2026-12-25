// O e-mail do servidor, configurado pela tela (para quem não mexe no
// turmas.toml). O professor escolhe o provedor, preenche, testa a conexão e
// manda um e-mail de teste para si. A senha vai para um arquivo à parte no
// servidor e nunca volta para a tela: o campo só serve para trocar.
import { useEffect, useState, type FormEvent } from 'react';
import { AnimatePresence, motion } from 'motion/react';
import { Check, FlaskConical, Send, Trash2, X } from 'lucide-react';
import { Botao, BotaoIcone, Campo, ErroDeCarga, Esqueleto, Janela, Segmento, Selecao, useAcao, useAvisos } from '../componentes/ui';
import { conta, dataHora, type Conta } from './api';
import type { EmailDaTela } from './avisos';
import { MOLA } from './comum';

interface Provedor {
  id: string;
  nome: string;
  servidor: string;
  porta: number;
  seguranca: string;
  ajuda: string[];
}

const PROVEDORES: Provedor[] = [
  {
    id: 'google',
    nome: 'Google (Gmail ou Workspace)',
    servidor: 'smtp.gmail.com',
    porta: 587,
    seguranca: 'starttls',
    ajuda: [
      'O usuário é o e-mail inteiro da conta que vai mandar.',
      'A senha não é a da conta: é uma senha de app, criada em Conta do Google, Segurança, Senhas de app. Ela só aparece com a verificação em duas etapas ligada.',
      'No Workspace da instituição, o administrador pode ter desligado as senhas de app. Nesse caso, peça a ele.',
      'O Gmail gratuito manda até umas 500 mensagens por dia.',
    ],
  },
  {
    id: 'microsoft',
    nome: 'Microsoft 365 (Outlook)',
    servidor: 'smtp.office365.com',
    porta: 587,
    seguranca: 'starttls',
    ajuda: [
      'O usuário é o e-mail inteiro da conta que vai mandar.',
      'O administrador precisa ter ligado o "SMTP autenticado" para essa caixa.',
      'A Microsoft anunciou que deixa de aceitar usuário e senha no SMTP no fim de janeiro de 2027. Até lá funciona; depois, o caminho é o servidor da instituição.',
    ],
  },
  {
    id: 'faculdade',
    nome: 'Servidor da instituição',
    servidor: '',
    porta: 587,
    seguranca: 'starttls',
    ajuda: [
      'Peça à equipe de TI: o endereço do servidor de saída (SMTP), a porta, o tipo de conexão segura e uma conta para o Gandr mandar.',
      'O mais comum é a porta 587 com STARTTLS. A 465 usa TLS desde o começo.',
      'Uma conta só para o Gandr, como turmas@sua-instituicao.br, deixa claro quem manda e não mistura com a sua caixa.',
    ],
  },
];

const SEGURANCA = [
  { valor: 'starttls', rotulo: 'STARTTLS', nota: 'Porta 587, a mais comum.' },
  { valor: 'tls', rotulo: 'TLS desde o começo', nota: 'Porta 465.' },
  { valor: 'nenhuma', rotulo: 'Sem conexão segura', nota: 'Só para servidor dentro da rede da instituição.' },
];

interface Formulario {
  modo: 'smtp' | 'arquivo';
  servidor: string;
  porta: string;
  seguranca: string;
  usuario: string;
  senha: string;
  remetente: string;
  responder_para: string;
  ritmo: string;
}

function doServidor(e: EmailDaTela): Formulario {
  return {
    modo: e.modo ?? 'smtp',
    servidor: e.servidor ?? '',
    porta: e.porta ? String(e.porta) : '587',
    seguranca: e.seguranca ?? 'starttls',
    usuario: e.usuario ?? '',
    senha: '',
    remetente: e.remetente ?? '',
    responder_para: e.responder_para ?? '',
    ritmo: String(e.ritmo ?? 20),
  };
}

export function EmailDoServidor({ eu, voltar }: { eu: Conta; voltar: () => void }) {
  const [e, setE] = useState<EmailDaTela | null>(null);
  const [erro, setErro] = useState('');
  const [f, setF] = useState<Formulario | null>(null);
  const [provedor, setProvedor] = useState('');
  const [resultado, setResultado] = useState<{ ok: boolean; texto: string } | null>(null);
  const [para, setPara] = useState(eu.email);
  const [apagar, setApagar] = useState(false);
  const salvar = useAcao();
  const testar = useAcao();
  const teste = useAcao();
  const avisar = useAvisos();
  const carregar = () => {
    setErro('');
    conta<EmailDaTela>('GET', 'servidor/email').then(
      (x) => {
        setE(x);
        setF(doServidor(x));
        const p = PROVEDORES.find((p) => p.servidor && p.servidor === x.servidor);
        setProvedor(p?.id ?? (x.servidor ? 'faculdade' : ''));
      },
      (x: Error) => setErro(x.message),
    );
  };
  useEffect(carregar, []);
  const mudar = (m: Partial<Formulario>) => setF((x) => x && { ...x, ...m });
  const doToml = e?.origem === 'toml';
  const p = PROVEDORES.find((x) => x.id === provedor);

  const enviar = (ev: FormEvent) => {
    ev.preventDefault();
    if (!f) return;
    void salvar.rodar(async () => {
      const r = await conta<EmailDaTela>('POST', 'servidor/email', {
        ...f,
        porta: Number(f.porta) || undefined,
        ritmo: Number(f.ritmo) || undefined,
        senha: f.senha || undefined,
      });
      setE(r);
      setF(doServidor(r));
      setResultado(null);
      avisar({ texto: 'E-mail do servidor salvo', tipo: 'certo' });
    });
  };

  return (
    <section className="nt-pagina em">
      <div className="nt-pagina-topo">
        <div>
          <h1>E-mail do servidor</h1>
          <p className="pn-texto-2">Por onde saem os avisos e as mensagens das turmas. Sem e-mail, tudo continua chegando aqui no Gandr.</p>
        </div>
        <BotaoIcone rotulo="Fechar" variante="fantasma" tamanho="p" onClick={voltar} icone={<X size={15} />} />
      </div>
      {erro ? (
        <ErroDeCarga mensagem={erro} tentar={carregar} />
      ) : !e || !f ? (
        <Esqueleto linhas={8} alto={40} />
      ) : (
        <>
          <div className={`em-situacao ${e.ligado ? 'ligado' : ''}`}>
            <span className="em-luz" aria-hidden />
            <div>
              <strong>{e.ligado ? (e.modo === 'arquivo' ? 'Modo de teste: os e-mails viram arquivos' : `Mandando por ${e.servidor}`) : 'O servidor ainda não manda e-mail'}</strong>
              <span className="pn-texto-3">
                {e.situacao
                  ? `${e.situacao.enviados} ${e.situacao.enviados === 1 ? 'enviado' : 'enviados'}, ${e.situacao.pendentes} na fila${e.situacao.falhas ? `, ${e.situacao.falhas} com falha` : ''}`
                  : 'Nada mandado ainda'}
                {e.atualizado && e.por ? `. Mudado por ${e.por} em ${dataHora(e.atualizado)}` : ''}
              </span>
              {e.situacao?.ultimo_erro && <span className="em-erro">Último erro: {e.situacao.ultimo_erro}</span>}
            </div>
          </div>
          {doToml && <p className="pf-aviso">Este servidor tem o e-mail no arquivo turmas.toml. Para mudar, edite o arquivo e reinicie o servidor. Os testes abaixo funcionam.</p>}

          {!doToml && (
            <form className="em-form" onSubmit={enviar} noValidate>
              <div className="pf-bloco">
                <h2>Como mandar</h2>
                <Segmento
                  rotulo="Como mandar"
                  valor={f.modo}
                  aoMudar={(m) => mudar({ modo: m })}
                  opcoes={[
                    { valor: 'smtp', rotulo: 'Pelo servidor de e-mail' },
                    { valor: 'arquivo', rotulo: 'Modo de teste' },
                  ]}
                />
                <AnimatePresence mode="wait" initial={false}>
                  {f.modo === 'arquivo' ? (
                    <motion.p key="arq" className="em-nota" initial={{ opacity: 0, y: 4 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0 }} transition={{ duration: 0.16 }}>
                      Ninguém recebe nada: cada e-mail vira um arquivo em <span className="tm-mono">{e.pasta_de_teste}</span>, para conferir o texto antes de ligar de verdade.
                    </motion.p>
                  ) : (
                    <motion.div key="smtp" className="em-provedores" initial={{ opacity: 0, y: 4 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0 }} transition={{ duration: 0.16 }}>
                      {PROVEDORES.map((x) => (
                        <button
                          key={x.id}
                          type="button"
                          className={`em-provedor ${provedor === x.id ? 'escolhido' : ''}`}
                          aria-pressed={provedor === x.id}
                          onClick={() => {
                            setProvedor(x.id);
                            mudar({ servidor: x.servidor || f.servidor, porta: String(x.porta), seguranca: x.seguranca });
                          }}
                        >
                          <span className="em-provedor-nome">{x.nome}</span>
                          <span className="pn-texto-3">{x.servidor || 'Endereço da TI'}</span>
                          {provedor === x.id && (
                            <motion.span layoutId="em-marca" className="em-provedor-marca" transition={{ type: 'spring', stiffness: 500, damping: 34 }}>
                              <Check size={12} aria-hidden />
                            </motion.span>
                          )}
                        </button>
                      ))}
                    </motion.div>
                  )}
                </AnimatePresence>
              </div>

              {f.modo === 'smtp' && (
                <div className="pf-bloco em-campos">
                  <h2>Servidor</h2>
                  <div className="em-grade">
                    <Campo rotulo="Servidor de saída (SMTP)" value={f.servidor} onChange={(x) => mudar({ servidor: x.target.value })} placeholder="smtp.instituicao.br" autoComplete="off" spellCheck={false} />
                    <Campo rotulo="Porta" value={f.porta} inputMode="numeric" onChange={(x) => mudar({ porta: x.target.value.replace(/\D/g, '').slice(0, 5) })} />
                    <Selecao rotulo="Conexão segura" valor={f.seguranca} opcoes={SEGURANCA} aoMudar={(v) => mudar({ seguranca: v, porta: v === 'tls' ? '465' : f.porta === '465' ? '587' : f.porta })} />
                  </div>
                  <div className="em-grade em-grade-2">
                    <Campo rotulo="Usuário" value={f.usuario} onChange={(x) => mudar({ usuario: x.target.value })} autoComplete="off" spellCheck={false} placeholder="turmas@instituicao.br" />
                    <Campo
                      rotulo="Senha"
                      type="password"
                      value={f.senha}
                      onChange={(x) => mudar({ senha: x.target.value })}
                      autoComplete="new-password"
                      placeholder={e.senha_gravada ? 'Deixe em branco para manter a atual' : ''}
                      ajuda={e.senha_gravada ? `Guardada em ${dataHora(e.senha_gravada)}. Ela não volta para esta tela.` : 'Fica num arquivo à parte no servidor, fora do banco e das cópias.'}
                    />
                  </div>
                  {p && (
                    <motion.ul key={p.id} className="em-ajuda" initial={{ opacity: 0, y: 4 }} animate={{ opacity: 1, y: 0 }} transition={{ duration: 0.2, ease: MOLA }}>
                      {p.ajuda.map((a) => (
                        <li key={a}>{a}</li>
                      ))}
                    </motion.ul>
                  )}
                </div>
              )}

              <div className="pf-bloco em-campos">
                <h2>Quem manda</h2>
                <div className="em-grade em-grade-2">
                  <Campo rotulo="Remetente" value={f.remetente} onChange={(x) => mudar({ remetente: x.target.value })} placeholder="Turmas de Computação <turmas@instituicao.br>" ajuda="O nome aparece na caixa de entrada; cada mensagem de professor sai com o nome dele e da turma." spellCheck={false} />
                  <Campo rotulo="Respostas vão para (opcional)" value={f.responder_para} onChange={(x) => mudar({ responder_para: x.target.value })} placeholder="secretaria@instituicao.br" spellCheck={false} />
                </div>
                <div className="em-grade em-grade-ritmo">
                  <Campo rotulo="E-mails por minuto" value={f.ritmo} inputMode="numeric" onChange={(x) => mudar({ ritmo: x.target.value.replace(/\D/g, '').slice(0, 3) })} ajuda="Devagar evita que o provedor bloqueie. 20 por minuto manda uma turma de 60 em 3 minutos." />
                </div>
              </div>

              <div className="em-salvar">
                <Botao variante="primario" type="submit" carregando={salvar.andando} disabled={salvar.andando}>
                  {salvar.estado === 'certo' ? 'Salvo' : 'Salvar'}
                </Botao>
                {salvar.erro && <span className="em-erro">{salvar.erro}</span>}
                {e.origem === 'tela' && (
                  <Botao variante="fantasma" tamanho="p" className="ap-tirar" icone={<Trash2 size={14} />} onClick={() => setApagar(true)}>
                    Apagar a configuração
                  </Botao>
                )}
              </div>
            </form>
          )}

          {e.ligado && (
            <div className="pf-bloco em-testes">
              <h2>Testar</h2>
              <div className="em-teste">
                <div className="pf-tipo-nome">
                  <strong>Conexão</strong>
                  <span className="pn-texto-3">Conecta, confere a conexão segura, o usuário e a senha, e sai sem mandar nada.</span>
                </div>
                <Botao
                  tamanho="p"
                  icone={<FlaskConical size={14} />}
                  carregando={testar.andando}
                  disabled={testar.andando}
                  onClick={() => void testar.rodar(async () => setResultado(await conta<{ ok: boolean; texto: string }>('POST', 'servidor/email/testar', {})))}
                >
                  Testar a conexão
                </Botao>
              </div>
              <div className="em-teste">
                <Campo rotulo="Mandar um e-mail de teste para" value={para} onChange={(x) => setPara(x.target.value)} type="email" spellCheck={false} />
                <Botao
                  tamanho="p"
                  icone={<Send size={14} />}
                  carregando={teste.andando}
                  disabled={teste.andando || !para.includes('@')}
                  onClick={() => void teste.rodar(async () => setResultado(await conta<{ ok: boolean; texto: string }>('POST', 'servidor/email/teste', { para })))}
                >
                  Mandar teste
                </Botao>
              </div>
              <AnimatePresence>
                {resultado && (
                  <motion.p key={resultado.texto} className={`em-resultado ${resultado.ok ? 'ok' : 'falhou'}`} initial={{ opacity: 0, y: 4 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0 }} role="status">
                    {resultado.texto}
                  </motion.p>
                )}
              </AnimatePresence>
            </div>
          )}

          <p className="em-protecao pn-texto-3">
            Como a senha fica guardada: num arquivo próprio no servidor, que só o programa do Gandr lê. Ela não entra no banco de dados, no registro de ações nem nas cópias de segurança, e
            nenhuma tela a mostra de volta. Para trocar, digite a nova; para tirar, apague a configuração.
          </p>

          <Janela
            aberta={apagar}
            aoFechar={() => setApagar(false)}
            titulo="Apagar a configuração de e-mail?"
            descricao="O servidor para de mandar e-mail e a senha guardada é apagada. Os avisos continuam no Gandr."
            acoes={
              <>
                <Botao variante="fantasma" onClick={() => setApagar(false)}>
                  Cancelar
                </Botao>
                <Botao
                  variante="perigo"
                  onClick={() =>
                    conta<EmailDaTela>('POST', 'servidor/email/apagar', {}).then(
                      (r) => {
                        setApagar(false);
                        setE(r);
                        setF(doServidor(r));
                        avisar({ texto: 'Configuração apagada', tipo: 'certo' });
                      },
                      (x: Error) => avisar({ texto: x.message, tipo: 'erro' }),
                    )
                  }
                >
                  Apagar
                </Botao>
              </>
            }
          >
            {null}
          </Janela>
        </>
      )}
    </section>
  );
}
