// Peças pequenas usadas em todo o editor: botões, dica de atalho, menus.
import { forwardRef, type ButtonHTMLAttributes, type ReactNode } from 'react';
import * as Tooltip from '@radix-ui/react-tooltip';
import * as Menu from '@radix-ui/react-dropdown-menu';
import { Check, ChevronRight } from 'lucide-react';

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
