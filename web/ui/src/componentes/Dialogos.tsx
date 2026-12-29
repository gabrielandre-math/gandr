// Todas as janelas do editor sobre Radix Dialog. As animações de entrada e
// saída ficam no CSS ([data-state]); o Radix espera a saída terminar.
import { useEffect, useMemo, useRef, useState, type ReactNode, lazy, Suspense } from 'react';
import * as D from '@radix-ui/react-dialog';
import * as A from '@radix-ui/react-alert-dialog';
import * as Slider from '@radix-ui/react-slider';
import * as Radio from '@radix-ui/react-radio-group';
import { motion, AnimatePresence } from 'motion/react';
import { Smile, X, Copy, Check, FolderOpen, Trash2, Palette, SquareCode, Braces, Keyboard, MessageCircleQuestion, ArrowUp, ArrowDown, Plus, Download, Undo2 } from 'lucide-react';
import { useEstado, definir, ler, type Dialogo, type ProvedorIa, type ContasIa, type TimbreDigitacao, type Diagnostico } from '../estado';
import * as c from '../controle';
import { nomeDeArquivo } from '../util';
import { comparar, contar, ladoALado, type LinhaLado } from '../diferenca';
import type { Versao } from '../historico';
import { AreaDeTexto, Botao, BotaoIcone, Campo, CampoSenha, Escolha, Interruptor } from './ui';
import { ComCodigo, LinkLinha } from '../paineis/comum';
import { useTelefone } from '../telefone';
import { DialogoProblema } from './Problema';
import { NIVEIS_IA, guardarChave, apagarChave, buscarModelos, garantirModelo, provedorPronto, esforcosDoModelo, esforcoAtual, mudarModelo, mudarEsforco, opcoesDeModelo, ROTULO_ESFORCO, entrarChatGpt, cancelarEntrada, sairChatGpt, abrirUsoDoChatGpt, conferirClaudeCode, desconectarDoGandr } from '../ia';
import { NATIVO, desligarNavegadores, quantosNavegadores } from '../nativo';
import { usePonte } from '../ponte';
import { marcaDoProvedor } from '../marcas/ia';
import { PlanoNoApp } from './PlanoNoApp';
import { tocarAmostra, TIMBRES } from '../editor/digitacao';

/** Guarda o último valor não nulo para a janela continuar desenhada enquanto fecha. */
function useUltimo<T>(v: T | null | undefined): T | null {
  const r = useRef<T | null>(null);
  if (v) r.current = v;
  return r.current;
}

const fechar = () => definir({ dialogo: null });

export function Janela({ aberta, aoFechar, titulo, descricao, largura = 'm', id, children }: { aberta: boolean; aoFechar: () => void; titulo: string; descricao?: ReactNode; largura?: 'p' | 'm' | 'g' | 'xg'; id?: string; children: ReactNode }) {
  return (
    <D.Root open={aberta} onOpenChange={(v) => !v && aoFechar()}>
      <D.Portal>
        <D.Overlay className="fundo-janela" />
        <D.Content className={`janela janela-${largura}`} id={id}
          // sem um campo com foco próprio, o foco fica na janela: no botão Fechar ele abriria
          // a dica dele, e o primeiro Esc fecharia só a dica
          onOpenAutoFocus={(e) => {
            e.preventDefault();
            (e.currentTarget as HTMLElement).focus();
          }}
        >
          <header className="cabeca-janela">
            <D.Title className="titulo-janela">{titulo}</D.Title>
            <D.Close asChild>
              <BotaoIcone rotulo="Fechar" tamanho="p" icone={<X size={16} />} />
            </D.Close>
          </header>
          {descricao ? <D.Description className="nota descricao-janela">{descricao}</D.Description> : <D.Description className="so-leitor">{titulo}</D.Description>}
          {children}
        </D.Content>
      </D.Portal>
    </D.Root>
  );
}

// ----- nome -------------------------------------------------------------------------------

function DialogoNome() {
  const atual = useEstado((s) => (s.dialogo?.tipo === 'nome' ? s.dialogo : null));
  const d = useUltimo(atual) as Extract<Dialogo, { tipo: 'nome' }> | null;
  const [valor, setValor] = useState('');
  const [erro, setErro] = useState('');
  useEffect(() => {
    if (atual) {
      setValor(atual.valor);
      setErro('');
    }
  }, [atual]);
  if (!d) return null;
  const confirmar = (e: React.FormEvent) => {
    e.preventDefault();
    const t = valor.trim();
    if (!t) return setErro('Digite um nome.');
    if (d.validar) {
      const v = d.validar(t);
      if (v.erro) return setErro(v.erro);
      d.resolver(v.nome ?? t);
    } else d.resolver(t);
  };
  return (
    <Janela aberta={!!atual} aoFechar={() => d.resolver(null)} titulo={d.titulo} largura="p" id="dialogoNome">
      <form onSubmit={confirmar} className="form-janela">
        <Campo
          id="campoNome"
          rotulo={d.rotulo}
          erro={erro || null}
          value={valor}
          maxLength={160}
          autoComplete="off"
          spellCheck={false}
          autoFocus
          onFocus={(e) => {
            const v = e.currentTarget.value;
            const ponto = v.lastIndexOf('.');
            e.currentTarget.setSelectionRange(0, ponto > 0 ? ponto : v.length);
          }}
          onChange={(e) => {
            setValor(e.target.value);
            setErro('');
          }}
        />
        <footer className="acoes-janela">
          <Botao variante="fantasma" onClick={() => d.resolver(null)}>Cancelar</Botao>
          <Botao variante="primario" type="submit" id="okNome">{d.botao}</Botao>
        </footer>
      </form>
    </Janela>
  );
}

// ----- confirmar --------------------------------------------------------------------------

function DialogoConfirmar() {
  const atual = useEstado((s) => s.confirmacao);
  const d = useUltimo(atual);
  if (!d) return null;
  const responder = (sim: boolean) => {
    definir({ confirmacao: null });
    d.resolver(sim);
  };
  return (
    <A.Root open={!!atual} onOpenChange={(v) => !v && responder(false)}>
      <A.Portal>
        <A.Overlay className="fundo-janela" />
        <A.Content className="janela janela-p janela-alerta">
          <A.Title className="titulo-janela">{d.titulo}</A.Title>
          <A.Description className="texto-alerta">{d.texto}</A.Description>
          <footer className="acoes-janela">
            <A.Cancel asChild>
              <Botao variante="fantasma">{d.cancelar || 'Cancelar'}</Botao>
            </A.Cancel>
            <A.Action asChild>
              <Botao variante={d.perigo ? 'perigo' : 'primario'} onClick={() => responder(true)}>{d.botao}</Botao>
            </A.Action>
          </footer>
        </A.Content>
      </A.Portal>
    </A.Root>
  );
}

const EscolherMascote = lazy(() => import('../explicar/mascotes/Preferencia'));

// ----- projetos ---------------------------------------------------------------------------

function DialogoProjetos() {
  const aberta = useEstado((s) => s.dialogo?.tipo === 'projetos');
  const nome = useEstado((s) => s.projetoNome);
  const emExercicio = useEstado((s) => s.emExercicio);
  const persistente = useEstado((s) => s.persistente);
  const [versao, setVersao] = useState(0);
  const lista = aberta || versao ? c.listarProjetos() : [];
  const atualId = c.idDoProjeto();
  return (
    <Janela aberta={aberta} aoFechar={fechar} titulo="Projetos guardados neste navegador" id="dialogoProjetos">
      {!lista.length ? (
        <p className="nota vazio-lista">Nenhum projeto guardado ainda.</p>
      ) : (
        <motion.ul id="listaProjetos" className="lista-projetos" layout>
          <AnimatePresence initial={false}>
            {lista.map((item: { id: string; nome: string; alterado?: number }, i: number) => {
              const atual = !emExercicio && item.id === atualId;
              return (
                <motion.li key={item.id} layout className={atual ? 'atual' : ''} initial={{ opacity: 0, y: 6 }} animate={{ opacity: 1, y: 0, transition: { delay: i * 0.03 } }} exit={{ opacity: 0, x: -20, transition: { duration: 0.18 } }}>
                  <button type="button" className="projeto-abrir" onClick={() => c.abrirProjeto(item.id)}>
                    <FolderOpen size={16} aria-hidden />
                    <span className="info">
                      <strong>{atual ? nome : item.nome}</strong>
                      <span>alterado {quandoFoi(item.alterado || Date.now(), false)}</span>
                    </span>
                    {atual && <span className="marca-atual">aberto</span>}
                  </button>
                  <BotaoIcone rotulo={`Apagar ${item.nome}`} tamanho="p" variante="fantasma" className="perigo" icone={<Trash2 size={14} />} onClick={async () => {
                    if (await c.apagarProjeto(item.id, item.nome)) setVersao((v) => v + 1);
                  }} />
                </motion.li>
              );
            })}
          </AnimatePresence>
        </motion.ul>
      )}
      {!c.noApp && (
        <p className="nota" id="ondeFicam">
          {persistente ? 'Os projetos ficam guardados só neste navegador.' : 'Os projetos ficam guardados só neste navegador, e ele pode apagar tudo se você passar muitos dias sem abrir o editor. Baixe uma cópia dos mais importantes.'}
        </p>
      )}
      <footer className="acoes-janela">
        {lista.length > 0 && <Botao variante="fantasma" id="btBaixarTudo" onClick={c.baixarTudo}>Baixar todos (.zip)</Botao>}
        <Botao variante="secundario" onClick={() => { fechar(); c.novoProjeto(); }}>Novo projeto</Botao>
      </footer>
    </Janela>
  );
}

