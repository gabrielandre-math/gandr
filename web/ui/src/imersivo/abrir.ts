// A porta do modo imersivo: quem usa carrega só este arquivo, e só na hora.
import './palco.css';
import { Palco, type OpcoesDoPalco } from './palco';
import type { Fonte } from './gravar';

export { fonteDe } from './gravar';

/** Abre a cena dentro de `onde`: por cima da página, ou no lugar dela com `embutido`. */
export const abrirPalco = (onde: HTMLElement, nome: string, fonte: Fonte, opcoes: OpcoesDoPalco) => new Palco(onde, nome, fonte, opcoes);
