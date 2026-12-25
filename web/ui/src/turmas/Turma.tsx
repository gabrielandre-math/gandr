// A página de uma turma. O professor publica as atividades e cuida do código
// de entrada, da lista de alunos (com importação de planilha e das fotos pela
// matrícula), dos convites, dos outros professores, das chaves do app e dos
// dados da turma; o aluno vê a turma em que está e as atividades para fazer.
// No topo, a capa da turma com o nome por cima, que encolhe ao rolar.
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { AnimatePresence, motion, useReducedMotion, useScroll, useTransform } from 'motion/react';
import { ArrowLeft, Archive, ArchiveRestore, FileUp, ImageOff, Images, KeyRound, MoreHorizontal, RefreshCw, Search, Trash2, Upload, UserMinus, UserPlus } from 'lucide-react';
import {
  AreaDeTexto,
  Botao,
  Campo,
  Chave,
  Dica,
  ErroDeCarga,
  Esqueleto,
  Janela,
  MenuConteudo,
  MenuGatilho,
  MenuItem,
  MenuRaiz,
  MenuSeparador,
  Numero,
  Pessoa,
  Progresso,
  Selecao,
  TextoDaAcao,
  useAcao,
  useAvisos,
  Vazio,
} from '../componentes/ui';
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
import { BotaoCopiar, Erro, MOLA, Secao, useEnvio, useServidor } from './comum';
import { AtividadesDoAluno, AtividadesDoProfessor } from './Atividades';
import { AreaDoAluno } from './Aluno';
import { CapaDaTurma, estiloDaCor, LogoDaTurma } from './Capa';
import { enquadrar, lerImagem, paraEnviar } from './imagens';
import { quando } from '../painel/comum';

export function Fato({ rotulo, valor }: { rotulo: string; valor: ReactNode }) {
  return (
    <span className="tm-fato">
      <span>{rotulo}</span>
      <strong>{valor}</strong>
    </span>
  );
}

const primeiroNome = (n: string) => n.trim().split(/\s+/)[0] ?? n;

export function PaginaDaTurma({ id, eu, voltar }: { id: string; eu: Conta; voltar: () => void }) {
  const [t, setT] = useState<DetalhesDaTurma | null>(null);
  const [erro, setErro] = useState('');
  const avisar = useAvisos();
  const temTurma = useRef(false);
  const recarregar = useCallback(() => {
    setErro('');
    conta<DetalhesDaTurma>('GET', `turmas/${encodeURIComponent(id)}`).then(
      (d) => {
        temTurma.current = true;
        setT(d);
      },
      (e: Error) => {
        // com a turma já na tela, o erro vira aviso e o que estava fica
        if (temTurma.current) avisar({ texto: e.message, tipo: 'erro' });
        else setErro(e.message);
      },
    );
  }, [id, avisar]);
  useEffect(recarregar, [recarregar]);
  // o professor cuida da turma na mesa do professor, num lugar só
  const doProfessor = t?.papel === 'professor' && eu.papel === 'professor';
  useEffect(() => {
    if (doProfessor) location.replace(`painel.html?turma=${encodeURIComponent(id)}`);
  }, [doProfessor, id]);
  return (
    <section className="tm-turma" style={estiloDaCor(t?.aparencia?.cor)}>
      <Botao variante="fantasma" tamanho="p" className="tm-voltar" icone={<ArrowLeft size={14} />} onClick={voltar}>
        Minhas turmas
      </Botao>
      {erro ? (
        <ErroDeCarga mensagem={erro} tentar={recarregar} />
      ) : !t ? (
        <EsqueletoDaTurma />
      ) : (
        <>
          <TopoDaTurma t={t} />
          {doProfessor ? <DoProfessor t={t} recarregar={recarregar} voltar={voltar} /> : <DoAluno t={t} eu={eu} />}
        </>
      )}
    </section>
  );
}

function EsqueletoDaTurma() {
  return (
    <div className="tm-turma-esqueleto">
      <div className="pc-esqueleto tm-esq-capa-grande">
        <i />
      </div>
      <Esqueleto linhas={1} colunas={4} alto={34} />
      <Esqueleto linhas={5} />
    </div>
  );
}

const CAPA_ALTA = 180;
const CAPA_BAIXA = 72;

/** A capa com o nome por cima e a logo no canto. Gruda embaixo do topo da
 *  página e encolhe enquanto rola; a margem embaixo cresce na mesma medida,
 *  então o resto da página não sai do lugar. */
function TopoDaTurma({ t }: { t: DetalhesDaTurma }) {
  const reduzido = useReducedMotion();
  const { scrollY } = useScroll();
  const faixa = CAPA_ALTA - CAPA_BAIXA;
  const altura = useTransform(scrollY, [0, faixa], [CAPA_ALTA, CAPA_BAIXA], { clamp: true });
  const margem = useTransform(altura, (h) => CAPA_ALTA - h);
  const titulo = useTransform(scrollY, [0, faixa], [28, 19], { clamp: true });
  const sub = useTransform(scrollY, [0, faixa * 0.5], [1, 0], { clamp: true });
  const subAltura = useTransform(scrollY, [0, faixa * 0.5], [20, 0], { clamp: true });
  const logo = useTransform(scrollY, [0, faixa], [1, 0.7], { clamp: true });
  // na capa presa e baixa, a logo sai antes de chegar no nome
  const logoVisivel = useTransform(scrollY, [0, faixa * 0.55], [1, 0], { clamp: true });
  // gruda logo abaixo da barra do topo, que muda de altura no celular
  const [topo, setTopo] = useState(64);
  useLayoutEffect(() => {
    const medir = () => setTopo(Math.round(document.querySelector('.pn-topo')?.getBoundingClientRect().height ?? 64));
    medir();
    addEventListener('resize', medir);
    return () => removeEventListener('resize', medir);
  }, []);
  const ap = t.aparencia;
  const linha = [t.disciplina, t.periodo && `período ${t.periodo}`].filter(Boolean).join(', ') || 'Sem disciplina nem período';
  return (
    <motion.header
      className={`tm-turma-topo ${reduzido ? 'parado' : ''}`}
      style={reduzido ? { height: CAPA_ALTA } : { height: altura, marginBottom: margem, top: topo }}
      initial={{ opacity: 0, y: 8 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.32, ease: MOLA }}
    >
      <CapaDaTurma aparencia={ap} altura="100%">
        <motion.h1 style={reduzido ? undefined : { fontSize: titulo }}>{t.titulo}</motion.h1>
        <motion.p style={reduzido ? undefined : { opacity: sub, height: subAltura }}>
          {linha}
          {t.arquivada ? `. Arquivada em ${data(t.arquivada)}.` : ''}
        </motion.p>
      </CapaDaTurma>
      {ap?.logo && (
        <motion.div className="tm-turma-logo" style={reduzido ? undefined : { scale: logo, opacity: logoVisivel }}>
          <LogoDaTurma aparencia={ap} altura={34} />
        </motion.div>
      )}
    </motion.header>
  );
}

