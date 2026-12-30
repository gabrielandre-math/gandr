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
    await new Promise((r) => requestAnimationFrame(() => setTimeout(r, 900)));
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
    // o convite do guia de primeiros passos cobriria o editor nas capturas
    for (let i = 0; i < 40 && !$('#guiaAgoraNao'); i++) await new Promise((r) => setTimeout(r, 100));
    $('#guiaAgoraNao')?.click();
    confere(true, 'o núcleo nativo carregou e o botão Executar ficou pronto');

    // 1. O .alg passado na linha de comando abre traduzido e roda com o erro na linha certa.
    await esperar(() => [...document.querySelectorAll('#abasArquivos [role=tab]')].find((a) => a.textContent.includes('divisao.gandr')), 15000, 'a aba divisao.gandr');
    confere(true, 'o divisao.alg da linha de comando abriu como divisao.gandr');
    await esperar(() => texto().includes('c = a / b'), 5000, 'o código traduzido no editor');
    const linhaDaConta = texto().split('\n').findIndex((l) => l.includes('c = a / b')) + 1;
    executarPronto().click();
    await esperar(() => linhasComErro().length > 0, 15000, 'a marca do erro no editor');
    await esperar(executarPronto, 15000, 'o fim da execução');
    confere(saida().includes('antes'), 'o programa escreveu "antes" antes do erro', saida());
    confere(linhasComErro().includes(linhaDaConta), `o erro ficou marcado na linha ${linhaDaConta} (a divisão por zero)`, linhasComErro().join(','));
    await capturar('1-alg-com-erro');
    confere(/linha\s+\d+/.test($('#erroExecucao').textContent) && $('#erroExecucao').textContent.includes(String(linhaDaConta)), 'a caixa de erro cita a linha', $('#erroExecucao').textContent);

    // 2. Parar interrompe um laço sem fim (com espera, para não bater no
    // limite de passos antes do clique).
    trocarCodigo('importar tempo;\nvar n = 0;\nenquanto verdadeiro {\n    n += 1;\n    tempo.dormir(20);\n}\n');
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
    trocarCodigo('escreva("de volta");\n');
    await dormir(300);
    executarPronto().click();
    await esperar(() => saida().includes('de volta'), 10000, 'a saída depois de parar');
    await esperar(executarPronto, 5000, 'o fim da execução');
    confere(true, 'o programa seguinte rodou normalmente');

    // 4. leia() pergunta na Saída e o programa continua com a resposta.
    trocarCodigo('var nome = leia();\nescreva("Olá, " + nome);\n');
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

    // 4b. Saída grande: chega aos pedaços pelo evento gandr-saida, o terminal
    // só desenha o que aparece e a tela segue respondendo.
    trocarCodigo('var v: inteiro[] = [];\npara i de 1 até 300000 {\n    v.adicionar(i);\n}\npara cada x em v {\n    escreva(x);\n}\nescreva("fim");\n');
    await dormir(300);
    {
      let piorQuadro = 0;
      let antes = performance.now();
      let medir = true;
      const q = () => {
        const agora = performance.now();
        piorQuadro = Math.max(piorQuadro, agora - antes);
        antes = agora;
        if (medir) requestAnimationFrame(q);
      };
      requestAnimationFrame(q);
      const t0 = performance.now();
      executarPronto().click();
      // numa máquina rápida ela termina entre uma olhada e outra: a última linha na tela também prova que rodou
      await esperar(() => !executarPronto() || saida().includes('fim'), 5000, 'o começo da execução grande');
      await esperar(executarPronto, 180000, 'o fim da saída de 300 mil linhas');
      const ms = Math.round(performance.now() - t0);
      medir = false;
      await esperar(() => saida().includes('fim'), 5000, 'a última linha no terminal');
      const desenhadas = document.querySelectorAll('#saida .terminal-linha').length;
      confere(document.body.textContent.includes('300.001 linhas'), `as 300 mil linhas chegaram inteiras em ${ms} ms`, document.body.textContent.slice(-300));
      confere(desenhadas > 0 && desenhadas < 200, `o terminal desenha só as linhas visíveis (${desenhadas})`);
      confere(piorQuadro < 1500, `a tela seguiu respondendo durante a saída grande (maior intervalo entre quadros: ${Math.round(piorQuadro)} ms)`);
      await capturar('4b-saida-grande');
    }

    // 5. Um programa de um milhão de passos anda para trás sem travar a tela:
    // enquanto as setas voltam no tempo, a página continua desenhando.
    trocarCodigo('var s = 0;\npara i de 1 até 500000 {\n    s = s + 1;\n}\nescreva(s);\n');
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
    trocarCodigo('var v = [5, 2, 8];\nvar t = v[0];\nv[0] = v[1];\nv[1] = t;\nescreva(v);\n');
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
    confere(/O valor de v depois da linha 4 não é esse/.test($('#mesaVeredito').textContent), 'o conferir aponta a primeira célula errada e a linha que a mudou', $('#mesaVeredito').textContent);
    confere(campos[3].closest('td').classList.contains('errada'), 'a célula errada fica marcada');
    await capturar('8-mesa-conferir');
    preencher(campos[3], '[2, 5, 8]');
    await dormir(100);
    $('#btConferir').click();
    await esperar(() => $('#mesaVeredito') && /Tudo certo/.test($('#mesaVeredito').textContent), 5000, 'tudo certo');
    confere(true, 'com a tabela corrigida, o conferir diz que está tudo certo');

    // 7. Visualizador: a lista ligada desliza de uma parada para a outra; com
    // menos movimento, cada peça vai direto para o lugar novo.
    const programa = [
      '#nível estruturas',
      'importar { ListaLigada } de estruturas;',
      'var l = novo ListaLigada<inteiro>();',
      'para x em [1, 2, 3] { l.inserirNoFim(x); }',
      'l.inserirNoInício(0);',
      'pausar();',
      'l.inverter();',
      'pausar();',
      'escreva(l);',
      'escreva(l.tamanho());',
      '',
    ].join('\n');
    trocarCodigo(programa);
    await dormir(300);
    $('#btPasso').click();
    await dormir(300);
    await esperar(executarPronto, 30000, 'a gravação da lista');
    $('#abaMemoria').click();
    await esperar(() => $('#mRotulo') && /de \d/.test($('#mRotulo').textContent), 10000, 'a linha do tempo da lista');
    const teclar = (key, shiftKey = false) => document.body.dispatchEvent(new KeyboardEvent('keydown', { key, shiftKey, bubbles: true }));
    document.activeElement && document.activeElement.blur && document.activeElement.blur();
    const pecas = () => [...document.querySelectorAll('.estrutura-imagem g[data-chave]')];
    const lugares = () => new Map(pecas().map((g) => [g.dataset.chave, `${g.dataset.x},${g.dataset.y}`]));
    // a maior distância entre onde a peça está e onde ela vai ficar
    const longe = () => Math.max(0, ...pecas().map((g) => {
      const t = getComputedStyle(g).transform;
      const m = new DOMMatrixReadOnly(t && t !== 'none' ? t : undefined);
      return Math.hypot(m.e - Number(g.dataset.x), m.f - Number(g.dataset.y));
    }));
    const mudou = (antes) => { const agora = lugares(); return [...antes].some(([k, v]) => agora.has(k) && agora.get(k) !== v); };
    teclar('F8');
    await esperar(() => rodape().includes('Parou depois do pausar().') && pecas().length >= 4, 15000, 'a primeira parada com a lista desenhada');
    await dormir(1500);
    confere(longe() < 0.5, 'na primeira parada, cada peça está no seu lugar', longe());
    await capturar('9-lista-antes-claro');
    let antes = lugares();
    teclar('F8');
    await esperar(() => mudou(antes), 15000, 'a lista invertida');
    await dormir(60);
    const noMeio = longe();
    confere(noMeio > 2, `com animação, as peças deslizam (a ${Math.round(noMeio)} px do lugar logo depois da troca)`, noMeio);
    await dormir(1500);
    confere(longe() < 0.5, 'com animação, as peças terminam no lugar novo', longe());
    const chavesIguais = [...antes.keys()].filter((k) => lugares().has(k)).length;
    confere(chavesIguais >= 4, `os mesmos nós seguem com a mesma identidade depois da inversão (${chavesIguais})`);
    await capturar('10-lista-invertida-claro');
    $('#btTema').click();
    await capturar('11-lista-invertida-escuro');
    $('#btTema').click();

    document.body.dispatchEvent(new KeyboardEvent('keydown', { key: ',', ctrlKey: true, bubbles: true, cancelable: true }));
    const chaveReduzir = await esperar(() => $('#prefReduzirAnimacoes'), 5000, 'a chave Reduzir animações');
    chaveReduzir.click();
    await esperar(() => document.documentElement.dataset.movimento === 'reduzido', 5000, 'o modo com menos movimento');
    [...$('#dialogoPreferencias').querySelectorAll('button')].find((b) => b.textContent.trim() === 'Pronto').click();
    await esperar(() => !$('#dialogoPreferencias'), 5000, 'o diálogo fechar');
    document.activeElement && document.activeElement.blur && document.activeElement.blur();
    antes = lugares();
    teclar('F8', true);
    await esperar(() => mudou(antes), 15000, 'a volta para a primeira parada');
    await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
    confere(longe() < 0.5, 'com menos movimento, as peças vão direto para o lugar', longe());

    // 8. Fluxograma vivo do programa, com a caixa do passo acesa e as contagens.
    $('#abaFluxo').click();
    await esperar(() => $('#fluxoVivo g[data-no].atual'), 15000, 'o fluxograma com a caixa acesa');
    const contas = [...document.querySelectorAll('#fluxoVivo .fx-conta')].map((t) => t.textContent).filter(Boolean);
    confere(contas.some((t) => /^\d+×$/.test(t)), `as caixas mostram quantas vezes rodaram (${contas.slice(0, 6).join(' ')})`);
    confere($('#fTitulo') && $('#fTitulo').textContent.length > 0, 'o painel diz de que função é o desenho', $('#fTitulo') && $('#fTitulo').textContent);
    await capturar('12-fluxo-claro');
    $('#btTema').click();
    await capturar('13-fluxo-escuro');
    $('#btTema').click();

    // 9. Uma linha marcada (F9) para a execução nela.
    const v = visao();
    const linhaEscreva = v.state.doc.line(10);
    v.dispatch({ selection: { anchor: linhaEscreva.from } });
    v.focus();
    $('.cm-content').dispatchEvent(new KeyboardEvent('keydown', { key: 'F9', bubbles: true }));
    await esperar(() => document.querySelector('.cm-parada-marca'), 5000, 'a marca da linha');
    v.contentDOM.blur();
    teclar('Home');
    await esperar(() => /Passo 1 de/.test($('#fRotulo').textContent), 10000, 'o primeiro passo');
    const rotuloAntes = () => $('#fRotulo').textContent;
    let r0 = rotuloAntes();
    teclar('F8');
    await esperar(() => rodape().includes('Parou depois do pausar().') && rotuloAntes() !== r0, 10000, 'a primeira pausa');
    r0 = rotuloAntes();
    teclar('F8');
    await esperar(() => rodape().includes('Parou depois do pausar().') && rotuloAntes() !== r0, 10000, 'a segunda pausa');
    teclar('F8');
    await esperar(() => rodape().includes('Parou numa linha marcada.'), 10000, 'a linha marcada');
    const linhaDoPasso = () => {
      const atual = document.querySelector('.cm-linha-passo');
      return atual ? visao().state.doc.lineAt(visao().posAtDOM(atual)).number : 0;
    };
    const linhaAtual = await esperar(() => (linhaDoPasso() === 10 ? 10 : 0), 3000, 'o destaque na linha marcada').catch(() => linhaDoPasso());
    confere(linhaAtual === 10, `F8 parou na linha marcada (linha ${linhaAtual})`);
    await capturar('14-linha-marcada');
    // Um passo não entra na biblioteca: l.inverter() conta como um só, e a memória diz o efeito.
    $('#abaMemoria').click();
    await esperar(() => $('#mRotulo'), 10000, 'o painel Memória');
    teclar('Home');
    const doAluno = [];
    for (let i = 0; i < 40; i++) {
      await esperar(() => /, linha \d+$/.test($('#mRotulo').textContent) || /^Fim/.test($('#mRotulo').textContent), 5000, 'o passo carregar');
      const daBiblioteca = [...document.querySelectorAll('#mPilha .linha-quadro')].filter((e) => !e.textContent.startsWith('linha'));
      doAluno.push({ fora: daBiblioteca.length === 0, frase: $('#mExplicacao').textContent, pilha: $('#mPilha').textContent });
      if (/^Fim/.test($('#mRotulo').textContent)) break;
      const antes = $('#mRotulo').textContent;
      $('#mAvancar').click();
      await esperar(() => $('#mRotulo').textContent !== antes && !document.querySelector('#mExplicacao.carregando'), 5000, 'o próximo passo');
      await dormir(200);
    }
    confere(doAluno.every((p) => p.fora), 'o próximo passo nunca para dentro da biblioteca', doAluno.filter((p) => !p.fora).map((p) => p.pilha).join(' | ').slice(0, 400));
    confere(doAluno.some((p) => /l agora vale/.test(p.frase)), 'a memória diz o que a chamada à biblioteca mudou', doAluno.map((p) => p.frase).join(' | ').slice(0, 400));
    $('#abaMesa').click();
    // Os passos de dentro da biblioteca não viram linhas: o efeito de cada
    // operação aparece na linha do aluno que a chamou.
    const codigosDaMesa = () => [...document.querySelectorAll('#mesaTabela td.mesa-codigo')].map((e) => e.textContent);
    await esperar(() => codigosDaMesa().some((t) => t.includes('l.inverter()')), 10000, 'o teste de mesa com a linha da inversão');
    const codigos = codigosDaMesa();
    confere(!$('#mesaTabela .mesa-arquivo') && !codigos.some((t) => /\bisto\./.test(t)), `o teste de mesa só tem linhas do programa, sem as de dentro da biblioteca (${codigos.join(' | ')})`);
    const linhaInverter = [...document.querySelectorAll('#mesaTabela tbody tr')].find((tr) => tr.querySelector('td.mesa-codigo')?.textContent.includes('l.inverter()'));
    confere(linhaInverter && /3/.test(linhaInverter.querySelector('td.mesa-valor')?.textContent || ''), 'a lista invertida aparece na linha do l.inverter()', linhaInverter && linhaInverter.textContent);
    await capturar('15-mesa-com-biblioteca');

    // 9b. Um vetor de 3 mil posições: a memória desenha uma faixa por vez, aberta onde o passo mexeu.
    trocarCodigo('var v: inteiro[] = [];\npara i de 1 ate 3000 {\n    v.adicionar(i);\n}\nescreva(v.tamanho());\n');
    $('#abaMemoria').click();
    $('#btPasso').click();
    await esperar(() => $('#mRotulo') && /de 6\.\d{3}/.test($('#mRotulo').textContent), 20000, 'a gravação do vetor grande');
    teclar('End');
    await esperar(() => /^Fim/.test($('#mRotulo').textContent) && document.querySelector('.faixa-de-itens'), 10000, 'o fim do vetor grande');
    const casas = document.querySelectorAll('#mEstruturas .estrutura .casa').length;
    confere(casas > 0 && casas <= 200, `o vetor grande mostra uma faixa por vez (${casas} posições)`);

    // 9c. No terminal, o que se digita enquanto um comando roda não se perde.
    $('#abaTerminal').click();
    const campoTerminal = await esperar(() => $('#terminalEntrada'), 5000, 'o campo do terminal');
    const escreverNoTerminal = (t) => {
      Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, 'value').set.call(campoTerminal, t);
      campoTerminal.dispatchEvent(new Event('input', { bubbles: true }));
    };
    const enter = async () => {
      await dormir(0);
      campoTerminal.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true }));
      await dormir(0);
    };
    escreverNoTerminal('var guardado = 41;');
    await enter();
    escreverNoTerminal('guardado + 1');
    await enter();
    escreverNoTerminal('rascunho');
    await esperar(() => /^42$/m.test($('#terminalHistorico').innerText), 10000, 'o segundo comando do terminal');
    confere($('#terminalHistorico').innerText.split('var guardado').length === 2 && campoTerminal.value === 'rascunho', 'o terminal guarda o que se digita enquanto avalia', $('#terminalHistorico').innerText);

    // 10. Aba Big O: a inserção nos três casos (no vetor já ordenado ela é
    // O(n), e a tela mostra que o palpite pela leitura dos laços discorda) e
    // o merge sort com as operações de cada função.
    const exemplo = await (await fetch('exemplos/complexidade/buscas_e_ordenacoes.gandr')).text();
    confere(exemplo.includes('funcao ordenarPorInsercao'), 'o exemplo de buscas e ordenações veio com o app');
    trocarCodigo(exemplo);
    $('#abaComplexidade').click();
    const escolherFuncao = async (nome) => {
      await esperar(() => $('#selFuncaoBigO'), 15000, 'o seletor de funções do Big O');
      $('#selFuncaoBigO').dispatchEvent(new PointerEvent('pointerdown', { bubbles: true, button: 0, pointerType: 'mouse' }));
      const item = await esperar(() => [...document.querySelectorAll('[role=option]')].find((o) => o.textContent.trim() === nome), 5000, `a opção ${nome}`);
      item.click();
      await esperar(() => $('#selFuncaoBigO').textContent.includes(nome), 5000, `${nome} escolhida`);
    };
    const ordemDoCaso = (caso) => {
      const el = $(`#bigoCasos .bigo-caso[data-caso=${caso}] .bigo-ordem strong`);
      return el ? el.textContent : '';
    };
    const medir = async (oQue) => {
      await esperar(() => $('#btMedirBigO') && !$('#btMedirBigO').disabled, 15000, 'o botão Medir');
      $('#btMedirBigO').click();
      await esperar(() => ['aleatoria', 'ordenada', 'invertida'].every((k) => ordemDoCaso(k)) && !$('#btMedirBigO').disabled, 240000, oQue);
    };
    await escolherFuncao('ordenarPorInsercao');
    await esperar(() => $('#bigoPalpite') && $('#bigoPalpite').textContent.includes('O(n²)'), 10000, 'o palpite pela leitura dos laços');
    await medir('a medida da inserção nos três casos');
    confere(ordemDoCaso('aleatoria') === 'O(n²)', `inserção com entrada aleatória: ${ordemDoCaso('aleatoria')}`);
    confere(ordemDoCaso('ordenada') === 'O(n)', `inserção com o vetor já ordenado: ${ordemDoCaso('ordenada')}`);
    confere(ordemDoCaso('invertida') === 'O(n²)', `inserção com o vetor invertido: ${ordemDoCaso('invertida')}`);
    confere($('.bigo-discorda[data-caso=ordenada]'), 'a tela mostra o palpite e a medida quando discordam');
    confere(document.querySelectorAll('.bigo-grafico path.bigo-linha').length === 3, 'o gráfico tem uma linha por caso');
    const linhasTabela = document.querySelectorAll('#bigoTabela tbody tr');
    confere(linhasTabela.length === 9, `a tabela tem um tamanho por linha, de 10 a 100.000: ${linhasTabela.length}`);
    confere([...document.querySelectorAll('#bigoTabela .bigo-vazio')].some((td) => td.textContent === 'parou'), 'a tabela marca onde o caso lento parou');
    confere($('#bigoParadas') && $('#bigoParadas').textContent.includes('aleatória'), 'o motivo da parada aparece por extenso abaixo da tabela');
    await capturar('16-bigo-insercao-claro');
    $('#btTema').click();
    await capturar('17-bigo-insercao-escuro');
    $('#bigoTabela').scrollIntoView({ block: 'center' });
    await capturar('18-bigo-insercao-tabela-escuro');
    $('#btTema').click();
    $('.painel-bigo').scrollTop = 0;
    await escolherFuncao('ordenarPorIntercalacao');
    await medir('a medida do merge sort nos três casos');
    for (const k of ['aleatoria', 'ordenada', 'invertida']) confere(ordemDoCaso(k) === 'O(n log n)', `merge sort, entrada ${k}: ${ordemDoCaso(k)}`);
    const tabela = $('#bigoFuncoes') ? $('#bigoFuncoes').textContent : '';
    confere(tabela.includes('intercalar') && tabela.includes('ordenarIntervalo'), 'as operações aparecem por função', tabela.slice(0, 120));
    confere($('#bigoNotas') && $('#bigoNotas').textContent.includes('vetor()'), 'a nota diz que vetor() é da biblioteca e não conta');
    $('#bigoFuncoes').scrollIntoView({ block: 'center' });
    await capturar('19-bigo-merge-sort');

    // 11. Big O, comparar funções: as quatro que dá para medir no mesmo
    // gráfico, com a análise (expoente, R², cruzamento e projeção).
    $('.painel-bigo').scrollTop = 0;
    $('#bigoModo-comparar').click();
    await esperar(() => $('#btCompararBigO') && !$('#btCompararBigO').disabled, 15000, 'o botão de comparar');
    confere(document.querySelectorAll('#bigoEscolha input:checked').length === 4, 'as quatro funções que dá para medir vêm marcadas');
    $('#btCompararBigO').click();
    await esperar(() => $('#bigoConclusoes') && !$('#btCompararBigO').disabled, 240000, 'a comparação das quatro funções');
    confere(document.querySelectorAll('.bigo-grafico path.bigo-linha').length === 4, 'o gráfico tem uma curva por função');
    confere(document.querySelectorAll('.bigo-grafico .bigo-marca').length >= 1, 'o gráfico marca onde a inserção e a intercalação se cruzam');
    const conclusoes = $('#bigoConclusoes').textContent;
    confere(/Com n até uns \d+, ordenarPorInsercao faz menos operações que ordenarPorIntercalacao/.test(conclusoes), 'a conclusão diz até onde a inserção ganha', conclusoes.slice(0, 200));
    await capturar('20-bigo-comparar-claro');
    $('#btTema').click();
    await capturar('21-bigo-comparar-escuro');
    $('#bigoAnalise').scrollIntoView({ block: 'start' });
    await capturar('22-bigo-analise-escuro');
    $('#bigoMetodo').open = true;
    $('#bigoMetodo').scrollIntoView({ block: 'start' });
    await capturar('23-bigo-como-calcula-escuro');
    $('#bigoMetodo').open = false;
    $('#btTema').click();
    $('#bigoModo-uma').click();
  } catch (e) {
    confere(false, 'o roteiro parou', e && e.message ? e.message : String(e));
    linhas.push(`saída: ${JSON.stringify(saida())}`);
    linhas.push(`caixa de erro: ${JSON.stringify($('#erroExecucao') ? $('#erroExecucao').textContent : '')}`);
    linhas.push(`rodapé: ${JSON.stringify($('footer') ? $('footer').textContent : '')}`);
    await capturar('falha');
  }
  await fim();
})();
