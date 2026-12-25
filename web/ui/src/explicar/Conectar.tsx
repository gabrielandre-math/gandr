// Sem uma IA conectada: o que dá para fazer daqui, sem fechar a cena. No app,
// a conta do plano; no navegador, a mesma conta pelo Gandr aberto no computador e,
// depois, a chave.
import { useEffect, useMemo } from 'react';
import { ler, useEstado } from '../estado';
import { abrirPreferenciasDaIa, cancelarEntrada, conferirClaudeCode, entrarChatGpt } from '../ia';
import * as c from '../controle';
import { NATIVO } from '../nativo';
import { usePonte } from '../ponte';
import { marcaDoProvedor } from '../marcas/ia';
import { PlanoNoApp } from '../componentes/PlanoNoApp';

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
      <PlanoNoApp id="btExplicarApp" />
      <div className="explicar-chave">
        <button type="button" id="btExplicarChave" className="explicar-solto" onClick={outrasFormas}>Usar uma chave de API aqui no navegador</button>
        <p className="explicar-miudo">Crie a chave no site do provedor, que cobra pelo uso. Ela vale só para esta aba e é apagada quando você recarrega a página.</p>
      </div>
    </>
  );
}

export function Conectar() {
  const ligada = usePonte((s) => s.estado === 'ligada');
  return <section className="explicar-conectar" aria-label="Conectar uma IA">{NATIVO || ligada ? <NoApp /> : <NoNavegador />}</section>;
}
