// O que o editor ensina ao completar: quando usar cada palavra e função mais comum, com um
// exemplo de uma linha, e as palavras que a pessoa traz de outras linguagens com a forma do
// Gandr. Cada exemplo é um programa que compila (web/testes/sugestoes.mjs confere).

export interface Ensino {
  /** Quando usar, numa frase curta. */
  uso: string;
  /** Uma linha que compila sozinha. */
  exemplo: string;
}

const e = (uso: string, exemplo: string): Ensino => ({ uso, exemplo });

/** Palavras, funções e trechos, pelo nome que aparece na lista. */
export const ENSINO: Record<string, Ensino> = {
  escreva: e('Para mostrar um resultado ou uma mensagem na tela.', 'escreva("Total:", 3 + 4);'),
  leia: e('Para pegar o que a pessoa digita. O que chega é um texto.', 'var nome = leia("Seu nome: ");'),
  tamanho: e('Para saber quantas letras tem um texto ou quantos itens tem um vetor.', 'escreva(tamanho("abacate"));'),
  inteiro: e('Para transformar um texto digitado num número sem vírgula.', 'var idade = inteiro("18");'),
  real: e('Para transformar um texto num número com casas decimais.', 'var preco = real("4.50");'),
  texto: e('Para juntar um número com um texto.', 'escreva("nota " + texto(10));'),
  logico: e('Para guardar uma resposta de sim ou não.', 'var aprovado: logico = 8 > 7;'),
  caractere: e('Para descobrir a letra de um código, ou guardar uma letra só.', 'escreva(caractere(65));'),
  formatar: e('Para mostrar dinheiro ou média com as casas certas e vírgula.', 'escreva(formatar(7.5, casas: 2));'),
  arredondar: e('Para diminuir as casas de um número sem virar texto.', 'escreva(arredondar(7.456, 1));'),
  raiz: e('Para calcular a raiz quadrada, como na fórmula de Bhaskara.', 'escreva(raiz(81));'),
  potencia: e('Para elevar um número a outro. O operador ** faz o mesmo.', 'escreva(potencia(2, 10));'),
  absoluto: e('Para tirar o sinal de menos, como na distância entre dois números.', 'escreva(absoluto(3 - 10));'),
  maximo: e('Para achar o maior entre alguns valores ou dentro de um vetor.', 'escreva(maximo(4, 9, 2));'),
  minimo: e('Para achar o menor entre alguns valores ou dentro de um vetor.', 'escreva(minimo([4, 9, 2]));'),
  somar: e('Para somar os números de um vetor.', 'escreva(somar([10, 20, 30]));'),
  vetor: e('Para criar um vetor de um tamanho conhecido, já preenchido.', 'var notas = vetor(5, 0);'),
  intervalo: e('Para criar uma sequência de números, sem incluir o último.', 'para i em intervalo(0, 3) { escreva(i); }'),
  aleatorio: e('Para sortear um número, um item ou a ordem de uma lista.', 'escreva(aleatorio.inteiro(1, 6));'),
  aleatorioEntre: e('Para sortear um número, como num dado.', 'escreva(aleatorioEntre(1, 6));'),
  ordenado: e('Para ter uma cópia em ordem, sem mexer no vetor original.', 'escreva(ordenado([3, 1, 2]));'),
  ordenar: e('Para pôr o próprio vetor em ordem.', 'var v = [3, 1, 2]; ordenar(v);'),
  mapear: e('Para criar outro vetor trocando cada item por uma conta com ele.', 'escreva(mapear([1, 2, 3], x => x * 10));'),
  filtrar: e('Para pegar só os itens que atendem a uma condição.', 'escreva(filtrar([4, 7, 9], n => n >= 7));'),
  conjunto: e('Para guardar itens sem repetição.', 'escreva(conjunto([1, 1, 2]));'),
  dicionario: e('Para guardar valores com um nome para cada um.', 'var notas: dicionario<texto, real> = {"Ana": 9.5};'),

  var: e('Para dar nome a um valor que pode mudar.', 'var pontos = 0;'),
  const: e('Para guardar um valor que não muda.', 'const MAXIMO = 10;'),
  se: e('Para fazer algo só quando a condição é verdadeira.', 'se 7 >= 6 { escreva("passou"); }'),
  'se senao': e('Para escolher entre dois caminhos.', 'se 5 >= 6 { escreva("passou"); } senao { escreva("recuperação"); }'),
  senao: e('Para dizer o que fazer quando a condição do se é falsa.', 'se 5 >= 6 { escreva("passou"); } senao { escreva("recuperação"); }'),
  enquanto: e('Para repetir enquanto uma condição for verdadeira.', 'var n = 3; enquanto n > 0 { n = n - 1; }'),
  para: e('Para repetir com um contador ou passar por cada item.', 'para i de 1 ate 3 { escreva(i); }'),
  'para de ate': e('Para repetir um número certo de vezes. O último número entra.', 'para i de 1 ate 3 { escreva(i); }'),
  'para cada': e('Para passar por cada item de um vetor ou cada letra de um texto.', 'para cada nome em ["Ana", "Rui"] { escreva(nome); }'),
  cada: e('Para passar por cada item de um vetor ou cada letra de um texto.', 'para cada nome em ["Ana", "Rui"] { escreva(nome); }'),
  ate: e('Para dizer o último valor do contador, que também entra na repetição.', 'para i de 1 ate 3 { escreva(i); }'),
  passo: e('Para o contador pular de dois em dois, ou voltar com um número negativo.', 'para i de 10 ate 0 passo -2 { escreva(i); }'),
  em: e('Para dizer de onde vêm os itens, ou perguntar se algo está numa lista.', 'escreva(3 em [1, 2, 3]);'),
  repita: e('Para repetir pelo menos uma vez e testar só no fim.', 'var n = 0; repita { n = n + 1; } ate n == 3;'),
  escolha: e('Para comparar um valor com várias opções.', 'escolha 2 { caso 1: escreva("um"); padrao: escreva("outro"); }'),
  caso: e('Para cada opção do escolha.', 'escolha 1 { caso 1: escreva("um"); padrao: escreva("outro"); }'),
  padrao: e('Para dizer o que fazer quando nenhum caso serve.', 'escolha 9 { caso 1: escreva("um"); padrao: escreva("outro"); }'),
  sustar: e('Para sair do laço antes da hora.', 'para i de 1 ate 9 { se i == 3 { sustar; } }'),
  continua: e('Para pular para a próxima volta do laço.', 'para i de 1 ate 4 { se i == 2 { continua; } escreva(i); }'),
  funcao: e('Para dar nome a um pedaço do programa e usar de novo.', 'funcao dobro(x: inteiro): inteiro { retorna x * 2; }'),
  retorna: e('Para devolver o resultado da função a quem chamou.', 'funcao dobro(x: inteiro): inteiro { retorna x * 2; }'),
  verdadeiro: e('Para guardar ou devolver o valor verdadeiro.', 'var ligado = verdadeiro;'),
  falso: e('Para guardar ou devolver o valor falso.', 'var achou = falso;'),
  nulo: e('Para dizer que ainda não há valor. O tipo leva um ? no fim.', 'var melhor: inteiro? = nulo;'),
  e: e('Para exigir que as duas condições sejam verdadeiras.', 'escreva(5 > 1 e 5 < 10);'),
  ou: e('Para aceitar quando pelo menos uma das condições é verdadeira.', 'escreva(5 < 1 ou 5 < 10);'),
  nao: e('Para inverter uma condição.', 'escreva(nao falso);'),
  contem: e('Para perguntar se um texto ou uma lista tem algo.', 'escreva("banana" contem "nan");'),
  classe: e('Para juntar dados e funções num tipo novo, como Conta ou Aluno.', 'classe Conta { saldo: real = 0.0; }'),
  construtor: e('Para receber os dados de um objeto quando ele é criado.', 'classe Aluno { nome: texto; construtor(nome: texto) { isto.nome = nome; } }'),
  novo: e('Para criar um objeto a partir de uma classe.', 'classe Conta { saldo: real = 0.0; } var c = novo Conta();'),
  isto: e('Para usar os campos e métodos do próprio objeto dentro da classe.', 'classe Conta { saldo: real = 0.0; zerar() { isto.saldo = 0.0; } }'),
  herda: e('Para uma classe começar com tudo o que a outra já tem.', 'classe Animal { } classe Gato herda Animal { }'),
  implementa: e('Para dizer que a classe tem os métodos da interface.', 'interface Som { tocar(); } classe Sino implementa Som { tocar() { escreva("blem"); } }'),
  interface: e('Para listar os métodos que várias classes precisam ter.', 'interface Forma { area(): real; }'),
  registro: e('Para juntar poucos dados que não mudam.', 'registro Ponto { x: inteiro, y: inteiro }'),
  enumeracao: e('Para criar um tipo com uma lista curta de valores possíveis.', 'enumeracao Cor { Vermelho, Verde, Azul }'),
  privado: e('Para que só a própria classe use o campo ou o método.', 'classe Conta { privado saldo: real = 0.0; }'),
  estatico: e('Para um campo ou método compartilhado por todos os objetos da classe.', 'classe Conta { estatico total: inteiro = 0; }'),
  'tente pegue': e('Para o programa não parar quando algo dá errado.', 'tente { escreva(inteiro("dez")); } pegue (erro) { escreva("digite um número"); }'),
  tente: e('Para o programa não parar quando algo dá errado.', 'tente { escreva(inteiro("dez")); } pegue (erro) { escreva("digite um número"); }'),
  pegue: e('Para dizer o que fazer quando o bloco do tente dá erro.', 'tente { escreva(inteiro("dez")); } pegue (erro) { escreva("digite um número"); }'),
  falhar: e('Para avisar que um valor não serve e parar ali.', 'se 1 > 2 { falhar novo ErroDeValor("idade negativa"); }'),
  importar: e('Para usar funções de outro arquivo ou de um módulo pronto.', 'importar { raiz } de matematica;'),
};

