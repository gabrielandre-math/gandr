import { useEffect, useState } from 'react';
import { AnimatePresence, motion } from 'motion/react';
import {
  Play, Footprints, MonitorPlay, Square, WandSparkles, BookOpen, Ellipsis, Sun, Moon, SlidersHorizontal, Search, FolderOpen, FilePlus,
  Share2, Languages, Download, Upload, FileCode, GraduationCap, ChevronDown, Pencil, Trash2, FlaskConical, Archive, Braces, FolderInput, Users, ListChecks, MessageSquareWarning,
} from 'lucide-react';
import { useEstado, definir } from '../estado';
import * as c from '../controle';
import { teclaCtrl } from '../util';
import { useTelefone } from '../telefone';
import { abrirAprender } from '../aprender/estado';
import { prepararAprender } from '../aprender/Casca';
import { Botao, BotaoIcone, Dica, GrupoDeBotoes, MenuRaiz, MenuGatilho, MenuConteudo, MenuItem, MenuSeparador, MenuSub, MenuRotulo } from './ui';

export function Logo() {
  return (
    <span className="logo" aria-label="gandr." role="img">
      <span aria-hidden>g<span className="logo-resto">andr</span></span>
      <span className="ponto" aria-hidden>.</span>
    </span>
  );
}

function MenuProjeto() {
  const nome = useEstado((s) => s.projetoNome);
  const emExercicio = useEstado((s) => s.emExercicio);
  return (
    <MenuRaiz>
      <MenuGatilho asChild>
        <button type="button" className="seletor-projeto" id="btMenuProjeto" aria-label={`Projeto ${nome}`}>
          <span className="seletor-rotulo">{emExercicio ? 'modo' : 'projeto'}</span>
          <span className="seletor-nome">{nome}</span>
          <ChevronDown size={14} className="seletor-seta" />
        </button>
      </MenuGatilho>
      <MenuConteudo largo>
        <MenuRotulo>Projeto</MenuRotulo>
        <MenuItem icone={<FilePlus size={15} />} aoEscolher={c.novoProjeto}>Novo projeto</MenuItem>
        <MenuItem icone={<FolderOpen size={15} />} aoEscolher={c.abrirListaDeProjetos}>Abrir projeto guardado</MenuItem>
        {c.noApp && (
          <MenuItem icone={<FolderInput size={15} />} aoEscolher={c.abrirPastaDoComputador}>
            Abrir pasta do computador
          </MenuItem>
        )}
        <MenuItem icone={<Pencil size={15} />} aoEscolher={c.renomearProjeto} desligado={emExercicio}>Renomear</MenuItem>
        <MenuSeparador />
        <MenuSub rotulo="Exportar" icone={<Archive size={15} />}>
          <MenuItem icone={<Archive size={15} />} aoEscolher={() => c.exportarProjeto('zip')}>Projeto em .zip</MenuItem>
          <MenuItem icone={<Braces size={15} />} aoEscolher={() => c.exportarProjeto('json')}>Projeto em .json</MenuItem>
        </MenuSub>
        <MenuItem icone={<Upload size={15} />} aoEscolher={c.importarProjeto}>Importar .zip ou .json</MenuItem>
        <MenuSeparador />
        <MenuRotulo>Arquivo</MenuRotulo>
        <MenuItem icone={<FileCode size={15} />} aoEscolher={c.abrirArquivoDoComputador}>Abrir do computador (também VisuAlg, Portugol, outra linguagem)</MenuItem>
        <MenuItem icone={<Download size={15} />} teclas={[teclaCtrl, 'S']} aoEscolher={c.salvarOuBaixar}>
          {c.noApp ? 'Salvar arquivo aberto' : 'Baixar arquivo aberto'}
        </MenuItem>
        <MenuSeparador />
        <MenuItem icone={<GraduationCap size={15} />} aoEscolher={c.abrirExercicioDoComputador}>Abrir exercício (.json)</MenuItem>
        {c.noApp && (
          // o painel do professor, ligado ao servidor da faculdade pela chave do app
          <MenuItem icone={<Users size={15} />} aoEscolher={() => location.assign('painel.html')}>
            Painel do professor
          </MenuItem>
        )}
        <MenuSeparador />
        <MenuItem icone={<Trash2 size={15} />} aoEscolher={c.apagarProjetoAtual} perigo desligado={emExercicio}>Apagar projeto</MenuItem>
      </MenuConteudo>
    </MenuRaiz>
  );
}

