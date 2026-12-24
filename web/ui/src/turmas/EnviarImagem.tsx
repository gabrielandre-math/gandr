// Escolher, arrastar ou colar uma imagem e ajustar antes de enviar: a foto
// num círculo, a capa numa faixa larga (arrastando para posicionar e com o
// zoom) e a logo, que perde a margem sozinha e aparece no claro e no escuro.
import { useEffect, useRef, useState, type ReactNode } from 'react';
import * as Slider from '@radix-ui/react-slider';
import { motion } from 'motion/react';
import { ImagePlus } from 'lucide-react';
import { Botao, Janela, useAcao, TextoDaAcao } from '../componentes/ui';
import { ACEITA, aparar, corDaLogo, enquadrar, lerImagem, paraEnviar, someNoEscuro, type Enquadre } from './imagens';

export type Formato = 'foto' | 'capa' | 'logo';

const SAIDA = { foto: [512, 512], capa: [1800, 600] } as const;

export interface Enviada {
  dados: string;
  /** Na logo, a cor sugerida tirada dela e se ela some no escuro. */
  cor?: string | null;
  someNoEscuro?: boolean;
  /** Na capa, onde fica o centro vertical (0 a 1), para recortar o cartão. */
  y?: number;
}

/** Área para soltar ou escolher a imagem; abre o ajuste e chama `enviar`. */
export function EnviarImagem({ formato, enviar, children, rotulo }: { formato: Formato; enviar: (e: Enviada) => Promise<void>; children?: ReactNode; rotulo?: string }) {
  const entrada = useRef<HTMLInputElement>(null);
  const [img, setImg] = useState<HTMLImageElement | null>(null);
  const [erro, setErro] = useState('');
  const [sobre, setSobre] = useState(false);
  const abrir = async (f?: File | Blob | null) => {
    if (!f) return;
    setErro('');
    try {
      setImg(await lerImagem(f));
    } catch (e) {
      setErro((e as Error).message);
    }
  };
  return (
    <div
      className={`env ${sobre ? 'sobre' : ''}`}
      onDragOver={(e) => {
        e.preventDefault();
        setSobre(true);
      }}
      onDragLeave={() => setSobre(false)}
      onDrop={(e) => {
        e.preventDefault();
        setSobre(false);
        void abrir(e.dataTransfer.files[0]);
      }}
      onPaste={(e) => {
        const f = [...e.clipboardData.files][0];
        if (f) {
          e.preventDefault();
          void abrir(f);
        }
      }}
    >
      {children}
      <div className="env-acoes">
        <Botao tamanho="p" icone={<ImagePlus size={14} />} onClick={() => entrada.current?.click()}>
          {rotulo ?? 'Escolher imagem'}
        </Botao>
        <span className="env-dica">ou arraste e solte, ou cole aqui</span>
      </div>
      {erro && <p className="ms-erro env-erro">{erro}</p>}
      <input
        ref={entrada}
        type="file"
        accept={ACEITA}
        hidden
        onChange={(e) => {
          void abrir(e.target.files?.[0]);
          e.target.value = '';
        }}
      />
      {img && <Ajuste formato={formato} img={img} fechar={() => setImg(null)} enviar={enviar} />}
    </div>
  );
}

function Ajuste({ formato, img, fechar, enviar }: { formato: Formato; img: HTMLImageElement; fechar: () => void; enviar: (e: Enviada) => Promise<void> }) {
  const acao = useAcao();
  if (formato === 'logo') return <AjusteDaLogo img={img} fechar={fechar} enviar={enviar} />;
  return <AjusteDoRecorte formato={formato} img={img} fechar={fechar} enviar={enviar} acao={acao} />;
}

