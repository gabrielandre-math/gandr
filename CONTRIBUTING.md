# Como contribuir

Relatos de erro, ideias e exercícios de sala de aula são bem-vindos, e não é preciso saber Rust para ajudar.

## Achou um problema?

Abra uma [issue](https://github.com/gabrielandre-math/gandr/issues) com:

1. o programa, o menor que ainda mostra o problema;
2. o que você esperava e o que aconteceu, com a mensagem inteira;
3. a versão (`gandr --versao`, ou o rodapé do editor) e o sistema.

Uma mensagem de erro que confundiu o aluno também é um defeito. Copie a mensagem e conte o que ele entendeu. Tire nomes de alunos antes de publicar.

Uma falha de segurança vai pelo caminho particular do [SECURITY.md](SECURITY.md).

## Quer mandar uma mudança?

Para uma mudança grande, abra uma issue antes, para conversar.

O que você envia entra pela mesma licença do projeto: a [MPL 2.0](LICENSE) no código, e a [CC BY-SA 4.0](docs/livro/LICENSE) no livro e nos exercícios. Mande só o que é seu, ou o que tem uma licença que permita, e diga de onde veio.

Você precisa do [Rust](https://www.rust-lang.org/pt-BR/tools/install) estável. Para mexer no editor, também do Node 20 ou mais novo. O CI roda estes três passos, e a mudança só entra com todos passando:

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

### Onde fica cada coisa

| Pasta | O que tem |
|---|---|
| `crates/` | a linguagem: leitura, tipos, máquina virtual, biblioteca e o comando `gandr` |
| `conformidade/` | programas com a saída e as mensagens exatas |
| `compatibilidade/` | programas da 1.0 que toda versão nova precisa rodar igual |
| `web/` e `desktop/` | o editor e o app de computador |
| `docs/livro/` e `exercicios/` | o livro e o banco de exercícios |

### O que uma mudança traz junto

- **Recurso novo:** programas em `conformidade/`, cada um com o seu `.saida`.
- **Erro novo:** um código e uma explicação no catálogo, e o exemplo em `conformidade/`.
- **Mensagem diferente:** `GANDR_ATUALIZAR=1 cargo test -p gandr_cli --test conformidade` regrava os arquivos esperados. Leia as diferenças antes de enviar.
- **Exercício:** o enunciado, o gabarito, os testes e respostas erradas típicas, no formato de [`docs/testes-e-corretor.md`](docs/testes-e-corretor.md).

Nada disso pode mudar o resultado de um programa que já roda: é a [regra de compatibilidade](docs/compatibilidade.md). Os arquivos de `compatibilidade/` não são editados.

Mensagens, comentários e documentação são em português do Brasil.
