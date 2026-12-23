// O texto de um relato de problema e o endereço que abre o GitHub com ele preenchido. Sem nome, conta nem nada
// que identifique a pessoa: só o que ela escreveu, a versão, o navegador, o último erro e, se ela quiser, o código.

export const PAGINA_DE_RELATOS = 'https://github.com/gabrielandre-math/gandr/issues/new';
/** O GitHub recusa endereços a partir de uns 8 mil caracteres. */
const MAXIMO = 7000;

export interface Relato {
  texto: string;
  versao: string;
  onde: string;
  navegador: string;
  tela: string;
  erro: string;
  exercicio: string;
  arquivo: string;
  codigo: string;
}

export function textoDoRelato(r: Relato, codigo = r.codigo) {
  const partes = [`**O que aconteceu**\n\n${r.texto.trim() || '(escreva aqui)'}`];
  const dados = [`- Gandr ${r.versao || 'que não carregou'}, ${r.onde}`, `- ${r.navegador}`, `- Tela de ${r.tela}`];
  if (r.exercicio) dados.push(`- Exercício: ${r.exercicio}`);
  if (r.erro) dados.push(`- Último erro: ${r.erro}`);
  partes.push(dados.join('\n'));
  // um código com três crases dentro pede uma cerca maior
  const cerca = '`'.repeat(Math.max(3, ...[...codigo.matchAll(/`+/g)].map((m) => m[0].length + 1)));
  if (codigo.trim()) partes.push(`**${r.arquivo}**\n\n${cerca}\n${codigo.replace(/\s+$/, '')}\n${cerca}`);
  return partes.join('\n\n') + '\n';
}

export function linkDoRelato(r: Relato): { endereco: string; cortado: boolean } {
  const titulo = r.texto.trim().split('\n')[0].slice(0, 80) || 'Problema no editor';
  const montar = (codigo: string) => `${PAGINA_DE_RELATOS}?title=${encodeURIComponent(titulo)}&body=${encodeURIComponent(textoDoRelato(r, codigo))}`;
  const inteiro = montar(r.codigo);
  if (inteiro.length <= MAXIMO) return { endereco: inteiro, cortado: false };
  const curto = montar(r.codigo ? '(cole aqui o texto copiado do editor)' : '');
  // sem espaço nem para o que a pessoa escreveu: abre só com o título
  return { endereco: curto.length <= MAXIMO ? curto : `${PAGINA_DE_RELATOS}?title=${encodeURIComponent(titulo)}`, cortado: true };
}