// ----- compartilhar -----------------------------------------------------------------------

export function BotaoCopiar({ texto, mensagem, rotulo, id, variante = 'primario' }: { texto: string; mensagem: string; rotulo: string; id?: string; variante?: 'primario' | 'secundario' }) {
  const [feito, setFeito] = useState(false);
  useEffect(() => {
    if (!feito) return;
    const t = setTimeout(() => setFeito(false), 1600);
    return () => clearTimeout(t);
  }, [feito]);
  return (
    <Botao variante={variante} id={id} disabled={!texto} onClick={async () => { await c.copiarTexto(texto, mensagem); setFeito(true); }} icone={
      <AnimatePresence mode="wait" initial={false}>
        <motion.span key={feito ? 's' : 'n'} className="icone-troca" initial={{ scale: 0.4, opacity: 0 }} animate={{ scale: 1, opacity: 1 }} exit={{ scale: 0.4, opacity: 0 }} transition={{ duration: 0.14 }}>
          {feito ? <Check size={15} /> : <Copy size={15} />}
        </motion.span>
      </AnimatePresence>
    }>
      {feito ? 'Copiado' : rotulo}
    </Botao>
  );
}

function DialogoCompartilhar() {
  const aberta = useEstado((s) => s.dialogo?.tipo === 'compartilhar');
  const total = useEstado((s) => s.arquivos.length);
  const ativo = useEstado((s) => s.ativo);
  const [oQue, setOQue] = useState<'arquivo' | 'projeto'>('arquivo');
  const temEntrada = useEstado((s) => s.entrada.trim() !== '');
  const [comEntrada, setComEntrada] = useState(false);
  const [r, setR] = useState<{ link: string; nota: string } | null>(null);
  useEffect(() => {
    if (!aberta) return;
    let vivo = true;
    setR(null);
    c.gerarLink(oQue === 'arquivo', comEntrada)
      .then((x) => vivo && setR(x))
      .catch((e) => vivo && setR({ link: '', nota: `Não foi possível gerar o link: ${(e as Error).message}` }));
    return () => {
      vivo = false;
    };
  }, [aberta, oQue, comEntrada]);
  return (
    <Janela aberta={aberta} aoFechar={fechar} titulo="Compartilhar por link" id="dialogoCompartilhar" descricao="O código vai dentro do próprio link e não é enviado para nenhum servidor. Quem abrir o link recebe uma cópia.">
      <Radio.Root className="escolhas" value={oQue} onValueChange={(v) => setOQue(v as 'arquivo' | 'projeto')} aria-label="O que vai no link">
        <label className="escolha">
          <Radio.Item value="arquivo" className="radio"><Radio.Indicator className="radio-ponto" /></Radio.Item>
          <span>Só o arquivo aberto <span className="nota">{ativo}</span></span>
        </label>
        <label className="escolha">
          <Radio.Item value="projeto" className="radio"><Radio.Indicator className="radio-ponto" /></Radio.Item>
          <span>O projeto inteiro <span className="nota">{total === 1 ? '1 arquivo' : `${total} arquivos`}</span></span>
        </label>
      </Radio.Root>
      {temEntrada && (
        <Chave id="compartilharEntrada" marcado={comEntrada} aoMudar={setComEntrada}>
          Levar também o que está na Entrada
        </Chave>
      )}
      <div className={`caixa-link ${r ? '' : 'carregando'}`}>
        <Campo id="linkCompartilhado" rotulo="Link" className="pc-entrada-mono" readOnly spellCheck={false} value={r?.link ?? ''} onFocus={(e) => e.currentTarget.select()} />
      </div>
      <p id="tamanhoLink" className="nota">{r?.nota ?? 'Gerando o link...'}</p>
      <footer className="acoes-janela">
        {typeof navigator.share === 'function' && r?.link && (
          <Botao id="btEnviarLink" onClick={() => void navigator.share({ title: ativo, url: r.link }).catch(() => {})}>Enviar</Botao>
        )}
        <BotaoCopiar id="btCopiarLink" texto={r?.link ?? ''} mensagem="Link copiado." rotulo="Copiar link" />
      </footer>
    </Janela>
  );
}

// ----- tradução ---------------------------------------------------------------------------

const LINGUAGENS = [{ valor: 'python', rotulo: 'Python 3' }, { valor: 'javascript', rotulo: 'JavaScript' }, { valor: 'java', rotulo: 'Java 21' }];

function DialogoTraducao() {
  const aberta = useEstado((s) => s.dialogo?.tipo === 'traducao');
  const ativo = useEstado((s) => s.ativo);
  const [alvo, setAlvo] = useState('python');
  const [r, setR] = useState<{ codigo: string; nota: string; erros?: Diagnostico[] } | null>(null);
  useEffect(() => {
    if (!aberta) return;
    let vivo = true;
    setR(null);
    c.traduzirPara(alvo)
      .then((x) => vivo && setR(x))
      .catch((e) => vivo && setR({ codigo: '', nota: `Não foi possível traduzir: ${(e as Error).message}` }));
    return () => {
      vivo = false;
    };
  }, [aberta, alvo]);
  return (
    <Janela aberta={aberta} aoFechar={fechar} titulo={`${ativo} em outra linguagem`} largura="g" id="dialogoTraducao">
      <div className="linha-form">
        <span className="rotulo">Linguagem</span>
        <Escolha id="selTraducao" rotulo="Linguagem" valor={alvo} aoMudar={setAlvo} opcoes={LINGUAGENS} />
      </div>
      {r?.nota && <p id="notaTraducao" className="nota" aria-live="polite">{r.nota}</p>}
      {r?.erros?.length ? (
        <motion.ul className="erros-traducao" id="errosTraducao" initial={{ opacity: 0, y: 4 }} animate={{ opacity: 1, y: 0 }}>
          {r.erros.slice(0, 8).map((d, i) => (
            <li key={i} onClick={(e) => (e.target as HTMLElement).closest('button') && fechar()}>
              {d.linha ? <><LinkLinha linha={d.linha} coluna={d.coluna} arquivo={d.arquivo} />: </> : null}
              <ComCodigo texto={d.mensagem} />
            </li>
          ))}
        </motion.ul>
      ) : <div className="codigo-traduzido">
        <AnimatePresence mode="wait">
          {r ? (
            <motion.pre key={alvo + r.codigo.length} id="codigoTraduzido" initial={{ opacity: 0, y: 4 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0 }} transition={{ duration: 0.16 }}>
              {r.codigo || ' '}
            </motion.pre>
          ) : (
            <motion.div key="esqueleto" className="esqueleto-linhas" initial={{ opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0 }}>
              {[70, 45, 82, 30, 60, 52].map((w, i) => <i key={i} style={{ width: `${w}%` }} />)}
            </motion.div>
          )}
        </AnimatePresence>
      </div>}
      {!r?.erros?.length && (
        <footer className="acoes-janela">
          <BotaoCopiar id="btCopiarTraducao" texto={r?.codigo ?? ''} mensagem="Código copiado." rotulo="Copiar código" />
        </footer>
      )}
    </Janela>
  );
}

// ----- preferências -----------------------------------------------------------------------

const ROTULO_NIVEL: Record<string, string> = {
  completo: 'completo (sem restrição)',
  algoritmos1: 'algoritmos 1',
  algoritmos2: 'algoritmos 2',
  poo: 'POO',
  estruturas: 'estruturas de dados',
};

export function Chave({ id, marcado, aoMudar, children }: { id: string; marcado: boolean; aoMudar: (v: boolean) => void; children: ReactNode }) {
  return (
    <label className="linha-chave" htmlFor={id}>
      <span>{children}</span>
      <Interruptor id={id} ligado={marcado} aoMudar={aoMudar} />
    </label>
  );
}

// ----- ajuda da IA (dentro das preferências) ----------------------------------------------

/** A marca oficial do provedor, no tamanho pedido, sem fundo em volta. */
function Marca({ id, tamanho }: { id: string; tamanho: number }) {
  const html = useMemo(() => marcaDoProvedor(id), [id]);
  return <span className="marca-ia" data-provedor={id} style={{ width: tamanho, height: tamanho }} dangerouslySetInnerHTML={{ __html: html }} />;
}

const TITULO_DO_PLANO: Record<string, string> = { chatgpt: 'Plano do ChatGPT', 'claude-plano': 'Plano do Claude' };

