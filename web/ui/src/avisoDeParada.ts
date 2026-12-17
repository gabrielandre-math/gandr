import { toast } from 'sonner';

/**
 * O aviso de onde o passo a passo parou. Tem sempre o mesmo id, então um novo
 * troca o que está na tela em vez de empilhar: F8 apertado várias vezes
 * seguidas mostra só a parada atual.
 */
export const ID_DO_AVISO_DE_PARADA = 'parada';

export function avisoDeParada(texto: string, ms = 2500) {
  toast(texto, { duration: ms, id: ID_DO_AVISO_DE_PARADA });
}
