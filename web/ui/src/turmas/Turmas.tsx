// As turmas do Gandr: entrar com e-mail e senha, criar a conta por convite ou
// pelo código da turma, escolher a senha pelo link do primeiro acesso (ou de
// senha nova) e a página da conta, com as turmas.
import { useCallback, useEffect, useState, type CSSProperties, type ReactNode } from 'react';
import { AnimatePresence, motion } from 'motion/react';
import { ArrowLeft, ArrowRight, ArrowUpRight, Download, KeyRound, Link2, LogOut, Mail, Plus, Trash2, UserRound } from 'lucide-react';
import { Abas, Botao, Campo, ErroDeCarga, Esqueleto, Janela, Marcar, Numero, Pessoa, RaizDasPecas, TextoDaAcao, useAcao, useAvisos, Vazio } from '../componentes/ui';
import {
  codigoDoLink,
  conta,
  data,
  dataHora,
  ErroDaConta,
  esquecerSessao,
  limparCodigo,
  type Conta,
  type Convite,
  type ConviteAberto,
  type LinkDeSenha,
  type Prazo,
  type Sessao,
  type TurmaDaConta,
  type TurmaDoCodigo,
} from './api';
import { AceiteDosTermos, BotaoCopiar, BotaoTema, CampoSenha, Erro, LinkDeTexto, MinhaFoto, MOLA, SENHA_MINIMA, useEnvio, useServidor } from './comum';
import { CapaDaTurma, estiloDaCor, LogoDaTurma } from './Capa';
import { PaginaDaTurma } from './Turma';
import { CentralDeNotificacoes, Sino } from './Notificacoes';
import { Preferencias } from './Preferencias';
import { EmailDoServidor } from './EmailDoServidor';
import { quando } from '../painel/comum';

type Tela =
  | { t: 'carregando' }
  | { t: 'entrar'; aviso?: string }
  | { t: 'senha'; codigo: string; link: LinkDeSenha }
  | { t: 'convite'; codigo: string; convite: Convite; eu: Conta | null }
  | { t: 'codigo'; codigo: string; info: TurmaDoCodigo }
  | { t: 'link-vencido'; mensagem: string }
  | { t: 'dentro'; conta: Conta; turma?: string };

export function Turmas() {
  const [tela, setTela] = useState<Tela>({ t: 'carregando' });
  useEffect(() => {
    // Lê o link ao abrir a página e também quando só o fragmento muda: colar
    // o link de senha na aba que já mostra a tela de entrar não recarrega a
    // página, só troca o #, e sem isso a tela continuaria a mesma.
    const abrir = (primeira: boolean) => {
      const link = codigoDoLink();
      if (!link && !primeira) return;
      const vencido = (e: unknown) => setTela({ t: 'link-vencido', mensagem: (e as Error).message });
      const eu = () => conta<Sessao>('GET', 'eu').then((s) => s.conta, () => null);
      if (link) setTela({ t: 'carregando' });
      if (link?.tipo === 'senha') {
        conta<LinkDeSenha>('GET', `senha/link?codigo=${encodeURIComponent(link.codigo)}`).then((l) => setTela({ t: 'senha', codigo: link.codigo, link: l }), vencido);
      } else if (link?.tipo === 'convite') {
        Promise.all([conta<Convite>('GET', `convite?codigo=${encodeURIComponent(link.codigo)}`), eu()]).then(
          ([c, quem]) => setTela({ t: 'convite', codigo: link.codigo, convite: c, eu: quem }),
          vencido,
        );
      } else if (link?.tipo === 'turma') {
        const codigo = limparCodigo(link.codigo);
        conta<TurmaDoCodigo>('GET', `turma/codigo?codigo=${encodeURIComponent(codigo)}`).then((info) => setTela({ t: 'codigo', codigo, info }), vencido);
      } else {
        conta<Sessao>('GET', 'eu').then(
          (s) => setTela({ t: 'dentro', conta: s.conta }),
          () => setTela({ t: 'entrar' }),
        );
      }
    };
    abrir(true);
    const mudou = () => abrir(false);
    window.addEventListener('hashchange', mudou);
    return () => window.removeEventListener('hashchange', mudou);
  }, []);
  const entrou = (s: Sessao, turma?: string) => setTela({ t: 'dentro', conta: s.conta, turma });
  return (
    <RaizDasPecas>
      <AnimatePresence mode="wait">
        <motion.div key={tela.t} initial={{ opacity: 0, y: 6 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0, y: -4 }} transition={{ duration: 0.18 }}>
          {tela.t === 'carregando' && <div className="tm-carregando" aria-busy="true" />}
          {tela.t === 'entrar' && <Entrar aviso={tela.aviso} entrou={entrou} />}
          {tela.t === 'senha' && <SenhaPeloLink codigo={tela.codigo} link={tela.link} entrou={entrou} />}
          {tela.t === 'convite' && <AceitarConvite codigo={tela.codigo} convite={tela.convite} eu={tela.eu} entrou={entrou} />}
          {tela.t === 'codigo' && <EntrarPeloCodigo codigo={tela.codigo} info={tela.info} entrou={entrou} />}
          {tela.t === 'link-vencido' && <LinkVencido mensagem={tela.mensagem} voltar={() => setTela({ t: 'entrar' })} />}
          {tela.t === 'dentro' && <Dentro conta={tela.conta} turmaInicial={tela.turma} saiu={(aviso) => setTela({ t: 'entrar', aviso })} />}
        </motion.div>
      </AnimatePresence>
    </RaizDasPecas>
  );
}

// ----- telas de fora --------------------------------------------------------------------

/** Página de quem ainda não entrou: o formulário à esquerda e, em telas
 *  largas, um exercício de verdade corrigido à direita. */
function Fora({ titulo, texto, children, cabeca, estilo }: { titulo: string; texto?: ReactNode; children: ReactNode; cabeca?: ReactNode; estilo?: CSSProperties }) {
  return (
    <div className="pn tm-fora" style={estilo}>
      <div className="tm-lado">
        <header className="tm-topo">
          <a href="index.html" className="pn-logo" aria-label="Abrir o editor">
            gandr<span>.</span>
          </a>
          <BotaoTema />
        </header>
        <main className="tm-form">
          {cabeca}
          <h1>{titulo}</h1>
          {texto && <p className="tm-texto">{texto}</p>}
          {children}
        </main>
        <footer className="tm-rodape">
          <a href="index.html">Abrir o editor sem conta</a>
        </footer>
      </div>
      <Vitrine />
    </div>
  );
}

const CODIGO = `var n = leia.inteiro();
var soma = 0;
para i de 1 ate n {
    soma += leia.inteiro();
}
escreva(soma);`;

const TESTES: [string, string][] = [
  ['dois números', '2 3 4'],
  ['um número só', '1 10'],
  ['com negativos', '3 -1 -2 5'],
  ['lista vazia', '0'],
];