/** A linha de estado de cada conta de plano e se ela já está pronta para uso. */
function estadoDoPlano(id: string, contas: ContasIa): { linha: string; pronto: boolean } {
  if (id === 'chatgpt') {
    const g = contas.chatgpt;
    if (contas.entrando) return { linha: 'Esperando o login no navegador', pronto: false };
    if (g?.conectado && g.plano) return { linha: g.email ? `Entrou como ${g.email}` : 'Conta conectada', pronto: true };
    if (g?.conectado) return { linha: 'Falta autorizar o uso do plano', pronto: false };
    return { linha: 'Login na página da OpenAI', pronto: false };
  }
  const cl = contas.claude;
  if (!cl) return { linha: 'Procurando o Claude Code neste computador', pronto: false };
  return { linha: cl.pronto ? 'Usa o Claude Code deste computador' : cl.nota, pronto: cl.pronto };
}

function Provedor({ x, escolhido, titulo, linha, pronto, tamanho, classe }: {
  x: ProvedorIa; escolhido: boolean; titulo: string; linha?: string; pronto?: boolean; tamanho: number; classe: string;
}) {
  return (
    <button type="button" role="radio" aria-checked={escolhido} className={`provedor ${classe}`} id={`provedor-${x.id}`}
      onClick={() => { if (!escolhido) c.mudarPreferencias({ iaProvedor: x.id, iaModelo: '', iaEndereco: '', iaEsforco: '' }); }}>
      <Marca id={x.id} tamanho={tamanho} />
      <span className="provedor-texto">
        <span className="provedor-nome">{titulo}</span>
        {linha && <span className="provedor-linha">{linha}</span>}
      </span>
      {pronto && <span className="provedor-pronto"><i aria-hidden />conectado</span>}
    </button>
  );
}

/** Quem usa as contas: no navegador, de onde elas vêm; no app, os navegadores que a pessoa permitiu. */
function LigacaoDoNavegador() {
  const [quantos, setQuantos] = useState(0);
  useEffect(() => {
    if (NATIVO) void quantosNavegadores().then((n) => setQuantos(n || 0), () => {});
  }, []);
  if (NATIVO && !quantos) return null;
  return (
    <div className="linha-conta linha-ligacao" id="ligacaoDoNavegador">
      <span>{NATIVO ? (quantos === 1 ? 'Um navegador pode usar estas contas.' : `${quantos} navegadores podem usar estas contas.`) : 'As contas vêm do Gandr aberto neste computador.'}</span>
      <Botao variante="fantasma" id="btIaDesligarNavegador" onClick={() => { if (NATIVO) void desligarNavegadores().then(() => setQuantos(0)); else void desconectarDoGandr(); }}>Desconectar</Botao>
    </div>
  );
}

/** Os provedores em três grupos: o plano primeiro (no app ou no navegador conectado a ele), depois o Ollama e, por último, as chaves de API. */
function EscolhaDoProvedor({ atual }: { atual: string }) {
  const provedores = useEstado((s) => s.iaProvedores);
  const contas = useEstado((s) => s.iaContas);
  const finais = useEstado((s) => s.iaFinais);
  const ligada = usePonte((s) => s.estado === 'ligada');
  const planos = provedores.filter((x) => x.conta && (NATIVO || ligada));
  const locais = provedores.filter((x) => x.local && !x.conta);
  const chaves = provedores.filter((x) => !x.local && !x.conta);
  useEffect(() => {
    if (planos.length > 0) void conferirClaudeCode();
  }, [planos.length]);
  return (
    <>
    {!NATIVO && !ligada && (
      <section className="grupo-provedores grupo-plano-no-app" aria-labelledby="tituloPlanoNoApp">
        <h4 id="tituloPlanoNoApp">Com o seu plano, sem chave</h4>
        <PlanoNoApp id="btPrefApp" />
      </section>
    )}
    <div className="escolha-provedor" role="radiogroup" aria-label="Provedor da IA" id="escolhaProvedor">
      {planos.length > 0 && (
        <section className="grupo-provedores" aria-labelledby="tituloPlanos">
          <h4 id="tituloPlanos">Com o seu plano, sem chave</h4>
          <p className="nota">O login é feito no site ou no programa da própria empresa, e o uso é descontado do plano que você já paga.</p>
          <div className="provedores-planos">
            {planos.map((x) => {
              const e = estadoDoPlano(x.id, contas);
              return <Provedor key={x.id} x={x} escolhido={atual === x.id} titulo={TITULO_DO_PLANO[x.id] || x.nome} linha={e.linha} pronto={e.pronto} tamanho={30} classe="provedor-plano" />;
            })}
          </div>
          <LigacaoDoNavegador />
        </section>
      )}
      {locais.length > 0 && (
        <section className="grupo-provedores" aria-labelledby="tituloLocal">
          <h4 id="tituloLocal">Neste computador</h4>
          {locais.map((x) => (
            <Provedor key={x.id} x={x} escolhido={atual === x.id} titulo={x.nome} linha="O código e a pergunta não saem do computador" tamanho={24} classe="provedor-local" />
          ))}
        </section>
      )}
      {chaves.length > 0 && (
        <section className="grupo-provedores" aria-labelledby="tituloChaves">
          <h4 id="tituloChaves">Com chave de API</h4>
          <p className="nota">Você cria a chave no site do provedor, e é ele que cobra pelo uso.</p>
          <div className="provedores-chave">
            {chaves.map((x) => (
              <Provedor key={x.id} x={x} escolhido={atual === x.id} titulo={x.id === 'compativel' ? 'Outro endereço' : x.nome} pronto={!!finais[x.id]} tamanho={18} classe="provedor-chave" />
            ))}
          </div>
        </section>
      )}
    </div>
    </>
  );
}

function ContaChatGpt() {
  const { chatgpt, entrando, nota } = useEstado((s) => s.iaContas);
  return (
    <div className="campo-pref" id="contaChatGpt">
      <span className="rotulo">Conta</span>
      {entrando ? (
        <div className="linha-conta">
          <span id="iaEsperandoNavegador">Esperando o login no navegador.</span>
          <Botao variante="fantasma" id="btIaCancelarEntrada" onClick={cancelarEntrada}>Cancelar</Botao>
        </div>
      ) : chatgpt?.conectado ? (
        <div className="linha-conta">
          <span id="iaContaChatGpt">Entrou como <strong>{chatgpt.email || 'a sua conta'}</strong></span>
          <Botao variante="fantasma" id="btIaUsoChatGpt" onClick={abrirUsoDoChatGpt}>Gerenciar uso</Botao>
          <Botao variante="fantasma" id="btIaSairChatGpt" onClick={() => void sairChatGpt()}>Sair</Botao>
        </div>
      ) : (
        <>
        <ol className="passos-conta">
          <li>Clique no botão para abrir a página da OpenAI no navegador.</li>
          <li>Escolha a conta e autorize o Gandr a usar o seu plano.</li>
          <li>Volte para o Gandr. A conta vai aparecer aqui.</li>
        </ol>
        <div className="linha-conta">
          <Botao variante="primario" id="btIaEntrarChatGpt" icone={<Marca id="chatgpt" tamanho={16} />} onClick={() => void entrarChatGpt(false)}>Continuar com o ChatGPT</Botao>
          {chatgpt?.email && <Botao variante="fantasma" id="btIaOutraConta" onClick={() => void entrarChatGpt(true)}>Entrar com outra conta</Botao>}
        </div>
        </>
      )}
      {nota && <p className="nota nota-erro" role="alert">{nota}</p>}
      <p className="nota">
        {chatgpt?.conectado && !chatgpt.plano
          ? 'O login funcionou, mas o uso do plano não foi autorizado. Saia, entre de novo e aceite o uso do plano.'
          : 'O login é feito no navegador e fica guardado no cofre de senhas do sistema. O uso conta no limite do seu plano do ChatGPT.'}
      </p>
    </div>
  );
}

function ContaClaudeCode() {
  const claude = useEstado((s) => s.iaContas.claude);
  return (
    <div className="campo-pref" id="contaClaudeCode">
      <span className="rotulo">Claude Code</span>
      <div className="linha-conta">
        <span id="iaEstadoClaudeCode">{claude ? claude.nota : 'Procurando o Claude Code neste computador.'}</span>
        <Botao variante="fantasma" id="btIaConferirClaude" disabled={!claude} onClick={() => void conferirClaudeCode()}>Procurar de novo</Botao>
      </div>
      <p className="nota">O Gandr usa o Claude Code com o login que você já fez nele, e não lê nem guarda esse login. O uso conta no limite do seu plano.</p>
      <p className="nota">A Anthropic não permite que outros programas tenham um botão de login do Claude. Faça o login pelo Claude Code: no terminal, rode <code>claude</code> e use <code>/login</code>.</p>
    </div>
  );
}

const OUTRO = '__outro__';

