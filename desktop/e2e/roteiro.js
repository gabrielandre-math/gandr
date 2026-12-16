// Roteiro do teste de ponta a ponta do app (desktop/e2e/rodar.sh).
// Roda dentro da janela do app, mexe na interface como o aluno faria e manda
// o relatório ao app pelo comando e2e_fim.
(async () => {
  const linhas = [];
  let falhas = 0;
  const confere = (cond, mensagem, detalhe) => {
    linhas.push(`${cond ? 'ok' : 'FALHOU'}: ${mensagem}${!cond && detalhe !== undefined ? ` (${detalhe})` : ''}`);
    if (!cond) falhas++;
    return cond;
  };
  const fim = () =>
    window.__TAURI_INTERNALS__.invoke('e2e_fim', {
      ok: falhas === 0,
      relatorio: `${linhas.join('\n')}\n${falhas === 0 ? 'tudo certo' : `${falhas} falha(s)`}`,
    });
  const $ = (s) => document.querySelector(s);
  const capturar = async (nome) => {
    await new Promise((r) => requestAnimationFrame(() => setTimeout(r, 400)));
    try {
      await window.__TAURI_INTERNALS__.invoke('e2e_capturar', { nome });
    } catch (e) {
      linhas.push(`aviso: captura ${nome} falhou: ${e}`);
    }
  };
  const dormir = (ms) => new Promise((r) => setTimeout(r, ms));
  async function esperar(cond, ms, oQue) {
    const ate = Date.now() + ms;
    for (;;) {
      const v = cond();
      if (v) return v;
      if (Date.now() > ate) throw new Error(`esperei ${ms} ms por ${oQue}`);
      await dormir(50);
    }
  }
  // A EditorView do CodeMirror 6, pelo mesmo caminho do EditorView.findFromDOM.
  const visao = () => { const c = $('.cm-content'); return (c.cmTile && c.cmTile.root && c.cmTile.root.view) || c.cmView.view; };
  const texto = () => visao().state.doc.toString();
  const trocarCodigo = (codigo) => {
    const v = visao();
    v.dispatch({ changes: { from: 0, to: v.state.doc.length, insert: codigo } });
  };
  const executarPronto = () => {
    const b = $('#btExecutar');
    return b && !b.disabled ? b : null;
  };
  const saida = () => ($('#saida') ? $('#saida').textContent : '');
  const rodape = () => document.body.textContent;
  // Linha (a partir de 1) de cada marca de erro no editor.
  const linhasComErro = () =>
    [...document.querySelectorAll('.cm-lintRange-error')].map((m) => {
      const linha = m.closest('.cm-line');
      return [...linha.parentElement.querySelectorAll(':scope > .cm-line')].indexOf(linha) + 1;
    });

  try {
    await esperar(executarPronto, 60000, 'o núcleo carregar');
    confere(true, 'o núcleo nativo carregou e o botão Executar ficou pronto');

    // 1. O .alg passado na linha de comando abre traduzido e roda com o erro na linha certa.
    await esperar(() => [...document.querySelectorAll('#abasArquivos [role=tab]')].find((a) => a.textContent.includes('divisao.gandr')), 15000, 'a aba divisao.gandr');
    confere(true, 'o divisao.alg da linha de comando abriu como divisao.gandr');
    await esperar(() => texto().includes('c = a \\ b'), 5000, 'o código traduzido no editor');
    const linhaDaConta = texto().split('\n').findIndex((l) => l.includes('c = a \\ b')) + 1;
    executarPronto().click();
    await esperar(() => linhasComErro().length > 0, 15000, 'a marca do erro no editor');
    await esperar(executarPronto, 15000, 'o fim da execução');
    confere(saida().includes('antes'), 'o programa escreveu "antes" antes do erro', saida());
    confere(linhasComErro().includes(linhaDaConta), `o erro ficou marcado na linha ${linhaDaConta} (a divisão por zero)`, linhasComErro().join(','));
    await capturar('1-alg-com-erro');
    confere(/linha\s+\d+/.test($('#erroExecucao').textContent) && $('#erroExecucao').textContent.includes(String(linhaDaConta)), 'a caixa de erro cita a linha', $('#erroExecucao').textContent);

    // 2. Parar interrompe um laço sem fim (com espera, para não bater no
    // limite de passos antes do clique).
    trocarCodigo('importar tempo\nvar n = 0\nenquanto verdadeiro {\n    n += 1\n    tempo.dormir(20)\n}\n');
    await dormir(300);
    executarPronto().click();
    const parar = await esperar(() => $('#btParar'), 5000, 'o botão Parar');
    await dormir(1500);
    await capturar('2-laco-rodando');
    confere(!executarPronto(), 'o laço infinito segue rodando até alguém parar');
    const t0 = performance.now();
    parar.click();
    await esperar(executarPronto, 5000, 'o Executar voltar depois de Parar');
    confere(true, `Parar interrompeu o laço em ${Math.round(performance.now() - t0)} ms`);
    confere(rodape().includes('Programa parado'), 'o aviso diz que o programa parou', rodape().slice(-300));

    // 3. Depois de parar, o núcleo continua respondendo.
    trocarCodigo('escreva("de volta")\n');
    await dormir(300);
    executarPronto().click();
    await esperar(() => saida().includes('de volta'), 10000, 'a saída depois de parar');
    await esperar(executarPronto, 5000, 'o fim da execução');
    confere(true, 'o programa seguinte rodou normalmente');

    // 4. leia() pergunta na Saída e o programa continua com a resposta.
    trocarCodigo('var nome = leia()\nescreva("Olá, " + nome)\n');
    await dormir(300);
    executarPronto().click();
    const campo = await esperar(() => $('#campoLeia'), 10000, 'o campo do leia');
    await capturar('3-leia-perguntando');
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(campo, 'Ana');
    campo.dispatchEvent(new Event('input', { bubbles: true }));
    await dormir(100);
    $('#formLeia').requestSubmit();
    await esperar(() => saida().includes('Olá, Ana'), 10000, 'a resposta do programa');
    await esperar(executarPronto, 5000, 'o fim da execução');
    await capturar('4-leia-respondido');
    confere(true, 'o leia() recebeu "Ana" e o programa escreveu "Olá, Ana"');

    // 5. Um programa de um milhão de passos anda para trás sem travar a tela:
    // enquanto as setas voltam no tempo, a página continua desenhando.
    trocarCodigo('var s = 0\npara i de 1 até 500000 {\n    s = s + 1\n}\nescreva(s)\n');
    await dormir(300);
    $('#btPasso').click();
    await esperar(() => $('#mRotulo') && /de 1\.000\.00\d/.test($('#mRotulo').textContent), 60000, 'a gravação do milhão de passos');
    confere(true, `gravou: ${$('#mRotulo').textContent}`);
    let pior = 0;
    let ultimo = performance.now();
    let medindo = true;
    const quadro = () => {
      const agora = performance.now();
      pior = Math.max(pior, agora - ultimo);
      ultimo = agora;
      if (medindo) requestAnimationFrame(quadro);
    };
    requestAnimationFrame(quadro);
    const tecla = (key) => document.body.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true }));
    document.activeElement && document.activeElement.blur && document.activeElement.blur();
    tecla('End');
    await esperar(() => /^Fim/.test($('#mRotulo').textContent) && $('#mExplicacao').textContent.includes('terminou'), 15000, 'o fim da linha do tempo');
    const sDoPasso = () => {
      const g = [...document.querySelectorAll('#mPilha .variavel, #mPilha [data-nome]')].find((el) => /\bs\b/.test(el.textContent));
      return g ? g.textContent : '';
    };
    for (let k = 0; k < 150; k++) {
      tecla('ArrowLeft');
      await dormir(16);
    }
    await esperar(() => /Passo 999\.85\d de/.test($('#mRotulo').textContent) && !$('#mExplicacao').classList.contains('carregando'), 15000, 'o passo 150 atrás do fim');
    // saltos longos pela barra (Home e End)
    tecla('Home');
    await esperar(() => /Passo 1 de/.test($('#mRotulo').textContent) && !$('#mExplicacao').classList.contains('carregando'), 15000, 'o primeiro passo');
    tecla('End');
    await esperar(() => /^Fim/.test($('#mRotulo').textContent), 15000, 'o fim de novo');
    medindo = false;
    confere(pior < 400, `a tela seguiu desenhando enquanto voltava no tempo (maior intervalo entre quadros: ${Math.round(pior)} ms)`, sDoPasso());
    await capturar('5-milhao-de-passos');

    // 6. Teste de mesa: tabela, grade do vetor e modo conferir.
    trocarCodigo('var v = [5, 2, 8]\nvar t = v[0]\nv[0] = v[1]\nv[1] = t\nescreva(v)\n');
    await dormir(300);
    $('#btPasso').click();
    await esperar(() => $('#mRotulo') && /de 6\b/.test($('#mRotulo').textContent), 15000, 'a gravação da troca');
    $('#abaMesa').click();
    await esperar(() => $('#mesaTabela') && $('#mesaTabela').querySelectorAll('tbody tr').length === 5, 10000, 'as 5 linhas do teste de mesa');
    const casasMudadas = [...document.querySelectorAll('#mesaTabela .mesa-casa.mudou')].map((c) => c.textContent);
    confere(casasMudadas.length === 2, `a grade do vetor destaca as casas trocadas (${casasMudadas.join(' | ')})`);
    await capturar('6-mesa-claro');
    $('#btTema').click();
    await capturar('7-mesa-escuro');
    $('#btTema').click();
    $('#mesaConferir').click();
    await esperar(() => $('#mesaTabela input'), 5000, 'as células para preencher');
    const campos = [...document.querySelectorAll('#mesaTabela input')];
    const respostas = ['[5, 2, 8]', '5', '[2, 2, 8]', '[2, 5, 8]', '[2, 5, 8]'];
    const preencher = (el, valor) => {
      Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(el, valor);
      el.dispatchEvent(new Event('input', { bubbles: true }));
    };
    confere(campos.length === respostas.length, `uma célula para cada mudança e para a saída (${campos.length})`);
    respostas.forEach((r, k) => preencher(campos[k], k === 3 ? '[2, 8, 5]' : r));
    await dormir(100);
    $('#btConferir').click();
    await esperar(() => $('#mesaVeredito'), 5000, 'o veredito');
    confere(/Linha 4 do código: v/.test($('#mesaVeredito').textContent), 'o conferir aponta a primeira célula errada e a linha que a mudou', $('#mesaVeredito').textContent);
    confere(campos[3].closest('td').classList.contains('errada'), 'a célula errada fica marcada');
    await capturar('8-mesa-conferir');
    preencher(campos[3], '[2, 5, 8]');
    await dormir(100);
    $('#btConferir').click();
    await esperar(() => $('#mesaVeredito') && /Tudo certo/.test($('#mesaVeredito').textContent), 5000, 'tudo certo');
    confere(true, 'com a tabela corrigida, o conferir diz que está tudo certo');
  } catch (e) {
    confere(false, 'o roteiro parou', e && e.message ? e.message : String(e));
    linhas.push(`saída: ${JSON.stringify(saida())}`);
    linhas.push(`caixa de erro: ${JSON.stringify($('#erroExecucao') ? $('#erroExecucao').textContent : '')}`);
    linhas.push(`rodapé: ${JSON.stringify($('footer') ? $('footer').textContent : '')}`);
    await capturar('falha');
  }
  await fim();
})();
