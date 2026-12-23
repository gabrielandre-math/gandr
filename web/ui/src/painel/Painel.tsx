// O painel do professor: a turma, as notas, as atividades, os alunos, onde a
// turma trava, o banco de exercícios e as provas. Abre pela página da turma (`painel.html?turma=ID`) com a sessão da
// conta, ou no app de computador ligado ao servidor pela chave do app.
import { useEffect, useState } from 'react';
import { AnimatePresence, motion, MotionConfig } from 'motion/react';
import { Moon, Sun } from 'lucide-react';
import { ABRIR, api, desligarApp, estadoDoApp, ligarApp, PELO_APP, TURMA, type Inicio } from './api';
import { Situacao, useDados } from './comum';
import { copiar } from '../util';
import { AbaTurma } from './Turma';
import { AbaTravas } from './Travas';
import { AbaExercicios } from './Exercicios';
import { AbaProvas } from './Provas';
import { AbaNotas } from './Notas';
import { AbaAlunos, AbaAtividades } from './Gestao';
import { AbaRegistro } from './Registro';

type Aba = 'turma' | 'notas' | 'atividades' | 'alunos' | 'travas' | 'exercicios' | 'provas' | 'registro';
const ABAS: { id: Aba; rotulo: string }[] = [
  { id: 'turma', rotulo: 'Turma' },
  { id: 'notas', rotulo: 'Notas' },
  { id: 'atividades', rotulo: 'Atividades' },
  { id: 'alunos', rotulo: 'Alunos' },
  { id: 'travas', rotulo: 'Onde trava' },
  { id: 'exercicios', rotulo: 'Exercícios' },
  { id: 'provas', rotulo: 'Provas' },
  { id: 'registro', rotulo: 'Registro' },
];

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

export function Painel() {
  const [ligado, setLigado] = useState<boolean | null>(PELO_APP ? null : true);
  useEffect(() => {
    if (PELO_APP)
      estadoDoApp().then(
        (e) => setLigado(e.conectado),
        () => setLigado(false),
      );
  }, []);
  return (
    <MotionConfig reducedMotion="user">
      {!PELO_APP && !TURMA ? (
        <SemTurma />
      ) : ligado === null ? null : ligado ? (
        <Conectado sair={PELO_APP ? () => desligarApp().then(() => setLigado(false)) : undefined} />
      ) : (
        <LigarOApp ligou={() => setLigado(true)} />
      )}
    </MotionConfig>
  );
}

/** No navegador sem turma no endereço: o painel abre pela página da turma. */
function SemTurma() {
  return (
    <div className="pn">
      <Topo />
      <main className="pn-conteudo pn-sem-turma">
        <h1>Abra o painel pela turma</h1>
        <p>
          Na tela de turmas, entre na turma e use Painel da turma. O painel mostra só as turmas em que você é professor.
        </p>
        <a className="bt bt-primario" href="turmas.html">
          Ir para as turmas
        </a>
      </main>
    </div>
  );
}

function Topo({ inicio, sair, chave }: { inicio?: Inicio | null; sair?: () => void; chave?: () => void }) {
  const [, setTema] = useState(0);
  const escuro = document.documentElement.dataset.tema === 'escuro';
  return (
    <header className="pn-topo">
      <div className="pn-marca">
        <a href="index.html" className="pn-logo" aria-label="Abrir o editor">
          gandr<span>.</span>
        </a>
        <span className="pn-sep" />
        <div className="pn-titulo">
          <strong>{inicio?.turma.titulo || 'Painel do professor'}</strong>
          {inicio && <span>Painel do professor, {inicio.professor}</span>}
        </div>
      </div>
      <div className="pn-acoes">
        {TURMA && (
          <a className="bt bt-fantasma bt-p" href="turmas.html">
            Voltar às turmas
          </a>
        )}
        {chave && (
          <button type="button" className="bt bt-fantasma bt-p" onClick={chave}>
            Ligar o app do computador
          </button>
        )}
        {sair && (
          <button type="button" className="bt bt-fantasma bt-p" onClick={sair}>
            Desligar este app
          </button>
        )}
        <button
          type="button"
          className="bt bt-fantasma bt-p pn-tema"
          aria-label={escuro ? 'Usar o tema claro' : 'Usar o tema escuro'}
          onClick={() => {
            trocarTema();
            setTema((x) => x + 1);
          }}
        >
          {escuro ? <Sun size={15} /> : <Moon size={15} />}
        </button>
      </div>
    </header>
  );
}