/** Modelo do provedor conectado e, quando o modelo aceita, o esforço de raciocínio. */
function CampoModelo() {
  const p = useEstado((s) => s.preferencias);
  const modelos = useEstado((s) => s.iaModelos);
  const [digitando, setDigitando] = useState(false);
  // a primeira busca é do editor: sem ninguém ter pedido, o Ollama fechado não é um erro
  const [pediu, setPediu] = useState(false);
  const local = useEstado((s) => !!s.iaProvedores.find((x) => x.id === p.iaProvedor)?.local);
  const lista = modelos.provedor === p.iaProvedor ? modelos.lista : [];
  const esforcos = esforcosDoModelo(p.iaProvedor, p.iaModelo);
  const manual = digitando || lista.length === 0;
  useEffect(() => {
    setDigitando(false);
    setPediu(false);
  }, [p.iaProvedor]);
  const erro = modelos.provedor === p.iaProvedor ? modelos.erro : '';
  return (
    <>
      <div className="campo-pref">
        <label htmlFor={manual ? 'prefIaModeloTexto' : 'prefIaModelo'} className="rotulo">Modelo</label>
        {!manual ? (
          <div className="linha-modelo">
            <Escolha id="prefIaModelo" rotulo="Modelo" valor={p.iaModelo}
              opcoes={[...opcoesDeModelo(lista, modelos.sugerido, p.iaModelo), { valor: OUTRO, rotulo: 'Outro modelo...' }]}
              aoMudar={(v) => (v === OUTRO ? setDigitando(true) : mudarModelo(v))} vazio="Escolha um modelo" />
            <Botao variante="fantasma" id="btIaBuscarModelos" disabled={modelos.buscando} onClick={() => { setPediu(true); void buscarModelos(); }}>
              {modelos.buscando ? 'Buscando...' : 'Atualizar lista'}
            </Botao>
          </div>
        ) : (
          <div className="linha-chave-nova">
            <Campo id="prefIaModeloTexto" className="pc-entrada-mono" spellCheck={false} autoComplete="off" autoFocus={digitando}
              placeholder={modelos.sugerido || 'nome do modelo'} value={p.iaModelo} onChange={(e) => mudarModelo(e.target.value)} />
            {lista.length > 0 ? (
              <Botao variante="secundario" id="btIaVoltarLista" onClick={() => setDigitando(false)}>Ver a lista</Botao>
            ) : (
              <Botao variante="secundario" id="btIaBuscarModelos" disabled={modelos.buscando} onClick={() => { setPediu(true); void garantirModeloOuLista(p.iaModelo); }}>
                {modelos.buscando ? 'Buscando...' : 'Buscar modelos'}
              </Botao>
            )}
          </div>
        )}
        {erro && (local && !pediu
          ? <p className="nota">Abra o Ollama neste computador e clique em Buscar modelos.</p>
          : <p className="nota nota-erro" role="alert">{erro}</p>)}
        {!manual && modelos.sugerido && <p className="nota">{lista.length === 1 ? 'O provedor aceita 1 modelo.' : `O provedor aceita ${lista.length} modelos.`} O recomendado responde bem e gasta pouco.</p>}
      </div>
      {esforcos && (
        <div className="campo-pref">
          <label htmlFor="prefIaEsforco" className="rotulo">Esforço do modelo</label>
          <div className="linha-modelo">
            <Escolha id="prefIaEsforco" rotulo="Esforço do modelo" valor={esforcoAtual()}
              opcoes={esforcos.opcoes.map((e) => ({ valor: e, rotulo: ROTULO_ESFORCO[e], nota: e === esforcos.padrao ? 'padrão' : undefined }))}
              aoMudar={mudarEsforco} />
          </div>
          <p className="nota">Com mais esforço, o modelo pensa mais antes de responder. A resposta demora mais e gasta mais do seu plano ou do seu saldo.</p>
        </div>
      )}
    </>
  );
}

async function garantirModeloOuLista(modelo: string) {
  if (modelo.trim()) await buscarModelos();
  else await garantirModelo();
}

function GrupoIa() {
  const p = useEstado((s) => s.preferencias);
  const prova = useEstado((s) => s.iaProva);
  const provedores = useEstado((s) => s.iaProvedores);
  const finais = useEstado((s) => s.iaFinais);
  const [chave, setChave] = useState('');
  const [erroChave, setErroChave] = useState('');
  const atual = provedores.find((x) => x.id === p.iaProvedor);
  useEffect(() => {
    setChave('');
    setErroChave('');
  }, [p.iaProvedor]);
  // provedor pronto: a lista de modelos vem sozinha e, sem modelo escolhido, fica o recomendado
  const pronto = useEstado((s) => provedorPronto(s));
  useEffect(() => {
    if (!p.iaLigada || prova || !pronto || !atual) return;
    if (ler().iaModelos.provedor === atual.id || ler().iaModelos.buscando) return;
    void (p.iaModelo.trim() ? buscarModelos() : garantirModelo());
  }, [p.iaLigada, prova, pronto, atual?.id]);
  if (prova) {
    return (
      <div className="grupo-pref">
        <p className="nota-pref" id="notaIaProva">O modo prova está ligado. A IA fica desligada até você fechar o app.</p>
      </div>
    );
  }
  const final = atual ? finais[atual.id] : null;
  const pedeEndereco = atual && (atual.id === 'ollama' || atual.id === 'compativel');
  return (
    <>
      <div className="grupo-pref grupo-chaves">
        <Chave id="prefIaLigada" marcado={p.iaLigada} aoMudar={(v) => c.mudarPreferencias({ iaLigada: v })}>
          Mostrar os botões da IA nos erros, nos exercícios e no código selecionado
        </Chave>
      </div>
      {p.iaLigada && atual && (
        <div className="grupo-pref" id="grupoIa">
          <EscolhaDoProvedor atual={atual.id} />
          <p className="nota-pref">
            {atual.descricao}
            {atual.onde_criar && <> {atual.chave ? 'Crie a chave em' : atual.conta ? 'Instale em' : 'Baixe em'} <code>{atual.onde_criar}</code>.</>}
          </p>
          {atual.id === 'chatgpt' && <ContaChatGpt />}
          {atual.id === 'claude-plano' && <ContaClaudeCode />}
          {pedeEndereco && (
            <div className="campo-pref">
              <label htmlFor="prefIaEndereco" className="rotulo">Endereço</label>
              <Campo id="prefIaEndereco" className="pc-entrada-mono" spellCheck={false} autoComplete="off"
                placeholder={atual.endereco || 'https://'} value={p.iaEndereco}
                onChange={(e) => c.mudarPreferencias({ iaEndereco: e.target.value })} />
              <p className="nota">O endereço precisa começar com https://, ou com http:// quando o serviço roda neste computador (127.0.0.1 ou localhost).</p>
            </div>
          )}
          {(atual.chave || atual.id === 'compativel') && !atual.conta && (
            <div className="campo-pref">
              <span className="rotulo">Chave</span>
              {final ? (
                <div className="linha-chave-guardada">
                  <span id="prefIaChaveFinal">Chave guardada, com final <code>{final}</code></span>
                  <Botao variante="fantasma" id="btIaApagarChave" onClick={() => void apagarChave(atual.id)}>Apagar</Botao>
                </div>
              ) : (
                <form className="linha-chave-nova" onSubmit={async (e) => {
                  e.preventDefault();
                  const erro = await guardarChave(atual.id, chave);
                  setErroChave(erro || '');
                  if (!erro) setChave('');
                }}>
                  <CampoSenha key={atual.id} id="prefIaChave" leitura={`Chave da ${atual.nome}`} valor={chave} mudar={setChave} autoComplete="off" opcional mono maximo={4096} />
                  <Botao variante="secundario" type="submit" id="btIaGuardarChave" disabled={!chave.trim()}>Guardar</Botao>
                </form>
              )}
              {erroChave && <p className="nota nota-erro" role="alert">{erroChave}</p>}
              <p className="nota">
                {NATIVO
                  ? 'A chave fica no cofre de senhas do sistema (Chaves do macOS, Gerenciador de Credenciais do Windows ou chaveiro do Linux) e não vai junto com o projeto.'
                  : 'No navegador, a chave vale só para esta aba e é apagada quando você recarrega a página.'}
              </p>
            </div>
          )}
          <CampoModelo />
          <div className="campo-pref">
            <span className="rotulo" id="rotuloNivelIa">Nível de ajuda</span>
            <Radio.Root className="escolhas" value={p.iaNivel} onValueChange={(v) => c.mudarPreferencias({ iaNivel: v as typeof p.iaNivel })} aria-labelledby="rotuloNivelIa">
              {NIVEIS_IA.map((n) => (
                <label className="escolha" key={n.valor}>
                  <Radio.Item value={n.valor} className="radio" id={`prefIaNivel-${n.valor}`}><Radio.Indicator className="radio-ponto" /></Radio.Item>
                  <span>{n.rotulo} <span className="nota">{n.nota}</span></span>
                </label>
              ))}
            </Radio.Root>
          </div>
          <p className="nota-pref" id="notaIaDestino">
            {atual.local
              ? 'O código e a pergunta vão só para o Ollama, que roda neste computador.'
              : atual.id === 'claude-plano'
                ? 'Antes do primeiro envio, o Gandr mostra o que vai ser enviado para a Anthropic pelo Claude Code.'
                : `Antes do primeiro envio, o Gandr mostra o que vai ser enviado para ${atual.nome}.`}
            {' '}No modo prova, a IA não aparece.
          </p>
        </div>
      )}
    </>
  );
}

