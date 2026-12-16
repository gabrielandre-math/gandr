# App de computador

O editor do Gandr como programa instalado, feito com o [Tauri 2](https://tauri.app). A janela mostra a mesma interface do editor web
(`web/ui`), mas os programas rodam no núcleo nativo em vez do `gandr.wasm`: as operações são as mesmas (`web/chamadas.js`) e as
respostas também (`gandr_web::despachar`). O teste `web/testes/nativo.mjs` roda a conformidade inteira nos dois e compara.

O que muda em relação ao navegador:

- **Pastas do computador.** "Abrir pasta do computador" abre uma pasta como projeto. Ao salvar, o app grava só os arquivos que
  mudaram e não toca num arquivo que outro programa mudou depois da leitura (fica como conflito, com aviso).
- **Salvar.** `Ctrl+S` grava na pasta do projeto; fora de uma pasta, abre a janela do sistema para escolher onde salvar.
- **Abrir com.** `gandr-ide prova.alg` (ou "Abrir com" no sistema) abre o arquivo num projeto só dele. Arquivos do VisuAlg e do
  Portugol são traduzidos para Gandr ao abrir; os gravados em Windows-1252 são lidos certo.
- **Parar.** O botão Parar interrompe o programa na hora, inclusive um `tempo.dormir` longo, sem recarregar o núcleo.
- **Ajuda da IA.** Quem envia o pedido é o app (em Rust), não a página: a página não tem permissão de rede. A chave fica no cofre
  do sistema (Chaves do macOS, Gerenciador de Credenciais do Windows ou o chaveiro do Linux), nunca num arquivo do projeto, e a
  tela só mostra os quatro últimos caracteres. Um `http://` só é aceito para `127.0.0.1` ou `localhost`.
- **Plano em vez de chave.** O ChatGPT entra pela página da OpenAI no navegador (PKCE, volta em `127.0.0.1`); só o token de
  renovação vai para o cofre. O Claude vai pelo Claude Code instalado, com o login da pessoa, rodado numa pasta vazia sem
  ferramentas; o app não guarda token do Claude.
- **Modo prova.** Um exercício com `modo_prova = true`, a opção `--prova` ou `GANDR_PROVA=1` desligam a IA até o app fechar: o
  envio é recusado antes de abrir conexão, e `prova.log`, na pasta de dados do app, guarda o horário e o exercício.

Os programas continuam numa caixa fechada, como no navegador: sem disco, sem rede, sem outros programas, sem variáveis do sistema
e sem bibliotecas nativas.

## Montar e rodar

Precisa do Rust estável com o alvo `wasm32-unknown-unknown`, do Node 20 ou mais novo e, no Linux, da WebKitGTK 4.1
(`libwebkit2gtk-4.1-dev`, `libsoup-3.0-dev`, `libgtk-3-dev`, `librsvg2-dev`).

```sh
sh web/montar.sh                              # a interface, em web/dist
cd desktop/src-tauri
cargo run                                     # o app, sem instalar
../../web/ui/node_modules/.bin/tauri build    # os instaladores, em target/release/bundle
```

A página entra no executável na compilação. Depois de montar de novo, `cargo run` recompila o app sozinho; sem `web/dist`, a
compilação para com o aviso de rodar `sh web/montar.sh`, e para também quando um fonte da interface (`web/*.js`, `web/ui/src`) mudou depois da
última montagem, como depois de um `git pull`: sem isso o app levaria o núcleo novo com a página antiga. O `montar.sh` reinstala as dependências da interface quando o
`package-lock.json` muda (por exemplo, ao trocar de branch).

O workflow `instaladores.yml` monta os instaladores de Linux (deb, rpm, AppImage), macOS (dmg, arm64 e x86_64) e Windows (msi e
exe) e guarda como artefatos. Eles não são assinados: o macOS e o Windows avisam na primeira abertura.

## Testes

```sh
cargo test                                    # canais, pastas, arquivos abertos pelo sistema, chave e modo prova
cargo build -p gandr_ponte && node web/testes/nativo.mjs   # na raiz: os dois núcleos dão as mesmas respostas
(cd desktop/src-tauri && cargo build --features e2e)
sh desktop/e2e/rodar.sh "" capturas           # na raiz: o app de verdade, com capturas da tela
```

O teste de ponta a ponta abre o app com um `.alg` do VisuAlg na linha de comando e roda `desktop/e2e/roteiro.js` dentro da
janela: o arquivo abre traduzido, roda e o erro fica marcado na linha certa; Parar interrompe um laço sem fim; o `leia()` pergunta
na Saída e o programa continua com a resposta. Sem tela, o script usa o `xvfb-run`.

`cargo test` inclui `com_modo_prova_nenhuma_conexao_sai_do_app`: um servidor local conta as conexões recebidas enquanto o app,
em modo prova, tenta pedir uma explicação, listar os modelos e enviar direto; o teste exige zero. Outro teste confere que a
política de segurança da página só deixa falar com o próprio app.
