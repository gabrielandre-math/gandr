// O Moodle de teste visto pelo HTTP, como o navegador veria: cookies,
// redirecionamentos, formulários, o login e a abertura de uma atividade até o
// Gandr. Usado pelo caminho.mjs e pelo turma-de-exemplo.mjs.

// ----- um navegador mínimo: cookies, redirecionamentos e formulários ----------------------

export function entidades(t) {
  return t
    .replace(/&quot;/g, '"')
    .replace(/&#0?39;/g, "'")
    .replace(/&lt;/g, '<')
    .replace(/&gt;/g, '>')
    .replace(/&amp;/g, '&');
}

export class Navegador {
  constructor() {
    this.cookies = new Map();
  }

  guardarCookies(resposta) {
    for (const linha of resposta.headers.getSetCookie()) {
      const [par] = linha.split(';');
      const i = par.indexOf('=');
      const nome = par.slice(0, i).trim();
      const valor = par.slice(i + 1).trim();
      if (/max-age=0|expires=thu, 01 jan 1970/i.test(linha) || valor === 'deleted') this.cookies.delete(nome);
      else this.cookies.set(nome, valor);
    }
  }

  async pedir(url, opcoes = {}) {
    let atual = url;
    let metodo = opcoes.method || 'GET';
    let corpo = opcoes.body;
    let cabecalhos = { ...(opcoes.headers || {}) };
    for (let i = 0; i < 15; i++) {
      const cookie = [...this.cookies].map(([k, v]) => `${k}=${v}`).join('; ');
      const r = await fetch(atual, { method: metodo, body: corpo, headers: { ...cabecalhos, cookie }, redirect: 'manual' });
      this.guardarCookies(r);
      if ([301, 302, 303, 307, 308].includes(r.status)) {
        atual = new URL(r.headers.get('location'), atual).toString();
        if (r.status !== 307 && r.status !== 308) {
          metodo = 'GET';
          corpo = undefined;
          cabecalhos = {};
        }
        continue;
      }
      return { url: atual, status: r.status, texto: await r.text(), tipo: r.headers.get('content-type') || '' };
    }
    throw new Error(`redirecionamentos demais a partir de ${url}`);
  }

  /** O primeiro formulário da página, enviado como o navegador enviaria. */
  async enviarFormulario(pagina, extras = {}) {
    const m = pagina.texto.match(/<form\b[^>]*>[\s\S]*?<\/form>/i);
    if (!m) throw new Error(`sem formulário em ${pagina.url}: ${pagina.texto.slice(0, 300)}`);
    const abertura = m[0].match(/<form\b[^>]*>/i)[0];
    const acao = entidades((abertura.match(/action="([^"]*)"/i) || [])[1] || pagina.url);
    const metodo = ((abertura.match(/method="([^"]*)"/i) || [])[1] || 'get').toUpperCase();
    const campos = new URLSearchParams();
    for (const entrada of m[0].matchAll(/<input\b[^>]*>/gi)) {
      const nome = (entrada[0].match(/name="([^"]*)"/i) || [])[1];
      if (!nome) continue;
      const valor = (entrada[0].match(/value="([^"]*)"/i) || [])[1] || '';
      campos.set(entidades(nome), entidades(valor));
    }
    for (const [k, v] of Object.entries(extras)) campos.set(k, v);
    const destino = new URL(acao, pagina.url).toString();
    if (metodo === 'GET') return this.pedir(`${destino}${destino.includes('?') ? '&' : '?'}${campos}`);
    return this.pedir(destino, {
      method: 'POST',
      body: campos.toString(),
      headers: { 'content-type': 'application/x-www-form-urlencoded' },
    });
  }
}

/** O login e a abertura das atividades no Moodle em `moodle`, com as contas de `dados`. */
export function moodleDeTeste(dados, moodle, conferir) {
  const conta = (login) => dados.contas.find((c) => c.login === login);

  async function entrarNoMoodle(login) {
    const n = new Navegador();
    const pagina = await n.pedir(`${moodle}/login/index.php`);
    const token = (pagina.texto.match(/name="logintoken" value="([^"]+)"/) || [])[1] || '';
    const c = conta(login);
    const r = await n.pedir(`${moodle}/login/index.php`, {
      method: 'POST',
      body: new URLSearchParams({ username: c.login, password: c.senha, logintoken: token }).toString(),
      headers: { 'content-type': 'application/x-www-form-urlencoded' },
    });
    conferir(!r.url.includes('/login/index.php'), `${c.nome} entrou no Moodle`);
    return n;
  }

  /** Abre a atividade do exercício e segue o login OIDC até o Gandr. Devolve a página final. */
  async function abrirAtividade(n, exercicio = 'primo') {
    const id = dados.atividades?.[exercicio]?.atividade ?? dados.atividade;
    const vista = await n.pedir(`${moodle}/mod/lti/view.php?id=${id}`);
    const quadro = vista.texto.match(/<iframe[^>]*src="([^"]*launch\.php[^"]*)"/i);
    conferir(Boolean(quadro), 'a atividade mostra o Gandr num quadro da página');
    const lancamento = await n.pedir(new URL(entidades(quadro[1]), vista.url).toString());
    // launch.php: formulário que abre o login OIDC no Gandr
    const login = await n.enviarFormulario(lancamento);
    // o Gandr devolve para a autorização do Moodle, que responde com o id_token
    conferir(login.url.includes('/mod/lti/auth.php') || login.texto.includes('id_token'), 'o Gandr pediu a autorização ao Moodle');
    return n.enviarFormulario(login);
  }

  return { conta, entrarNoMoodle, abrirAtividade };
}
