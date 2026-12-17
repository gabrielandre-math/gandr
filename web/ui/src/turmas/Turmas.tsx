// As turmas do Gandr: entrar com e-mail e senha, criar a conta por convite,
// escolher a senha pelo link do primeiro acesso (ou de senha nova) e a página
// inicial da conta, com as turmas e os convites do professor.
import { useEffect, useState, type FormEvent, type ReactNode } from 'react';
import { AnimatePresence, motion, MotionConfig } from 'motion/react';
import { Moon, Sun } from 'lucide-react';
import { codigoDoLink, conta, ErroDaConta, esquecerSessao, type Conta, type Convite, type ConviteAberto, type LinkDeSenha, type Sessao } from './api';
import { quando } from '../painel/comum';

type Tela =
  | { t: 'carregando' }
  | { t: 'entrar'; aviso?: string }
  | { t: 'senha'; codigo: string; link: LinkDeSenha }
  | { t: 'convite'; codigo: string; convite: Convite }
  | { t: 'link-vencido'; mensagem: string }
  | { t: 'dentro'; conta: Conta };

const SENHA_MINIMA = 8;

function trocarTema() {
  const el = document.documentElement;
  const novo = el.dataset.tema === 'escuro' ? 'claro' : 'escuro';
  el.dataset.tema = novo;
  try {
    localStorage.setItem('gandr.tema', novo);
  } catch {
    /* sem armazenamento */
  }
}

function BotaoTema() {
  const [, setVez] = useState(0);
  const escuro = document.documentElement.dataset.tema === 'escuro';
  return (
    <button
      type="button"
      className="bt bt-fantasma bt-p pn-tema"
      aria-label={escuro ? 'Usar o tema claro' : 'Usar o tema escuro'}
      onClick={() => {
        trocarTema();
        setVez((x) => x + 1);
      }}
    >
      {escuro ? <Sun size={15} /> : <Moon size={15} />}
    </button>
  );
}