/** As seções das Preferências, na ordem da coluna da esquerda. */
const SECOES_PREF = [
  { id: 'secaoAparencia', nome: 'Aparência', icone: <Palette size={15} /> },
  { id: 'secaoEditor', nome: 'Editor', icone: <SquareCode size={15} /> },
  { id: 'secaoMascote', nome: 'Mascote', icone: <Smile size={15} /> },
  { id: 'secaoTrechos', nome: 'Trechos de código', icone: <Braces size={15} /> },
  { id: 'secaoDigitar', nome: 'Digitação', icone: <Keyboard size={15} /> },
  { id: 'secaoIa', nome: 'Ajuda da IA', icone: <MessageCircleQuestion size={15} /> },
  ...(NATIVO ? [{ id: 'secaoVersao', nome: 'Atualizações', icone: <Download size={15} /> }] : []),
];

function Secao({ id, titulo, resumo, children }: { id: string; titulo: string; resumo: string; children: ReactNode }) {
  return (
    <section className="secao-pref" id={id} aria-labelledby={`${id}-titulo`}>
      <header className="cabeca-secao-pref">
        <h3 className="titulo-secao-pref" id={`${id}-titulo`}>{titulo}</h3>
        <p className="resumo-secao-pref">{resumo}</p>
      </header>
      {children}
    </section>
  );
}

/** Coluna das seções à esquerda e o conteúdo rolando à direita; a seção visível fica marcada. */
function CorpoPreferencias({ children }: { children: ReactNode }) {
  const rolo = useRef<HTMLDivElement>(null);
  const [atual, setAtual] = useState(SECOES_PREF[0].id);
  // a seção pedida no clique fica marcada até a pessoa rolar com a própria mão
  const pedida = useRef(false);
  const acompanhar = () => {
    const r = rolo.current;
    if (!r || pedida.current) return;
    const topo = r.getBoundingClientRect().top;
    let vista = SECOES_PREF[0].id;
    for (const s of SECOES_PREF) {
      const el = r.querySelector<HTMLElement>(`#${s.id}`);
      if (el && el.getBoundingClientRect().top - topo <= 48) vista = s.id;
    }
    // no fim da rolagem a última seção conta como vista, mesmo curta
    if (r.scrollTop > 0 && r.scrollTop + r.clientHeight >= r.scrollHeight - 2) vista = SECOES_PREF[SECOES_PREF.length - 1].id;
    setAtual(vista);
  };
  // no telefone as seções são uma fila que rola: a marcada fica à vista
  const nav = useRef<HTMLElement>(null);
  useEffect(() => {
    const n = nav.current;
    const el = n?.querySelector<HTMLElement>('[aria-current]');
    if (n && el && n.scrollWidth > n.clientWidth) n.scrollTo({ left: el.offsetLeft - (n.clientWidth - el.offsetWidth) / 2, behavior: 'smooth' });
  }, [atual]);
  const ir = (id: string) => {
    const r = rolo.current;
    const el = r?.querySelector<HTMLElement>(`#${id}`);
    if (!r || !el) return;
    const parado = document.documentElement.dataset.movimento === 'reduzido'
      || (typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches);
    const topo = el.getBoundingClientRect().top - r.getBoundingClientRect().top + r.scrollTop;
    if (typeof r.scrollTo === 'function') r.scrollTo({ top: topo, behavior: parado ? 'auto' : 'smooth' });
    else r.scrollTop = topo;
    pedida.current = true;
    setAtual(id);
  };
  const soltar = () => {
    pedida.current = false;
  };
  // aberta por um atalho (o botão do balão da IA): já na seção pedida
  useEffect(() => {
    const d = ler().dialogo;
    const secao = d?.tipo === 'preferencias' ? d.secao : undefined;
    if (!secao) return;
    const t = setTimeout(() => ir(secao), 60);
    return () => clearTimeout(t);
  }, []);
  return (
    <div className="corpo-pref">
      <nav className="secoes-pref" ref={nav} aria-label="Seções das Preferências">
        {SECOES_PREF.map((s) => (
          <button key={s.id} type="button" className="secao-pref-link" aria-current={atual === s.id ? 'true' : undefined} onClick={() => ir(s.id)}>
            {s.icone}
            <span>{s.nome}</span>
          </button>
        ))}
      </nav>
      <div className="conteudo-pref" ref={rolo} onScroll={acompanhar} onWheel={soltar} onTouchMove={soltar} onKeyDown={soltar} onPointerDown={soltar}>
        {children}
      </div>
    </div>
  );
}

function DialogoPreferencias() {
  const aberta = useEstado((s) => s.dialogo?.tipo === 'preferencias');
  const p = useEstado((s) => s.preferencias);
  const telefone = useTelefone();
  return (
    <Janela aberta={aberta} aoFechar={fechar} titulo="Preferências" largura="xg" id="dialogoPreferencias">
      <CorpoPreferencias>
      <Secao id="secaoAparencia" titulo="Aparência" resumo="Cores, fontes e barra superior.">
      <div className="grupo-pref">
        <div className="familias" role="radiogroup" aria-label="Família de cores">
          {c.FAMILIAS.map((f) => (
            <button key={f.valor} type="button" role="radio" aria-checked={p.familia === f.valor} className="familia" id={`familia-${f.valor}`}
              onClick={(e) => c.escolherFamilia(f.valor, e)}>
              <span className="familia-amostras" aria-hidden>
                {(['claro', 'escuro'] as const).map((t) => (
                  <span key={t} className="familia-amostra" data-familia={f.valor} data-tema={t}>
                    <span className="amostra-painel"><i /><i /><b /></span>
                  </span>
                ))}
              </span>
              <span className="familia-nome">{f.rotulo}</span>
              <span className="familia-nota">{f.nota}</span>
            </button>
          ))}
        </div>
      </div>
      <div className="grupo-pref">
        <div className="linha-pref">
          <span>Fonte da interface</span>
          <Escolha id="prefFonteInterface" rotulo="Fonte da interface" valor={p.fonteInterface} opcoes={c.FONTES_INTERFACE} aoMudar={(v) => c.mudarPreferencias({ fonteInterface: v })} />
        </div>
        <div className="linha-pref">
          <span>Fonte do código</span>
          <Escolha id="prefFonteCodigo" rotulo="Fonte do código" valor={p.fonteCodigo} opcoes={c.FONTES_CODIGO} aoMudar={(v) => c.mudarPreferencias({ fonteCodigo: v })} />
        </div>
      </div>
      <div className="grupo-pref grupo-chaves">
        <Chave id="prefLigaduras" marcado={p.ligaduras} aoMudar={(v) => c.mudarPreferencias({ ligaduras: v })}>
          Usar ligaduras (=&gt; e != aparecem como um símbolo só, se a fonte tiver)
        </Chave>
        <Chave id="prefCompacto" marcado={p.densidade === 'compacta'} aoMudar={(v) => c.mudarPreferencias({ densidade: v ? 'compacta' : 'confortavel' })}>
          Modo compacto, com botões e barras menores
        </Chave>
        {!telefone && (
          <Chave id="prefSoIcones" marcado={p.barraSoIcones} aoMudar={(v) => c.mudarPreferencias({ barraSoIcones: v })}>
            Barra superior só com ícones (o nome aparece ao passar o mouse)
          </Chave>
        )}
      </div>
      </Secao>
      <Secao id="secaoEditor" titulo="Editor" resumo="Tamanho da letra, nível dos arquivos novos, entrada do programa e dicas no código.">
      <div className="grupo-pref">
        <div className="linha-pref">
          <span>Tamanho da letra do código</span>
          <strong className="valor-pref"><motion.span key={p.tamanhoFonte} initial={{ y: -6, opacity: 0 }} animate={{ y: 0, opacity: 1 }}>{p.tamanhoFonte}</motion.span> px</strong>
        </div>
        <Slider.Root className="trilha-tempo trilha-pref" min={11} max={24} step={1} value={[p.tamanhoFonte]} onValueChange={([v]) => c.mudarPreferencias({ tamanhoFonte: v })}>
          <Slider.Track className="trilha-fundo"><Slider.Range className="trilha-feita" /></Slider.Track>
          <Slider.Thumb className="trilha-pegador" id="prefTamanho" aria-label="Tamanho da letra do código" />
        </Slider.Root>
        <pre className="previa-fonte" style={{ fontSize: p.tamanhoFonte }}>{'escreva("olá, ${nome}");'}</pre>
      </div>
      <div className="grupo-pref">
        <div className="linha-pref">
          <span>Nível dos arquivos e projetos novos</span>
          <Escolha id="prefNivel" rotulo="Nível dos arquivos e projetos novos" valor={p.nivelPadrao} aoMudar={(v) => c.mudarPreferencias({ nivelPadrao: v })} opcoes={c.NIVEIS.map((n) => ({ valor: n, rotulo: ROTULO_NIVEL[n] || n }))} />
        </div>
      </div>
      <div className="grupo-pref grupo-chaves">
        <Chave id="prefEntradaInterativa" marcado={p.entradaInterativa} aoMudar={(v) => c.mudarPreferencias({ entradaInterativa: v })}>
          Quando a entrada acabar, o programa pergunta na aba Saída
        </Chave>
        <Chave id="prefMostrarEntrada" marcado={p.mostrarEntrada} aoMudar={(v) => c.mudarPreferencias({ mostrarEntrada: v })}>
          Mostrar o campo de entrada embaixo do editor
        </Chave>
        <Chave id="prefLembrarPainel" marcado={p.lembrarPainel} aoMudar={(v) => c.mudarPreferencias({ lembrarPainel: v })}>
          Abrir o editor no último painel usado
        </Chave>
        <Chave id="prefDicasNoCodigo" marcado={p.dicasNoCodigo} aoMudar={(v) => c.mudarPreferencias({ dicasNoCodigo: v })}>
          Mostrar em cinza o tipo das variáveis e o nome dos parâmetros
        </Chave>
        <Chave id="prefReduzirAnimacoes" marcado={p.reduzirAnimacoes} aoMudar={(v) => c.mudarPreferencias({ reduzirAnimacoes: v })}>
          Reduzir animações
        </Chave>
      </div>
      </Secao>
      <Secao id="secaoMascote" titulo="Mascote" resumo="Escolha quem aparece no editor e como ele se chama.">
        <div className="grupo-pref">
          <Suspense fallback={<div style={{ minHeight: 250 }} />}><EscolherMascote /></Suspense>
        </div>
        <div className="grupo-pref grupo-chaves">
          <Chave id="prefMascoteNoEditor" marcado={p.mascoteNoEditor} aoMudar={(v) => c.mudarPreferencias({ mascoteNoEditor: v })}>
            Mostrar o mascote nas telas do editor
          </Chave>
          <p className="nota nota-pref">Ele aparece quando a tela está vazia, no Aprender, nos exercícios e quando o programa para com erro. Não aparece na área do código nem durante a prova.</p>
        </div>
      </Secao>
      <Secao id="secaoTrechos" titulo="Trechos de código" resumo="Crie atalhos para os códigos que você mais usa.">
        <GrupoTrechos />
      </Secao>
      <Secao id="secaoDigitar" titulo="Digitação" resumo="Animação das letras e som de teclado.">
        <GrupoDigitacao />
      </Secao>
      <Secao id="secaoIa" titulo="Ajuda da IA" resumo="Escolha o provedor, o modelo e o nível de ajuda.">
        <GrupoIa />
      </Secao>
      {NATIVO && (
        <Secao id="secaoVersao" titulo="Atualizações" resumo="Aviso de nova versão do Gandr.">
          <div className="grupo-pref grupo-chaves">
            <Chave id="prefVersaoNova" marcado={p.avisarVersaoNova} aoMudar={(v) => c.mudarPreferencias({ avisarVersaoNova: v })}>
              Avisar quando sair uma versão nova
            </Chave>
            <p className="nota nota-pref">O app consulta a página de versões no GitHub uma vez por dia e não envia dados seus. Você decide quando instalar. No modo prova, a consulta fica desligada.</p>
          </div>
        </Secao>
      )}
      </CorpoPreferencias>
      <footer className="acoes-janela rodape-pref">
        <VoltarAoPadrao />
        <Botao variante="primario" onClick={fechar}>Pronto</Botao>
      </footer>
    </Janela>
  );
}

