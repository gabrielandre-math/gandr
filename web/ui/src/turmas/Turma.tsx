// A página de uma turma. O professor publica as atividades e cuida do código
// de entrada, da lista de alunos (com importação de planilha), dos convites,
// dos outros professores, das chaves do app e dos dados da turma; o aluno vê
// a turma em que está e as atividades para fazer.
import { useCallback, useEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { AnimatePresence, motion } from 'motion/react';
import {
  conta,
  data,
  dataHora,
  type ChamarTurma,
  type ChaveDoApp,
  type CodigoDaTurma,
  type Conta,
  type DetalhesDaTurma,
  type Importacao,
  type Membro,
} from './api';
import { BotaoCopiar, Erro, Secao, useEnvio, useServidor } from './comum';
import { AtividadesDoAluno, AtividadesDoProfessor } from './Atividades';
import { AreaDoAluno } from './Aluno';
import { Interruptor, quando } from '../painel/comum';

export function Fato({ rotulo, valor }: { rotulo: string; valor: ReactNode }) {
  return (
    <span className="tm-fato">
      <span>{rotulo}</span>
      <strong>{valor}</strong>
    </span>
  );
}

export function PaginaDaTurma({ id, eu, voltar }: { id: string; eu: Conta; voltar: () => void }) {
  const [t, setT] = useState<DetalhesDaTurma | null>(null);
  const [erro, setErro] = useState('');
  const recarregar = useCallback(() => {
    conta<DetalhesDaTurma>('GET', `turmas/${encodeURIComponent(id)}`).then(setT, (e: Error) => setErro(e.message));
  }, [id]);
  useEffect(recarregar, [recarregar]);
  return (
    <section className="tm-turma">
      <button type="button" className="bt bt-fantasma bt-p tm-voltar" onClick={voltar}>
        Minhas turmas
      </button>
      {erro ? (
        <p className="pn-erro">{erro}</p>
      ) : !t ? (
        <p className="pn-texto-3">Carregando...</p>
      ) : (
        <>
          <header className="tm-turma-topo">
            <h1>{t.titulo}</h1>
            <p className="pn-texto-2">
              {[t.disciplina, t.periodo && `período ${t.periodo}`].filter(Boolean).join(', ') || 'Sem disciplina nem período'}
              {t.arquivada ? `. Arquivada em ${data(t.arquivada)}.` : ''}
            </p>
          </header>
          {t.papel === 'professor' && eu.papel === 'professor' ? <DoProfessor t={t} recarregar={recarregar} voltar={voltar} /> : <DoAluno t={t} />}
        </>
      )}
    </section>
  );
}

// ----- aluno ---------------------------------------------------------------------------------

function DoAluno({ t }: { t: DetalhesDaTurma }) {
  return (
    <>
      <div className="tm-fatos">
        <Fato rotulo={(t.professores?.length ?? 0) > 1 ? 'Professores' : 'Professor'} valor={t.professores?.join(', ') || 'Nenhum'} />
        <Fato rotulo="Alunos" valor={String(t.alunos ?? 0)} />
        <Fato rotulo="Matrícula" valor={t.matricula || 'Não informada'} />
        <Fato rotulo="Turma criada em" valor={data(t.criada)} />
      </div>
      <AtividadesDoAluno t={t} />
      <AreaDoAluno id={t.id} />
    </>
  );
}

// ----- professor -----------------------------------------------------------------------------

function DoProfessor({ t, recarregar, voltar }: { t: DetalhesDaTurma; recarregar: () => void; voltar: () => void }) {
  const membros = t.membros ?? [];
  const alunos = membros.filter((m) => m.papel === 'aluno');
  const professores = membros.filter((m) => m.papel === 'professor');
  const arquivada = !!t.arquivada;
  const chamar = useMemo<ChamarTurma>(() => (metodo, rota, corpo) => conta(metodo, `turmas/${encodeURIComponent(t.id)}/${rota}`, corpo), [t.id]);
  return (
    <>
      <div className="tm-fatos">
        <Fato rotulo="Alunos" valor={String(alunos.length)} />
        <Fato rotulo="Convites abertos" valor={String(t.convites?.length ?? 0)} />
        <Fato rotulo="Professores" valor={String(professores.length)} />
        <Fato rotulo="Criada em" valor={data(t.criada)} />
      </div>
      <AtividadesDoProfessor
        atividades={t.atividades ?? []}
        arquivada={arquivada}
        chamar={chamar}
        recarregar={recarregar}
        linkDoPainel={`painel.html?turma=${encodeURIComponent(t.id)}`}
      />
      {!arquivada && <CodigoDeEntrada id={t.id} codigo={t.codigo ?? null} />}
      <Alunos chamar={chamar} alunos={alunos} arquivada={arquivada} recarregar={recarregar} />
      {(t.convites?.length ?? 0) > 0 && (
        <Secao titulo="Convites abertos" texto="Quem ainda não abriu o link. Um convite novo para o mesmo e-mail troca o anterior.">
          <table className="tm-tabela">
            <thead>
              <tr>
                <th>Nome</th>
                <th>E-mail</th>
                <th>Papel</th>
                <th>Vence</th>
              </tr>
            </thead>
            <tbody>
              {t.convites!.map((c, i) => (
                <tr key={i}>
                  <td>{c.nome ?? 'Sem nome'}</td>
                  <td>{c.email ?? 'Qualquer e-mail'}</td>
                  <td>{c.papel === 'professor' ? 'Professor' : 'Aluno'}</td>
                  <td>{data(c.expira)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </Secao>
      )}
      <Professores id={t.id} professores={professores} arquivada={arquivada} recarregar={recarregar} />
      {!arquivada && <ChavesDoApp id={t.id} chaves={t.chaves ?? []} recarregar={recarregar} />}
      <DadosDaTurma t={t} recarregar={recarregar} voltar={voltar} />
    </>
  );
}

const DIAS = [7, 14, 30, 90, 180];

function CodigoDeEntrada({ id, codigo: inicial }: { id: string; codigo: CodigoDaTurma | null }) {
  const [codigo, setCodigo] = useState(inicial);
  const [dias, setDias] = useState(14);
  const { indo, erro, setErro, enviar } = useEnvio();
  const acao = (rota: string, corpo: unknown) => conta<CodigoDaTurma>('POST', `turmas/${id}/${rota}`, corpo).then(setCodigo);
  const vencido = codigo ? codigo.expira * 1000 < Date.now() : true;
  return (
    <Secao
      titulo="Código de entrada"
      texto="Os alunos entram pelo link ou digitando o código na página de turmas. Quem entra pelo código vira aluno; ninguém vira professor por ele."
    >
      {codigo && (
        <div className={`tm-codigo-turma${codigo.ativo && !vencido ? '' : ' desligado'}`}>
          <strong className="tm-mono">{codigo.codigo}</strong>
          <div className="tm-codigo-info">
            <span>{!codigo.ativo ? 'Desligado: ninguém entra com ele.' : vencido ? `Venceu em ${dataHora(codigo.expira)}.` : `Vale até ${dataHora(codigo.expira)}.`}</span>
            <code>{codigo.link}</code>
          </div>
          <div className="tm-linha">
            <BotaoCopiar texto={codigo.link} rotulo="Copiar link" primario />
            <BotaoCopiar texto={codigo.codigo} rotulo="Copiar código" />
          </div>
        </div>
      )}
      <form className="tm-codigo-acoes" onSubmit={enviar(() => acao('codigo', { dias }))}>
        {codigo && (
          <Interruptor
            ligado={codigo.ativo}
            mudar={(ativo) => {
              setErro('');
              acao('codigo/ativo', { ativo }).catch((e: Error) => setErro(e.message));
            }}
          >
            Aceitar entradas pelo código
          </Interruptor>
        )}
        <label className="pn-campo tm-campo-dias">
          <span>Validade do próximo código</span>
          <select value={dias} onChange={(e) => setDias(Number(e.target.value))}>
            {DIAS.map((d) => (
              <option key={d} value={d}>
                {d} dias
              </option>
            ))}
          </select>
        </label>
        <button type="submit" className="bt" disabled={indo}>
          {indo ? 'Gerando...' : codigo ? 'Gerar outro código' : 'Gerar código'}
        </button>
      </form>
      <p className="tm-dica">Gerar outro código derruba o anterior na hora. Quem já entrou continua na turma.</p>
      <Erro texto={erro} />
    </Secao>
  );
}

/** A lista de alunos. Serve à página da turma e ao painel, pelo `chamar`. */
export function Alunos({ chamar, alunos, arquivada, recarregar }: { chamar: ChamarTurma; alunos: Membro[]; arquivada: boolean; recarregar: () => void }) {
  const [importar, setImportar] = useState(false);
  const [link, setLink] = useState<{ nome: string; link: string; expira: number; enviado?: boolean } | null>(null);
  const [erro, setErro] = useState('');
  const [busca, setBusca] = useState('');
  const servidor = useServidor();
  const termo = busca.trim().toLowerCase();
  const lista = termo ? alunos.filter((a) => `${a.nome} ${a.email} ${a.matricula ?? ''}`.toLowerCase().includes(termo)) : alunos;
  const linkDeSenha = (m: Membro) => {
    setErro('');
    chamar<{ nome: string; link: string; expira: number; enviado?: boolean }>('POST', 'alunos/senha', { conta: m.conta, enviar: !!servidor?.email }).then(setLink, (e: Error) => setErro(e.message));
  };
  return (
    <Secao
      titulo="Alunos"
      texto={
        servidor?.email
          ? 'Matrícula, último acesso e o link de senha nova para quem esqueceu, que também vai para o e-mail do aluno. O link vale uma hora e só serve para aquele aluno.'
          : 'Matrícula, último acesso e o link de senha nova para quem esqueceu. O link vale uma hora e só serve para aquele aluno.'
      }
      acao={
        !arquivada && (
          <button type="button" className="bt bt-p" aria-expanded={importar} onClick={() => setImportar((a) => !a)}>
            {importar ? 'Fechar a importação' : 'Importar lista'}
          </button>
        )
      }
    >
      <AnimatePresence>{importar && <ImportarLista chamar={chamar} importou={recarregar} />}</AnimatePresence>
      <AnimatePresence>
        {link && (
          <motion.div className="tm-link" initial={{ opacity: 0, y: -4 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0 }}>
            <code>{link.link}</code>
            <div className="tm-linha">
              <BotaoCopiar texto={link.link} primario />
              <button type="button" className="bt bt-fantasma bt-p" onClick={() => setLink(null)}>
                Fechar
              </button>
            </div>
            <p className="pn-texto-3">
              {link.enviado
                ? `Link de senha nova de ${link.nome}, até ${dataHora(link.expira)}. Já foi para o e-mail do aluno; se não chegar, copie e mande você.`
                : `Link de senha nova de ${link.nome}, até ${dataHora(link.expira)}. Mande só para o aluno; quem abrir escolhe a senha da conta.`}
            </p>
          </motion.div>
        )}
      </AnimatePresence>
      <Erro texto={erro} />
      {alunos.length === 0 ? (
        <p className="tm-vazio-curto">Nenhum aluno ainda. Passe o código de entrada ou importe a lista da secretaria.</p>
      ) : (
        <>
          {alunos.length > 8 && (
            <label className="pn-campo tm-busca">
              <span>Procurar</span>
              <input value={busca} onChange={(e) => setBusca(e.target.value)} placeholder="Nome, e-mail ou matrícula" />
            </label>
          )}
          <div className="pn-tabela-rolagem">
            <table className="tm-tabela tm-alunos">
              <thead>
                <tr>
                  <th>Nome</th>
                  <th>Matrícula</th>
                  <th>Último acesso</th>
                  <th aria-label="Ações" />
                </tr>
              </thead>
              <tbody>
                {lista.map((m) => (
                  <LinhaDoAluno key={m.conta} chamar={chamar} m={m} arquivada={arquivada} senha={() => linkDeSenha(m)} recarregar={recarregar} />
                ))}
              </tbody>
            </table>
          </div>
          {termo && lista.length === 0 && <p className="tm-vazio-curto">Ninguém com "{busca}".</p>}
        </>
      )}
    </Secao>
  );
}

function LinhaDoAluno({ chamar, m, arquivada, senha, recarregar }: { chamar: ChamarTurma; m: Membro; arquivada: boolean; senha: () => void; recarregar: () => void }) {
  const [matricula, setMatricula] = useState(m.matricula ?? '');
  const [salvo, setSalvo] = useState(m.matricula ?? '');
  const [confirmar, setConfirmar] = useState(false);
  const [erro, setErro] = useState('');
  const salvar = () => {
    if (matricula.trim() === salvo) return;
    setErro('');
    chamar('POST', 'alunos/matricula', { conta: m.conta, matricula: matricula.trim() }).then(
      () => setSalvo(matricula.trim()),
      (e: Error) => setErro(e.message),
    );
  };
  const remover = () =>
    chamar('POST', 'alunos/remover', { conta: m.conta }).then(recarregar, (e: Error) => {
      setErro(e.message);
      setConfirmar(false);
    });
  return (
    <tr>
      <td>
        <span className="tm-pessoa">
          <strong>{m.nome}</strong>
          <span>{m.email}</span>
        </span>
        {erro && <span className="pn-erro tm-erro-linha">{erro}</span>}
      </td>
      <td>
        <input
          className="tm-matricula tm-mono"
          value={matricula}
          onChange={(e) => setMatricula(e.target.value)}
          onBlur={salvar}
          onKeyDown={(e) => e.key === 'Enter' && (e.currentTarget as HTMLInputElement).blur()}
          placeholder="Sem matrícula"
          maxLength={40}
          aria-label={`Matrícula de ${m.nome}`}
        />
      </td>
      <td className="pn-texto-2">{m.visto ? quando(m.visto) : 'Ainda não entrou'}</td>
      <td className="tm-acoes-linha">
        {confirmar ? (
          <>
            <button type="button" className="bt bt-perigo bt-p" onClick={remover}>
              Tirar da turma
            </button>
            <button type="button" className="bt bt-fantasma bt-p" onClick={() => setConfirmar(false)}>
              Cancelar
            </button>
          </>
        ) : (
          <>
            <button type="button" className="bt bt-fantasma bt-p" onClick={senha}>
              Link de senha
            </button>
            {!arquivada && (
              <button type="button" className="bt bt-fantasma bt-p" onClick={() => setConfirmar(true)}>
                Remover
              </button>
            )}
          </>
        )}
      </td>
    </tr>
  );
}

const SITUACAO: Record<Importacao['pessoas'][number]['situacao'], string> = {
  convite: 'Convite criado',
  entrou: 'Já tinha conta e entrou',
  ja_estava: 'Já estava na turma',
};

function ImportarLista({ chamar, importou }: { chamar: ChamarTurma; importou: () => void }) {
  const [csv, setCsv] = useState('');
  const [arquivo, setArquivo] = useState('');
  const [r, setR] = useState<Importacao | null>(null);
  const servidor = useServidor();
  const [porEmail, setPorEmail] = useState(true);
  const entrada = useRef<HTMLInputElement>(null);
  const { indo, erro, setErro, enviar } = useEnvio();
  const ler = (f: File | undefined) => {
    if (!f) return;
    if (f.size > 1_000_000) {
      setErro('A planilha passa de 1 MB. Exporte só as colunas de nome, e-mail e matrícula.');
      return;
    }
    f.text().then((texto) => {
      setCsv(texto);
      setArquivo(f.name);
    });
  };
  const convites = r?.pessoas.filter((p) => p.link) ?? [];
  const todos = convites.map((p) => `${p.nome}\t${p.email}\t${p.link}`).join('\n');
  return (
    <motion.div className="tm-secao" initial={{ opacity: 0, height: 0 }} animate={{ opacity: 1, height: 'auto' }} exit={{ opacity: 0, height: 0 }}>
      <div className="tm-secao-dentro">
        {!r ? (
          <form
            onSubmit={enviar(async () => {
              setR(await chamar<Importacao>('POST', 'alunos/importar', { csv, enviar: !!servidor?.email && porEmail }));
              importou();
            })}
          >
            <p className="pn-texto-2 tm-explica">
              Cole a lista ou escolha o CSV exportado da secretaria, com nome, e-mail e matrícula (a matrícula é opcional), separados por vírgula ou ponto e vírgula. A primeira linha pode ser o cabeçalho. Até 500 linhas.
            </p>
            <textarea
              className="tm-csv tm-mono"
              value={csv}
              onChange={(e) => {
                setCsv(e.target.value);
                setArquivo('');
              }}
              placeholder={'nome;email;matricula\nAna Lima;ana.lima@aluno.uerj.br;202310045\nBruno Rocha;bruno.rocha@aluno.uerj.br;202310112'}
              rows={7}
              spellCheck={false}
            />
            {servidor?.email && (
              <div className="tm-por-email">
                <Interruptor ligado={porEmail} mudar={setPorEmail}>
                  Mandar por e-mail o convite de quem não tem conta e o aviso de quem já tinha e entrou
                </Interruptor>
              </div>
            )}
            <Erro texto={erro} />
            <div className="tm-linha">
              <button type="submit" className="bt bt-primario" disabled={indo || !csv.trim()}>
                {indo ? 'Importando...' : 'Importar'}
              </button>
              <button type="button" className="bt" onClick={() => entrada.current?.click()}>
                Escolher CSV
              </button>
              <input ref={entrada} type="file" accept=".csv,.txt,text/csv,text/plain" hidden onChange={(e) => ler(e.target.files?.[0])} />
              {arquivo && <span className="pn-texto-3 tm-arquivo">{arquivo}</span>}
            </div>
          </form>
        ) : (
          <div>
            <p className="tm-resumo">
              {r.pessoas.length} {r.pessoas.length === 1 ? 'pessoa importada' : 'pessoas importadas'}
              {r.erros.length > 0 && `, ${r.erros.length} ${r.erros.length === 1 ? 'linha recusada' : 'linhas recusadas'}`}.
              {convites.length > 0 && ' Cada convite vale 30 dias, uma vez, só para o e-mail da lista.'}
              {r.pessoas.some((p) => p.enviado) && ` ${r.pessoas.filter((p) => p.enviado).length} e-mail(s) na fila de envio.`}
            </p>
            {r.pessoas.length > 0 && (
              <div className="pn-tabela-rolagem">
                <table className="tm-tabela">
                  <thead>
                    <tr>
                      <th>Linha</th>
                      <th>Nome</th>
                      <th>Situação</th>
                      <th aria-label="Link" />
                    </tr>
                  </thead>
                  <tbody>
                    {r.pessoas.map((p) => (
                      <tr key={p.linha}>
                        <td className="pn-texto-3">{p.linha}</td>
                        <td>
                          <span className="tm-pessoa">
                            <strong>{p.nome}</strong>
                            <span>{p.email}</span>
                          </span>
                        </td>
                        <td>
                          {SITUACAO[p.situacao]}
                          {p.enviado ? ', e-mail mandado' : ''}
                        </td>
                        <td className="tm-acoes-linha">{p.link && <BotaoCopiar texto={p.link} rotulo="Copiar convite" />}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            )}
            {r.erros.length > 0 && (
              <ul className="tm-erros-lista">
                {r.erros.map((e) => (
                  <li key={e.linha}>
                    <span className="tm-mono">Linha {e.linha}</span> {e.erro}
                  </li>
                ))}
              </ul>
            )}
            <div className="tm-linha tm-depois">
              {convites.length > 0 && <BotaoCopiar texto={todos} rotulo="Copiar todos os convites" primario />}
              <button
                type="button"
                className="bt"
                onClick={() => {
                  setR(null);
                  setCsv('');
                  setArquivo('');
                }}
              >
                Importar outra lista
              </button>
            </div>
            {convites.length > 0 && <p className="tm-dica">Os convites copiados vêm um por linha, com nome, e-mail e link separados por tabulação, prontos para colar numa planilha ou numa mala direta.</p>}
          </div>
        )}
      </div>
    </motion.div>
  );
}

function Professores({ id, professores, arquivada, recarregar }: { id: string; professores: Membro[]; arquivada: boolean; recarregar: () => void }) {
  const [link, setLink] = useState<{ link: string; expira: number; enviado?: boolean } | null>(null);
  const [email, setEmail] = useState('');
  const servidor = useServidor();
  const { indo, erro, enviar } = useEnvio();
  return (
    <Secao
      titulo="Professores"
      texto="Todos os professores da turma veem e mudam tudo nesta página. Para chamar mais um, gere um convite: ele entra como professor desta turma, com conta nova ou com a que já tem."
      acao={
        !arquivada && (
          <form
            className="tm-convidar"
            onSubmit={enviar(async () => {
              setLink(await conta('POST', `turmas/${id}/convite-professor`, servidor?.email && email.trim() ? { email } : {}));
              setEmail('');
              recarregar();
            })}
          >
            {servidor?.email && (
              <input type="email" value={email} onChange={(e) => setEmail(e.target.value)} placeholder="E-mail do professor (opcional)" aria-label="E-mail do professor convidado" inputMode="email" />
            )}
            <button type="submit" className="bt bt-p" disabled={indo}>
              {indo ? 'Gerando...' : 'Convidar professor'}
            </button>
          </form>
        )
      }
    >
      <Erro texto={erro} />
      <AnimatePresence>
        {link && (
          <motion.div className="tm-link" initial={{ opacity: 0, y: -4 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0 }}>
            <code>{link.link}</code>
            <BotaoCopiar texto={link.link} primario />
            <p className="pn-texto-3">
              Vale uma vez, até {data(link.expira)}. Quem abrir entra como professor desta turma.{link.enviado ? ' O convite também foi por e-mail.' : ''}
            </p>
          </motion.div>
        )}
      </AnimatePresence>
      <ul className="tm-nomes">
        {professores.map((p) => (
          <li key={p.conta}>
            <strong>{p.nome}</strong>
            <span>{p.email}</span>
          </li>
        ))}
      </ul>
    </Secao>
  );
}

function ChavesDoApp({ id, chaves, recarregar }: { id: string; chaves: ChaveDoApp[]; recarregar: () => void }) {
  const [nova, setNova] = useState<{ chave: string; endereco: string } | null>(null);
  const [apagando, setApagando] = useState<string | null>(null);
  const { indo, erro, setErro, enviar } = useEnvio();
  const apagar = (c: string) =>
    conta('POST', `turmas/${id}/chave-app/apagar`, { id: c }).then(
      () => {
        setApagando(null);
        recarregar();
      },
      (e: Error) => setErro(e.message),
    );
  return (
    <Secao
      titulo="Chave do app"
      texto="Liga o app do Gandr no seu computador a esta turma, para montar listas e provas e ver o painel de lá. A chave aparece uma vez só; guarde no app e apague aqui se perder o computador."
      acao={
        <form onSubmit={enviar(async () => {
          setNova(await conta('POST', `turmas/${id}/chave-app`, {}));
          recarregar();
        })}>
          <button type="submit" className="bt bt-p" disabled={indo}>
            {indo ? 'Gerando...' : 'Gerar chave'}
          </button>
        </form>
      }
    >
      <Erro texto={erro} />
      <AnimatePresence>
        {nova && (
          <motion.div className="tm-link" initial={{ opacity: 0, y: -4 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0 }}>
            <code>{nova.chave}</code>
            <div className="tm-linha">
              <BotaoCopiar texto={nova.chave} primario />
              <button type="button" className="bt bt-fantasma bt-p" onClick={() => setNova(null)}>
                Já guardei
              </button>
            </div>
            <p className="pn-texto-3">
              No app, em Turmas, cole o endereço <span className="tm-mono">{nova.endereco}</span> e esta chave. Depois de fechar este aviso, ela não aparece de novo.
            </p>
          </motion.div>
        )}
      </AnimatePresence>
      {chaves.length === 0 ? (
        <p className="tm-vazio-curto">Nenhuma chave ligada.</p>
      ) : (
        <table className="tm-tabela">
          <thead>
            <tr>
              <th>Chave</th>
              <th>Criada</th>
              <th aria-label="Ações" />
            </tr>
          </thead>
          <tbody>
            {chaves.map((c) => (
              <tr key={c.id}>
                <td className="tm-mono">{c.id}...</td>
                <td>{dataHora(c.criada)}</td>
                <td className="tm-acoes-linha">
                  {apagando === c.id ? (
                    <>
                      <button type="button" className="bt bt-perigo bt-p" onClick={() => apagar(c.id)}>
                        Apagar a chave
                      </button>
                      <button type="button" className="bt bt-fantasma bt-p" onClick={() => setApagando(null)}>
                        Cancelar
                      </button>
                    </>
                  ) : (
                    <button type="button" className="bt bt-fantasma bt-p" onClick={() => setApagando(c.id)}>
                      Apagar
                    </button>
                  )}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </Secao>
  );
}

function DadosDaTurma({ t, recarregar, voltar }: { t: DetalhesDaTurma; recarregar: () => void; voltar: () => void }) {
  const [titulo, setTitulo] = useState(t.titulo);
  const [disciplina, setDisciplina] = useState(t.disciplina ?? '');
  const [periodo, setPeriodo] = useState(t.periodo ?? '');
  const [salvo, setSalvo] = useState(false);
  const [confirmar, setConfirmar] = useState(false);
  const { indo, erro, enviar } = useEnvio();
  const arquivar = useEnvio();
  const mudou = titulo !== t.titulo || disciplina !== (t.disciplina ?? '') || periodo !== (t.periodo ?? '');
  return (
    <Secao titulo="Dados da turma">
      <form
        className="tm-grade-form"
        onSubmit={enviar(async () => {
          await conta('POST', `turmas/${t.id}/dados`, { titulo, disciplina, periodo });
          setSalvo(true);
          recarregar();
        })}
      >
        <label className="pn-campo tm-largo">
          <span>Nome da turma</span>
          <input
            value={titulo}
            onChange={(e) => {
              setTitulo(e.target.value);
              setSalvo(false);
            }}
            maxLength={120}
            required
          />
        </label>
        <label className="pn-campo">
          <span>Disciplina</span>
          <input
            value={disciplina}
            onChange={(e) => {
              setDisciplina(e.target.value);
              setSalvo(false);
            }}
            maxLength={120}
          />
        </label>
        <label className="pn-campo">
          <span>Período</span>
          <input
            value={periodo}
            onChange={(e) => {
              setPeriodo(e.target.value);
              setSalvo(false);
            }}
            maxLength={40}
          />
        </label>
        <div className="tm-largo">
          <Erro texto={erro} />
          <div className="tm-linha">
            <button type="submit" className="bt" disabled={indo || !mudou}>
              {indo ? 'Salvando...' : 'Salvar'}
            </button>
            {salvo && !mudou && <span className="pn-ok tm-salvo">Salvo.</span>}
          </div>
        </div>
      </form>
      <div className="tm-arquivar">
        <div>
          <strong>{t.arquivada ? 'Turma arquivada' : 'Arquivar a turma'}</strong>
          <p className="pn-texto-2">
            {t.arquivada
              ? 'Ninguém entra, o código e as chaves do app param. Alunos, matrículas e notas continuam guardados.'
              : 'No fim do período: o código e as chaves do app param e ninguém mais entra. Nada é apagado, e dá para desarquivar.'}
          </p>
        </div>
        <form
          className="tm-linha"
          onSubmit={arquivar.enviar(async () => {
            await conta('POST', `turmas/${t.id}/arquivar`, { arquivada: !t.arquivada });
            setConfirmar(false);
            if (t.arquivada) recarregar();
            else voltar();
          })}
        >
          {t.arquivada ? (
            <button type="submit" className="bt" disabled={arquivar.indo}>
              Desarquivar
            </button>
          ) : confirmar ? (
            <>
              <button type="submit" className="bt bt-perigo" disabled={arquivar.indo}>
                {arquivar.indo ? 'Arquivando...' : 'Arquivar agora'}
              </button>
              <button type="button" className="bt bt-fantasma" onClick={() => setConfirmar(false)}>
                Cancelar
              </button>
            </>
          ) : (
            <button type="button" className="bt" onClick={() => setConfirmar(true)}>
              Arquivar
            </button>
          )}
        </form>
      </div>
      <Erro texto={arquivar.erro} />
    </Secao>
  );
}
