// Onde a turma trava: os erros que mais aparecem num exercício (com o código
// do erro e quantos alunos), os testes ocultos que mais falham, as linhas onde
// mais se erra e a dica para quem está travado, sem dar a resposta.
import { useEffect, useMemo, useState } from 'react';
import { AnimatePresence, motion } from 'motion/react';
import { AreaDeTexto, Botao, CampoDeSelecao, Esqueleto, Marcar, Pessoa, Progresso, TextoDaAcao, useAcao, useAvisos, Vazio } from '../componentes/ui';
import { api, ABRIR, type Inicio, type Travas } from './api';
import { Codigo, irParaParte, ListaDeEscolha, quando, Situacao, useDados } from './comum';

const MOLA = [0.22, 1, 0.36, 1] as const;

export function AbaTravas({ inicio, inicial: pedido }: { inicio: Inicio; inicial?: string }) {
  const lista = inicio.exercicios;
  const inicial = lista.find((e) => e.id === (pedido || ABRIR)) || lista.find((e) => e.da_turma) || lista[0];
  const [ex, setEx] = useState(inicial?.id || '');
  if (!lista.length) {
    return (
      <div className="pt">
        <Vazio
          titulo="Nenhum exercício no banco ainda"
          acao={
            <Botao variante="primario" tamanho="p" onClick={() => irParaParte('exercicios')}>
              Criar um exercício
            </Botao>
          }
        >
          Os erros de cada exercício aparecem aqui quando os alunos rodam e entregam.
        </Vazio>
      </div>
    );
  }
  return (
    <div className="pt">
      <div className="pt-ferramentas pt-ferramentas-escolha">
        <CampoDeSelecao rotulo="Exercício" valor={ex} aoMudar={setEx} opcoes={lista.map((e) => ({ valor: e.id, rotulo: e.titulo, nota: e.da_turma ? 'desta turma' : undefined }))} />
      </div>
      <AnimatePresence mode="wait" initial={false}>
        <motion.div key={ex} initial={{ opacity: 0, y: 4 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0 }} transition={{ duration: 0.16, ease: MOLA }}>
          {ex && <DoExercicio id={ex} agora={inicio.agora} />}
        </motion.div>
      </AnimatePresence>
    </div>
  );
}

function EsqueletoDasTravas() {
  return (
    <div className="pt-duas">
      <div className="pt-pilha">
        <Esqueleto linhas={1} alto={20} />
        <Esqueleto linhas={4} alto={46} />
      </div>
      <div className="pt-pilha">
        <Esqueleto linhas={1} alto={20} />
        <Esqueleto linhas={1} alto={260} />
      </div>
    </div>
  );
}

