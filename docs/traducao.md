# Tradução para Python e JavaScript

`gandr traduzir` converte um programa Gandr em Python 3 ou em JavaScript (ES2020, para Node e navegador). A ideia é o aluno ver o mesmo algoritmo escrito na linguagem que vai encontrar depois da disciplina, com a mesma saída.

```
gandr traduzir programa.gandr --para python                 # grava em programa.py, ao lado
gandr traduzir programa.gandr --para javascript --saida js  # grava na pasta js/
gandr traduzir programa.gandr --para python --forçar        # traduz até o que não tem tradução fiel
gandr traduzir programa.alg                                 # sem --para: dialeto para Gandr, como antes
```

No editor web, o botão **Ver em Python/JS** mostra o arquivo aberto traduzido, com a mesma tradução da linha de comando.

## Como funciona

A tradução fica na crate `gandr_tradutores`, com o trait `Tradutor` e duas implementações (`Python` e `JavaScript`). Ela trabalha sobre a árvore já verificada: o verificador diz o tipo de cada expressão, a que declaração cada nome se refere e qual função da biblioteca cada chamada usa. Por isso o tradutor sabe, por exemplo, que `a / b` com dois inteiros é uma divisão real, que `v == w` entre vetores compara o conteúdo e que `t.tamanho()` num texto conta grafemas.

Cada tradução gera, além dos arquivos do programa, um módulo de apoio (`gandr_apoio.py` ou `gandr_apoio.js`, mais um `package.json` com `"type": "module"` no JavaScript). Ele tem as funções da biblioteca do Gandr com os mesmos nomes e o mesmo comportamento: `escreva`, `leia`, `formatar` (com vírgula decimal), os métodos de texto, vetor, dicionário e conjunto, `matemática`, `formatos`, `tempo`, `sistema`, regex, as classes de erro e a exibição de valores (`[1, 2]`, `{"a": 1}`, `(1, 2)`, `1..=5`, `verdadeiro`, reais com vírgula quando o Gandr usa vírgula).

Um programa com módulos vira vários arquivos: cada `importar { x } de "util/listas.gandr"` vira um `import` do arquivo traduzido correspondente (`util/listas.py` ou `util/listas.js`). Os arquivos de um pacote (`importar { x } de "cores"`) vão para `pacotes/<nome do pacote>/`, mesmo quando o pacote está no cache ou em outra pasta.

Nomes com acento continuam iguais (`média`, `ação`), porque Python 3 e JavaScript aceitam. Nomes que são palavras reservadas no destino ganham um `_` no fim (`lambda` vira `lambda_` no Python, `typeof` vira `typeof_` no JavaScript).

## O que é traduzido

