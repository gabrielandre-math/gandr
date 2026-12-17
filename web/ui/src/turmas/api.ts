// A API das contas (`/conta/api/...`). A sessão vai num cookie HttpOnly que
// esta página não lê; os POSTs com sessão levam o token anti-CSRF.

export interface Conta {
  id: number;
  nome: string;
  email: string;
  papel: 'professor' | 'aluno';
}

export interface Sessao {
  conta: Conta;
  csrf: string;
}

export interface Convite {
  papel: string;
  convidado_por: string;
  expira: number;
}

export interface LinkDeSenha {
  nome: string;
  email: string;
  motivo: 'primeiro' | 'redefinir';
  expira: number;
}

export interface ConviteAberto {
  papel: string;
  criado: number;
  expira: number;
}

export class ErroDaConta extends Error {
  constructor(
    mensagem: string,
    readonly status: number,
  ) {
    super(mensagem);
  }
}

let csrf = '';

export async function conta<T>(metodo: 'GET' | 'POST', rota: string, corpo?: unknown): Promise<T> {
  const cabecalhos: Record<string, string> = {};
  if (metodo === 'POST') {
    cabecalhos['Content-Type'] = 'application/json';
    if (csrf) cabecalhos['X-Gandr-Csrf'] = csrf;
  }
  let r: Response;
  try {
    r = await fetch(`/conta/api/${rota}`, {
      method: metodo,
      headers: cabecalhos,
      credentials: 'same-origin',
      body: metodo === 'POST' ? JSON.stringify(corpo ?? {}) : undefined,
    });
  } catch {
    throw new ErroDaConta('Sem conexão com o servidor. Confira a internet e tente de novo.', 0);
  }
  const j = await r.json().catch(() => ({}));
  if (!r.ok) throw new ErroDaConta(j.erro || `O servidor respondeu ${r.status}.`, r.status);
  if (typeof j.csrf === 'string') csrf = j.csrf;
  return j as T;
}

export const esquecerSessao = () => {
  csrf = '';
};

/** O código do link (`#senha=...` ou `#convite=...`), tirado do endereço
 *  para não ficar no histórico nem ir parar numa captura de tela. */
export function codigoDoLink(): { tipo: 'senha' | 'convite'; codigo: string } | null {
  const h = new URLSearchParams(location.hash.slice(1));
  for (const tipo of ['senha', 'convite'] as const) {
    const codigo = h.get(tipo);
    if (codigo) {
      history.replaceState(null, '', location.pathname + location.search);
      return { tipo, codigo };
    }
  }
  return null;
}
