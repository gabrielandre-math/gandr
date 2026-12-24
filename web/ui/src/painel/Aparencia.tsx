// Aparência da turma, em Configurações: a logo da escola ou da faculdade (com
// a versão para o tema escuro), a capa (da galeria ou uma imagem) e a cor de
// destaque sugerida a partir da logo. A prévia ao lado mostra o menu do
// professor, a tela de entrada e a área do aluno, no claro e no escuro, antes
// de qualquer aluno ver.
import { useState } from 'react';
import { AnimatePresence, motion } from 'motion/react';
import { Check } from 'lucide-react';
import { conta, type DetalhesDaTurma } from '../turmas/api';
import { CapaDaTurma, COR_PADRAO, DesenhoDaGaleria, estiloDaCor, GALERIA, LogoDaTurma, type Aparencia } from '../turmas/Capa';
import { EnviarImagem } from '../turmas/EnviarImagem';
import { contraste, deHex, legivel, luminancia } from '../turmas/imagens';
import { Botao, Chave, Segmento, useAvisos } from '../componentes/ui';

const SEM: Aparencia = { logo: null, logo_escuro: null, logo_de: null, capa: null, capa_imagem: null, capa_y: 0.5, cor: null, fotos_colegas: false };

export function AparenciaDaTurma({ t, mudou }: { t: DetalhesDaTurma; mudou: () => void }) {
  const [ap, setAp] = useState<Aparencia>(t.aparencia ?? SEM);
  const [sugerida, setSugerida] = useState<string | null>(null);
  const [tema, setTema] = useState<'claro' | 'escuro'>(document.documentElement.dataset.tema === 'escuro' ? 'escuro' : 'claro');
  const avisar = useAvisos();
  const rota = (r: string) => `turmas/${encodeURIComponent(t.id)}/${r}`;
  const aplicar = (r: { aparencia: Aparencia }) => {
    setAp(r.aparencia);
    mudou();
  };
  const enviar = async (uso: 'logo' | 'logo_escuro' | 'capa', dados: string) => aplicar(await conta<{ aparencia: Aparencia }>('POST', rota('imagem'), { uso, dados }));
  const apagar = async (uso: 'logo' | 'logo_escuro' | 'capa', texto: string) => {
    aplicar(await conta<{ aparencia: Aparencia }>('POST', rota('imagem/apagar'), { uso }));
    avisar({ texto });
  };
  const aparencia = async (mudar: Partial<{ galeria: string | null; cor: string | null; capa_y: number }>, texto?: string) => {
    const antes = ap;
    const corpo = { galeria: ap.capa?.tipo === 'galeria' ? ap.capa.galeria : null, cor: ap.cor, capa_y: ap.capa_y, ...mudar };
    try {
      aplicar(await conta<{ aparencia: Aparencia }>('POST', rota('aparencia'), corpo));
      if (texto)
        avisar({
          tipo: 'certo',
          texto,
          desfazer: () =>
            void conta<{ aparencia: Aparencia }>('POST', rota('aparencia'), { galeria: antes.capa?.tipo === 'galeria' ? antes.capa.galeria : null, cor: antes.cor, capa_y: antes.capa_y }).then(aplicar),
        });
    } catch (e) {
      avisar({ tipo: 'erro', texto: (e as Error).message });
    }
  };
  const cor = ap.cor ?? COR_PADRAO;
  const contrasteDaCor = contraste(luminancia(...deHex(cor)), luminancia(255, 254, 251));

  return (
    <section className="ap">
      <div className="ap-campos">
        <h2 className="ms-h2">Aparência</h2>
        <p className="ms-sub">A logo, a capa e a cor aparecem para os alunos na entrada da turma, na lista de turmas e na área do aluno. As cores de situação (erro, nota cheia, avaliar) não mudam.</p>

        <div className="ap-bloco">
          <div className="ap-bloco-topo">
            <strong>Logo da escola ou da faculdade</strong>
            {ap.logo_de === 'instituicao' && <span className="ms-mudo">vem da instituição; a da turma vale no lugar</span>}
          </div>
          <EnviarImagem
            formato="logo"
            rotulo={ap.logo ? 'Trocar a logo' : 'Enviar a logo'}
            enviar={async (e) => {
              await enviar('logo', e.dados);
              avisar({ tipo: 'certo', texto: 'Logo salva' });
              if (e.cor && e.cor !== ap.cor) setSugerida(e.cor);
            }}
          >
            {ap.logo && (
              <div className="ap-logo-atual">
                <div className="env-logo-claro">
                  <img src={ap.logo} alt="Logo atual no tema claro" />
                </div>
                <div className="env-logo-escuro">
                  <img src={ap.logo_escuro ?? ap.logo} alt="Logo atual no tema escuro" />
                </div>
              </div>
            )}
          </EnviarImagem>
          {ap.logo && (
            <div className="ap-linha">
              <EnviarImagem formato="logo" rotulo={ap.logo_escuro ? 'Trocar a versão do escuro' : 'Enviar versão para o escuro'} enviar={async (e) => {
                await enviar('logo_escuro', e.dados);
                avisar({ tipo: 'certo', texto: 'Logo do tema escuro salva' });
              }} />
              {ap.logo_escuro && (
                <button type="button" className="ms-link" onClick={() => void apagar('logo_escuro', 'O tema escuro volta a usar a logo principal')}>
                  Tirar a versão do escuro
                </button>
              )}
              {ap.logo_de === 'turma' && (
                <button type="button" className="ms-link ms-link-perigo" onClick={() => void apagar('logo', 'Logo removida')}>
                  Tirar a logo
                </button>
              )}
            </div>
          )}
        </div>

        <AnimatePresence>
          {sugerida && (
            <motion.div className="ap-sugestao" initial={{ opacity: 0, y: -6 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0, height: 0 }}>
              <span className="ap-amostra" style={{ background: sugerida }} />
              <span>
                <b>Usar a cor da logo?</b> <span className="ms-mudo">{sugerida}, já escurecida para ler bem sobre o fundo claro</span>
              </span>
              <Botao
                tamanho="p"
                variante="primario"
                onClick={() => {
                  void aparencia({ cor: sugerida }, 'Cor da turma trocada');
                  setSugerida(null);
                }}
              >
                Usar
              </Botao>
              <Botao tamanho="p" variante="fantasma" onClick={() => setSugerida(null)}>
                Agora não
              </Botao>
            </motion.div>
          )}
        </AnimatePresence>

        <div className="ap-bloco">
          <div className="ap-bloco-topo">
            <strong>Cor de destaque</strong>
            <span className="ms-mudo">contraste {contrasteDaCor.toLocaleString('pt-BR', { maximumFractionDigits: 1 })} com o fundo claro</span>
          </div>
          <div className="ap-cores">
            {['#1f9e66', '#2563c9', '#6d3fc0', '#b5532c', '#0e7c86', '#b4245a', '#46505c'].map((c) => (
              <button key={c} type="button" className={`ap-cor ${cor === c ? 'sel' : ''}`} style={{ background: c }} aria-label={`Cor ${c}`} aria-pressed={cor === c} onClick={() => void aparencia({ cor: c }, 'Cor da turma trocada')}>
                {cor === c && <Check size={14} strokeWidth={3} />}
              </button>
            ))}
            <label className="ap-cor ap-cor-livre" title="Outra cor">
              <input type="color" value={cor} onChange={(e) => void aparencia({ cor: legivel(e.target.value) })} aria-label="Outra cor" />
            </label>
          </div>
        </div>

        <div className="ap-bloco">
          <div className="ap-bloco-topo">
            <strong>Capa</strong>
            <span className="ms-mudo">desenhos feitos de estruturas de verdade, na cor da turma</span>
          </div>
          <div className="ap-galeria">
            {GALERIA.map((g) => {
              const sel = ap.capa?.tipo === 'galeria' && ap.capa.galeria === g.id;
              return (
                <button key={g.id} type="button" className={`ap-capa ${sel ? 'sel' : ''}`} style={estiloDaCor(cor)} onClick={() => void aparencia({ galeria: g.id }, `Capa: ${g.nome.toLowerCase()}`)} aria-pressed={sel}>
                  <span className="capa com-galeria" style={estiloDaCor(cor)}>
                    <DesenhoDaGaleria id={g.id} />
                  </span>
                  <span className="ap-capa-nome">{g.nome}</span>
                  {sel && (
                    <motion.span layoutId="ap-capa-sel" className="ap-capa-marca">
                      <Check size={12} strokeWidth={3} />
                    </motion.span>
                  )}
                </button>
              );
            })}
          </div>
          <EnviarImagem
            formato="capa"
            rotulo={ap.capa_imagem ? 'Trocar a imagem da capa' : 'Usar uma imagem minha'}
            enviar={async (e) => {
              await enviar('capa', e.dados);
              if (e.y !== undefined) await aparencia({ galeria: null, capa_y: e.y });
              avisar({ tipo: 'certo', texto: 'Capa salva' });
            }}
          />
          {ap.capa_imagem && ap.capa?.tipo === 'galeria' && (
            <button type="button" className="ms-link" onClick={() => void aparencia({ galeria: null }, 'A capa voltou a ser a sua imagem')}>
              Voltar para a minha imagem
            </button>
          )}
        </div>

        <div className="ap-bloco">
          <Chave
            ligada={ap.fotos_colegas}
            aoMudar={async (v) => {
              try {
                aplicar(await conta<{ aparencia: Aparencia }>('POST', rota('fotos-colegas'), { ligada: v }));
                avisar({ tipo: 'certo', texto: v ? 'Os colegas veem a foto de quem quiser mostrar' : 'Só você vê as fotos dos alunos' });
              } catch (e) {
                avisar({ tipo: 'erro', texto: (e as Error).message });
              }
            }}
            nota="Desligado, só os professores da turma veem as fotos. Ligado, cada aluno ainda escolhe se mostra a sua. Em turma com menores de idade, deixe desligado."
          >
            Colegas podem ver as fotos
          </Chave>
        </div>
      </div>

      <aside className="ap-previa" data-tema={tema}>
        <div className="ap-previa-topo">
          <strong>Prévia</strong>
          <Segmento rotulo="Tema da prévia" tamanho="p" valor={tema} aoMudar={setTema} opcoes={[{ valor: 'claro', rotulo: 'Claro' }, { valor: 'escuro', rotulo: 'Escuro' }]} />
        </div>
        <motion.div key={`${tema}-${ap.cor}-${ap.capa?.tipo}`} className="ap-previa-corpo" initial={{ opacity: 0.4 }} animate={{ opacity: 1 }} transition={{ duration: 0.25 }}>
          <span className="ap-previa-rotulo">Entrada da turma, pelo código</span>
          <div className="ap-entrada">
            <CapaDaTurma aparencia={ap} altura={110} />
            <div className="ap-entrada-corpo">
              <LogoDaTurma aparencia={ap} altura={26} />
              <strong>{t.titulo}</strong>
              <span className="ms-mudo">{[t.disciplina, t.periodo].filter(Boolean).join(', ')}</span>
              <span className="ap-botao-falso" style={{ background: cor }}>
                Entrar na turma
              </span>
            </div>
          </div>
          <span className="ap-previa-rotulo">Lista de turmas do aluno</span>
          <div className="ap-cartao">
            <CapaDaTurma aparencia={ap} altura={64} />
            <div className="ap-cartao-corpo">
              <strong>{t.titulo}</strong>
              <span className="ms-mudo">2 atividades abertas</span>
            </div>
          </div>
          <span className="ap-previa-rotulo">Menu do professor</span>
          <div className="ap-menu">
            <LogoDaTurma aparencia={ap} altura={22} />
            <span className="ap-menu-turma">{t.titulo}</span>
          </div>
        </motion.div>
      </aside>
    </section>
  );
}
