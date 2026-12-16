#!/usr/bin/env sh
# O teste do caminho inteiro num Moodle de verdade. Sobe o Moodle de teste (se
# ainda não estiver no ar), cadastra o Gandr e a turma de teste, sobe o
# `gandr lti servir` na porta 8040 e roda o caminho.mjs. Uso, na raiz do Gandr:
#
#   testes-moodle/rodar.sh /caminho/do/codigo/do/moodle
#
# Com GANDR_EXEMPLO=1, em vez do teste, monta uma turma de exemplo (dez alunos
# entregando nas três atividades) e deixa o Gandr no ar, com o endereço do
# painel da professora na última linha, até o Ctrl+C.
#
# Precisa de Docker, Node 22 e do editor web montado (sh web/montar.sh).
set -eu

aqui="$(cd "$(dirname "$0")" && pwd)"
raiz="$(cd "$aqui/.." && pwd)"
trabalho="$aqui/.trabalho"
porta=8040
gandr_url="http://localhost:$porta"

if ! docker exec gandr-moodle true >/dev/null 2>&1; then
    sh "$aqui/subir.sh" "${1:?diga a pasta do código do Moodle}"
fi

echo "cadastrando o Gandr e a turma de teste no Moodle..."
docker exec -u www-data gandr-moodle php /gandr-testes/preparar.php "$gandr_url" /var/www/moodledata/gandr-contas.json
cp "$trabalho/moodledata/gandr-contas.json" "$trabalho/contas.json"

cargo build -q --release -p gandr_cli --manifest-path "$raiz/Cargo.toml"
gandr="$raiz/target/release/gandr"

cd "$trabalho"
[ -f chaves/ferramenta.json ] || "$gandr" lti chaves --saida chaves >/dev/null
rm -rf dados
cliente="$(sed -n 's/.*"cliente": "\([^"]*\)".*/\1/p' contas.json)"
implantacao="$(sed -n 's/.*"implantacao": "\([^"]*\)".*/\1/p' contas.json)"
cat > lti.toml <<EOF
[ferramenta]
endereco = "$gandr_url"
escutar = "127.0.0.1:$porta"
chave = "chaves/ferramenta.json"
editor = "$raiz/web/dist"
entregas = "entregas"
nome = "Gandr"
dados = "dados"

[[plataforma]]
nome = "Moodle de teste"
emissor = "http://localhost"
cliente = "$cliente"
implantacoes = ["$implantacao"]
autorizacao = "http://localhost/mod/lti/auth.php"
token = "http://localhost/mod/lti/token.php"
jwks = "http://localhost/mod/lti/certs.php"

[[exercicio]]
id = "primo"
arquivo = "$raiz/exercicios/algoritmos1/05_lacos/03_primo/exercicio.toml"

[[exercicio]]
id = "fatorial"
arquivo = "$raiz/exercicios/algoritmos1/05_lacos/02_fatorial/exercicio.toml"

[[exercicio]]
id = "soma"
arquivo = "$raiz/exercicios/algoritmos1/05_lacos/01_soma_1_a_n/exercicio.toml"
EOF

"$gandr" lti servir --config lti.toml > servidor.log 2>&1 &
servidor=$!
trap 'kill $servidor 2>/dev/null || true' EXIT INT TERM
i=0
until curl -fs "$gandr_url/.well-known/jwks.json" >/dev/null 2>&1; do
    i=$((i + 1)); [ "$i" -gt 50 ] && { cat servidor.log; exit 1; }
    sleep 0.2
done

if [ -n "${GANDR_EXEMPLO:-}" ]; then
    node "$aqui/turma-de-exemplo.mjs" "$trabalho/contas.json" http://localhost "$gandr_url" "$gandr"
    echo "o Gandr fica no ar em $gandr_url até o Ctrl+C"
    wait "$servidor"
else
    node "$aqui/caminho.mjs" "$trabalho/contas.json" http://localhost "$gandr_url"
fi
