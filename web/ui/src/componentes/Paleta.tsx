// Paleta de comandos (Ctrl/Cmd+K): ações, arquivos, painéis e exemplos.
import { MascoteAqui } from '../explicar/mascotes/Aqui';
import { Command } from 'cmdk';
import * as D from '@radix-ui/react-dialog';
import { Play, Footprints, MonitorPlay, CircleDot, Wand2, Share2, Languages, FilePlus, FolderPlus, FolderOpen, Download, Upload, FileText, SunMoon, SlidersHorizontal, PanelBottom, BookOpen, FlaskConical, Search, GraduationCap, FolderInput, Palette, Rows3, PanelTop, Compass, MessageCircleQuestion, Keyboard, Volume2, ListTree, Crosshair, Lightbulb, Type, Brackets, Replace, Plus, PenLine, GitFork, Network, TextSearch, History, ListChecks, MessageSquareWarning } from 'lucide-react';
import { useEstado, definir, type Aba } from '../estado';
import * as c from '../controle';
import { Atalho } from './ui';
import { teclaCtrl } from '../util';
import { useEffect, useState } from 'react';
import { abrirAprender } from '../aprender/estado';
import { iaDisponivel } from '../ia';
import { TIMBRES, tocarAmostra } from '../editor/digitacao';

/** Os tópicos do Aprender, carregados na primeira vez que a paleta abre. */
function useTopicosAprender(aberta: boolean) {
  const [topicos, setTopicos] = useState<{ id: string; titulo: string; parte: string }[]>([]);
  useEffect(() => {
    if (!aberta || topicos.length) return;
    import('../aprender/fontes').then((m) => setTopicos(m.TOPICOS.map((t) => ({ id: t.id, titulo: t.titulo, parte: t.parte }))), () => {});
  }, [aberta, topicos.length]);
  return topicos;
}

const NOMES_ABA: Record<Aba, string> = {
  Saida: 'Saída',
  Problemas: 'Problemas',
  Memoria: 'Memória',
  Fluxo: 'Fluxograma passo a passo',
  Mesa: 'Teste de mesa',
  Complexidade: 'Big O: operações por tamanho da entrada',
  Diagramas: 'Diagramas',
  Terminal: 'Terminal',
  Testes: 'Testes',
  Exercicio: 'Exercício',
};