function DoExercicio({ id, agora }: { id: string; agora: number }) {
  const t = useDados(() => api<Travas>('GET', `travas?exercicio=${encodeURIComponent(id)}`), [id]);
  const [erroSel, setErroSel] = useState<string | null>(null);
  const d = t.dados;
  useEffect(() => {
    if (d && d.erros.length && erroSel === null) setErroSel(d.erros[0].codigo);
  }, [d, erroSel]);
  const calor = useMemo(() => new Map((d?.linhas || []).map((l) => [l.linha, l.alunos])), [d]);
  const maxAlunos = Math.max(1, ...(d?.erros || []).map((e) => e.alunos));
  const maxLinha = Math.max(1, ...(d?.linhas || []).map((l) => l.alunos));
  const sel = d?.erros.find((e) => e.codigo === erroSel);
  // o mapa de calor só faz sentido quando o código inicial é um modelo que os
  // alunos completam: tem código de verdade e chega até a última linha com erro
  const usarModelo = useMemo(() => {
    const linhas = (d?.codigo || '').split('\n');
    const temCodigo = linhas.some((l) => l.trim() && !l.trim().startsWith('//'));
    const ultima = Math.max(0, ...(d?.linhas || []).map((l) => l.linha));
    return temCodigo && ultima <= linhas.length;
  }, [d]);
  const nada = d && !d.erros.length && !d.ocultos.length && !d.linhas.length;
  return (
    <Situacao carregando={t.carregando && !d} erro={t.erro} tentar={t.recarregar} esqueleto={<EsqueletoDasTravas />}>
      {d &&
        (nada ? (
          <Vazio titulo="Ninguém errou neste exercício ainda">Ou ninguém rodou o código. Os erros aparecem aqui quando os alunos rodam e entregam.</Vazio>
        ) : (
          <>
            <div className="pt-duas">
              <section className="pt-pilha">
                <h2 className="pt-h2">
                  Erros mais comuns <span>{d.erros.length}</span>
                </h2>
                {d.erros.length === 0 ? (
                  <p className="pt-texto">Nenhum erro com código registrado.</p>
                ) : (
                  <ListaDeEscolha
                    rotulo="Erros mais comuns"
                    escolhido={erroSel}
                    aoEscolher={setErroSel}
                    itens={d.erros.map((e) => ({
                      id: e.codigo,
                      antes: <code className="pt-codigo-erro">{e.codigo}</code>,
                      titulo: e.titulo || 'erro sem título',
                      nota: (
                        <span className="pt-par-nota">
                          <Progresso rotulo={`Alunos com ${e.codigo}`} fina valor={e.alunos} maximo={maxAlunos} tom="erro" />
                          <span>
                            {e.alunos === 1 ? '1 aluno' : `${e.alunos} alunos`}, {e.vezes === 1 ? '1 vez' : `${e.vezes} vezes`}
                            {e.travados.length > 0 && `, ${e.travados.length === 1 ? '1 ainda sem nota máxima' : `${e.travados.length} ainda sem nota máxima`}`}
                          </span>
                        </span>
                      ),
                    }))}
                  />
                )}
                <h2 className="pt-h2">Testes ocultos que mais falham</h2>
                {d.ocultos.length === 0 ? (
                  <p className="pt-texto">Sem testes ocultos nas últimas entregas.</p>
                ) : (
                  <ul className="pt-barras">
                    {d.ocultos.map((o) => (
                      <li key={o.nome}>
                        <span className="pt-barras-nome">{o.nome}</span>
                        <Progresso rotulo={`Entregas que falharam em ${o.nome}`} fina valor={o.falharam} maximo={Math.max(1, o.entregas)} tom="aviso" />
                        <span className="pt-mudo pt-num">
                          falhou em {o.falharam} de {o.entregas} {o.entregas === 1 ? 'entrega' : 'entregas'}
                        </span>
                      </li>
                    ))}
                  </ul>
                )}
              </section>
              <section className="pt-pilha">
                <h2 className="pt-h2">Linhas onde mais se erra</h2>
                {usarModelo ? (
                  <>
                    <p className="pt-mudo">As linhas são contadas no código de cada aluno, por cima do código inicial do exercício.</p>
                    <Codigo texto={d.codigo} calor={calor} />
                  </>
                ) : d.linhas.length ? (
                  <>
                    <p className="pt-mudo">Linha do código de cada aluno onde o Gandr apontou um erro ao rodar.</p>
                    <ul className="pt-barras">
                      {[...d.linhas]
                        .sort((a, b) => b.alunos - a.alunos || a.linha - b.linha)
                        .slice(0, 10)
                        .map((l) => (
                          <li key={l.linha}>
                            <span className="pt-barras-nome">linha {l.linha}</span>
                            <Progresso rotulo={`Alunos com erro na linha ${l.linha}`} fina valor={l.alunos} maximo={maxLinha} tom="erro" />
                            <span className="pt-mudo pt-num">{l.alunos === 1 ? '1 aluno' : `${l.alunos} alunos`}</span>
                          </li>
                        ))}
                    </ul>
                  </>
                ) : (
                  <p className="pt-texto">Nenhum erro com linha registrada.</p>
                )}
              </section>
            </div>
            <MandarDica exercicio={id} travados={sel?.travados || []} codigo={sel?.codigo} titulo={sel?.titulo} enviadas={d.dicas} agora={agora} mandou={t.recarregar} />
          </>
        ))}
    </Situacao>
  );
}

