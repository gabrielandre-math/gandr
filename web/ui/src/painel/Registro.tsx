// A aba Registro do painel: quem mudou o quê na turma, do mais novo para o
// mais antigo. O servidor guarda as últimas mudanças dos professores, sem
// senhas, códigos, links nem listas de alunos. Dá para filtrar pelo tipo de
// mudança e procurar por nome ou detalhe.
import { useMemo, useState } from 'react';
import { AnimatePresence, motion } from 'motion/react';
import { Search } from 'lucide-react';
import { Campo, Pessoa, Segmento, Vazio } from '../componentes/ui';
import { api } from './api';
import { EsqueletoDeTabela, Link, quando, Situacao, useBusca, useDados } from './comum';

interface Acao {
  quando: number;
  nome: string;
  acao: string;
  detalhe: string;
}

const NOMES: [RegExp, string][] = [
  [/^atividades$/, 'Publicou uma atividade'],
  [/^atividades\/\d+\/editar$/, 'Editou uma atividade'],
  [/^atividades\/\d+\/apagar$/, 'Apagou uma atividade'],
  [/^dados$/, 'Editou os dados da turma'],
  [/^codigo$/, 'Gerou um novo código da turma'],
  [/^codigo\/ativo$/, 'Ativou ou desativou o código da turma'],
  [/^convite-professor$/, 'Convidou um professor'],
  [/^alunos\/importar$/, 'Importou a lista de alunos'],
  [/^alunos\/remover$/, 'Removeu um aluno da turma'],
  [/^alunos\/matricula$/, 'Alterou uma matrícula'],
  [/^alunos\/senha$/, 'Gerou um link para trocar a senha'],
  [/^arquivar$/, 'Arquivou ou reabriu a turma'],
  [/^chave-app$/, 'Gerou uma chave do app'],
  [/^chave-app\/apagar$/, 'Apagou uma chave do app'],
  [/^nota$/, 'Alterou uma nota'],
  [/^dica$/, 'Enviou uma dica'],
  [/^exercicio\/salvar$/, 'Salvou um exercício'],
  [/^prova$/, 'Salvou uma prova'],
  [/^alunos\/foto$/, 'Trocou a foto de um aluno'],
  [/^alunos\/foto\/apagar$/, 'Removeu a foto de um aluno'],
  [/^aparencia$/, 'Alterou a aparência da turma'],
  [/^imagem$/, 'Enviou uma imagem da turma'],
  [/^imagem\/apagar$/, 'Removeu uma imagem da turma'],
  [/^fotos-colegas$/, 'Mudou quem vê as fotos dos alunos'],
  [/^mensagens\/enviar$/, 'Enviou ou agendou uma mensagem'],
  [/^mensagens\/teste$/, 'Enviou um e-mail de teste'],
  [/^mensagens\/cancelar$/, 'Cancelou um envio agendado'],
  [/^mensagens\/apagar$/, 'Apagou um rascunho'],
  [/^mensagens\/reenviar$/, 'Reenviou e-mails que não chegaram'],
  [/^modelos\/salvar$/, 'Salvou um modelo de mensagem'],
  [/^modelos\/apagar$/, 'Apagou um modelo de mensagem'],
  [/^regras\/salvar$/, 'Alterou uma mensagem automática'],
];

/** Consultas e o salvamento do rascunho não mudam nada na turma: ficam fora da lista. */
const SO_CONSULTA = /^(mensagens\/(salvar|previa|destinatarios)|regras\/ensaiar)$/;

interface Registro {
  acoes: Acao[];
  pessoas?: Record<string, string>;
  atividades?: Record<string, string>;
  exercicios?: Record<string, string>;
}