| Recurso | Python | JavaScript |
|---|---|---|
| `inteiro`, `real` | `int`, `float` | `BigInt` (`1n`), `Number` |
| `/` entre inteiros e `%` | `gandr.divint`, `gandr.resto` (truncam para zero, como o Gandr) | `/` e `%` de `BigInt` |
| `/` com tipo só conhecido ao rodar | `gandr.div` (inteira se os dois forem `int`) | `gandr.div` (inteira se os dois forem `BigInt`) |
| `texto`, `caractere` | `str` (caractere é uma subclasse de `str`) | `string`, `gandr.Caractere` |
| interpolação `"${x}"` | f-string com `gandr.texto` quando o valor não é texto | template literal com `gandr.texto` |
| `se`, `enquanto`, `faça ... enquanto`, `repita ... até` | `while True` com `break` quando preciso | `do ... while` e laços nativos |
| `para i de 1 até n passo k`, `para cada` | `for` sobre `gandr.Intervalo` ou sobre a coleção | `for` clássico ou `for ... of` |
| rótulos, `sustar`, `continua` | bandeiras (o Python não tem rótulos) | rótulos nativos |
| laço como expressão (`sustar valor`, `senão`) | função interna | função interna |
| `escolha` com valores, faixas, tuplas, registros, variantes e guardas | cadeia de `if` com `gandr.é_variante` e testes de tipo | cadeia de `if` |
| funções com parâmetros padrão, nomeados e variádicos | `def f(a, b=10, *resto)`; nomeados viram argumentos por nome | parâmetros na ordem certa; nomeados são reordenados na chamada |
| funções anônimas e closures | `lambda` ou função interna com `nonlocal` | funções de seta |
| `memorizar` | `gandr.memorizar` | `gandr.memorizar` |
| vetores, dicionários, conjuntos, tuplas | `list`, `gandr.Dicionario`, `gandr.Conjunto`, `tuple` | `Array`, `gandr.Dicionario`, `gandr.Conjunto`, `gandr.Tupla` |
| intervalos, fatias, compreensões | `gandr.Intervalo`, `gandr.fatia`, compreensões do Python | `gandr.Intervalo`, `gandr.fatia`, laço que monta o vetor |
| opcionais, `?.`, `??` | `None` e testes `is None` | `null`, `?.` e `??` |
| classes, herança, `super` | classes com `gandr.Objeto` na raiz | classes com `gandr.Objeto` na raiz |
| interfaces, mesclas | classes base (herança múltipla do Python) | `gandr.implementar` copia os métodos e registra o tipo para `é` |
| genéricos | apagados (só existem na verificação) | apagados |
| propriedades (`obter`/`definir`), estáticos | `property` e atributos da classe | `get`/`set` e `static` |
| sobrecarga de operadores | métodos especiais (`__add__`, `__eq__`, `__lt__`, `__getitem__`...) | métodos `$soma`, `$igual`, `$índice`... chamados pelo tradutor |
| registros | classe com `gandr.Registro` (igualdade por valor, exibição `P(x: 1)`) | idem |
| enumerações com dados | classe com `gandr.Enumeração` e uma instância por variante | idem |
| exceções, hierarquia, `finalmente` | classes de erro do apoio, com o mesmo nome (`ErroDeÍndice`...) | idem |
| erros da própria máquina (índice, chave, divisão por zero, nulo) | convertidos para a classe de erro do Gandr no `pegue` | lançados com a mesma classe e mensagem |
| `tendo` | `try ... finally` que chama `finalizar()` | idem |
| módulos (`importar`, `exportar`, `como`) | `import` e `from ... import` | `import` e `export` |
| `escreva`, `leia` | `gandr.escreva`, `gandr.leia` (lê linhas da entrada) | idem (no Node, lê a entrada padrão sem esperar promessas) |

A tradução cobre bem mais do que os tradutores da outra linguagem: o tradutor de Python dela não traduz `fazer ... enquanto`, `falhar` nem `importar`, e nenhum dos dela traduz interfaces, extensões ou compreensões de lista.

## O que não é traduzido

Algumas construções só fazem sentido dentro do Gandr, porque dependem do contador de operações, do depurador ou da própria máquina. Elas dão o erro **E4001** e o programa não é traduzido:

- `medir`, `contarOperações`, `complexidade`, `memória()`, `coletarCiclos()`, `pausar()`;
- `ajuda()` e `refletir()`;
- os módulos `testes`, `teste` e `afirmar` (o corretor do Gandr);
- os desenhos (`desenhar`, `destacar` e o decorador `@visualizar`);
- `importar(...)` calculado durante a execução.

Com `--forçar`, cada uso vira um comentário (como instrução) ou uma chamada que lança `ErroNãoImplementado` (como valor), e o resto do programa é traduzido. A diretiva `#nível` dá só o aviso **W0401** e some da tradução.

Algumas partes da biblioteca ainda não têm versão no módulo de apoio e dão o erro **E4002**:

- `arquivos` (ler, escrever, `abrir` com `tendo`, caminhos);
- `formatos.csv`, `yaml`, `toml` e as leituras correspondentes;
- `matemática.fração`;
- `tempo.criarData`, datas, fusos, `duração` e `cronômetro`;
- `sistema.argumento`, `argumentosNomeados`, `arquitetura`, `executar`, `variáveis`;
- `decimal`;
- os módulos `estruturas` e `algoritmos`, escritos em Gandr (o programa que os importa não é traduzido; escreva as classes no próprio programa);
- as funções de `rede`, `estatística`, `cripto`, `brasil`, `dados`, `imagens` e `gráfico` que ainda não estão no apoio.