function MenuExemplos() {
  const grupos = useEstado((s) => s.exemplos);
  return (
    <MenuRaiz>
      <MenuGatilho asChild>
        <Botao variante="fantasma" icone={<BookOpen size={16} />} id="btExemplos" aria-label="Exemplos">
          Exemplos
        </Botao>
      </MenuGatilho>
      <MenuConteudo alinhar="end">
        {grupos.map((g) => (
          <MenuSub key={g.titulo} rotulo={g.titulo}>
            {g.exemplos.map((ex) => (
              <MenuItem key={ex.id} aoEscolher={() => c.abrirExemplo(ex)}>
                {ex.titulo}
              </MenuItem>
            ))}
          </MenuSub>
        ))}
      </MenuConteudo>
    </MenuRaiz>
  );
}

/** Um programa curto termina antes disso: o botão só vira Parar quando dá tempo de alguém querer parar. */
function useDemorando(rodando: boolean) {
  const [sim, setSim] = useState(false);
  useEffect(() => {
    if (!rodando) return setSim(false);
    const t = setTimeout(() => setSim(true), 220);
    return () => clearTimeout(t);
  }, [rodando]);
  return rodando && sim;
}

/** Executar, que vira Parar no mesmo lugar enquanto o programa roda. */
function BotaoRodar({ grande }: { grande?: boolean }) {
  const rodando = useEstado((s) => s.rodando);
  const pronto = useEstado((s) => s.carga === 'pronto');
  const parar = useDemorando(rodando);
  const t = grande ? 15 : 14;
  return (
    <Dica texto={parar ? 'Parar o programa' : 'Executar o arquivo principal'} teclas={parar ? ['Esc'] : [teclaCtrl, 'Enter']}>
      <Botao
        variante={parar ? 'perigo' : 'primario'}
        id={parar ? 'btParar' : 'btExecutar'}
        className="bt-rodar"
        aria-busy={rodando || undefined}
        icone={parar ? <Square size={t - 1} fill="currentColor" /> : <Play size={t} fill="currentColor" />}
        disabled={!pronto}
        onClick={() => { if (parar) c.parar(); else if (!rodando) c.executar(); }}
      >
        {parar ? 'Parar' : 'Executar'}
      </Botao>
    </Dica>
  );
}

