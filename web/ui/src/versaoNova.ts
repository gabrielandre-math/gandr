// Aviso de versão nova, só no app de computador (o editor web já é sempre o
// último). Quem pergunta ao GitHub é o app, em Rust (desktop/src-tauri/src/versao.rs):
// uma vez por dia, sem mandar nada do aluno, e nunca no modo prova.

import { invoke } from '@tauri-apps/api/core';
import { toast } from 'sonner';
import { ler } from './estado';
import { NATIVO } from './nativo';
import { lembrar, recordar } from './util';

const UM_DIA = 24 * 60 * 60 * 1000;
const ULTIMA_VEZ = 'gandr.versao.olhada';

/** Já passou um dia desde a última pergunta? (Um relógio que voltou também conta.) */
export function horaDeOlhar(ultima: string | null, agora: number): boolean {
  const u = Number(ultima);
  return !u || agora - u >= UM_DIA || agora < u;
}

export async function procurarVersaoNova(agora = Date.now()) {
  if (!NATIVO || !ler().preferencias.avisarVersaoNova || ler().iaProva) return;
  if (!horaDeOlhar(recordar(ULTIMA_VEZ), agora)) return;
  lembrar(ULTIMA_VEZ, String(agora));
  const nova = await invoke<string | null>('versao_nova').catch(() => null);
  if (!nova || ler().iaProva) return;
  toast(`Nova versão do Gandr: ${nova}`, {
    id: 'versao-nova',
    description: 'Instale por cima da atual. Seus programas não são apagados.',
    duration: Infinity,
    closeButton: true,
    action: { label: 'Baixar', onClick: () => void invoke('versao_nova_abrir').catch(() => {}) },
  });
}
