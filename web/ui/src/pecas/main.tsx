// Vitrine das peças da interface (pecas.html): cada peça com os estados lado a
// lado, viva para clicar, no claro e no escuro. Serve para conferir uma
// mudança antes de levar às telas e para a revisão do editor.
import { useState, type ReactNode } from 'react';
import { createRoot } from 'react-dom/client';
import { Moon, Play, Search, Sun, Trash2 } from 'lucide-react';
import '../estilo.css';
import '../painel/painel.css';
import '../turmas/turmas.css';
import '../painel/mesa.css';
import {
  Abas,
  AreaDeTexto,
  Atalho,
  Botao,
  BotaoIcone,
  Campo,
  CampoDeSelecao,
  Chave,
  Esqueleto,
  ErroDeCarga,
  Janela,
  Marcar,
  Numero,
  Pessoa,
  Progresso,
  RaizDasPecas,
  Segmento,
  Selecao,
  TECLA_CMD,
  TextoDaAcao,
  useAcao,
  useAvisos,
  Vazio,
} from '../componentes/ui';
import { CapaDaTurma, GALERIA, type Aparencia } from '../turmas/Capa';
import { Celula, Pendencia } from '../painel/Visao';
import './pecas.css';

const esperar = (ms: number) => new Promise((r) => setTimeout(r, ms));

function Peca({ nome, nota, children }: { nome: string; nota?: string; children: ReactNode }) {
  return (
    <section className="vt-peca">
      <header>
        <h2>{nome}</h2>
        {nota && <p>{nota}</p>}
      </header>
      <div className="vt-estados">{children}</div>
    </section>
  );
}

function Estado({ rotulo, children, largo }: { rotulo: string; children: ReactNode; largo?: boolean }) {
  return (
    <div className={`vt-estado ${largo ? 'largo' : ''}`}>
      <span className="vt-rotulo">{rotulo}</span>
      <div>{children}</div>
    </div>
  );
}

function Vitrine() {
  const [tema, setTema] = useState(document.documentElement.dataset.tema ?? 'claro');
  const trocar = () => {
    const novo = tema === 'escuro' ? 'claro' : 'escuro';
    document.documentElement.dataset.tema = novo;
    setTema(novo);
  };
  return (
    <div className="vt">
      <header className="vt-topo">
        <div>
          <span className="ms-logo">
            gandr<span>.</span>
          </span>
          <h1>Peças da interface</h1>
          <p>Cada peça com os estados lado a lado. Passe o mouse, clique e use o Tab para ver o foco. As mesmas peças servem ao painel do professor, às turmas e ao editor.</p>
        </div>
        <Botao icone={tema === 'escuro' ? <Sun size={14} /> : <Moon size={14} />} onClick={trocar}>
          {tema === 'escuro' ? 'Tema claro' : 'Tema escuro'}
        </Botao>
      </header>
      <Botoes />
      <Campos />
      <Escolhas />
      <Retornos />
      <Dados />
      <Pessoas />
      <PendenciasEGrade />
      <Capas />
    </div>
  );
}

