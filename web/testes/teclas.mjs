// O que cada tecla faz no editor: Enter, Tab, Backspace, `;`, chaves, aspas, colar,
// desfazer e o encontro delas com a lista de sugestões. Cada caso digita tecla por
// tecla no editor de web/ui (jsdom), com o servidor de linguagem de verdade.
//
//   node web/testes/teclas.mjs      (depois de sh web/montar.sh)
import { montar } from './editor-de-teste.mjs';

const { T, v, w, tecla, por, ver, espera } = await montar({ servidor: true });

/** `{Tab}`, `{Enter}`, `{...}`: teclas; `{lista}`: espera as sugestões; o resto, letra por letra. */
async function digitar(t) {
  for (const m of t.matchAll(/\{(Enter|Tab|STab|Backspace|Escape|lista|desfazer)\}|([\s\S])/g)) {
    if (m[1] === 'lista') {
      for (let k = 0; k < 40 && T.completionStatus(v.state) !== 'active'; k++) await espera(10);
      await espera(90); // o Enter que já vinha no caminho não aceita a lista recém-aberta
    } else if (m[1] === 'desfazer') T.undo(v);
    else if (m[1] === 'STab') tecla('Tab', { shiftKey: true });
    else tecla(m[1] || (m[2] === '\n' ? 'Enter' : m[2]));
  }
}
let falhas = 0;
let total = 0;
function confere(ok, nome, detalhe) {
  total++;
  if (ok) return;
  falhas++;
  console.log(`FALHOU: ${nome}\n${typeof detalhe === 'string' ? detalhe : JSON.stringify(detalhe)}`);
}
async function caso(nome, antes, teclas, depois) {
  por(antes);
  await digitar(teclas);
  const r = ver();
  confere(r === depois, nome, `  ficou:    ${JSON.stringify(r)}\n  esperado: ${JSON.stringify(depois)}`);
}

// ----- programas inteiros, como um aluno digita --------------------------------------------------
await caso('algoritmo com se e senao', '', 'se (nota > 5) {\nescreva("a");\n} senao {\nescreva("b");\n}\nfim', 'se (nota > 5) {\n    escreva("a");\n} senao {\n    escreva("b");\n}\nfim‸');
await caso('classe com construtor e método', '', 'classe Conta {\nsaldo: real;\nconstrutor(s: real) {\nisto.saldo = s;\n}\n}\nx', 'classe Conta {\n    saldo: real;\n    construtor(s: real) {\n        isto.saldo = s;\n    }\n}\nx‸');
await caso('blocos do VisuAlg', '', 'se x > 1 entao\nescreva(1);\nsenao\nescreva(2);\nfimse\n', 'se x > 1 entao\n    escreva(1);\nsenao\n    escreva(2);\nfimse\n‸');
await caso('repita volta no ate', '', 'repita\nx = 1;\nate x > 1;\n', 'repita\n    x = 1;\nate x > 1;\n‸');
await caso('casos da escolha', '', 'escolha x {\ncaso 1: escreva(1);\ncaso 2:\nescreva(2);\npadrao:\nescreva(3);\n}\n', 'escolha x {\n    caso 1: escreva(1);\n    caso 2:\n        escreva(2);\n    padrao:\n        escreva(3);\n}\n‸');
await caso('conta que segue na outra linha', '', 'var a = 1 +\n2;\nb', 'var a = 1 +\n    2;\nb‸');

// ----- Enter -------------------------------------------------------------------------------------
await caso('Enter entre chaves abre o bloco', 'se a {‸}', '\n', 'se a {\n    ‸\n}');
await caso('Enter no meio do comentário', '    // um dois‸ tres', '\n', '    // um dois\n    // ‸tres');
await caso('Enter no fim do comentário', 'se a {\n    // um‸\n}', '\n', 'se a {\n    // um\n    ‸\n}');
await caso('/** abre a documentação', '/**‸', '\n', '/**\n * ‸\n */');
await caso('a documentação continua', '/**\n * oi‸\n */', '\n', '/**\n * oi\n * ‸\n */');
await caso('Enter no meio de um texto', 'escreva("oi ‸mundo");', '\n', 'escreva("oi " +\n        "‸mundo");');
await caso('Enter depois de um nome novo', '', 'var cont\n', 'var cont\n‸');
await caso('Enter com a palavra já inteira', '', 'enquanto x > 1 faca{lista}\n', 'enquanto x > 1 faca\n    ‸');
await caso('Enter aceita a sugestão que completa', '', 'escr{lista}\n', 'escreva(‸)');

