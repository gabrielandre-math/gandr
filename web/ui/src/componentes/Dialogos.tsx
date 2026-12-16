// Todas as janelas do editor sobre Radix Dialog. As animações de entrada e
// saída ficam no CSS ([data-state]); o Radix espera a saída terminar.
import { useEffect, useRef, useState, type ReactNode } from 'react';
import * as D from '@radix-ui/react-dialog';
import * as A from '@radix-ui/react-alert-dialog';
import * as Slider from '@radix-ui/react-slider';
import * as Switch from '@radix-ui/react-switch';
import * as Radio from '@radix-ui/react-radio-group';
import * as Select from '@radix-ui/react-select';
import { motion, AnimatePresence } from 'motion/react';
import { X, Copy, Check, ChevronDown, FolderOpen, Trash2 } from 'lucide-react';
import { useEstado, definir, type Dialogo } from '../estado';
import * as c from '../controle';
import { nomeDeArquivo } from '../util';
import { Botao, BotaoIcone } from './ui';

/** Guarda o último valor não nulo para a janela continuar desenhada enquanto fecha. */
function useUltimo<T>(v: T | null | undefined): T | null {
  const r = useRef<T | null>(null);
  if (v) r.current = v;
  return r.current;
}

const fechar = () => definir({ dialogo: null });