/** Membros da biblioteca, depois do ponto. */
export const ENSINO_MEMBROS: Record<string, Ensino> = {
  tamanho: e('Para saber quantas letras ou quantos itens há.', 'escreva([5, 8].tamanho());'),
  adicionar: e('Para pôr mais um item no fim.', 'var v = [1, 2]; v.adicionar(3);'),
  remover: e('Para tirar um item da lista.', 'var v = [5, 8]; v.remover(8);'),
  removerUltimo: e('Para tirar o último item e usar o valor dele.', 'var v = [5, 8]; escreva(v.removerUltimo());'),
  inserir: e('Para pôr um item no meio, na posição que você disser.', 'var v = [1, 3]; v.inserir(1, 2);'),
  contem: e('Para perguntar se o valor está ali.', 'escreva([5, 8].contem(8));'),
  vazio: e('Para saber se está vazio.', 'escreva("".vazio());'),
  maiusculo: e('Para comparar respostas sem depender de como a pessoa digitou.', 'escreva("sim".maiusculo());'),
  minusculo: e('Para comparar respostas sem depender de como a pessoa digitou.', 'escreva("SIM".minusculo());'),
  aparar: e('Para tirar os espaços que sobraram no começo e no fim.', 'escreva("  oi ".aparar());'),
  dividir: e('Para separar um texto em partes.', 'escreva("3 5 8".dividir(" "));'),
  juntar: e('Para juntar os itens num texto só, com um separador entre eles.', 'escreva(["a", "b"].juntar(", "));'),
  substituir: e('Para trocar um pedaço do texto por outro.', 'escreva("gato".substituir("g", "p"));'),
  mapear: e('Para criar outro vetor trocando cada item por uma conta com ele.', 'escreva([1, 2].mapear(x => x * 10));'),
  filtrar: e('Para pegar só os itens que atendem a uma condição.', 'escreva([4, 9].filtrar(n => n > 5));'),
  ordenar: e('Para pôr o próprio vetor em ordem.', 'var v = [3, 1]; v.ordenar();'),
  chaves: e('Para passar pelos nomes guardados num dicionário.', 'escreva({"Ana": 9}.chaves());'),
  valores: e('Para passar pelos valores guardados num dicionário.', 'escreva({"Ana": 9}.valores());'),
  inteiro: e('Para ler um número inteiro. Se vier outra coisa, ele pergunta de novo.', 'var idade = leia.inteiro("Idade: ");'),
  real: e('Para ler um número com casas decimais.', 'var altura = leia.real("Altura: ");'),
};