A lista exata do que tem tradução fica em `crates/gandr_tradutores/src/biblioteca.rs` (`IMPLEMENTADAS`), e um teste confere que cada nome da lista existe nos dois módulos de apoio.

## Diferenças de comportamento

A tradução procura dar a mesma saída do Gandr, mas algumas diferenças são da própria linguagem de destino:

- **Inteiros sem limite.** No Gandr, passar de 64 bits é o erro E3001. Os inteiros do Python e o `BigInt` do JavaScript crescem sem limite, então o programa traduzido segue com o número grande. O cabeçalho do arquivo traduzido avisa isso.
- **Índices negativos.** As leituras `v[i]` passam por `gandr.índice`, que dá o mesmo erro de posição fora dos limites do Gandr. Já a escrita `v[i] = x` no Python usa a lista direto, e `v[-1] = x` muda o último elemento em vez de dar erro.
- **Visibilidade.** `privado` e `protegido` são conferidos pelo verificador antes da tradução, mas não durante a execução. Um acesso que só aparece com um valor `qualquer` passa no código traduzido.
- **Registros imutáveis.** O verificador do Gandr impede mudar um campo de registro; o código traduzido não impede.
- **Números aleatórios.** O gerador do apoio é próprio e reproduzível com a mesma semente, mas não dá a mesma sequência do Gandr.
- **Grafemas.** Os textos contam grafemas, como no Gandr. As regras do apoio cobrem acentos combinados, emoji com tom de pele, sequências com junção e bandeiras, mas não a tabela Unicode inteira.
- **Regex.** As expressões passam para o motor da linguagem de destino, com `\w` e `\b` valendo para letras acentuadas e posições contadas em grafemas. Recursos que só um dos motores tem podem se comportar diferente.
- **Pilha.** A recursão muito profunda estoura antes no Python (limite de chamadas) e no Node do que no Gandr; o erro vira `ErroDeEstouroDePilha` no `pegue`.
- **Entrada.** No JavaScript, `leia` lê a entrada padrão de forma síncrona no Node; no navegador, usa `prompt`.

## Lado a lado

Gandr:

```gandr
#nível poo
classe Ponto {
    x: inteiro;
    y: inteiro;
    construtor(x: inteiro, y: inteiro) { isto.x = x; isto.y = y; }
    operador +(o: Ponto): Ponto { retorna novo Ponto(isto.x + o.x, isto.y + o.y); }
    paraTexto(): texto { retorna "(${isto.x}, ${isto.y})"; }
}

função média(...valores: inteiro[]): real {
    retorna real(valores.somar()) / tamanho(valores);
}

var p = novo Ponto(1, 2) + novo Ponto(3, 4);
escreva(p);
escreva(7 / 2, " ", formatar(média(1, 2, 4), 2));
escreva([n * n para cada n em 1..=5 se n % 2 == 1]);
```

Python (`gandr traduzir exemplo.gandr --para python`):

```python
import gandr_apoio as gandr

def média(*valores):
    valores = list(valores)
    return gandr.real(gandr.vetor_somar(valores)) / gandr.tamanho(valores)

class Ponto(gandr.Objeto):
    def _campos(self):
        self.x = 0
        self.y = 0
    def __init__(self, x, y):
        self.x = x
        self.y = y
    def __add__(self, o):
        return Ponto(self.x + o.x, self.y + o.y)
    def paraTexto(self):
        return f"({self.x}, {self.y})"

p = Ponto(1, 2) + Ponto(3, 4)
gandr.escreva(p)
gandr.escreva(gandr.divint(7, 2), " ", gandr.formatar(média(1, 2, 4), 2))
gandr.escreva([n * n for n in gandr.iterar(gandr.Intervalo(1, 5, True)) if gandr.resto(n, 2) == 1])
```

JavaScript (`gandr traduzir exemplo.gandr --para javascript`):

