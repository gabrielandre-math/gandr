#!/usr/bin/env sh
# Sobe um Moodle 4.5 de teste em contêineres (PostgreSQL 16 e a imagem oficial
# moodlehq/moodle-php-apache), na rede da própria máquina, e o instala pela
# linha de comando. Uso:
#
#   testes-moodle/subir.sh /caminho/do/codigo/do/moodle
#
# O código do Moodle vem do repositório oficial:
#   git clone --depth 1 -b MOODLE_405_STABLE https://github.com/moodle/moodle.git
#
# O Moodle fica em http://localhost (porta 80) e o banco na porta 5432. A senha
# do administrador é sorteada e fica em testes-moodle/.trabalho/admin.senha,
# só para este Moodle de teste.
set -eu

aqui="$(cd "$(dirname "$0")" && pwd)"
codigo="${1:?diga a pasta do código do Moodle}"
codigo="$(cd "$codigo" && pwd)"
trabalho="$aqui/.trabalho"
mkdir -p "$trabalho/moodledata/lang"
chmod -R 777 "$trabalho/moodledata"

# Pacote de idioma português do Brasil (o oficial, de download.moodle.org).
# Sem acesso a esse endereço, o Moodle de teste fica em inglês.
idioma=en
if [ -d "$trabalho/moodledata/lang/pt_br" ]; then
    idioma=pt_br
elif curl -fsSL -o "$trabalho/pt_br.zip" https://download.moodle.org/download.php/direct/langpack/4.5/pt_br.zip 2>/dev/null; then
    (cd "$trabalho/moodledata/lang" && unzip -q "$trabalho/pt_br.zip")
    chmod -R a+rwX "$trabalho/moodledata/lang"
    idioma=pt_br
fi
rm -f "$trabalho/pt_br.zip"

if [ ! -f "$trabalho/admin.senha" ]; then
    (umask 077; head -c 18 /dev/urandom | base64 | tr -d '/+=' > "$trabalho/admin.senha")
fi
if [ ! -f "$trabalho/banco.senha" ]; then
    (umask 077; head -c 18 /dev/urandom | base64 | tr -d '/+=' > "$trabalho/banco.senha")
fi
senha_banco="$(cat "$trabalho/banco.senha")"

docker rm -f gandr-moodle gandr-moodle-banco >/dev/null 2>&1 || true

docker run -d --name gandr-moodle-banco --network host \
    -e POSTGRES_USER=moodle -e POSTGRES_PASSWORD="$senha_banco" -e POSTGRES_DB=moodle \
    postgres:16 >/dev/null

docker run -d --name gandr-moodle --network host \
    -v "$codigo:/var/www/html" \
    -v "$trabalho/moodledata:/var/www/moodledata" \
    -v "$aqui:/gandr-testes:ro" \
    moodlehq/moodle-php-apache:8.3 >/dev/null

echo "esperando o PostgreSQL..."
i=0
until docker exec gandr-moodle-banco pg_isready -U moodle >/dev/null 2>&1; do
    i=$((i + 1)); [ "$i" -gt 60 ] && { echo "o PostgreSQL não subiu"; exit 1; }
    sleep 1
done
sleep 2

rm -f "$codigo/config.php"
echo "instalando o Moodle (alguns minutos)..."
# O instalador roda como www-data e escreve o config.php na pasta do código.
docker exec gandr-moodle chown www-data /var/www/html
docker exec -u www-data gandr-moodle php /var/www/html/admin/cli/install.php \
    --non-interactive --agree-license --lang=$idioma \
    --wwwroot=http://localhost --dataroot=/var/www/moodledata \
    --dbtype=pgsql --dbhost=127.0.0.1 --dbname=moodle --dbuser=moodle --dbpass="$senha_banco" \
    --fullname="Moodle de teste do Gandr" --shortname=gandr-teste \
    --adminuser=admin --adminpass="$(cat "$trabalho/admin.senha")" --adminemail=admin@localhost.test \
    > "$trabalho/instalacao.log" 2>&1 || { tail -30 "$trabalho/instalacao.log"; exit 1; }

# O Moodle de teste fala com o Gandr em localhost: tira localhost e 127.0.0.1
# da lista de bloqueio do cURL do próprio Moodle.
docker exec -u www-data gandr-moodle php /var/www/html/admin/cli/cfg.php --name=curlsecurityblockedhosts --set=""
docker exec -u www-data gandr-moodle php /var/www/html/admin/cli/cfg.php --name=curlsecurityallowedport --set=""
echo "Moodle pronto em http://localhost"