function Botoes() {
  const salvar = useAcao();
  const falhar = useAcao();
  return (
    <Peca nome="Botão" nota="Primário para a ação principal da tela, um só. O hover cobre o botão inteiro; o clique afunda um pouco.">
      <Estado rotulo="Primário">
        <Botao variante="primario">Salvar e ir para o próximo</Botao>
      </Estado>
      <Estado rotulo="Secundário">
        <Botao>Nova atividade</Botao>
      </Estado>
      <Estado rotulo="Fantasma">
        <Botao variante="fantasma">Só salvar</Botao>
      </Estado>
      <Estado rotulo="Perigo">
        <Botao variante="perigo" icone={<Trash2 size={14} />}>
          Apagar a prova
        </Botao>
      </Estado>
      <Estado rotulo="Com ícone">
        <Botao tamanho="p" icone={<Play size={13} fill="currentColor" />}>
          Assistir
        </Botao>
      </Estado>
      <Estado rotulo="Só ícone, com dica">
        <BotaoIcone rotulo="Procurar" teclas={[TECLA_CMD, 'K']} icone={<Search size={15} />} />
      </Estado>
      <Estado rotulo="Desligado">
        <Botao variante="primario" disabled>
          Publicar
        </Botao>
      </Estado>
      <Estado rotulo="Carregando">
        <Botao variante="primario" carregando>
          Publicando
        </Botao>
      </Estado>
      <Estado rotulo="Salvar, com o certo">
        <Botao variante="primario" onClick={() => void salvar.rodar(() => esperar(700))} disabled={salvar.andando}>
          <TextoDaAcao estado={salvar.estado}>Salvar a nota</TextoDaAcao>
        </Botao>
      </Estado>
      <Estado rotulo="Quando dá erro">
        <Botao onClick={() => void falhar.rodar(() => esperar(600).then(() => Promise.reject(new Error('O servidor não respondeu.'))))} disabled={falhar.andando}>
          <TextoDaAcao estado={falhar.estado}>Mandar a dica</TextoDaAcao>
        </Botao>
        {falhar.erro && <p className="ms-erro vt-erro">{falhar.erro}</p>}
      </Estado>
      <Estado rotulo="Atalho">
        <span className="vt-linha">
          <Atalho teclas={[TECLA_CMD, 'Enter']} /> salva e passa
        </span>
      </Estado>
    </Peca>
  );
}

function Campos() {
  const [nota, setNota] = useState('8,5');
  const [texto, setTexto] = useState('Boa solução. Troque o nome x por soma para ficar claro.');
  const [errado, setErrado] = useState('12');
  return (
    <Peca nome="Campo e área de texto" nota="O rótulo fica em cima e a ajuda embaixo. O erro aparece no lugar da ajuda e o campo treme uma vez.">
      <Estado rotulo="Parado">
        <Campo rotulo="Nome da turma" placeholder="Algoritmos 1, turma da noite" />
      </Estado>
      <Estado rotulo="Com o que vem depois">
        <Campo rotulo="Nota" value={nota} onChange={(e) => setNota(e.target.value)} depois="de 10" inputMode="decimal" />
      </Estado>
      <Estado rotulo="Com busca">
        <Campo antes={<Search size={14} />} placeholder="Procurar aluno ou matrícula" aria-label="Procurar" />
      </Estado>
      <Estado rotulo="Erro">
        <Campo rotulo="Nota" value={errado} onChange={(e) => setErrado(e.target.value)} depois="de 10" erro={Number(errado.replace(',', '.')) > 10 ? 'Uma nota de 0 a 10.' : null} />
      </Estado>
      <Estado rotulo="Certo">
        <Campo rotulo="Matrícula" defaultValue="202621001" certo />
      </Estado>
      <Estado rotulo="Desligado">
        <Campo rotulo="E-mail" defaultValue="ana.souza@demonstracao.invalid" disabled />
      </Estado>
      <Estado rotulo="Área de texto com contagem" largo>
        <AreaDeTexto rotulo="Retorno para o aluno" maxLength={300} contador value={texto} onChange={(e) => setTexto(e.target.value)} ajuda="O aluno lê nas notas dele." />
      </Estado>
    </Peca>
  );
}

