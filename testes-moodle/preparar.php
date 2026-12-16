<?php
// Prepara o Moodle de teste para o Gandr: cadastra o Gandr como ferramenta
// LTI 1.3, cria uma disciplina com uma professora e dez alunos de teste, e
// três atividades (os exercícios primo, fatorial e soma). Roda dentro do
// contêiner:
//
//   docker exec -u www-data gandr-moodle php /gandr-testes/preparar.php \
//       http://localhost:8040 /var/www/moodledata/gandr-contas.json
//
// Escreve em JSON o que o lti.toml do Gandr precisa (cliente e implantação)
// e as contas de teste, com senhas sorteadas, só para este Moodle de teste.

define('CLI_SCRIPT', true);
require('/var/www/html/config.php');
require_once($CFG->libdir . '/clilib.php');
require_once($CFG->dirroot . '/mod/lti/locallib.php');
require_once($CFG->dirroot . '/course/lib.php');
require_once($CFG->dirroot . '/course/modlib.php');
require_once($CFG->dirroot . '/user/lib.php');
require_once($CFG->dirroot . '/enrol/manual/lib.php');

$ferramenta = rtrim($argv[1] ?? 'http://localhost:8040', '/');
$saida = $argv[2] ?? '/var/www/moodledata/gandr-contas.json';

\core\session\manager::set_user(get_admin());
set_config('noreplyaddress', 'noreply@localhost.test');
$CFG->noemailever = true;

function senha_sorteada(): string {
    return 'Gt' . bin2hex(random_bytes(6)) . '!9';
}

// ----- a ferramenta --------------------------------------------------------------------

$tipo = $DB->get_record('lti_types', ['name' => 'Gandr']);
if (!$tipo) {
    $t = new stdClass();
    $t->state = LTI_TOOL_STATE_CONFIGURED;
    $c = new stdClass();
    $c->lti_typename = 'Gandr';
    $c->lti_description = 'Editor e corretor do Gandr';
    $c->lti_toolurl = $ferramenta . '/lti/lancar';
    $c->lti_ltiversion = LTI_VERSION_1P3;
    $c->lti_keytype = LTI_JWK_KEYSET;
    $c->lti_publickeyset = $ferramenta . '/.well-known/jwks.json';
    $c->lti_initiatelogin = $ferramenta . '/lti/login';
    $c->lti_redirectionuris = $ferramenta . '/lti/lancar';
    $c->lti_contentitem = 1;
    $c->lti_toolurl_ContentItemSelectionRequest = $ferramenta . '/lti/lancar';
    $c->lti_coursevisible = LTI_COURSEVISIBLE_ACTIVITYCHOOSER;
    $c->lti_launchcontainer = LTI_LAUNCH_CONTAINER_EMBED_NO_BLOCKS;
    $c->lti_sendname = LTI_SETTING_ALWAYS;
    $c->lti_sendemailaddr = LTI_SETTING_ALWAYS;
    $c->lti_acceptgrades = LTI_SETTING_ALWAYS;
    $c->lti_organizationid_default = LTI_DEFAULT_ORGID_SITEID;
    $c->lti_customparameters = '';
    $c->ltiservice_gradesynchronization = 2;
    $c->ltiservice_memberships = 0;
    $c->ltiservice_toolsettings = 0;
    $id = lti_add_type($t, $c);
    $tipo = $DB->get_record('lti_types', ['id' => $id], '*', MUST_EXIST);
}

// ----- a disciplina, as pessoas e as matrículas ----------------------------------------

$curso = $DB->get_record('course', ['shortname' => 'ALG1-GANDR']);
if (!$curso) {
    $d = new stdClass();
    $d->fullname = 'Algoritmos 1 (teste do Gandr)';
    $d->shortname = 'ALG1-GANDR';
    $d->category = $DB->get_field_select('course_categories', 'MIN(id)', '1=1');
    $d->summary = 'Disciplina de teste com o Gandr.';
    $d->format = 'topics';
    $d->numsections = 3;
    $curso = create_course($d);
}