function AjusteDoRecorte({ formato, img, fechar, enviar, acao }: { formato: 'foto' | 'capa'; img: HTMLImageElement; fechar: () => void; enviar: (e: Enviada) => Promise<void>; acao: ReturnType<typeof useAcao> }) {
  const [e, setE] = useState<Enquadre>({ x: 0, y: 0, zoom: 1 });
  const quadro = useRef<HTMLDivElement>(null);
  const arrasto = useRef<{ px: number; py: number; e: Enquadre } | null>(null);
  const [w, h] = SAIDA[formato];
  const url = img.src;
  // até onde dá para arrastar sem mostrar borda vazia
  const limite = (z: number) => {
    const lw = img.naturalWidth || img.width;
    const lh = img.naturalHeight || img.height;
    const escala = Math.max(w / lw, h / lh) * z;
    return { x: Math.max(0, (lw * escala - w) / 2 / (lw * escala)), y: Math.max(0, (lh * escala - h) / 2 / (lh * escala)) };
  };
  const prender = (n: Enquadre) => {
    const l = limite(n.zoom);
    return { zoom: n.zoom, x: Math.max(-l.x, Math.min(l.x, n.x)), y: Math.max(-l.y, Math.min(l.y, n.y)) };
  };
  const salvar = () =>
    acao.rodar(async () => {
      const c = enquadrar(img, w, h, e, formato === 'foto' ? '#ffffff' : undefined);
      const { dados } = await paraEnviar(c, 'image/jpeg', formato === 'foto' ? 0.88 : 0.82);
      // na capa, o centro vertical do que ficou visível na imagem original
      await enviar({ dados, y: formato === 'capa' ? Math.min(1, Math.max(0, 0.5 - e.y)) : undefined });
      setTimeout(fechar, 500);
    });
  const lw = img.naturalWidth || img.width;
  const lh = img.naturalHeight || img.height;
  const caixa = quadro.current?.getBoundingClientRect();
  const qw = caixa?.width ?? (formato === 'foto' ? 280 : 560);
  const qh = (qw * h) / w;
  const escala = Math.max(qw / lw, qh / lh) * e.zoom;
  return (
    <Janela aberta aoFechar={fechar} titulo={formato === 'foto' ? 'Ajustar a foto' : 'Ajustar a capa'} descricao="Arraste a imagem para posicionar e use o zoom." larga={formato === 'capa'} acoes={
      <>
        <Botao variante="fantasma" onClick={fechar}>
          Cancelar
        </Botao>
        <Botao variante="primario" onClick={() => void salvar()} disabled={acao.andando}>
          <TextoDaAcao estado={acao.estado} certo="Salva">
            {formato === 'foto' ? 'Usar esta foto' : 'Usar esta capa'}
          </TextoDaAcao>
        </Botao>
      </>
    }>
      <div
        ref={quadro}
        className={`env-quadro env-${formato}`}
        style={{ aspectRatio: `${w} / ${h}` }}
        onPointerDown={(ev) => {
          (ev.target as HTMLElement).setPointerCapture(ev.pointerId);
          arrasto.current = { px: ev.clientX, py: ev.clientY, e };
        }}
        onPointerMove={(ev) => {
          const a = arrasto.current;
          if (!a) return;
          setE(prender({ ...a.e, x: a.e.x + (ev.clientX - a.px) / (lw * escala), y: a.e.y + (ev.clientY - a.py) / (lh * escala) }));
        }}
        onPointerUp={() => (arrasto.current = null)}
        onKeyDown={(ev) => {
          const p = 0.02;
          const m: Record<string, [number, number]> = { ArrowLeft: [-p, 0], ArrowRight: [p, 0], ArrowUp: [0, -p], ArrowDown: [0, p] };
          if (m[ev.key]) {
            ev.preventDefault();
            setE(prender({ ...e, x: e.x + m[ev.key][0], y: e.y + m[ev.key][1] }));
          }
        }}
        tabIndex={0}
        role="application"
        aria-label="Imagem: arraste ou use as setas para posicionar"
      >
        <img
          src={url}
          alt=""
          draggable={false}
          style={{ width: lw * escala, height: lh * escala, left: (qw - lw * escala) / 2 + e.x * lw * escala, top: (qh - lh * escala) / 2 + e.y * lh * escala }}
        />
        {formato === 'foto' && <span className="env-circulo" aria-hidden />}
        {formato === 'capa' && <span className="env-area-texto" aria-hidden>o nome da turma fica aqui</span>}
      </div>
      <label className="env-zoom">
        <span>Zoom</span>
        <Slider.Root className="env-slider" min={1} max={3} step={0.01} value={[e.zoom]} onValueChange={([z]) => setE(prender({ ...e, zoom: z }))} aria-label="Zoom">
          <Slider.Track className="env-trilha">
            <Slider.Range className="env-faixa" />
          </Slider.Track>
          <Slider.Thumb className="env-pegador" />
        </Slider.Root>
      </label>
      {acao.erro && <p className="ms-erro">{acao.erro}</p>}
    </Janela>
  );
}

function AjusteDaLogo({ img, fechar, enviar }: { img: HTMLImageElement; fechar: () => void; enviar: (e: Enviada) => Promise<void> }) {
  const acao = useAcao();
  const [pronta, setPronta] = useState<{ url: string; canvas: HTMLCanvasElement; cor: string | null; some: boolean } | null>(null);
  useEffect(() => {
    const c = aparar(img);
    setPronta({ url: c.toDataURL('image/png'), canvas: c, cor: corDaLogo(c), some: someNoEscuro(c) });
  }, [img]);
  const salvar = () =>
    acao.rodar(async () => {
      if (!pronta) return;
      const { dados, tamanho } = await paraEnviar(pronta.canvas, 'image/png');
      if (tamanho > 700 * 1024) throw new Error('A logo ficou grande demais (mais de 700 KB). Tente uma versão mais simples.');
      await enviar({ dados, cor: pronta.cor, someNoEscuro: pronta.some });
      setTimeout(fechar, 500);
    });
  return (
    <Janela aberta aoFechar={fechar} larga titulo="Conferir a logo" descricao="A margem em volta sai sozinha. Veja como ela fica nos dois temas." acoes={
      <>
        <Botao variante="fantasma" onClick={fechar}>
          Cancelar
        </Botao>
        <Botao variante="primario" onClick={() => void salvar()} disabled={!pronta || acao.andando}>
          <TextoDaAcao estado={acao.estado} certo="Salva">
            Usar esta logo
          </TextoDaAcao>
        </Botao>
      </>
    }>
      {pronta && (
        <motion.div className="env-logos" initial={{ opacity: 0 }} animate={{ opacity: 1 }}>
          <div className="env-logo-claro">
            <img src={pronta.url} alt="A logo no tema claro" />
          </div>
          <div className="env-logo-escuro">
            <img src={pronta.url} alt="A logo no tema escuro" />
          </div>
        </motion.div>
      )}
      {pronta?.some && <p className="ms-aviso-linha">No tema escuro esta logo quase some. Depois de salvar, envie uma versão clara para o escuro.</p>}
      {acao.erro && <p className="ms-erro">{acao.erro}</p>}
    </Janela>
  );
}
