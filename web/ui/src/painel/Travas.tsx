// Onde a turma trava: os erros que mais aparecem num exercício (com o código
// do erro e quantos alunos), os testes ocultos que mais falham, as linhas onde
// mais se erra e a dica para quem está travado, sem dar a resposta.
import { useEffect, useMemo, useState } from 'react';
import { motion } from 'motion/react';
import { api, ABRIR, type Inicio, type Travas } from './api';
import { Barra, Codigo, quando, Situacao, useDados } from './comum';

export function AbaTravas({ inicio }: { inicio: Inicio }) {
  const lista = inicio.exercicios;
  const inicial = lista.find((e) => e.id === ABRIR) || lista.find((e) => e.da_turma) || lista[0];
  const [ex, setEx] = useState(inicial?.id || '');
  if (!lista.length) return <p className="pn-situacao">Nenhum exercício no banco ainda. Crie um na aba Exercícios.</p>;
  return (
    <div className="pn-travas">
      <label className="pn-campo pn-campo-linha">
        <span>Exercício</span>
        <select value={ex} onChange={(e) => setEx(e.target.value)}>
          {lista.map((e) => (
            <option key={e.id} value={e.id}>
              {e.titulo}
            </option>
          ))}
        </select>
      </label>
      {ex && <DoExercicio key={ex} id={ex} agora={inicio.agora} />}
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
    <Situacao carregando={t.carregando && !d} erro={t.erro}>
      {d &&
        (nada ? (
          <p className="pn-situacao">Ninguém errou neste exercício ainda, ou ninguém rodou o código. Os erros aparecem aqui quando os alunos rodam e entregam.</p>
        ) : (
          <>
            <div className="pn-duas">
              <section>
                <h2 className="pn-h2">Erros mais comuns</h2>
                {d.erros.length === 0 ? (
                  <p className="pn-texto-2">Nenhum erro com código registrado.</p>
                ) : (
                  <ol className="pn-erros">
                    {d.erros.map((e, i) => (
                      <li key={e.codigo}>
                        <button type="button" className={erroSel === e.codigo ? 'ativo' : ''} onClick={() => setErroSel(e.codigo)} aria-pressed={erroSel === e.codigo}>
                          <span className="pn-erro-linha">
                            <code className="pn-codigo-erro">{e.codigo}</code>
                            <span className="pn-erro-titulo">{e.titulo || 'erro sem título'}</span>
                          </span>
                          <Barra fracao={e.alunos / maxAlunos} ordem={i} tom="erro" />
                          <span className="pn-texto-2">
                            {e.alunos === 1 ? '1 aluno' : `${e.alunos} alunos`}, {e.vezes === 1 ? '1 vez' : `${e.vezes} vezes`}
                            {e.travados.length > 0 && `, ${e.travados.length === 1 ? '1 ainda sem nota máxima' : `${e.travados.length} ainda sem nota máxima`}`}
                          </span>
                        </button>
                      </li>
                    ))}
                  </ol>
                )}
                <h2 className="pn-h2">Testes ocultos que mais falham</h2>
                {d.ocultos.length === 0 ? (
                  <p className="pn-texto-2">Sem testes ocultos nas últimas entregas.</p>
                ) : (
                  <ul className="pn-ocultos">
                    {d.ocultos.map((o, i) => (
                      <li key={o.nome}>
                        <span className="pn-oculto-nome">{o.nome}</span>
                        <Barra fracao={o.entregas ? o.falharam / o.entregas : 0} ordem={i} tom="aviso" />
                        <span className="pn-texto-2">
                          falhou em {o.falharam} de {o.entregas} {o.entregas === 1 ? 'entrega' : 'entregas'}
                        </span>
                      </li>
                    ))}
                  </ul>
                )}
              </section>
              <section>
                <h2 className="pn-h2">Linhas onde mais se erra</h2>
                {usarModelo ? (
                  <>
                    <p className="pn-texto-3 pn-nota">As linhas são contadas no código de cada aluno, por cima do código inicial do exercício.</p>
                    <Codigo texto={d.codigo} calor={calor} />
                  </>
                ) : d.linhas.length ? (
                  <>
                    <p className="pn-texto-3 pn-nota">Linha do código de cada aluno onde o Gandr apontou um erro ao rodar.</p>
                    <ul className="pn-ocultos">
                      {[...d.linhas]
                        .sort((a, b) => b.alunos - a.alunos || a.linha - b.linha)
                        .slice(0, 10)
                        .map((l, i) => (
                          <li key={l.linha}>
                            <span className="pn-oculto-nome">linha {l.linha}</span>
                            <Barra fracao={l.alunos / Math.max(1, ...d.linhas.map((x) => x.alunos))} ordem={i} tom="erro" />
                            <span className="pn-texto-2">{l.alunos === 1 ? '1 aluno' : `${l.alunos} alunos`}</span>
                          </li>
                        ))}
                    </ul>
                  </>
                ) : (
                  <p className="pn-texto-2">Nenhum erro com linha registrada.</p>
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
  const [estado, setEstado] = useState('');
  const [indo, setIndo] = useState(false);
  useEffect(() => setMarcados(new Set(travados.map((t) => t.usuario))), [travados]);
  const enviar = async () => {
    setIndo(true);
    setEstado('');
    try {
      const r = await api<{ enviadas: number }>('POST', 'dica', {
        exercicio,
        texto,
        usuarios: [...marcados],
      });
      setEstado(r.enviadas === 1 ? 'Dica enviada para 1 aluno.' : `Dica enviada para ${r.enviadas} alunos.`);
      setTexto('');
      mandou();
    } catch (e) {
      setEstado((e as Error).message);
    } finally {
      setIndo(false);
    }
  };
  return (
    <section className="pn-dica">
      <h2 className="pn-h2">Dica para quem travou{codigo ? ` em ${codigo}` : ''}</h2>
      <p className="pn-texto-2">
        A dica aparece no editor de cada aluno marcado, junto do exercício. Aponte onde olhar sem dar a resposta
        {titulo ? `; o erro deles é "${titulo}"` : ''}.
      </p>
      {travados.length === 0 ? (
        <p className="pn-texto-3">Ninguém está travado neste erro: todos que erraram já têm a nota máxima.</p>
      ) : (
        <div className="pn-marcar">
          {travados.map((t) => (
            <label key={t.usuario} className="pn-marca-aluno">
              <input
                type="checkbox"
                checked={marcados.has(t.usuario)}
                onChange={(e) => {
                  const n = new Set(marcados);
                  if (e.target.checked) n.add(t.usuario);
                  else n.delete(t.usuario);
                  setMarcados(n);
                }}
              />
              <span>{t.nome}</span>
            </label>
          ))}
        </div>
      )}
      <textarea className="pn-area" value={texto} maxLength={600} rows={3} onChange={(e) => setTexto(e.target.value)} aria-label="Texto da dica" />
      <div className="pn-linha-acoes">
        <button type="button" className="bt bt-primario" disabled={indo || !texto.trim() || marcados.size === 0} onClick={enviar}>
          {indo ? 'Enviando...' : marcados.size === 1 ? 'Mandar para 1 aluno' : `Mandar para ${marcados.size} alunos`}
        </button>
        <span className="pn-texto-3">{texto.length} de 600</span>
        {estado && (
          <motion.span initial={{ opacity: 0 }} animate={{ opacity: 1 }} className="pn-texto-2" aria-live="polite">
            {estado}
          </motion.span>
        )}
      </div>
      {enviadas.length > 0 && (
        <ul className="pn-dicas-enviadas">
          {enviadas.map((d, i) => (
            <li key={i}>
              <p>{d.texto}</p>
              <span className="pn-texto-3">
                {quando(d.quando, agora)}, para {d.alunos === 1 ? '1 aluno' : `${d.alunos} alunos`}, {d.lidas === 1 ? '1 leu' : `${d.lidas} leram`}
              </span>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