/** O botão que volta tudo ao padrão; logo depois, o mesmo botão desfaz. */
function VoltarAoPadrao() {
  const [desfazer, setDesfazer] = useState<(() => void) | null>(null);
  const aoClicar = () => {
    if (!desfazer) {
      const volta = c.preferenciasPadrao();
      setDesfazer(() => volta);
      return;
    }
    desfazer();
    setDesfazer(null);
  };
  return (
    <>
      <p className="nota rodape-pref-nota" aria-live="polite">
        {desfazer ? 'As preferências voltaram ao padrão. Seus trechos e o mascote continuam como estavam.' : 'As preferências ficam guardadas neste navegador. A chave da IA não é guardada junto.'}
      </p>
      <Botao variante="fantasma" id="btPreferenciasPadrao" icone={desfazer ? <Undo2 size={14} /> : undefined} onClick={aoClicar}>{desfazer ? 'Desfazer' : 'Voltar ao padrão'}</Botao>
    </>
  );
}

// ----- trechos do usuário -------------------------------------------------------------------

/** Trechos próprios: o gatilho aparece no autocompletar; ${1:nome} marca um campo e $0 o fim. */
function GrupoTrechos() {
  const trechos = useEstado((s) => s.preferencias.trechos);
  const mudar = (k: number, m: Partial<(typeof trechos)[number]>) => c.mudarPreferencias({ trechos: trechos.map((t, i) => (i === k ? { ...t, ...m } : t)) });
  return (
    <div className="grupo-pref" id="grupoTrechos">
      <p className="nota nota-pref">
        Digite o atalho no código e escolha o trecho na lista. Use <code>{'${1:nome}'}</code> para marcar um campo (Tab passa para o próximo) e <code>$0</code> para marcar onde o cursor vai ficar no fim.
      </p>
      {trechos.map((t, k) => (
        <div className="trecho-pref" key={k}>
          <div className="linha-trecho-pref">
            <Campo className="pc-entrada-mono" aria-label="Atalho" placeholder="atalho" spellCheck={false} autoComplete="off" value={t.gatilho}
              onChange={(e) => mudar(k, { gatilho: e.target.value })} />
            <Campo aria-label="Descrição" placeholder="descrição" autoComplete="off" value={t.descricao || ''}
              onChange={(e) => mudar(k, { descricao: e.target.value })} />
            <BotaoIcone rotulo="Apagar o trecho" className="bt-icone perigo" icone={<Trash2 size={14} />} onClick={() => c.mudarPreferencias({ trechos: trechos.filter((_, i) => i !== k) })} />
          </div>
          <AreaDeTexto className="pc-entrada-mono" aria-label="Código do trecho" linhas={2} spellCheck={false} value={t.corpo}
            onChange={(e) => mudar(k, { corpo: e.target.value })} />
        </div>
      ))}
      <Botao variante="secundario" id="btNovoTrecho" icone={<Plus size={15} />} onClick={() => c.mudarPreferencias({ trechos: [...trechos, { gatilho: '', corpo: '', descricao: '' }] })}>Novo trecho</Botao>
    </div>
  );
}

// ----- ao digitar ---------------------------------------------------------------------------

/** Animação das letras e som de teclado, cada um com a sua chave, e o volume do som. */
function GrupoDigitacao() {
  const p = useEstado((s) => s.preferencias);
  const prova = useEstado((s) => s.iaProva);
  const [movimentoDoSistema, setMovimento] = useState(false);
  useEffect(() => {
    if (typeof matchMedia !== 'function') return;
    const m = matchMedia('(prefers-reduced-motion: reduce)');
    setMovimento(m.matches);
    const mudou = () => setMovimento(m.matches);
    m.addEventListener?.('change', mudou);
    return () => m.removeEventListener?.('change', mudou);
  }, []);
  const parada = p.reduzirAnimacoes || movimentoDoSistema;
  return (
    <div className="grupo-pref grupo-chaves" id="grupoDigitacao">
      <Chave id="prefAnimarDigitacao" marcado={p.animarDigitacao} aoMudar={(v) => c.mudarPreferencias({ animarDigitacao: v })}>
        Animar as letras e o cursor enquanto você digita
      </Chave>
      {p.animarDigitacao && parada && (
        <p className="nota nota-pref" id="notaDigitacaoParada">
          {p.reduzirAnimacoes ? 'A animação não aparece enquanto "Reduzir animações" estiver ligado.' : 'A animação não aparece porque o seu sistema está configurado para reduzir movimento.'}
        </p>
      )}
      <Chave id="prefSomDigitacao" marcado={p.somDigitacao} aoMudar={(v) => {
        c.mudarPreferencias({ somDigitacao: v });
        if (v) tocarAmostra(p.timbreDigitacao);
      }}>
        Tocar som de teclado enquanto você digita
      </Chave>
      {p.somDigitacao && (
        <div className="volume-digitacao">
          <div className="linha-pref">
            <span>Som das teclas</span>
            <span className="nota">Clique num som para ouvir</span>
          </div>
          <Radio.Root className="timbres" id="escolhaSomDigitacao" aria-label="Som das teclas" value={p.timbreDigitacao}
            onValueChange={(v) => c.mudarPreferencias({ timbreDigitacao: v as TimbreDigitacao })}>
            {TIMBRES.map((t) => (
              <Radio.Item key={t.id} value={t.id} id={`som-${t.id}`} className="timbre" onClick={() => tocarAmostra(t.id)}>
                <span className="timbre-nome">{t.nome}</span>
                <span className="timbre-nota">{t.descricao}</span>
              </Radio.Item>
            ))}
          </Radio.Root>
          <div className="linha-pref linha-volume">
            <span>Volume do teclado</span>
            <strong className="valor-pref" id="valorVolumeDigitacao">{p.volumeDigitacao}%</strong>
          </div>
          <Slider.Root
            className="trilha-tempo trilha-pref"
            min={0}
            max={100}
            step={5}
            value={[p.volumeDigitacao]}
            onValueChange={([v]) => c.mudarPreferencias({ volumeDigitacao: v })}
            onValueCommit={() => tocarAmostra(p.timbreDigitacao)}
          >
            <Slider.Track className="trilha-fundo"><Slider.Range className="trilha-feita" /></Slider.Track>
            <Slider.Thumb className="trilha-pegador" id="prefVolumeDigitacao" aria-label="Volume do som de teclado" />
          </Slider.Root>
          <p className="nota nota-pref">{prova ? 'O som está desligado por causa do modo prova.' : 'No modo prova, o som fica desligado.'}</p>
        </div>
      )}
    </div>
  );
}