/** O exercício soma de exemplos/exercicios, como o aluno vê depois de entregar. */
function Vitrine() {
  return (
    <aside className="tm-vitrine" aria-hidden>
      <div className="tm-exercicio">
        <div className="tm-ex-topo">
          <span>algoritmos1</span>
          <strong>Soma de uma lista de números</strong>
        </div>
        <pre className="tm-codigo">
          {CODIGO.split('\n').map((l, i) => (
            <span key={i}>
              <i>{i + 1}</i>
              {l}
              {'\n'}
            </span>
          ))}
        </pre>
        <ul className="tm-testes">
          {TESTES.map(([nome, entrada], i) => (
            <motion.li key={nome} initial={{ opacity: 0, x: -6 }} animate={{ opacity: 1, x: 0 }} transition={{ delay: 0.25 + i * 0.08, duration: 0.25 }}>
              <span className="tm-passou">passou</span>
              <span>{nome}</span>
              <code>{entrada}</code>
            </motion.li>
          ))}
          <motion.li initial={{ opacity: 0, x: -6 }} animate={{ opacity: 1, x: 0 }} transition={{ delay: 0.25 + TESTES.length * 0.08, duration: 0.25 }}>
            <span className="tm-passou">passou</span>
            <span>2 testes ocultos</span>
            <code>do professor</code>
          </motion.li>
        </ul>
        <div className="tm-nota">
          <strong>10</strong>
          <span>de 10, 6 de 6 testes</span>
        </div>
      </div>
    </aside>
  );
}

/** O botão principal de um formulário de fora: largo, gira e mostra o certo. */
const FALTA_ACEITE = 'Marque que leu e aceita os termos para continuar.';

function Enviar({ estado, desligado, certo, children }: { estado: ReturnType<typeof useEnvio>['estado']; desligado?: boolean; certo?: string; children: ReactNode }) {
  return (
    <Botao type="submit" variante="primario" className="tm-enviar" disabled={desligado || estado === 'andando'}>
      <TextoDaAcao estado={estado} certo={certo ?? 'Pronto'}>
        {children}
      </TextoDaAcao>
    </Botao>
  );
}

function Entrar({ aviso, entrou }: { aviso?: string; entrou: (s: Sessao) => void }) {
  const [email, setEmail] = useState('');
  const [senha, setSenha] = useState('');
  const [esqueci, setEsqueci] = useState(false);
  const servidor = useServidor();
  const { estado, erro, enviar } = useEnvio();
  if (esqueci) return <EsqueciASenha emailInicial={email} voltar={() => setEsqueci(false)} />;
  return (
    <Fora titulo="Entrar" texto="Suas turmas, os exercícios e o painel do professor, com o e-mail e a senha da sua conta no Gandr.">
      {aviso && (
        <motion.p className="tm-aviso" role="status" initial={{ opacity: 0, y: -4 }} animate={{ opacity: 1, y: 0 }}>
          {aviso}
        </motion.p>
      )}
      <form className="tm-pilha" onSubmit={enviar(async () => entrou(await conta<Sessao>('POST', 'entrar', { email, senha })))}>
        <CamposDeEntrada email={email} setEmail={setEmail} senha={senha} setSenha={setSenha} foco />
        <Erro texto={erro} />
        <Enviar estado={estado} certo="Entrando">
          Entrar
        </Enviar>
      </form>
      {servidor?.email ? (
        <p className="tm-ajuda">
          <LinkDeTexto onClick={() => setEsqueci(true)}>Esqueci a senha</LinkDeTexto>. Para entrar numa turma, use o link ou o código de 6 letras que o professor passou.
        </p>
      ) : (
        <p className="tm-ajuda">
          Esqueceu a senha? Alunos pedem ao professor da turma um link de senha nova; professores, a quem cuida do servidor da faculdade. Para entrar numa turma, use o link ou o código de 6 letras que o professor passou.
        </p>
      )}
    </Fora>
  );
}

/** Pede o link de senha nova por e-mail. A resposta é a mesma com ou sem
 *  conta no e-mail, para a tela não dizer quem tem conta. */
function EsqueciASenha({ emailInicial, voltar }: { emailInicial: string; voltar: () => void }) {
  const [email, setEmail] = useState(emailInicial);
  const [pedido, setPedido] = useState(false);
  const { estado, erro, enviar } = useEnvio();
  return (
    <Fora titulo="Senha nova" texto="Diga o e-mail da conta. Mandamos para ele um link que vale 1 hora para você escolher outra senha.">
      <AnimatePresence mode="wait" initial={false}>
        {pedido ? (
          <motion.div key="pedido" className="tm-pilha" initial={{ opacity: 0, y: 8 }} animate={{ opacity: 1, y: 0 }} transition={{ duration: 0.24, ease: MOLA }}>
            <p className="tm-quem">
              Se <strong>{email.trim()}</strong> tiver conta aqui, o link chega em alguns minutos. Confira também a caixa de spam.
            </p>
            <Botao className="tm-enviar" icone={<ArrowLeft size={15} />} onClick={voltar}>
              Voltar para a entrada
            </Botao>
          </motion.div>
        ) : (
          <motion.form
            key="form"
            className="tm-pilha"
            exit={{ opacity: 0, y: -6 }}
            onSubmit={enviar(async () => {
              await conta('POST', 'senha/esqueci', { email });
              setPedido(true);
            })}
          >
            <Campo rotulo="E-mail" type="email" value={email} onChange={(e) => setEmail(e.target.value)} autoComplete="username" inputMode="email" required autoFocus />
            <Erro texto={erro} />
            <Enviar estado={estado} certo="Pedido feito">
              Mandar o link
            </Enviar>
            <p className="tm-ajuda">
              <LinkDeTexto onClick={voltar}>Voltar para a entrada</LinkDeTexto>
            </p>
          </motion.form>
        )}
      </AnimatePresence>
    </Fora>
  );
}

function CamposDeEntrada({ email, setEmail, senha, setSenha, foco, fixo }: { email: string; setEmail: (v: string) => void; senha: string; setSenha: (v: string) => void; foco?: boolean; fixo?: boolean }) {
  return (
    <>
      <Campo rotulo="E-mail" type="email" value={email} onChange={(e) => setEmail(e.target.value)} autoComplete="username" inputMode="email" required autoFocus={foco} readOnly={fixo} />
      <CampoSenha id="senha" rotulo="Senha" valor={senha} mudar={setSenha} />
    </>
  );
}

/** Criar a conta ou entrar com uma que já existe, lado a lado. */
function DuasFormas({ forma, mudar }: { forma: 'criar' | 'entrar'; mudar: (f: 'criar' | 'entrar') => void }) {
  return (
    <div className="tm-formas">
      <Abas
        rotulo="Como entrar"
        valor={forma}
        aoMudar={mudar}
        abas={[
          { valor: 'criar', rotulo: 'Criar conta' },
          { valor: 'entrar', rotulo: 'Já tenho conta' },
        ]}
      />
    </div>
  );
}