```javascript
import * as gandr from "./gandr_apoio.js";

function média(...valores) {
    return gandr.div(gandr.real(gandr.vetor_somar(valores)), Number(gandr.tamanho(valores)));
}

class Ponto extends gandr.Objeto {
    _campos() {
        this.x = 0n;
        this.y = 0n;
    }
    construtor(x, y) {
        this.x = x;
        this.y = y;
    }
    $soma(o) {
        return new Ponto(this.x + o.x, this.y + o.y);
    }
    paraTexto() {
        return `(${gandr.texto(this.x)}, ${gandr.texto(this.y)})`;
    }
}

let p = new Ponto(1n, 2n).$soma(new Ponto(3n, 4n));
gandr.escreva(p);
gandr.escreva(7n / 2n, " ", gandr.formatar(média(1n, 2n, 4n), 2n));
gandr.escreva((() => {
    const _r1 = [];
    for (const n of gandr.iterar(new gandr.Intervalo(1n, 5n, true))) {
        if (n % 2n === 1n) {
            _r1.push(n * n);
        }
    }
    return _r1;
})());
```

Os três imprimem:

```
(4, 6)
3   2,33
[1, 9, 25]
```

## Testes

O teste `crates/gandr_cli/tests/tradutores.rs` traduz os programas de `conformidade/` que não têm erro esperado, roda cada um com `python3` e com `node` (com a `.entrada` do programa, quando houver) e compara com a `.saida`. Sem `python3` ou sem `node` no sistema, aquela metade é pulada com um aviso. O teste falha se menos de 98% dos programas traduzidos derem a mesma saída. `GANDR_TRADUCAO_FILTRO=parte_do_nome` roda só os programas cujo caminho contém o texto.

Resultado atual: dos 418 programas sem erro esperado, 303 são traduzidos (os outros 115 usam o que está em "O que não é traduzido": 50 com E4001 e 65 com E4002). Dos 303:

| Destino | Mesma saída | Percentual |
|---|---|---|
| Python 3 | 302 | 99,7% |
| JavaScript (Node) | 302 | 99,7% |

O programa que falha nos dois é `25_maquina/visibilidade.gandr`: ele acessa um campo privado por um valor `qualquer` e espera o erro de execução do Gandr, que o código traduzido não confere (veja "Visibilidade" acima).

Programas recusados, por motivo:

- E4001 (sem tradução fiel): `refletir` em `17_excecoes/hierarquia_embutida`, nos seis de `20_reflexao_decoradores` e em dois de `21_projetos_e_padroes`; o corretor (`testes`, `teste`, `afirmar`) nos nove de `23_testes` e em `26_padroes_modulos/decoradores_ensino`; `ajuda` em `24_ensino/ajuda`, `24_ensino/ajuda_classe`, `27_biblioteca/ajuda_biblioteca` e nos dois de `30_ajuda_de_erros`; `complexidade`, `contarOperações`, `medir`, `memória`/`pausar` nos programas de `24_ensino` com esses nomes; `coletarCiclos` em `25_maquina/coletor_ciclos`; `importar(...)` em `26_padroes_modulos/importar_dinamico`; `medir` e `contarOperações` em seis programas de `32_algoritmos`; `desenhar` nos onze programas de `33_desenhos` que desenham; `ajuda` em `36_dados_imagens_grafico/ajuda_modulos`.
- E4002 (biblioteca ainda sem apoio): `19_biblioteca_padrao/arquivo_inexistente_pego` e `arquivos_ida_e_volta`, `27_biblioteca/arquivos_abrir_tendo` e `arquivos_caminhos` (arquivos); `27_biblioteca/formatos_csv_yaml_toml`; `27_biblioteca/matematica_fracoes`; `27_biblioteca/sistema_processo`; `27_biblioteca/tempo_datas` e `tempo_duracao_cronometro`; `29_expressoes/decimal`; os módulos `estruturas` e `algoritmos` nos outros programas de `31_estruturas`, `32_algoritmos` e `33_desenhos`; `rede`, `estatística`, `cripto` e `brasil` em 18 programas de `34_modulos_rede_estatistica_cripto_brasil`; `dados`, `imagens` e `gráfico` em 9 programas de `36_dados_imagens_grafico`.