/** O alto da tela no telefone: o projeto, rodar, e o resto num menu só. */
function TopoTelefone() {
  const rodando = useEstado((s) => s.rodando);
  const pronto = useEstado((s) => s.carga === 'pronto');
  const tema = useEstado((s) => s.tema);
  const exercicio = useEstado((s) => s.exercicio);
  const emProva = useEstado((s) => s.prova !== null);
  const emAtividade = useEstado((s) => s.atividade !== null);
  return (
    <header className="topo topo-telefone">
      {!exercicio && <Logo />}
      <MenuProjeto />
      <div className="topo-meio" role="toolbar" aria-label="Rodar o programa">
        <BotaoIcone rotulo="Passo a passo" id="btPasso" variante="secundario" icone={<Footprints size={18} />} disabled={rodando || !pronto} onClick={c.passoAPasso} />
        <BotaoIcone rotulo="Assistir ao algoritmo" id="btAssistir" variante="secundario" icone={<MonitorPlay size={18} />} disabled={rodando || !pronto} onClick={c.assistir} />
        {exercicio && !rodando ? (
          <>
            <BotaoIcone rotulo="Executar" id="btExecutar" variante="secundario" icone={<Play size={16} fill="currentColor" />} disabled={!pronto} onClick={c.executar} />
            <Botao variante="primario" id="btTestar" icone={<FlaskConical size={16} />} disabled={!pronto} onClick={c.testarExercicio}>
              Testar
            </Botao>
          </>
        ) : (
          <BotaoRodar grande />
        )}
      </div>
      <MenuRaiz>
        <MenuGatilho asChild>
          <Botao variante="fantasma" className="bt-icone" id="btMaisOpcoes" aria-label="Mais opções" icone={<Ellipsis size={20} />} />
        </MenuGatilho>
        <MenuConteudo alinhar="end">
          {!emProva && <MenuItem icone={<GraduationCap size={17} />} aoEscolher={() => abrirAprender()}>Aprender</MenuItem>}
          {!emProva && !emAtividade && <MenuItem icone={<ListChecks size={17} />} aoEscolher={() => abrirAprender('exercicios')}>Exercícios</MenuItem>}
          {/* três menus um dentro do outro não cabem no telefone: a paleta já lista os exemplos */}
          <MenuItem icone={<BookOpen size={17} />} aoEscolher={() => definir({ paleta: true, paletaBusca: 'exemplo' })}>Exemplos</MenuItem>
          <MenuSeparador />
          <MenuItem icone={<WandSparkles size={17} />} aoEscolher={c.formatar}>Formatar o código</MenuItem>
          <MenuItem icone={<Share2 size={17} />} aoEscolher={() => definir({ dialogo: { tipo: 'compartilhar' } })}>Compartilhar por link</MenuItem>
          <MenuItem icone={<Languages size={17} />} aoEscolher={() => definir({ dialogo: { tipo: 'traducao' } })}>Ver em Python, JavaScript ou Java</MenuItem>
          <MenuItem icone={<Search size={17} />} aoEscolher={() => definir({ paleta: true })}>Procurar comandos</MenuItem>
          <MenuSeparador />
          <MenuItem icone={tema === 'escuro' ? <Sun size={17} /> : <Moon size={17} />} aoEscolher={c.alternarTema}>{tema === 'escuro' ? 'Tema claro' : 'Tema escuro'}</MenuItem>
          <MenuItem icone={<SlidersHorizontal size={17} />} aoEscolher={() => definir({ dialogo: { tipo: 'preferencias' } })}>Preferências</MenuItem>
          <MenuItem icone={<MessageSquareWarning size={17} />} aoEscolher={() => definir({ dialogo: { tipo: 'problema' } })}>Relatar um problema</MenuItem>
        </MenuConteudo>
      </MenuRaiz>
      {rodando && <div className="progresso" aria-hidden><span /></div>}
    </header>
  );
}

export function Topo() {
  return useTelefone() ? <TopoTelefone /> : <TopoLargo />;
}