function CamposDeConta({ nome, setNome, email, setEmail, senha, setSenha, emailFixo }: { nome: string; setNome: (v: string) => void; email: string; setEmail: (v: string) => void; senha: string; setSenha: (v: string) => void; emailFixo?: boolean }) {
  return (
    <>
      <Campo rotulo="Nome completo" value={nome} onChange={(e) => setNome(e.target.value)} autoComplete="name" minLength={2} maxLength={120} required autoFocus />
      <Campo rotulo="E-mail" type="email" value={email} onChange={(e) => setEmail(e.target.value)} autoComplete="username" inputMode="email" required readOnly={emailFixo} ajuda={emailFixo ? 'O convite vale só para este e-mail.' : undefined} />
      <CampoSenha id="senha-nova" rotulo={`Senha, com ${SENHA_MINIMA} caracteres ou mais`} valor={senha} mudar={setSenha} nova />
    </>
  );
}

/** As duas formas trocam com a altura acompanhando, sem pular. */
function TrocaDeForma({ forma, children }: { forma: string; children: ReactNode }) {
  return (
    <AnimatePresence mode="wait" initial={false}>
      <motion.div key={forma} initial={{ opacity: 0, x: forma === 'criar' ? -10 : 10 }} animate={{ opacity: 1, x: 0 }} exit={{ opacity: 0, transition: { duration: 0.1 } }} transition={{ duration: 0.2, ease: MOLA }}>
        {children}
      </motion.div>
    </AnimatePresence>
  );
}

function SenhaPeloLink({ codigo, link, entrou }: { codigo: string; link: LinkDeSenha; entrou: (s: Sessao) => void }) {
  const [senha, setSenha] = useState('');
  const [repetida, setRepetida] = useState('');
  const [diferentes, setDiferentes] = useState<string | null>(null);
  const { estado, erro, enviar } = useEnvio();
  const primeiro = link.motivo === 'primeiro';
  return (
    <Fora
      titulo={primeiro ? `Boas-vindas, ${link.nome.split(' ')[0]}` : 'Senha nova'}
      texto={
        <>
          {primeiro ? 'Escolha a senha da conta ' : 'Escolha a nova senha da conta '}
          <strong>{link.email}</strong>. O link vale uma vez, até {dataHora(link.expira)}.
        </>
      }
    >
      <form
        className="tm-pilha"
        onSubmit={(e) => {
          if (senha !== repetida) {
            e.preventDefault();
            setDiferentes('As duas senhas não são iguais.');
            return;
          }
          return enviar(async () => entrou(await conta<Sessao>('POST', 'senha/link', { codigo, senha })))(e);
        }}
      >
        {/* o e-mail escondido ajuda o gerenciador de senhas a guardar a senha nova na conta certa */}
        <input type="email" value={link.email} autoComplete="username" readOnly hidden />
        <CampoSenha id="nova" rotulo={`Senha, com ${SENHA_MINIMA} caracteres ou mais`} valor={senha} mudar={setSenha} nova foco />
        <CampoSenha
          id="repetida"
          rotulo="Senha de novo"
          valor={repetida}
          mudar={(v) => {
            setRepetida(v);
            setDiferentes(null);
          }}
          erro={diferentes}
        />
        <Erro texto={erro} />
        <Enviar estado={estado} certo="Senha gravada">
          {primeiro ? 'Criar a senha e entrar' : 'Trocar a senha e entrar'}
        </Enviar>
      </form>
      {!primeiro && <p className="tm-ajuda">Trocar a senha por aqui fecha a conta em todos os aparelhos onde ela estava aberta.</p>}
    </Fora>
  );
}

function AceitarConvite({ codigo, convite, eu, entrou }: { codigo: string; convite: Convite; eu: Conta | null; entrou: (s: Sessao, turma?: string) => void }) {
  const [forma, setForma] = useState<'criar' | 'entrar'>('criar');
  const [nome, setNome] = useState(convite.nome ?? '');
  const [email, setEmail] = useState(convite.email ?? '');
  const [senha, setSenha] = useState('');
  const [aceito, setAceito] = useState(false);
  const { estado, erro, enviar } = useEnvio();
  const papel = convite.papel === 'professor' ? 'professor' : 'aluno';
  const turma = convite.turma ?? undefined;
  const usar = async () => {
    const s = await conta<Sessao>('GET', 'eu');
    await conta('POST', 'convite/usar', { codigo });
    entrou(s, turma);
  };
  const texto = (
    <>
      {convite.convidado_por} convidou você como {papel}
      {convite.turma_titulo ? (
        <>
          {' '}
          para a turma <strong>{convite.turma_titulo}</strong>
        </>
      ) : null}
      . O convite vale uma vez, até {data(convite.expira)}
      {convite.email ? (
        <>
          , e é para o e-mail <strong>{convite.email}</strong>
        </>
      ) : null}
      .
    </>
  );
  if (eu && turma) {
    return (
      <Fora titulo={convite.turma_titulo ?? 'Entrar na turma'} texto={texto}>
        <form className="tm-pilha" onSubmit={enviar(usar)}>
          <p className="tm-quem">
            Você está na conta <strong>{eu.email}</strong>.
          </p>
          <Erro texto={erro} />
          <Enviar estado={estado} certo="Entrando">
            Entrar na turma com esta conta
          </Enviar>
        </form>
      </Fora>
    );
  }
  return (
    <Fora titulo={convite.turma_titulo ?? 'Criar sua conta'} texto={texto}>
      {turma && <DuasFormas forma={forma} mudar={setForma} />}
      <TrocaDeForma forma={forma}>
        {forma === 'criar' ? (
          <form className="tm-pilha" onSubmit={enviar(async () => {
            if (!aceito) throw new Error(FALTA_ACEITE);
            entrou(await conta<Sessao>('POST', 'convite/aceitar', { codigo, nome, email, senha, aceito }), turma);
          })}>
            <CamposDeConta nome={nome} setNome={setNome} email={email} setEmail={setEmail} senha={senha} setSenha={setSenha} emailFixo={!!convite.email} />
            <AceiteDosTermos aceito={aceito} mudar={setAceito} />
            <Erro texto={erro} />
            <Enviar estado={estado} certo="Conta criada">
              {turma ? 'Criar a conta e entrar na turma' : 'Criar a conta'}
            </Enviar>
          </form>
        ) : (
          <form
            className="tm-pilha"
            onSubmit={enviar(async () => {
              await conta<Sessao>('POST', 'entrar', { email, senha });
              await usar();
            })}
          >
            <CamposDeEntrada email={email} setEmail={setEmail} senha={senha} setSenha={setSenha} foco fixo={!!convite.email} />
            <Erro texto={erro} />
            <Enviar estado={estado} certo="Entrando">
              Entrar e abrir a turma
            </Enviar>
          </form>
        )}
      </TrocaDeForma>
    </Fora>
  );
}