function Janela({ aberta, aoFechar, titulo, descricao, largura = 'm', id, children }: { aberta: boolean; aoFechar: () => void; titulo: string; descricao?: ReactNode; largura?: 'p' | 'm' | 'g'; id?: string; children: ReactNode }) {
  return (
    <D.Root open={aberta} onOpenChange={(v) => !v && aoFechar()}>
      <D.Portal>
        <D.Overlay className="fundo-janela" />
        <D.Content className={`janela janela-${largura}`} id={id} aria-describedby={descricao ? undefined : undefined}>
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
        <label htmlFor="campoNome" className="rotulo">{d.rotulo}</label>
        <input
          id="campoNome"
          className={`campo ${erro ? 'com-erro' : ''}`}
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
        <AnimatePresence>
          {erro && (
            <motion.p id="erroNome" className="erro-campo" role="alert" initial={{ opacity: 0, height: 0, x: -6 }} animate={{ opacity: 1, height: 'auto', x: [0, -4, 4, -2, 0] }} exit={{ opacity: 0, height: 0 }}>
              {erro}
            </motion.p>
          )}
        </AnimatePresence>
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
              <Botao variante="fantasma">Cancelar</Botao>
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

// ----- projetos ---------------------------------------------------------------------------

function DialogoProjetos() {
  const aberta = useEstado((s) => s.dialogo?.tipo === 'projetos');
  const nome = useEstado((s) => s.projetoNome);
  const emExercicio = useEstado((s) => s.emExercicio);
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
                      <span>alterado em {new Date(item.alterado || Date.now()).toLocaleString('pt-BR')}</span>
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
      <footer className="acoes-janela">
        <Botao variante="secundario" onClick={() => { fechar(); c.novoProjeto(); }}>Novo projeto</Botao>
      </footer>
    </Janela>
  );
}

// ----- compartilhar -----------------------------------------------------------------------

function BotaoCopiar({ texto, mensagem, rotulo, id }: { texto: string; mensagem: string; rotulo: string; id?: string }) {
  const [feito, setFeito] = useState(false);
  useEffect(() => {
    if (!feito) return;
    const t = setTimeout(() => setFeito(false), 1600);
    return () => clearTimeout(t);
  }, [feito]);
  return (
    <Botao variante="primario" id={id} disabled={!texto} onClick={async () => { await c.copiarTexto(texto, mensagem); setFeito(true); }} icone={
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
  const [comEntrada, setComEntrada] = useState(false);
  const [r, setR] = useState<{ link: string; nota: string } | null>(null);
  useEffect(() => {
    if (!aberta) return;
    let vivo = true;
    setR(null);
    c.gerarLink(oQue === 'arquivo', comEntrada)
      .then((x) => vivo && setR(x))
      .catch((e) => vivo && setR({ link: '', nota: `Não consegui gerar o link: ${(e as Error).message}` }));
    return () => {
      vivo = false;
    };
  }, [aberta, oQue, comEntrada]);
  return (
    <Janela aberta={aberta} aoFechar={fechar} titulo="Compartilhar por link" id="dialogoCompartilhar" descricao="O código vai comprimido dentro do próprio link: nada é enviado a servidor nenhum. Quem abrir o link recebe uma cópia.">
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
      <label className="linha-chave">
        <Switch.Root className="chave" id="compartilharEntrada" checked={comEntrada} onCheckedChange={setComEntrada}><Switch.Thumb className="chave-bola" /></Switch.Root>
        Incluir o campo de entrada
      </label>
      <label htmlFor="linkCompartilhado" className="rotulo">Link</label>
      <div className={`caixa-link ${r ? '' : 'carregando'}`}>
        <textarea id="linkCompartilhado" className="campo campo-mono" rows={3} readOnly spellCheck={false} value={r?.link ?? ''} onFocus={(e) => e.currentTarget.select()} />
      </div>
      <p id="tamanhoLink" className="nota">{r?.nota ?? 'Gerando o link...'}</p>
      <footer className="acoes-janela">
        <Botao variante="fantasma" onClick={fechar}>Fechar</Botao>
        <BotaoCopiar id="btCopiarLink" texto={r?.link ?? ''} mensagem="Link copiado." rotulo="Copiar link" />
      </footer>
    </Janela>
  );
}

// ----- tradução ---------------------------------------------------------------------------

function DialogoTraducao() {
  const aberta = useEstado((s) => s.dialogo?.tipo === 'traducao');
  const ativo = useEstado((s) => s.ativo);
  const [alvo, setAlvo] = useState('python');
  const [r, setR] = useState<{ codigo: string; nota: string } | null>(null);
  useEffect(() => {
    if (!aberta) return;
    let vivo = true;
    setR(null);
    c.traduzirPara(alvo)
      .then((x) => vivo && setR(x))
      .catch((e) => vivo && setR({ codigo: '', nota: `Não consegui traduzir: ${(e as Error).message}` }));
    return () => {
      vivo = false;
    };
  }, [aberta, alvo]);
  return (
    <Janela aberta={aberta} aoFechar={fechar} titulo={`${ativo} em outra linguagem`} largura="g" id="dialogoTraducao">
      <div className="linha-form">
        <span className="rotulo">Linguagem</span>
        <Select.Root value={alvo} onValueChange={setAlvo}>
          <Select.Trigger className="seletor" id="selTraducao" aria-label="Linguagem">
            <Select.Value />
            <Select.Icon className="seletor-seta"><ChevronDown size={14} /></Select.Icon>
          </Select.Trigger>
          <Select.Portal>
            <Select.Content className="menu menu-select" position="popper" sideOffset={6}>
              <Select.Viewport>
                {[['python', 'Python 3'], ['javascript', 'JavaScript']].map(([v, t]) => (
                  <Select.Item key={v} value={v} className="menu-item">
                    <span className="menu-icone"><Select.ItemIndicator><Check size={14} /></Select.ItemIndicator></span>
                    <Select.ItemText>{t}</Select.ItemText>
                  </Select.Item>
                ))}
              </Select.Viewport>
            </Select.Content>
          </Select.Portal>
        </Select.Root>
      </div>
      {r?.nota && <p id="notaTraducao" className="nota" aria-live="polite">{r.nota}</p>}
      <div className="codigo-traduzido">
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
      </div>
      <footer className="acoes-janela">
        <Botao variante="fantasma" onClick={fechar}>Fechar</Botao>
        <BotaoCopiar id="btCopiarTraducao" texto={r?.codigo ?? ''} mensagem="Código copiado." rotulo="Copiar código" />
      </footer>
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

function Chave({ id, marcado, aoMudar, children }: { id: string; marcado: boolean; aoMudar: (v: boolean) => void; children: ReactNode }) {
  return (
    <label className="linha-chave" htmlFor={id}>
      <span>{children}</span>
      <Switch.Root className="chave" id={id} checked={marcado} onCheckedChange={aoMudar}><Switch.Thumb className="chave-bola" /></Switch.Root>
    </label>
  );
}

/** Lista de escolha curta (Radix Select) usada nas preferências. */
function Escolha({ id, rotulo, valor, opcoes, aoMudar }: { id: string; rotulo: string; valor: string; opcoes: { valor: string; rotulo: string; pilha?: string }[]; aoMudar: (v: string) => void }) {
  return (
    <Select.Root value={valor} onValueChange={aoMudar}>
      <Select.Trigger className="seletor" id={id} aria-label={rotulo}>
        <Select.Value />
        <Select.Icon className="seletor-seta"><ChevronDown size={14} /></Select.Icon>
      </Select.Trigger>
      <Select.Portal>
        <Select.Content className="menu menu-select" position="popper" sideOffset={6}>
          <Select.Viewport>
            {opcoes.map((o) => (
              <Select.Item key={o.valor} value={o.valor} className="menu-item">
                <span className="menu-icone"><Select.ItemIndicator><Check size={14} /></Select.ItemIndicator></span>
                <Select.ItemText><span style={o.pilha ? { fontFamily: o.pilha } : undefined}>{o.rotulo}</span></Select.ItemText>
              </Select.Item>
            ))}
          </Select.Viewport>
        </Select.Content>
      </Select.Portal>
    </Select.Root>
  );
}

function DialogoPreferencias() {
  const aberta = useEstado((s) => s.dialogo?.tipo === 'preferencias');
  const p = useEstado((s) => s.preferencias);
  return (
    <Janela aberta={aberta} aoFechar={fechar} titulo="Preferências" id="dialogoPreferencias" descricao="Ficam guardadas neste navegador, junto com o último projeto aberto.">
      <h3 className="titulo-grupo-pref">Aparência</h3>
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
          Juntar símbolos como =&gt; e != no código (nas fontes que têm ligaduras)
        </Chave>
        <Chave id="prefCompacto" marcado={p.densidade === 'compacta'} aoMudar={(v) => c.mudarPreferencias({ densidade: v ? 'compacta' : 'confortavel' })}>
          Modo compacto: botões e barras menores, mais espaço para o código
        </Chave>
        <Chave id="prefSoIcones" marcado={p.barraSoIcones} aoMudar={(v) => c.mudarPreferencias({ barraSoIcones: v })}>
          Barra de cima só com ícones (o nome aparece ao passar o mouse)
        </Chave>
      </div>
      <h3 className="titulo-grupo-pref">Editor</h3>
      <div className="grupo-pref">
        <div className="linha-pref">
          <span>Tamanho da letra do código</span>
          <strong className="valor-pref"><motion.span key={p.tamanhoFonte} initial={{ y: -6, opacity: 0 }} animate={{ y: 0, opacity: 1 }}>{p.tamanhoFonte}</motion.span> px</strong>
        </div>
        <Slider.Root className="trilha-tempo trilha-pref" min={11} max={24} step={1} value={[p.tamanhoFonte]} onValueChange={([v]) => c.mudarPreferencias({ tamanhoFonte: v })}>
          <Slider.Track className="trilha-fundo"><Slider.Range className="trilha-feita" /></Slider.Track>
          <Slider.Thumb className="trilha-pegador" id="prefTamanho" aria-label="Tamanho da letra do código" />
        </Slider.Root>
        <pre className="previa-fonte" style={{ fontSize: p.tamanhoFonte }}>{'escreva("olá, ${nome}")'}</pre>
      </div>
      <div className="grupo-pref">
        <div className="linha-pref">
          <span>Nível dos arquivos e projetos novos</span>
          <Select.Root value={p.nivelPadrao} onValueChange={(v) => c.mudarPreferencias({ nivelPadrao: v })}>
            <Select.Trigger className="seletor" id="prefNivel" aria-label="Nível dos arquivos e projetos novos">
              <Select.Value />
              <Select.Icon className="seletor-seta"><ChevronDown size={14} /></Select.Icon>
            </Select.Trigger>
            <Select.Portal>
              <Select.Content className="menu menu-select" position="popper" sideOffset={6}>
                <Select.Viewport>
                  {c.NIVEIS.map((n) => (
                    <Select.Item key={n} value={n} className="menu-item">
                      <span className="menu-icone"><Select.ItemIndicator><Check size={14} /></Select.ItemIndicator></span>
                      <Select.ItemText>{ROTULO_NIVEL[n] || n}</Select.ItemText>
                    </Select.Item>
                  ))}
                </Select.Viewport>
              </Select.Content>
            </Select.Portal>
          </Select.Root>
        </div>
      </div>
      <div className="grupo-pref grupo-chaves">
        <Chave id="prefEntradaInterativa" marcado={p.entradaInterativa} aoMudar={(v) => c.mudarPreferencias({ entradaInterativa: v })}>
          Quando o campo de entrada acabar, o programa pergunta na Saída
        </Chave>
        <Chave id="prefMostrarEntrada" marcado={p.mostrarEntrada} aoMudar={(v) => c.mudarPreferencias({ mostrarEntrada: v })}>
          Mostrar o campo de entrada embaixo do editor
        </Chave>
        <Chave id="prefLembrarPainel" marcado={p.lembrarPainel} aoMudar={(v) => c.mudarPreferencias({ lembrarPainel: v })}>
          Abrir no último painel usado (Saída, Memória, Terminal...)
        </Chave>
        <Chave id="prefReduzirAnimacoes" marcado={p.reduzirAnimacoes} aoMudar={(v) => c.mudarPreferencias({ reduzirAnimacoes: v })}>
          Reduzir animações: as estruturas e os painéis mudam sem deslizar
        </Chave>
      </div>
      <footer className="acoes-janela">
        <Botao variante="fantasma" id="btPreferenciasPadrao" onClick={c.preferenciasPadrao}>Voltar ao padrão</Botao>
        <Botao variante="primario" onClick={fechar}>Pronto</Botao>
      </footer>
    </Janela>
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
        <label htmlFor="nomeAluno" className="rotulo">Seu nome completo</label>
        <input id="nomeAluno" className="campo" autoComplete="name" required maxLength={120} autoFocus value={nome} onChange={(e) => setNome(e.target.value)} />
        <p className="nota">O arquivo vai se chamar <code id="previaArquivo">{arquivo}</code>. Entregue esse arquivo ao professor.</p>
        <footer className="acoes-janela">
          <Botao variante="fantasma" onClick={fechar}>Cancelar</Botao>
          <Botao variante="primario" type="submit" disabled={!nome.trim()}>Baixar</Botao>
        </footer>
      </form>
    </Janela>
  );
}

export function Dialogos() {
  return (
    <>
      <DialogoNome />
      <DialogoProjetos />
      <DialogoCompartilhar />
      <DialogoTraducao />
      <DialogoPreferencias />
      <DialogoAluno />
      <DialogoConfirmar />
    </>
  );
}