function TopoLargo() {
  const rodando = useEstado((s) => s.rodando);
  const tema = useEstado((s) => s.tema);
  const carga = useEstado((s) => s.carga);
  const exercicio = useEstado((s) => s.exercicio);
  const emProva = useEstado((s) => s.prova !== null);
  const emAtividade = useEstado((s) => s.atividade !== null);
  const pronto = carga === 'pronto';
  return (
    <header className="topo">
      <div className="topo-esq">
        <Logo />
        <span className="topo-div" aria-hidden />
        <MenuProjeto />
      </div>

      <div className="topo-meio">
        <GrupoDeBotoes rotulo="Rodar o programa">
          <BotaoRodar />
          <Dica texto="Executar linha por linha e ver a memória" teclas={[teclaCtrl, 'Shift', 'Enter']}>
            <Botao variante="fantasma" id="btPasso" aria-label="Passo a passo" icone={<Footprints size={15} />} disabled={rodando || !pronto} onClick={c.passoAPasso}>
              Passo a passo
            </Botao>
          </Dica>
          <Dica texto="Ver a animação do algoritmo em tela cheia" teclas={['F7']}>
            <Botao variante="fantasma" id="btAssistir" aria-label="Assistir" icone={<MonitorPlay size={15} />} disabled={rodando || !pronto} onClick={c.assistir} onPointerEnter={c.prepararAssistir} onFocus={c.prepararAssistir}>
              Assistir
            </Botao>
          </Dica>
        </GrupoDeBotoes>
        {exercicio && (
          <Dica texto="Rodar os testes do exercício">
            <Botao variante="primario" id="btTestar" aria-label="Testar" icone={<FlaskConical size={15} />} disabled={rodando || !pronto} onClick={c.testarExercicio}>
              Testar
            </Botao>
          </Dica>
        )}
      </div>

      <div className="topo-dir">
        {!emProva && (
          <Dica texto="Aprender a linguagem, com exemplos que você pode rodar" teclas={['F1']}>
            <Botao variante="fantasma" icone={<GraduationCap size={16} />} id="btAprender" aria-label="Aprender" onClick={() => abrirAprender()} onPointerEnter={prepararAprender} onFocus={prepararAprender}>
              Aprender
            </Botao>
          </Dica>
        )}
        {!emProva && !emAtividade && (
          <Dica texto="Exercícios do livro, com correção na hora">
            <Botao variante="fantasma" icone={<ListChecks size={16} />} id="btExercicios" aria-label="Exercícios" onClick={() => abrirAprender('exercicios')} onPointerEnter={prepararAprender} onFocus={prepararAprender}>
              Exercícios
            </Botao>
          </Dica>
        )}
        <MenuExemplos />
        <button type="button" className="gatilho-paleta" onClick={() => definir({ paleta: true })} aria-label="Procurar comandos">
          <Search size={14} />
          <span>Comandos</span>
          <kbd>{teclaCtrl}</kbd>
          <kbd>K</kbd>
        </button>
        <MenuRaiz>
          <MenuGatilho asChild>
            <Botao variante="fantasma" className="bt-icone" id="btMais" aria-label="Mais" icone={<Ellipsis size={16} />} />
          </MenuGatilho>
          <MenuConteudo alinhar="end">
            <MenuItem icone={<WandSparkles size={15} />} teclas={['Shift', 'Alt', 'F']} aoEscolher={c.formatar} desligado={!pronto}>Formatar o código</MenuItem>
            <MenuItem icone={<Share2 size={15} />} aoEscolher={() => definir({ dialogo: { tipo: 'compartilhar' } })}>Compartilhar por link</MenuItem>
            <MenuItem icone={<Languages size={15} />} aoEscolher={() => definir({ dialogo: { tipo: 'traducao' } })} desligado={!pronto}>Ver em Python, JavaScript ou Java</MenuItem>
            <MenuSeparador />
            <MenuItem icone={<SlidersHorizontal size={15} />} teclas={[teclaCtrl, ',']} aoEscolher={() => definir({ dialogo: { tipo: 'preferencias' } })}>Preferências</MenuItem>
            <MenuItem icone={<MessageSquareWarning size={15} />} aoEscolher={() => definir({ dialogo: { tipo: 'problema' } })}>Relatar um problema</MenuItem>
          </MenuConteudo>
        </MenuRaiz>
        <BotaoIcone rotulo={tema === 'escuro' ? 'Tema claro' : 'Tema escuro'} id="btTema" onClick={c.alternarTema}
          icone={
            <AnimatePresence mode="wait" initial={false}>
              <motion.span key={tema} className="icone-tema" initial={{ rotate: -90, opacity: 0, scale: 0.6 }} animate={{ rotate: 0, opacity: 1, scale: 1 }} exit={{ rotate: 90, opacity: 0, scale: 0.6 }} transition={{ duration: 0.22 }}>
                {tema === 'escuro' ? <Sun size={16} /> : <Moon size={16} />}
              </motion.span>
            </AnimatePresence>
          }
        />
      </div>

      <AnimatePresence>
        {rodando && (
          <motion.div className="progresso" initial={{ opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0, transition: { duration: 0.4 } }} aria-hidden>
            <span />
          </motion.div>
        )}
      </AnimatePresence>
    </header>
  );
}
