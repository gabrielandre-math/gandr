// As turmas do Gandr: entrar com e-mail e senha, criar a conta por convite ou
// pelo código da turma, escolher a senha pelo link do primeiro acesso (ou de
// senha nova) e a página da conta, com as turmas.
import { useEffect, useState, type ReactNode } from 'react';
import { AnimatePresence, motion, MotionConfig } from 'motion/react';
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
import { AceiteDosTermos, BotaoTema, CampoSenha, Erro, SENHA_MINIMA, useEnvio, useServidor } from './comum';
import { PaginaDaTurma, Fato } from './Turma';
import { quando } from '../painel/comum';
import { copiar } from '../util';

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
    <MotionConfig reducedMotion="user">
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
    </MotionConfig>
  );
}

// ----- telas de fora --------------------------------------------------------------------

/** Página de quem ainda não entrou: o formulário à esquerda e, em telas
 *  largas, um exercício de verdade corrigido à direita. */
function Fora({ titulo, texto, children }: { titulo: string; texto?: ReactNode; children: ReactNode }) {
  return (
    <div className="pn tm-fora">
      <div className="tm-lado">
        <header className="tm-topo">
          <a href="index.html" className="pn-logo" aria-label="Abrir o editor">
            gandr<span>.</span>
          </a>
          <BotaoTema />
        </header>
        <main className="tm-form">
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

function Entrar({ aviso, entrou }: { aviso?: string; entrou: (s: Sessao) => void }) {
  const [email, setEmail] = useState('');
  const [senha, setSenha] = useState('');
  const [esqueci, setEsqueci] = useState(false);
  const servidor = useServidor();
  const { indo, erro, enviar } = useEnvio();
  if (esqueci) return <EsqueciASenha emailInicial={email} voltar={() => setEsqueci(false)} />;
  return (
    <Fora titulo="Entrar" texto="Suas turmas, os exercícios e o painel do professor, com o e-mail e a senha da sua conta no Gandr.">
      {aviso && <p className="tm-aviso">{aviso}</p>}
      <form onSubmit={enviar(async () => entrou(await conta<Sessao>('POST', 'entrar', { email, senha })))}>
        <CamposDeEntrada email={email} setEmail={setEmail} senha={senha} setSenha={setSenha} foco />
        <Erro texto={erro} />
        <button type="submit" className="bt bt-primario tm-enviar" disabled={indo}>
          {indo ? 'Entrando...' : 'Entrar'}
        </button>
      </form>
      {servidor?.email ? (
        <p className="tm-ajuda">
          <button type="button" className="tm-link-texto" onClick={() => setEsqueci(true)}>
            Esqueci a senha
          </button>
          . Para entrar numa turma, use o link ou o código de 6 letras que o professor passou.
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
  const { indo, erro, enviar } = useEnvio();
  return (
    <Fora titulo="Senha nova" texto="Diga o e-mail da conta. Mandamos para ele um link que vale 1 hora para você escolher outra senha.">
      {pedido ? (
        <>
          <p className="tm-quem">
            Se <strong>{email.trim()}</strong> tiver conta aqui, o link chega em alguns minutos. Confira também a caixa de spam.
          </p>
          <button type="button" className="bt bt-secundario tm-enviar" onClick={voltar}>
            Voltar para a entrada
          </button>
        </>
      ) : (
        <form
          onSubmit={enviar(async () => {
            await conta('POST', 'senha/esqueci', { email });
            setPedido(true);
          })}
        >
          <label className="pn-campo">
            <span>E-mail</span>
            <input type="email" value={email} onChange={(e) => setEmail(e.target.value)} autoComplete="username" inputMode="email" required autoFocus />
          </label>
          <Erro texto={erro} />
          <button type="submit" className="bt bt-primario tm-enviar" disabled={indo}>
            {indo ? 'Pedindo...' : 'Mandar o link'}
          </button>
          <p className="tm-ajuda">
            <button type="button" className="tm-link-texto" onClick={voltar}>
              Voltar para a entrada
            </button>
          </p>
        </form>
      )}
    </Fora>
  );
}

function CamposDeEntrada({ email, setEmail, senha, setSenha, foco, fixo }: { email: string; setEmail: (v: string) => void; senha: string; setSenha: (v: string) => void; foco?: boolean; fixo?: boolean }) {
  return (
    <>
      <label className="pn-campo">
        <span>E-mail</span>
        <input type="email" value={email} onChange={(e) => setEmail(e.target.value)} autoComplete="username" inputMode="email" required autoFocus={foco} readOnly={fixo} />
      </label>
      <CampoSenha id="senha" rotulo="Senha" valor={senha} mudar={setSenha} />
    </>
  );
}

/** Criar a conta ou entrar com uma que já existe, lado a lado. */
function DuasFormas({ forma, mudar }: { forma: 'criar' | 'entrar'; mudar: (f: 'criar' | 'entrar') => void }) {
  return (
    <div className="tm-formas" role="tablist">
      <button type="button" role="tab" aria-selected={forma === 'criar'} className={forma === 'criar' ? 'ativo' : ''} onClick={() => mudar('criar')}>
        Criar conta
      </button>
      <button type="button" role="tab" aria-selected={forma === 'entrar'} className={forma === 'entrar' ? 'ativo' : ''} onClick={() => mudar('entrar')}>
        Já tenho conta
      </button>
    </div>
  );
}

function CamposDeConta({ nome, setNome, email, setEmail, senha, setSenha, emailFixo }: { nome: string; setNome: (v: string) => void; email: string; setEmail: (v: string) => void; senha: string; setSenha: (v: string) => void; emailFixo?: boolean }) {
  return (
    <>
      <label className="pn-campo">
        <span>Nome completo</span>
        <input value={nome} onChange={(e) => setNome(e.target.value)} autoComplete="name" minLength={2} maxLength={120} required autoFocus />
      </label>
      <label className="pn-campo">
        <span>E-mail</span>
        <input type="email" value={email} onChange={(e) => setEmail(e.target.value)} autoComplete="username" inputMode="email" required readOnly={emailFixo} />
      </label>
      <CampoSenha id="senha-nova" rotulo={`Senha, com ${SENHA_MINIMA} caracteres ou mais`} valor={senha} mudar={setSenha} nova />
    </>
  );
}

function SenhaPeloLink({ codigo, link, entrou }: { codigo: string; link: LinkDeSenha; entrou: (s: Sessao) => void }) {
  const [senha, setSenha] = useState('');
  const [repetida, setRepetida] = useState('');
  const { indo, erro, setErro, enviar } = useEnvio();
  const primeiro = link.motivo === 'primeiro';
  return (
    <Fora
      titulo={primeiro ? `Boas-vindas, ${link.nome.split(' ')[0]}` : 'Senha nova'}
      texto={
        <>
          {primeiro ? 'Escolha a senha da conta ' : 'Escolha a nova senha da conta '}
          <strong>{link.email}</strong>. O link vale uma vez, até {new Date(link.expira * 1000).toLocaleString('pt-BR', { dateStyle: 'short', timeStyle: 'short' })}.
        </>
      }
    >
      <form
        onSubmit={(e) => {
          if (senha !== repetida) {
            e.preventDefault();
            setErro('As duas senhas não são iguais.');
            return;
          }
          return enviar(async () => entrou(await conta<Sessao>('POST', 'senha/link', { codigo, senha })))(e);
        }}
      >
        <input type="email" value={link.email} autoComplete="username" readOnly hidden />
        <CampoSenha id="nova" rotulo={`Senha, com ${SENHA_MINIMA} caracteres ou mais`} valor={senha} mudar={setSenha} nova />
        <CampoSenha id="repetida" rotulo="Senha de novo" valor={repetida} mudar={setRepetida} nova />
        <Erro texto={erro} />
        <button type="submit" className="bt bt-primario tm-enviar" disabled={indo}>
          {indo ? 'Gravando...' : primeiro ? 'Criar a senha e entrar' : 'Trocar a senha e entrar'}
        </button>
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
  const { indo, erro, enviar } = useEnvio();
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
        <form onSubmit={enviar(usar)}>
          <p className="tm-quem">
            Você está na conta <strong>{eu.email}</strong>.
          </p>
          <Erro texto={erro} />
          <button type="submit" className="bt bt-primario tm-enviar" disabled={indo}>
            {indo ? 'Entrando...' : 'Entrar na turma com esta conta'}
          </button>
        </form>
      </Fora>
    );
  }
  return (
    <Fora titulo={convite.turma_titulo ?? 'Criar sua conta'} texto={texto}>
      {turma && <DuasFormas forma={forma} mudar={setForma} />}
      {forma === 'criar' ? (
        <form onSubmit={enviar(async () => entrou(await conta<Sessao>('POST', 'convite/aceitar', { codigo, nome, email, senha, aceito }), turma))}>
          <CamposDeConta nome={nome} setNome={setNome} email={email} setEmail={setEmail} senha={senha} setSenha={setSenha} emailFixo={!!convite.email} />
          <AceiteDosTermos aceito={aceito} mudar={setAceito} />
          <Erro texto={erro} />
          <button type="submit" className="bt bt-primario tm-enviar" disabled={indo}>
            {indo ? 'Criando...' : turma ? 'Criar a conta e entrar na turma' : 'Criar a conta'}
          </button>
        </form>
      ) : (
        <form
          onSubmit={enviar(async () => {
            await conta<Sessao>('POST', 'entrar', { email, senha });
            await usar();
          })}
        >
          <CamposDeEntrada email={email} setEmail={setEmail} senha={senha} setSenha={setSenha} foco fixo={!!convite.email} />
          <Erro texto={erro} />
          <button type="submit" className="bt bt-primario tm-enviar" disabled={indo}>
            {indo ? 'Entrando...' : 'Entrar e abrir a turma'}
          </button>
        </form>
      )}
    </Fora>
  );
}

function EntrarPeloCodigo({ codigo, info, entrou }: { codigo: string; info: TurmaDoCodigo; entrou: (s: Sessao, turma?: string) => void }) {
  const [forma, setForma] = useState<'criar' | 'entrar'>('criar');
  const [nome, setNome] = useState('');
  const [email, setEmail] = useState('');
  const [senha, setSenha] = useState('');
  const [aceito, setAceito] = useState(false);
  const { indo, erro, enviar } = useEnvio();
  const t = info.turma;
  const entrarComSessao = async () => {
    const s = await conta<Sessao>('GET', 'eu');
    await conta('POST', 'turma/entrar', { codigo });
    entrou(s, t.id);
  };
  const texto = (
    <>
      Turma de {info.professor}
      {t.disciplina ? `, ${t.disciplina}` : ''}
      {t.periodo ? `, período ${t.periodo}` : ''}. Código <strong className="tm-mono">{codigo}</strong>.
    </>
  );
  if (info.conta) {
    const professor = info.conta.papel === 'professor';
    return (
      <Fora titulo={t.titulo} texto={texto}>
        <p className="tm-quem">
          Você está na conta <strong>{info.conta.email}</strong>.
        </p>
        {professor ? (
          <p className="tm-ajuda">O código é para alunos. Para dar aula nesta turma, peça a {info.professor} um convite de professor.</p>
        ) : (
          <form onSubmit={enviar(entrarComSessao)}>
            <Erro texto={erro} />
            <button type="submit" className="bt bt-primario tm-enviar" disabled={indo}>
              {indo ? 'Entrando...' : 'Entrar na turma'}
            </button>
          </form>
        )}
      </Fora>
    );
  }
  return (
    <Fora titulo={t.titulo} texto={texto}>
      <DuasFormas forma={forma} mudar={setForma} />
      {forma === 'criar' ? (
        <form onSubmit={enviar(async () => entrou(await conta<Sessao>('POST', 'turma/criar-conta', { codigo, nome, email, senha, aceito }), t.id))}>
          <CamposDeConta nome={nome} setNome={setNome} email={email} setEmail={setEmail} senha={senha} setSenha={setSenha} />
          <AceiteDosTermos aceito={aceito} mudar={setAceito} />
          <Erro texto={erro} />
          <button type="submit" className="bt bt-primario tm-enviar" disabled={indo}>
            {indo ? 'Criando...' : 'Criar a conta de aluno e entrar'}
          </button>
        </form>
      ) : (
        <form
          onSubmit={enviar(async () => {
            await conta<Sessao>('POST', 'entrar', { email, senha });
            await entrarComSessao();
          })}
        >
          <CamposDeEntrada email={email} setEmail={setEmail} senha={senha} setSenha={setSenha} foco />
          <Erro texto={erro} />
          <button type="submit" className="bt bt-primario tm-enviar" disabled={indo}>
            {indo ? 'Entrando...' : 'Entrar e abrir a turma'}
          </button>
        </form>
      )}
    </Fora>
  );
}

function LinkVencido({ mensagem, voltar }: { mensagem: string; voltar: () => void }) {
  const texto = mensagem.charAt(0).toUpperCase() + mensagem.slice(1);
  return (
    <Fora titulo="Este link não vale mais" texto={`${texto}${texto.endsWith('.') ? '' : '.'}`}>
      <button type="button" className="bt bt-secundario tm-enviar" onClick={voltar}>
        Ir para a entrada
      </button>
    </Fora>
  );
}

// ----- dentro da conta --------------------------------------------------------------------

function Dentro({ conta: eu, turmaInicial, saiu }: { conta: Conta; turmaInicial?: string; saiu: (aviso?: string) => void }) {
  const [aberto, setAberto] = useState<'senha' | 'dados' | null>(null);
  const [turma, setTurma] = useState<string | null>(turmaInicial ?? null);
  const [sessao, setSessao] = useState<Sessao | null>(null);
  useEffect(() => {
    conta<Sessao>('GET', 'eu').then(setSessao, () => {});
  }, []);
  const abrirOuFechar = (q: 'senha' | 'dados') => setAberto((a) => (a === q ? null : q));
  const sair = async () => {
    try {
      await conta('POST', 'sair', {});
    } finally {
      esquecerSessao();
      saiu('Você saiu da conta neste aparelho.');
    }
  };
  return (
    <div className="pn">
      <header className="pn-topo">
        <div className="pn-marca">
          <a href="index.html" className="pn-logo" aria-label="Abrir o editor">
            gandr<span>.</span>
          </a>
          <span className="pn-sep" />
          <div className="pn-titulo">
            <strong>{eu.nome}</strong>
            <span>
              {eu.papel === 'professor' ? 'Professor' : 'Aluno'}
              {sessao?.instituicao ? `, ${sessao.instituicao}` : ''}, {eu.email}
            </span>
          </div>
        </div>
        <div className="pn-acoes">
          <button type="button" className="bt bt-fantasma bt-p" aria-expanded={aberto === 'senha'} onClick={() => abrirOuFechar('senha')}>
            Trocar a senha
          </button>
          <button type="button" className="bt bt-fantasma bt-p" aria-expanded={aberto === 'dados'} onClick={() => abrirOuFechar('dados')}>
            Meus dados
          </button>
          <button type="button" className="bt bt-fantasma bt-p" onClick={sair}>
            Sair
          </button>
          <BotaoTema />
        </div>
      </header>
      <main className="pn-conteudo tm-dentro">
        {sessao?.termos_pendentes && <TermosNovos primeira={!!sessao.termos_nunca} aceitou={() => setSessao({ ...sessao, termos_pendentes: false })} />}
        <AnimatePresence>
          {aberto === 'senha' && <TrocarSenha email={eu.email} fechar={() => setAberto(null)} />}
          {aberto === 'dados' && <MeusDados eu={eu} fechar={() => setAberto(null)} saiu={saiu} />}
        </AnimatePresence>
        <AnimatePresence mode="wait">
          <motion.div key={turma ?? 'lista'} initial={{ opacity: 0, y: 6 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0, y: -4 }} transition={{ duration: 0.16 }}>
            {turma ? (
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
  const { indo, erro, enviar } = useEnvio();
  return (
    <section className="tm-secao-dentro tm-termos-novos">
      <h2 className="tm-h2">{primeira ? 'Termos de uso' : 'Os termos de uso mudaram'}</h2>
      <p className="pn-texto-2">
        {primeira ? 'Leia os termos e a política de privacidade deste servidor.' : 'Leia a versão nova dos termos e da política de privacidade. Suas turmas e entregas continuam como estão.'}
      </p>
      <form
        className="tm-form-curto"
        onSubmit={enviar(async () => {
          await conta('POST', 'termos/aceitar', { aceito });
          aceitou();
        })}
      >
        <AceiteDosTermos aceito={aceito} mudar={setAceito} />
        <Erro texto={erro} />
        <button type="submit" className="bt bt-primario" disabled={indo || !aceito}>
          {indo ? 'Gravando...' : 'Aceitar'}
        </button>
      </form>
    </section>
  );
}

/** Baixar tudo o que o servidor guarda da conta e, para alunos, excluir a
 *  conta com a senha. Contas de professor saem pela linha de comando. */
function MeusDados({ eu, fechar, saiu }: { eu: Conta; fechar: () => void; saiu: (aviso?: string) => void }) {
  const [excluir, setExcluir] = useState(false);
  const [senha, setSenha] = useState('');
  const [certeza, setCerteza] = useState(false);
  const { indo, erro, enviar } = useEnvio();
  const professor = eu.papel === 'professor';
  return (
    <motion.section className="tm-secao" initial={{ opacity: 0, height: 0 }} animate={{ opacity: 1, height: 'auto' }} exit={{ opacity: 0, height: 0 }}>
      <div className="tm-secao-dentro">
        <h2 className="tm-h2">Meus dados</h2>
        <p className="pn-texto-2 tm-explica">
          O arquivo traz a conta, as turmas, as entregas com o código, as notas, as dicas e os acessos, em JSON. A senha não vai: o servidor guarda só um resumo dela.
        </p>
        <div className="tm-linha">
          <a className="bt bt-p" href="/conta/api/dados" download="meus-dados.json">
            Baixar meus dados
          </a>
          {!professor && !excluir && (
            <button type="button" className="bt bt-p bt-perigo" onClick={() => setExcluir(true)}>
              Excluir a conta
            </button>
          )}
          <button type="button" className="bt bt-fantasma bt-p" onClick={fechar}>
            Fechar
          </button>
        </div>
        {professor && <p className="tm-dica">Contas de professor são excluídas por quem cuida do servidor, com gandr turmas conta excluir, para as turmas não ficarem sem dono.</p>}
        {excluir && (
          <form
            className="tm-form-curto tm-excluir"
            onSubmit={enviar(async () => {
              await conta('POST', 'excluir', { senha });
              esquecerSessao();
              saiu('Sua conta foi excluída, com as entregas e as notas.');
            })}
          >
            <p className="pn-texto-2">
              Saem a conta de <strong>{eu.email}</strong>, as matrículas, as entregas, as notas e as respostas guardadas. Não dá para desfazer.
            </p>
            <input type="email" value={eu.email} autoComplete="username" readOnly hidden />
            <CampoSenha id="excluir" rotulo="Senha da conta" valor={senha} mudar={setSenha} />
            <label className="tm-aceite-linha">
              <input type="checkbox" checked={certeza} onChange={(e) => setCerteza(e.target.checked)} />
              <span>Entendo que a conta e tudo o que ela entregou somem de vez.</span>
            </label>
            <Erro texto={erro} />
            <div className="tm-linha">
              <button type="submit" className="bt bt-perigo" disabled={indo || !certeza || !senha}>
                {indo ? 'Excluindo...' : 'Excluir de vez'}
              </button>
              <button type="button" className="bt bt-fantasma" onClick={() => setExcluir(false)}>
                Cancelar
              </button>
            </div>
          </form>
        )}
      </div>
    </motion.section>
  );
}

function TrocarSenha({ email, fechar }: { email: string; fechar: () => void }) {
  const [atual, setAtual] = useState('');
  const [nova, setNova] = useState('');
  const [feito, setFeito] = useState(false);
  const { indo, erro, enviar } = useEnvio();
  return (
    <motion.section className="tm-secao" initial={{ opacity: 0, height: 0 }} animate={{ opacity: 1, height: 'auto' }} exit={{ opacity: 0, height: 0 }}>
      <div className="tm-secao-dentro">
        <h2 className="tm-h2">Trocar a senha</h2>
        {feito ? (
          <>
            <p className="pn-ok">Senha trocada. As outras sessões desta conta foram fechadas; esta continua aberta.</p>
            <button type="button" className="bt bt-secundario bt-p" onClick={fechar}>
              Fechar
            </button>
          </>
        ) : (
          <form
            className="tm-form-curto"
            onSubmit={enviar(async () => {
              await conta('POST', 'senha', { atual, nova });
              setFeito(true);
            })}
          >
            <input type="email" value={email} autoComplete="username" readOnly hidden />
            <CampoSenha id="atual" rotulo="Senha atual" valor={atual} mudar={setAtual} />
            <CampoSenha id="trocada" rotulo={`Senha nova, com ${SENHA_MINIMA} caracteres ou mais`} valor={nova} mudar={setNova} nova />
            <Erro texto={erro} />
            <div className="tm-linha">
              <button type="submit" className="bt bt-primario" disabled={indo}>
                {indo ? 'Trocando...' : 'Trocar'}
              </button>
              <button type="button" className="bt bt-fantasma" onClick={fechar}>
                Cancelar
              </button>
            </div>
          </form>
        )}
      </div>
    </motion.section>
  );
}

function MinhasTurmas({ professor, abrir }: { professor: boolean; abrir: (id: string) => void }) {
  const [turmas, setTurmas] = useState<TurmaDaConta[] | null>(null);
  const [erro, setErro] = useState('');
  const [nova, setNova] = useState(false);
  useEffect(() => {
    conta<{ turmas: TurmaDaConta[] }>('GET', 'turmas').then(
      (r) => setTurmas(r.turmas),
      (e: ErroDaConta) => setErro(e.message),
    );
  }, []);
  const abertas = turmas?.filter((t) => !t.arquivada) ?? [];
  const arquivadas = turmas?.filter((t) => t.arquivada) ?? [];
  return (
    <section className="tm-turmas">
      <div className="tm-cabeca">
        <h1>Minhas turmas</h1>
        {professor && !nova && (
          <button type="button" className="bt bt-primario bt-p" onClick={() => setNova(true)}>
            Nova turma
          </button>
        )}
      </div>
      <AnimatePresence>{nova && <NovaTurma criou={abrir} fechar={() => setNova(false)} />}</AnimatePresence>
      {!professor && <EntrarComCodigo abrir={abrir} />}
      {erro ? (
        <p className="pn-erro">{erro}</p>
      ) : turmas === null ? (
        <p className="pn-texto-3">Carregando...</p>
      ) : turmas.length === 0 ? (
        <div className="tm-vazio">
          <p>{professor ? 'Você ainda não tem turmas.' : 'Você ainda não está em nenhuma turma.'}</p>
          <p className="pn-texto-2">
            {professor
              ? 'Crie a primeira com o nome da disciplina e o período. Ela já sai com um código de 6 letras para os alunos entrarem.'
              : 'Digite acima o código de 6 letras que o professor passou, ou abra o link da turma.'}
          </p>
        </div>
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
  useEffect(() => {
    conta<{ prazos: Prazo[] }>('GET', 'prazos').then(
      (r) => setPrazos(r.prazos),
      (e: ErroDaConta) => setErro(e.message),
    );
  }, []);
  if (erro) return <p className="pn-erro">{erro}</p>;
  if (!prazos || prazos.length === 0) return null;
  return (
    <section className="tm-prazos" aria-labelledby="tm-prazos-titulo">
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
            {prazos.map((a) => {
              const s = a.situacao;
              const esgotou = a.restantes === 0 || (a.tipo === 'prova' && !!s?.terminou);
              return (
                <tr key={a.id}>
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
                        Abrir
                      </a>
                    )}
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
    </section>
  );
}

function ListaDeTurmas({ turmas, abrir }: { turmas: TurmaDaConta[]; abrir: (id: string) => void }) {
  return (
    <ul className="tm-lista">
      {turmas.map((t, i) => (
        <motion.li key={t.id} initial={{ opacity: 0, y: 4 }} animate={{ opacity: 1, y: 0 }} transition={{ delay: i * 0.03, duration: 0.2 }}>
          <button type="button" onClick={() => abrir(t.id)}>
            <span className="tm-lista-nome">
              <strong>{t.titulo}</strong>
              <span>{[t.disciplina, t.periodo].filter(Boolean).join(', ') || 'Sem disciplina nem período'}</span>
            </span>
            <Fato rotulo="Alunos" valor={String(t.alunos)} />
            <Fato rotulo="Você" valor={t.papel === 'professor' ? 'Professor' : 'Aluno'} />
          </button>
        </motion.li>
      ))}
    </ul>
  );
}

function NovaTurma({ criou, fechar }: { criou: (id: string) => void; fechar: () => void }) {
  const [titulo, setTitulo] = useState('');
  const [disciplina, setDisciplina] = useState('');
  const [periodo, setPeriodo] = useState(() => {
    const d = new Date();
    return `${d.getFullYear()}.${d.getMonth() < 6 ? 1 : 2}`;
  });
  const { indo, erro, enviar } = useEnvio();
  return (
    <motion.section className="tm-secao" initial={{ opacity: 0, height: 0 }} animate={{ opacity: 1, height: 'auto' }} exit={{ opacity: 0, height: 0 }}>
      <form
        className="tm-secao-dentro tm-grade-form"
        onSubmit={enviar(async () => {
          const t = await conta<{ id: string }>('POST', 'turmas', { titulo, disciplina, periodo });
          criou(t.id);
        })}
      >
        <label className="pn-campo tm-largo">
          <span>Nome da turma</span>
          <input value={titulo} onChange={(e) => setTitulo(e.target.value)} placeholder="Algoritmos 1, turma da noite" maxLength={120} required autoFocus />
        </label>
        <label className="pn-campo">
          <span>Disciplina</span>
          <input value={disciplina} onChange={(e) => setDisciplina(e.target.value)} placeholder="Algoritmos e Estruturas de Dados" maxLength={120} />
        </label>
        <label className="pn-campo">
          <span>Período</span>
          <input value={periodo} onChange={(e) => setPeriodo(e.target.value)} maxLength={40} />
        </label>
        <div className="tm-largo">
          <Erro texto={erro} />
          <div className="tm-linha">
            <button type="submit" className="bt bt-primario" disabled={indo}>
              {indo ? 'Criando...' : 'Criar a turma'}
            </button>
            <button type="button" className="bt bt-fantasma" onClick={fechar}>
              Cancelar
            </button>
          </div>
        </div>
      </form>
    </motion.section>
  );
}

function EntrarComCodigo({ abrir }: { abrir: (id: string) => void }) {
  const [codigo, setCodigo] = useState('');
  const { indo, erro, enviar } = useEnvio();
  return (
    <form
      className="tm-entrar-codigo"
      onSubmit={enviar(async () => {
        const r = await conta<{ turma: { id: string } }>('POST', 'turma/entrar', { codigo });
        abrir(r.turma.id);
      })}
    >
      <label className="pn-campo">
        <span>Código da turma</span>
        <input
          className="tm-mono tm-codigo-campo"
          value={codigo}
          onChange={(e) => setCodigo(limparCodigo(e.target.value))}
          placeholder="KQ7X2M"
          autoComplete="off"
          autoCapitalize="characters"
          spellCheck={false}
          required
          minLength={6}
        />
      </label>
      <button type="submit" className="bt bt-primario" disabled={indo || codigo.length < 6}>
        {indo ? 'Entrando...' : 'Entrar na turma'}
      </button>
      <div className="tm-largo">
        <Erro texto={erro} />
      </div>
    </form>
  );
}

function Convites() {
  const [abertos, setAbertos] = useState<ConviteAberto[] | null>(null);
  const [novo, setNovo] = useState<{ link: string; expira: number } | null>(null);
  const [copiado, setCopiado] = useState(false);
  const { indo, erro, enviar } = useEnvio();
  const carregar = () =>
    conta<{ convites: ConviteAberto[] }>('GET', 'convites').then(
      (r) => setAbertos(r.convites),
      () => setAbertos([]),
    );
  useEffect(() => {
    carregar();
  }, []);
  return (
    <section className="tm-convites">
      <div className="tm-cabeca">
        <div>
          <h2 className="tm-h2">Convidar professores para o servidor</h2>
          <p className="pn-texto-2">O link cria uma conta de professor sem turma. Para dar aula junto numa turma, use o convite de professor dentro dela. Vale uma vez, por 7 dias.</p>
        </div>
        <form
          onSubmit={enviar(async () => {
            setCopiado(false);
            setNovo(await conta('POST', 'convites', { papel: 'professor' }));
            carregar();
          })}
        >
          <button type="submit" className="bt bt-secundario bt-p" disabled={indo}>
            {indo ? 'Gerando...' : 'Gerar link de convite'}
          </button>
        </form>
      </div>
      <Erro texto={erro} />
      <AnimatePresence>
        {novo && (
          <motion.div className="tm-link" initial={{ opacity: 0, y: -4 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0 }}>
            <code>{novo.link}</code>
            <button
              type="button"
              className="bt bt-primario bt-p"
              onClick={() => void copiar(novo.link).then(setCopiado)}
            >
              {copiado ? 'Copiado' : 'Copiar'}
            </button>
            <p className="pn-texto-3">Mande por um canal seu, para uma pessoa só. Quem abrir primeiro cria a conta.</p>
          </motion.div>
        )}
      </AnimatePresence>
      {abertos && abertos.length > 0 && (
        <table className="tm-tabela">
          <thead>
            <tr>
              <th>Convite</th>
              <th>Gerado</th>
              <th>Vale até</th>
            </tr>
          </thead>
          <tbody>
            {abertos.map((c) => (
              <tr key={c.criado + c.papel + c.expira}>
                <td>{c.papel === 'professor' ? 'Professor' : 'Aluno'}</td>
                <td>{quando(c.criado)}</td>
                <td>{new Date(c.expira * 1000).toLocaleString('pt-BR', { dateStyle: 'short', timeStyle: 'short' })}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </section>
  );
}
