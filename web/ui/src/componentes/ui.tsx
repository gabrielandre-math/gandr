// Peças pequenas usadas em todo o editor: botões, dica de atalho, menus.
import { forwardRef, useRef, useState, type ButtonHTMLAttributes, type ReactNode } from 'react';
import * as Tooltip from '@radix-ui/react-tooltip';
import * as Menu from '@radix-ui/react-dropdown-menu';
import * as Select from '@radix-ui/react-select';
import { Check, ChevronDown, ChevronRight, Eye, EyeOff } from 'lucide-react';
import { Campo } from './pecas';

type Variante = 'primario' | 'secundario' | 'fantasma' | 'perigo';

export interface PropsBotao extends ButtonHTMLAttributes<HTMLButtonElement> {
  variante?: Variante;
  tamanho?: 'p' | 'm';
  icone?: ReactNode;
  carregando?: boolean;
}

export const Botao = forwardRef<HTMLButtonElement, PropsBotao>(function Botao(
  { variante = 'secundario', tamanho = 'm', icone, carregando, children, className = '', type = 'button', ...resto },
  ref,
) {
  return (
    <button
      ref={ref}
      type={type}
      className={`bt bt-${variante} bt-${tamanho} ${carregando ? 'carregando' : ''} ${className}`}
      aria-busy={carregando || undefined}
      {...resto}
    >
      {carregando ? <span className="giro" aria-hidden /> : icone}
      {children !== undefined && <span className="bt-texto">{children}</span>}
    </button>
  );
});

/** Botões numa moldura só. O fundo embaixo do ponteiro desliza de um botão para o outro. */
export function GrupoDeBotoes({ rotulo, children }: { rotulo: string; children: ReactNode }) {
  const rastro = useRef<HTMLSpanElement>(null);
  const seguir = (e: React.PointerEvent<HTMLDivElement>) => {
    const r = rastro.current;
    if (!r) return;
    const b = (e.target as HTMLElement).closest<HTMLButtonElement>('button');
    // o botão de rodar tem cor própria: o fundo só aparece embaixo dos outros
    const serve = !!b && !b.disabled && !b.classList.contains('bt-rodar');
    if (serve) {
      // ao entrar, aparece no lugar; só desliza entre vizinhos
      r.toggleAttribute('data-novo', !r.hasAttribute('data-visivel'));
      r.style.setProperty('--rastro-x', `${b.offsetLeft}px`);
      r.style.setProperty('--rastro-l', `${b.offsetWidth}px`);
    }
    r.toggleAttribute('data-visivel', serve);
  };
  return (
    <div className="grupo-bt" role="toolbar" aria-label={rotulo} onPointerOver={seguir} onPointerLeave={() => rastro.current?.removeAttribute('data-visivel')}>
      <span className="grupo-rastro" ref={rastro} aria-hidden />
      {children}
    </div>
  );
}

export function Atalho({ teclas }: { teclas: string[] }) {
  return (
    <span className="atalho" aria-hidden>
      {teclas.map((t) => (
        <kbd key={t}>{t}</kbd>
      ))}
    </span>
  );
}

/** Dica com o nome e o atalho, mostrada ao passar o mouse ou focar. */
export function Dica({ texto, teclas, children, lado = 'bottom' }: { texto: string; teclas?: string[]; children: ReactNode; lado?: 'top' | 'bottom' | 'left' | 'right' }) {
  return (
    <Tooltip.Root>
      <Tooltip.Trigger asChild>{children}</Tooltip.Trigger>
      <Tooltip.Portal>
        <Tooltip.Content className="dica" side={lado} sideOffset={8} collisionPadding={8}>
          {texto}
          {teclas && <Atalho teclas={teclas} />}
        </Tooltip.Content>
      </Tooltip.Portal>
    </Tooltip.Root>
  );
}

export const BotaoIcone = forwardRef<HTMLButtonElement, PropsBotao & { rotulo: string; teclas?: string[] }>(function BotaoIcone(
  { rotulo, teclas, icone, variante = 'fantasma', ...resto },
  ref,
) {
  return (
    <Dica texto={rotulo} teclas={teclas}>
      <Botao ref={ref} variante={variante} className="bt-icone" aria-label={rotulo} icone={icone} {...resto} />
    </Dica>
  );
});

// ----- menu --------------------------------------------------------------------------------

export const MenuRaiz = Menu.Root;
export const MenuGatilho = Menu.Trigger;

export function MenuConteudo({ children, alinhar = 'start', largo }: { children: ReactNode; alinhar?: 'start' | 'end'; largo?: boolean }) {
  return (
    <Menu.Portal>
      <Menu.Content className={`menu ${largo ? 'menu-largo' : ''}`} align={alinhar} sideOffset={6} collisionPadding={10} loop>
        {children}
      </Menu.Content>
    </Menu.Portal>
  );
}

export function MenuItem({ icone, children, teclas, aoEscolher, perigo, desligado }: { icone?: ReactNode; children: ReactNode; teclas?: string[]; aoEscolher: () => void; perigo?: boolean; desligado?: boolean }) {
  return (
    <Menu.Item className={`menu-item ${perigo ? 'perigo' : ''}`} onSelect={aoEscolher} disabled={desligado}>
      <span className="menu-icone">{icone}</span>
      <span className="menu-texto">{children}</span>
      {teclas && <Atalho teclas={teclas} />}
    </Menu.Item>
  );
}