function Escolhas() {
  const [ativ, setAtiv] = useState('2');
  const [seg, setSeg] = useState<'todos' | 'atencao' | 'avaliar'>('atencao');
  const [aba, setAba] = useState<'notas' | 'entregas' | 'dicas'>('notas');
  const [m1, setM1] = useState(true);
  const [m2, setM2] = useState(false);
  const [c1, setC1] = useState(true);
  const [c2, setC2] = useState(false);
  return (
    <Peca nome="Escolhas" nota="Lista de escolha no lugar do select do navegador; segmento e abas com o fundo que desliza; caixa de marcar e chave com o sinal desenhado.">
      <Estado rotulo="Lista de escolha">
        <Selecao
          rotulo="Atividade"
          valor={ativ}
          aoMudar={setAtiv}
          opcoes={[
            { valor: '1', rotulo: 'Lista 1: soma de uma lista' },
            { valor: '2', rotulo: 'Prova 1: maior número', nota: '12 para avaliar' },
            { valor: '3', rotulo: 'Lista 2: média e maior nota' },
          ]}
        />
      </Estado>
      <Estado rotulo="Com rótulo, num formulário">
        <CampoDeSelecao rotulo="Período" valor="" vazio="Escolha o período" aoMudar={() => {}} opcoes={[{ valor: '2026.1', rotulo: '2026.1' }, { valor: '2026.2', rotulo: '2026.2' }]} />
      </Estado>
      <Estado rotulo="Lista desligada">
        <Selecao rotulo="Atividade" valor="1" aoMudar={() => {}} desligada opcoes={[{ valor: '1', rotulo: 'Lista 1: soma de uma lista' }]} />
      </Estado>
      <Estado rotulo="Segmento com contagem" largo>
        <Segmento
          rotulo="Quais alunos"
          valor={seg}
          aoMudar={setSeg}
          opcoes={[
            { valor: 'todos', rotulo: 'Todos', conta: 16 },
            { valor: 'atencao', rotulo: 'Precisam de atenção', conta: 13 },
            { valor: 'avaliar', rotulo: 'Avaliar à mão', conta: 12 },
          ]}
        />
      </Estado>
      <Estado rotulo="Abas" largo>
        <Abas
          rotulo="Do aluno"
          valor={aba}
          aoMudar={setAba}
          abas={[
            { valor: 'notas', rotulo: 'Notas' },
            { valor: 'entregas', rotulo: 'Entregas', conta: 3 },
            { valor: 'dicas', rotulo: 'Dicas', conta: 1 },
          ]}
        />
      </Estado>
      <Estado rotulo="Caixa de marcar">
        <div className="vt-coluna">
          <Marcar marcado={m1} aoMudar={setM1}>
            Guardar este retorno para outros alunos
          </Marcar>
          <Marcar marcado={m2} aoMudar={setM2} nota="7x, linha 6">
            Tatiane Moura
          </Marcar>
          <Marcar marcado={false} aoMudar={() => {}} indeterminado>
            Todos, 4 de 6 marcados
          </Marcar>
          <Marcar marcado aoMudar={() => {}} desligado>
            Desligada
          </Marcar>
        </div>
      </Estado>
      <Estado rotulo="Chave">
        <div className="vt-coluna">
          <Chave ligada={c1} aoMudar={setC1}>
            Código de entrada ligado
          </Chave>
          <Chave ligada={c2} aoMudar={setC2} nota="Cada aluno ainda escolhe se mostra a sua.">
            Colegas podem ver as fotos
          </Chave>
          <Chave ligada aoMudar={() => {}} desligada>
            Desligada
          </Chave>
        </div>
      </Estado>
    </Peca>
  );
}