$pessoas = [
    ['prof.helena', 'Helena', 'Duarte', 'editingteacher'],
    ['aluno.bruno', 'Bruno', 'Teixeira', 'student'],
    ['aluna.carla', 'Carla', 'Moreira', 'student'],
    ['aluno.diego', 'Diego', 'Fontes', 'student'],
    ['aluna.erica', 'Érica', 'Paiva', 'student'],
    // a turma de exemplo (turma-de-exemplo.mjs) usa também estes
    ['aluno.felipe', 'Felipe', 'Ramos', 'student'],
    ['aluna.iara', 'Iara', 'Souza', 'student'],
    ['aluno.joao', 'João', 'Batista', 'student'],
    ['aluna.lara', 'Lara', 'Campos', 'student'],
    ['aluno.marcos', 'Marcos', 'Vieira', 'student'],
    ['aluna.nina', 'Nina', 'Albuquerque', 'student'],
];
$manual = enrol_get_plugin('manual');
$instancia = $DB->get_record('enrol', ['courseid' => $curso->id, 'enrol' => 'manual'], '*', MUST_EXIST);
$contas = [];
foreach ($pessoas as [$login, $nome, $sobrenome, $papel]) {
    $senha = senha_sorteada();
    $u = $DB->get_record('user', ['username' => $login]);
    if (!$u) {
        $id = user_create_user((object) [
            'username' => $login,
            'password' => $senha,
            'firstname' => $nome,
            'lastname' => $sobrenome,
            'email' => $login . '@localhost.test',
            'auth' => 'manual',
            'confirmed' => 1,
            'mnethostid' => $CFG->mnet_localhost_id,
            'lang' => $CFG->lang,
        ], true, false);
        $u = $DB->get_record('user', ['id' => $id], '*', MUST_EXIST);
    } else {
        update_internal_user_password($u, $senha);
    }
    $papelid = $DB->get_field('role', 'id', ['shortname' => $papel], MUST_EXIST);
    $manual->enrol_user($instancia, $u->id, $papelid);
    $contas[] = ['login' => $login, 'senha' => $senha, 'nome' => "$nome $sobrenome", 'papel' => $papel, 'id' => (int) $u->id];
}

// ----- as atividades ---------------------------------------------------------------------

// nome no Moodle => exercício do Gandr (o parâmetro exercicio=...)
// A Prova 1 abre a primeira prova criada no painel (o banco do Gandr começa vazio a cada teste).
$atividades = ['Número primo' => 'primo', 'Fatorial' => 'fatorial', 'Soma de 1 a n' => 'soma', 'Prova 1' => 'prova:1'];
$modulos = [];
$secao = 1;
foreach ($atividades as $nome => $exercicio) {
    $atividade = $DB->get_record('lti', ['course' => $curso->id, 'name' => $nome]);
    if (!$atividade) {
        $m = new stdClass();
        $m->modulename = 'lti';
        $m->module = $DB->get_field('modules', 'id', ['name' => 'lti'], MUST_EXIST);
        $m->course = $curso->id;
        $m->section = $secao;
        $m->visible = 1;
        $m->name = $nome;
        $m->introeditor = ['text' => str_starts_with($exercicio, 'prova:')
            ? 'Prova no editor do Gandr, no horário marcado pelo professor. A nota vai para o livro de notas.'
            : 'Exercício no editor do Gandr. A nota vai para o livro de notas.',
            'format' => FORMAT_HTML, 'itemid' => 0];
        $m->typeid = $tipo->id;
        $m->toolurl = '';
        $m->securetoolurl = '';
        $m->instructorcustomparameters = 'exercicio=' . $exercicio;
        $m->launchcontainer = LTI_LAUNCH_CONTAINER_EMBED_NO_BLOCKS;
        $m->instructorchoicesendname = 1;
        $m->instructorchoicesendemailaddr = 1;
        $m->instructorchoiceacceptgrades = 1;
        $m->grade = 10;
        $m->ltiservice_gradesynchronization = 2;
        $m->icon = '';
        $m->secureicon = '';
        $m->showtitlelaunch = 1;
        $m->showdescriptionlaunch = 0;
        $info = create_module($m);
        $atividade = $DB->get_record('lti', ['id' => $info->instance], '*', MUST_EXIST);
    }
    $cm = get_coursemodule_from_instance('lti', $atividade->id, $curso->id, false, MUST_EXIST);
    $modulos[$exercicio] = ['atividade' => (int) $cm->id, 'lti' => (int) $atividade->id];
}

$resultado = [
    'emissor' => $CFG->wwwroot,
    'cliente' => $tipo->clientid,
    'implantacao' => (string) $tipo->id,
    'curso' => (int) $curso->id,
    'atividade' => $modulos['primo']['atividade'],
    'lti' => $modulos['primo']['lti'],
    'atividades' => $modulos,
    'contas' => $contas,
];
$antigo = umask(077);
file_put_contents($saida, json_encode($resultado, JSON_PRETTY_PRINT | JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES));
umask($antigo);
echo json_encode([
    'cliente' => $resultado['cliente'],
    'implantacao' => $resultado['implantacao'],
    'curso' => $resultado['curso'],
    'atividade' => $resultado['atividade'],
], JSON_UNESCAPED_SLASHES) . "\n";