// ----- aluno ------------------------------------------------------------------------------

function DialogoAluno() {
  const aberta = useEstado((s) => s.dialogo?.tipo === 'aluno');
  const [nome, setNome] = useState('');
  useEffect(() => {
    if (aberta) setNome(c.nomeDoAluno());
  }, [aberta]);
  const arquivo = `${nomeDeArquivo(nome.trim() || 'nome do aluno')}.gandr`;
  return (
    <Janela aberta={aberta} aoFechar={fechar} titulo="Baixar resposta" largura="p" id="dialogoAluno">
      <form className="form-janela" onSubmit={(e) => {
        e.preventDefault();
        if (!nome.trim()) return;
        c.entregar(nome.trim());
        fechar();
      }}>
        <Campo id="nomeAluno" rotulo="Seu nome completo" autoComplete="name" required maxLength={120} autoFocus value={nome} onChange={(e) => setNome(e.target.value)} />
        <p className="nota">O arquivo vai se chamar <code id="previaArquivo">{arquivo}</code>. Entregue esse arquivo ao professor.</p>
        <footer className="acoes-janela">
          <Botao variante="fantasma" onClick={fechar}>Cancelar</Botao>
          <Botao variante="primario" type="submit" disabled={!nome.trim()}>Baixar</Botao>
        </footer>
      </form>
    </Janela>
  );
}

// ----- mudar assinatura (Ctrl+F6) -----------------------------------------------------------

interface InfoAssinatura {
  nome: string;
  rotulo: string;
  construtor: boolean;
  retorno: string;
  parametros: { nome: string; tipo: string; padrao?: string }[];
  versoes: number;
  chamadas?: number;
  aviso?: string;
}

interface LinhaParam {
  chave: number;
  de: number | null;
  nome: string;
  tipo: string;
  padrao: string;
  valor: string;
}

let chaveParam = 0;

/** Como a assinatura fica escrita, para a prévia. */
function previaAssinatura(info: InfoAssinatura, linhas: LinhaParam[], retorno: string) {
  const ps = linhas
    .map((l) => `${l.nome.trim() || '?'}${l.tipo.trim() ? `: ${l.tipo.trim()}` : ''}${l.padrao.trim() ? ` = ${l.padrao.trim()}` : ''}`)
    .join(', ');
  const nome = info.construtor ? 'construtor' : info.nome;
  return `${nome}(${ps})${!info.construtor && retorno.trim() ? `: ${retorno.trim()}` : ''}`;
}

function contagem(n: number, um: string, varios: string) {
  return `${n} ${n === 1 ? um : varios}`;
}