export function Paleta() {
  const aberta = useEstado((s) => s.paleta);
  const arquivos = useEstado((s) => s.arquivos);
  const exemplos = useEstado((s) => s.exemplos);
  const emExercicio = useEstado((s) => s.emExercicio);
  const pref = useEstado((s) => s.preferencias);
  const ia = useEstado((s) => iaDisponivel(s));
  const topicos = useTopicosAprender(aberta);
  const pedida = useEstado((s) => s.paletaBusca);
  const [busca, setBusca] = useState('');
  useEffect(() => {
    if (aberta) setBusca(pedida);
  }, [aberta, pedida]);
  const fechar = () => definir({ paleta: false, paletaBusca: '' });
  const fazer = (f: () => unknown) => () => {
    fechar();
    // espera a paleta fechar para o foco voltar ao editor antes da ação
    setTimeout(() => f(), 0);
  };
  const ctrl = teclaCtrl;

  const Item = ({ valor, icone, teclas, onSelect, children }: { valor: string; icone: React.ReactNode; teclas?: string[]; onSelect: () => void; children: React.ReactNode }) => (
    <Command.Item value={valor} onSelect={onSelect} className="paleta-item">
      <span className="menu-icone">{icone}</span>
      <span className="menu-texto">{children}</span>
      {teclas && <Atalho teclas={teclas} />}
    </Command.Item>
  );

  return (
    <D.Root open={aberta} onOpenChange={(v) => (v ? definir({ paleta: true }) : fechar())}>
      <D.Portal>
        <D.Overlay className="fundo-janela fundo-paleta" />
        <D.Content className="paleta" aria-label="Paleta de comandos">
          <D.Title className="so-leitor">Paleta de comandos</D.Title>
          <D.Description className="so-leitor">Procure uma ação, um arquivo, um painel ou um exemplo.</D.Description>
          <Command label="Comandos" loop>
            <div className="paleta-busca">
              <Search size={16} aria-hidden />
              <Command.Input placeholder="Procurar comando, arquivo ou exemplo" autoFocus value={busca} onValueChange={setBusca} />
              <kbd>Esc</kbd>
            </div>
            <Command.List className="paleta-lista">
              <Command.Empty className="paleta-vazio"><MascoteAqui lado={76} gesto="confuso" />Nada encontrado.</Command.Empty>
              <Command.Group heading="Programa">
                <Item valor="executar rodar" icone={<Play size={15} />} teclas={[ctrl, 'Enter']} onSelect={fazer(c.executar)}>Executar</Item>
                <Item valor="passo a passo memória" icone={<Footprints size={15} />} teclas={[ctrl, 'Shift', 'Enter']} onSelect={fazer(c.passoAPasso)}>Passo a passo</Item>
                <Item valor="assistir algoritmo visualizar animação imersivo tela cheia" icone={<MonitorPlay size={15} />} teclas={['F7']} onSelect={fazer(c.assistir)}>Assistir ao algoritmo</Item>
                <Item valor="histórico local versões comparar restaurar arquivo history" icone={<History size={15} />} onSelect={fazer(() => c.abrirHistorico())}>Histórico local do arquivo</Item>
                <Item valor="parada linha marcar tirar breakpoint" icone={<CircleDot size={15} />} teclas={['F9']} onSelect={fazer(c.alternarParadaDoCursor)}>Marcar ou tirar o ponto de parada da linha</Item>
                <Item valor="parada condição contagem registro breakpoint logpoint" icone={<CircleDot size={15} />} teclas={['Shift', 'F9']} onSelect={fazer(c.editarParadaDoCursor)}>Condição, contagem ou registro do ponto de parada</Item>
                <Item valor="formatar código" icone={<Wand2 size={15} />} teclas={['Shift', 'Alt', 'F']} onSelect={fazer(c.formatar)}>Formatar o código</Item>
                <Item valor="rodar testes do projeto" icone={<FlaskConical size={15} />} onSelect={fazer(() => c.rodarTestesDoProjeto(false, ''))}>Rodar os testes do projeto</Item>
                {emExercicio && <Item valor="testar exercício" icone={<GraduationCap size={15} />} onSelect={fazer(c.testarExercicio)}>Testar o exercício</Item>}
                {ia && <Item valor="explicar trecho selecionado ia" icone={<MessageCircleQuestion size={15} />} teclas={['Alt', 'E']} onSelect={fazer(c.explicarTrechoComIa)}>Explicar com IA o trecho selecionado</Item>}
                {ia && emExercicio && <Item valor="dica exercício ia" icone={<MessageCircleQuestion size={15} />} onSelect={fazer(c.pedirDica)}>Pedir uma dica do exercício à IA</Item>}
                <Item valor="compartilhar link" icone={<Share2 size={15} />} onSelect={fazer(() => definir({ dialogo: { tipo: 'compartilhar' } }))}>Compartilhar por link</Item>
                <Item valor="traduzir python javascript java" icone={<Languages size={15} />} onSelect={fazer(() => definir({ dialogo: { tipo: 'traducao' } }))}>Ver em Python, JavaScript ou Java</Item>
              </Command.Group>
              <Command.Group heading="Código">
                <Item valor="encontrar usos referências onde é usado" icone={<Crosshair size={15} />} teclas={['Shift', 'F12']} onSelect={fazer(c.encontrarUsos)}>Encontrar os usos do nome sob o cursor</Item>
                <Item valor="correções rápidas consertar lâmpada" icone={<Lightbulb size={15} />} teclas={[ctrl, '.']} onSelect={fazer(c.corrigirAqui)}>Correções da linha</Item>
                <Item valor="refatorar extrair variável constante método embutir inline mover parâmetro" icone={<Replace size={15} />} teclas={[ctrl, 'Alt', 'Shift', 'T']} onSelect={fazer(() => c.acoesAqui('refatorar'))}>Refatorar</Item>
                <Item valor="envolver com se senão enquanto para tente pegue surround" icone={<Brackets size={15} />} teclas={[ctrl, 'Alt', 'T']} onSelect={fazer(() => c.acoesAqui('envolver'))}>Envolver a seleção com</Item>
                <Item valor="gerar construtor paraTexto igualdade dispersão casos do escolha" icone={<Plus size={15} />} teclas={['Alt', 'Insert']} onSelect={fazer(() => c.acoesAqui('gerar'))}>Gerar código na classe</Item>
                <Item valor="mudar assinatura parâmetros reordenar renomear acrescentar tirar" icone={<PenLine size={15} />} teclas={[ctrl, 'F6']} onSelect={fazer(c.mudarAssinaturaAqui)}>Mudar assinatura</Item>
                <Item valor="ir para implementação subclasses sobrescreve implementa" icone={<GitFork size={15} />} teclas={[ctrl, 'Alt', 'B']} onSelect={fazer(c.irParaImplementacao)}>Ir para a implementação</Item>
                <Item valor="hierarquia de tipos supertipos subtipos herança classes" icone={<Network size={15} />} teclas={['Ctrl', 'H']} onSelect={fazer(() => c.abrirHierarquia('tipos'))}>Hierarquia de tipos</Item>
                <Item valor="hierarquia de chamadas quem chama o que chama funções" icone={<Network size={15} />} teclas={['Ctrl', 'Alt', 'H']} onSelect={fazer(() => c.abrirHierarquia('chamadas'))}>Hierarquia de chamadas</Item>
                <Item valor="buscar em arquivos procurar texto no projeto" icone={<TextSearch size={15} />} teclas={[ctrl, 'Shift', 'F']} onSelect={fazer(() => c.buscarEmArquivos(false))}>Buscar em arquivos</Item>
                <Item valor="substituir em arquivos trocar texto no projeto" icone={<Replace size={15} />} teclas={[ctrl, 'Shift', 'R']} onSelect={fazer(() => c.buscarEmArquivos(true))}>Substituir em arquivos</Item>
                <Item valor="estrutura do arquivo símbolos funções classes" icone={<ListTree size={15} />} teclas={[ctrl, 'F12']} onSelect={fazer(() => c.abrirSimbolos('arquivo'))}>Estrutura do arquivo</Item>
                <Item valor="ir para símbolo do projeto procurar função classe" icone={<Search size={15} />} teclas={['Shift', 'Shift']} onSelect={fazer(() => c.abrirSimbolos('projeto'))}>Ir para símbolo do projeto</Item>
                <Item valor="dicas no código tipo nome do parâmetro" icone={<Type size={15} />} onSelect={fazer(() => c.mudarPreferencias({ dicasNoCodigo: !pref.dicasNoCodigo }))}>
                  {pref.dicasNoCodigo ? 'Esconder as dicas no código (tipo e nome do parâmetro)' : 'Mostrar as dicas no código (tipo e nome do parâmetro)'}
                </Item>
              </Command.Group>
              <Command.Group heading="Projeto">
                <Item valor="novo arquivo" icone={<FilePlus size={15} />} onSelect={fazer(c.novoArquivo)}>Novo arquivo</Item>
                <Item valor="novo projeto" icone={<FolderPlus size={15} />} onSelect={fazer(c.novoProjeto)}>Novo projeto</Item>
                <Item valor="abrir projeto guardado" icone={<FolderOpen size={15} />} onSelect={fazer(c.abrirListaDeProjetos)}>Abrir projeto guardado</Item>
                <Item valor="abrir do computador" icone={<Upload size={15} />} onSelect={fazer(c.abrirArquivoDoComputador)}>Abrir arquivo do computador</Item>
                {c.noApp && <Item valor="abrir pasta do computador" icone={<FolderInput size={15} />} onSelect={fazer(c.abrirPastaDoComputador)}>Abrir pasta do computador</Item>}
                <Item valor="baixar salvar código" icone={<Download size={15} />} teclas={[ctrl, 'S']} onSelect={fazer(c.salvarOuBaixar)}>{c.noApp ? 'Salvar o arquivo aberto' : 'Baixar o arquivo aberto'}</Item>
                <Item valor="exportar zip" icone={<Download size={15} />} onSelect={fazer(() => c.exportarProjeto('zip'))}>Exportar o projeto (.zip)</Item>
                <Item valor="abrir exercício" icone={<GraduationCap size={15} />} onSelect={fazer(c.abrirExercicioDoComputador)}>Abrir exercício (.json)</Item>
              </Command.Group>
              {arquivos.length > 1 && (
                <Command.Group heading="Arquivos">
                  {arquivos.map((a) => (
                    <Item key={a} valor={`arquivo ${a}`} icone={<FileText size={15} />} onSelect={fazer(() => c.abrirAba(a))}>{a}</Item>
                  ))}
                </Command.Group>
              )}
              <Command.Group heading="Painéis">
                {(Object.keys(NOMES_ABA) as Aba[])
                  .filter((a) => a !== 'Exercicio' || emExercicio)
                  .map((a) => (
                    <Item key={a} valor={`painel ${NOMES_ABA[a]}`} icone={<PanelBottom size={15} />} onSelect={fazer(() => c.mostrarAba(a))}>Ir para {NOMES_ABA[a]}</Item>
                  ))}
              </Command.Group>
              <Command.Group heading="Aprender">
                <Item valor="exercícios exercicios praticar lista resolver banco" icone={<ListChecks size={15} />} onSelect={fazer(() => abrirAprender('exercicios'))}>Exercícios do livro</Item>
                <Item valor="aprender gandr ajuda tutorial documentação" icone={<GraduationCap size={15} />} teclas={['F1']} onSelect={fazer(() => abrirAprender(''))}>Aprender Gandr</Item>
                {topicos.map((t) => (
                  <Item key={t.id} valor={`aprender ${t.parte} ${t.titulo}`} icone={<GraduationCap size={15} />} onSelect={fazer(() => abrirAprender(t.id))}>
                    Aprender: {t.titulo}
                  </Item>
                ))}
              </Command.Group>
              <Command.Group heading="Editor">
                <Item valor="tema claro escuro" icone={<SunMoon size={15} />} onSelect={fazer(c.alternarTema)}>Trocar tema claro e escuro</Item>
                <Item valor="preferências" icone={<SlidersHorizontal size={15} />} onSelect={fazer(() => definir({ dialogo: { tipo: 'preferencias' } }))}>Preferências</Item>
                <Item valor="modo compacto densidade" icone={<Rows3 size={15} />} onSelect={fazer(() => c.mudarPreferencias({ densidade: pref.densidade === 'compacta' ? 'confortavel' : 'compacta' }))}>
                  {pref.densidade === 'compacta' ? 'Sair do modo compacto' : 'Modo compacto'}
                </Item>
                <Item valor="barra só ícones" icone={<PanelTop size={15} />} onSelect={fazer(() => c.mudarPreferencias({ barraSoIcones: !pref.barraSoIcones }))}>
                  {pref.barraSoIcones ? 'Mostrar os nomes na barra superior' : 'Barra superior só com ícones'}
                </Item>
                <Item valor="relatar problema erro defeito bug ajuda contato" icone={<MessageSquareWarning size={15} />} onSelect={fazer(() => definir({ dialogo: { tipo: 'problema' } }))}>Relatar um problema</Item>
                <Item valor="animar digitação animação letras cursor flow" icone={<Keyboard size={15} />} onSelect={fazer(() => c.mudarPreferencias({ animarDigitacao: !pref.animarDigitacao }))}>
                  {pref.animarDigitacao ? 'Desligar a animação ao digitar' : 'Ligar a animação ao digitar'}
                </Item>
                <Item valor="som teclado digitação volume" icone={<Volume2 size={15} />} onSelect={fazer(() => c.mudarPreferencias({ somDigitacao: !pref.somDigitacao }))}>
                  {pref.somDigitacao ? 'Desligar o som de teclado' : 'Ligar o som de teclado'}
                </Item>
                {pref.somDigitacao && TIMBRES.filter((t) => t.id !== pref.timbreDigitacao).map((t) => (
                  <Item key={t.id} valor={`som teclado timbre ${t.nome}`} icone={<Volume2 size={15} />} onSelect={fazer(() => {
                    c.mudarPreferencias({ timbreDigitacao: t.id });
                    tocarAmostra(t.id);
                  })}>
                    Som de teclado: {t.nome}
                  </Item>
                ))}
                <Item valor="guia primeiros passos tour ajuda" icone={<Compass size={15} />} onSelect={fazer(() => c.abrirGuia())}>Mostrar o guia de primeiros passos</Item>
              </Command.Group>
              <Command.Group heading="Cores">
                {c.FAMILIAS.map((f) => (
                  <Item key={f.valor} valor={`cores família tema ${f.rotulo} ${f.nota}`} icone={<Palette size={15} />} onSelect={fazer(() => c.escolherFamilia(f.valor))}>
                    {f.rotulo}{pref.familia === f.valor ? ' (atual)' : ''}
                  </Item>
                ))}
              </Command.Group>
              {exemplos.map((g) => (
                <Command.Group key={g.titulo} heading={`Exemplos: ${g.titulo}`}>
                  {g.exemplos.map((ex) => (
                    <Item key={ex.id} valor={`exemplo ${g.titulo} ${ex.titulo}`} icone={<BookOpen size={15} />} onSelect={fazer(() => c.abrirExemplo(ex))}>{ex.titulo}</Item>
                  ))}
                </Command.Group>
              ))}
            </Command.List>
          </Command>
        </D.Content>
      </D.Portal>
    </D.Root>
  );
}