function EntrarPeloCodigo({ codigo, info, entrou }: { codigo: string; info: TurmaDoCodigo; entrou: (s: Sessao, turma?: string) => void }) {
  const [forma, setForma] = useState<'criar' | 'entrar'>('criar');
  const [nome, setNome] = useState('');
  const [email, setEmail] = useState('');
  const [senha, setSenha] = useState('');
  const [aceito, setAceito] = useState(false);
  const { estado, erro, enviar } = useEnvio();
  const t = info.turma;
  const ap = t.aparencia;
  const entrarComSessao = async () => {
    const s = await conta<Sessao>('GET', 'eu');
    await conta('POST', 'turma/entrar', { codigo });
    entrou(s, t.id);
  };
  const texto = (
    <>
      Turma de {info.professor}
      {t.disciplina ? `, ${t.disciplina}` : ''}
      {t.periodo ? `, período ${t.periodo}` : ''}. Código <strong className="tm-mono tm-cor-turma">{codigo}</strong>.
    </>
  );
  // a capa e a logo da turma em cima do nome, na cor da turma
  const cabeca = (
    <motion.div className="tm-fora-turma" initial={{ opacity: 0, y: 10, scale: 0.98 }} animate={{ opacity: 1, y: 0, scale: 1 }} transition={{ duration: 0.4, ease: MOLA }}>
      <CapaDaTurma aparencia={ap} altura={132} />
      {ap?.logo && <LogoDaTurma aparencia={ap} altura={34} className="tm-fora-logo" />}
    </motion.div>
  );
  const estilo = estiloDaCor(ap?.cor);
  if (info.conta) {
    const professor = info.conta.papel === 'professor';
    return (
      <Fora titulo={t.titulo} texto={texto} cabeca={cabeca} estilo={estilo}>
        <p className="tm-quem">
          Você está na conta <strong>{info.conta.email}</strong>.
        </p>
        {professor ? (
          <p className="tm-ajuda">O código é para alunos. Para dar aula nesta turma, peça a {info.professor} um convite de professor.</p>
        ) : (
          <form className="tm-pilha" onSubmit={enviar(entrarComSessao)}>
            <Erro texto={erro} />
            <Enviar estado={estado} certo="Entrando">
              Entrar na turma
            </Enviar>
          </form>
        )}
      </Fora>
    );
  }
  return (
    <Fora titulo={t.titulo} texto={texto} cabeca={cabeca} estilo={estilo}>
      <DuasFormas forma={forma} mudar={setForma} />
      <TrocaDeForma forma={forma}>
        {forma === 'criar' ? (
          <form className="tm-pilha" onSubmit={enviar(async () => {
              if (!aceito) throw new Error(FALTA_ACEITE);
              entrou(await conta<Sessao>('POST', 'turma/criar-conta', { codigo, nome, email, senha, aceito }), t.id);
            })}>
            <CamposDeConta nome={nome} setNome={setNome} email={email} setEmail={setEmail} senha={senha} setSenha={setSenha} />
            <AceiteDosTermos aceito={aceito} mudar={setAceito} />
            <Erro texto={erro} />
            <Enviar estado={estado} certo="Conta criada">
              Criar a conta de aluno e entrar
            </Enviar>
          </form>
        ) : (
          <form
            className="tm-pilha"
            onSubmit={enviar(async () => {
              await conta<Sessao>('POST', 'entrar', { email, senha });
              await entrarComSessao();
            })}
          >
            <CamposDeEntrada email={email} setEmail={setEmail} senha={senha} setSenha={setSenha} foco />
            <Erro texto={erro} />
            <Enviar estado={estado} certo="Entrando">
              Entrar e abrir a turma
            </Enviar>
          </form>
        )}
      </TrocaDeForma>
    </Fora>
  );
}

function LinkVencido({ mensagem, voltar }: { mensagem: string; voltar: () => void }) {
  const texto = mensagem.charAt(0).toUpperCase() + mensagem.slice(1);
  return (
    <Fora titulo="Este link não vale mais" texto={`${texto}${texto.endsWith('.') ? '' : '.'}`}>
      <Botao className="tm-enviar" icone={<ArrowLeft size={15} />} onClick={voltar}>
        Ir para a entrada
      </Botao>
    </Fora>
  );
}

// ----- dentro da conta --------------------------------------------------------------------

type Vista = 'turmas' | 'notificacoes' | 'preferencias' | 'email';

function lerVista(): { vista: Vista; turma: string | null } {
  const h = location.hash.slice(1);
  if (h === 'notificacoes' || h === 'preferencias' || h === 'email') return { vista: h, turma: null };
  const turma = new URLSearchParams(h).get('abrir');
  return { vista: 'turmas', turma };
}