// ----- aluno ---------------------------------------------------------------------------------

function DoAluno({ t, eu }: { t: DetalhesDaTurma; eu: Conta }) {
  return (
    <>
      <div className="tm-fatos">
        <Fato rotulo={(t.professores?.length ?? 0) > 1 ? 'Professores' : 'Professor'} valor={t.professores?.join(', ') || 'Nenhum'} />
        <Fato rotulo="Alunos" valor={<Numero valor={t.alunos ?? 0} />} />
        <Fato rotulo="Matrícula" valor={t.matricula || 'Não informada'} />
        <Fato rotulo="Turma criada em" valor={data(t.criada)} />
      </div>
      <AtividadesDoAluno t={t} />
      <AreaDoAluno t={t} eu={eu} />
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
        <Fato rotulo="Alunos" valor={<Numero valor={alunos.length} />} />
        <Fato rotulo="Convites abertos" valor={<Numero valor={t.convites?.length ?? 0} />} />
        <Fato rotulo="Professores" valor={<Numero valor={professores.length} />} />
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
      <Alunos chamar={chamar} alunos={alunos} arquivada={arquivada} recarregar={recarregar} fotos={t.fotos} />
      {(t.convites?.length ?? 0) > 0 && (
        <Secao titulo="Convites abertos" texto="Quem ainda não abriu o link. Um convite novo para o mesmo e-mail troca o anterior.">
          <div className="pn-tabela-rolagem">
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
          </div>
        </Secao>
      )}
      <Professores id={t.id} professores={professores} arquivada={arquivada} recarregar={recarregar} fotos={t.fotos} />
      {!arquivada && <ChavesDoApp id={t.id} chaves={t.chaves ?? []} recarregar={recarregar} />}
      <DadosDaTurma t={t} recarregar={recarregar} voltar={voltar} />
    </>
  );
}

const DIAS = [7, 14, 30, 90, 180];

export function CodigoDeEntrada({ id, codigo: inicial }: { id: string; codigo: CodigoDaTurma | null }) {
  const [codigo, setCodigo] = useState(inicial);
  const [dias, setDias] = useState(14);
  const [confirmar, setConfirmar] = useState(false);
  const [mudandoAtivo, setMudandoAtivo] = useState(false);
  const { estado, erro, setErro, enviar } = useEnvio();
  const avisar = useAvisos();
  const pedir = (rota: string, corpo: unknown) => conta<CodigoDaTurma>('POST', `turmas/${id}/${rota}`, corpo).then(setCodigo);
  const vencido = codigo ? codigo.expira * 1000 < Date.now() : true;
  const valendo = !!codigo && codigo.ativo && !vencido;
  const gerar = enviar(async () => {
    const novo = await conta<CodigoDaTurma>('POST', `turmas/${id}/codigo`, { dias });
    setCodigo(novo);
    setConfirmar(false);
    avisar({ texto: `Código novo: ${novo.codigo}`, tipo: 'certo' });
  });
  const mudarAtivo = async (ativo: boolean, desfazendo = false) => {
    setErro('');
    setMudandoAtivo(true);
    try {
      await pedir('codigo/ativo', { ativo });
      if (!desfazendo)
        avisar({
          texto: ativo ? 'O código voltou a aceitar entradas' : 'Ninguém mais entra pelo código',
          tipo: 'certo',
          desfazer: () => void mudarAtivo(!ativo, true),
        });
    } catch (e) {
      setErro((e as Error).message);
    } finally {
      setMudandoAtivo(false);
    }
  };
  return (
    <Secao
      titulo="Código de entrada"
      texto="Os alunos entram pelo link ou digitando o código na página de turmas. Quem entra pelo código vira aluno; ninguém vira professor por ele."
    >
      {codigo && (
        <motion.div layout className={`tm-codigo-turma${valendo ? '' : ' desligado'}`}>
          <strong className="tm-mono" aria-label={`Código ${codigo.codigo}`}>
            {codigo.codigo.split('').map((letra, k) => (
              <motion.span key={`${codigo.codigo}-${k}`} initial={{ opacity: 0, y: -12, rotateX: 80 }} animate={{ opacity: 1, y: 0, rotateX: 0 }} transition={{ delay: k * 0.045, type: 'spring', stiffness: 520, damping: 26 }}>
                {letra}
              </motion.span>
            ))}
          </strong>
          <div className="tm-codigo-info">
            <span>{!codigo.ativo ? 'Desligado: ninguém entra com ele.' : vencido ? `Venceu em ${dataHora(codigo.expira)}.` : `Vale até ${dataHora(codigo.expira)}.`}</span>
            <code>{codigo.link}</code>
          </div>
          <div className="tm-linha">
            <BotaoCopiar texto={codigo.link} rotulo="Copiar link" primario aviso="Link da turma copiado" />
            <BotaoCopiar texto={codigo.codigo} rotulo="Copiar código" />
          </div>
        </motion.div>
      )}
      <div className="tm-codigo-acoes">
        {codigo && (
          <Chave ligada={codigo.ativo} aoMudar={(v) => void mudarAtivo(v)} desligada={mudandoAtivo}>
            Aceitar entradas pelo código
          </Chave>
        )}
        <div className="tm-codigo-gerar">
          <Selecao rotulo="Validade do próximo código" tamanho="p" valor={String(dias)} aoMudar={(v) => setDias(Number(v))} opcoes={DIAS.map((d) => ({ valor: String(d), rotulo: `Vale ${d} dias` }))} />
          <Botao tamanho="p" icone={estado === 'parado' || estado === 'erro' ? <RefreshCw size={14} /> : undefined} disabled={estado === 'andando'} onClick={() => (valendo ? setConfirmar(true) : void gerar())}>
            <TextoDaAcao estado={estado} certo="Gerado">
              {codigo ? 'Gerar outro código' : 'Gerar código'}
            </TextoDaAcao>
          </Botao>
        </div>
      </div>
      <p className="tm-dica">Gerar outro código derruba o anterior na hora. Quem já entrou continua na turma.</p>
      <Erro texto={erro} />
      <Janela
        aberta={confirmar}
        aoFechar={() => setConfirmar(false)}
        titulo="Gerar outro código?"
        descricao={
          <>
            O código <strong className="tm-mono">{codigo?.codigo}</strong> para de valer na hora. Quem já entrou continua na turma. O novo vale {dias} dias.
          </>
        }
        acoes={
          <>
            <Botao variante="fantasma" onClick={() => setConfirmar(false)}>
              Cancelar
            </Botao>
            <Botao variante="primario" disabled={estado === 'andando'} onClick={() => void gerar()}>
              <TextoDaAcao estado={estado} certo="Gerado">
                Gerar outro
              </TextoDaAcao>
            </Botao>
          </>
        }
      />
    </Secao>
  );
}