/** O detalhe como frase: a atividade, o aluno, a nota e o texto, com os nomes no lugar dos números. */
export function textoDoDetalhe(a: Acao, r: Registro): string {
  let d: Record<string, unknown>;
  try {
    d = JSON.parse(a.detalhe);
  } catch {
    // cortado pelo servidor: sai o que der para ler
    d = {};
    for (const [, k, v] of a.detalhe.matchAll(/"(\w+)":("(?:[^"\\]|\\.)*(?:"|\.\.\.$)|-?[\d.]+|true|false|null)/g)) {
      try {
        d[k] = JSON.parse(v.endsWith('...') ? `${v}"` : v);
      } catch {
        /* pedaço que não fecha */
      }
    }
  }
  if (!d || typeof d !== 'object') return '';
  const pessoa = (id: unknown) => r.pessoas?.[String(id).replace(/^conta:/, '')] ?? 'aluno removido da turma';
  const partes: string[] = [];
  const atividade = d.atividade ?? /^atividades\/(\d+)\//.exec(a.acao)?.[1];
  if (typeof d.titulo === 'string' && d.titulo) partes.push(d.titulo);
  else if (atividade != null) partes.push(r.atividades?.[String(atividade)] ?? 'atividade apagada');
  if (typeof d.exercicio === 'string') partes.push(r.exercicios?.[d.exercicio] ?? d.exercicio);
  if (d.conta != null) partes.push(pessoa(d.conta));
  if (Array.isArray(d.usuarios)) partes.push(d.usuarios.length > 3 ? `${d.usuarios.length} alunos` : d.usuarios.map(pessoa).join(', '));
  if (typeof d.alunos === 'number') partes.push(d.alunos === 1 ? '1 aluno' : `${d.alunos} alunos`);
  if (typeof d.nome === 'string' && d.nome) partes.push(d.nome);
  if (typeof d.disciplina === 'string' && d.disciplina) partes.push(d.disciplina);
  if (typeof d.periodo === 'string' && d.periodo) partes.push(d.periodo);
  if (typeof d.matricula === 'string') partes.push(d.matricula ? `matrícula ${d.matricula}` : 'sem matrícula');
  if (typeof d.email === 'string' && d.email) partes.push(d.email);
  if (typeof d.ativo === 'boolean') partes.push(d.ativo ? 'ligou' : 'desligou');
  if (typeof d.arquivada === 'boolean') partes.push(d.arquivada ? 'arquivou' : 'reabriu');
  if (typeof d.nota === 'number') partes.push(`nota ${String(d.nota).replace('.', ',')}`);
  else if (d.nota === null) partes.push('voltou para a nota automática');
  const texto = [d.motivo, d.texto].find((x) => typeof x === 'string' && x);
  return partes.join(', ') + (texto ? `${partes.length ? ': ' : ''}${texto}` : '');
}

function nomeDaAcao(acao: string) {
  return NOMES.find(([r]) => r.test(acao))?.[1] ?? acao;
}

type Tipo = 'tudo' | 'notas' | 'atividades' | 'alunos' | 'turma';

function tipoDaAcao(acao: string): Exclude<Tipo, 'tudo'> {
  if (/^(nota|dica)$/.test(acao)) return 'notas';
  if (/^(atividades|prova$|exercicio\/)/.test(acao)) return 'atividades';
  if (/^alunos\//.test(acao)) return 'alunos';
  return 'turma';
}

const TIPOS: { valor: Tipo; rotulo: string }[] = [
  { valor: 'tudo', rotulo: 'Tudo' },
  { valor: 'notas', rotulo: 'Notas e dicas' },
  { valor: 'atividades', rotulo: 'Atividades e provas' },
  { valor: 'alunos', rotulo: 'Alunos' },
  { valor: 'turma', rotulo: 'Turma' },
];

export function AbaRegistro() {
  const r = useDados(() => api<Registro>('GET', 'registro'), []);
  const [tipo, setTipo] = useState<Tipo>('tudo');
  const busca = useBusca();
  const acoes = useMemo(() => (r.dados?.acoes ?? []).filter((a) => !SO_CONSULTA.test(a.acao)).map((a, i) => ({ a, i, tipo: tipoDaAcao(a.acao), detalhe: r.dados ? textoDoDetalhe(a, r.dados) : '' })), [r.dados]);
  const conta = useMemo(() => {
    const c: Record<Tipo, number> = { tudo: acoes.length, notas: 0, atividades: 0, alunos: 0, turma: 0 };
    for (const x of acoes) c[x.tipo]++;
    return c;
  }, [acoes]);
  const linhas = acoes.filter((x) => (tipo === 'tudo' || x.tipo === tipo) && busca.bate(x.a.nome, nomeDaAcao(x.a.acao), x.detalhe));
  return (
    <div className="pt">
      <Situacao carregando={r.carregando && !r.dados} erro={r.erro} tentar={r.recarregar} esqueleto={<EsqueletoDeTabela colunas={4} linhas={8} />}>
        {r.dados &&
          (acoes.length === 0 ? (
            <Vazio titulo="Nenhuma alteração registrada">As alterações dos professores na turma aparecem aqui.</Vazio>
          ) : (
            <>
              <p className="pt-texto">
                {acoes.length === 1 ? 'Última alteração' : `Últimas ${acoes.length} alterações`} dos professores nesta turma.
              </p>
              <div className="pt-ferramentas">
                <Segmento rotulo="Que mudanças mostrar" valor={tipo} aoMudar={setTipo} opcoes={TIPOS.filter((t) => t.valor === 'tudo' || conta[t.valor]).map((t) => ({ ...t, conta: conta[t.valor] }))} />
                <Campo antes={<Search size={14} />} value={busca.termo} onChange={(e) => busca.setTermo(e.target.value)} placeholder="Procurar no registro" aria-label="Procurar no registro" />
              </div>
              <div className="pt-grade-rolagem">
                <table className="pt-grade">
                  <thead>
                    <tr>
                      <th scope="col" className="pt-col-quando">
                        Quando
                      </th>
                      <th scope="col">Quem</th>
                      <th scope="col">O que</th>
                      <th scope="col">Detalhe</th>
                    </tr>
                  </thead>
                  <tbody>
                    <AnimatePresence initial={false}>
                      {linhas.map(({ a, i, detalhe }) => (
                        <motion.tr key={i} layout="position" initial={{ opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0, transition: { duration: 0.1 } }} transition={{ duration: 0.18 }}>
                          <td className="pt-col-quando pt-mudo pt-sem-quebra" title={new Date(a.quando * 1000).toLocaleString('pt-BR')}>
                            {quando(a.quando)}
                          </td>
                          <td>
                            <span className="pt-aluno">
                              <Pessoa nome={a.nome} tamanho={22} />
                              <span>{a.nome}</span>
                            </span>
                          </td>
                          <td className="pt-sem-quebra">{nomeDaAcao(a.acao)}</td>
                          <td className="pt-texto-longo pt-mudo">{detalhe}</td>
                        </motion.tr>
                      ))}
                    </AnimatePresence>
                  </tbody>
                </table>
                {!linhas.length && (
                  <p className="pt-vazio-curto">
                    Nada neste filtro.{' '}
                    <Link
                      aoClicar={() => {
                        setTipo('tudo');
                        busca.setTermo('');
                      }}
                    >
                      Mostrar tudo
                    </Link>
                  </p>
                )}
              </div>
            </>
          ))}
      </Situacao>
    </div>
  );
}
