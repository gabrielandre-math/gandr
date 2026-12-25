// Relatar um problema: a pessoa escreve o que aconteceu, vê tudo o que vai junto e escolhe para onde mandar.
// Nada sai do navegador sem um toque dela: o botão abre o GitHub já preenchido, e lá ela ainda confirma.
import { useEffect, useMemo, useState } from 'react';
import * as Switch from '@radix-ui/react-switch';
import { ExternalLink } from 'lucide-react';
import { useEstado, definir } from '../estado';
import * as c from '../controle';
import { Botao } from './ui';
import { BotaoCopiar, Janela } from './Dialogos';
import { linkDoRelato, textoDoRelato } from '../relato';

const fechar = () => definir({ dialogo: null });

export function DialogoProblema() {
  const aberta = useEstado((s) => s.dialogo?.tipo === 'problema');
  // a resposta de uma prova ou de uma atividade não vai para um lugar público
  const reservado = useEstado((s) => s.iaProva || s.prova !== null || s.atividade !== null);
  const [texto, setTexto] = useState('');
  const [comCodigo, setComCodigo] = useState(true);
  const [dados, setDados] = useState(() => c.dadosDoRelato());
  useEffect(() => {
    if (aberta) setDados(c.dadosDoRelato());
  }, [aberta]);
  const relato = useMemo(() => ({ ...dados, texto, codigo: comCodigo && !reservado ? dados.codigo : '' }), [dados, texto, comCodigo, reservado]);
  const inteiro = textoDoRelato(relato);
  const { endereco, cortado } = linkDoRelato(relato);
  const enviar = async () => {
    if (cortado) await c.copiarTexto(inteiro, 'O texto foi copiado. Cole no relato.');
    c.abrirRelato(endereco);
  };
  return (
    <Janela aberta={aberta} aoFechar={fechar} titulo="Relatar um problema" id="dialogoProblema" descricao="Conte o que você fez e o que apareceu. Nada é enviado antes de você confirmar no GitHub.">
      <label htmlFor="textoProblema" className="rotulo">O que aconteceu</label>
      <textarea id="textoProblema" className="campo" rows={4} value={texto} onChange={(e) => setTexto(e.target.value)} placeholder="Toquei em Executar e a saída ficou vazia." />
      {reservado ? (
        <p className="nota">O código não vai junto porque é a resposta de uma prova ou atividade, e o relato é público.</p>
      ) : (
        <label className="linha-chave">
          <Switch.Root className="chave" id="problemaComCodigo" checked={comCodigo} onCheckedChange={setComCodigo}><Switch.Thumb className="chave-bola" /></Switch.Root>
          Incluir o código de {dados.arquivo}
        </label>
      )}
      <label htmlFor="previaProblema" className="rotulo">O que vai no relato</label>
      <textarea id="previaProblema" className="campo campo-mono" rows={9} readOnly spellCheck={false} value={inteiro} />
      <p className="nota">
        O relato fica público no GitHub, e você precisa de uma conta lá para enviar. Se não tiver, copie o texto e mande para o seu professor.
        {cortado && ' O código é grande demais para ir no link. Ao abrir o GitHub, o texto também é copiado, e você cola no lugar marcado.'}
      </p>
      <footer className="acoes-janela">
        <BotaoCopiar id="btCopiarRelato" variante="secundario" texto={inteiro} mensagem="Relato copiado." rotulo="Copiar o texto" />
        <Botao variante="primario" id="btAbrirRelato" icone={<ExternalLink size={15} />} disabled={!texto.trim()} onClick={enviar}>Abrir no GitHub</Botao>
      </footer>
    </Janela>
  );
}
