// Catálogo dos exemplos do editor, separados por nível para o menu Exemplos.
//
// Cada exemplo tem um ou mais arquivos de exemplos/ (a pasta do repositório,
// copiada para dist/exemplos pelo montar.sh com as subpastas). Um exemplo de
// vários arquivos abre como projeto: `raiz` é a pasta tirada do começo dos
// nomes, para que os `importar` do exemplo continuem valendo no projeto.
//
// O montar.sh também gera dist/exemplos/indice.txt com todos os programas da
// pasta e o nível de cada um (a diretiva `#nível`). Programas que não estão no
// catálogo entram no grupo do seu nível com um título tirado do nome do
// arquivo; assim exemplos novos (por exemplo de estruturas) aparecem no menu
// sem mexer aqui.
//
// Serve à página (window.GandrExemplos) e aos testes no Node (require).

(function (raiz) {
  'use strict';

  const GRUPOS = [
    {
      id: 'algoritmos1',
      titulo: 'Algoritmos 1',
      nivel: 'algoritmos1',
      exemplos: [
        { titulo: 'Olá, mundo', arquivos: ['ola.gandr'] },
        { titulo: 'Média de números lidos', arquivos: ['media.gandr'], entrada: '3\n7\n8\n10\n' },
        { titulo: 'Tabuada', arquivos: ['tabuada.gandr'], entrada: '7\n' },
        { titulo: 'Um erro de propósito', arquivos: ['erro_didatico.gandr'], comErro: true },
      ],
    },
    {
      id: 'algoritmos2',
      titulo: 'Algoritmos 2',
      nivel: 'algoritmos2',
      exemplos: [
        { titulo: 'Notas e situação dos alunos', arquivos: ['notas.gandr'] },
        { titulo: 'Frequência de palavras', arquivos: ['frequencia.gandr'] },
        { titulo: 'Ordenação, busca binária e mdc', arquivos: ['algoritmos.gandr'] },
        { titulo: 'Big O: buscas e ordenações (aba Big O)', arquivos: ['complexidade/buscas_e_ordenacoes.gandr'] },
      ],
    },
    {
      id: 'poo',
      titulo: 'POO',
      nivel: 'poo',
      exemplos: [
        { titulo: 'Banco', arquivos: ['poo/banco.gandr'] },
        { titulo: 'Zoológico', arquivos: ['poo/zoologico.gandr'] },
        { titulo: 'Biblioteca', arquivos: ['poo/biblioteca.gandr'] },
        {
          titulo: 'Escola (projeto com módulos)',
          raiz: 'poo/escola/',
          arquivos: ['poo/escola/principal.gandr', 'poo/escola/turma.gandr', 'poo/escola/modelos/pessoa.gandr'],
        },
      ],
    },
    {
      id: 'padroes',
      titulo: 'POO: padrões de projeto',
      nivel: 'poo',
      exemplos: [
        { titulo: 'Adaptador', arquivos: ['poo/padroes/adaptador.gandr'] },
        { titulo: 'Comando', arquivos: ['poo/padroes/comando.gandr'] },
        { titulo: 'Decorador', arquivos: ['poo/padroes/decorador.gandr'] },
        { titulo: 'Estratégia', arquivos: ['poo/padroes/estrategia.gandr'] },
        { titulo: 'Fábrica', arquivos: ['poo/padroes/fabrica.gandr'] },
        { titulo: 'Método template', arquivos: ['poo/padroes/metodo_template.gandr'] },
        { titulo: 'Observador', arquivos: ['poo/padroes/observador.gandr'] },
        { titulo: 'Singleton', arquivos: ['poo/padroes/singleton.gandr'] },
      ],
    },
    {
      id: 'solid',
      titulo: 'POO: princípios SOLID',
      nivel: 'poo',
      exemplos: [
        { titulo: 'S: responsabilidade única', arquivos: ['poo/solid/s_responsabilidade_unica.gandr'] },
        { titulo: 'O: aberto e fechado', arquivos: ['poo/solid/o_aberto_fechado.gandr'] },
        { titulo: 'L: substituição de Liskov', arquivos: ['poo/solid/l_substituicao_liskov.gandr'] },
        { titulo: 'I: segregação de interfaces', arquivos: ['poo/solid/i_segregacao_interfaces.gandr'] },
        { titulo: 'D: inversão de dependência', arquivos: ['poo/solid/d_inversao_dependencia.gandr'] },
      ],
    },
    // As aulas de exemplos/estruturas (e qualquer programa com
    // `#nível estruturas`) entram aqui pelo indice.txt.
    { id: 'estruturas', titulo: 'Estruturas de dados', nivel: 'estruturas', exemplos: [] },
    {
      id: 'testes',
      titulo: 'Testes',
      nivel: 'completo',
      exemplos: [
        {
          titulo: 'Calculadora com testes (aba Testes)',
          arquivos: ['testes/calculadora.gandr', 'testes/calculadora.teste.gandr', 'testes/programas.teste.gandr', 'media.gandr'],
          entrada: '3\n7\n8\n9\n',
        },
      ],
    },
    { id: 'outros', titulo: 'Outros', nivel: 'completo', exemplos: [] },
  ];

  const GRUPO_DO_NIVEL = { algoritmos1: 'algoritmos1', algoritmos2: 'algoritmos2', poo: 'poo', estruturas: 'estruturas' };

  /** Título a partir do nome do arquivo: "poo/conta_corrente.gandr" vira "Conta corrente". */
  function tituloDoArquivo(caminho) {
    const base = caminho.split('/').pop().replace(/\.gandr$/, '').replace(/[_-]+/g, ' ').trim();
    return base ? base[0].toUpperCase() + base.slice(1) : caminho;
  }

  /** Lê o indice.txt: uma linha por programa, "caminho<TAB>nível". */
  function lerIndice(texto) {
    const itens = [];
    for (const linha of String(texto || '').split(/\r?\n/)) {
      if (!linha.trim()) continue;
      const [caminho, nivel] = linha.split('\t');
      if (caminho && /\.gandr$/.test(caminho)) itens.push({ caminho: caminho.trim(), nivel: (nivel || '').trim() });
    }
    return itens;
  }

  /**
   * Grupos do menu, cada exemplo com um `id` único ("grupo/n"). Com o índice,
   * acrescenta os programas que o catálogo não cita (menos os de teste e os
   * que não existem mais são tirados do catálogo). Grupos vazios saem.
   */
  function grupos(indice) {
    const existentes = indice ? new Set(indice.map((i) => i.caminho)) : null;
    const citados = new Set();
    const saida = GRUPOS.map((g) => {
      const exemplos = [];
      g.exemplos.forEach((ex, n) => {
        ex.arquivos.forEach((a) => citados.add(a));
        if (existentes && !ex.arquivos.every((a) => existentes.has(a))) return;
        exemplos.push({ ...ex, id: `${g.id}/${n}`, nivel: g.nivel });
      });
      return { id: g.id, titulo: g.titulo, nivel: g.nivel, exemplos };
    });
    if (indice) {
      for (const item of indice) {
        if (citados.has(item.caminho) || /\.teste\.gandr$/.test(item.caminho)) continue;
        const g = saida.find((x) => x.id === (GRUPO_DO_NIVEL[item.nivel] || 'outros'));
        g.exemplos.push({ id: `${g.id}/${item.caminho}`, titulo: tituloDoArquivo(item.caminho), arquivos: [item.caminho], nivel: g.nivel });
      }
    }
    return saida.filter((g) => g.exemplos.length);
  }

  /** Nome de cada arquivo do exemplo dentro do projeto: [{ caminho, nome }]. */
  function nomesNoProjeto(ex) {
    const r = ex.raiz || '';
    return ex.arquivos.map((caminho) => ({ caminho, nome: r && caminho.startsWith(r) ? caminho.slice(r.length) : caminho }));
  }

  /** Acha um exemplo pelo id nos grupos dados. */
  function acharExemplo(lista, id) {
    for (const g of lista) for (const ex of g.exemplos) if (ex.id === id) return ex;
    return null;
  }

  const api = { GRUPOS, grupos, lerIndice, nomesNoProjeto, acharExemplo, tituloDoArquivo };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  else raiz.GandrExemplos = api;
})(typeof self !== 'undefined' ? self : this);
