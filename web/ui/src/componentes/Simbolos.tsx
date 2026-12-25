// Ir para símbolo: a estrutura do arquivo aberto (Ctrl+F12) e os símbolos de
// todo o projeto (Shift duas vezes), como no Rider. As listas vêm do servidor
// de linguagem (documentSymbol e workspace/symbol).
import { MascoteAqui } from '../explicar/mascotes/Aqui';
import { Command } from 'cmdk';
import * as D from '@radix-ui/react-dialog';
import { Search } from 'lucide-react';
import { useEffect, useState } from 'react';
import { teclaCtrl } from '../util';
import { useEstado, definir } from '../estado';
import * as c from '../controle';
import type { IntervaloLsp } from '../editor/editor';

/** O tipo do símbolo pelo número do protocolo (SymbolKind). */
const ESPECIE: Record<number, { nome: string; classe: string }> = {
  2: { nome: 'módulo', classe: 'mod' },
  5: { nome: 'classe', classe: 'cls' },
  6: { nome: 'método', classe: 'met' },
  7: { nome: 'propriedade', classe: 'cam' },
  8: { nome: 'campo', classe: 'cam' },
  9: { nome: 'construtor', classe: 'met' },
  10: { nome: 'enumeração', classe: 'enum' },
  11: { nome: 'interface', classe: 'itf' },
  12: { nome: 'função', classe: 'fun' },
  13: { nome: 'variável', classe: 'var' },
  14: { nome: 'constante', classe: 'const' },
  22: { nome: 'valor', classe: 'mem' },
  23: { nome: 'registro', classe: 'reg' },
};

interface Simbolo {
  id: string;
  nome: string;
  especie: number;
  dono: string;
  detalhe: string;
  arquivo: string;
  trecho: IntervaloLsp;
  nivel: number;
}

/** A árvore do documentSymbol em linhas, com o nível de cada uma. */
function achatar(lista: any[], arquivo: string, dono = '', nivel = 0, saida: Simbolo[] = []): Simbolo[] {
  for (const s of lista) {
    if (!s?.name) continue;
    const trecho = s.selectionRange ?? s.range ?? s.location?.range;
    if (!trecho) continue;
    saida.push({ id: String(saida.length), nome: s.name, especie: s.kind, dono, detalhe: s.detail || '', arquivo, trecho, nivel });
    if (Array.isArray(s.children)) achatar(s.children, arquivo, s.name, nivel + 1, saida);
  }
  return saida;
}

