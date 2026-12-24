// O programa da média nas quatro linguagens, cortado em pedaços com nome. O pedaço que tem o mesmo nome é o que
// anda de um lugar para o outro quando a linguagem muda. gerar-dados.mjs confere que os pedaços juntos dão os arquivos
// de trechos/.
window.PROGRAMAS = {
  java: [
    [0, [['casca1', 'public class Media {']]],
    [1, [['casca2', 'public static void main(String[] args) {']]],
    [2, [['tipo1', 'double[] '], ['a', 'notas = '], ['abre', '{'], ['valores', '7.0, 8.5, 5.5'], ['fecha', '}'], ['pv1', ';']]],
    [2, [['tipo2', 'double '], ['b', 'soma = 0.0'], ['pv3', ';']]],
    [2, [['para', 'for ('], ['tipo3', 'double '], ['nota', 'nota '], ['em', ': '], ['notas', 'notas'], ['chave', ') {']]],
    [3, [['c', 'soma += nota'], ['pv4', ';']]],
    [2, [['fim', '}']]],
    [2, [['escreva', 'System.out.println('], ['media', '"Média: '], ['junta', '" + '], ['conta', 'soma / 3'], ['pv2', ');']]],
    [1, [['casca3', '}']]],
    [0, [['casca4', '}']]],
  ],
  gandr: [
    [0, [['tipo1', 'var '], ['a', 'notas = '], ['abre', '['], ['valores', '7.0, 8.5, 5.5'], ['fecha', ']'], ['pv1', ';']]],
    [0, [['tipo2', 'var '], ['b', 'soma = 0.0'], ['pv3', ';']]],
    [0, [['para', 'para cada '], ['nota', 'nota '], ['em', 'em '], ['notas', 'notas'], ['chave', ' {']]],
    [1, [['c', 'soma += nota'], ['pv4', ';']]],
    [0, [['fim', '}']]],
    [0, [['escreva', 'escreva('], ['media', '"Média: '], ['junta', '${'], ['conta', 'soma / 3'], ['aspas', '}"'], ['pv2', ');']]],
  ],
  cs: [
    [0, [['casca1', 'class Media {']]],
    [1, [['casca2', 'static void Main() {']]],
    [2, [['tipo1', 'double[] '], ['a', 'notas = '], ['abre', '{'], ['valores', '7.0, 8.5, 5.5'], ['fecha', '}'], ['pv1', ';']]],
    [2, [['tipo2', 'double '], ['b', 'soma = 0.0'], ['pv3', ';']]],
    [2, [['para', 'foreach ('], ['tipo3', 'double '], ['nota', 'nota '], ['em', 'in '], ['notas', 'notas'], ['chave', ') {']]],
    [3, [['c', 'soma += nota'], ['pv4', ';']]],
    [2, [['fim', '}']]],
    [2, [['escreva', 'System.Console.WriteLine('], ['media', '"Média: '], ['junta', '" + '], ['conta', 'soma / 3'], ['pv2', ');']]],
    [1, [['casca3', '}']]],
    [0, [['casca4', '}']]],
  ],
  python: [
    [0, [['a', 'notas = '], ['abre', '['], ['valores', '7.0, 8.5, 5.5'], ['fecha', ']']]],
    [0, [['b', 'soma = 0.0']]],
    [0, [['para', 'for '], ['nota', 'nota '], ['em', 'in '], ['notas', 'notas'], ['chave', ':']]],
    [1, [['c', 'soma += nota']]],
    [0, [['escreva', 'print('], ['media', 'f"Média: '], ['junta', '{'], ['conta', 'soma / 3'], ['aspas', '}"'], ['pv2', ')']]],
  ],
};
