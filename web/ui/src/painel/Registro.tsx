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

function nomeDaAcao(acao: string) {
  return NOMES.find(([r]) => r.test(acao))?.[1] ?? acao;
}

export function AbaRegistro() {
  const r = useDados(() => api<{ acoes: Acao[] }>('GET', 'registro'), []);
  const acoes = r.dados?.acoes ?? [];
  return (
    <Situacao carregando={r.carregando && !r.dados} erro={r.erro} vazio={!!r.dados && acoes.length === 0 && 'Nenhuma mudança registrada ainda. Publicar, editar, importar alunos e dar nota aparecem aqui.'}>
      <section className="pn-registro">
        <p className="pn-texto-2">As últimas {acoes.length} mudanças feitas pelos professores nesta turma. Senhas, códigos, links e listas de alunos ficam de fora.</p>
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
                  <td className="pn-registro-detalhe pn-texto-3">{a.detalhe}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </section>
    </Situacao>
  );
}
