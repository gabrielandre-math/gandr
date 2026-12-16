<?php
// As notas da atividade LTI no livro de notas do Moodle de teste, em JSON:
//   docker exec -u www-data gandr-moodle php /gandr-testes/notas.php <id da atividade lti>
define('CLI_SCRIPT', true);
require('/var/www/html/config.php');
require_once($CFG->libdir . '/gradelib.php');
$lti = $DB->get_record('lti', ['id' => (int) $argv[1]], '*', MUST_EXIST);
$item = grade_item::fetch(['itemtype' => 'mod', 'itemmodule' => 'lti', 'iteminstance' => $lti->id, 'courseid' => $lti->course]);
$saida = [];
if ($item) {
    foreach ($DB->get_records('grade_grades', ['itemid' => $item->id]) as $g) {
        if ($g->finalgrade === null) {
            continue;
        }
        $saida[] = ['usuario' => (int) $g->userid, 'nota' => (float) $g->finalgrade, 'maximo' => (float) $item->grademax,
            'comentario' => (string) $g->feedback];
    }
}
echo json_encode($saida, JSON_UNESCAPED_UNICODE) . "\n";