type Confirmacao = { tipo: 'remover' | 'foto'; m: Membro } | null;

/** A lista de alunos. Serve à página da turma e ao painel, pelo `chamar`. */
export function Alunos({ chamar, alunos, arquivada, recarregar, fotos }: { chamar: ChamarTurma; alunos: Membro[]; arquivada: boolean; recarregar: () => void; fotos?: Record<string, string> }) {
  const [importar, setImportar] = useState(false);
  const [link, setLink] = useState<{ nome: string; link: string; expira: number; enviado?: boolean } | null>(null);
  const [erro, setErro] = useState('');
  const [busca, setBusca] = useState('');
  const [confirmar, setConfirmar] = useState<Confirmacao>(null);
  const confirmando = useAcao();
  const servidor = useServidor();
  const avisar = useAvisos();
  const termo = busca.trim().toLowerCase();
  const lista = termo ? alunos.filter((a) => `${a.nome} ${a.email} ${a.matricula ?? ''}`.toLowerCase().includes(termo)) : alunos;
  const linkDeSenha = (m: Membro) => {
    setErro('');
    chamar<{ nome: string; link: string; expira: number; enviado?: boolean }>('POST', 'alunos/senha', { conta: m.conta, enviar: !!servidor?.email }).then(
      (l) => {
        setLink(l);
        avisar({ texto: l.enviado ? `Link de senha nova de ${primeiroNome(m.nome)} mandado por e-mail` : `Link de senha nova de ${primeiroNome(m.nome)} pronto`, tipo: 'certo' });
      },
      (e: Error) => setErro(e.message),
    );
  };
  const confirmado = () => {
    if (!confirmar) return;
    const { tipo, m } = confirmar;
    void confirmando.rodar(async () => {
      if (tipo === 'remover') await chamar('POST', 'alunos/remover', { conta: m.conta });
      else await chamar('POST', 'alunos/foto/apagar', { conta: m.conta });
      avisar({ texto: tipo === 'remover' ? `${m.nome} saiu da turma` : `Foto de ${primeiroNome(m.nome)} tirada`, tipo: 'certo' });
      setConfirmar(null);
      recarregar();
    });
  };
  const botaoImportar = !arquivada && (
    <Botao tamanho="p" icone={<Upload size={14} />} aria-expanded={importar} className={importar ? 'tm-ativo' : ''} onClick={() => setImportar((a) => !a)}>
      {importar ? 'Fechar a importação' : 'Importar lista'}
    </Botao>
  );
  return (
    <Secao
      titulo="Alunos"
      texto={
        servidor?.email
          ? 'Matrícula, último acesso e o link de senha nova para quem esqueceu, que também vai para o e-mail do aluno. O link vale uma hora e só serve para aquele aluno.'
          : 'Matrícula, último acesso e o link de senha nova para quem esqueceu. O link vale uma hora e só serve para aquele aluno.'
      }
      acao={alunos.length > 0 ? botaoImportar : undefined}
    >
      <AnimatePresence initial={false}>{importar && <ImportarLista chamar={chamar} alunos={alunos} importou={recarregar} />}</AnimatePresence>
      <AnimatePresence>
        {link && (
          <motion.div key={link.link} className="tm-link" initial={{ opacity: 0, y: -6, scale: 0.98 }} animate={{ opacity: 1, y: 0, scale: 1 }} exit={{ opacity: 0, transition: { duration: 0.12 } }} transition={{ type: 'spring', stiffness: 420, damping: 32 }}>
            <code>{link.link}</code>
            <div className="tm-linha">
              <BotaoCopiar texto={link.link} primario />
              <Botao variante="fantasma" tamanho="p" onClick={() => setLink(null)}>
                Fechar
              </Botao>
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
        <Vazio titulo="Nenhum aluno ainda" acao={importar ? undefined : botaoImportar}>
          Passe o código de entrada ou importe a lista da secretaria, com nome, e-mail e matrícula.
        </Vazio>
      ) : (
        <>
          {alunos.length > 8 && (
            <div className="tm-busca">
              <Campo antes={<Search size={14} />} value={busca} onChange={(e) => setBusca(e.target.value)} placeholder="Nome, e-mail ou matrícula" aria-label="Procurar aluno" type="search" />
              <span className="pn-texto-3" aria-live="polite">
                {termo ? `${lista.length} de ${alunos.length}` : `${alunos.length} alunos`}
              </span>
            </div>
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
                <AnimatePresence initial={false}>
                  {lista.map((m) => (
                    <LinhaDoAluno
                      key={m.conta}
                      chamar={chamar}
                      m={m}
                      foto={fotos?.[m.conta] ?? null}
                      arquivada={arquivada}
                      senha={() => linkDeSenha(m)}
                      remover={() => setConfirmar({ tipo: 'remover', m })}
                      tirarFoto={() => setConfirmar({ tipo: 'foto', m })}
                    />
                  ))}
                </AnimatePresence>
              </tbody>
            </table>
          </div>
          {termo && lista.length === 0 && (
            <Vazio
              titulo={`Ninguém com "${busca.trim()}"`}
              acao={
                <Botao variante="fantasma" tamanho="p" onClick={() => setBusca('')}>
                  Limpar a busca
                </Botao>
              }
            >
              A busca olha o nome, o e-mail e a matrícula.
            </Vazio>
          )}
        </>
      )}
      <Janela
        aberta={!!confirmar}
        aoFechar={() => setConfirmar(null)}
        titulo={confirmar?.tipo === 'remover' ? `Tirar ${confirmar.m.nome} da turma?` : `Tirar a foto de ${confirmar?.m.nome ?? ''}?`}
        descricao={
          confirmar?.tipo === 'remover'
            ? 'A pessoa sai da lista e não abre mais as atividades. As entregas e as notas dela continuam guardadas. Para voltar, ela entra de novo pelo código ou por um convite.'
            : 'A foto sai da conta do aluno em todas as turmas e no lugar aparecem as iniciais. O aluno pode enviar outra quando quiser.'
        }
        acoes={
          <>
            <Botao variante="fantasma" onClick={() => setConfirmar(null)}>
              Cancelar
            </Botao>
            <Botao variante="perigo" disabled={confirmando.andando} onClick={confirmado}>
              <TextoDaAcao estado={confirmando.estado} certo="Feito">
                {confirmar?.tipo === 'remover' ? 'Tirar da turma' : 'Tirar a foto'}
              </TextoDaAcao>
            </Botao>
          </>
        }
      >
        {confirmando.erro && <Erro texto={confirmando.erro} />}
      </Janela>
    </Secao>
  );
}

function LinhaDoAluno({ chamar, m, foto, arquivada, senha, remover, tirarFoto }: { chamar: ChamarTurma; m: Membro; foto: string | null; arquivada: boolean; senha: () => void; remover: () => void; tirarFoto: () => void }) {
  const [matricula, setMatricula] = useState(m.matricula ?? '');
  const [salvo, setSalvo] = useState(m.matricula ?? '');
  const [certo, setCerto] = useState(false);
  const [erro, setErro] = useState<string | null>(null);
  const avisar = useAvisos();
  const tempo = useRef<ReturnType<typeof setTimeout>>(undefined);
  useEffect(() => () => clearTimeout(tempo.current), []);
  const gravar = async (valor: string, antes: string, desfazendo = false) => {
    setErro(null);
    try {
      await chamar('POST', 'alunos/matricula', { conta: m.conta, matricula: valor });
      setSalvo(valor);
      setMatricula(valor);
      setCerto(true);
      clearTimeout(tempo.current);
      tempo.current = setTimeout(() => setCerto(false), 1400);
      if (!desfazendo)
        avisar({
          texto: valor ? `Matrícula de ${primeiroNome(m.nome)} salva` : `Matrícula de ${primeiroNome(m.nome)} apagada`,
          tipo: 'certo',
          desfazer: () => void gravar(antes, valor, true),
        });
    } catch (e) {
      setErro((e as Error).message);
    }
  };
  const salvar = () => {
    const valor = matricula.trim();
    if (valor === salvo) return;
    void gravar(valor, salvo);
  };
  return (
    <motion.tr layout="position" initial={{ opacity: 0, y: 4 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0, transition: { duration: 0.12 } }} transition={{ duration: 0.2, ease: MOLA }}>
      <td>
        <span className="tm-pessoa">
          <Pessoa nome={m.nome} chave={m.conta} foto={foto} tamanho={32} />
          <span className="tm-pessoa-texto">
            <strong>{m.nome}</strong>
            <span>{m.email}</span>
          </span>
        </span>
      </td>
      <td>
        <Campo
          className="tm-matricula tm-mono"
          value={matricula}
          onChange={(e) => {
            setMatricula(e.target.value);
            setErro(null);
          }}
          onBlur={salvar}
          onKeyDown={(e) => {
            if (e.key === 'Enter') (e.currentTarget as HTMLInputElement).blur();
            if (e.key === 'Escape') {
              setMatricula(salvo);
              setErro(null);
            }
          }}
          placeholder="Sem matrícula"
          maxLength={40}
          aria-label={`Matrícula de ${m.nome}`}
          erro={erro}
          certo={certo}
          disabled={arquivada}
        />
      </td>
      <td className="pn-texto-2">{m.visto ? quando(m.visto) : 'Ainda não entrou'}</td>
      <td className="tm-acoes-linha">
        <MenuRaiz>
          <Dica texto="Mais ações">
            <MenuGatilho asChild>
              <Botao variante="fantasma" className="bt-icone" aria-label={`Ações de ${m.nome}`} icone={<MoreHorizontal size={16} />} />
            </MenuGatilho>
          </Dica>
          <MenuConteudo alinhar="end">
            <MenuItem icone={<KeyRound size={14} />} aoEscolher={senha}>
              Link de senha nova
            </MenuItem>
            {foto && (
              <MenuItem icone={<ImageOff size={14} />} aoEscolher={tirarFoto}>
                Tirar a foto
              </MenuItem>
            )}
            {!arquivada && (
              <>
                <MenuSeparador />
                <MenuItem perigo icone={<UserMinus size={14} />} aoEscolher={remover}>
                  Tirar da turma
                </MenuItem>
              </>
            )}
          </MenuConteudo>
        </MenuRaiz>
      </td>
    </motion.tr>
  );
}

const SITUACAO: Record<Importacao['pessoas'][number]['situacao'], string> = {
  convite: 'Convite criado',
  entrou: 'Já tinha conta e entrou',
  ja_estava: 'Já estava na turma',
};

function ImportarLista({ chamar, alunos, importou }: { chamar: ChamarTurma; alunos: Membro[]; importou: () => void }) {
  const [csv, setCsv] = useState('');
  const [arquivo, setArquivo] = useState('');
  const [r, setR] = useState<Importacao | null>(null);
  const servidor = useServidor();
  const [porEmail, setPorEmail] = useState(true);
  const entrada = useRef<HTMLInputElement>(null);
  const { estado, erro, setErro, enviar } = useEnvio();
  const avisar = useAvisos();
  const ler = (f: File | undefined) => {
    if (!f) return;
    if (f.size > 1_000_000) {
      setErro('A planilha passa de 1 MB. Exporte só as colunas de nome, e-mail e matrícula.');
      return;
    }
    f.text().then((texto) => {
      setCsv(texto);
      setArquivo(f.name);
      setErro('');
    });
  };
  const convites = r?.pessoas.filter((p) => p.link) ?? [];
  const todos = convites.map((p) => `${p.nome}\t${p.email}\t${p.link}`).join('\n');
  const linhas = csv.trim() ? csv.trim().split('\n').length : 0;
  return (
    <motion.div className="tm-secao" initial={{ opacity: 0, height: 0 }} animate={{ opacity: 1, height: 'auto' }} exit={{ opacity: 0, height: 0 }} transition={{ duration: 0.26, ease: MOLA }}>
      <div className="tm-secao-dentro tm-importar">
        <AnimatePresence mode="wait" initial={false}>
          {!r ? (
            <motion.form
              key="form"
              className="tm-pilha"
              exit={{ opacity: 0, y: -6 }}
              onSubmit={enviar(async () => {
                const feito = await chamar<Importacao>('POST', 'alunos/importar', { csv, enviar: !!servidor?.email && porEmail });
                setR(feito);
                avisar({ texto: `${feito.pessoas.length} ${feito.pessoas.length === 1 ? 'pessoa importada' : 'pessoas importadas'}`, tipo: 'certo' });
                importou();
              })}
            >
              <h3 className="tm-h3">Lista da secretaria</h3>
              <p className="pn-texto-2 tm-explica">
                Cole a lista ou escolha o CSV exportado da secretaria, com nome, e-mail e matrícula (a matrícula é opcional), separados por vírgula ou ponto e vírgula. A primeira linha pode ser o cabeçalho. Até 500 linhas.
              </p>
              <AreaDeTexto
                className="tm-csv tm-mono"
                rotulo={arquivo ? `Do arquivo ${arquivo}` : 'Lista'}
                value={csv}
                onChange={(e) => {
                  setCsv(e.target.value);
                  setArquivo('');
                }}
                placeholder={'nome;email;matricula\nAna Lima;ana.lima@aluno.uerj.br;202310045\nBruno Rocha;bruno.rocha@aluno.uerj.br;202310112'}
                linhas={6}
                spellCheck={false}
                ajuda={linhas > 0 ? `${linhas} ${linhas === 1 ? 'linha' : 'linhas'}` : undefined}
              />
              {servidor?.email && (
                <Chave ligada={porEmail} aoMudar={setPorEmail}>
                  Mandar por e-mail o convite de quem não tem conta e o aviso de quem já tinha e entrou
                </Chave>
              )}
              <Erro texto={erro} />
              <div className="tm-linha">
                <Botao type="submit" variante="primario" disabled={estado === 'andando' || !csv.trim()}>
                  <TextoDaAcao estado={estado} certo="Importada">
                    Importar
                  </TextoDaAcao>
                </Botao>
                <Botao icone={<FileUp size={14} />} onClick={() => entrada.current?.click()}>
                  Escolher CSV
                </Botao>
                <input
                  ref={entrada}
                  type="file"
                  accept=".csv,.txt,text/csv,text/plain"
                  hidden
                  onChange={(e) => {
                    ler(e.target.files?.[0]);
                    e.target.value = '';
                  }}
                />
              </div>
            </motion.form>
          ) : (
            <motion.div key="resultado" initial={{ opacity: 0, y: 8 }} animate={{ opacity: 1, y: 0 }} transition={{ duration: 0.24, ease: MOLA }}>
              <p className="tm-resumo">
                <strong>
                  <Numero valor={r.pessoas.length} />
                </strong>{' '}
                {r.pessoas.length === 1 ? 'pessoa importada' : 'pessoas importadas'}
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
                      {r.pessoas.map((p, i) => (
                        <motion.tr key={p.linha} initial={{ opacity: 0, x: -6 }} animate={{ opacity: 1, x: 0 }} transition={{ delay: Math.min(i, 12) * 0.025, duration: 0.2 }}>
                          <td className="pn-texto-3">{p.linha}</td>
                          <td>
                            <span className="tm-pessoa-texto">
                              <strong>{p.nome}</strong>
                              <span>{p.email}</span>
                            </span>
                          </td>
                          <td>
                            {SITUACAO[p.situacao]}
                            {p.enviado ? ', e-mail mandado' : ''}
                          </td>
                          <td className="tm-acoes-linha">{p.link && <BotaoCopiar texto={p.link} rotulo="Copiar convite" />}</td>
                        </motion.tr>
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
                {convites.length > 0 && <BotaoCopiar texto={todos} rotulo="Copiar todos os convites" primario aviso={`${convites.length} convites copiados`} />}
                <Botao
                  onClick={() => {
                    setR(null);
                    setCsv('');
                    setArquivo('');
                  }}
                >
                  Importar outra lista
                </Botao>
              </div>
              {convites.length > 0 && <p className="tm-dica">Os convites copiados vêm um por linha, com nome, e-mail e link separados por tabulação, prontos para colar numa planilha ou numa mala direta.</p>}
            </motion.div>
          )}
        </AnimatePresence>
        <FotosPelaMatricula chamar={chamar} alunos={alunos} importou={importou} />
      </div>
    </motion.div>
  );
}

interface AndamentoDasFotos {
  total: number;
  feitos: number;
  entraram: string[];
  semMatricula: string[];
  falhas: { arquivo: string; erro: string }[];
}

/** Várias fotos de uma vez, com o nome do arquivo igual à matrícula
 *  (2026021001.jpg). Cada uma é recortada no centro em 512 por 512. */
function FotosPelaMatricula({ chamar, alunos, importou }: { chamar: ChamarTurma; alunos: Membro[]; importou: () => void }) {
  const [andamento, setAndamento] = useState<AndamentoDasFotos | null>(null);
  const [sobre, setSobre] = useState(false);
  const entrada = useRef<HTMLInputElement>(null);
  const avisar = useAvisos();
  const comMatricula = alunos.filter((a) => a.matricula?.trim()).length;
  const indo = !!andamento && andamento.feitos < andamento.total;
  const importar = async (lista: File[]) => {
    const arquivos = lista.filter((f) => f.type.startsWith('image/') || /\.(png|jpe?g|webp|svg)$/i.test(f.name));
    if (!arquivos.length) {
      avisar({ texto: 'Nenhuma imagem entre os arquivos. Use PNG, JPEG, WebP ou SVG.', tipo: 'erro' });
      return;
    }
    const porMatricula = new Map(alunos.filter((a) => a.matricula?.trim()).map((a) => [a.matricula!.trim().toLowerCase(), a]));
    const a: AndamentoDasFotos = { total: arquivos.length, feitos: 0, entraram: [], semMatricula: [], falhas: [] };
    setAndamento({ ...a });
    for (const f of arquivos) {
      const matricula = f.name.replace(/\.[^.]+$/, '').trim().toLowerCase();
      const aluno = porMatricula.get(matricula);
      if (!aluno) a.semMatricula.push(f.name);
      else {
        try {
          const img = await lerImagem(f);
          const quadro = enquadrar(img, 512, 512, { x: 0, y: 0, zoom: 1 }, '#ffffff');
          const { dados } = await paraEnviar(quadro, 'image/jpeg', 0.88);
          await chamar('POST', 'alunos/foto', { conta: aluno.conta, dados });
          a.entraram.push(aluno.nome);
        } catch (e) {
          a.falhas.push({ arquivo: f.name, erro: (e as Error).message });
        }
      }
      a.feitos++;
      setAndamento({ ...a, entraram: [...a.entraram], semMatricula: [...a.semMatricula], falhas: [...a.falhas] });
    }
    if (a.entraram.length) importou();
    avisar({
      texto: a.entraram.length ? `${a.entraram.length} ${a.entraram.length === 1 ? 'foto entrou' : 'fotos entraram'}` : 'Nenhuma foto bateu com uma matrícula',
      tipo: a.entraram.length ? 'certo' : 'erro',
    });
  };
  return (
    <div
      className={`tm-fotos-lote ${sobre ? 'sobre' : ''}`}
      onDragOver={(e) => {
        e.preventDefault();
        setSobre(true);
      }}
      onDragLeave={() => setSobre(false)}
      onDrop={(e) => {
        e.preventDefault();
        setSobre(false);
        if (!indo) void importar([...e.dataTransfer.files]);
      }}
    >
      <div className="tm-fotos-lote-cabeca">
        <div>
          <h3 className="tm-h3">Fotos pela matrícula</h3>
          <p className="pn-texto-2 tm-explica">
            Escolha várias fotos de uma vez, cada uma com o nome igual à matrícula do aluno, como <span className="tm-mono">2026021001.jpg</span>. Cada foto é recortada no centro, em quadrado. {comMatricula === alunos.length ? 'Todos os alunos têm matrícula.' : `${comMatricula} de ${alunos.length} alunos têm matrícula.`}
          </p>
        </div>
        <Botao icone={<Images size={14} />} disabled={indo || comMatricula === 0} onClick={() => entrada.current?.click()}>
          Importar fotos
        </Botao>
        <input
          ref={entrada}
          type="file"
          accept=".png,.jpg,.jpeg,.webp,.svg,image/png,image/jpeg,image/webp,image/svg+xml"
          multiple
          hidden
          onChange={(e) => {
            const fs = [...(e.target.files ?? [])];
            e.target.value = '';
            void importar(fs);
          }}
        />
      </div>
      <AnimatePresence initial={false}>
        {andamento && (
          <motion.div className="tm-fotos-resumo" initial={{ opacity: 0, height: 0 }} animate={{ opacity: 1, height: 'auto' }} exit={{ opacity: 0, height: 0 }} transition={{ duration: 0.22, ease: MOLA }}>
            <div className="tm-fotos-barra">
              <Progresso
                rotulo="Fotos enviadas"
                maximo={andamento.total}
                pedacos={[
                  { valor: andamento.entraram.length, tom: 'verde', rotulo: 'Entraram' },
                  { valor: andamento.semMatricula.length + andamento.falhas.length, tom: 'aviso', rotulo: 'Não entraram' },
                ]}
              />
              <span className="pn-texto-3" aria-live="polite">
                {indo ? `Enviando ${andamento.feitos + 1} de ${andamento.total}` : `${andamento.total} ${andamento.total === 1 ? 'arquivo' : 'arquivos'}`}
              </span>
            </div>
            <p className="tm-resumo">
              <strong>
                <Numero valor={andamento.entraram.length} />
              </strong>{' '}
              {andamento.entraram.length === 1 ? 'foto entrou' : 'fotos entraram'}
              {andamento.semMatricula.length > 0 && `, ${andamento.semMatricula.length} sem matrícula que bata`}
              {andamento.falhas.length > 0 && `, ${andamento.falhas.length} com erro`}.
            </p>
            {andamento.semMatricula.length > 0 && (
              <div className="tm-fotos-sobra">
                <span className="pn-texto-3">Não bateram com matrícula nenhuma:</span>
                <ul>
                  {andamento.semMatricula.map((n) => (
                    <motion.li key={n} className="tm-mono" initial={{ opacity: 0 }} animate={{ opacity: 1 }}>
                      {n}
                    </motion.li>
                  ))}
                </ul>
              </div>
            )}
            {andamento.falhas.length > 0 && (
              <ul className="tm-erros-lista">
                {andamento.falhas.map((f) => (
                  <li key={f.arquivo}>
                    <span className="tm-mono">{f.arquivo}</span> {f.erro}
                  </li>
                ))}
              </ul>
            )}
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  );
}

export function Professores({ id, professores, arquivada, recarregar, fotos }: { id: string; professores: Membro[]; arquivada: boolean; recarregar: () => void; fotos?: Record<string, string> }) {
  const [link, setLink] = useState<{ link: string; expira: number; enviado?: boolean } | null>(null);
  const [email, setEmail] = useState('');
  const servidor = useServidor();
  const { estado, erro, enviar } = useEnvio();
  const avisar = useAvisos();
  return (
    <Secao
      titulo="Professores"
      texto="Todos os professores da turma veem e mudam tudo nesta página. Para chamar mais um, gere um convite: ele entra como professor desta turma, com conta nova ou com a que já tem."
      acao={
        !arquivada && (
          <form
            className="tm-convidar"
            onSubmit={enviar(async () => {
              const l = await conta<{ link: string; expira: number; enviado?: boolean }>('POST', `turmas/${id}/convite-professor`, servidor?.email && email.trim() ? { email } : {});
              setLink(l);
              setEmail('');
              avisar({ texto: l.enviado ? 'Convite de professor mandado por e-mail' : 'Convite de professor pronto', tipo: 'certo' });
              recarregar();
            })}
          >
            {servidor?.email && <Campo type="email" value={email} onChange={(e) => setEmail(e.target.value)} placeholder="E-mail do professor (opcional)" aria-label="E-mail do professor convidado" inputMode="email" />}
            <Botao type="submit" tamanho="p" icone={estado === 'parado' || estado === 'erro' ? <UserPlus size={14} /> : undefined} disabled={estado === 'andando'}>
              <TextoDaAcao estado={estado} certo="Convite pronto">
                Convidar professor
              </TextoDaAcao>
            </Botao>
          </form>
        )
      }
    >
      <Erro texto={erro} />
      <AnimatePresence>
        {link && (
          <motion.div key={link.link} className="tm-link" initial={{ opacity: 0, y: -6, scale: 0.98 }} animate={{ opacity: 1, y: 0, scale: 1 }} exit={{ opacity: 0 }} transition={{ type: 'spring', stiffness: 420, damping: 32 }}>
            <code>{link.link}</code>
            <BotaoCopiar texto={link.link} primario />
            <p className="pn-texto-3">
              Vale uma vez, até {data(link.expira)}. Quem abrir entra como professor desta turma.{link.enviado ? ' O convite também foi por e-mail.' : ''}
            </p>
          </motion.div>
        )}
      </AnimatePresence>
      <ul className="tm-nomes">
        {professores.map((p, i) => (
          <motion.li key={p.conta} initial={{ opacity: 0, x: -6 }} animate={{ opacity: 1, x: 0 }} transition={{ delay: i * 0.04, duration: 0.22 }}>
            <Pessoa nome={p.nome} chave={p.conta} foto={fotos?.[p.conta]} tamanho={30} />
            <strong>{p.nome}</strong>
            <span>{p.email}</span>
          </motion.li>
        ))}
      </ul>
    </Secao>
  );
}

export function ChavesDoApp({ id, chaves, recarregar }: { id: string; chaves: ChaveDoApp[]; recarregar: () => void }) {
  const [nova, setNova] = useState<{ chave: string; endereco: string } | null>(null);
  const [apagando, setApagando] = useState<string | null>(null);
  const { estado, erro, enviar } = useEnvio();
  const apagar = useAcao();
  const avisar = useAvisos();
  return (
    <Secao
      titulo="Chave do app"
      texto="Liga o app do Gandr no seu computador a esta turma, para montar listas e provas e ver o painel de lá. A chave aparece uma vez só; guarde no app e apague aqui se perder o computador."
      acao={
        <form
          onSubmit={enviar(async () => {
            setNova(await conta('POST', `turmas/${id}/chave-app`, {}));
            recarregar();
          })}
        >
          <Botao type="submit" tamanho="p" icone={estado === 'parado' || estado === 'erro' ? <KeyRound size={14} /> : undefined} disabled={estado === 'andando'}>
            <TextoDaAcao estado={estado} certo="Chave pronta">
              Gerar chave
            </TextoDaAcao>
          </Botao>
        </form>
      }
    >
      <Erro texto={erro} />
      <AnimatePresence>
        {nova && (
          <motion.div key={nova.chave} className="tm-link" initial={{ opacity: 0, y: -6, scale: 0.98 }} animate={{ opacity: 1, y: 0, scale: 1 }} exit={{ opacity: 0 }} transition={{ type: 'spring', stiffness: 420, damping: 32 }}>
            <code>{nova.chave}</code>
            <div className="tm-linha">
              <BotaoCopiar texto={nova.chave} primario aviso="Chave copiada" />
              <Botao variante="fantasma" tamanho="p" onClick={() => setNova(null)}>
                Já guardei
              </Botao>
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
        <div className="pn-tabela-rolagem">
          <table className="tm-tabela">
            <thead>
              <tr>
                <th>Chave</th>
                <th>Criada</th>
                <th aria-label="Ações" />
              </tr>
            </thead>
            <tbody>
              <AnimatePresence initial={false}>
                {chaves.map((c) => (
                  <motion.tr key={c.id} layout="position" initial={{ opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0 }}>
                    <td className="tm-mono">{c.id}...</td>
                    <td>{dataHora(c.criada)}</td>
                    <td className="tm-acoes-linha">
                      <Botao variante="fantasma" tamanho="p" icone={<Trash2 size={14} />} onClick={() => setApagando(c.id)}>
                        Apagar
                      </Botao>
                    </td>
                  </motion.tr>
                ))}
              </AnimatePresence>
            </tbody>
          </table>
        </div>
      )}
      <Janela
        aberta={!!apagando}
        aoFechar={() => setApagando(null)}
        titulo="Apagar a chave?"
        descricao={
          <>
            O app que usa a chave <span className="tm-mono">{apagando}...</span> perde o acesso a esta turma na hora. Para ligar de novo, gere outra chave.
          </>
        }
        acoes={
          <>
            <Botao variante="fantasma" onClick={() => setApagando(null)}>
              Cancelar
            </Botao>
            <Botao
              variante="perigo"
              disabled={apagar.andando}
              onClick={() =>
                void apagar.rodar(async () => {
                  await conta('POST', `turmas/${id}/chave-app/apagar`, { id: apagando });
                  avisar({ texto: 'Chave apagada', tipo: 'certo' });
                  setApagando(null);
                  recarregar();
                })
              }
            >
              <TextoDaAcao estado={apagar.estado} certo="Apagada">
                Apagar a chave
              </TextoDaAcao>
            </Botao>
          </>
        }
      >
        {apagar.erro && <Erro texto={apagar.erro} />}
      </Janela>
    </Secao>
  );
}

export function DadosDaTurma({ t, recarregar, voltar }: { t: DetalhesDaTurma; recarregar: () => void; voltar: () => void }) {
  const [titulo, setTitulo] = useState(t.titulo);
  const [disciplina, setDisciplina] = useState(t.disciplina ?? '');
  const [periodo, setPeriodo] = useState(t.periodo ?? '');
  const [confirmar, setConfirmar] = useState(false);
  const { estado, erro, enviar } = useEnvio();
  const arquivar = useEnvio();
  const avisar = useAvisos();
  const mudou = titulo !== t.titulo || disciplina !== (t.disciplina ?? '') || periodo !== (t.periodo ?? '');
  const trocarArquivo = arquivar.enviar(async () => {
    await conta('POST', `turmas/${t.id}/arquivar`, { arquivada: !t.arquivada });
    setConfirmar(false);
    avisar({ texto: t.arquivada ? 'Turma desarquivada' : 'Turma arquivada', tipo: 'certo' });
    if (t.arquivada) recarregar();
    else voltar();
  });
  return (
    <Secao titulo="Dados da turma">
      <form
        className="tm-grade-form"
        onSubmit={enviar(async () => {
          await conta('POST', `turmas/${t.id}/dados`, { titulo, disciplina, periodo });
          avisar({ texto: 'Dados da turma salvos', tipo: 'certo' });
          recarregar();
        })}
      >
        <div className="tm-largo">
          <Campo larga rotulo="Nome da turma" value={titulo} onChange={(e) => setTitulo(e.target.value)} maxLength={120} contador required />
        </div>
        <Campo rotulo="Disciplina" value={disciplina} onChange={(e) => setDisciplina(e.target.value)} maxLength={120} />
        <Campo rotulo="Período" value={periodo} onChange={(e) => setPeriodo(e.target.value)} maxLength={40} />
        <div className="tm-largo">
          <Erro texto={erro} />
          <div className="tm-linha">
            <Botao type="submit" variante={mudou ? 'primario' : 'secundario'} disabled={estado === 'andando' || (!mudou && estado === 'parado')}>
              <TextoDaAcao estado={estado} certo="Salvo">
                Salvar
              </TextoDaAcao>
            </Botao>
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
        {t.arquivada ? (
          <Botao icone={<ArchiveRestore size={14} />} disabled={arquivar.indo} onClick={() => void trocarArquivo()}>
            <TextoDaAcao estado={arquivar.estado} certo="Desarquivada">
              Desarquivar
            </TextoDaAcao>
          </Botao>
        ) : (
          <Botao icone={<Archive size={14} />} onClick={() => setConfirmar(true)}>
            Arquivar
          </Botao>
        )}
      </div>
      <Erro texto={t.arquivada ? arquivar.erro : ''} />
      <Janela
        aberta={confirmar}
        aoFechar={() => setConfirmar(false)}
        titulo={`Arquivar ${t.titulo}?`}
        descricao="O código e as chaves do app param e ninguém mais entra. Alunos, matrículas e notas continuam guardados, e dá para desarquivar depois."
        acoes={
          <>
            <Botao variante="fantasma" onClick={() => setConfirmar(false)}>
              Cancelar
            </Botao>
            <Botao variante="perigo" disabled={arquivar.indo} onClick={() => void trocarArquivo()}>
              <TextoDaAcao estado={arquivar.estado} certo="Arquivada">
                Arquivar agora
              </TextoDaAcao>
            </Botao>
          </>
        }
      >
        {arquivar.erro && <Erro texto={arquivar.erro} />}
      </Janela>
    </Secao>
  );
}