function Dentro({ conta: eu, turmaInicial, saiu }: { conta: Conta; turmaInicial?: string; saiu: (aviso?: string) => void }) {
  const [dados, setDados] = useState(false);
  const [senha, setSenha] = useState(false);
  const [turma, setTurmaJa] = useState<string | null>(turmaInicial ?? lerVista().turma);
  const [vista, setVista] = useState<Vista>(lerVista().vista);
  const [sessao, setSessao] = useState<Sessao | null>(null);
  // o endereço guarda onde a pessoa está: #notificacoes, #preferencias, #email ou #abrir=TURMA
  useEffect(() => {
    const mudou = () => {
      const v = lerVista();
      setVista(v.vista);
      if (v.turma) setTurmaJa(v.turma);
    };
    addEventListener('hashchange', mudou);
    return () => removeEventListener('hashchange', mudou);
  }, []);
  const setTurma = (id: string | null) => {
    setTurmaJa(id);
    history.replaceState(null, '', id ? `#abrir=${encodeURIComponent(id)}` : location.pathname + location.search);
  };
  const irPara = (v: Vista) => {
    if (v === 'turmas') history.pushState(null, '', turma ? `#abrir=${encodeURIComponent(turma)}` : location.pathname + location.search);
    else location.hash = v;
    setVista(v);
  };
  const sair = useAcao();
  useEffect(() => {
    conta<Sessao>('GET', 'eu').then(setSessao, () => {});
  }, []);
  const mudouFoto = (foto: string | null, colegas: boolean) => setSessao((s) => (s ? { ...s, foto, foto_colegas: colegas } : s));
  return (
    <div className="pn tm-conta">
      <header className="pn-topo">
        <div className="pn-marca">
          <a href="index.html" className="pn-logo" aria-label="Abrir o editor">
            gandr<span>.</span>
          </a>
          <span className="pn-sep" />
          <Pessoa nome={eu.nome} chave={eu.id} foto={sessao?.foto} tamanho={30} />
          <div className="pn-titulo">
            <strong>{eu.nome}</strong>
            <span>
              {eu.papel === 'professor' ? 'Professor' : 'Aluno'}
              {sessao?.instituicao ? `, ${sessao.instituicao}` : ''}, {eu.email}
            </span>
          </div>
        </div>
        <div className="pn-acoes">
          <Botao variante="fantasma" tamanho="p" icone={<KeyRound size={14} />} onClick={() => setSenha(true)}>
            Trocar a senha
          </Botao>
          {eu.papel === 'professor' && (
            <Botao variante="fantasma" tamanho="p" icone={<Mail size={14} />} className={vista === 'email' ? 'tm-ativo' : ''} onClick={() => irPara('email')}>
              E-mail do servidor
            </Botao>
          )}
          <Botao variante="fantasma" tamanho="p" icone={<UserRound size={14} />} aria-expanded={dados} className={dados ? 'tm-ativo' : ''} onClick={() => setDados((d) => !d)}>
            Meus dados
          </Botao>
          <Botao
            variante="fantasma"
            tamanho="p"
            icone={<LogOut size={14} />}
            carregando={sair.andando}
            disabled={sair.andando}
            onClick={() =>
              void sair.rodar(async () => {
                try {
                  await conta('POST', 'sair', {});
                } finally {
                  esquecerSessao();
                  saiu('Você saiu da conta neste aparelho.');
                }
              })
            }
          >
            Sair
          </Botao>
          <BotaoTema />
          <Sino verTudo={() => irPara('notificacoes')} compacto />
        </div>
      </header>
      <main className="pn-conteudo tm-dentro">
        {sessao?.termos_pendentes && <TermosNovos primeira={!!sessao.termos_nunca} aceitou={() => setSessao({ ...sessao, termos_pendentes: false })} />}
        <TrocarSenha aberta={senha} email={eu.email} fechar={() => setSenha(false)} />
        <AnimatePresence initial={false}>{dados && <MeusDados eu={eu} sessao={sessao} mudouFoto={mudouFoto} fechar={() => setDados(false)} saiu={saiu} />}</AnimatePresence>
        <AnimatePresence mode="wait">
          <motion.div key={vista !== 'turmas' ? vista : turma ?? 'lista'} initial={{ opacity: 0, y: 6 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0, y: -4 }} transition={{ duration: 0.16 }}>
            {vista === 'notificacoes' ? (
              <CentralDeNotificacoes voltar={() => irPara('turmas')} />
            ) : vista === 'preferencias' ? (
              <Preferencias voltar={() => irPara('turmas')} />
            ) : vista === 'email' && eu.papel === 'professor' ? (
              <EmailDoServidor eu={eu} voltar={() => irPara('turmas')} />
            ) : turma ? (
              <PaginaDaTurma id={turma} eu={eu} voltar={() => setTurma(null)} />
            ) : (
              <>
                <MinhasTurmas professor={eu.papel === 'professor'} abrir={setTurma} />
                {eu.papel === 'professor' && <Convites />}
              </>
            )}
          </motion.div>
        </AnimatePresence>
      </main>
    </div>
  );
}

/** Os termos mudaram desde o último aceite, ou a conta (de professor, criada
 *  pela linha de comando) ainda não aceitou nenhum: a conta continua funcionando, e o
 *  aviso fica no topo até a pessoa ler e aceitar. */
function TermosNovos({ primeira, aceitou }: { primeira: boolean; aceitou: () => void }) {
  const [aceito, setAceito] = useState(false);
  const { estado, erro, enviar } = useEnvio();
  const avisar = useAvisos();
  return (
    <motion.section className="tm-secao-dentro tm-termos-novos" initial={{ opacity: 0, y: -6 }} animate={{ opacity: 1, y: 0 }}>
      <h2 className="tm-h2">{primeira ? 'Termos de uso' : 'Os termos de uso mudaram'}</h2>
      <p className="pn-texto-2">
        {primeira ? 'Leia os termos e a política de privacidade deste servidor.' : 'Leia a versão nova dos termos e da política de privacidade. Suas turmas e entregas continuam como estão.'}
      </p>
      <form
        className="tm-form-curto tm-pilha"
        onSubmit={enviar(async () => {
          if (!aceito) throw new Error(FALTA_ACEITE);
          await conta('POST', 'termos/aceitar', { aceito });
          avisar({ texto: 'Termos aceitos', tipo: 'certo' });
          setTimeout(aceitou, 600);
        })}
      >
        <AceiteDosTermos aceito={aceito} mudar={setAceito} />
        <Erro texto={erro} />
        <div className="tm-linha">
          <Botao type="submit" variante="primario" disabled={estado === 'andando'}>
            <TextoDaAcao estado={estado} certo="Aceito">
              Aceitar
            </TextoDaAcao>
          </Botao>
        </div>
      </form>
    </motion.section>
  );
}

/** A foto, baixar tudo o que o servidor guarda da conta e, para alunos,
 *  excluir a conta com a senha. Contas de professor saem pela linha de comando. */
function MeusDados({ eu, sessao, mudouFoto, fechar, saiu }: { eu: Conta; sessao: Sessao | null; mudouFoto: (foto: string | null, colegas: boolean) => void; fechar: () => void; saiu: (aviso?: string) => void }) {
  const [excluir, setExcluir] = useState(false);
  const professor = eu.papel === 'professor';
  return (
    <motion.section className="tm-secao" initial={{ opacity: 0, height: 0 }} animate={{ opacity: 1, height: 'auto' }} exit={{ opacity: 0, height: 0 }} transition={{ duration: 0.26, ease: MOLA }}>
      <div className="tm-secao-dentro">
        <div className="tm-cabeca">
          <h2 className="tm-h2">Meus dados</h2>
          <Botao variante="fantasma" tamanho="p" onClick={fechar}>
            Fechar
          </Botao>
        </div>
        <h3 className="tm-h3">Minha foto</h3>
        {sessao ? (
          <MinhaFoto nome={eu.nome} chave={eu.id} foto={sessao.foto ?? null} colegas={!!sessao.foto_colegas} mudou={mudouFoto} />
        ) : (
          <div className="tm-foto">
            <div className="pc-esqueleto tm-esq-redondo">
              <i />
            </div>
            <Esqueleto linhas={3} />
          </div>
        )}
        <h3 className="tm-h3">Tudo o que o servidor guarda</h3>
        <p className="pn-texto-2 tm-explica">
          O arquivo traz a conta, as turmas, as entregas com o código, as notas, as dicas e os acessos, em JSON. A senha não vai: o servidor guarda só um resumo dela.
        </p>
        <div className="tm-linha">
          <a className="bt bt-secundario bt-p" href="/conta/api/dados" download="meus-dados.json">
            <Download size={14} />
            <span className="bt-texto">Baixar meus dados</span>
          </a>
          {!professor && (
            <Botao variante="fantasma" tamanho="p" className="tm-perigo-texto" icone={<Trash2 size={14} />} onClick={() => setExcluir(true)}>
              Excluir a conta
            </Botao>
          )}
        </div>
        {professor && <p className="tm-dica">Contas de professor são excluídas por quem cuida do servidor, com gandr turmas conta excluir, para as turmas não ficarem sem dono.</p>}
        {!professor && <ExcluirConta aberta={excluir} eu={eu} fechar={() => setExcluir(false)} saiu={saiu} />}
      </div>
    </motion.section>
  );
}

