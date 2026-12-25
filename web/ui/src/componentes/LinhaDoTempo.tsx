// A linha do tempo do passo a passo, a mesma na Memória e no Fluxo: andar um
// passo, ir às pontas, tocar sozinho na velocidade escolhida, pular para a
// próxima parada (linha marcada ou pausar()) e arrastar a barra.
import * as Slider from '@radix-ui/react-slider';
import { SkipBack, StepBack, StepForward, SkipForward, Play, Pause, Check, ChevronsLeft, ChevronsRight } from 'lucide-react';
import { useEstado, VELOCIDADES } from '../estado';
import * as c from '../controle';
import { BotaoIcone, Botao, Dica, MenuRaiz, MenuGatilho, MenuConteudo, MenuItem, MenuRotulo } from './ui';

const fmt = (x: number) => x.toLocaleString('pt-BR');

/** O rótulo do passo: "Passo 3 de 40, linha 7" ou "Fim (passo 40 de 40)". */
export function rotuloDoPasso(i: number, n: number, truncado: boolean | undefined, linha?: number) {
  const total = truncado ? `${fmt(n - 1)}+` : fmt(n);
  return i === n - 1 ? `Fim (passo ${fmt(i + 1)} de ${total})` : `Passo ${fmt(i + 1)} de ${total}${linha ? `, linha ${linha}` : ''}`;
}

export function LinhaDoTempo({ prefixo, linha }: { prefixo: string; linha?: number }) {
  const rastro = useEstado((s) => s.rastro);
  const passo = useEstado((s) => s.passo);
  const tocando = useEstado((s) => s.tocando);
  const velocidade = useEstado((s) => s.preferencias.velocidade);
  const paradas = useEstado((s) => s.paradas);
  if (!rastro || !rastro.total) return null;
  const n = rastro.total;
  const i = Math.max(0, Math.min(passo, n - 1));
  const rotulo = rotuloDoPasso(i, n, rastro.truncado, linha);
  const dicaParada = paradas ? 'linha marcada ou pausar()' : 'pausar() ou linha marcada com F9';
  return (
    <div className="linha-tempo">
      <div className="controles-tempo">
        <BotaoIcone rotulo="Primeiro passo" teclas={['Home']} icone={<SkipBack size={15} />} onClick={() => c.irParaPasso(rastro.primeiro)} disabled={i <= rastro.primeiro} id={`${prefixo}Inicio`} />
        <BotaoIcone rotulo={`Parada anterior (${dicaParada})`} teclas={['Shift', 'F8']} icone={<ChevronsLeft size={15} />} onClick={() => void c.irParaParada(true)} disabled={i <= rastro.primeiro} id={`${prefixo}ParadaAntes`} />
        <BotaoIcone rotulo="Passo anterior" teclas={['←']} icone={<StepBack size={15} />} onClick={() => c.andarPasso(-1)} disabled={i <= rastro.primeiro} id={`${prefixo}Voltar`} />
        <BotaoIcone
          rotulo={tocando ? 'Pausar' : 'Reproduzir'}
          teclas={['Espaço']}
          variante="secundario"
          className="bt-tocar"
          icone={tocando ? <Pause size={15} fill="currentColor" /> : <Play size={15} fill="currentColor" />}
          onClick={c.alternarReproducao}
          id={`${prefixo}Tocar`}
        />
        <BotaoIcone rotulo="Próximo passo" teclas={['→']} icone={<StepForward size={15} />} onClick={() => c.andarPasso(1)} disabled={i === n - 1} id={`${prefixo}Avancar`} />
        <BotaoIcone rotulo={`Próxima parada (${dicaParada})`} teclas={['F8']} icone={<ChevronsRight size={15} />} onClick={() => void c.irParaParada(false)} disabled={i === n - 1} id={`${prefixo}ParadaDepois`} />
        <BotaoIcone rotulo="Último passo" teclas={['End']} icone={<SkipForward size={15} />} onClick={() => c.irParaPasso(n - 1)} disabled={i === n - 1} id={`${prefixo}Fim`} />
        <MenuRaiz>
          <Dica texto="Velocidade da reprodução">
            <MenuGatilho asChild>
              <Botao variante="fantasma" className="bt-velocidade" id={`${prefixo}Velocidade`} aria-label={`Velocidade: ${velocidade} passos por segundo`}>
                {velocidade}/s
              </Botao>
            </MenuGatilho>
          </Dica>
          <MenuConteudo>
            <MenuRotulo>Passos por segundo</MenuRotulo>
            {VELOCIDADES.map((v) => (
              <MenuItem key={v} icone={v === velocidade ? <Check size={14} /> : null} aoEscolher={() => c.mudarVelocidade(v)}>
                {v === 1 ? '1 passo' : `${v} passos`}
              </MenuItem>
            ))}
          </MenuConteudo>
        </MenuRaiz>
      </div>
      <Slider.Root
        className="trilha-tempo"
        min={0}
        max={n - 1}
        step={1}
        value={[i]}
        onValueChange={([v]) => {
          c.pararReproducao();
          c.irParaPasso(v);
        }}
        aria-label="Linha do tempo"
      >
        <Slider.Track className="trilha-fundo">
          <Slider.Range className="trilha-feita" />
        </Slider.Track>
        <Slider.Thumb className="trilha-pegador" id={`${prefixo}Barra`} aria-valuetext={rotulo} />
      </Slider.Root>
      <span className="rotulo-passo" id={`${prefixo}Rotulo`} aria-live="polite">
        {rotulo}
      </span>
    </div>
  );
}