// ----- fechos, aspas e ponto e vírgula --------------------------------------------------------------
await caso('passa por cima do ) que já existe', 'f(1‸)', ')', 'f(1)‸');
await caso('põe o ) que falta', 'f(g(1‸)', ')', 'f(g(1)‸)');
await caso('passa por cima da chave da linha de baixo', 'se a {\n    b;\n    ‸\n}', '}', 'se a {\n    b;\n}‸');
await caso('põe a } que falta', 'se a {\n    se b {\n        c;\n    ‸\n}', '}', 'se a {\n    se b {\n        c;\n    }‸\n}');
await caso('aspas: fecha e passa por cima', 'f("a‸")', '"', 'f("a"‸)');
await caso('aspas num comentário ficam sozinhas', '// ‸', '"', '// "‸');
await caso('apóstrofo dentro do texto', 'f("copo d‸")', "'", 'f("copo d\'‸")');
await caso('${ dentro do texto fecha sozinho', 'f("‸")', '${nome}!', 'f("${nome}!‸")');
await caso('; dentro dos parênteses vai para o fim', '', 'escreva("oi";', 'escreva("oi");‸');
await caso('desfazer devolve o ; para onde foi digitado', '', 'escreva("oi";{desfazer}', 'escreva("oi";‸)');
await caso('; por cima do ;', 'f(1)‸;', ';', 'f(1);‸');
await caso('; no texto é só um ;', 'f("a‸")', ';', 'f("a;‸")');
await caso('Backspace entre aspas vazias apaga as duas', '', 'f("{Backspace}', 'f(‸)');
await caso('envolver a seleção', 'x = ‸a + b‸;', '(', 'x = (‸a + b‸);');

// ----- Tab ---------------------------------------------------------------------------------------
await caso('Tab vai para o recuo do bloco', 'se a {\n    se b {\n‸\n    }\n}', '{Tab}', 'se a {\n    se b {\n        ‸\n    }\n}');
await caso('Tab no recuo certo não sai do lugar', 'se a {\n    ‸\n}', '{Tab}', 'se a {\n    ‸\n}');
await caso('outro Tab passa um nível', 'se a {\n‸\n}', '{Tab}{Tab}', 'se a {\n        ‸\n}');
await caso('e Shift+Tab desfaz esse nível', 'se a {\n‸\n}', '{Tab}{Tab}{STab}', 'se a {\n    ‸\n}');
await caso('Tab traz de volta a linha longe demais', 'se a {\n            ‸b();\n}', '{Tab}', 'se a {\n    ‸b();\n}');
await caso('Tab numa escolha alterna entre o caso e o código dele', 'escolha x {\n    caso 1: a();\n    ‸\n}', '{Tab}', 'escolha x {\n    caso 1: a();\n        ‸\n}');
await caso('Tab no meio da linha põe um espaço', 'x‸y', '{Tab}', 'x ‸y');
await caso('outro Tab anda até a próxima coluna', 'x‸y', '{Tab}{Tab}', 'x   ‸y');
await caso('o espaço de quem digita não dobra o do Tab', '', 'retorna{lista}{Tab} x', 'retorna x‸');
await caso('o ; fica no lugar do espaço do Tab', '', 'retorna{lista}{Tab};', 'retorna;‸');
await caso('Tab numa variável inteira só fecha a lista', 'var nota = 1;\n‸', 'nota{lista}{Tab}', 'var nota = 1;\nnota‸');
await caso('Shift+Tab de uma coluna quebrada volta para a certa', '      x‸', '{STab}', '    x‸');
await caso('Tab com a seleção no recuo não a embaralha', 'a {\n ‸  ‸     b\n}', '{Tab}c', 'a {\n     c‸     b\n}');