function ExcluirConta({ aberta, eu, fechar, saiu }: { aberta: boolean; eu: Conta; fechar: () => void; saiu: (aviso?: string) => void }) {
  const [senha, setSenha] = useState('');
  const [certeza, setCerteza] = useState(false);
  const { estado, erro, enviar } = useEnvio();
  return (
    <Janela
      aberta={aberta}
      aoFechar={fechar}
      titulo="Excluir a conta"
      descricao={
        <>
          Saem a conta de <strong>{eu.email}</strong>, as matrículas, as entregas, as notas e as respostas guardadas. Não dá para desfazer.
        </>
      }
      acoes={
        <>
          <Botao variante="fantasma" onClick={fechar}>
            Cancelar
          </Botao>
          <Botao type="submit" form="tm-excluir" variante="perigo" disabled={estado === 'andando' || !certeza || !senha}>
            <TextoDaAcao estado={estado} certo="Excluída">
              Excluir de vez
            </TextoDaAcao>
          </Botao>
        </>
      }
    >
      <form
        id="tm-excluir"
        className="tm-pilha"
        onSubmit={enviar(async () => {
          await conta('POST', 'excluir', { senha });
          esquecerSessao();
          saiu('Sua conta foi excluída, com as entregas e as notas.');
        })}
      >
        <input type="email" value={eu.email} autoComplete="username" readOnly hidden />
        <CampoSenha id="excluir" rotulo="Senha da conta" valor={senha} mudar={setSenha} foco />
        <Marcar marcado={certeza} aoMudar={setCerteza}>
          Entendo que a conta e tudo o que ela entregou somem de vez.
        </Marcar>
        <Erro texto={erro} />
      </form>
    </Janela>
  );
}

function TrocarSenha({ aberta, email, fechar }: { aberta: boolean; email: string; fechar: () => void }) {
  const [atual, setAtual] = useState('');
  const [nova, setNova] = useState('');
  const { estado, erro, setErro, enviar } = useEnvio();
  const avisar = useAvisos();
  const sair = () => {
    setAtual('');
    setNova('');
    setErro('');
    fechar();
  };
  return (
    <Janela
      aberta={aberta}
      aoFechar={sair}
      titulo="Trocar a senha"
      descricao="As outras sessões desta conta são fechadas. Esta continua aberta."
      acoes={
        <>
          <Botao variante="fantasma" onClick={sair}>
            Cancelar
          </Botao>
          <Botao type="submit" form="tm-trocar-senha" variante="primario" disabled={estado === 'andando' || !atual || nova.length < SENHA_MINIMA}>
            <TextoDaAcao estado={estado} certo="Trocada">
              Trocar
            </TextoDaAcao>
          </Botao>
        </>
      }
    >
      <form
        id="tm-trocar-senha"
        className="tm-pilha"
        onSubmit={enviar(async () => {
          await conta('POST', 'senha', { atual, nova });
          avisar({ texto: 'Senha trocada. As outras sessões desta conta foram fechadas.', tipo: 'certo' });
          setTimeout(sair, 500);
        })}
      >
        <input type="email" value={email} autoComplete="username" readOnly hidden />
        <CampoSenha id="atual" rotulo="Senha atual" valor={atual} mudar={setAtual} foco />
        <CampoSenha id="trocada" rotulo={`Senha nova, com ${SENHA_MINIMA} caracteres ou mais`} valor={nova} mudar={setNova} nova />
        <Erro texto={erro} />
      </form>
    </Janela>
  );
}

function MinhasTurmas({ professor, abrir }: { professor: boolean; abrir: (id: string) => void }) {
  const [turmas, setTurmas] = useState<TurmaDaConta[] | null>(null);
  const [erro, setErro] = useState('');
  const [nova, setNova] = useState(false);
  const carregar = useCallback(() => {
    setErro('');
    conta<{ turmas: TurmaDaConta[] }>('GET', 'turmas').then(
      (r) => setTurmas(r.turmas),
      (e: ErroDaConta) => setErro(e.message),
    );
  }, []);
  useEffect(carregar, [carregar]);
  const abertas = turmas?.filter((t) => !t.arquivada) ?? [];
  const arquivadas = turmas?.filter((t) => t.arquivada) ?? [];
  return (
    <section className="tm-turmas">
      <div className="tm-cabeca">
        <h1>
          Minhas turmas
          {turmas && turmas.length > 0 && (
            <span className="tm-conta-turmas">
              <Numero valor={abertas.length} />
            </span>
          )}
        </h1>
        {professor && (
          <Botao variante="primario" tamanho="p" icone={<Plus size={14} />} onClick={() => setNova(true)}>
            Nova turma
          </Botao>
        )}
      </div>
      {professor && <NovaTurma aberta={nova} criou={(id) => location.assign(`painel.html?turma=${encodeURIComponent(id)}#parte=turma`)} fechar={() => setNova(false)} />}
      {!professor && <EntrarComCodigo abrir={abrir} />}
      {erro ? (
        <ErroDeCarga mensagem={erro} tentar={carregar} />
      ) : turmas === null ? (
        <div className="tm-cartoes" aria-busy="true">
          {[0, 1, 2].map((k) => (
            <div key={k} className="tm-cartao tm-cartao-esqueleto">
              <div className="pc-esqueleto tm-esq-capa">
                <i />
              </div>
              <div className="tm-cartao-corpo">
                <Esqueleto linhas={2} />
              </div>
            </div>
          ))}
        </div>
      ) : turmas.length === 0 ? (
        <Vazio
          titulo={professor ? 'Você ainda não tem turmas' : 'Você ainda não está em nenhuma turma'}
          acao={
            professor ? (
              <Botao variante="primario" tamanho="p" icone={<Plus size={14} />} onClick={() => setNova(true)}>
                Criar a primeira turma
              </Botao>
            ) : undefined
          }
        >
          {professor
            ? 'Crie a primeira com o nome da disciplina e o período. Ela já sai com um código de 6 letras para os alunos entrarem.'
            : 'Digite acima o código de 6 letras que o professor passou, ou abra o link da turma.'}
        </Vazio>
      ) : (
        <>
          {abertas.some((t) => t.papel === 'aluno') && <ProximosPrazos />}
          <ListaDeTurmas turmas={abertas} abrir={abrir} />
          {arquivadas.length > 0 && (
            <>
              <h2 className="tm-h2 tm-arquivadas">Arquivadas</h2>
              <ListaDeTurmas turmas={arquivadas} abrir={abrir} />
            </>
          )}
        </>
      )}
    </section>
  );
}

