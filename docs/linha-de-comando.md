# Linha de comando

Todos os comandos do `gandr`. O [README](../README.md) lista os mais usados.

| Comando | O que faz |
|---|---|
| `gandr programa.gandr` | executa o programa |
| `gandr executar programa.gandr --entrada dados.txt` | executa lendo a entrada de um arquivo |
| `gandr executar programa.gandr --passos 1000000` | para o programa depois de um número de instruções, útil para corrigir exercícios com laço infinito |
| `gandr -c 'escreva(2 + 2)'` e `gandr - < programa.gandr` | executa código escrito na linha de comando ou lido da entrada padrão |
| `gandr programa.gandr -- a b` | o que vem depois de `--` vai inteiro para `sistema.argumentos()` |
| `gandr executar programa.gandr --nivel algoritmos1` | impõe um nível a todos os arquivos do programa |
| `gandr executar programa.gandr --medir` | no fim, escreve a medição do programa inteiro (comparações, trocas, passos, tempo) |
| `gandr executar programa.gandr --semente 42` | números aleatórios repetíveis |
| `gandr executar programa.gandr --grafico contagem.svg` | grava o gráfico de cada `contar operações` em SVG |
| `gandr verificar programa.gandr` | só verifica sintaxe e tipos, sem executar |
| `gandr verificar programa.gandr --json` | diagnósticos em JSON, para editores e corretores |
| `gandr bytecode programa.gandr` | mostra o bytecode que a máquina virtual executa, em português |
| `gandr medir-desempenho [pasta]` | mede o tempo da máquina virtual nos programas de `benchmarks/` (`--rodadas n`, `--só nome`) e confere as saídas |
| `gandr cst programa.gandr` | mostra a árvore sintática concreta, com espaços e comentários, para depuração |
| `gandr explicar E2001` | explica um código de erro, com exemplo e correção |
| `gandr explicar --todos` | lista todos os códigos |
| `gandr executar programa.gandr --passo-a-passo` | executa linha por linha, mostrando a memória, com volta no tempo |
| `gandr rastrear programa.gandr [--json]` | explica cada passo da execução em texto, ou entrega o rastro em JSON |
| `gandr desenhar programa.gandr [--formato svg\|texto] [--saida pasta]` | grava um desenho das estruturas marcadas com `@visualizar` por chamada de `desenhar` (ou por passo em que uma estrutura muda) |
| `gandr diagrama classes\|fluxo\|chamadas programa.gandr` | gera diagramas (`--formato mermaid\|plantuml\|svg`) |
| `gandr diagrama sequencia programa.gandr [metodo]` | gera um dos 14 diagramas da UML 2.5 (`objetos`, `pacotes`, `componentes`, `estrutura`, `implantacao`, `perfil`, `casos_de_uso`, `atividade`, `estados`, `sequencia`, `comunicacao`, `visao_geral`, `tempo`; `--formato svg\|json`, e `mermaid` para sequência e estados) |
| `gandr formatar arquivos ou pastas` | formata o código (`--verificar` só confere) |
| `gandr documentar [arquivos ou pastas]` | gera páginas de referência (HTML com busca, ou `--formato markdown`) a partir dos comentários `///` e `/** */`; `--saida pasta`, `--titulo`, `--privados` |
| `gandr traduzir programa.alg` | traduz um programa de dialeto (VisuAlg, Portugol Studio, outra linguagem, Potigol, BIRL...) para Gandr; `--de potigol` escolhe o dialeto de um arquivo com outra extensão |
| `gandr traduzir programa.gandr --para python\|javascript\|java` | traduz o programa e os módulos dele para Python 3, JavaScript ou Java (`--saida pasta`, `--forçar`) |
| `gandr compilar programa.gandr [-o saida]` | gera um executável que roda sem o Gandr instalado (`--runtime gandr-de-outro-sistema`, `--permitir-ffi`) |
| `gandr compilar programa.gandr --para c [--construir]` | traduz um subconjunto da linguagem para C legível; com `--construir`, compila com o `cc` |
| `gandr executar programa.gandr --permitir-ffi` | deixa os blocos `externo` chamarem bibliotecas nativas |
| `gandr testar [arquivos ou pastas]` | roda os testes `*.teste.gandr` e os blocos `@exemplo` da documentação (`--cobertura`, `--formato tap\|junit\|json`, `--limite-tempo ms`, `--observar`) |
| `gandr novo projeto pasta` | cria um projeto com `pacote.toml`, programa, módulo e teste |
| `gandr novo turma pasta` | cria a pasta da turma: `pacote.toml` com nível padrão e níveis próprios (recursos permitidos e proibidos, como proibir `ordenar`), exemplos e um exercício |
| `gandr pacote novo nome` | cria um pacote com `pacote.toml`, ponto de entrada e teste |
| `gandr pacote adicionar nome[@versão]` | declara e instala uma dependência (`--git url --etiqueta v1.0`, `--caminho pasta`, `--dev`); também `remover`, `instalar [--congelado]`, `atualizar`, `arvore` e `buscar` |
| `gandr pacote empacotar` / `publicar` | confere e gera o `.tar.gz` do pacote; publica num registro local ou prepara o pedido de junção do registro Git |
| `gandr exercicio novo pasta` | cria um exercício de exemplo para o professor |
| `gandr exercicio empacotar exercicio.toml` | gera o `exercicio.json` que o editor web abre |
| `gandr corrigir exercicio.toml respostas/` | corrige as respostas da turma: notas, CSV e relatórios |
| `gandr similaridade respostas/` | pares de respostas parecidas (`--limite 0.8`, `--base modelo.gandr`, `--saida relatório.html\|json\|txt`) |
| `gandr turmas iniciar` | sobe as turmas a partir do pacote pronto, sem escrever configuração |
| `gandr turmas servir --config turmas.toml`, `gandr turmas professor` e `gandr turmas senha` | plataforma de turmas do Gandr: contas, turmas, atividades e painel do professor |
| `gandr livro` / `gandr livro 16` / `gandr livro buscar herança` | lista os capítulos do livro-texto, mostra um capítulo ou busca um termo |
| `gandr ajuda texto.dividir` | explica uma palavra-chave, tipo, função, método ou módulo |
| `gandr ajuda E3007` | explica um código de erro (como `ajuda("E3007")`; `ajuda(erro)` num `pegue` explica aquele erro) |
| `gandr ajuda estruturas.Pilha` e `gandr fonte estruturas.Pilha` | documentação e código de uma classe ou função dos módulos `estruturas` e `algoritmos` |
| `gandr lsp` e `gandr dap` | servidor de linguagem e depurador para editores |
| `gandr depurar --texto programa.gandr [--porta 4711]` | depurador em texto com comandos em português (`passo`, `continuar`, `pilha`, `variaveis`, `parar em 5`, `voltar`), pelo teclado ou por TCP local |
| `gandr repl` ou só `gandr` | modo interativo |

O modo interativo aceita blocos de várias linhas e mostra o valor das expressões:

```
>> var x = 3
>> x * 14
42
>> [1, 2, 3].mapear(n => n * n)
[1, 4, 9]
```

Comandos do modo interativo: `:tipo expr` mostra o tipo sem executar, `:memoria` mostra as variáveis e os objetos, `:erro` explica o último erro, `:ajuda nome`, `:limpar` e `:sair`. No terminal, os valores aparecem com uma cor por tipo (desligadas com `NO_COLOR` ou sem terminal), a linha se edita com as setas e o histórico fica em `~/.gandr_historico`.

Os códigos de saída seguem a convenção usual: `0` para sucesso, `1` para erro de compilação e `2` para erro de execução.