export function MenuMarcado({ marcado, children, aoMudar }: { marcado: boolean; children: ReactNode; aoMudar: (v: boolean) => void }) {
  return (
    <Menu.CheckboxItem className="menu-item" checked={marcado} onCheckedChange={aoMudar} onSelect={(e) => e.preventDefault()}>
      <span className="menu-icone">
        <Menu.ItemIndicator>
          <Check size={14} />
        </Menu.ItemIndicator>
      </span>
      <span className="menu-texto">{children}</span>
    </Menu.CheckboxItem>
  );
}

export function MenuSub({ rotulo, icone, children }: { rotulo: string; icone?: ReactNode; children: ReactNode }) {
  return (
    <Menu.Sub>
      <Menu.SubTrigger className="menu-item">
        <span className="menu-icone">{icone}</span>
        <span className="menu-texto">{rotulo}</span>
        <ChevronRight size={14} className="menu-seta" />
      </Menu.SubTrigger>
      <Menu.Portal>
        <Menu.SubContent className="menu menu-sub" sideOffset={4} collisionPadding={10} loop>
          {children}
        </Menu.SubContent>
      </Menu.Portal>
    </Menu.Sub>
  );
}

export const MenuSeparador = () => <Menu.Separator className="menu-sep" />;
export const MenuRotulo = ({ children }: { children: ReactNode }) => <Menu.Label className="menu-rotulo">{children}</Menu.Label>;

export interface OpcaoEscolha { valor: string; rotulo: string; pilha?: string; nota?: string }

/** Lista de escolha curta (Radix Select): nas preferências e no balão da IA. */
export function Escolha({ id, rotulo, valor, opcoes, aoMudar, aoAbrir, compacta, desligada, vazio }: {
  id: string; rotulo: string; valor: string; opcoes: OpcaoEscolha[]; aoMudar: (v: string) => void; aoAbrir?: () => void; compacta?: boolean; desligada?: boolean; vazio?: string;
}) {
  return (
    <Select.Root value={valor || undefined} onValueChange={aoMudar} disabled={desligada} onOpenChange={(aberta) => { if (aberta) aoAbrir?.(); }}>
      <Select.Trigger className={compacta ? 'seletor seletor-compacto' : 'seletor'} id={id} aria-label={rotulo}>
        <Select.Value placeholder={vazio} />
        <Select.Icon className="seletor-seta"><ChevronDown size={compacta ? 12 : 14} /></Select.Icon>
      </Select.Trigger>
      <Select.Portal>
        <Select.Content className="menu menu-select" position="popper" sideOffset={6}>
          <Select.Viewport>
            {opcoes.map((o) => (
              <Select.Item key={o.valor} value={o.valor} className="menu-item">
                <span className="menu-icone"><Select.ItemIndicator><Check size={14} /></Select.ItemIndicator></span>
                <Select.ItemText><span style={o.pilha ? { fontFamily: o.pilha } : undefined}>{o.rotulo}</span></Select.ItemText>
                {o.nota && <span className="menu-nota">{o.nota}</span>}
              </Select.Item>
            ))}
          </Select.Viewport>
        </Select.Content>
      </Select.Portal>
    </Select.Root>
  );
}

export * from './pecas';

// ----- senha -------------------------------------------------------------------------------

export const SENHA_MINIMA = 8;

/** Senha ou chave, com o botão Mostrar. Sem `rotulo`, `leitura` diz o nome do campo ao leitor de tela. */
export function CampoSenha({ rotulo, leitura, valor, mudar, nova, id, erro, foco, placeholder, ajuda, opcional, autoComplete, mono, maximo = 256 }: { rotulo?: string; leitura?: string; valor: string; mudar: (v: string) => void; nova?: boolean; id: string; erro?: string | null; foco?: boolean; placeholder?: string; ajuda?: string; opcional?: boolean; autoComplete?: string; mono?: boolean; maximo?: number }) {
  const [ver, setVer] = useState(false);
  return (
    <Campo
      id={id}
      rotulo={rotulo}
      aria-label={leitura}
      className={mono ? 'pc-entrada-mono' : ''}
      spellCheck={false}
      type={ver ? 'text' : 'password'}
      value={valor}
      onChange={(e) => mudar(e.target.value)}
      autoComplete={autoComplete ?? (nova ? 'new-password' : 'current-password')}
      minLength={nova ? SENHA_MINIMA : undefined}
      maxLength={maximo}
      required={!opcional}
      placeholder={placeholder}
      autoFocus={foco}
      erro={erro}
      certo={!!nova && valor.length >= SENHA_MINIMA && !erro}
      ajuda={nova && valor.length > 0 && valor.length < SENHA_MINIMA ? `Faltam ${SENHA_MINIMA - valor.length} caracteres.` : ajuda}
      depois={
        <Botao variante="fantasma" tamanho="p" className="pc-ver" icone={ver ? <EyeOff size={14} /> : <Eye size={14} />} onClick={() => setVer((v) => !v)} aria-pressed={ver} aria-controls={id}>
          {ver ? 'Esconder' : 'Mostrar'}
        </Botao>
      }
    />
  );
}
