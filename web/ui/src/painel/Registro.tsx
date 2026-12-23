// A aba Registro do painel: quem mudou o quê na turma, do mais novo para o
// mais antigo. O servidor guarda as últimas mudanças dos professores, sem
// senhas, códigos, links nem listas de alunos.
import { api } from './api';
import { quando, Situacao, useDados } from './comum';

interface Acao {
  quando: number;
  nome: string;
  acao: string;
  detalhe: string;
}

const NOMES: [RegExp, string][] = [
  [/^atividades$/, 'Publicou uma atividade'],
  [/^atividades\/\d+\/editar$/, 'Mudou uma atividade'],
  [/^atividades\/\d+\/apagar$/, 'Apagou uma atividade'],
  [/^dados$/, 'Mudou os dados da turma'],
  [/^codigo$/, 'Gerou outro código de entrada'],
  [/^codigo\/ativo$/, 'Ligou ou desligou o código de entrada'],
  [/^convite-professor$/, 'Convidou um professor'],
  [/^alunos\/importar$/, 'Importou a lista de alunos'],
  [/^alunos\/remover$/, 'Tirou um aluno da turma'],
  [/^alunos\/matricula$/, 'Mudou uma matrícula'],
  [/^alunos\/senha$/, 'Gerou um link de senha nova'],
  [/^arquivar$/, 'Arquivou ou reabriu a turma'],
  [/^chave-app$/, 'Gerou uma chave do app'],
  [/^chave-app\/apagar$/, 'Apagou uma chave do app'],
  [/^nota$/, 'Deu uma nota à mão'],
  [/^dica$/, 'Mandou uma dica'],
  [/^exercicio\/salvar$/, 'Salvou um exercício'],
  [/^prova$/, 'Gravou uma prova'],
];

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
  const pessoa = (id: unknown) => r.pessoas?.[String(id).replace(/^conta:/, '')] ?? 'um aluno que saiu';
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
  else if (d.nota === null) partes.push('voltou para a nota do corretor');
  const texto = [d.motivo, d.texto].find((x) => typeof x === 'string' && x);
  return partes.join(', ') + (texto ? `${partes.length ? ': ' : ''}${texto}` : '');
}

function nomeDaAcao(acao: string) {
  return NOMES.find(([r]) => r.test(acao))?.[1] ?? acao;
}

export function AbaRegistro() {
  const r = useDados(() => api<Registro>('GET', 'registro'), []);
  const acoes = r.dados?.acoes ?? [];
  return (
    <Situacao carregando={r.carregando && !r.dados} erro={r.erro} vazio={!!r.dados && acoes.length === 0 && 'Nenhuma mudança registrada ainda. Publicar, editar, importar alunos e dar nota aparecem aqui.'}>
      <section className="pn-registro">
        <p className="pn-texto-2">{acoes.length === 1 ? 'A última mudança feita' : `As últimas ${acoes.length} mudanças feitas`} pelos professores nesta turma. Senhas, códigos, links e listas de alunos ficam de fora.</p>
        <div className="pn-tabela-rolagem">
          <table className="tm-tabela">
            <thead>
              <tr>
                <th>Quando</th>
                <th>Quem</th>
                <th>O que</th>
                <th>Detalhe</th>
              </tr>
            </thead>
            <tbody>
              {acoes.map((a, i) => (
                <tr key={i}>
                  <td className="pn-texto-2" title={new Date(a.quando * 1000).toLocaleString('pt-BR')}>
                    {quando(a.quando)}
                  </td>
                  <td>{a.nome}</td>
                  <td>{nomeDaAcao(a.acao)}</td>
                  <td className="pn-registro-detalhe pn-texto-2">{r.dados && textoDoDetalhe(a, r.dados)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </section>
    </Situacao>
  );
}