const notaBr = (n: number) => n.toLocaleString('pt-BR', { maximumFractionDigits: 2 });

/** O que ainda aceita entrega nas turmas em que a conta é aluna, pelo prazo. */
function ProximosPrazos() {
  const [prazos, setPrazos] = useState<Prazo[] | null>(null);
  const [erro, setErro] = useState('');
  const carregar = useCallback(() => {
    setErro('');
    conta<{ prazos: Prazo[] }>('GET', 'prazos').then(
      (r) => setPrazos(r.prazos),
      (e: ErroDaConta) => setErro(e.message),
    );
  }, []);
  useEffect(carregar, [carregar]);
  if (erro) return <ErroDeCarga mensagem={erro} tentar={carregar} />;
  if (!prazos || prazos.length === 0) return null;
  return (
    <motion.section className="tm-prazos" aria-labelledby="tm-prazos-titulo" initial={{ opacity: 0, y: 6 }} animate={{ opacity: 1, y: 0 }} transition={{ duration: 0.24, ease: MOLA }}>
      <h2 className="tm-h2" id="tm-prazos-titulo">
        Próximos prazos
      </h2>
      <div className="pn-tabela-rolagem">
        <table className="tm-tabela">
          <thead>
            <tr>
              <th>Atividade</th>
              <th>Prazo</th>
              <th>Você</th>
              <th aria-label="Abrir" />
            </tr>
          </thead>
          <tbody>
            {prazos.map((a, i) => {
              const s = a.situacao;
              const esgotou = a.restantes === 0 || (a.tipo === 'prova' && !!s?.terminou);
              return (
                <motion.tr key={a.id} initial={{ opacity: 0, y: 4 }} animate={{ opacity: 1, y: 0 }} transition={{ delay: Math.min(i, 8) * 0.03, duration: 0.2 }}>
                  <td>
                    <strong className="tm-atv-titulo">{a.titulo}</strong>
                    <span className="tm-atv-sub">
                      {a.turma_titulo}, {a.tipo === 'prova' ? 'prova' : 'exercício'}
                    </span>
                  </td>
                  <td className={a.momento === 'atrasada' ? 'tm-atrasada' : 'pn-texto-2'}>
                    {a.momento === 'antes'
                      ? a.abre
                        ? `Abre ${dataHora(a.abre)}`
                        : 'Ainda fechada'
                      : a.momento === 'atrasada'
                        ? a.desconto > 0
                          ? `Passou, vale ${100 - a.desconto}%`
                          : 'Passou, ainda aceita'
                        : a.prazo
                          ? `Até ${dataHora(a.prazo)}`
                          : 'Sem prazo'}
                  </td>
                  <td>
                    {s?.nota != null ? (
                      <>
                        <strong>{notaBr(s.nota)}</strong> <span className="pn-texto-3">de {notaBr(a.nota_maxima)}</span>
                      </>
                    ) : (
                      <span className="pn-texto-3">Sem entrega</span>
                    )}
                    {a.tipo !== 'prova' && a.restantes != null && <span className="tm-atv-sub">{a.restantes === 1 ? '1 tentativa' : `${a.restantes} tentativas`}</span>}
                  </td>
                  <td className="tm-acoes-linha">
                    {a.momento === 'antes' || esgotou ? (
                      <span className="pn-texto-3">{a.momento === 'antes' ? 'Fechada' : 'Entregue'}</span>
                    ) : (
                      <a className="bt bt-p bt-primario" href={`index.html?atividade=${a.id}`}>
                        <span className="bt-texto">Abrir</span>
                      </a>
                    )}
                  </td>
                </motion.tr>
              );
            })}
          </tbody>
        </table>
      </div>
    </motion.section>
  );
}

/** As turmas em cartões: a capa em cima e o nome, a disciplina, o período, o
 *  papel e quantos alunos embaixo. O professor vai para o painel da turma. */
function ListaDeTurmas({ turmas, abrir }: { turmas: TurmaDaConta[]; abrir: (id: string) => void }) {
  return (
    <motion.ul className="tm-cartoes" layout>
      <AnimatePresence initial={true}>
        {turmas.map((t, i) => (
          <motion.li key={t.id} layout initial={{ opacity: 0, y: 10 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0, scale: 0.97 }} transition={{ delay: Math.min(i, 9) * 0.04, duration: 0.26, ease: MOLA }}>
            <CartaoDaTurma t={t} abrir={() => (t.papel === 'professor' ? location.assign(`painel.html?turma=${encodeURIComponent(t.id)}`) : abrir(t.id))} />
          </motion.li>
        ))}
      </AnimatePresence>
    </motion.ul>
  );
}

/** O cartão inteiro é o botão: sobe um pouco no hover e afunda no clique. */
function CartaoDaTurma({ t, abrir }: { t: TurmaDaConta; abrir: () => void }) {
  const professor = t.papel === 'professor';
  return (
    <motion.button type="button" className="tm-cartao" style={estiloDaCor(t.aparencia?.cor)} onClick={abrir} whileHover={{ y: -2 }} whileTap={{ scale: 0.985, y: 0 }} transition={{ type: 'spring', stiffness: 500, damping: 30 }}>
      <CapaDaTurma aparencia={t.aparencia} altura={84} className="tm-cartao-capa" />
      <span className="tm-cartao-corpo">
        <span className="tm-cartao-nome">
          <strong>{t.titulo}</strong>
          {t.aparencia?.logo && <LogoDaTurma aparencia={t.aparencia} altura={20} />}
        </span>
        <span className="tm-cartao-sub">{[t.disciplina, t.periodo && `período ${t.periodo}`].filter(Boolean).join(', ') || 'Sem disciplina nem período'}</span>
        <span className="tm-cartao-meta">
          <span>{professor ? 'Você é professor' : 'Você é aluno'}</span>
          <span>{t.alunos === 1 ? '1 aluno' : `${t.alunos} alunos`}</span>
          <span className="tm-cartao-ir" aria-hidden>
            {professor ? <ArrowUpRight size={15} /> : <ArrowRight size={15} />}
          </span>
        </span>
      </span>
    </motion.button>
  );
}