/** O nome do arquivo do projeto que a uri aponta (o servidor do navegador usa o nome). */
function arquivoDaUri(uri: string, arquivos: string[]): string {
  if (arquivos.includes(uri)) return uri;
  const sem = decodeURIComponent(uri.replace(/^file:\/\//, ''));
  return arquivos.find((a) => sem === a || sem.endsWith(`/${a}`)) || sem.replace(/^\/+/, '');
}

/** Começo do nome primeiro, depois as iniciais (cC para contaCorrente), depois o resto. */
function nota(nome: string, busca: string) {
  if (!busca) return 0;
  const n = nome.toLowerCase();
  const b = busca.toLowerCase();
  if (n === b) return 0;
  if (n.startsWith(b)) return 1;
  const iniciais = (nome[0] + nome.slice(1).replace(/[^A-Z_]/g, '')).toLowerCase();
  if (iniciais.startsWith(b)) return 2;
  if (n.includes(b)) return 3;
  return 4;
}

export function Simbolos() {
  const modo = useEstado((s) => s.simbolos);
  const ativo = useEstado((s) => s.ativo);
  const arquivos = useEstado((s) => s.arquivos);
  const [busca, setBusca] = useState('');
  const [lista, setLista] = useState<Simbolo[]>([]);
  const [carregando, setCarregando] = useState(false);
  const fechar = () => definir({ simbolos: null });

  useEffect(() => {
    if (!modo) return;
    setBusca('');
    setLista([]);
  }, [modo]);

  useEffect(() => {
    if (modo !== 'arquivo') return;
    let vivo = true;
    setCarregando(true);
    void c.consultarLsp('textDocument/documentSymbol', {}).then((r) => {
      if (!vivo) return;
      setLista(Array.isArray(r) ? achatar(r, ativo) : []);
      setCarregando(false);
    });
    return () => {
      vivo = false;
    };
  }, [modo, ativo]);

  useEffect(() => {
    if (modo !== 'projeto') return;
    let vivo = true;
    setCarregando(true);
    const t = setTimeout(() => {
      void c.consultarLsp('workspace/symbol', { query: busca.trim() }).then((r) => {
        if (!vivo) return;
        const v: Simbolo[] = (Array.isArray(r) ? r : []).flatMap((s: any, i: number) =>
          s?.location?.range
            ? [{ id: String(i), nome: s.name, especie: s.kind, dono: s.containerName || '', detalhe: '', arquivo: arquivoDaUri(String(s.location.uri || ''), arquivos), trecho: s.location.range, nivel: 0 }]
            : [],
        );
        const b = busca.trim();
        v.sort((x, y) => nota(x.nome, b) - nota(y.nome, b) || Number(x.arquivo !== ativo) - Number(y.arquivo !== ativo) || x.nome.length - y.nome.length || x.nome.localeCompare(y.nome));
        setLista(v);
        setCarregando(false);
      });
    }, busca ? 70 : 0);
    return () => {
      vivo = false;
      clearTimeout(t);
    };
  }, [modo, busca, arquivos, ativo]);

  const ir = (s: Simbolo) => {
    fechar();
    setTimeout(() => c.irParaTrecho(s.arquivo, s.trecho), 0);
  };

  const titulo = modo === 'projeto' ? 'Ir para símbolo do projeto' : `Estrutura de ${ativo}`;
  const vazio = carregando ? 'Procurando…' : modo === 'projeto' && !busca ? 'Nenhum símbolo no projeto.' : 'Nada encontrado.';

  return (
    <D.Root open={!!modo} onOpenChange={(v) => !v && fechar()}>
      <D.Portal>
        <D.Overlay className="fundo-janela fundo-paleta" />
        <D.Content className="paleta paleta-simbolos" aria-label={titulo}>
          <D.Title className="so-leitor">{titulo}</D.Title>
          <D.Description className="so-leitor">
            {modo === 'projeto' ? 'Digite parte do nome ou as iniciais de uma função, classe, método ou variável do projeto.' : 'As funções, classes, campos e métodos do arquivo aberto.'}
          </D.Description>
          <Command label={titulo} loop shouldFilter={modo === 'arquivo'}>
            <div className="paleta-busca">
              <Search size={16} aria-hidden />
              <Command.Input
                value={busca}
                onValueChange={setBusca}
                placeholder={modo === 'projeto' ? 'Símbolo do projeto (aceita iniciais: cC encontra contaCorrente)' : 'Símbolo deste arquivo'}
                autoFocus
              />
              <kbd>Esc</kbd>
            </div>
            <div className="simbolos-modos" role="tablist" aria-label="Onde procurar">
              <button type="button" role="tab" aria-selected={modo === 'arquivo'} onClick={() => definir({ simbolos: 'arquivo' })}>
                Este arquivo <kbd>{teclaCtrl} F12</kbd>
              </button>
              <button type="button" role="tab" aria-selected={modo === 'projeto'} onClick={() => definir({ simbolos: 'projeto' })}>
                Projeto <kbd>Shift Shift</kbd>
              </button>
            </div>
            <Command.List className="paleta-lista">
              <Command.Empty className="paleta-vazio">{!carregando && <MascoteAqui lado={76} gesto="confuso" />}{vazio}</Command.Empty>
              {lista.map((s) => {
                const e = ESPECIE[s.especie] || { nome: 'símbolo', classe: 'var' };
                return (
                  <Command.Item key={s.id} value={`${s.nome} ${s.dono} ${s.id.replace(/\D/g, '')}`} onSelect={() => ir(s)} className="paleta-item simbolo-item">
                    <span className="simbolo-nome" style={{ paddingLeft: s.nivel * 14 }}>
                      <code className={`simbolo-${e.classe}`}>{s.nome}</code>
                      {s.detalhe && <span className="simbolo-detalhe">{s.detalhe}</span>}
                    </span>
                    <span className="simbolo-onde">
                      <span>{e.nome}{s.dono && modo === 'projeto' ? ` em ${s.dono}` : ''}</span>
                      <span className="simbolo-linha">{modo === 'projeto' ? `${s.arquivo}:${s.trecho.start.line + 1}` : `linha ${s.trecho.start.line + 1}`}</span>
                    </span>
                  </Command.Item>
                );
              })}
            </Command.List>
          </Command>
        </D.Content>
      </D.Portal>
    </D.Root>
  );
}