function Conectado({ sair }: { sair?: () => void }) {
  const inicio = useDados(() => api<Inicio>('GET', 'inicio'), []);
  const [aba, setAba] = useState<Aba>(ABRIR.startsWith('prova:') ? 'provas' : 'turma');
  const [chave, setChave] = useState<{
    chave: string;
    endereco: string;
  } | null>(null);
  const [erroChave, setErroChave] = useState('');
  const gerarChave = TURMA
    ? async () => {
        setErroChave('');
        try {
          setChave(await api('POST', 'chave-app'));
        } catch (e) {
          setErroChave((e as Error).message);
        }
      }
    : undefined;
  const i = inicio.dados;
  return (
    <div className="pn">
      <Topo inicio={i} sair={sair} chave={gerarChave} />
      <AnimatePresence>
        {(chave || erroChave) && (
          <motion.section className="pn-chave" initial={{ opacity: 0, y: -6 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0, y: -6 }}>
            {erroChave ? (
              <p className="pn-erro">{erroChave}</p>
            ) : (
              chave && (
                <>
                  <p>
                    No app do Gandr no seu computador, abra o painel do professor e cole estes dois campos. A chave aparece só agora; guarde no app, não em mensagens.
                  </p>
                  <dl>
                    <dt>Servidor</dt>
                    <dd>
                      <code>{chave.endereco}</code>
                    </dd>
                    <dt>Chave do app</dt>
                    <dd>
                      <code>{chave.chave}</code>
                      <button type="button" className="bt bt-secundario bt-p" onClick={() => void copiar(chave.chave)}>
                        Copiar
                      </button>
                    </dd>
                  </dl>
                </>
              )
            )}
            <button type="button" className="bt bt-fantasma bt-p" onClick={() => (setChave(null), setErroChave(''))}>
              Fechar
            </button>
          </motion.section>
        )}
      </AnimatePresence>
      <nav className="pn-abas" aria-label="Partes do painel">
        {ABAS.map((a) => (
          <button key={a.id} type="button" className={aba === a.id ? 'ativa' : ''} aria-current={aba === a.id ? 'page' : undefined} onClick={() => setAba(a.id)}>
            {a.rotulo}
            {aba === a.id && <motion.span className="pn-aba-traco" layoutId="pn-aba-traco" transition={{ type: 'spring', stiffness: 500, damping: 40 }} />}
          </button>
        ))}
      </nav>
      <main className="pn-conteudo">
        <Situacao carregando={inicio.carregando && !i} erro={inicio.erro}>
          {i && (
            <AnimatePresence mode="wait">
              <motion.div key={aba} initial={{ opacity: 0, y: 6 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0, y: -4 }} transition={{ duration: 0.18 }}>
                {aba === 'turma' && <AbaTurma inicio={i} />}
                {aba === 'notas' && <AbaNotas inicio={i} />}
                {aba === 'atividades' && <AbaAtividades />}
                {aba === 'alunos' && <AbaAlunos />}
                {aba === 'travas' && <AbaTravas inicio={i} />}
                {aba === 'exercicios' && <AbaExercicios inicio={i} recarregar={inicio.recarregar} />}
                {aba === 'provas' && <AbaProvas inicio={i} recarregar={inicio.recarregar} />}
                {aba === 'registro' && <AbaRegistro />}
              </motion.div>
            </AnimatePresence>
          )}
        </Situacao>
      </main>
    </div>
  );
}

/** No app: liga ao servidor da faculdade com a chave gerada na turma. */
function LigarOApp({ ligou }: { ligou: () => void }) {
  const [endereco, setEndereco] = useState('');
  const [chave, setChave] = useState('');
  const [erro, setErro] = useState('');
  const [indo, setIndo] = useState(false);
  return (
    <div className="pn">
      <Topo />
      <main className="pn-conteudo pn-ligar">
        <h1>Ligar ao servidor da turma</h1>
        <p className="pn-texto-2">
          O painel do app fala com o mesmo servidor das turmas da faculdade. No navegador, abra a turma, gere a chave em Chave do app (ou no painel da turma,
          em Ligar o app do computador) e cole aqui o endereço e a chave. A chave fica no cofre do sistema.
        </p>
        <form
          onSubmit={async (e) => {
            e.preventDefault();
            setIndo(true);
            setErro('');
            try {
              await ligarApp(endereco, chave);
              ligou();
            } catch (x) {
              setErro((x as Error).message);
            } finally {
              setIndo(false);
            }
          }}
        >
          <label className="pn-campo">
            <span>Servidor</span>
            <input value={endereco} onChange={(e) => setEndereco(e.target.value)} placeholder="https://" inputMode="url" autoComplete="off" />
          </label>
          <label className="pn-campo">
            <span>Chave do app</span>
            <input value={chave} onChange={(e) => setChave(e.target.value)} placeholder="gandr_..." autoComplete="off" spellCheck={false} />
          </label>
          {erro && <p className="pn-erro">{erro}</p>}
          <button type="submit" className="bt bt-primario" disabled={indo || !endereco.trim() || !chave.trim()}>
            {indo ? 'Ligando...' : 'Ligar'}
          </button>
        </form>
      </main>
    </div>
  );
}