function NovaTurma({ aberta, criou, fechar }: { aberta: boolean; criou: (id: string) => void; fechar: () => void }) {
  const [titulo, setTitulo] = useState('');
  const [disciplina, setDisciplina] = useState('');
  const [periodo, setPeriodo] = useState(() => {
    const d = new Date();
    return `${d.getFullYear()}.${d.getMonth() < 6 ? 1 : 2}`;
  });
  const { estado, erro, enviar } = useEnvio();
  const avisar = useAvisos();
  return (
    <Janela
      aberta={aberta}
      aoFechar={fechar}
      titulo="Nova turma"
      descricao="Ela já sai com um código de 6 letras para os alunos entrarem. A capa, a logo e a cor você escolhe depois, no painel."
      acoes={
        <>
          <Botao variante="fantasma" onClick={fechar}>
            Cancelar
          </Botao>
          <Botao type="submit" form="tm-nova-turma" variante="primario" disabled={estado === 'andando' || !titulo.trim()}>
            <TextoDaAcao estado={estado} certo="Criada">
              Criar a turma
            </TextoDaAcao>
          </Botao>
        </>
      }
    >
      <form
        id="tm-nova-turma"
        className="tm-grade-form"
        onSubmit={enviar(async () => {
          const t = await conta<{ id: string }>('POST', 'turmas', { titulo, disciplina, periodo });
          avisar({ texto: `Turma ${titulo.trim()} criada`, tipo: 'certo' });
          setTimeout(() => criou(t.id), 450);
        })}
      >
        <div className="tm-largo">
          <Campo larga rotulo="Nome da turma" value={titulo} onChange={(e) => setTitulo(e.target.value)} placeholder="Algoritmos 1, turma da noite" maxLength={120} contador required autoFocus />
        </div>
        <Campo rotulo="Disciplina" value={disciplina} onChange={(e) => setDisciplina(e.target.value)} placeholder="Algoritmos e Estruturas de Dados" maxLength={120} />
        <Campo rotulo="Período" value={periodo} onChange={(e) => setPeriodo(e.target.value)} maxLength={40} />
        <div className="tm-largo">
          <Erro texto={erro} />
        </div>
      </form>
    </Janela>
  );
}

function EntrarComCodigo({ abrir }: { abrir: (id: string) => void }) {
  const [codigo, setCodigo] = useState('');
  const { estado, erro, setErro, enviar } = useEnvio();
  const avisar = useAvisos();
  return (
    <form
      className="tm-entrar-codigo"
      noValidate
      onSubmit={enviar(async () => {
        if (codigo.length < 6) throw new Error('O código tem 6 letras e números, como o que o professor passou.');
        const r = await conta<{ turma: { id: string; titulo?: string } }>('POST', 'turma/entrar', { codigo });
        avisar({ texto: r.turma.titulo ? `Você entrou em ${r.turma.titulo}` : 'Você entrou na turma', tipo: 'certo' });
        setTimeout(() => abrir(r.turma.id), 450);
      })}
    >
      <Campo
        rotulo="Código da turma"
        className="tm-codigo-campo"
        value={codigo}
        onChange={(e) => {
          setCodigo(limparCodigo(e.target.value));
          setErro('');
        }}
        placeholder="KQ7X2M"
        autoComplete="off"
        autoCapitalize="characters"
        spellCheck={false}
        required
        minLength={6}
        maxLength={6}
        contador
        erro={erro || null}
        certo={codigo.length === 6 && !erro}
      />
      <Botao type="submit" variante="primario" disabled={estado === 'andando'}>
        <TextoDaAcao estado={estado} certo="Entrou">
          Entrar na turma
        </TextoDaAcao>
      </Botao>
    </form>
  );
}

function Convites() {
  const [abertos, setAbertos] = useState<ConviteAberto[] | null>(null);
  const [novo, setNovo] = useState<{ link: string; expira: number } | null>(null);
  const [erroLista, setErroLista] = useState('');
  const { estado, erro, enviar } = useEnvio();
  const carregar = useCallback(() => {
    setErroLista('');
    conta<{ convites: ConviteAberto[] }>('GET', 'convites').then(
      (r) => setAbertos(r.convites),
      (e: Error) => setErroLista(e.message),
    );
  }, []);
  useEffect(carregar, [carregar]);
  return (
    <section className="tm-convites">
      <div className="tm-cabeca">
        <div>
          <h2 className="tm-h2">Convidar professores para o servidor</h2>
          <p className="pn-texto-2">O link cria uma conta de professor sem turma. Para dar aula junto numa turma, use o convite de professor dentro dela. Vale uma vez, por 7 dias.</p>
        </div>
        <form
          onSubmit={enviar(async () => {
            setNovo(await conta('POST', 'convites', { papel: 'professor' }));
            carregar();
          })}
        >
          <Botao type="submit" tamanho="p" icone={estado === 'parado' || estado === 'erro' ? <Link2 size={14} /> : undefined} disabled={estado === 'andando'}>
            <TextoDaAcao estado={estado} certo="Link pronto">
              Gerar link de convite
            </TextoDaAcao>
          </Botao>
        </form>
      </div>
      <Erro texto={erro} />
      <AnimatePresence>
        {novo && (
          <motion.div key={novo.link} className="tm-link" initial={{ opacity: 0, y: -6, scale: 0.98 }} animate={{ opacity: 1, y: 0, scale: 1 }} exit={{ opacity: 0 }} transition={{ type: 'spring', stiffness: 420, damping: 32 }}>
            <code>{novo.link}</code>
            <BotaoCopiar texto={novo.link} primario aviso="Link de convite copiado" />
            <p className="pn-texto-3">Mande por um canal seu, para uma pessoa só. Quem abrir primeiro cria a conta. Vale até {dataHora(novo.expira)}.</p>
          </motion.div>
        )}
      </AnimatePresence>
      {erroLista ? (
        <ErroDeCarga mensagem={erroLista} tentar={carregar} />
      ) : abertos === null ? (
        <Esqueleto linhas={2} colunas={3} />
      ) : (
        abertos.length > 0 && (
          <div className="pn-tabela-rolagem">
            <table className="tm-tabela">
              <thead>
                <tr>
                  <th>Convite</th>
                  <th>Gerado</th>
                  <th>Vale até</th>
                </tr>
              </thead>
              <tbody>
                <AnimatePresence initial={false}>
                  {abertos.map((c) => (
                    <motion.tr key={c.criado + c.papel + c.expira} layout initial={{ opacity: 0, x: -8 }} animate={{ opacity: 1, x: 0 }} transition={{ duration: 0.24, ease: MOLA }}>
                      <td>{c.papel === 'professor' ? 'Professor' : 'Aluno'}</td>
                      <td>{quando(c.criado)}</td>
                      <td>{dataHora(c.expira)}</td>
                    </motion.tr>
                  ))}
                </AnimatePresence>
              </tbody>
            </table>
          </div>
        )
      )}
    </section>
  );
}