export function Turmas() {
  const [tela, setTela] = useState<Tela>({ t: 'carregando' });
  useEffect(() => {
    const link = codigoDoLink();
    const vencido = (e: unknown) => setTela({ t: 'link-vencido', mensagem: (e as Error).message });
    if (link?.tipo === 'senha') {
      conta<LinkDeSenha>('GET', `senha/link?codigo=${encodeURIComponent(link.codigo)}`).then((l) => setTela({ t: 'senha', codigo: link.codigo, link: l }), vencido);
    } else if (link?.tipo === 'convite') {
      conta<Convite>('GET', `convite?codigo=${encodeURIComponent(link.codigo)}`).then((c) => setTela({ t: 'convite', codigo: link.codigo, convite: c }), vencido);
    } else {
      conta<Sessao>('GET', 'eu').then(
        (s) => setTela({ t: 'dentro', conta: s.conta }),
        () => setTela({ t: 'entrar' }),
      );
    }
  }, []);
  const entrou = (s: Sessao) => setTela({ t: 'dentro', conta: s.conta });
  return (
    <MotionConfig reducedMotion="user">
      <AnimatePresence mode="wait">
        <motion.div key={tela.t} initial={{ opacity: 0, y: 6 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0, y: -4 }} transition={{ duration: 0.18 }}>
          {tela.t === 'carregando' && <div className="tm-carregando" aria-busy="true" />}
          {tela.t === 'entrar' && <Entrar aviso={tela.aviso} entrou={entrou} />}
          {tela.t === 'senha' && <SenhaPeloLink codigo={tela.codigo} link={tela.link} entrou={entrou} />}
          {tela.t === 'convite' && <AceitarConvite codigo={tela.codigo} convite={tela.convite} entrou={entrou} />}
          {tela.t === 'link-vencido' && <LinkVencido mensagem={tela.mensagem} voltar={() => setTela({ t: 'entrar' })} />}
          {tela.t === 'dentro' && <Dentro conta={tela.conta} saiu={(aviso) => setTela({ t: 'entrar', aviso })} />}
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

const CODIGO = `var n = leia.inteiro()
var soma = 0
para i de 1 até n {
    soma += leia.inteiro()
}
escreva(soma)`;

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

function CampoSenha({ rotulo, valor, mudar, nova, id }: { rotulo: string; valor: string; mudar: (v: string) => void; nova?: boolean; id: string }) {
  const [ver, setVer] = useState(false);
  return (
    <label className="pn-campo" htmlFor={id}>
      <span>{rotulo}</span>
      <span className="tm-senha">
        <input
          id={id}
          type={ver ? 'text' : 'password'}
          value={valor}
          onChange={(e) => mudar(e.target.value)}
          autoComplete={nova ? 'new-password' : 'current-password'}
          minLength={nova ? SENHA_MINIMA : undefined}
          maxLength={256}
          required
        />
        <button type="button" className="tm-ver" onClick={() => setVer((v) => !v)} aria-pressed={ver}>
          {ver ? 'Esconder' : 'Mostrar'}
        </button>
      </span>
    </label>
  );
}

/** Envia o formulário mostrando "indo" e o erro do servidor. */
function useEnvio() {
  const [indo, setIndo] = useState(false);
  const [erro, setErro] = useState('');
  const enviar = (f: () => Promise<void>) => async (e: FormEvent) => {
    e.preventDefault();
    setIndo(true);
    setErro('');
    try {
      await f();
    } catch (x) {
      setErro((x as Error).message);
    } finally {
      setIndo(false);
    }
  };
  return { indo, erro, setErro, enviar };
}

function Erro({ texto }: { texto: string }) {
  return (
    <AnimatePresence>
      {texto && (
        <motion.p className="pn-erro tm-erro" role="alert" initial={{ opacity: 0, y: -4 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0 }}>
          {texto}
        </motion.p>
      )}
    </AnimatePresence>
  );
}

function Entrar({ aviso, entrou }: { aviso?: string; entrou: (s: Sessao) => void }) {
  const [email, setEmail] = useState('');
  const [senha, setSenha] = useState('');
  const { indo, erro, enviar } = useEnvio();
  return (
    <Fora titulo="Entrar" texto="Suas turmas, os exercícios e o painel do professor, com o e-mail e a senha da sua conta no Gandr.">
      {aviso && <p className="tm-aviso">{aviso}</p>}
      <form onSubmit={enviar(async () => entrou(await conta<Sessao>('POST', 'entrar', { email, senha })))}>
        <label className="pn-campo">
          <span>E-mail</span>
          <input type="email" value={email} onChange={(e) => setEmail(e.target.value)} autoComplete="username" inputMode="email" required autoFocus />
        </label>
        <CampoSenha id="senha" rotulo="Senha" valor={senha} mudar={setSenha} />
        <Erro texto={erro} />
        <button type="submit" className="bt bt-primario tm-enviar" disabled={indo}>
          {indo ? 'Entrando...' : 'Entrar'}
        </button>
      </form>
      <p className="tm-ajuda">
        Esqueceu a senha? Quem cuida do servidor da sua faculdade gera um link de senha nova. Alunos entram pelo link da turma que o professor manda.
      </p>
    </Fora>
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

function AceitarConvite({ codigo, convite, entrou }: { codigo: string; convite: Convite; entrou: (s: Sessao) => void }) {
  const [nome, setNome] = useState('');
  const [email, setEmail] = useState('');
  const [senha, setSenha] = useState('');
  const { indo, erro, enviar } = useEnvio();
  const papel = convite.papel === 'professor' ? 'professor' : 'aluno';
  return (
    <Fora
      titulo="Criar sua conta"
      texto={
        <>
          {convite.convidado_por} convidou você como {papel}. O convite vale uma vez, até{' '}
          {new Date(convite.expira * 1000).toLocaleDateString('pt-BR', { day: '2-digit', month: 'long' })}.
        </>
      }
    >
      <form onSubmit={enviar(async () => entrou(await conta<Sessao>('POST', 'convite/aceitar', { codigo, nome, email, senha })))}>
        <label className="pn-campo">
          <span>Nome completo</span>
          <input value={nome} onChange={(e) => setNome(e.target.value)} autoComplete="name" minLength={2} maxLength={120} required autoFocus />
        </label>
        <label className="pn-campo">
          <span>E-mail</span>
          <input type="email" value={email} onChange={(e) => setEmail(e.target.value)} autoComplete="username" inputMode="email" required />
        </label>
        <CampoSenha id="senha-convite" rotulo={`Senha, com ${SENHA_MINIMA} caracteres ou mais`} valor={senha} mudar={setSenha} nova />
        <Erro texto={erro} />
        <button type="submit" className="bt bt-primario tm-enviar" disabled={indo}>
          {indo ? 'Criando...' : 'Criar a conta'}
        </button>
      </form>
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

function Dentro({ conta: eu, saiu }: { conta: Conta; saiu: (aviso?: string) => void }) {
  const [senhaAberta, setSenhaAberta] = useState(false);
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
              {eu.papel === 'professor' ? 'Professor' : 'Aluno'}, {eu.email}
            </span>
          </div>
        </div>
        <div className="pn-acoes">
          <button type="button" className="bt bt-fantasma bt-p" aria-expanded={senhaAberta} onClick={() => setSenhaAberta((a) => !a)}>
            Trocar a senha
          </button>
          <button type="button" className="bt bt-fantasma bt-p" onClick={sair}>
            Sair
          </button>
          <BotaoTema />
        </div>
      </header>
      <main className="pn-conteudo tm-dentro">
        <AnimatePresence>{senhaAberta && <TrocarSenha email={eu.email} fechar={() => setSenhaAberta(false)} />}</AnimatePresence>
        <MinhasTurmas professor={eu.papel === 'professor'} />
        {eu.papel === 'professor' && <Convites />}
      </main>
    </div>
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

function MinhasTurmas({ professor }: { professor: boolean }) {
  const [turmas, setTurmas] = useState<unknown[] | null>(null);
  const [erro, setErro] = useState('');
  useEffect(() => {
    conta<{ turmas: unknown[] }>('GET', 'turmas').then(
      (r) => setTurmas(r.turmas),
      (e: ErroDaConta) => setErro(e.message),
    );
  }, []);
  return (
    <section className="tm-turmas">
      <h1>Minhas turmas</h1>
      {erro ? (
        <p className="pn-erro">{erro}</p>
      ) : turmas === null ? (
        <p className="pn-texto-3">Carregando...</p>
      ) : turmas.length === 0 ? (
        <div className="tm-vazio">
          <p>{professor ? 'Você ainda não tem turmas.' : 'Você ainda não está em nenhuma turma.'}</p>
          <p className="pn-texto-2">
            {professor
              ? 'Enquanto isso, o editor e o banco de exercícios já funcionam: abra o editor para testar um exercício como o aluno vê.'
              : 'Abra o link da turma que o professor mandou para entrar nela.'}
          </p>
          <a className="bt bt-secundario bt-p" href="index.html">
            Abrir o editor
          </a>
        </div>
      ) : null}
    </section>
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
          <h2 className="tm-h2">Convidar professores</h2>
          <p className="pn-texto-2">O link cria uma conta de professor no seu servidor. Ele vale uma vez, por 7 dias.</p>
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
              onClick={() => navigator.clipboard?.writeText(novo.link).then(() => setCopiado(true))}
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