/** O texto da ajuda de um item, em markdown. */
export function ensinar(rotulo: string, membro: boolean): string {
  const x = (membro ? ENSINO_MEMBROS : ENSINO)[rotulo];
  return x ? `**Quando usar:** ${x.uso}\n\n\`\`\`gandr\n${x.exemplo}\n\`\`\`` : '';
}

// ----- o que vem de outras linguagens ---------------------------------------------------------------

/** `[palavra, de onde vem, forma no Gandr]`; a forma é o rótulo da opção que já cabe no lugar. */
type DeFora = [string, string, string];

const lista = (t: string): DeFora[] =>
  t
    .trim()
    .split('\n')
    .map((l) => l.trim().split(/\s*\|\s*/) as DeFora);

export const DE_FORA: DeFora[] = lista(`
  print | Python | escreva
  println | Java | escreva
  printf | C | escreva
  System | Java | escreva
  Console | C# | escreva
  console | JavaScript | escreva
  WriteLine | C# | escreva
  cout | C++ | escreva
  escreval | VisuAlg | escreva
  escrever | Portugol | escreva
  input | Python | leia
  scanf | C | leia
  Scanner | Java | leia
  prompt | JavaScript | leia
  ReadLine | C# | leia
  if | Python, C# e Java | se
  elif | Python | senao
  else | Python, C# e Java | senao
  switch | C# e Java | escolha
  match | Python | escolha
  case | C# e Java | caso
  default | C# e Java | padrao
  while | Python, C# e Java | enquanto
  for | C# e Java | para de ate
  for | Python | para cada
  foreach | C# | para cada
  range | Python | para de ate
  do | C# e Java | repita
  break | Python, C# e Java | sustar
  interrompa | VisuAlg | sustar
  continue | Python, C# e Java | continua
  def | Python | funcao
  function | JavaScript | funcao
  void | C# e Java | funcao
  procedimento | VisuAlg | funcao
  return | Python, C# e Java | retorna
  retorne | VisuAlg | retorna
  let | JavaScript | var
  true | C# e Java | verdadeiro
  True | Python | verdadeiro
  false | C# e Java | falso
  False | Python | falso
  null | C# e Java | nulo
  None | Python | nulo
  undefined | JavaScript | nulo
  and | Python | e
  or | Python | ou
  not | Python | nao
  in | Python e C# | em
  this | C# e Java | isto
  self | Python | isto
  new | C# e Java | novo
  class | Python, C# e Java | classe
  extends | Java | herda
  implements | Java | implementa
  enum | C# e Java | enumeracao
  record | C# e Java | registro
  static | C# e Java | estatico
  private | C# e Java | privado
  public | C# e Java | publico
  protected | C# e Java | protegido
  abstract | C# e Java | abstrato
  import | Python e Java | importar
  using | C# | importar
  try | Python, C# e Java | tente pegue
  catch | C# e Java | pegue
  except | Python | pegue
  finally | Python, C# e Java | finalmente
  throw | C# e Java | falhar
  raise | Python | falhar
  string | C# e Java | texto
  str | Python | texto
  cadeia | Portugol | texto
  bool | Python e C# | logico
  boolean | Java | logico
  char | C# e Java | caractere
  len | Python | tamanho
  length | Java e JavaScript | tamanho
  abs | Python | absoluto
  sqrt | Python e Java | raiz
  raizq | VisuAlg | raiz
  pow | Python e Java | potencia
  max | Python | maximo
  min | Python | minimo
  round | Python | arredondar
  sum | Python | somar
  sorted | Python | ordenado
  random | Python | aleatorioEntre
  randi | VisuAlg | aleatorioEntre
  list | Python | vetor
  dict | Python | dicionario
`);

export const MEMBROS_DE_FORA: DeFora[] = lista(`
  append | Python | adicionar
  push | JavaScript | adicionar
  add | C# e Java | adicionar
  length | Java e JavaScript | tamanho
  size | Java | tamanho
  count | C# | tamanho
  len | Python | tamanho
  pop | Python e JavaScript | removerUltimo
  insert | Python e C# | inserir
  includes | JavaScript | contem
  contains | C# e Java | contem
  isEmpty | Java | vazio
  upper | Python | maiusculo
  toUpperCase | Java e JavaScript | maiusculo
  ToUpper | C# | maiusculo
  lower | Python | minusculo
  toLowerCase | Java e JavaScript | minusculo
  ToLower | C# | minusculo
  strip | Python | aparar
  trim | C# e Java | aparar
  split | Python, C# e Java | dividir
  join | Python, C# e Java | juntar
  replace | Python, C# e Java | substituir
  sort | Python, C# e Java | ordenar
  reverse | Python e C# | inverter
  map | JavaScript | mapear
  filter | JavaScript | filtrar
  keys | Python | chaves
  values | Python | valores
  nextInt | Java | inteiro
  randint | Python | inteiro
  choice | Python | escolher
  shuffle | Python | embaralhar
`);
