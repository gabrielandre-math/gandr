# Notas das versões

Cada versão também tem as suas notas em `docs/lancamentos/`, que viram o texto do lançamento no GitHub quando a etiqueta é enviada.

## 1.0.1 (1º de janeiro de 2027)

### O que muda no resultado dos programas

A 1.0.0 saiu no mesmo dia com estes defeitos. Um programa que dependia de algum deles escreve outra coisa a partir desta versão. A lista, com o motivo de cada um, fica em [compatibilidade entre versões](docs/compatibilidade.md#o-que-já-mudou).

- **O 5 sobe ao arredondar.** `formatar(8.25, casas: 1)` escrevia 8,2, e agora escreve 8,3, como na conta feita no papel. Vale para `formatar`, `arredondar`, `${nota:.1}`, `moeda`, `porcentagem` e as tabelas. Na 1.0.0, metade das notas terminadas em 5 na segunda casa saía com um décimo a menos, e `arredondar(1.005, 2)` dava 1.0 no lugar de 1.01.
- **Um inteiro num lugar que pede real vira real.** `[3, 5].mapear(metade)` dava `[1, 2]` quando `metade` recebe um `real` e divide por 2, e agora dá `[1.5, 2.5]`. O mesmo defeito aparecia em `var k: real? = 3`, em `maximo(3, 2.5)`, num parâmetro `real?` e em `var r: real = x` com o `x` sem tipo: a divisão seguinte perdia a parte quebrada, sem aviso.
- **Limite do `para` que não é inteiro dá erro.** Com um real, um texto ou nulo num nome sem tipo, o laço não dava nenhuma volta e o programa seguia.
- **Dicionário sem tipo escrito.** `para cada x em d` percorre as chaves mesmo quando a função recebe `d` sem dizer o tipo. Antes, `x` recebia o par.
- **Coleções com objetos.** `[a] == [b]` usa o `operador ==` da classe, e `contem`, `indice` e `contar` também, quando o objeto está dentro de outra coleção.
- **`escreva` como valor.** Guardado num nome sem tipo, escrevia uma linha vazia ou só o primeiro valor. Agora escreve todos.
- **Frequências de números reais.** `estatistica.frequencias([7.5, 8.0, 7.5])` devolvia um dicionário vazio, sem aviso. Um real não pode ser chave de dicionário, e agora a função para com esse erro e sugere `estatistica.tabelaDeFrequencias`.

### Linguagem e linha de comando

- **Funções da biblioteca como valor.** `linhas.mapear(somar)`, `var maior = maximo` e `{"soma": somar}` paravam com erro interno (E3099). Agora rodam.
- **Função sem tipo de retorno.** Uma função que devolve o resultado da biblioteca (`retorna somar(v)`) ou de outra função declarada mais abaixo era recusada com "isto não produz valor". Agora roda, e o tipo do resultado é mantido.
- **`paraDicionario` com objetos.** Em `var porNome = alunos.paraDicionario(a => a.nome)`, chamar um método do aluno (`porNome["Bia"].media()`) era recusado com "nenhum tipo tem o método". O dicionário passa a ter o tipo dos itens do vetor, e a chamada funciona.
- **Operador de classe num nome sem tipo.** Em `var r = v * 2.5`, com `v` sem tipo, o resultado era tratado como real, e `r.x` era recusado mesmo quando `v` era um objeto com `operador *`. Agora o resultado é o que o operador devolve.
- **O sinal de menos numa classe.** A mensagem de erro mandava definir `operador -` sem parâmetro, e a linguagem não aceitava. Agora `operador -(): Vetor2` é o `-v`, e pode ficar na mesma classe que a subtração.
- **Valores grandes e infinito.** `formatos.moeda(1e19)` escrevia "R$ 0,00", `formatar` escrevia `inf` no lugar de `infinito`, e `matematica.arredondar(1250.0, -2)` ignorava o -2.
- **`gandr formatar` mostra o erro no lugar certo.** Quando faltavam `;` antes do erro, a mensagem apontava uma coluna adiante para cada um que faltava. Se essa posição caía no meio de um emoji ou de uma letra com acento, o comando parava com erro interno (E3099). O arquivo não era alterado em nenhum dos casos. Vale também para o Formatar do editor.
- **A tradução para Java roda no Java 17.** O arquivo de apoio só compilava a partir do Java 21, e a documentação dizia 17. Os geradores continuam em threads virtuais no Java 21 e usam threads comuns antes dele.
- **Traduções com o mesmo resultado do Gandr.** Os programas da conformidade foram traduzidos também sem os tipos escritos, e a saída de cada um foi comparada com a do Gandr nas três linguagens. Os defeitos que davam resultado errado sem aviso, e que esta versão corrige:
  - no Python, `v[-1] = 9` mudava o último elemento, e `objeto + "texto"` não usava o `operador +` da classe;
  - no JavaScript, `v[9] = 9` esticava o vetor, `7 + "ab"` dava "7ab", e dividir por zero dava infinito;
  - no Java, sem tipos escritos, `-7 / 2` dava -4, `"ab" + 3` dava "ab3", `1 << 64` dava 1 e a divisão por zero dava infinito; chamar um vetor como função punha um elemento nele, e muitas funções não compilavam;
  - no Java, `v.paraCada(x => conta.depositar(x))` não compilava quando o método devolve um valor, e um vetor preenchido por uma função sem tipos parava o programa na hora de ler os itens;
  - no Java, `a.comparar(b)` dava só -1, 0 ou 1, mesmo quando o método da classe devolve a diferença, e uma classe não compilava quando o `comparar` dela devolve um texto, recebe dois valores, é estático ou vem de uma interface do programa;
  - no Python e no JavaScript, `x.comparar(y)` parava o programa quando `x` é de um tipo `T: Comparavel<T>` e recebe um número ou um texto;
  - no JavaScript e no Java, `v[proximo()] += 1` chamava a função duas vezes, e o fim do `para` era calculado de novo a cada volta;
  - no Python e no JavaScript, `x é logico`, `x é dicionario` e `x é funcao` davam sempre falso;
  - um laço que muda a coleção que está percorrendo parava com erro no Python e no Java e não terminava no JavaScript;
  - `raiz(-1)` e o logaritmo de um negativo davam um número inválido no Java, no lugar do erro.
- **Recursão funda no Python antigo.** Até o Python 3.10, um programa traduzido com recursão sem fim derrubava o interpretador. Agora ele recebe o erro de estouro de pilha, que o programa pode pegar, como no Gandr. No Windows e no macOS essas versões vão menos fundo: mil e três mil chamadas, uma dentro da outra.
- **Ajuda de cada comando.** `gandr formatar --ajuda` (ou `--help`, ou `-h`) mostra só a parte que fala do comando. Antes, vários respondiam com erro. `gandr --version` e `gandr -v` mostram a versão.
- **Mensagens de erro mais certas.** Deslocar 64 casas ou mais com `<<` e `>>` dizia que o resultado não cabia em 64 bits, e agora diz quantas casas valem. O `iterador()` com `produzir` e sem tipo de retorno sugere `Iterador<T>`, que é o que a interface pede. Quando o teste de tipo é feito num campo (`se dono.bicho é Gato`), a dica manda guardar o objeto numa variável.
- **Especificação corrigida.** Ela citava `inteiro.converter` e `divmod`, que não existem, e dizia que `/` entre dois `inteiroGrande` dá real. A divisão é inteira, como entre dois `inteiro`.

### Editor

- **Arquivo aberto do computador.** Na primeira visita, Executar rodava o exemplo de boas-vindas no lugar do programa que a pessoa tinha acabado de abrir. Agora o arquivo aberto vira o principal. Num projeto em uso, o principal continua o mesmo, e o aviso diz qual é.
- **Diagramas de estados e de tempo.** Num programa sem campo de enumeração, o botão Gerar da execução não desenhava nada e não dizia por quê. Agora a tela explica. Os outros avisos do diagrama, como o limite de objetos, também aparecem.
- **Fluxogramas.** A lista não oferece mais os métodos abstratos, que não têm corpo para desenhar.

### Turmas

- **O painel acompanha a aula.** A Visão geral e as contagens do menu só mudavam ao recarregar a página: o professor publicava uma atividade, um aluno entrava na turma, e a tela continuava dizendo "0 alunos, 0 atividades". Agora os números são pedidos de novo ao trocar de parte, ao voltar para a aba e a cada 20 segundos. Se o servidor parar de responder, os últimos ficam na tela, com um aviso que diz de que horas são. Uma entrega que chega não troca a atividade que o professor está corrigindo.
- **Contagens no singular.** "1 alunos", "1 passos" e outras viraram "1 aluno" e "1 passo".
- **Botão Novo exercício.** A lista do banco de exercícios espremia o botão no alto da coluna.

## 1.0.0 (1º de janeiro de 2027)

A primeira geração da 1.0.0, em 17 de dezembro, parou nos testes do macOS e do Windows, e nenhum pacote saiu. A versão publicada junta o que já estava pronto naquele dia e o que entrou até o fim de dezembro, que vem primeiro nesta lista.

### Licença

- **Licença escolhida.** O código está sob a MPL 2.0, e o livro e os exercícios, sob a CC BY-SA 4.0. O programa que o aluno escreve, e o que o Gandr gera dele, continua sendo do aluno. O nome Gandr e a logo ficam de fora.

### Para estudar sozinho

- **Explicar em conversa, com um mascote.** No Assistir, a explicação vira uma conversa ao lado da cena. Com a IA conectada, o Gandr pergunta uma vez qual dos dez mascotes vai explicar e como ele vai se chamar. Cada um explica de um jeito: direto, devagar, com uma pergunta, com um teste ou com mais detalhes. Ele olha para o que a pessoa escreve, acompanha a cena e reage ao erro e ao fim do programa. O botão Ouvir lê a resposta com a voz em português do aparelho e marca a palavra lida. Com o movimento reduzido, os mascotes ficam parados.
- **O mascote nas telas do editor.** O mesmo mascote aparece quando o editor demora a abrir, na saída vazia, quando o programa para com erro, na busca sem resultado, no começo e no fim de cada capítulo do Aprender, no exercício certo e errado, depois da prova e quando a internet cai. Em Preferências, Mascote, a pessoa escolhe quem é, dá um nome e pode desligar. Não aparece na área do código nem durante a prova, e não precisa da ajuda da IA.
- **Os mascotes atuam.** Cada um dos dez anda, salta, vira e reage do jeito da própria forma: o Broto pula com o rabo, a Pilha joga o disco de cima para o alto, a Pasta mostra a folha que guarda, o Zero rola e vira 1, e o Gomo só solta uma bolinha quando entram duas. Dois deles na mesma cena se olham, se empurram e jogam bolinha. Parados, fazem uma graça de vez em quando e não gastam o resto do tempo.
- **O plano no navegador.** Com o app aberto no mesmo computador, o editor do navegador usa a conta do ChatGPT e o Claude Code de lá, sem chave de API. O app pergunta antes de permitir, e a senha não passa pela página. Funciona no Chrome, no Edge e no Firefox.
- **Abrir no app.** No editor web, o botão leva o programa aberto para o app instalado, já no Assistir, para usar a IA com o plano do ChatGPT ou do Claude. O app pergunta antes de rodar o que veio do link.
- **Exercícios no editor.** O botão Exercícios abre os 123 exercícios na ordem do livro, com enunciado, correção na hora, casos extras e o andamento por capítulo. Nenhum usa assunto de um capítulo que ainda não chegou, e um teste confere isso.
- **Todo código inicial compila.** Seis exercícios abriam com erro; agora um teste compila os 123.
- **Sorteio e arquivos no livro e no Aprender**: o jogo de adivinhação (seção 5.6) e ler e gravar arquivos (seção 9.6).
- **`arquivos` funciona no editor web e no app**: o programa lê e grava arquivos do projeto, que aparecem em abas. Antes sempre dava erro.
- **O código do aluno não some.** Duas abas com o mesmo projeto se acompanham e, se as duas mudam, a pessoa escolhe com as duas versões guardadas. Navegador cheio ou que apaga dados tem reserva em outro armazenamento, aviso e botão de baixar.
- **Falta de memória com aviso.** Um laço que cresce sem parar termina no erro E3023, em português e com a linha, no terminal, no app e no navegador, em vez de travar o computador. Não há limite fixo: vale a memória da máquina.
- **O editor web abre sem internet** depois da primeira visita, com exercícios, livro e exemplos. Quando sai uma versão nova, ela entra ao abrir o editor ou por um aviso, sem recarregar a página de quem está digitando, e o código continua no lugar.
- `--semente 7`, `aleatorio.semente(7)` e o editor com a semente 7 dão os mesmos números.
- **Assistir ao algoritmo.** O botão Assistir (F7) mostra o programa acontecendo em tela cheia: os valores voam para a conta, as casas trocam de lugar, as chamadas descem e voltam, os objetos se ligam. Vale para qualquer programa, porque a cena sai da execução gravada. Dá para pausar, voltar, pular para a próxima troca ou comparação, ir de 0,1x a 4x, ver um passo antes de ir até ele e responder o que vem a seguir antes de ver. Programa comprido vai em trechos, e a tela diz em qual está. Num grafo, o vértice visitado e a ligação percorrida acendem. Quando há estruturas demais, as que a linha usa ficam grandes e as outras viram uma linha.
- **Matriz e vetor desenhados sozinhos.** No passo a passo, um vetor de vetores comum aparece como grade, e o vetor, a tupla, o conjunto e o dicionário como casas, sem `@visualizar`. A casa que a linha usou acende, as que o laço já percorreu ficam marcadas, `i` e `j` andam na borda e uma frase diz o que o passo fez ("Leu m[2][2], que vale 4", "Trocou v[0] e v[1]"). Tudo vem da execução. As setas da memória continuam a um clique, em "Ver como fica guardado".
- **Todo valor tem desenho.** Listas, árvores, heaps, pilhas, filas, grafos, tabelas hash e união e busca feitos pelo aluno aparecem desenhados no passo a passo, com qualquer nome de classe e de campo: a forma sai das ligações entre os objetos, e o painel diz qual foi ("lista, ligação por proximo"). Na dúvida, o desenho mostra só os objetos e as setas. Objeto e registro viram cartões com os campos, vetor de objetos vira tabela, e texto, número, função, enumeração e valores da biblioteca também têm o seu. Uma frase conta o passo ("6 entrou à direita de 3", "7 caiu no balde 2, que já tinha 12"). Um teste falha se a linguagem ganhar um tipo novo sem desenho.
- **`gandr rastrear` e o teste de mesa** mostram também as variáveis que guardam funções.
- **Conta por partes** aparece dentro de `se var` e `enquanto var`, onde antes faltava.
- **Vetor enorme sem travar.** Um vetor de 50 mil posições aparece em faixas de 200, com botões para andar, e cada passo manda só o que mudou.
- **Conta por partes no passo a passo.** `(a + dobro(b)) / 2.0` mostra cada pedaço com os valores no lugar dos nomes e quanto deu, na ordem em que foi calculado. São os valores da execução: uma função, um `leia` ou um sorteio aparece com o que devolveu.

### Celular, internet lenta e relatos

- **O editor no celular.** Uma parte por vez na tela inteira, com uma barra embaixo para trocar entre código, enunciado, saída e passos. Com o teclado aberto, uma fileira de teclas traz chaves, parênteses, ponto e vírgula, Tab, setas e desfazer. No passo a passo o código fica em cima e a memória embaixo. Antes a barra do alto se atropelava e sobravam 2 linhas de código com o teclado aberto.
- **Menos espera na internet lenta.** Numa conexão de 1,6 Mbps, o primeiro programa roda 16 segundos depois de abrir o link; eram 34. A cópia para usar sem internet só começa depois disso e não baixa de novo o que já chegou: a primeira visita inteira caiu de 7,1 MB para 4,5 MB. O rodapé mostra quanto falta.
- **Navegador antigo ou internet que cai têm aviso**, com o que fazer e um botão de tentar de novo. Antes a tela ficava em "carregando o editor".
- **O alto da tela.** Executar, Passo a passo e Assistir ficam num grupo só, com o fundo que acompanha o mouse. Rodando, o Executar vira Parar no mesmo lugar. O que aparecia duas vezes saiu, e em janelas estreitas os botões encolhem antes de cobrir o nome do projeto.
- **A Entrada só abre quando precisa.** Sem `leia` no programa ela fica recolhida, e abre sozinha quando aparece um.
- **Relatar um problema.** Um item no menu Mais mostra tudo o que vai no relato e abre o GitHub já preenchido, ou copia o texto. O código só vai se a pessoa quiser, e nunca o de uma prova.
- **Link para um exercício.** "Copiar link" no exercício dá um endereço que abre direto nele, para o professor mandar à turma.
- **Letras mais legíveis.** Todas as famílias de cores passam em 4,5 para 1 de contraste, no claro e no escuro, e a menor letra subiu de 9 para 11 px.

### Instalação e atualização

- **Instalador do Windows em português.** Um assistente de poucos cliques deixa o app, os atalhos, os arquivos `.gandr` com dois cliques e o comando `gandr` do terminal prontos, na conta do aluno e sem senha de administrador. Atualiza por cima e desinstala sem deixar sobra; os programas só saem se o aluno pedir. Um segundo arquivo leva o WebView2 junto, para laboratório sem internet. O CI instala, abre, atualiza e desinstala de verdade a cada mudança.
- **App na página de lançamentos.** A etiqueta gera também os instaladores de Windows, macOS e Linux, além dos pacotes do terminal. O `gandr.exe` deixou de precisar do Visual C++ Redistributable.
- **App do Mac abre depois de baixado.** Sem uma assinatura inteira, o macOS dizia que o app estava danificado e só oferecia a Lixeira. Agora ele leva uma assinatura local, e a primeira abertura pede só uma confirmação (`docs/instalar-no-mac.md`).
- **Aviso de versão nova no app.** Uma vez por dia o app olha a página de lançamentos no GitHub e avisa se saiu uma versão nova, com o link para baixar. Nada do aluno vai no pedido, nada é instalado sozinho, e dá para desligar em Preferências, Versão nova. No modo prova ele não olha.
- **Regra de compatibilidade.** Um programa que roda na 1.0 roda em toda versão 1.x (`docs/compatibilidade.md`). A pasta `compatibilidade/1.0` guarda 456 programas com a saída de cada um, e nenhum pode mudar de resultado.

### Para dar aula

- **Turmas num pacote só.** O professor tira a pasta do arquivo compactado, abre com dois cliques, diz nome e e-mail e passa aos alunos o endereço que aparece na janela. Vem com o editor e o banco de exercícios, sem precisar de Rust nem Node. Por trás está `gandr turmas iniciar`.
- Os botões de copiar da tela de turmas, do painel e do Aprender funcionam também em `http://`, que é como a turma entra pela rede da sala.

### Linguagem

- **Ponto e vírgula obrigatório** no fim das instruções, como em C# e Java. Sem ele o erro é E1011, e a lâmpada do editor põe o `;` no lugar. `gandr migrar` acrescenta os que faltam em todos os arquivos de uma vez (`--verificar` para a CI, `--mostrar` para ver antes). O modo interativo continua aceitando sem.
- **Mensagens de quem está começando.** 144 programas com erros típicos viraram teste, e cada um mostra a forma certa: `se (x = 5)`, `7 div 2`, `n mod 2`, `retorne`, `escreval`, `se ... entao {`, `escreva "ola"`, `x <> 3`, `var nota final`, `1.500.000`, `R$ 10`, `pegue (e)` e outros. Um engano dá um erro só, sem uma fila de erros falsos depois dele.
- **Avisos para o que passava calado:** linha que não faz nada, como `x + 1;` e `oi;` (W0117); `^` no lugar da potência `**` (W0118); dois textos do `leia()` juntados com `+` (W0119); `=+` no lugar de `+=` (W0120); `%d` dentro do `escreva` (W0121); `{nome}` sem o `$` (W0122). O W0116 passou a avisar também em `acertos / total * 100` e em médias calculadas só com inteiros.
- **Arquivos do VisuAlg em Windows-1252** abrem direto no terminal, como já abriam no editor.
- **Aviso para `x = x`** (W0115): no construtor, `saldo = saldo;` mexe no parâmetro e deixa o campo com o valor de antes. O aviso mostra a forma certa, `isto.saldo = saldo`.
- **Aviso para divisão inteira num lugar real** (W0116): `var media: real = soma / n;` com dois inteiros perde as casas antes de virar real, e `25 / 100 * preco` é sempre zero. A regra da divisão continua a de C# e Java.
- **Mensagens para quem vem de C, C#, Java, Python e VisuAlg.** `inteiro x = 5;`, `int soma(int a)` e `Conta c = new Conta()` dão E1025 com a linha já escrita em Gandr; `1,75` dá E1026; `real[5]` dá E1027 e mostra `vetor(5, 0.0)`; `&&`, `||`, `and`, `new`, `nova`, `Var`, `Se` e `funcao` dentro da classe dão E1024. Comparar `leia()` com um número sugere `leia.inteiro(...)`. O resto do programa continua sendo lido, sem os erros falsos de chave que vinham depois.
- **Sobrecarga de métodos e construtores.** Uma classe pode ter várias versões de um método, de um método estático ou do construtor, com tipos de parâmetro diferentes. A versão é escolhida na verificação pela que pede menos conversões, como em C#; a chamada ambígua dá E2103, a que nenhuma versão aceita dá E2104, e duas versões com os mesmos tipos dão E2102. `@sobrescreve` sobrescreve a versão de mesmos tipos, e as interfaces podem exigir várias versões.
- **Tipos com tamanho de C#**: `int`, `long`, `short`, `byte`, `sbyte`, `ushort`, `uint`, `float` e `double` como apelidos de `inteiro` e `real` que conferem a faixa. Constante fora da faixa é E2105 (como o CS0031 do C#); valor calculado que não cabe ao ser guardado é E3026, com o número que o C# guardaria em silêncio; literal `float` com casas demais é o aviso W0114. Conversões `byte(x)` e as outras, e os limites `byte.máximo`, `int.mínimo`. A máquina, o nativo, o C, o Python e o JavaScript param do mesmo jeito.
- **Classes na saída em C.** `gandr compilar --para c` traduz classes, herança, interfaces, `super`, membros estáticos, propriedades, sobrecarga e objetos opcionais. Cada classe vira uma `struct`, e um método redefinido é escolhido por um `switch` na classe do objeto, à vista de quem lê o C. Eram 56 programas da conformidade com a mesma saída em C; agora são 118.
- **Tradução para Java.** `gandr traduzir programa.gandr --para java` gera Java 17 com os tipos que o Gandr verificou: `long`, `double`, `String`, `List`, `Map`, `Set`, classes, `record`, `enum` e `sealed interface` para enumerações com dados, sobrecarga nativa, lambdas, rótulos, `try`/`catch`/`finally` com as classes de erro do Gandr. A biblioteca vai junto em `Gandr.java`, e os módulos `estruturas` e `algoritmos` são traduzidos com o programa (sem os desenhos). Também traduz `tendo`, mesclas, extensões, o `senão` do `tente`, fatias com passo, compreensões com vários `para`, `operador chamar`, laços que devolvem valor, o literal `r/.../` com as regex completas (grupos nomeados, `$<nome>` na troca, posições em grafemas), métodos da biblioteca num valor de tipo aberto e o `decimal` (`BigDecimal` com 28 dígitos, o mesmo arredondamento e os mesmos erros de estouro). Os módulos `rede` (HTTP e HTTPS com o TLS do Java, cliente, conexões TCP, servidor e `servirHttp`), `arquivos` (com `abrir` e `tendo`), `sistema` (`executar`, argumentos, variáveis), `tempo` (datas com fuso, `Duração`, `Cronômetro`), `matemática.fração`, `estatística`, `cripto`, `brasil` (documentos, CEP, telefone, placa, boleto, extenso, estados, feriados e dias úteis), `formatos` (JSON, CSV, YAML e TOML, com as mesmas mensagens de erro) `dados` (tabela, série e agrupamento, com o mesmo desenho, CSV, JSON, filtros, junções e tabelas dinâmicas), `imagens` (PNG e Netpbm lidos e gravados sem biblioteca externa, cores, filtros, convolução e desenho) e `gráfico` (tartaruga, tela, barras, linhas, dispersão, pizza e histograma, com o mesmo SVG, o mesmo PNG e o mesmo texto em braille) vão inteiros, assim como o corretor (`testes`, `teste` e `afirmar`, com grupos, ganchos, testes parametrizados e as diferenças campo a campo), e `GANDR_ISOLADO=1` faz o programa traduzido recusar a rede e os programas externos, guardar os arquivos na memória e usar a semente fixa, como a caixa do editor. `ajuda` sai com o mesmo texto do Gandr (e `ajuda(erro)` explica o erro capturado), `refletir` devolve o mesmo registro `Reflexão`, e `máximo` e `mínimo` aceitam `chave:`. Dos 465 programas de conformidade sem erro esperado, 434 são traduzidos e 433 dão a mesma saída com `javac` e `java`; o teste `traducoes_para_java` confere isso na CI quando o Java está instalado. As diferenças do Java (o `long` dá a volta, `char` não guarda emoji) estão em `docs/traducao.md`.
- **Objetos da biblioteca com tipo.** `Arquivo`, `Data`, `Duração`, `Fração`, `Regex`, `Resposta`, `Conexão`, `Tabela`, `Série`, `Imagem`, `Figura` e os outros objetos que os módulos devolvem deixaram de ser `qualquer`: o tipo pode ser escrito numa declaração (`var f: Arquivo`), o método que não existe é E2009 com sugestão, o número de argumentos errado é E2006 e o retorno tem tipo (`tabela.coluna("a")` é `Série`). Muda para quem já tinha código: `buscar` em texto e em regex devolve `Correspondência?`, então é preciso conferir o nulo (`se m != nulo`, `m?.texto()` ou `m!.texto()`); o mesmo vale para `lerLinha` de arquivos e conexões, que devolve `texto?` (nulo no fim); e `arquivo.escrever(1, 2)`, que escrevia só o primeiro valor em silêncio, agora é E2006.
- **Filtro no `pegue`**, como o `when` do C#: `pegue (erro: ErroDeRede) quando erro.codigo >= 500 { }` só pega o erro quando a condição é verdadeira; senão ele segue para o próximo `pegue`. A condição vê `erro` com o tipo do `pegue`, precisa ser lógica (E2010) e não esconde os `pegue` de baixo do W0106. `quando` continua valendo como nome fora dali. Vai para Python, JavaScript e Java (testado em `conformidade/17_excecoes/pegue_quando`), e o editor realça e completa o `quando` depois do `pegue`.
- **Argumentos espalhados**, como o `params` do C#: `soma(...valores)` passa os itens de um vetor para o parâmetro variádico. Vale em funções, métodos, construtores e nas funções da biblioteca (`escreva(...v, separador: "-")`, `v.adicionar(...outros)`). A lista ocupa o variádico inteiro; valores soltos antes dela, um segundo `...`, a lista antes dos parâmetros comuns ou espalhar onde não há variádico dão E2007 com a correção sugerida, e espalhar algo que não é vetor é E3011. Vai para Python (`*v`), JavaScript (`...v`) e Java, e o editor realça o `...` nos argumentos.
- **Classes estáticas, tipos aninhados e propriedades automáticas**, como no C#. `estático classe Util { }` não cria objetos (E2035), não herda nem é herdada (E2032), e todo membro dela é estático. Classes, interfaces, registros e enumerações podem ficar dentro de uma classe, com visibilidade, e são usados pelo caminho (`novo Fila.No(1)`, `Tabuleiro.Peca.X`, `falhar novo Banco.SaldoInsuficiente(14)`); o aninhado privado só vale dentro da classe de fora (E2031). `saldo: real { obter; privado definir; } = 0;` é lido por todos e mudado só dentro da classe, e `nome: texto { obter; }` só no construtor (E2008 fora dele). Vai para Python, JavaScript e Java (`static class` aninhada com a mesma visibilidade, `getSaldo()` e `setSaldo()` privado), e o diagrama de classes liga a de fora à de dentro com a contenção da UML. O livro ganhou as seções 14.8, 14.9 e "Propriedades automáticas" no capítulo 15.
- **Geradores com `produzir`**, como o `yield return` do C#. Uma função ou um método que devolve `Iterável<T>` entrega um item a cada `produzir` e pausa até o `para cada` pedir o próximo, guardando as variáveis e os `tente` abertos; serve para sequências sem fim e para percursos de árvore sem vetor no meio. Erros novos: E2213 (gerador mal formado) e E3091 (próximo depois do fim). Nível POO. Vai para Python (`yield`), JavaScript (`function*`) e Java (`Gerador<T>` numa linha de execução virtual). O livro ganhou a parte de geradores no capítulo 18 e o percurso em ordem com gerador no 26.
- **Gramática formal completa**: `gramatica/gandr.ebnf` deixou de cobrir só a fase 1 e agora tem a linguagem inteira (173 regras, com a precedência de cada operador em comentário). É gerada da gramática tree-sitter por `node editores/gerar-ebnf.js`; o CI confere que está em dia e um teste confere que toda palavra reservada aparece nela.
- **`gandr documentar`**: gera a referência de um projeto a partir dos comentários `///` e `/** */`, uma página por arquivo com assinaturas coloridas, parâmetros, retorno, erros (`@lança`), complexidade, exemplos com a saída, links de `@veja` e aviso de `@obsoleto`. O índice tem busca por nome; `--formato markdown` gera Markdown; tema claro e escuro conforme o sistema. O capítulo 6 do livro mostra o comando.
- **Consultas no estilo do LINQ nos vetores**: `agruparPor`, `distintos`, `distintosPor`, `ordenadoPor` e `ordenadoPorDecrescente` (cópias estáveis), `pegar`, `pular`, `pegarEnquanto`, `pularEnquanto`, `máximoPor`, `mínimoPor`, `contarQuando`, `união`, `interseção`, `exceto`, `achatar`, `mapearEAchatar` e `paraDicionário` (chave repetida dá E3012). Todos vão para Python, JavaScript e Java. Um nome do LINQ, das streams do Java, do Python ou do JavaScript (`Where`, `GroupBy`, `flatMap`, `sum`...) dá E2009 com o nome do Gandr, e o editor oferece a troca. O livro ganhou "Consultas em cadeia" no capítulo 17, com a tabela C#, Java e Gandr.
- `série.soma()` tem o tipo `qualquer`: dá inteiro quando todos os valores são inteiros e real quando não, como sempre fez ao executar (antes o tipo dizia `real`).
- `arquivos.apagar` numa pasta cheia, no corretor e no editor web (arquivos em memória), diz "a pasta não está vazia", como no disco, em vez de "erro do sistema operacional".

### IDE

- **Digitar sem atrito.** Enter só aceita uma sugestão quando ela muda alguma coisa, o fecho que já existe não dobra (nem a `}` da linha de baixo), o Tab vai ao recuo certo e sai dos parênteses, o `;` dentro da chamada vai para o fim, `${` fecha sozinho dentro do texto, colar acerta o recuo e as aspas curvas, e desfazer volta aos poucos. As teclas estão em `web/LEIA-ME.md`.
- **Sugestões no lugar certo.** A lista não abre em nome novo, texto, comentário nem número; depois de `:` só vêm tipos; a palavra digitada inteira vem primeiro; função entra com os parênteses; e uma letra trocada ainda acha o nome.
- **O recuo sai certo sozinho.** Escrever do começo ao fim os 405 programas do repositório e das aulas de teste não pede nenhuma tecla para acertar espaço: antes 152 linhas saíam fora do lugar. O Tab no começo da linha leva ao recuo certo e não passa dele sem ser apertado de novo, no meio dela põe um espaço em vez de até quatro, e Shift+Tab e Backspace voltam um nível. Função dentro de chamada, `senao` na própria linha, parêntese esquecido, `)` e `]` na linha de baixo, textos de três aspas e caracteres entre crases também ficam no lugar.
- **Sugestões que conhecem o lugar.** Com uma letra digitada, a palavra certa vem primeiro em 86% das vezes (eram 62%), medido palavra por palavra nos programas do repositório. As opções seguem a gramática, as variáveis de perto sobem, o programa pela metade não perde as suas, a ajuda ao lado da lista traz um exemplo que compila, e `int`, `print` ou `string` levam ao nome em português.
- **Os nomes do próprio programa sobem na lista** quando a frase pede: o parâmetro em `isto.nome = nome`, a variável que o laço soma, a que está na condição do `se`, a que o texto ao lado cita. Antes da primeira letra o nome certo já é o primeiro em 41% das vezes (eram 28%), medido em 291 programas que não serviram de ajuste.
- **Colar uma linha também acerta o recuo.** Antes só acertava com duas ou mais, e uma linha copiada com os espaços dela entrava com o recuo dobrado.
- **Traços dos blocos** ligam o começo de cada bloco ao fim, com o do cursor mais forte. A linha ainda pela metade não fica vermelha enquanto se escreve, e formatar deixa o cursor, as paradas e a rolagem onde estavam.
- **Ctrl+. abre as correções**, como no VS Code e no Visual Studio (Cmd+. no Mac), e elas cobrem 94 dos 110 erros típicos de quem está começando. Antes eram 23.
- **A Saída avisa quando é de antes da última mudança** no código, e o programa que não escreve nada mostra a linha que calcula um valor e o perde.
- Paradas completas no editor web e no app: o botão direito na marca (ou Shift+F9) põe condição (`i == 3`), passagem (`3`, `>= 3`, `== 3`, `% 2`) ou mensagem de registro (`i = {i}`), que escreve sem parar; a marca muda de desenho para cada tipo. O painel de memória ganhou Observar, com o valor de expressões a cada passo, e Registros, com o passo de cada mensagem; o mouse parado num nome (ou num trecho selecionado) mostra o valor no passo.
- Executor de testes em árvore no editor web, no app e no Gerenciador de Testes do VS Code: arquivo, grupo e teste com o tempo de cada um, rodar só um teste, grupo ou arquivo, **Repetir falhas**, **Só falhas** e clicar no nome para ir até o teste. `gandr testar --filtro` aceita repetir e `=nome` para o nome completo, e o JSON traz `local_linha` (onde o teste está escrito).
- Histórico local dos arquivos no editor web e no app: uma versão por minuto de mudança, guardada no próprio computador (até 400 por arquivo), comparação lado a lado com o arquivo de agora e **Restaurar esta versão**, que guarda o texto de antes e se desfaz com Ctrl+Z. Fica no menu de cada aba e na paleta.
- Depois do ponto num objeto da biblioteca, o completar lista os métodos dele com a assinatura e os campos com o tipo (`resposta.estado`: inteiro), e o hover mostra o nome do objeto (`var f: Arquivo`), também no editor web.
- Voltar no tempo no depurador num programa que mexe no disco mostra o que aconteceu: a reexecução repete as respostas de `arquivos` e de `sistema.executar` da primeira execução, sem gravar os arquivos de novo.
- A ajuda de assinatura mostra todas as versões de um método ou construtor sobrecarregado e destaca a que serve para o que já foi digitado; o completar mostra um item por nome com a contagem de versões; ir para a definição e ir para a implementação levam à versão escolhida.
- Tipos aninhados e propriedades no editor: a estrutura do arquivo mostra as classes de dentro sob a de fora, o completar depois de `Fila.` lista os tipos aninhados públicos e depois de `conta.` marca as propriedades, o hover mostra `saldo: real {obter, definir privado}`, ir para a definição segue o caminho `Fora.Dentro`, e os trechos `estatica`, `aninhada`, `prop` e `propp` escrevem as formas novas. O realce conhece `{ obter; privado definir; }` em todos os editores.
- `produzir` no editor: realce e objetos de texto em todos os editores, completar e ajuda da palavra, o trecho `gerador`, e `yield` escrito por engano sugere `produzir`.
- Tipos com tamanho no editor: o hover mostra o tipo escrito e a faixa (`var cor: byte`, 0 a 255), o completar depois de `:` lista os nove tipos com bits e faixa, a lâmpada troca o tipo de uma constante fora da faixa pelo maior seguinte (e `float` por `double` no W0114), e o realce conhece os nomes no editor web, VS Code, Neovim, Helix, Zed, Sublime, Emacs e tree-sitter.
- **Diagrama gerado de novo sem caixa em cima de caixa.** A classe nova entra num lugar livre, abaixo da classe mãe quando ela existe, e a que ganha membros afasta só as que cobriria. As outras ficam onde o aluno deixou.

### Desempenho

- **Máquina de registradores:** os laços que só escrevem números em variáveis locais leem e escrevem direto nos registradores, sem passar pela pilha, e o caminho rápido para antes do próximo evento (limite, observador, ponto de parada), então os contadores de passos continuam exatos.
- **Valores de 16 bytes**, antes 24: texto e tupla guardam o tamanho junto com a contagem num ponteiro só. Pilha, vetores e tuplas copiam um terço a menos de memória.
- **Coleções e objetos mais baratos:** vetor com folga na frente (tirar o primeiro não copia o vetor, e a contagem do livro continua igual), dispersão rápida nos dicionários e nos membros das classes, molde dos campos iniciais na criação de objetos e coletor que lê os filhos de cada objeto uma vez só. `estruturas` caiu de 2059 para 452 ms.
- **No app**, o código nativo e todos os núcleos ligam como no terminal: `fibonacci` foi de 280 para 10 ms.
- **Comparação com o Java:** `benchmarks/comparacao/java/` tem os 11 programas em Java, e `comparar.py` mostra a coluna dele quando acha `java` e `javac`. Na medição de 17/12 o Gandr ganha do Python em 6 dos 11 e do Java 21 em 4 (`fibonacci`, os dois laços e `textos`); nos outros sete o Java leva de 1,8 a 4,4 vezes menos. Números em [`benchmarks/RESULTADOS.md`](benchmarks/RESULTADOS.md).

### Site

- A seção de desempenho mostra a medição de 17/12 com o Python e o Java na mesma corrida.

A versão 1.0 fecha a fase 3 do roteiro, que o plano marcou como a 1.0, e traz junto tudo o que entrou depois da 0.2.0: as ferramentas de ensino, a IDE, o editor no navegador, as Estruturas de Dados, a plataforma de turmas, a compilação nativa e o site. A 0.2.0 tinha só a linguagem e o terminal (`executar`, `verificar`, `repl` e `explicar`).

### Como instalar

Baixe o pacote do seu sistema na lista abaixo, descompacte e rode `gandr executar arquivo.gandr`. Cada pacote traz o executável, o README e a pasta `exemplos`.

| Sistema | Pacote |
|---|---|
| Linux (x86_64) | `gandr-linux-x86_64.tar.gz` |
| macOS com Apple Silicon | `gandr-macos-arm64.tar.gz` |
| macOS com Intel | `gandr-macos-x86_64.tar.gz` |
| Windows (x86_64) | `gandr-windows-x86_64.zip` |

O app de computador (a IDE) não vem nesta lista: os instaladores dele (`.dmg`, `.msi`, `.exe`, `.deb`, `.rpm` e `.AppImage`) saem como artefatos do fluxo "Instaladores do app" a cada mudança na main. Nem o executável nem os instaladores são assinados, então no macOS pode ser preciso liberar o programa em Ajustes do Sistema > Privacidade e Segurança na primeira vez, e no Windows o SmartScreen pode pedir confirmação.

### O que muda para quem vem da 0.2.0

- `/` entre dois inteiros agora dá inteiro, como em C# e Java: `7 / 2` é `3` e `-7 / 2` é `-3`. Para ter o resultado real, basta um dos lados ser real, por exemplo `real(a) / b`. A `\` continua aceita, com o aviso W0113 sugerindo `/`, e a divisão inteira por zero dá E3002.
- `tamanho()` e o acesso por posição em textos contam grafemas, como a especificação pede: um emoji composto conta como um.
- O VisuAlg, que divide com resultado real, é traduzido com `real(a) / b`, então os programas dele continuam dando o mesmo resultado.

### Linguagem, para o aluno

- **Estruturas de Dados.** A partir de `#nível estruturas`, os módulos `estruturas` (pilha, fila, listas, heap, árvores de busca, AVL, rubro-negra e B, trie, tabela hash, grafo e união-busca) e `algoritmos` (ordenações, buscas, BFS, DFS, caminhos mínimos, árvores geradoras, programação dinâmica e backtracking), escritos em Gandr legível e com `@complexidade` em cada operação. O curso em `exemplos/estruturas` tem doze aulas.
- **Desenhos das estruturas.** `desenhar(valor)` desenha listas, árvores, grafos, tabelas hash, vetores e matrizes em texto ou SVG, e o desenho aparece no passo a passo, no depurador e no painel de memória do editor. Uma classe com campos de nomes comuns (`proximo`, `esquerda`, `filhos`...) é desenhada sem precisar de `@visualizar`.
- **Todos os núcleos.** `var t = tarefa calcular(v)` roda a função em outro núcleo e `aguardar t` devolve o resultado; `paralelo para cada x em v { }` divide as voltas entre os núcleos. A saída sai na ordem do laço comum e o compilador recusa o corpo que grava fora dele (E2210 a E2212). Em 4 núcleos, os programas de exemplo rodam 2,6 a 2,8 vezes mais rápido que num só.
- **Biblioteca maior.** Módulos `rede` (cliente HTTP, TCP e um servidor HTTP didático), `estatística`, `cripto`, `brasil` (CPF, CNPJ alfanumérico, CEP, boleto, feriados e dias úteis), `formatos` (JSON, CSV, YAML e TOML), `dados` (tabelas no estilo pandas), `imagens` e `gráfico`, cujas figuras aparecem na saída do editor.
- **Testes embutidos.** O módulo `testes` e `gandr testar`, com cobertura de linhas, funções e ramos e saída em TAP, JUnit e JSON.
- **Ajuda dentro da linguagem.** `ajuda("vetor.ordenar")` e `gandr ajuda` explicam palavras-chave, funções e as classes do próprio programa; as dicas D0002 a D0011 apontam vícios comuns (troca sem variável auxiliar, laço que não muda a condição, recursão sem caso base) sem impedir a execução.
- **Ver o programa rodar.** `gandr executar --passo-a-passo` mostra a pilha, as variáveis e os objetos a cada linha, com volta no tempo; `gandr rastrear` explica cada passo em texto; `medir { }` e `contar operações` contam comparações, trocas e acessos e estimam a ordem de crescimento.
- **Outros dialetos.** Programas de VisuAlg, Portugol Studio, Pituguês, Potigol, Calango, Mapler, Portugol IPT, BIRL, Prisma, Tenda e Guarani rodam direto e herdam as mensagens, o depurador e o corretor; `gandr traduzir` converte para Gandr.
- **Pacotes e tradução.** `pacote.toml`, `gandr pacote instalar` com trava SHA-256, e `gandr traduzir --para python` ou `javascript`.
- **Formatador.** `gandr formatar`, com `--verificar` para o CI.
- **Livro e Aprender.** O livro-texto em `docs/livro` cobre Algoritmos 1 e 2, POO e Estruturas de Dados em 29 capítulos e 8 apêndices, e o Aprender (botão Aprender ou F1 no editor) ensina a linguagem em 40 tópicos com exemplos que rodam ali mesmo. Todos os exemplos dos dois são executados nos testes.

### IDE e editor web

O mesmo editor roda no navegador, compilado para WebAssembly e sem servidor, e como app de computador (Tauri), com o núcleo nativo e as pastas do computador.

- **Teste de mesa.** Uma linha por passo que mudou uma variável ou escreveu algo, com vetores em grade e o passo em foco destacado no código. No modo Conferir o aluno preenche a tabela antes e o editor aponta a primeira célula diferente.
- **Visualizador e Fluxo.** Painel de memória com linha do tempo, setas para os objetos e as estruturas desenhadas a cada passo, mostrando o que entrou e o que mudou. O Fluxo põe os fluxogramas de todas as funções lado a lado num quadro que se navega com a roda e com a pinça do trackpad.
- **Big O.** Mede uma função com n de 10 a 100.000 em entradas aleatória, ordenada e invertida, desenha o gráfico animado, mostra a ordem ajustada com um resumo curto e compara até seis funções no mesmo gráfico, com o ponto onde as curvas se cruzam.
- **UML 2.5.** Os 14 diagramas, gerados do código ou de uma execução e editáveis na aba Diagramas, com peças, ligações, inspetor e desfazer.
- **Editor no nível de uma IDE profissional.** Realce pelo significado, dicas de tipo e de parâmetro no código, usos do nome sob o cursor, lâmpada com correções (Alt+Enter), estrutura do arquivo, busca de símbolos, autocompletar pelo tipo esperado e pelas iniciais, importação automática e refatorações: extrair e embutir variável, função e método, mudar assinatura, apagar com segurança, envolver com `se`, laços e `tente`, e gerar construtor, `paraTexto` e igualdade.
- **Saída sem corte.** O programa usa o hardware inteiro, como numa IDE comum: 10 milhões de linhas de saída aparecem em uns 4 segundos no app e 7 no navegador. O limite de passos só existe no modo prova.
- **Ajuda da IA, opcional e desligada por padrão.** Explica o erro ou o trecho selecionado (botão Explicar junto da seleção, Alt+E) ou dá uma dica sem a resposta, no nível que o aluno escolhe (pistas, médio ou completo). Funciona com o Ollama local, com uma chave da Anthropic ou de um serviço compatível com a API da OpenAI e, no app, com a conta do ChatGPT ou com o Claude Code instalado. A lista de modelos vem sozinha, com o recomendado marcado e o esforço do modelo quando ele permite. No modo prova a ajuda some e o pedido é recusado antes de abrir conexão.
- **Detalhes do dia a dia.** Projetos com vários arquivos, compartilhamento por link, terminal interativo, aba Testes, exercícios com entrega, animação e cinco sons de teclado opcionais, temas claro e escuro.

### Para o professor

- **Turmas do próprio Gandr.** `gandr turmas servir` abre a plataforma de turmas com e-mail e senha, sem Moodle no meio, com os dados num SQLite que fica na faculdade. O professor cria turmas, passa um código de 6 letras ou importa a lista da secretaria, e publica exercícios com prazo, nota máxima, tentativas e desconto por atraso, ou provas com janela de horário. O aluno entrega pelo editor e recebe a nota na hora, pelos testes ocultos.
- **Livro de notas.** Peso por atividade, média de 0 a 10, nota mudada à mão com motivo e histórico, exportação para Excel, CSV e PDF e backup da turma em `.zip`. O aluno vê as próprias notas, as entregas (que abrem no teste de mesa) e os próximos prazos.
- **Painel da turma.** Onde a turma trava, dicas para quem travou, banco de exercícios conferidos pelo corretor, provas e relatório de respostas parecidas.
- **Corretor e similaridade.** `gandr corrigir` corrige a turma inteira numa caixa de areia, com rubrica e modo prova; `gandr similaridade` aponta respostas parecidas mesmo com variáveis renomeadas e laços trocados, com um relatório lado a lado para a revisão humana.
- **Banco de exercícios.** 120 exercícios em `exercicios/`, cada um com gabarito e respostas erradas típicas.
- **Editores dos alunos.** Servidor de linguagem (`gandr lsp`) e depurador (`gandr dap`), com pacotes para VS Code, Neovim, Helix, Zed, JetBrains, Sublime Text e Emacs.

### Desempenho

- No `gandr executar`, as funções numéricas chamadas muitas vezes e os laços que dão muitas voltas viram código de máquina, com os mesmos resultados, erros e contadores do interpretador. Um laço de 10 milhões de voltas leva uns 20 ms, cerca de 30 vezes menos que o Python 3.13, e o `fibonacci` recursivo dos benchmarks roda umas 5 vezes mais rápido que no Python.
- A máquina virtual ficou de 1,2 a 3,7 vezes mais rápida nos programas de `benchmarks/`, e um programa começa a rodar em uns 3 ms a menos.
- `gandr compilar` gera um executável autocontido, e blocos `externo` chamam bibliotecas em C com permissão (`--permitir-ffi`).

### Site

O site do Gandr está em `site/`, com o editor que roda o Gandr no navegador, exemplos em abas, a comparação de desempenho e o roteiro. Ele ainda não foi publicado.

### Limites conhecidos

- A saída em C (`gandr compilar --para c`) cobre só um subconjunto: tipos básicos, controle de fluxo, funções, vetores e textos, sem classes.
- O plugin da JetBrains não foi compilado (precisa do Gradle e do SDK da plataforma), e nenhum pacote de editor foi publicado ainda.
- A ajuda da IA não foi testada contra nenhum provedor de verdade, só contra servidores simulados nos testes.
- O código nativo e os vários núcleos valem só no `gandr` do terminal. O editor web, o app e o executável de `gandr compilar` usam o interpretador e um núcleo, com a mesma saída.
- Programas que passam a maior parte do tempo em objetos, dicionários e textos ainda rodam mais devagar que no Python 3.13.
- A plataforma de turmas ainda não manda e-mail (os links de convite e de senha saem na tela ou no terminal do servidor) nem faz cópia de segurança sozinha.
- O registro padrão de pacotes ainda não existe: valem registros locais, pastas e repositórios Git.
- A sobrecarga de métodos pelo número ou pelo tipo dos parâmetros não existe; parâmetros padrão e nomeados cobrem os mesmos casos.

## 0.2.0 (15 de dezembro de 2026)

Primeira versão do **gandr.** com executáveis prontos para baixar. Ela reúne as fases 1 e 2 do roteiro: a base para Algoritmos e a programação orientada a objetos completa, com módulos.

### Como instalar

Baixe o pacote do seu sistema na lista abaixo, descompacte e rode `gandr executar arquivo.gandr`. Cada pacote traz o executável, o README e a pasta `exemplos`.

| Sistema | Pacote |
|---|---|
| Linux (x86_64) | `gandr-linux-x86_64.tar.gz` |
| macOS com Apple Silicon | `gandr-macos-arm64.tar.gz` |
| macOS com Intel | `gandr-macos-x86_64.tar.gz` |
| Windows (x86_64) | `gandr-windows-x86_64.zip` |

No macOS, na primeira vez, pode ser preciso liberar o executável em Ajustes do Sistema > Privacidade e Segurança, porque ele não é assinado.

### Fase 1: base para Algoritmos

- Variáveis com tipo inferido ou declarado, constantes, interpolação com `"${expr}"`.
- Condicionais, laços `enquanto`, `para`, `para cada`, `escolha` com padrões.
- Funções com parâmetros nomeados e valores padrão, funções anônimas, recursão.
- Vetores, dicionários e textos com a biblioteca padrão em português.
- Níveis por disciplina com `#nível algoritmos1` e `#nível algoritmos2`, que liberam os recursos aos poucos.
- Mensagens de erro didáticas, com explicação, sugestão e `gandr explicar` para cada código.
- Linha de comando com `executar`, `verificar` e `repl`.

### Fase 2: POO completa e módulos

- Classes com construtor, `isto`, `super`, visibilidade, membros estáticos, acessores `obter` e `definir`.
- Herança, classes abstratas e finais, `@sobrescreve`, interfaces com métodos padrão e implementação de várias interfaces.
- Genéricos com restrições, mesclas, extensões e redefinição de operadores (`+`, `==`, `<`, `[]`, `chamar` e outros).
- Registros, enumerações com dados e métodos, `escolha` com verificação de casos, opcionais, tuplas e conjuntos.
- Exceções completas com `tente`, `pegue`, `finalmente` e erros próprios; iteradores próprios; reflexão e decoradores.
- Módulos com `importar` e `exportar`, detecção de importação circular e módulos da biblioteca padrão.
- Nível `#nível poo` para a disciplina de orientação a objetos.

### Exemplos e testes

- A pasta `exemplos/poo` traz os projetos biblioteca, banco, zoológico e uma escola dividida em módulos, oito padrões de projeto e um exemplo para cada princípio SOLID.
- 348 programas de conformidade conferem a saída e as mensagens de erro exatas da linguagem.