// ----- recuo com código pela metade ------------------------------------------------------------------
await caso('um ( esquecido não empurra a linha de baixo', 'f(1;‸', '\na', 'f(1;\na‸');
await caso('duas aberturas na mesma linha são um nível', 'v.mapear(‸);', 'funcao(x) {\nretorna x;\n}', 'v.mapear(funcao(x) {\n    retorna x;\n}‸);');
await caso('senao na própria linha fica com o seu se', 'para i de 1 ate 3 {\n    se a { b(); }‸\n}', '\nsenao {\nc();', 'para i de 1 ate 3 {\n    se a { b(); }\n    senao {\n        c();‸\n    }\n}');
await caso('fechar com ) na linha de baixo', '', 'f(\n1,\n2\n);', 'f(\n    1,\n    2\n);‸');
await caso('fechar com ] na linha de baixo', '', 'var v = [\n[1, 2],\n[3]\n];', 'var v = [\n    [1, 2],\n    [3]\n];‸');
await caso('a cadeia de métodos continua no recuo dela', 'var r = v\n    .filtrar(f)‸', '\n.somar();\nx', 'var r = v\n    .filtrar(f)\n    .somar();\nx‸');
await caso('o ( entre crases é um caractere', 'se c == ‸ {\n}', '`(`', 'se c == `(`‸ {\n}');
await caso('texto de três aspas não atravessa o recuo', '', 'se a {\nvar t = """\n<b> (1\n""";\nx', 'se a {\n    var t = """\n    <b> (1\n    """;\n    x‸\n}');
await caso('parêntese num texto ou comentário não ganha par', '', '// :( {\na', '// :( {\na‸');
await caso('/ fecha o comentário de documentação', '', '/**\nSoma.\n/\nx', '/**\n * Soma.\n */\nx‸');
await caso('Tab sai dos parênteses', 'f(1‸);', '{Tab}', 'f(1)‸;');
await caso('Tab sai do texto', 'f("a‸");', '{Tab}', 'f("a"‸);');
await caso('Tab com seleção recua as linhas', '‸a;\nb;‸', '{Tab}', '    ‸a;\n    b;‸');
await caso('Shift+Tab volta o recuo', '        x‸', '{STab}', '    x‸');
await caso('Tab sem esperar a lista', '', 'escr{Tab}', 'escreva(‸)');
await caso('se e Tab abre o bloco', '', 'se{lista}{Tab}', 'se ‸condicao‸ {\n    \n}');
await caso('para e Tab abre o laço com contador', '', 'para{lista}{Tab}', 'para ‸i‸ de 1 ate 10 {\n    \n}');
await caso('os campos do trecho andam com Tab', '', 'para{lista}{Tab}k{Tab}0{Tab}5{Tab}x', 'para k de 0 ate 5 {\n    x‸\n}');