function DialogoAssinatura() {
  const atual = useEstado((s) => (s.dialogo?.tipo === 'assinatura' ? s.dialogo : null));
  const d = useUltimo(atual) as Extract<Dialogo, { tipo: 'assinatura' }> | null;
  const [info, setInfo] = useState<InfoAssinatura | null>(null);
  const [linhas, setLinhas] = useState<LinhaParam[]>([]);
  const [retorno, setRetorno] = useState('');
  const [erro, setErro] = useState('');
  const [ocupado, setOcupado] = useState(false);

  useEffect(() => {
    if (!atual) return;
    let vivo = true;
    setInfo(null);
    setErro('');
    setOcupado(false);
    void c.consultarLspComErro('gandr/assinatura', { position: atual.posicao }).then((r) => {
      if (!vivo) return;
      if (!r || typeof r.erro === 'string') {
        setErro(r?.erro || 'Não foi possível ler a assinatura agora.');
        return;
      }
      const i = r as InfoAssinatura;
      setInfo(i);
      setRetorno(i.retorno || '');
      setLinhas(i.parametros.map((p, k) => ({ chave: ++chaveParam, de: k, nome: p.nome, tipo: p.tipo, padrao: p.padrao || '', valor: '' })));
    });
    return () => {
      vivo = false;
    };
  }, [atual]);

  const mudar = (chave: number, campo: 'nome' | 'tipo' | 'padrao' | 'valor', v: string) => {
    setErro('');
    setLinhas((ls) => ls.map((l) => (l.chave === chave ? { ...l, [campo]: v } : l)));
  };
  const mover = (i: number, passo: number) => {
    setErro('');
    setLinhas((ls) => {
      const j = i + passo;
      if (j < 0 || j >= ls.length) return ls;
      const n = [...ls];
      [n[i], n[j]] = [n[j], n[i]];
      return n;
    });
  };
  const tirar = (chave: number) => {
    setErro('');
    setLinhas((ls) => ls.filter((l) => l.chave !== chave));
  };
  const acrescentar = () => {
    setErro('');
    const usados = new Set(linhas.map((l) => l.nome));
    let nome = 'valor';
    for (let k = 2; usados.has(nome); k++) nome = `valor${k}`;
    setLinhas((ls) => [...ls, { chave: ++chaveParam, de: null, nome, tipo: 'inteiro', padrao: '', valor: '' }]);
  };

  const mudou =
    !!info &&
    (retorno.trim() !== (info.retorno || '').trim() ||
      linhas.length !== info.parametros.length ||
      linhas.some((l, k) => {
        const o = info.parametros[k];
        return l.de !== k || l.nome.trim() !== o.nome || l.tipo.trim() !== o.tipo || l.padrao.trim() !== (o.padrao || '');
      }));

  const enviar = async () => {
    if (!d || !info || !mudou || ocupado) return;
    if (c.textoDoEditor() !== d.texto) {
      setErro('O código mudou enquanto a janela estava aberta. Feche e abra de novo.');
      return;
    }
    setOcupado(true);
    const corpo = {
      position: d.posicao,
      parametros: linhas.map((l) => ({ de: l.de, nome: l.nome.trim(), tipo: l.tipo.trim(), padrao: l.padrao.trim(), valor: l.valor.trim() })),
      ...(info.construtor ? {} : { retorno: retorno.trim() }),
    };
    const r = await c.consultarLspComErro('gandr/mudarAssinatura', corpo);
    setOcupado(false);
    if (!r || typeof r.erro === 'string') {
      setErro(r?.erro || 'Não foi possível mudar a assinatura agora.');
      return;
    }
    fechar();
    c.aplicarEdicao(r);
  };

  const titulo = info ? `Mudar assinatura de ${info.rotulo.replace(/`/g, '')}` : 'Mudar assinatura';
  const alcance = info && info.chamadas !== undefined
    ? `${contagem(info.chamadas, 'chamada muda junto', 'chamadas mudam junto')}${info.versoes > 1 ? `, e ${contagem(info.versoes - 1, 'sobrescrita', 'sobrescritas')} também` : ''}.`
    : '';

  return (
    <Janela aberta={!!atual} aoFechar={fechar} titulo={titulo} largura="g" id="dialogoAssinatura">
      <form className="form-janela" onSubmit={(e) => {
        e.preventDefault();
        void enviar();
      }}>
        {!info && !erro && <p className="nota">Lendo a assinatura...</p>}
        {info && (
          <>
            <table className="tabela-assinatura">
              <thead>
                <tr>
                  <th scope="col">Nome</th>
                  <th scope="col">Tipo</th>
                  <th scope="col">Padrão</th>
                  <th scope="col">Valor nas chamadas</th>
                  <th scope="col"><span className="so-leitor">Mover ou tirar</span></th>
                </tr>
              </thead>
              <tbody>
                {linhas.map((l, i) => (
                  <tr key={l.chave} className={l.de === null ? 'param-novo' : ''}>
                    <td><Campo className="pc-entrada-mono" aria-label={`Nome do parâmetro ${i + 1}`} spellCheck={false} value={l.nome} onChange={(e) => mudar(l.chave, 'nome', e.target.value)} /></td>
                    <td><Campo className="pc-entrada-mono" aria-label={`Tipo do parâmetro ${i + 1}`} spellCheck={false} value={l.tipo} onChange={(e) => mudar(l.chave, 'tipo', e.target.value)} /></td>
                    <td><Campo className="pc-entrada-mono" aria-label={`Padrão do parâmetro ${i + 1}`} spellCheck={false} placeholder="sem padrão" value={l.padrao} onChange={(e) => mudar(l.chave, 'padrao', e.target.value)} /></td>
                    <td>
                      {l.de === null
                        ? <Campo className="pc-entrada-mono" aria-label={`Valor nas chamadas do parâmetro ${i + 1}`} spellCheck={false} placeholder={l.padrao.trim() ? 'usa o padrão' : 'obrigatório'} value={l.valor} onChange={(e) => mudar(l.chave, 'valor', e.target.value)} />
                        : <span className="nota">mantém o das chamadas</span>}
                    </td>
                    <td className="botoes-param">
                      <BotaoIcone rotulo="Subir" tamanho="p" icone={<ArrowUp size={15} />} disabled={i === 0} onClick={() => mover(i, -1)} />
                      <BotaoIcone rotulo="Descer" tamanho="p" icone={<ArrowDown size={15} />} disabled={i === linhas.length - 1} onClick={() => mover(i, 1)} />
                      <BotaoIcone rotulo="Tirar" tamanho="p" icone={<Trash2 size={15} />} onClick={() => tirar(l.chave)} />
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
            <div className="linha-assinatura">
              <Botao variante="fantasma" tamanho="p" icone={<Plus size={15} />} onClick={acrescentar}>Adicionar parâmetro</Botao>
              {!info.construtor && (
                <label className="retorno-assinatura">
                  <span className="rotulo">Retorno</span>
                  <Campo className="pc-entrada-mono" spellCheck={false} placeholder="nada" value={retorno} onChange={(e) => { setErro(''); setRetorno(e.target.value); }} />
                </label>
              )}
            </div>
            <p className="rotulo">Como vai ficar</p>
            <pre className="previa-assinatura"><code>{previaAssinatura(info, linhas, retorno)}</code></pre>
            {alcance && <p className="nota">{alcance}</p>}
            {info.aviso && <p className="erro-campo" role="alert">{info.aviso}</p>}
          </>
        )}
        {erro && <p className="erro-campo" role="alert">{erro}</p>}
        <footer className="acoes-janela">
          <Botao variante="fantasma" onClick={fechar}>Cancelar</Botao>
          <Botao variante="primario" type="submit" carregando={ocupado} disabled={!info || !!info.aviso || !mudou || ocupado}>Mudar</Botao>
        </footer>
      </form>
    </Janela>
  );
}

// ----- histórico local --------------------------------------------------------------------

function quandoFoi(ms: number, comSegundos = true) {
  const d = new Date(ms);
  const hoje = new Date();
  const ontem = new Date(hoje.getFullYear(), hoje.getMonth(), hoje.getDate() - 1);
  const hora = d.toLocaleTimeString('pt-BR', { hour: '2-digit', minute: '2-digit', ...(comSegundos ? { second: '2-digit' } : {}) });
  if (d.toDateString() === hoje.toDateString()) return `hoje, ${hora}`;
  if (d.toDateString() === ontem.toDateString()) return `ontem, ${hora}`;
  return `${comSegundos ? '' : 'em '}${d.toLocaleDateString('pt-BR')}, ${hora}`;
}

/** Linhas lado a lado com só 3 linhas iguais em volta de cada mudança. */
function comContexto(linhas: LinhaLado[], contexto = 3) {
  const mostrar = linhas.map(() => false);
  linhas.forEach((l, i) => {
    if (l.tipo === 'igual') return;
    for (let j = Math.max(0, i - contexto); j <= Math.min(linhas.length - 1, i + contexto); j++) mostrar[j] = true;
  });
  const saida: (LinhaLado | { pulo: number })[] = [];
  let pulo = 0;
  linhas.forEach((l, i) => {
    if (mostrar[i]) {
      if (pulo) saida.push({ pulo });
      pulo = 0;
      saida.push(l);
    } else pulo++;
  });
  if (pulo) saida.push({ pulo });
  return saida;
}

function DialogoHistorico() {
  const atual = useEstado((s) => (s.dialogo?.tipo === 'historico' ? s.dialogo : null));
  const d = useUltimo(atual) as Extract<Dialogo, { tipo: 'historico' }> | null;
  const [versoes, setVersoes] = useState<Versao[] | null>(null);
  const [escolhida, setEscolhida] = useState(0);
  const [inteiro, setInteiro] = useState(false);
  const [textoAgora, setTextoAgora] = useState('');
  useEffect(() => {
    if (!atual) return;
    setVersoes(null);
    setEscolhida(0);
    setTextoAgora(c.textoDoArquivo(atual.arquivo));
    void c.listarHistorico(atual.arquivo).then((v) => {
      const agora = c.textoDoArquivo(atual.arquivo);
      // a versão igual ao texto de agora não ajuda a comparar
      const lista = v.filter((x, i) => !(i === 0 && x.texto === agora));
      setVersoes(lista);
    });
  }, [atual?.arquivo, !!atual]);
  const v = versoes?.[escolhida];
  const trechos = useMemo(() => (v ? comparar(v.texto, textoAgora) : []), [v, textoAgora]);
  const linhas = useMemo(() => ladoALado(trechos), [trechos]);
  const vistas = useMemo(() => (inteiro ? linhas : comContexto(linhas)), [linhas, inteiro]);
  const conta = contar(trechos);
  return (
    <Janela aberta={!!atual} aoFechar={fechar} titulo={`Histórico local de ${d?.arquivo ?? ''}`} largura={versoes?.length ? 'xg' : 'm'} id="janelaHistorico" descricao={`O editor guarda uma versão quando o arquivo muda, no máximo uma por minuto.${versoes?.length ? ' À esquerda fica a versão escolhida e à direita, o arquivo atual.' : ''}`}>
      {versoes && versoes.length === 0 && <p className="nota" id="historicoVazio">Este arquivo ainda não tem versões antigas. Elas aparecem aqui conforme você edita.</p>}
      {versoes && versoes.length > 0 && (
        <div className="historico">
          <ol className="historico-lista" aria-label="Versões">
            {versoes.map((x, i) => {
              const cx = i === escolhida ? conta : null;
              return (
                <li key={x.id ?? i}>
                  <button type="button" className={`historico-versao ${i === escolhida ? 'escolhida' : ''}`} aria-current={i === escolhida} onClick={() => setEscolhida(i)}>
                    <span className="historico-quando">{quandoFoi(x.quando)}</span>
                    {x.rotulo && <span className="historico-rotulo">{x.rotulo}</span>}
                    {cx && (
                      <span className="historico-conta">
                        <span className="posto">+{cx.postas}</span> <span className="tirado">-{cx.tiradas}</span>
                      </span>
                    )}
                  </button>
                </li>
              );
            })}
          </ol>
          <div className="historico-comparacao">
            <div className="historico-barra">
              <span className="nota">
                {conta.postas || conta.tiradas ? `${conta.postas} ${conta.postas === 1 ? 'linha adicionada' : 'linhas adicionadas'} e ${conta.tiradas} ${conta.tiradas === 1 ? 'removida' : 'removidas'} desde esta versão.` : 'Igual ao arquivo atual.'}
              </span>
              <Botao variante="fantasma" tamanho="p" aria-pressed={inteiro} onClick={() => setInteiro(!inteiro)}>{inteiro ? 'Só as mudanças' : 'Arquivo inteiro'}</Botao>
              <Botao variante="primario" tamanho="p" id="btRestaurarVersao" disabled={!v || (!conta.postas && !conta.tiradas)} onClick={() => d && v && c.restaurarVersao(d.arquivo, v)}>Restaurar esta versão</Botao>
            </div>
            <div className="historico-diff" role="table" aria-label="Comparação">
              {vistas.map((l, i) =>
                'pulo' in l ? (
                  <div key={i} className="diff-pulo" role="row">{l.pulo} {l.pulo === 1 ? 'linha igual' : 'linhas iguais'}</div>
                ) : (
                  <div key={i} className={`diff-linha ${l.tipo}`} role="row">
                    <span className="diff-n">{l.a?.n ?? ''}</span>
                    <span className="diff-lado a">{l.a?.texto ?? ''}</span>
                    <span className="diff-n">{l.b?.n ?? ''}</span>
                    <span className="diff-lado b">{l.b?.texto ?? ''}</span>
                  </div>
                ),
              )}
            </div>
          </div>
        </div>
      )}
    </Janela>
  );
}

export function Dialogos() {
  return (
    <>
      <DialogoNome />
      <DialogoProjetos />
      <DialogoHistorico />
      <DialogoCompartilhar />
      <DialogoTraducao />
      <DialogoPreferencias />
      <DialogoAluno />
      <DialogoProblema />
      <DialogoAssinatura />
      <DialogoConfirmar />
    </>
  );
}