function Retornos() {
  const avisar = useAvisos();
  const [janela, setJanela] = useState(false);
  return (
    <Peca nome="Retorno" nota="O aviso aparece embaixo, some sozinho e para enquanto o mouse está em cima. A janela cresce a partir de onde foi o clique.">
      <Estado rotulo="Aviso de certo, com desfazer">
        <Botao onClick={() => avisar({ tipo: 'certo', texto: 'Nota 8 salva para Breno', desfazer: () => avisar({ texto: 'A nota de Breno voltou a ser a de antes.' }) })}>Salvar uma nota</Botao>
      </Estado>
      <Estado rotulo="Aviso de erro">
        <Botao onClick={() => avisar({ tipo: 'erro', texto: 'A dica não foi enviada: o servidor não respondeu.' })}>Mostrar um erro</Botao>
      </Estado>
      <Estado rotulo="Aviso de andamento">
        <Botao
          onClick={() => {
            const id = avisar({ tipo: 'andamento', texto: 'Preparando a planilha de notas' });
            setTimeout(() => avisar.trocar(id, { tipo: 'certo', texto: 'Planilha pronta: notas-algoritmos-1.xlsx' }), 1500);
          }}
        >
          Baixar as notas
        </Botao>
      </Estado>
      <Estado rotulo="Janela">
        <Botao variante="perigo" onClick={() => setJanela(true)}>
          Tirar da turma
        </Botao>
        <Janela
          aberta={janela}
          aoFechar={() => setJanela(false)}
          titulo="Tirar Wagner Silva da turma?"
          descricao="As entregas e as notas dele continuam guardadas. Ele volta a ver a turma se entrar de novo pelo código."
          acoes={
            <>
              <Botao variante="fantasma" onClick={() => setJanela(false)}>
                Cancelar
              </Botao>
              <Botao
                variante="perigo"
                onClick={() => {
                  setJanela(false);
                  avisar({ texto: 'Wagner Silva saiu da turma', desfazer: () => avisar({ tipo: 'certo', texto: 'Wagner Silva voltou para a turma' }) });
                }}
              >
                Tirar da turma
              </Botao>
            </>
          }
        />
      </Estado>
      <Estado rotulo="Carregando" largo>
        <Esqueleto linhas={4} />
      </Estado>
      <Estado rotulo="Erro ao carregar" largo>
        <ErroDeCarga mensagem="O servidor da turma não respondeu." tentar={() => avisar({ texto: 'Tentando de novo' })} />
      </Estado>
      <Estado rotulo="Vazio" largo>
        <Vazio
          titulo="A turma ainda não tem alunos"
          acao={
            <Botao variante="primario" tamanho="p">
              Pôr alunos na turma
            </Botao>
          }
        >
          Mande o código de entrada ou importe a lista da secretaria.
        </Vazio>
      </Estado>
    </Peca>
  );
}

function Dados() {
  const [n, setN] = useState(12);
  return (
    <Peca nome="Números e barras" nota="O número conta do valor de antes até o novo; a barra enche ao aparecer e ao mudar.">
      <Estado rotulo="Número que conta">
        <div className="vt-linha">
          <strong className="vt-grande">
            <Numero valor={n} />
          </strong>
          <span className="ms-mudo">entregas para avaliar à mão</span>
        </div>
        <div className="vt-linha">
          <Botao tamanho="p" onClick={() => setN((x) => Math.max(0, x - 1))}>
            Corrigir uma
          </Botao>
          <Botao tamanho="p" variante="fantasma" onClick={() => setN(12)}>
            Voltar a 12
          </Botao>
        </div>
      </Estado>
      <Estado rotulo="Barra de uma cor" largo>
        <Progresso rotulo="Entregaram" valor={n} maximo={16} />
      </Estado>
      <Estado rotulo="Barra em pedaços" largo>
        <Progresso
          rotulo="Situação da turma"
          maximo={16}
          pedacos={[
            { valor: 9, tom: 'verde', rotulo: 'nota cheia' },
            { valor: Math.min(4, 16 - 9), tom: 'dica', rotulo: 'avaliar à mão' },
            { valor: 2, tom: 'erro', rotulo: 'erro, sem entrega' },
          ]}
        />
      </Estado>
    </Peca>
  );
}

function Pessoas() {
  const nomes = ['Ana Souza', 'Breno Cavalcanti', 'Carla Dias', 'Diego Alves', 'Elisa Rocha', 'Fábio Nunes', 'Heitor Reis', 'Isabela Costa'];
  return (
    <Peca nome="Pessoa" nota="Sem foto, as iniciais numa cor fixa por pessoa, com contraste acima de 7 nos dois temas. A foto é opcional.">
      <Estado rotulo="Iniciais" largo>
        <div className="vt-linha">
          {nomes.map((n, i) => (
            <Pessoa key={n} nome={n} chave={i + 1} tamanho={36} />
          ))}
        </div>
      </Estado>
      <Estado rotulo="Tamanhos">
        <div className="vt-linha">
          <Pessoa nome="Olívia Ramos" chave={12} tamanho={22} />
          <Pessoa nome="Olívia Ramos" chave={12} tamanho={28} />
          <Pessoa nome="Olívia Ramos" chave={12} tamanho={40} />
          <Pessoa nome="Olívia Ramos" chave={12} tamanho={64} />
        </div>
      </Estado>
      <Estado rotulo="Com anel de situação">
        <div className="vt-linha">
          <Pessoa nome="Lucas Martins" chave={10} tamanho={36} anel="erro" />
          <Pessoa nome="Mariana Freitas" chave={11} tamanho={36} anel="aviso" />
          <Pessoa nome="Rafaela Campos" chave={13} tamanho={36} anel="verde" />
        </div>
      </Estado>
    </Peca>
  );
}