function MandarDica({
  exercicio,
  travados,
  codigo,
  titulo,
  enviadas,
  agora,
  mandou,
}: {
  exercicio: string;
  travados: { usuario: string; nome: string }[];
  codigo?: string;
  titulo?: string;
  enviadas: Travas['dicas'];
  agora: number;
  mandou: () => void;
}) {
  const [texto, setTexto] = useState('');
  const [marcados, setMarcados] = useState<Set<string>>(new Set());
  const [tentou, setTentou] = useState(false);
  const enviando = useAcao();
  const avisar = useAvisos();
  useEffect(() => setMarcados(new Set(travados.map((t) => t.usuario))), [travados]);
  const todos = travados.length > 0 && marcados.size === travados.length;
  const enviar = async () => {
    setTentou(true);
    if (!texto.trim() || marcados.size === 0) return;
    const r = await enviando.rodar(() => api<{ enviadas: number }>('POST', 'dica', { exercicio, texto, usuarios: [...marcados] }));
    if (!r) return;
    avisar({ tipo: 'certo', texto: r.enviadas === 1 ? 'Dica enviada para 1 aluno. Ela aparece no editor, junto do exercício.' : `Dica enviada para ${r.enviadas} alunos. Ela aparece no editor, junto do exercício.` });
    setTexto('');
    setTentou(false);
    mandou();
  };
  return (
    <section className="pt-dica">
      <header>
        <h2 className="pt-h2">Dica para quem travou{codigo ? ` em ${codigo}` : ''}</h2>
        <p className="pt-mudo">
          Aparece no editor de cada aluno marcado. Aponte onde olhar sem dar a resposta{titulo ? `; o erro deles é "${titulo}"` : ''}.
        </p>
      </header>
      {travados.length === 0 ? (
        <p className="pt-texto">Ninguém está travado neste erro: todos que erraram já têm a nota máxima.</p>
      ) : (
        <form
          className="pt-dica-form"
          onSubmit={(e) => {
            e.preventDefault();
            void enviar();
          }}
        >
          <div className="pt-marcar-alunos">
            {travados.length > 1 && (
              <Marcar marcado={todos} indeterminado={!todos && marcados.size > 0} aoMudar={(v) => setMarcados(v ? new Set(travados.map((t) => t.usuario)) : new Set())}>
                Todos os {travados.length}
              </Marcar>
            )}
            {travados.map((t) => (
              <Marcar
                key={t.usuario}
                marcado={marcados.has(t.usuario)}
                aoMudar={(v) => {
                  const n = new Set(marcados);
                  if (v) n.add(t.usuario);
                  else n.delete(t.usuario);
                  setMarcados(n);
                }}
              >
                <span className="pt-aluno">
                  <Pessoa nome={t.nome} chave={t.usuario.replace(/^conta:/, '')} tamanho={22} />
                  {t.nome}
                </span>
              </Marcar>
            ))}
          </div>
          <AreaDeTexto
            rotulo="Texto da dica"
            value={texto}
            maxLength={600}
            contador
            linhas={3}
            erro={tentou && !texto.trim() ? 'Escreva a dica antes de mandar.' : tentou && marcados.size === 0 ? 'Marque pelo menos um aluno.' : null}
            onChange={(e) => setTexto(e.target.value)}
          />
          <div className="pt-barra-acoes pt-barra-acoes-solta">
            <Botao type="submit" variante="primario" disabled={enviando.andando}>
              <TextoDaAcao estado={enviando.estado} certo="Enviada">
                {marcados.size === 1 ? 'Mandar para 1 aluno' : `Mandar para ${marcados.size} alunos`}
              </TextoDaAcao>
            </Botao>
          </div>
          {enviando.erro && (
            <p className="pt-erro" role="alert">
              {enviando.erro}
            </p>
          )}
        </form>
      )}
      {enviadas.length > 0 && (
        <>
          <h3 className="pt-h3">Dicas já enviadas</h3>
          <ul className="pt-enviadas">
            <AnimatePresence initial={false}>
              {enviadas.map((d) => (
                <motion.li key={`${d.quando}-${d.texto.slice(0, 20)}`} layout="position" initial={{ opacity: 0, height: 0 }} animate={{ opacity: 1, height: 'auto' }} transition={{ duration: 0.2, ease: MOLA }}>
                  <div className="pt-enviada">
                    <p>{d.texto}</p>
                    <span className="pt-enviada-meta">
                      <Progresso rotulo="Alunos que leram" fina valor={d.lidas} maximo={Math.max(1, d.alunos)} tom="verde" />
                      <span className="pt-mudo pt-num">
                        {quando(d.quando, agora)}, para {d.alunos === 1 ? '1 aluno' : `${d.alunos} alunos`}, {d.lidas === 1 ? '1 leu' : `${d.lidas} leram`}
                      </span>
                    </span>
                  </div>
                </motion.li>
              ))}
            </AnimatePresence>
          </ul>
        </>
      )}
    </section>
  );
}
