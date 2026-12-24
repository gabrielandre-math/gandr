// Sem uma IA conectada: o que dá para fazer daqui, sem fechar a cena. No app,
// a conta do plano; no navegador, a chave, e o caminho até o app.
import { useEffect, useMemo } from 'react';
import { ler, useEstado } from '../estado';
import { abrirPreferenciasDaIa, cancelarEntrada, conferirClaudeCode, entrarChatGpt } from '../ia';
import * as c from '../controle';
import { NATIVO } from '../nativo';
import { marcaDoProvedor } from '../marcas/ia';

const PAGINA_DO_APP = 'https://github.com/gabrielandre-math/gandr/releases';

function Marca({ id }: { id: string }) {
  const html = useMemo(() => marcaDoProvedor(id), [id]);
  return <span className="explicar-marca" dangerouslySetInnerHTML={{ __html: html }} />;
}

const escolher = (id: string) => c.mudarPreferencias({ iaLigada: true, ...(ler().preferencias.iaProvedor === id ? {} : { iaProvedor: id, iaModelo: '', iaEndereco: '', iaEsforco: '' }) });
const outrasFormas = () => {
  c.mudarPreferencias({ iaLigada: true });
  abrirPreferenciasDaIa();
};

function NoApp() {
  const { chatgpt, claude, entrando, nota } = useEstado((s) => s.iaContas);
  useEffect(() => {
    if (!claude) void conferirClaudeCode();
  }, []);
  return (
    <>
      <p className="explicar-chamada">Conecte a sua conta e peça a explicação deste passo.</p>
      <ul className="explicar-contas">
        <li>
          <Marca id="chatgpt" />
          <div>
            <strong>Plano do ChatGPT</strong>
            <p>{entrando ? 'Esperando você entrar no navegador.' : chatgpt?.conectado && !chatgpt.plano ? 'A conta entrou, mas falta liberar o uso do plano. Entre de novo e aceite.' : chatgpt?.conectado ? `Entrou como ${chatgpt.email || 'a sua conta'}.` : 'A entrada abre a página da OpenAI no navegador.'}</p>
          </div>
          {entrando ? (
            <button type="button" className="explicar-botao" onClick={cancelarEntrada}>Cancelar</button>
          ) : (
            <button type="button" id="btExplicarChatGpt" className="explicar-botao forte" onClick={() => { escolher('chatgpt'); if (!(chatgpt?.conectado && chatgpt.plano)) void entrarChatGpt(false); }}>
              {chatgpt?.conectado && chatgpt.plano ? 'Usar' : 'Entrar'}
            </button>
          )}
        </li>
        <li>
          <Marca id="claude-plano" />
          <div>
            <strong>Plano do Claude</strong>
            <p>{!claude ? 'Conferindo o Claude Code deste computador.' : claude.pronto ? 'Pelo Claude Code deste computador.' : claude.nota}</p>
          </div>
          {claude?.pronto ? (
            <button type="button" id="btExplicarClaude" className="explicar-botao forte" onClick={() => escolher('claude-plano')}>Usar</button>
          ) : (
            <button type="button" className="explicar-botao" disabled={!claude} onClick={() => void conferirClaudeCode()}>Conferir de novo</button>
          )}
        </li>
      </ul>
      {nota && <p className="explicar-erro" role="alert">{nota}</p>}
      <p className="explicar-miudo">O uso conta no limite do plano que você já tem.</p>
      <button type="button" id="btExplicarOutras" className="explicar-solto" onClick={outrasFormas}>Usar uma chave ou um modelo neste computador</button>
    </>
  );
}

function NoNavegador() {
  return (
    <>
      <p className="explicar-chamada">Para uma IA explicar este passo, conecte a sua.</p>
      <div className="explicar-caminho">
        <h4>Com a conta do seu plano</h4>
        <p>Entrar com o plano do ChatGPT ou do Claude só dá certo no app de computador. Aqui no navegador, não.</p>
        <p>Baixe este projeto, importe no app e aperte <strong>Assistir</strong> lá.</p>
        <div className="explicar-fila">
          <button type="button" id="btExplicarApp" className="explicar-botao forte" onClick={() => window.open(PAGINA_DO_APP, '_blank', 'noopener')}>Ver a página do app</button>
          <button type="button" id="btExplicarBaixar" className="explicar-botao" onClick={() => c.exportarProjeto('zip')}>Baixar este projeto</button>
        </div>
      </div>
      <div className="explicar-caminho">
        <h4>Com uma chave, aqui mesmo</h4>
        <p>A chave se cria na página do provedor, que cobra pelo uso. Ela fica só nesta aba e some quando a página recarrega.</p>
        <button type="button" id="btExplicarChave" className="explicar-botao" onClick={outrasFormas}>Escolher o provedor e colar a chave</button>
      </div>
    </>
  );
}

export function Conectar() {
  return <section className="explicar-conectar" aria-label="Conectar uma IA">{NATIVO ? <NoApp /> : <NoNavegador />}</section>;
}