function PendenciasEGrade() {
  const nada = () => {};
  return (
    <Peca nome="Pendências e grade" nota="No topo da visão geral, o número, o que espera e a ação. Na grade, a célula normal fica quieta e a que foge do normal ganha cor e uma segunda linha.">
      <Estado rotulo="Pendências" largo>
        <div className="ms-agora vt-agora">
          <Pendencia tom="avaliar" numero={12} titulo="para avaliar à mão" acao="Corrigir" onClick={nada}>
            Prova 1: maior número, a mais antiga 14/12 às 21:30
          </Pendencia>
          <Pendencia tom="travou" numero={6} titulo="com erro e sem entrega" acao="Ver os erros" onClick={nada}>
            Fábio, Isabela, Lucas e mais 3; E3002 em 4 deles
          </Pendencia>
          <Pendencia numero={10} titulo="ainda sem entregar" acao="Ver quem falta" onClick={nada}>
            Lista 2, o prazo acaba em 4 dias (28/12)
          </Pendencia>
        </div>
      </Estado>
      <Estado rotulo="Células" largo>
        <table className="ms-grade vt-grade">
          <tbody>
            <tr>
              <Celula e={{ estado: 'completa' } as never} nota={10} manual={false} maximo={10} tentativas={1} abrir={nada} />
              <Celula e={{ estado: 'parcial' } as never} nota={8.6} manual={false} maximo={10} tentativas={2} abrir={nada} />
              <Celula e={{ estado: 'completa' } as never} nota={9} manual maximo={10} tentativas={1} abrir={nada} />
              <Celula e={{ estado: 'parcial', atrasada: true } as never} nota={7} manual={false} maximo={10} tentativas={1} abrir={nada} />
            </tr>
            <tr>
              <Celula e={{ estado: 'avaliar' } as never} nota={8} manual={false} maximo={10} tentativas={1} abrir={nada} />
              <Celula e={{ estado: 'travou', erro: { codigo: 'E3002' } } as never} nota={null} manual={false} maximo={10} tentativas={0} abrir={nada} />
              <Celula e={{ estado: 'nao_abriu' } as never} nota={null} manual={false} maximo={10} tentativas={0} abrir={nada} />
            </tr>
          </tbody>
        </table>
      </Estado>
    </Peca>
  );
}

function Capas() {
  const cores = ['#1f9e66', '#6d3fc0', '#2563c9', '#b5532c', '#0e7c86', '#b4245a'];
  return (
    <Peca nome="Capa da turma" nota="Desenhadas de estruturas de verdade, na cor da turma. O desenho cabe inteiro em qualquer formato, e o lado do nome fica liso para o texto ler bem.">
      {GALERIA.map((g, i) => {
        const ap: Aparencia = { logo: null, logo_escuro: null, logo_de: null, capa: { tipo: 'galeria', galeria: g.id }, capa_imagem: null, capa_y: 0.5, cor: cores[i], fotos_colegas: false };
        return (
          <Estado key={g.id} rotulo={g.nome} largo>
            <CapaDaTurma aparencia={ap} altura={120}>
              <strong className="vt-capa-titulo">Algoritmos I, turma A</strong>
            </CapaDaTurma>
          </Estado>
        );
      })}
    </Peca>
  );
}

createRoot(document.getElementById('raiz')!).render(
  <RaizDasPecas>
    <Vitrine />
  </RaizDasPecas>,
);