// ----- sugestões ----------------------------------------------------------------------------------
async function lista(antes, teclas) {
  por(antes);
  await digitar(teclas);
  await espera(150);
  return T.completionStatus(v.state) === 'active' ? T.currentCompletions(v.state).map((o) => o.label) : null;
}
for (const [nome, antes, teclas] of [
  ['nome de variável nova', '', 'var c'],
  ['nome de função nova', '', 'funcao som'],
  ['parâmetro novo', '', 'funcao soma(a'],
  ['parâmetro de método', 'classe A {\n    ‸\n}', 'falar(t'],
  ['comentário', '', '// se'],
  ['comentário de bloco', '/* ‸ */', 'se'],
  ['texto', 'escreva("‸")', 'se'],
  ['número', '', 'var a = 1e'],
  ['ponto do número', '', 'var a = 1.'],
]) {
  const r = await lista(antes, teclas);
  confere(r === null, `a lista não abre em: ${nome}`, r?.slice(0, 5));
}
{
  let r = await lista('', 'se');
  confere(r?.[0] === 'se', 'a palavra digitada inteira vem primeiro', r?.slice(0, 4));
  r = await lista('', 'funcao f(a: in');
  confere(r?.[0] === 'inteiro' && !r.includes('inverter'), 'depois de : só aparecem tipos', r);
  r = await lista('var nota = 1;\nescreva("‸")', '${no');
  confere(r?.[0] === 'nota', 'dentro de ${ } a lista abre com as variáveis', r?.slice(0, 4));
  r = await lista('', 'esrceva');
  confere(r?.[0] === 'escreva', 'duas letras trocadas ainda acham escreva', r);
  r = await lista('', 'x');
  confere(!r?.includes('texto'), 'uma letra só não procura no meio dos nomes', r);
  r = await lista('', 'le');
  confere(r?.[0] === 'leia', 'leia vem antes das outras funções da biblioteca', r?.slice(0, 4));
  r = await lista('classe A {\n    ‸\n}', 'con');
  confere(/^construtor\(/.test(r?.[0]) && !r.includes('conectar'), 'no corpo da classe vem o construtor', r);
  r = await lista('funcao dobro(x: inteiro): inteiro { retorna x * 2; }\n‸', 'mapear([1], do');
  confere(r?.[0] === 'dobro', 'a função entra como valor', r?.slice(0, 4));
}
await caso('função como valor entra sem parênteses', 'funcao dobro(x: inteiro): inteiro { retorna x * 2; }\n‸', 'mapear([1], dob{lista}{Tab}', 'funcao dobro(x: inteiro): inteiro { retorna x * 2; }\nmapear([1], dobro‸)');
await caso('função sem parâmetros deixa o cursor depois', 'funcao oi() { escreva(1); }\n‸', 'oi{lista}{Tab}', 'funcao oi() { escreva(1); }\noi()‸');
confere(T.quaseIgual('equanto', 'enquanto') && T.quaseIgual('escreav', 'escreva') && !T.quaseIgual('conta', 'escreva'), 'erro de digitação de uma letra');

// ----- formatar e erros na linha que ainda se escreve ------------------------------------------------
{
  por('se 1<2 {\nescreva(  "a" ,1‸ )\n     }\n// fim\n');
  const antes = ver();
  T.aplicarFormato('se 1 < 2 {\n    escreva("a", 1);\n}\n// fim\n');
  confere(ver() === 'se 1 < 2 {\n    escreva("a", 1‸);\n}\n// fim\n', 'formatar deixa o cursor onde estava', ver());
  T.undo(v);
  confere(ver() === antes, 'desfazer a formatação volta tudo de uma vez', ver());
  const erro = (linha) => ({ severidade: 'erro', codigo: 'E1001', mensagem: 'faltou um valor', linha, coluna: 1 });
  const vermelhas = () => v.dom.querySelectorAll('.cm-lintRange-error').length;
  por('var a = 1;\n‸\nescreva(a);');
  await digitar('var b = ');
  T.mostrarDiagnosticos([erro(2), erro(3)]);
  confere(vermelhas() === 0, 'a linha pela metade não fica vermelha enquanto se escreve', vermelhas());
  v.dispatch({ selection: { anchor: 0 } });
  await espera(10);
  confere(vermelhas() === 2, 'sair da linha mostra os erros dela', vermelhas());
  por('‸');
  await digitar('var b = ;');
  T.mostrarDiagnosticos([erro(1)]);
  confere(vermelhas() === 1, 'a linha terminada mostra o erro na hora', vermelhas());
  T.mostrarDiagnosticos([]);
}

// ----- colar e desfazer ---------------------------------------------------------------------------
{
  const colar = (antes, t) => {
    por(antes);
    const limpo = T.limparColado(t);
    v.dispatch({ ...v.state.replaceSelection(limpo), userEvent: 'input.paste' });
    return ver();
  };
  let r = colar('se a {\n    ‸\n}', 'para i de 1 ate 3 {\nescreva(i);\n}');
  confere(r === 'se a {\n    para i de 1 ate 3 {\n        escreva(i);\n    }‸\n}', 'colar acerta o recuo', r);
  r = colar('', '\tescreva(“oi”);\u00a0');
  confere(r === '    escreva("oi"); ‸', 'colar de um PDF endireita aspas, tabulação e espaço', r);
  por('');
  await digitar('var a = 1;\nvar b = 2;');
  T.undo(v);
  confere(v.state.doc.toString().startsWith('var a = 1;\nvar b'), 'desfazer volta um pedaço, não as duas linhas', ver());
}

// ----- aspas de teclado com teclas mortas ------------------------------------------------------------
{
  por('escreva(‸)');
  v.dispatch({ changes: { from: 8, insert: '"' }, selection: { anchor: 9 }, userEvent: 'input.type.compose' });
  v.contentDOM.dispatchEvent(new w.CompositionEvent('compositionend', { data: '"', bubbles: true }));
  await espera(20);
  confere(ver() === 'escreva("‸")', 'a aspa de tecla morta também fecha', ver());
}

console.log(`${total - falhas} de ${total} verificações das teclas passaram`);
process.exit(falhas ? 1 : 0);
