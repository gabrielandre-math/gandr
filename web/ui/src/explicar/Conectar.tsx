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
      <p className="explicar-chamada">Conecte uma conta para pedir explicações à IA.</p>
      <ul className="explicar-contas">
        <li>
          <Marca id="chatgpt" />
          <div>
            <strong>Plano do ChatGPT</strong>
            <p>{entrando ? 'Esperando o login no navegador.' : chatgpt?.conectado && !chatgpt.plano ? 'O login funcionou, mas o uso do plano não foi autorizado. Entre de novo e aceite o uso do plano.' : chatgpt?.conectado ? (chatgpt.email ? `Conta conectada: ${chatgpt.email}.` : 'Conta conectada.') : 'O login é feito na página da OpenAI, no navegador.'}</p>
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
            <p>{!claude ? 'Procurando o Claude Code neste computador.' : claude.pronto ? 'Usa o Claude Code deste computador.' : claude.nota}</p>
          </div>
          {claude?.pronto ? (
            <button type="button" id="btExplicarClaude" className="explicar-botao forte" onClick={() => escolher('claude-plano')}>Usar</button>
          ) : (
            <button type="button" className="explicar-botao" disabled={!claude} onClick={() => void conferirClaudeCode()}>Procurar de novo</button>
          )}
        </li>
      </ul>
      {nota && <p className="explicar-erro" role="alert">{nota}</p>}
      <p className="explicar-miudo">O uso conta no limite do seu plano.</p>
      <button type="button" id="btExplicarOutras" className="explicar-solto" onClick={outrasFormas}>Usar uma chave ou um modelo deste computador</button>
    </>
  );
}

function NoNavegador() {
  return (
    <>
      <p className="explicar-chamada">Conecte uma IA para pedir explicações.</p>
      <div className="explicar-caminho">
        <h4>Com o seu plano do ChatGPT ou do Claude</h4>
        <p>O login com o seu plano funciona no app de computador.</p>
        <p>Baixe este projeto, importe no app e clique em <strong>Assistir</strong>.</p>
        <div className="explicar-fila">
          <button type="button" id="btExplicarApp" className="explicar-botao forte" onClick={() => window.open(PAGINA_DO_APP, '_blank', 'noopener')}>Abrir a página do app</button>
          <button type="button" id="btExplicarBaixar" className="explicar-botao" onClick={() => c.exportarProjeto('zip')}>Baixar este projeto</button>
        </div>
      </div>
      <div className="explicar-caminho">
        <h4>Com uma chave</h4>
        <p>Crie a chave no site do provedor, que cobra pelo uso. Ela vale só para esta aba e é apagada quando você recarrega a página.</p>
        <button type="button" id="btExplicarChave" className="explicar-botao" onClick={outrasFormas}>Escolher o provedor e colar a chave</button>
      </div>
    </>
  );
}

export function Conectar() {
  return <section className="explicar-conectar" aria-label="Conectar uma IA">{NATIVO ? <NoApp /> : <NoNavegador />}</section>;
}
