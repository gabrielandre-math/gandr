//! Máquina virtual de pilha do Gandr.
//!
//! Executa o bytecode de `gandr_bytecode`. Chamadas entre funções Gandr não
//! usam a pilha do Rust (os quadros ficam num vetor), então recursão profunda
//! só para no limite configurado, com o erro E3020.

pub mod acelerador;
pub mod ambiente;
pub mod coletor;
pub mod desenho;
pub mod diario;
pub mod dispersao;
pub mod fina;
pub mod lista;
pub mod memoria;
pub mod monte;
pub mod nativo;
pub mod rapida;
pub use fina::Fina;
pub use gandr_bytecode::Txt;
pub use lista::Lista;
pub use nativo::ValorNativo;
pub mod desestruturar;
pub mod exatos;
pub mod extra;
pub mod fatia;
mod gerador;
pub mod grande;
pub mod modulos;
pub mod observar;
pub mod paralelo;
pub mod partes;
pub mod poo;
mod rapido;
pub mod rede;
mod registros;
pub mod relogio;
pub mod usos;
pub mod valor;
pub mod vigia;

pub use ambiente::{Arquivos, Isolado};
pub use coletor::Coleta;
use gandr_bytecode::rapido::{Ins, Rapido};
use gandr_bytecode::{Constante, Op, Proto, ESPALHADA};
use gandr_diagnosticos::{sem_acentos, Diagnostico, Quadro as QuadroDiag, Span};
pub use observar::{
    Alteracao, Apontado, Caixa, Contadores, Controle, DaCena, FuncaoVista, LetrasVistas, Letreiro,
    ListaDaVolta, Marcas, NativoVisto, NoAr, Nomeada, Numeracao, Observador, QuadroVisto, Reta,
    Retrato, TextoVisto, UsosVistos, Visto, Volta,
};
use std::cell::RefCell;
use std::collections::HashMap;
use std::io::{BufRead, Write};
use std::rc::Rc;
pub use valor::{
    arredondar, casas_fixas, exibir_real, formatar_numero, Celula, Chave, ClasseRt, Closure, Dic,
    Iterador, Memo, Objeto, Valor,
};

/// Erro durante a execução.
#[derive(Debug, Clone)]
pub struct ErroExec {
    pub codigo: &'static str,
    pub mensagem: String,
    pub span: Option<Span>,
    pub explicacao: Option<String>,
    pub sugestao: Option<String>,
    pub pilha: Vec<(String, Span)>,
    /// O objeto de erro, quando o erro foi lançado com `falhar` ou já virou objeto.
    pub valor: Option<Valor>,
}

impl ErroExec {
    pub fn novo(codigo: &'static str, mensagem: impl Into<String>) -> Self {
        ErroExec {
            codigo,
            mensagem: mensagem.into(),
            span: None,
            explicacao: None,
            sugestao: None,
            pilha: Vec::new(),
            valor: None,
        }
    }

    pub fn com_valor(mut self, v: Valor) -> Self {
        self.valor = Some(v);
        self
    }

    pub fn explicando(mut self, t: impl Into<String>) -> Self {
        self.explicacao = Some(t.into());
        self
    }

    pub fn sugerindo(mut self, t: impl Into<String>) -> Self {
        self.sugestao = Some(t.into());
        self
    }

    pub fn em(mut self, s: Span) -> Self {
        self.span = Some(s);
        self
    }

    pub fn para_diagnostico(&self) -> Diagnostico {
        let mut d = Diagnostico::erro(self.codigo, self.mensagem.clone());
        if let Some(s) = self.span {
            d = d.em(s, "o erro aconteceu aqui");
        }
        if let Some(e) = &self.explicacao {
            d = d.explicando(e.clone());
        }
        if let Some(s) = &self.sugestao {
            d = d.sugerindo(s.clone());
        }
        // Com um quadro só (o programa principal), a pilha não diz nada que o trecho já não diga.
        if self.pilha.len() > 1 {
            d.pilha = self
                .pilha
                .iter()
                .map(|(f, s)| QuadroDiag {
                    funcao: f.clone(),
                    span: *s,
                })
                .collect();
        }
        d
    }
}

pub type Resultado<T> = Result<T, ErroExec>;
pub type FnNativa = fn(&mut Vm, &[Valor]) -> Resultado<Valor>;

/// Onde o programa escreve e de onde lê.
pub trait Ambiente {
    fn escrever(&mut self, texto: &str);
    fn ler_linha(&mut self) -> Option<String>;
    /// Garante que tudo o que foi escrito apareceu (antes de mostrar um erro, por exemplo).
    fn descarregar(&mut self) {}
    /// Chamada a cada 1024 instruções: uma saída que junta o texto em lotes
    /// (o editor web) aproveita para mandar o que estiver parado há tempo.
    fn periodico(&mut self) {}
    /// Escreve na saída de erro (`sistema.escreverErro`).
    fn escrever_erro(&mut self, texto: &str) {
        self.descarregar();
        eprint!("{texto}");
    }
    /// `tarefa` e `paralelo para cada` podem usar threads? O terminal e o
    /// botão Executar do app liberam; nos testes, no depurador e no corretor
    /// tudo roda numa máquina.
    fn nucleos_permitidos(&self) -> bool {
        false
    }
    /// Há uma pessoa no terminal (para `pausar()` esperar o Enter)?
    fn interativo(&self) -> bool {
        false
    }
    /// Avisa que o `texto` que vai ser escrito em seguida (o desenho de
    /// `desenhar`) também existe como figura: `tipo` é o formato (`"svg"`) e
    /// `conteudo` monta a figura, só se a saída souber mostrá-la. O texto é
    /// escrito de qualquer jeito, então a saída em texto não muda; o editor
    /// web troca esse trecho da saída pela figura.
    fn figura(&mut self, _tipo: &str, _conteudo: &dyn Fn() -> String, _texto: &str) {}
    /// Espera `ms` milissegundos (`tempo.dormir`).
    fn dormir(&mut self, ms: u64) {
        relogio::dormir(ms);
    }
    /// Segundos desde 1970-01-01 (UTC): `tempo.agora`, `tempo.data`, `tempo.hora`.
    fn agora_segundos(&self) -> f64 {
        relogio::agora_segundos()
    }
    /// Semente inicial do sorteio (`aleatório`).
    fn semente(&mut self) -> u64 {
        relogio::semente()
    }
    /// Conteúdo de um arquivo (`arquivos.ler`, `arquivos.linhas`).
    fn ler_arquivo(&mut self, caminho: &str) -> Resultado<String> {
        if let Some(r) = ambiente::em_memoria(|d| d.ler_arquivo(&ambiente::limpo(caminho))) {
            return r;
        }
        if ambiente::caixa_fechada() {
            return Err(ambiente::erro_bloqueado("os arquivos"));
        }
        ambiente::ler_do_disco(caminho)
    }
    /// Grava (ou acrescenta ao fim de) um arquivo.
    fn gravar_arquivo(&mut self, caminho: &str, texto: &str, acrescentar: bool) -> Resultado<()> {
        if let Some(r) = ambiente::em_memoria(|d| {
            d.gravar_arquivo(&ambiente::limpo(caminho), texto, acrescentar)
        }) {
            return r;
        }
        if ambiente::caixa_fechada() {
            return Err(ambiente::erro_bloqueado("os arquivos"));
        }
        ambiente::gravar_no_disco(caminho, texto, acrescentar)
    }
    /// Bytes de um arquivo binário (imagens PNG e Netpbm binárias).
    fn ler_bytes(&mut self, caminho: &str) -> Resultado<Vec<u8>> {
        if let Some(r) = ambiente::em_memoria(|d| d.ler_bytes(&ambiente::limpo(caminho))) {
            return r;
        }
        if ambiente::caixa_fechada() {
            return Err(ambiente::erro_bloqueado("os arquivos"));
        }
        std::fs::read(caminho).map_err(|e| ambiente::erro_arquivo(caminho, &e))
    }
    /// Grava os bytes de um arquivo binário (substitui o conteúdo).
    fn gravar_bytes(&mut self, caminho: &str, bytes: &[u8]) -> Resultado<()> {
        if let Some(r) = ambiente::em_memoria(|d| d.gravar_bytes(&ambiente::limpo(caminho), bytes))
        {
            return r;
        }
        if ambiente::caixa_fechada() {
            return Err(ambiente::erro_bloqueado("os arquivos"));
        }
        std::fs::write(caminho, bytes).map_err(|e| ambiente::erro_arquivo(caminho, &e))
    }
    /// O arquivo existe?
    fn existe_arquivo(&mut self, caminho: &str) -> Resultado<bool> {
        if let Some(r) = ambiente::em_memoria(|d| d.existe_arquivo(&ambiente::limpo(caminho))) {
            return r;
        }
        if ambiente::caixa_fechada() {
            return Err(ambiente::erro_bloqueado("os arquivos"));
        }
        Ok(ambiente::existe_no_disco(caminho))
    }
    /// Apaga um arquivo.
    fn remover_arquivo(&mut self, caminho: &str) -> Resultado<()> {
        if let Some(r) = ambiente::em_memoria(|d| d.remover_arquivo(&ambiente::limpo(caminho))) {
            return r;
        }
        if ambiente::caixa_fechada() {
            return Err(ambiente::erro_bloqueado("os arquivos"));
        }
        ambiente::remover_do_disco(caminho)
    }
    /// Nomes das entradas de uma pasta, em ordem (`arquivos.listar`).
    fn listar_pasta(&mut self, pasta: &str) -> Resultado<Vec<String>> {
        if let Some(r) = ambiente::em_memoria(|d| d.listar_pasta(&ambiente::limpo(pasta))) {
            return r;
        }
        if ambiente::caixa_fechada() {
            return Err(ambiente::erro_bloqueado("os arquivos"));
        }
        ambiente::listar_no_disco(pasta)
    }
    /// Apaga um arquivo ou uma pasta vazia (`arquivos.apagar`).
    fn apagar_caminho(&mut self, caminho: &str) -> Resultado<()> {
        if let Some(r) = ambiente::em_memoria(|d| d.apagar_caminho(&ambiente::limpo(caminho))) {
            return r;
        }
        if ambiente::caixa_fechada() {
            return Err(ambiente::erro_bloqueado("os arquivos"));
        }
        ambiente::apagar_do_disco(caminho)
    }
    /// O caminho é uma pasta (`arquivos.éPasta`)?
    fn e_pasta(&mut self, caminho: &str) -> Resultado<bool> {
        if let Some(r) = ambiente::em_memoria(|d| d.e_pasta(&ambiente::limpo(caminho))) {
            return r;
        }
        if ambiente::caixa_fechada() {
            return Err(ambiente::erro_bloqueado("os arquivos"));
        }
        Ok(std::path::Path::new(caminho).is_dir())
    }
    /// O caminho é um arquivo comum (`arquivos.éArquivo`)?
    fn e_arquivo(&mut self, caminho: &str) -> Resultado<bool> {
        if let Some(r) = ambiente::em_memoria(|d| d.e_arquivo(&ambiente::limpo(caminho))) {
            return r;
        }
        if ambiente::caixa_fechada() {
            return Err(ambiente::erro_bloqueado("os arquivos"));
        }
        Ok(std::path::Path::new(caminho).is_file())
    }
    /// Cria a pasta e as que faltarem no caminho (`arquivos.criarPasta`).
    fn criar_pasta(&mut self, caminho: &str) -> Resultado<()> {
        if let Some(r) = ambiente::em_memoria(|d| d.criar_pasta(&ambiente::limpo(caminho))) {
            return r;
        }
        if ambiente::caixa_fechada() {
            return Err(ambiente::erro_bloqueado("os arquivos"));
        }
        std::fs::create_dir_all(caminho).map_err(|e| ambiente::erro_arquivo(caminho, &e))
    }
    /// Tamanho do arquivo em bytes (`arquivos.tamanho`).
    fn tamanho_arquivo(&mut self, caminho: &str) -> Resultado<u64> {
        if let Some(r) = ambiente::em_memoria(|d| d.tamanho_arquivo(&ambiente::limpo(caminho))) {
            return r;
        }
        if ambiente::caixa_fechada() {
            return Err(ambiente::erro_bloqueado("os arquivos"));
        }
        std::fs::metadata(caminho)
            .map(|m| m.len())
            .map_err(|e| ambiente::erro_arquivo(caminho, &e))
    }
    /// Copia um arquivo (`arquivos.copiar`).
    fn copiar_arquivo(&mut self, de: &str, para: &str) -> Resultado<()> {
        if let Some(r) =
            ambiente::em_memoria(|d| d.copiar_arquivo(&ambiente::limpo(de), &ambiente::limpo(para)))
        {
            return r;
        }
        if ambiente::caixa_fechada() {
            return Err(ambiente::erro_bloqueado("os arquivos"));
        }
        std::fs::copy(de, para)
            .map(|_| ())
            .map_err(|e| ambiente::erro_arquivo(de, &e))
    }
    /// Move ou renomeia (`arquivos.mover`).
    fn mover_arquivo(&mut self, de: &str, para: &str) -> Resultado<()> {
        if let Some(r) =
            ambiente::em_memoria(|d| d.mover_arquivo(&ambiente::limpo(de), &ambiente::limpo(para)))
        {
            return r;
        }
        if ambiente::caixa_fechada() {
            return Err(ambiente::erro_bloqueado("os arquivos"));
        }
        std::fs::rename(de, para).map_err(|e| ambiente::erro_arquivo(de, &e))
    }
    /// Pasta de onde o programa roda (`arquivos.pastaAtual`, `arquivos.absoluto`).
    fn pasta_atual(&mut self) -> Resultado<String> {
        if let Some(r) = ambiente::em_memoria(|d| d.pasta_atual()) {
            return r;
        }
        if ambiente::caixa_fechada() {
            return Err(ambiente::erro_bloqueado("os arquivos"));
        }
        std::env::current_dir()
            .map(|p| p.to_string_lossy().into_owned())
            .map_err(|e| ambiente::erro_arquivo(".", &e))
    }
    /// Roda um programa externo e devolve (código, saída, erro) (`sistema.executar`).
    fn executar_processo(
        &mut self,
        programa: &str,
        args: &[String],
    ) -> Resultado<(i64, String, String)> {
        if ambiente::caixa_fechada() {
            return Err(ambiente::erro_bloqueado("outros programas"));
        }
        ambiente::executar_no_sistema(programa, args)
    }
    /// Variável do sistema operacional (`sistema.variável`).
    fn variavel(&self, nome: &str) -> Option<String> {
        if ambiente::caixa_fechada() {
            return None;
        }
        std::env::var(nome).ok()
    }
    /// Todas as variáveis do sistema, em ordem (`sistema.variáveis`).
    fn variaveis(&self) -> Vec<(String, String)> {
        // no navegador (wasm32) não há variáveis de ambiente, e a biblioteca
        // do Rust para lá não sabe listá-las
        if cfg!(target_arch = "wasm32") || ambiente::caixa_fechada() {
            return Vec::new();
        }
        let mut vs: Vec<(String, String)> = std::env::vars().collect();
        vs.sort();
        vs
    }
    /// O programa pode usar a rede? O módulo `rede` pergunta aqui antes de
    /// cada conexão (e antes de chamar o `curl` para HTTPS); o corretor, os
    /// testes e o editor web recusam. No WebAssembly (o editor web) não há
    /// rede de sistema, então a resposta padrão lá é não.
    fn rede_permitida(&self) -> bool {
        cfg!(not(target_arch = "wasm32")) && !ambiente::caixa_fechada()
    }
    /// O ambiente deixa o programa carregar bibliotecas nativas (`externo`)?
    /// O ambiente isolado (corretor, testes, editor web) recusa sempre.
    fn ffi_permitida(&self) -> bool {
        cfg!(not(target_arch = "wasm32")) && !ambiente::caixa_fechada()
    }
    /// Conecta a `host:porta` (`rede.conectar` e o cliente HTTP).
    fn conectar_tcp(
        &mut self,
        host: &str,
        porta: u16,
        tempo_ms: Option<u64>,
    ) -> Resultado<Box<dyn rede::ConexaoTcp>> {
        if !self.rede_permitida() {
            return Err(ambiente::erro_bloqueado("a rede"));
        }
        rede::conectar_no_sistema(host, porta, tempo_ms)
    }
    /// Ouve uma porta (`rede.ouvir` e `rede.servirHttp`).
    fn ouvir_tcp(&mut self, endereco: &str, porta: u16) -> Resultado<Box<dyn rede::ServidorTcp>> {
        if !self.rede_permitida() {
            return Err(ambiente::erro_bloqueado("a rede"));
        }
        rede::ouvir_no_sistema(endereco, porta)
    }
    /// `n` bytes aleatórios seguros (módulo `cripto`).
    fn bytes_aleatorios(&mut self, n: usize) -> Vec<u8> {
        rede::bytes_do_sistema(n)
    }
}

/// Terminal de verdade.
pub struct Terminal {
    saida: std::io::BufWriter<std::io::Stdout>,
}

impl Default for Terminal {
    fn default() -> Self {
        Terminal {
            saida: std::io::BufWriter::new(std::io::stdout()),
        }
    }
}

impl Ambiente for Terminal {
    fn escrever(&mut self, texto: &str) {
        let _ = self.saida.write_all(texto.as_bytes());
    }

    fn descarregar(&mut self) {
        let _ = self.saida.flush();
    }

    fn nucleos_permitidos(&self) -> bool {
        true
    }

    fn interativo(&self) -> bool {
        use std::io::IsTerminal;
        std::io::stdin().is_terminal() && std::io::stdout().is_terminal()
    }

    fn ler_linha(&mut self) -> Option<String> {
        let _ = self.saida.flush();
        let mut s = String::new();
        match std::io::stdin().lock().read_line(&mut s) {
            Ok(0) | Err(_) => None,
            Ok(_) => Some(s.trim_end_matches(['\n', '\r']).to_string()),
        }
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        let _ = self.saida.flush();
    }
}

/// Ambiente em memória, para testes e para o editor web.
#[derive(Default)]
pub struct Captura {
    pub saida: Rc<RefCell<String>>,
    pub entrada: std::collections::VecDeque<String>,
    /// Com `Some`, as figuras (`desenhar`) são guardadas aqui, além do texto
    /// escrito na saída (o editor web as mostra no lugar desse texto).
    pub figuras: Option<Rc<RefCell<Vec<Figura>>>>,
}

/// Uma figura da saída: ocupa os bytes `posicao..posicao + tamanho` da
/// saída em texto, que trazem a mesma figura em texto.
#[derive(Debug, Clone, PartialEq)]
pub struct Figura {
    pub posicao: usize,
    pub tamanho: usize,
    /// Formato do conteúdo: `"svg"`.
    pub tipo: String,
    pub conteudo: String,
}

impl Captura {
    pub fn com_entrada(texto: &str) -> Self {
        Captura {
            saida: Rc::default(),
            entrada: texto.lines().map(String::from).collect(),
            figuras: None,
        }
    }
}

impl Ambiente for Captura {
    fn escrever(&mut self, texto: &str) {
        self.saida.borrow_mut().push_str(texto);
    }

    /// Sem terminal separado (testes e editor web), a saída de erro vai junto com a normal.
    fn escrever_erro(&mut self, texto: &str) {
        self.saida.borrow_mut().push_str(texto);
    }

    fn ler_linha(&mut self) -> Option<String> {
        self.entrada.pop_front()
    }

    fn figura(&mut self, tipo: &str, conteudo: &dyn Fn() -> String, texto: &str) {
        if let Some(figuras) = &self.figuras {
            figuras.borrow_mut().push(Figura {
                posicao: self.saida.borrow().len(),
                tamanho: texto.len(),
                tipo: tipo.to_string(),
                conteudo: conteudo(),
            });
        }
    }
}

#[derive(Clone, Copy)]
pub struct DefMetodo {
    pub receptor: u8,
    pub nome: &'static str,
    pub f: FnNativa,
}

struct Quadro {
    closure: Rc<Closure>,
    ip: usize,
    base: usize,
    /// Num construtor: o objeto que a chamada devolve.
    construcao: Option<Valor>,
}

/// Um `tente` ativo: para onde ir se acontecer um erro.
struct Tratador {
    quadro: usize,
    pilha: usize,
    ip: usize,
}

/// Código de receptor de métodos (mesma ordem de `gandr_semantica::Receptor`).
pub fn receptor_de(v: &Valor) -> Option<u8> {
    Some(match v {
        Valor::Texto(_) => 0,
        Valor::Caractere(_) => 1,
        Valor::Inteiro(_) => 2,
        Valor::Real(_) => 3,
        Valor::Vetor(_) => 4,
        Valor::Dicionario(_) => 5,
        Valor::Tupla(_) => 6,
        Valor::Intervalo(..) => 7,
        Valor::Extra(e) => match &**e {
            extra::Extra::Passo(_) => 7,
            _ => return None,
        },
        Valor::Conjunto(_) => 8,
        Valor::Nativo(n) => n.receptor(),
        _ => return None,
    })
}

pub struct Vm {
    pub pilha: Vec<Valor>,
    quadros: Vec<Quadro>,
    pub globais: Vec<Valor>,
    nativas: Vec<FnNativa>,
    pub nomes_nativas: Rc<[&'static str]>,
    metodos: Vec<DefMetodo>,
    metodos_por_nome: HashMap<(u8, String), usize>,
    pub ambiente: Box<dyn Ambiente>,
    /// Máximo de instruções executadas (None: sem limite).
    pub limite_passos: Option<u64>,
    /// Pedido de parada vindo de outra thread (o botão Parar do app de
    /// computador): conferido a cada 1024 instruções, junto com o coletor.
    pub parada: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    /// Instruções contadas para o limite (só contam enquanto há limite).
    pub passos: u64,
    pub limite_chamadas: usize,
    /// Estado do gerador de números aleatórios.
    pub aleatorio: u64,
    span_atual: Span,
    tratadores: Vec<Tratador>,
    /// Itens que `Op::Espalha` pôs na pilha, um por chamada `f(...lista)` em
    /// andamento: (altura da pilha antes dos itens, quantidade).
    espalhos: Vec<(usize, usize)>,
    /// Argumentos da linha de comando (para `sistema.argumentos`).
    pub argumentos: Vec<String>,
    /// O programa pode chamar funções de bibliotecas nativas (`externo`):
    /// só com `--permitir-ffi` ou no `pacote.toml`, e nunca num ambiente que
    /// recusa ([`Ambiente::ffi_permitida`]).
    pub permitir_ffi: bool,
    /// Quando a máquina foi criada (para `tempo.milissegundos`).
    pub inicio: relogio::Instante,
    embutidas: Vec<Rc<ClasseRt>>,
    /// Classe dos objetos que uma chamada de gerador devolve (criada no
    /// primeiro gerador).
    classe_gerador: Option<Rc<ClasseRt>>,
    /// Onde o gerador que acabou de `produzir` parou.
    pausa: Option<gerador::Pausa>,
    proximo_id: u64,
    /// Erros da máquina que viraram objetos (para `relançar` mostrar o erro original).
    erros_originais: Vec<(crate::monte::Gc, ErroExec)>,
    /// Quem acompanha a execução passo a passo (rastreio, depurador, cobertura).
    pub observador: Option<Box<dyn Observador>>,
    /// Contadores de operações (para `medir` e o corretor).
    pub contadores: Contadores,
    /// Nome de cada global que o aluno declarou (para os retratos da memória).
    pub nomes_globais: Vec<Option<Txt>>,
    /// Máximo de bytes que o programa pode ocupar além do que já estava em uso
    /// quando a execução começou (None: sem limite). Erro E3023.
    pub limite_memoria: Option<usize>,
    /// Tempo máximo de parede da execução (None: sem limite). Erro E3024.
    pub limite_tempo: Option<std::time::Duration>,
    /// Quanto da pilha do Rust as chamadas de volta (funções da biblioteca
    /// que chamam funções do programa) podem usar antes do E3020.
    pub limite_pilha_rust: usize,
    /// Maior uso de memória visto pelos limites (bytes acima do início).
    pub pico_memoria: usize,
    /// Valores liberados pelo coletor de ciclos desde a criação da máquina.
    pub ciclos_liberados: u64,
    memoria_base: isize,
    inicio_limites: relogio::Instante,
    /// Esperas de `tempo.dormir` que o ambiente não esperou de verdade (o
    /// corretor só adianta o relógio): contam para o limite de tempo.
    dormido: std::time::Duration,
    /// Módulos que `importar("nome")` pode pedir, pela chave do carregador.
    pub modulos_dinamicos: HashMap<Txt, modulos::ModuloDinamico>,
    /// Destaques guardados por `destacar(estrutura, rótulo, valor)` para o
    /// próximo desenho da estrutura.
    pub destaques: Vec<(Valor, Txt, Valor)>,
    /// Valor de `contadores.passos` em que a próxima instrução precisa do
    /// caminho lento (coletor, limites, observador, limite de passos). Zero
    /// obriga a próxima instrução a passar por ele e a recalcular.
    proximo_evento: u64,
    /// O construtor da última classe construída (série da classe, nome
    /// procurado e o método), para `novo` num laço não procurar de novo.
    ultimo_construtor: Option<(u64, &'static str, Option<Valor>)>,
    /// Executa só o bytecode original, instrução por instrução, sem
    /// superinstruções nem caches inline: os testes comparam as duas formas
    /// para conferir que o código rápido dá exatamente o mesmo resultado.
    pub modo_referencia: bool,
    /// A conta da linha por partes, no passo a passo (veja [`partes`]).
    pub partes: Option<Rc<partes::Partes>>,
    /// As leituras e escritas nas estruturas, no passo a passo (veja [`usos`]).
    pub usos: Option<Rc<usos::Usos>>,
    /// O retrato leva os valores da biblioteca com o conteúdo (veja
    /// [`nativo::Vista`]) e as funções com o que elas guardam, para o passo a
    /// passo desenhar.
    pub vistas: bool,
    /// Os nomes das variáveis globais do programa: uma função guardada numa
    /// delas aparece no retrato.
    pub variaveis_globais: std::collections::HashSet<Txt>,
    /// Quanto `passos` (o contador do limite) anda por instrução no caminho
    /// rápido: 1 com limite de passos, 0 sem.
    incremento_passos: u64,
    /// Quem executa em código de máquina as funções e os laços quentes (veja
    /// [`acelerador`]); `None` deixa tudo no interpretador.
    pub acelerador: Option<Box<dyn acelerador::Acelerador>>,
    /// Os registradores dos blocos, guardados entre um uso e outro para
    /// não serem zerados a cada bloco.
    registradores: Option<Box<registros::Cache>>,
    /// Chamadas de uma função, ou voltas ao começo de um laço, antes de
    /// consultar o acelerador.
    pub limiar_acelerador: u32,
    /// Cria o acelerador das máquinas dos outros núcleos (`tarefa` e
    /// `paralelo para cada`); `None` deixa essas máquinas sem código nativo.
    pub fabrica_acelerador: Option<paralelo::FabricaAcelerador>,
    /// Estado de `tarefa` e `paralelo para cada` (criado no primeiro uso).
    paralelo: Option<Box<paralelo::Estado>>,
    /// Os objetos do programa (ver [`monte`]).
    pub monte: monte::Monte,
    /// Funções da biblioteca no meio da pilha do Rust (`chamar`): enquanto
    /// houver alguma, o monte não é varrido (elas seguram valores que o
    /// coletor não enxerga).
    pub(crate) aninhamento: u32,
}

thread_local! {
    /// Sinal de parada que as máquinas criadas nesta thread vão conferir.
    static PARADA: RefCell<Option<std::sync::Arc<std::sync::atomic::AtomicBool>>> =
        const { RefCell::new(None) };
}

/// Define o sinal de parada das próximas máquinas criadas nesta thread
/// (`None` tira). Quem segura o outro lado do `Arc` liga o sinal com
/// `store(true)` e a máquina para com E3022 em até 1024 instruções.
pub fn definir_parada(sinal: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>) {
    PARADA.with(|p| *p.borrow_mut() = sinal);
}

/// O sinal de parada definido nesta linha de execução.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn parada_da_linha() -> Option<std::sync::Arc<std::sync::atomic::AtomicBool>> {
    PARADA.with(|p| p.borrow().clone())
}

impl Vm {
    /// O sinal de parada desta máquina foi ligado?
    pub fn parada_pedida(&self) -> bool {
        self.parada
            .as_ref()
            .is_some_and(|p| p.load(std::sync::atomic::Ordering::Relaxed))
    }

    /// O erro de juntar dois textos que não cabem na memória livre. Também
    /// fica fora do laço da máquina, com o erro numa caixa.
    #[cold]
    #[inline(never)]
    fn texto_nao_cabe(&mut self, bytes: usize) -> Option<Box<ErroExec>> {
        self.reservar(bytes).err().map(Box::new)
    }

    /// Os limites configurados e o sinal de parada, conferidos a cada 1024
    /// instruções. Fica fora do laço da máquina para não aumentar o quadro
    /// dele na pilha, que se repete a cada chamada pela biblioteca.
    #[inline(never)]
    fn conferir_parada(&mut self) -> Option<Box<ErroExec>> {
        if self.limite_memoria.is_some() || self.limite_tempo.is_some() {
            if let Err(e) = self.vigiar_limites() {
                return Some(Box::new(e));
            }
        }
        self.motivo_da_parada().map(Box::new)
    }

    /// O erro que para o programa agora, se há um: a memória do computador
    /// (ou do navegador) está no fim, ou alguém pediu para parar.
    fn motivo_da_parada(&mut self) -> Option<ErroExec> {
        #[cfg(target_arch = "wasm32")]
        if vigia::acabou() {
            return Some(self.erro_sem_memoria());
        }
        if vigia::tomar_falta() {
            if self.memoria_usada() >= vigia::USO_MINIMO {
                return Some(self.erro_sem_memoria());
            }
            // outro programa encheu a memória: este segue
            if let Some(p) = &self.parada {
                p.store(false, std::sync::atomic::Ordering::Relaxed);
            }
            return None;
        }
        self.parada_pedida()
            .then(|| ErroExec::novo("E3022", "a execução foi interrompida"))
    }

    /// O programa usou a memória que havia, sem limite configurado.
    pub fn erro_sem_memoria(&self) -> ErroExec {
        let usada = mib(self.memoria_usada());
        let onde = if cfg!(target_arch = "wasm32") {
            format!("o programa usou toda a memória que o navegador deixa um programa usar (chegou a {usada}) e foi interrompido")
        } else {
            format!("o programa usou quase toda a memória do computador (chegou a {usada}) e foi interrompido antes de travar a máquina")
        };
        ErroExec::novo("E3023", onde)
            .explicando(EXPLICA_MEMORIA)
            .sugerindo(SUGERE_MEMORIA)
    }

    pub fn new(
        nativas: Vec<(&'static str, FnNativa)>,
        metodos: Vec<DefMetodo>,
        ambiente: Box<dyn Ambiente>,
    ) -> Self {
        let mut por_nome = HashMap::new();
        for (i, m) in metodos.iter().enumerate() {
            por_nome
                .entry((m.receptor, sem_acentos(m.nome)))
                .or_insert(i);
        }
        let mut ambiente = ambiente;
        let semente = ambiente.semente();
        Vm {
            pilha: Vec::with_capacity(1024),
            quadros: Vec::new(),
            globais: Vec::new(),
            nomes_nativas: nativas.iter().map(|n| n.0).collect(),
            nativas: nativas.into_iter().map(|n| n.1).collect(),
            metodos,
            metodos_por_nome: por_nome,
            ambiente,
            limite_passos: None,
            parada: PARADA.with(|p| p.borrow().clone()),
            passos: 0,
            limite_chamadas: 10_000,
            aleatorio: semente | 1,
            span_atual: Span::default(),
            tratadores: Vec::new(),
            espalhos: Vec::new(),
            argumentos: Vec::new(),
            permitir_ffi: false,
            inicio: relogio::Instante::now(),
            embutidas: Vec::new(),
            classe_gerador: None,
            pausa: None,
            proximo_id: 0,
            erros_originais: Vec::new(),
            observador: None,
            contadores: Contadores::default(),
            nomes_globais: Vec::new(),
            modulos_dinamicos: HashMap::new(),
            destaques: Vec::new(),
            limite_memoria: None,
            limite_tempo: None,
            limite_pilha_rust: memoria::orcamento_pilha(),
            pico_memoria: 0,
            ciclos_liberados: 0,
            memoria_base: memoria::bytes_em_uso(),
            inicio_limites: relogio::Instante::now(),
            dormido: std::time::Duration::ZERO,
            proximo_evento: 0,
            ultimo_construtor: None,
            modo_referencia: false,
            partes: None,
            usos: None,
            vistas: false,
            variaveis_globais: Default::default(),
            incremento_passos: 0,
            acelerador: None,
            registradores: None,
            limiar_acelerador: acelerador::LIMIAR_PADRAO,
            fabrica_acelerador: None,
            paralelo: None,
            monte: monte::Monte::default(),
            aninhamento: 0,
        }
    }

    /// Depois do caminho lento de uma instrução: até que valor de
    /// `contadores.passos` as instruções podem pular as conferências (o
    /// próximo múltiplo de 1024, quando o coletor e os limites de memória e
    /// tempo são conferidos, ou a instrução que passaria do limite de passos).
    /// Com observador, toda instrução passa pelo caminho lento.
    #[inline]
    fn recalcular_eventos(&mut self) {
        let n = self.contadores.passos;
        if self.observador.is_some() || self.modo_referencia {
            self.proximo_evento = 0;
            return;
        }
        let coletor = (n | 0x3FF) + 1;
        match self.limite_passos {
            Some(limite) => {
                self.incremento_passos = 1;
                let resta = limite.saturating_sub(self.passos);
                self.proximo_evento = coletor.min(n.saturating_add(resta).saturating_add(1));
            }
            None => {
                self.incremento_passos = 0;
                self.proximo_evento = coletor;
            }
        }
    }

    /// Uma função da biblioteca acabou de rodar: ela pode ter mudado o
    /// limite de passos, o contador dele ou o observador (o testador muda o
    /// limite a cada teste), então a próxima instrução recalcula.
    #[inline]
    /// Nome do método embutido que `CHAMA_METODO m` roda num receptor do
    /// tipo de código `receptor` (o de [`receptor_de`]), se existe.
    pub fn metodo_embutido(&self, receptor: u8, m: u32) -> Option<&'static str> {
        let d = self.metodos.get(m as usize)?;
        let i = if d.receptor == receptor {
            m as usize
        } else {
            *self
                .metodos_por_nome
                .get(&(receptor, sem_acentos(d.nome)))?
        };
        Some(self.metodos[i].nome)
    }

    fn invalidar_eventos(&mut self) {
        self.proximo_evento = 0;
    }

    /// Roda o coletor de ciclos agora (também roda sozinho quando a lista de
    /// candidatos passa do limite) e avisa o observador do que foi liberado.
    pub fn coletar_ciclos(&mut self) -> Coleta {
        self.coletar_ciclos_com(true)
    }

    /// Coleta os ciclos se a lista de candidatos passou do limite (para o
    /// acelerador, depois de um laço nativo que soltou muitos objetos).
    pub fn coletar_se_for_hora(&mut self) {
        if self.hora_de_coletar() {
            let olhando = self.observador.is_some();
            self.coletar_ciclos_com(olhando);
        }
    }

    /// Algum dos dois coletores tem trabalho: o dos objetos (só fora de
    /// funções da biblioteca) ou o dos ciclos de coleções.
    #[inline]
    fn hora_de_coletar(&self) -> bool {
        coletor::hora_de_coletar() || (self.aninhamento == 0 && self.monte.hora())
    }

    /// Marca o que as raízes da máquina alcançam e varre o resto do monte.
    fn coletar_objetos(&mut self, valores: bool) -> Coleta {
        let mut m = monte::Marcador::novo(&self.monte);
        self.marcar_raizes(&mut m);
        m.concluir();
        let vivos = self.monte.tamanho();
        let (n, lista) = self.monte.varrer(&m, valores);
        Coleta {
            examinados: vivos,
            liberados: n,
            valores: lista,
        }
    }

    /// Tudo o que a máquina segura fora do monte.
    fn marcar_raizes(&self, m: &mut monte::Marcador) {
        for v in self.pilha.iter().chain(self.globais.iter()) {
            m.valor(v);
        }
        for q in &self.quadros {
            m.valor(&Valor::Funcao(q.closure.clone()));
            if let Some(v) = &q.construcao {
                m.valor(v);
            }
        }
        for (o, e) in &self.erros_originais {
            m.valor(&Valor::Objeto(o.clone()));
            if let Some(v) = &e.valor {
                m.valor(v);
            }
        }
        for (a, _, b) in &self.destaques {
            m.valor(a);
            m.valor(b);
        }
        if let Some((_, _, Some(v))) = &self.ultimo_construtor {
            m.valor(v);
        }
        for c in self.embutidas.iter().chain(self.classe_gerador.iter()) {
            m.classe(c);
        }
        for d in self.modulos_dinamicos.values() {
            if let Some(v) = &d.valor {
                m.valor(v);
            }
        }
        if let Some(p) = &self.pausa {
            m.valor(&Valor::Funcao(p.closure.clone()));
            for v in &p.pilha {
                m.valor(v);
            }
        }
        if let Some(p) = &self.paralelo {
            for t in p.pendentes() {
                m.valor(&Valor::Nativo(t.clone()));
            }
        }
        if let Some(o) = &self.observador {
            for v in o.valores() {
                m.valor(&v);
            }
        }
        if let Some(u) = &self.usos {
            for v in u.valores() {
                m.valor(&v);
            }
        }
        monte::marcar_extras(m);
    }

    /// A coleta da hora certa: os nomes dos liberados só com alguém olhando.
    fn coletar_ciclos_com(&mut self, valores: bool) -> Coleta {
        let objetos = (self.aninhamento == 0).then(|| self.coletar_objetos(valores));
        let mut c = coletor::coletar(valores);
        if let Some(o) = objetos {
            c.examinados += o.examinados;
            c.liberados += o.liberados;
            c.valores.extend(o.valores);
        }
        self.ciclos_liberados += c.liberados as u64;
        if c.liberados > 0 {
            if let Some(mut obs) = self.observador.take() {
                obs.coleta(self, &c);
                self.observador = Some(obs);
            }
        }
        c
    }

    /// Começa a contar o tempo e a memória para os limites (a execução do
    /// programa principal chama sozinha; quem chama funções do programa
    /// depois, como o testador, pode chamar de novo).
    pub fn iniciar_limites(&mut self) {
        self.memoria_base = memoria::bytes_em_uso();
        self.inicio_limites = relogio::Instante::now();
        self.dormido = std::time::Duration::ZERO;
        self.pico_memoria = 0;
    }

    /// Tempo de parede desde `iniciar_limites`, contando as esperas de `tempo.dormir`.
    pub fn tempo_decorrido(&self) -> std::time::Duration {
        self.inicio_limites.elapsed() + self.dormido
    }

    /// Bytes em uso acima do que havia quando os limites começaram.
    pub fn memoria_usada(&self) -> usize {
        (memoria::bytes_em_uso() - self.memoria_base).max(0) as usize
    }

    /// Confere os limites de memória e de tempo.
    pub fn vigiar_limites(&mut self) -> Resultado<()> {
        if let Some(limite) = self.limite_memoria {
            let usada = self.memoria_usada();
            self.pico_memoria = self.pico_memoria.max(usada);
            if usada > limite {
                return Err(erro_memoria(limite, usada));
            }
        }
        if let Some(limite) = self.limite_tempo {
            if self.tempo_decorrido() > limite {
                return Err(erro_tempo(limite));
            }
        }
        Ok(())
    }

    /// Avisa que o programa vai reservar `bytes` de uma vez (um vetor grande,
    /// um texto repetido): recusa antes de alocar o que passa do limite de
    /// memória ou, sem limite, o que não cabe na memória livre.
    pub fn reservar(&mut self, bytes: usize) -> Resultado<()> {
        if let Some(limite) = self.limite_memoria {
            let depois = self.memoria_usada().saturating_add(bytes);
            if depois > limite {
                return Err(erro_memoria(limite, depois));
            }
        } else if !vigia::ha_espaco(bytes) {
            return Err(self.erro_sem_memoria());
        }
        Ok(())
    }

    /// `tempo.dormir(ms)`: espera pelo ambiente. Com limite de tempo, uma
    /// espera que passaria do limite para no limite com E3024 (sem esperar
    /// além dele).
    pub fn dormir(&mut self, ms: u64) -> Resultado<()> {
        let mut pedido = std::time::Duration::from_millis(ms);
        let mut estourou = None;
        if let Some(limite) = self.limite_tempo {
            let decorrido = self.tempo_decorrido();
            if decorrido + pedido > limite {
                pedido = limite.saturating_sub(decorrido);
                estourou = Some(limite);
            }
        }
        let antes = self.inicio_limites.elapsed();
        if self.parada.is_some() {
            // Com sinal de parada (o editor), dorme em fatias para o Parar
            // não esperar o fim de um `tempo.dormir` longo.
            let mut falta = pedido.as_millis() as u64;
            while falta > 0 {
                if self.parada_pedida() {
                    return Err(ErroExec::novo("E3022", "a execução foi interrompida"));
                }
                let fatia = falta.min(50);
                self.ambiente.dormir(fatia);
                falta -= fatia;
            }
        } else {
            self.ambiente.dormir(pedido.as_millis() as u64);
        }
        let passou = self.inicio_limites.elapsed().saturating_sub(antes);
        self.dormido += pedido.saturating_sub(passou);
        match estourou {
            Some(limite) => {
                self.dormido += std::time::Duration::from_millis(1);
                Err(erro_tempo(limite))
            }
            None => Ok(()),
        }
    }

    pub fn escrever(&mut self, t: &str) {
        self.ambiente.escrever(t);
    }

    pub fn exibir(&self, v: &Valor) -> String {
        v.exibir(&self.nomes_nativas)
    }

    /// Próximo número pseudoaleatório (xorshift64*).
    pub fn proximo_aleatorio(&mut self) -> u64 {
        let mut x = self.aleatorio;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.aleatorio = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Executa o programa principal.
    /// Executa o programa principal e devolve o valor que ele retornar
    /// (o REPL usa isso para mostrar o resultado de uma expressão).
    pub fn executar(&mut self, principal: Rc<Proto>, nglobais: usize) -> Resultado<Valor> {
        if self.globais.len() < nglobais {
            // As globais ainda não declaradas ficam ausentes para não aparecerem
            // no retrato da memória (`memória()`, rastreio, depurador).
            self.globais.resize(nglobais, Valor::Ausente);
        }
        self.criar_embutidas();
        self.pilha.clear();
        self.espalhos.clear();
        self.quadros.clear();
        self.tratadores.clear();
        self.iniciar_limites();
        let _marca = memoria::MarcaPilha::nova();
        let closure = Rc::new(Closure {
            proto: principal,
            capturas: Vec::new(),
        });
        self.pilha.push(Valor::Funcao(closure.clone()));
        let n = closure.proto.nlocais as usize;
        self.pilha.resize(1 + n, Valor::Nulo);
        self.quadros.push(Quadro {
            closure,
            ip: 0,
            base: 1,
            construcao: None,
        });
        let r = self.laco(0);
        self.quadros.clear();
        let v = self.pilha.pop().unwrap_or(Valor::Nulo);
        memoria::soltar_todos(std::mem::take(&mut self.pilha));
        // tarefas que ninguém aguardou terminam e escrevem antes do fim
        let t = self.concluir_tarefas();
        r.and(t).map(|_| v)
    }

    /// Chama uma função (usado pelas nativas de ordem superior).
    pub fn chamar(&mut self, f: &Valor, args: &[Valor]) -> Resultado<Valor> {
        // Com quadros na pilha, quem chama é uma função da biblioteca no
        // meio da execução, segurando valores que o coletor não vê: o monte
        // espera. Sem quadros, quem chama é o programa hospedeiro (testes,
        // medições), e a função e os argumentos ficam na pilha da máquina.
        let dentro = !self.quadros.is_empty();
        self.aninhamento += dentro as u32;
        let r = self.chamar_dentro(f, args);
        self.aninhamento -= dentro as u32;
        r
    }

    /// Como [`Vm::chamar`], mas o monte pode coletar durante a chamada:
    /// quem chama promete que todo valor do programa que segura fora da
    /// máquina está numa [`monte::Segura`] viva (a função, os argumentos, a
    /// coleção que percorre e os resultados juntados até aqui).
    pub fn chamar_livre(&mut self, f: &Valor, args: &[Valor]) -> Resultado<Valor> {
        // um ponto seguro a cada chamada: funções curtas (ou compiladas)
        // não chegam ao ponto seguro do interpretador
        if self.aninhamento == 0 && self.monte.hora() {
            let mut vs = Vec::with_capacity(args.len() + 1);
            vs.push(f.clone());
            vs.extend(args.iter().cloned());
            let _segura = monte::Segura::novo(vs);
            self.coletar_ciclos_com(false);
        }
        self.chamar_dentro(f, args)
    }

    fn chamar_dentro(&mut self, f: &Valor, args: &[Valor]) -> Resultado<Valor> {
        let _marca = memoria::MarcaPilha::nova();
        if memoria::pilha_usada() > self.limite_pilha_rust {
            return Err(self.erro_pilha_rust());
        }
        match f {
            Valor::Nativa(i) => {
                let g = self.nativas[*i as usize];
                // a função da biblioteca segura `args` fora da máquina
                self.aninhamento += 1;
                let r = g(self, args);
                self.aninhamento -= 1;
                self.invalidar_eventos();
                r
            }
            Valor::Funcao(c) => {
                // a mesma consulta de `Op::Chama`, sem pôr a função e os
                // argumentos na pilha quando o acelerador executa
                if self.acelerador.is_some() {
                    if let Some(v) = self.acelerar_chamada_direta(c, args) {
                        return Ok(v);
                    }
                }
                let c = c.clone();
                self.pilha.push(f.clone());
                self.pilha.extend_from_slice(args);
                let profundidade = self.quadros.len();
                self.entrar(c, args.len())?;
                if self.quadros.len() > profundidade {
                    self.laco(profundidade)?;
                }
                Ok(self.pilha.pop().unwrap_or(Valor::Nulo))
            }
            Valor::Memo(m) => {
                let m = m.clone();
                self.chamar_memo(&m, args.to_vec())
            }
            Valor::Classe(c) => {
                let profundidade = self.quadros.len();
                self.pilha.push(f.clone());
                self.pilha.extend_from_slice(args);
                self.construir(c.clone(), args.len())?;
                if self.quadros.len() > profundidade {
                    self.laco(profundidade)?;
                }
                Ok(self.pilha.pop().unwrap_or(Valor::Nulo))
            }
            Valor::Objeto(_) if self.operador(f, "operador chamar").is_some() => {
                let g = self.operador(f, "operador chamar").unwrap();
                let mut a = vec![f.clone()];
                a.extend_from_slice(args);
                self.chamar(&g, &a)
            }
            v => Err(ErroExec::new_tipo(format!(
                "{} não é uma função",
                v.nome_tipo()
            ))),
        }
    }

    fn erro_pilha_rust(&self) -> ErroExec {
        ErroExec::novo("E3020", "estouro de pilha: chamadas demais, uma dentro da outra, através de funções da biblioteca (como `mapear`, `ordenar` ou `paraTexto`)")
            .explicando("uma função do programa chamada por uma função da biblioteca que chama de novo a função do programa, sem parar, ocupa a pilha até este limite")
            .sugerindo("confira se a recursão tem caso base; se a profundidade é mesmo necessária, troque a chamada pela biblioteca por um laço")
    }

    fn entrar(&mut self, c: Rc<Closure>, nargs: usize) -> Resultado<()> {
        let p = &c.proto;
        self.reais_na_entrada(p, nargs);
        let nargs = if p.variadico {
            self.juntar_variadicos(p, nargs)?
        } else {
            nargs
        };
        if nargs > p.aridade as usize {
            return Err(ErroExec::new_tipo(format!(
                "`{}` recebe {} argumento{}, mas recebeu {nargs}",
                p.nome,
                p.aridade,
                if p.aridade == 1 { "" } else { "s" }
            )));
        }
        if nargs < p.obrigatorios as usize {
            return Err(ErroExec::new_tipo(format!(
                "`{}` precisa de {} argumento{}, mas recebeu {nargs}",
                p.nome,
                p.obrigatorios,
                if p.obrigatorios == 1 { "" } else { "s" }
            )));
        }
        if self.quadros.len() >= self.limite_chamadas {
            return Err(ErroExec::novo("E3020", format!("estouro de pilha: mais de {} chamadas aninhadas", self.limite_chamadas))
                .explicando("cada chamada que ainda não terminou ocupa espaço; uma recursão sem caso base, ou com um caso base que nunca é alcançado, cresce até este limite")
                .sugerindo("confira se a função recursiva sempre se aproxima do caso base"));
        }
        let base = self.pilha.len() - nargs;
        let aridade = p.aridade as usize;
        let nlocais = (p.nlocais as usize).max(aridade);
        self.pilha.reserve(nlocais - nargs);
        for _ in nargs..aridade {
            self.pilha.push(Valor::Ausente);
        }
        for _ in aridade..nlocais {
            self.pilha.push(Valor::Nulo);
        }
        self.contadores.chamadas += 1;
        if matches!(c.proto.codigo.first(), Some(Op::Gerador)) {
            let locais = self.pilha.split_off(base);
            self.pilha.pop();
            let g = self.novo_gerador(c, locais);
            self.pilha.push(g);
            return Ok(());
        }
        self.quadros.push(Quadro {
            closure: c,
            ip: 0,
            base,
            construcao: None,
        });
        if self.observador.is_some() {
            let mut obs = self.observador.take().unwrap();
            let c = self.quadros.last().unwrap().closure.clone();
            obs.chamada(self, &c.proto, &self.pilha[base..base + aridade]);
            self.observador = Some(obs);
        }
        Ok(())
    }

    /// Os `nargs` argumentos no topo da pilha vão para os parâmetros de `p`:
    /// os inteiros viram reais onde o parâmetro é `real`.
    #[inline(always)]
    pub(crate) fn reais_na_entrada(&mut self, p: &Proto, nargs: usize) {
        if p.reais != 0 {
            let base = self.pilha.len() - nargs;
            poo::reais_na_entrada(p.reais, ultimo_parametro(p), &mut self.pilha[base..]);
        }
    }

    /// Junta num vetor os argumentos a partir do parâmetro variádico (o último)
    /// e devolve a nova quantidade de argumentos na pilha.
    /// Quantos argumentos uma chamada leva: a contagem fixa e, com o bit
    /// `ESPALHADA`, os itens da lista que `Op::Espalha` acabou de pôr na pilha.
    #[inline]
    fn contagem(&mut self, n: u8) -> usize {
        if n & ESPALHADA == 0 {
            return n as usize;
        }
        let (_, itens) = self.espalhos.pop().unwrap_or((0, 0));
        (n & !ESPALHADA) as usize + itens
    }

    fn juntar_variadicos(&mut self, p: &Proto, nargs: usize) -> Resultado<usize> {
        let fixos = p.aridade as usize - 1;
        if nargs < p.obrigatorios as usize {
            return Ok(nargs); // o erro de argumentos a menos sai em `entrar`
        }
        let base = self.pilha.len() - nargs;
        let resto = if nargs > fixos {
            self.pilha.split_off(base + fixos)
        } else {
            for _ in nargs..fixos {
                self.pilha.push(Valor::Ausente);
            }
            Vec::new()
        };
        self.contadores.alocacoes += 1;
        self.pilha.push(Valor::vetor(resto));
        Ok(p.aridade as usize)
    }

    fn pilha_de_chamadas(&self) -> Vec<(String, Span)> {
        let mut v = Vec::new();
        for q in self.quadros.iter().rev() {
            let ip = q.ip.saturating_sub(1);
            let span = q.closure.proto.spans.get(ip).copied().unwrap_or_default();
            v.push((q.closure.proto.nome.to_string(), span));
        }
        v
    }

    fn laco(&mut self, profundidade: usize) -> Resultado<()> {
        loop {
            match self.laco_interno(profundidade) {
                Ok(()) => return Ok(()),
                Err(mut e) => {
                    if e.span.is_none() {
                        e.span = Some(self.span_atual);
                    }
                    let novo = e.pilha.is_empty();
                    if novo {
                        e.pilha = self.pilha_de_chamadas();
                    }
                    if novo && self.observador.is_some() && !matches!(e.codigo, "E0000" | "E3022") {
                        let tratado = e.codigo != "E3021"
                            && self
                                .tratadores
                                .iter()
                                .any(|t| t.quadro < self.quadros.len());
                        let mut obs = self.observador.take().unwrap();
                        obs.erro(self, &e, tratado);
                        self.observador = Some(obs);
                    }
                    // um `tente` desta execução trata o erro? (o limite de passos não se trata)
                    let pode = !erro_de_limite(e.codigo)
                        && self.tratadores.last().is_some_and(|t| {
                            t.quadro >= profundidade && t.quadro < self.quadros.len()
                        });
                    if pode {
                        let t = self.tratadores.pop().unwrap();
                        let v = self.valor_do_erro(&e);
                        self.quadros.truncate(t.quadro + 1);
                        self.pilha.truncate(t.pilha);
                        while self.espalhos.last().is_some_and(|&(h, _)| h >= t.pilha) {
                            self.espalhos.pop();
                        }
                        self.pilha.push(v);
                        self.quadros[t.quadro].ip = t.ip;
                        continue;
                    }
                    while self
                        .tratadores
                        .last()
                        .is_some_and(|t| t.quadro >= profundidade)
                    {
                        self.tratadores.pop();
                    }
                    // desfaz os quadros desta execução
                    while self.quadros.len() > profundidade {
                        let q = self.quadros.pop().unwrap();
                        self.pilha.truncate(q.base.saturating_sub(1));
                    }
                    return Err(e);
                }
            }
        }
    }

    #[inline]
    fn pop(&mut self) -> Valor {
        self.pilha.pop().unwrap_or(Valor::Nulo)
    }

    /// Cabem mais `k` instruções no caminho rápido (nenhuma conferência
    /// do caminho lento cairia nelas)?
    #[inline(always)]
    fn cabe(&self, k: u64) -> bool {
        self.contadores.passos + k < self.proximo_evento
    }

    /// Conta `k` instruções a mais, como o caminho rápido do laço contaria.
    #[inline(always)]
    fn contar_passos(&mut self, k: u64) {
        self.contadores.passos += k;
        self.passos += k * self.incremento_passos;
    }

    /// Executa uma superinstrução do código rápido, se for o caso simples e
    /// se todas as instruções do grupo cabem no caminho rápido. Devolve a
    /// posição da próxima instrução; `None` quando a máquina deve executar só
    /// a primeira instrução original do grupo. Nada muda antes de a decisão
    /// estar tomada, então a volta para o caminho geral é exata.
    #[inline(always)]
    fn superinstrucao(&mut self, ins: Ins, proto: &Proto, base: usize, ip: usize) -> Option<usize> {
        // `ip` já aponta para a instrução seguinte à primeira do grupo
        match ins {
            Ins::BinLL(o, a, b) => {
                if !self.cabe(2) {
                    return None;
                }
                let r = rapido::conta_bin(
                    o,
                    &self.pilha[base + a as usize],
                    &self.pilha[base + b as usize],
                )?;
                self.contar_passos(2);
                self.pilha.push(r);
                Some(ip + 2)
            }
            Ins::BinLK(o, a, k) => {
                if !self.cabe(2) {
                    return None;
                }
                let r = rapido::conta_bin_k(
                    o,
                    &self.pilha[base + a as usize],
                    Rapido::inteiro(proto, k),
                )?;
                self.contar_passos(2);
                self.pilha.push(r);
                Some(ip + 2)
            }
            Ins::BinLLG(o, a, b, d) => {
                if !self.cabe(3) {
                    return None;
                }
                let r = rapido::conta_bin(
                    o,
                    &self.pilha[base + a as usize],
                    &self.pilha[base + b as usize],
                )?;
                self.contar_passos(3);
                self.contadores.atribuicoes += 1;
                let velho = std::mem::replace(&mut self.pilha[base + d as usize], r);
                rapido::largar(velho);
                Some(ip + 3)
            }
            Ins::BinLKG(o, a, k, d) => {
                if !self.cabe(3) {
                    return None;
                }
                let r = rapido::conta_bin_k(
                    o,
                    &self.pilha[base + a as usize],
                    Rapido::inteiro(proto, k),
                )?;
                self.contar_passos(3);
                self.contadores.atribuicoes += 1;
                let velho = std::mem::replace(&mut self.pilha[base + d as usize], r);
                rapido::largar(velho);
                Some(ip + 3)
            }
            Ins::BinK(o, k) => {
                if !self.cabe(1) {
                    return None;
                }
                let topo = self.pilha.last_mut()?;
                let r = rapido::conta_bin_k(o, topo, Rapido::inteiro(proto, k))?;
                // o topo era um número: nada a liberar
                std::mem::forget(std::mem::replace(topo, r));
                self.contar_passos(1);
                Some(ip + 1)
            }
            Ins::BinG(o, d) => {
                if !self.cabe(1) {
                    return None;
                }
                let n = self.pilha.len();
                if n < 2 + base {
                    return None;
                }
                let r = rapido::conta_bin(o, &self.pilha[n - 2], &self.pilha[n - 1])?;
                // os dois operandos eram números: nada a liberar
                std::mem::forget(self.pilha.pop());
                std::mem::forget(self.pilha.pop());
                self.contar_passos(1);
                self.contadores.atribuicoes += 1;
                let velho = std::mem::replace(&mut self.pilha[base + d as usize], r);
                rapido::largar(velho);
                Some(ip + 1)
            }
            Ins::BinGG(o, g) => {
                if !self.cabe(1) {
                    return None;
                }
                let n = self.pilha.len();
                if n < 2 + base {
                    return None;
                }
                let r = rapido::conta_bin(o, &self.pilha[n - 2], &self.pilha[n - 1])?;
                std::mem::forget(self.pilha.pop());
                std::mem::forget(self.pilha.pop());
                self.contar_passos(1);
                self.contadores.atribuicoes += 1;
                let g = g as usize;
                if g >= self.globais.len() {
                    self.globais.resize(g + 1, Valor::Nulo);
                }
                let velho = std::mem::replace(&mut self.globais[g], r);
                rapido::largar(velho);
                Some(ip + 1)
            }
            Ins::CmpLLSalto(c, a, b, d) => {
                if !self.cabe(3) {
                    return None;
                }
                let (Valor::Inteiro(x), Valor::Inteiro(y)) = (
                    &self.pilha[base + a as usize],
                    &self.pilha[base + b as usize],
                ) else {
                    return None;
                };
                let r = c.inteiros(*x, *y);
                self.contar_passos(3);
                self.contadores.comparacoes += 1;
                Some(if r { ip + 3 } else { d as usize })
            }
            Ins::CmpLKSalto(c, a, k, d) => {
                if !self.cabe(3) {
                    return None;
                }
                let Valor::Inteiro(x) = &self.pilha[base + a as usize] else {
                    return None;
                };
                let r = c.inteiros(*x, Rapido::inteiro(proto, k));
                self.contar_passos(3);
                self.contadores.comparacoes += 1;
                Some(if r { ip + 3 } else { d as usize })
            }
            Ins::CmpLSalto(c, b, d) => {
                if !self.cabe(2) {
                    return None;
                }
                let n = self.pilha.len();
                if n < 1 + base {
                    return None;
                }
                let (Valor::Inteiro(x), Valor::Inteiro(y)) =
                    (&self.pilha[n - 1], &self.pilha[base + b as usize])
                else {
                    return None;
                };
                let r = c.inteiros(*x, *y);
                std::mem::forget(self.pilha.pop());
                self.contar_passos(2);
                self.contadores.comparacoes += 1;
                Some(if r { ip + 2 } else { d as usize })
            }
            Ins::CmpKSalto(c, k, d) => {
                if !self.cabe(2) {
                    return None;
                }
                let Some(Valor::Inteiro(x)) = self.pilha.last() else {
                    return None;
                };
                if self.pilha.len() <= base {
                    return None;
                }
                let r = c.inteiros(*x, Rapido::inteiro(proto, k));
                std::mem::forget(self.pilha.pop());
                self.contar_passos(2);
                self.contadores.comparacoes += 1;
                Some(if r { ip + 2 } else { d as usize })
            }
            Ins::CmpSalto(c, d) => {
                if !self.cabe(1) {
                    return None;
                }
                let n = self.pilha.len();
                if n < 2 + base {
                    return None;
                }
                let (Valor::Inteiro(x), Valor::Inteiro(y)) =
                    (&self.pilha[n - 2], &self.pilha[n - 1])
                else {
                    return None;
                };
                let r = c.inteiros(*x, *y);
                std::mem::forget(self.pilha.pop());
                std::mem::forget(self.pilha.pop());
                self.contar_passos(1);
                self.contadores.comparacoes += 1;
                Some(if r { ip + 1 } else { d as usize })
            }
            Ins::IndiceLL(v, x) => {
                if !self.cabe(2) {
                    return None;
                }
                let (Valor::Vetor(vet), Valor::Inteiro(i)) = (
                    &self.pilha[base + v as usize],
                    &self.pilha[base + x as usize],
                ) else {
                    return None;
                };
                let e = {
                    let vet = vet.borrow();
                    let i = usize::try_from(*i).ok()?;
                    rapido::copia(vet.get(i)?)
                };
                self.contar_passos(2);
                self.contadores.acessos += 1;
                self.pilha.push(e);
                Some(ip + 2)
            }
            Ins::ParaTestaCopia(s, d, v) => {
                if !self.cabe(2) {
                    return None;
                }
                let p = base + s as usize;
                let (Valor::Inteiro(c), Valor::Inteiro(f), Valor::Inteiro(passo)) =
                    (&self.pilha[p], &self.pilha[p + 1], &self.pilha[p + 2])
                else {
                    return None;
                };
                let acabou = if *passo > 0 { c > f } else { c < f };
                if acabou {
                    // só o teste do laço roda, como no código original
                    return Some(d as usize);
                }
                let c = *c;
                self.contar_passos(2);
                self.contadores.atribuicoes += 1;
                let velho =
                    std::mem::replace(&mut self.pilha[base + v as usize], Valor::Inteiro(c));
                rapido::largar(velho);
                Some(ip + 2)
            }
            Ins::ParaIncrPula(s, d) => {
                if !self.cabe(1) {
                    return None;
                }
                let p = base + s as usize;
                let (Valor::Inteiro(c), Valor::Inteiro(passo)) =
                    (&self.pilha[p], &self.pilha[p + 2])
                else {
                    return None;
                };
                let novo = c.checked_add(*passo)?;
                self.pilha[p] = Valor::Inteiro(novo);
                self.contar_passos(1);
                Some(d as usize)
            }
            Ins::ObtemCache(k, slot) => {
                if self.modo_referencia || self.usos.is_some() {
                    return None;
                }
                let Some(Valor::Objeto(o)) = self.pilha.last() else {
                    return None;
                };
                let i = self.posicao_campo(o, proto, k, slot)?;
                let x = rapido::copia(o.campos.borrow().get(i)?);
                let velho = std::mem::replace(self.pilha.last_mut()?, x);
                drop(velho);
                Some(ip)
            }
            Ins::GuardaCache(k, slot) => {
                if self.modo_referencia || self.usos.is_some() {
                    return None;
                }
                let n = self.pilha.len();
                let Some(Valor::Objeto(o)) = n.checked_sub(2).map(|i| &self.pilha[i]) else {
                    return None;
                };
                let i = self.posicao_campo(o, proto, k, slot)?;
                if i >= o.campos.borrow().len() {
                    return None;
                }
                self.contadores.atribuicoes += 1;
                let val = self.pop();
                let alvo = self.pop();
                if let Valor::Objeto(o) = &alvo {
                    o.campos.borrow_mut()[i] = val;
                }
                drop(alvo);
                Some(ip)
            }
            Ins::ObtemLC(l, k, slot) => {
                if self.modo_referencia || !self.cabe(1) {
                    return None;
                }
                // o objeto fica na local: nada de copiá-lo para a pilha e
                // soltá-lo logo depois
                let x = {
                    let Valor::Objeto(o) = &self.pilha[base + l as usize] else {
                        return None;
                    };
                    let i = self.posicao_campo(o, proto, k, slot)?;
                    let campos = o.campos.borrow();
                    rapido::copia(campos.get(i)?)
                };
                self.contar_passos(1);
                self.pilha.push(x);
                Some(ip + 1)
            }
            Ins::ObtemLCC(l, k1, s1, k2, s2) => {
                if self.modo_referencia || !self.cabe(2) {
                    return None;
                }
                let x = {
                    let Valor::Objeto(o) = &self.pilha[base + l as usize] else {
                        return None;
                    };
                    let i = self.posicao_campo(o, proto, k1 as u32, s1 as u32)?;
                    let campos = o.campos.borrow();
                    let Valor::Objeto(o2) = campos.get(i)? else {
                        return None;
                    };
                    let j = self.posicao_campo(o2, proto, k2 as u32, s2 as u32)?;
                    let campos2 = o2.campos.borrow();
                    rapido::copia(campos2.get(j)?)
                };
                self.contar_passos(2);
                self.pilha.push(x);
                Some(ip + 2)
            }
            // o bloco é executado antes, em `laco_interno`
            Ins::Op(_) | Ins::ChamaCache(..) | Ins::Bloco(_) => None,
        }
    }

    /// Posição do campo `k` (constante com o nome) num objeto comum, pelo
    /// cache inline `slot` do código rápido. Só vale para objetos que não
    /// são variantes e para campos sem acessor `obter`/`definir`: nesses
    /// casos o caminho geral decide. A classe não muda depois de criada,
    /// então a posição guardada para o seu número de série não envelhece.
    #[inline(always)]
    fn posicao_campo(&self, o: &Objeto, proto: &Proto, k: u32, slot: u32) -> Option<usize> {
        if o.variante.is_some() {
            return None;
        }
        let classe = &o.classe;
        let cache = &proto.rapido().caches[slot as usize];
        if let Some(i) = cache.buscar(classe.serial) {
            return Some(i as usize);
        }
        let nome = Rapido::texto(proto, k);
        if classe.obter.contains_key(nome) || classe.definir.contains_key(nome) {
            return None;
        }
        let i = *classe.indice.get(nome)?;
        cache.guardar(classe.serial, i as u32);
        Some(i)
    }

    /// O método `k` (constante com o nome) do receptor de uma chamada com
    /// `n` argumentos, pelo cache inline `slot`, quando é uma função
    /// Gandr da classe do objeto (o caso que o caminho geral resolve
    /// entrando direto na função).
    #[inline(always)]
    fn metodo_em_cache(&self, proto: &Proto, k: u32, n: u8, slot: u32) -> Option<Rc<Closure>> {
        let inicio = self.pilha.len().checked_sub(n as usize + 1)?;
        let Valor::Objeto(o) = &self.pilha[inicio] else {
            return None;
        };
        let classe = &o.classe;
        let cache = &proto.rapido().caches[slot as usize];
        let i = match cache.buscar(classe.serial) {
            Some(i) => i as usize,
            None => {
                let i = *classe.posicao_metodo.get(Rapido::texto(proto, k))? as usize;
                cache.guardar(classe.serial, i as u32);
                i
            }
        };
        match classe.vtabela.get(i) {
            Some(Valor::Funcao(f)) => Some(f.clone()),
            _ => None,
        }
    }

    fn laco_interno(&mut self, profundidade: usize) -> Resultado<()> {
        let mut closure = self.quadros.last().unwrap().closure.clone();
        let mut proto = closure.proto.clone();
        let mut ip = self.quadros.last().unwrap().ip;
        let mut base = self.quadros.last().unwrap().base;
        // começo e tamanho do código rápido de `proto`, lidos uma vez por
        // função em vez de a cada instrução (`restaurar!` troca os três
        // juntos)
        let mut rapido_ptr: *const Ins = proto.rapido().ins.as_ptr();
        let mut rapido_len = proto.rapido().ins.len();
        macro_rules! salvar {
            () => {
                let q = self.quadros.last_mut().unwrap();
                q.ip = ip;
            };
        }
        macro_rules! restaurar {
            () => {
                let q = self.quadros.last().unwrap();
                closure = q.closure.clone();
                proto = closure.proto.clone();
                rapido_ptr = proto.rapido().ins.as_ptr();
                rapido_len = proto.rapido().ins.len();
                ip = q.ip;
                base = q.base;
            };
        }
        macro_rules! erro {
            ($e:expr) => {{
                self.span_atual = proto.spans[ip - 1];
                salvar!();
                return Err($e);
            }};
        }
        macro_rules! tentar {
            ($e:expr) => {
                match $e {
                    Ok(v) => v,
                    Err(e) => erro!(e),
                }
            };
        }
        // salto para a posição `$d`: se é para trás (o começo de um laço),
        // o acelerador pode executar o laço
        macro_rules! voltar {
            ($d:expr) => {{
                let d = $d;
                let atual = ip;
                ip = d;
                if d < atual && self.acelerador.is_some() {
                    if let Some(novo) = self.acelerar_laco(&closure, base, d) {
                        ip = novo;
                    }
                }
            }};
        }
        // as funções da biblioteca e o código de fora podem ter mudado os
        // limites e o observador desde a última vez
        self.invalidar_eventos();
        loop {
            let n = self.contadores.passos + 1;
            if n < self.proximo_evento {
                // caminho rápido: nenhuma conferência cai nesta instrução
                self.contadores.passos = n;
                self.passos += self.incremento_passos;
            } else {
                // caminho lento: conferências, depois recalcula até onde dá para pular
                self.contadores.passos = n;
                if self.contadores.passos & 0x3FF == 0 {
                    if self.hora_de_coletar() {
                        salvar!();
                        let olhando = self.observador.is_some();
                        self.coletar_ciclos_com(olhando);
                    }
                    if let Some(e) = self.conferir_parada() {
                        ip += 1;
                        erro!(*e);
                    }
                    self.ambiente.periodico();
                }
                if self.observador.is_some() {
                    if let Some(p) = &self.partes {
                        p.anotar(
                            self.quadros.len(),
                            ip,
                            &proto,
                            self.pilha.last(),
                            &self.nomes_nativas,
                        );
                    }
                    if let Some(Some(trecho)) = proto.marcas.get(ip).copied() {
                        salvar!();
                        let mut obs = self.observador.take().unwrap();
                        let c = obs.passo(self, trecho);
                        let mudancas = obs.alteracoes();
                        self.observador = Some(obs);
                        if let Some(p) = &self.partes {
                            p.primeira(self.quadros.len(), ip);
                        }
                        for a in &mudancas {
                            let _ = self.alterar(a);
                        }
                        if c == Controle::Parar {
                            ip += 1;
                            erro!(ErroExec::novo("E3022", "a execução foi interrompida"));
                        }
                    }
                }
                if let Some(limite) = self.limite_passos {
                    self.passos += 1;
                    if self.passos > limite {
                        ip += 1;
                        erro!(ErroExec::novo(
                            "E3021",
                            format!("o programa passou de {limite} passos e foi interrompido")
                        )
                        .explicando(
                            "isto costuma ser um laço infinito: a condição de parada nunca fica falsa"
                        )
                        .sugerindo("confira se a variável da condição muda dentro do laço"));
                    }
                }
                self.recalcular_eventos();
            }
            assert!(ip < rapido_len, "posição fora do código");
            // SAFETY: `rapido_ptr` aponta para `proto.rapido().ins`, que tem
            // `rapido_len` instruções e vive enquanto `proto` (um `Rc` desta
            // função) não for trocado; só `restaurar!` troca `proto`, e
            // atualiza os dois junto. A posição foi conferida acima.
            let ins = unsafe { *rapido_ptr.add(ip) };
            ip += 1;
            let op = match ins {
                Ins::Op(op) => op,
                Ins::ChamaCache(k, n, slot) => {
                    let f = if self.modo_referencia {
                        None
                    } else {
                        self.metodo_em_cache(&proto, k, n, slot)
                    };
                    match f {
                        Some(f) => {
                            if self.acelerador.is_some() && self.acelerar_metodo(&f, n as usize) {
                                continue;
                            }
                            // como `chamar_metodo_nome` faria: a função entra
                            // abaixo do receptor e a chamada começa
                            let inicio = self.pilha.len() - n as usize - 1;
                            self.pilha.insert(inicio, Valor::Funcao(f.clone()));
                            salvar!();
                            self.span_atual = proto.spans[ip - 1];
                            tentar!(self.entrar(f, n as usize + 1));
                            restaurar!();
                            continue;
                        }
                        None => proto.codigo[ip - 1],
                    }
                }
                outra => {
                    let outra = match outra {
                        Ins::Bloco(b) => match self.bloco(b, &proto, base, ip) {
                            Ok(d) => {
                                ip = d;
                                continue;
                            }
                            Err(antes) => antes,
                        },
                        o => o,
                    };
                    if let Some(d) = self.superinstrucao(outra, &proto, base, ip) {
                        voltar!(d);
                        continue;
                    }
                    // caso que não é o simples: só a primeira instrução original
                    proto.codigo[ip - 1]
                }
            };
            match op {
                Op::Espalha => {
                    let v = self.pilha.pop().unwrap_or(Valor::Nulo);
                    let Valor::Vetor(vet) = v else {
                        erro!(ErroExec::new_tipo(format!(
                            "`...` espalha um vetor, mas recebeu {}",
                            v.nome_tipo()
                        )));
                    };
                    let altura = self.pilha.len();
                    let itens = vet.borrow();
                    self.pilha.extend(itens.iter().cloned());
                    self.espalhos.push((altura, itens.len()));
                }
                Op::Const(i) => {
                    let v = match &proto.constantes[i as usize] {
                        Constante::Inteiro(n) => Valor::Inteiro(*n),
                        Constante::Real(r) => Valor::Real(*r),
                        Constante::Texto(t) => Valor::Texto(t.clone()),
                        Constante::Caractere(c) => Valor::Caractere(*c),
                    };
                    self.pilha.push(v);
                }
                Op::Nulo => self.pilha.push(Valor::Nulo),
                Op::Verdadeiro => self.pilha.push(Valor::Logico(true)),
                Op::Falso => self.pilha.push(Valor::Logico(false)),
                Op::Ausente => self.pilha.push(Valor::Ausente),
                Op::CarregaLocal(i) => {
                    let v = rapido::copia(&self.pilha[base + i as usize]);
                    self.pilha.push(v);
                }
                Op::GuardaLocal(i) => {
                    self.contadores.atribuicoes += 1;
                    let v = self.pop();
                    let velho = std::mem::replace(&mut self.pilha[base + i as usize], v);
                    rapido::largar(velho);
                }
                Op::CarregaGlobal(i) => {
                    let v = rapido::copia(&self.globais[i as usize]);
                    self.pilha.push(v);
                }
                Op::GuardaGlobal(i) => {
                    self.contadores.atribuicoes += 1;
                    let v = self.pop();
                    let i = i as usize;
                    if i >= self.globais.len() {
                        self.globais.resize(i + 1, Valor::Nulo);
                    }
                    let velho = std::mem::replace(&mut self.globais[i], v);
                    rapido::largar(velho);
                }
                Op::NovaCelula(i) => {
                    self.pilha[base + i as usize] =
                        Valor::Celula(Rc::new(RefCell::new(Valor::Nulo)));
                }
                Op::EmCelula(i) => {
                    let slot = &mut self.pilha[base + i as usize];
                    let v = std::mem::replace(slot, Valor::Nulo);
                    *slot = Valor::Celula(Rc::new(RefCell::new(v)));
                }
                Op::CarregaCelula(i) => {
                    let v = match &self.pilha[base + i as usize] {
                        Valor::Celula(c) => c.borrow().clone(),
                        v => v.clone(),
                    };
                    self.pilha.push(v);
                }
                Op::GuardaCelula(i) => {
                    self.contadores.atribuicoes += 1;
                    let v = self.pop();
                    match &self.pilha[base + i as usize] {
                        Valor::Celula(c) => {
                            let velho = std::mem::replace(&mut *c.borrow_mut(), v);
                            memoria::soltar(velho);
                        }
                        _ => {
                            self.pilha[base + i as usize] = Valor::Celula(Rc::new(RefCell::new(v)))
                        }
                    }
                }
                Op::CarregaCaptura(i) => {
                    let v = closure.capturas[i as usize].borrow().clone();
                    self.pilha.push(v);
                }
                Op::GuardaCaptura(i) => {
                    self.contadores.atribuicoes += 1;
                    let v = self.pop();
                    let velho =
                        std::mem::replace(&mut *closure.capturas[i as usize].borrow_mut(), v);
                    memoria::soltar(velho);
                }
                Op::Nativa(i) => self.pilha.push(Valor::Nativa(i)),
                Op::Pop => {
                    if let Some(v) = self.pilha.pop() {
                        rapido::largar(v);
                    }
                }
                Op::Dup => {
                    let v = rapido::copia(self.pilha.last().unwrap());
                    self.pilha.push(v);
                }
                Op::Dup2 => {
                    let n = self.pilha.len();
                    let a = self.pilha[n - 2].clone();
                    let b = self.pilha[n - 1].clone();
                    self.pilha.push(a);
                    self.pilha.push(b);
                }
                Op::Soma
                | Op::Sub
                | Op::Mul
                | Op::Div
                | Op::DivInt
                | Op::Resto
                | Op::Pot
                | Op::BitE
                | Op::BitOu
                | Op::BitXou
                | Op::DeslEsq
                | Op::DeslDir => {
                    let b = self.pop();
                    let mut a = self.pop();
                    if let (Op::Soma, Valor::Texto(x), Valor::Texto(y)) = (op, &a, &b) {
                        let total = x.len() + y.len();
                        if total >= vigia::PEDIDO_GRANDE {
                            if let Some(e) = self.texto_nao_cabe(total) {
                                erro!(*e);
                            }
                        }
                    }
                    // `s = s + x` com textos: quando a próxima instrução
                    // guarda o resultado na mesma variável de onde `a` veio,
                    // a variável solta o texto antes da hora e ele cresce no
                    // lugar, sem copiar tudo de novo (o interpretador faz
                    // as mesmas contas; só a cópia some).
                    if op == Op::Soma && self.observador.is_none() {
                        if let (Valor::Texto(x), Valor::Texto(y)) = (&mut a, &b) {
                            if ip < rapido_len {
                                // SAFETY: a mesma conta da leitura acima, com
                                // a posição conferida aqui.
                                let prox = unsafe { *rapido_ptr.add(ip) };
                                let lugar = match prox {
                                    Ins::Op(Op::GuardaLocal(i)) => {
                                        self.pilha.get_mut(base + i as usize)
                                    }
                                    Ins::Op(Op::GuardaGlobal(i)) => {
                                        self.globais.get_mut(i as usize)
                                    }
                                    _ => None,
                                };
                                if let Some(l) = lugar {
                                    if matches!(l, Valor::Texto(t) if Txt::ptr_eq(t, x)) {
                                        rapido::largar(std::mem::replace(l, Valor::Nulo));
                                    }
                                }
                                if Txt::acrescentar(x, y) {
                                    rapido::largar(b);
                                    self.pilha.push(a);
                                    continue;
                                }
                            }
                        }
                    }
                    // caminhos rápidos para inteiros e reais
                    if let (Valor::Inteiro(x), Valor::Inteiro(y)) = (&a, &b) {
                        if let Some(r) = rapido::conta_inteiros(op, *x, *y) {
                            std::mem::forget(a);
                            std::mem::forget(b);
                            self.pilha.push(Valor::Inteiro(r));
                            continue;
                        }
                    } else if let Some((x, y)) = rapido::reais(&a, &b) {
                        if let Some(r) = rapido::conta_reais(op, x, y) {
                            std::mem::forget(a);
                            std::mem::forget(b);
                            self.pilha.push(Valor::Real(r));
                            continue;
                        }
                    }
                    if let Valor::Objeto(_) = &a {
                        let nome = match op {
                            Op::Soma => "operador +",
                            Op::Sub => "operador -",
                            Op::Mul => "operador *",
                            Op::Div => "operador /",
                            Op::DivInt => "operador \\",
                            Op::Resto => "operador %",
                            Op::Pot => "operador **",
                            _ => "",
                        };
                        if let Some(f) = self.operador(&a, nome) {
                            self.pilha.push(f.clone());
                            self.pilha.push(a);
                            self.pilha.push(b);
                            salvar!();
                            self.span_atual = proto.spans[ip - 1];
                            tentar!(self.chamar_valor(f, 2));
                            restaurar!();
                            continue;
                        }
                    }
                    let r = tentar!(aritmetica(op, &a, &b));
                    self.pilha.push(r);
                }
                Op::Neg => {
                    let a = self.pop();
                    let r = match a {
                        Valor::Inteiro(n) => match n.checked_neg() {
                            Some(r) => Valor::Inteiro(r),
                            None => erro!(estouro()),
                        },
                        Valor::Real(r) => Valor::Real(-r),
                        ref v @ Valor::Extra(_) if exatos::negar(v).is_some() => {
                            exatos::negar(v).unwrap()
                        }
                        v @ Valor::Objeto(_) => {
                            let Some(f) = self.operador(&v, "operador neg") else {
                                erro!(ErroExec::new_tipo(format!(
                                    "a classe {} não define `operador -` (unário)",
                                    v.descrever_tipo()
                                )))
                            };
                            self.pilha.push(f.clone());
                            self.pilha.push(v);
                            salvar!();
                            tentar!(self.chamar_valor(f, 1));
                            restaurar!();
                            continue;
                        }
                        v => erro!(ErroExec::new_tipo(format!(
                            "não dá para negar {}",
                            v.nome_tipo()
                        ))),
                    };
                    self.pilha.push(r);
                }
                Op::Nao => {
                    let a = self.pop();
                    match a {
                        Valor::Logico(b) => self.pilha.push(Valor::Logico(!b)),
                        v => erro!(ErroExec::new_tipo(format!(
                            "`nao` precisa de lógico, mas recebeu {}",
                            v.nome_tipo()
                        ))),
                    }
                }
                Op::BitNao => {
                    let a = self.pop();
                    match a {
                        Valor::Inteiro(n) => self.pilha.push(Valor::Inteiro(!n)),
                        v => erro!(ErroExec::new_tipo(format!(
                            "`~` precisa de inteiro, mas recebeu {}",
                            v.nome_tipo()
                        ))),
                    }
                }
                Op::Igual | Op::Diferente => {
                    self.contadores.comparacoes += 1;
                    let b = self.pop();
                    let a = self.pop();
                    let r = match (&a, &b) {
                        (Valor::Inteiro(x), Valor::Inteiro(y)) => x == y,
                        (
                            Valor::Objeto(_)
                            | Valor::Vetor(_)
                            | Valor::Tupla(_)
                            | Valor::Dicionario(_),
                            _,
                        ) => {
                            salvar!();
                            tentar!(self.igual_valores(&a, &b))
                        }
                        _ => a.igual(&b),
                    };
                    rapido::descartar(a);
                    rapido::descartar(b);
                    self.pilha
                        .push(Valor::Logico(if op == Op::Igual { r } else { !r }));
                }
                Op::Menor | Op::MenorIgual | Op::Maior | Op::MaiorIgual => {
                    self.contadores.comparacoes += 1;
                    let b = self.pop();
                    let a = self.pop();
                    let r = if let (Valor::Inteiro(x), Valor::Inteiro(y)) = (&a, &b) {
                        rapido::ordem_inteiros(op, *x, *y)
                    } else {
                        let ordem = if matches!(a, Valor::Objeto(_)) {
                            salvar!();
                            tentar!(self.comparar_objetos(&a, &b))
                        } else {
                            a.comparar(&b)
                        };
                        match ordem {
                            Some(o) => match op {
                                Op::Menor => o.is_lt(),
                                Op::MenorIgual => o.is_le(),
                                Op::Maior => o.is_gt(),
                                _ => o.is_ge(),
                            },
                            None => {
                                if a.como_real().is_some() && b.como_real().is_some() {
                                    false // NaN
                                } else {
                                    erro!(ErroExec::new_tipo(format!(
                                        "não dá para comparar {} com {}",
                                        a.nome_tipo(),
                                        b.nome_tipo()
                                    )))
                                }
                            }
                        }
                    };
                    rapido::descartar(a);
                    rapido::descartar(b);
                    self.pilha.push(Valor::Logico(r));
                }
                Op::Em => {
                    let colecao = self.pop();
                    let item = self.pop();
                    salvar!();
                    let r = tentar!(self.contem_valor(&colecao, &item));
                    self.pilha.push(Valor::Logico(r));
                }
                Op::Contem => {
                    let item = self.pop();
                    let colecao = self.pop();
                    salvar!();
                    let r = tentar!(self.contem_valor(&colecao, &item));
                    self.pilha.push(Valor::Logico(r));
                }
                Op::EntreInclusivo | Op::EntreExclusivo => {
                    let fim = self.pop();
                    let ini = self.pop();
                    let v = self.pop();
                    let a = v.comparar(&ini).is_some_and(|o| o.is_ge());
                    let b = v.comparar(&fim).is_some_and(|o| {
                        if op == Op::EntreInclusivo {
                            o.is_le()
                        } else {
                            o.is_lt()
                        }
                    });
                    self.pilha.push(Valor::Logico(a && b));
                }
                Op::Pulo(d) => {
                    voltar!(d as usize);
                }
                Op::PuloSeFalso(d) => {
                    let v = self.pop();
                    if let Valor::Logico(false) = v {
                        voltar!(d as usize);
                    }
                    rapido::descartar(v);
                }
                Op::PuloSeVerdadeiro(d) => {
                    let v = self.pop();
                    if let Valor::Logico(true) = v {
                        voltar!(d as usize);
                    }
                    rapido::descartar(v);
                }
                Op::PuloSeFalsoMantem(d) => {
                    if let Some(Valor::Logico(false)) = self.pilha.last() {
                        ip = d as usize;
                    } else {
                        self.pilha.pop();
                    }
                }
                Op::PuloSeVerdadeiroMantem(d) => {
                    if let Some(Valor::Logico(true)) = self.pilha.last() {
                        ip = d as usize;
                    } else {
                        self.pilha.pop();
                    }
                }
                Op::PuloSeNaoNulo(d) => {
                    if matches!(self.pilha.last(), Some(Valor::Nulo) | None) {
                        self.pilha.pop();
                    } else {
                        self.contadores.alocacoes += 1;
                        ip = d as usize;
                    }
                }
                Op::NovoVetor(n) => {
                    self.contadores.alocacoes += 1;
                    let v = self.pilha.split_off(self.pilha.len() - n as usize);
                    self.pilha.push(Valor::vetor(v));
                }
                Op::NovaTupla(n) => {
                    self.contadores.alocacoes += 1;
                    let v = self.pilha.split_off(self.pilha.len() - n as usize);
                    self.pilha.push(Valor::tupla(v));
                }
                Op::NovoDicionario(n) => {
                    let v = self.pilha.split_off(self.pilha.len() - 2 * n as usize);
                    let mut pares = Vec::with_capacity(n as usize);
                    let mut it = v.into_iter();
                    while let (Some(k), Some(x)) = (it.next(), it.next()) {
                        pares.push((k, x));
                    }
                    salvar!();
                    let d = tentar!(self.dic_de_pares(pares));
                    self.pilha.push(Valor::Dicionario(d));
                }
                Op::NovoIntervaloPasso(inc) => {
                    let k = self.pop();
                    let b = self.pop();
                    let a = self.pop();
                    let r = tentar!(extra::novo_passo(a, b, inc, k));
                    self.pilha.push(r);
                }
                Op::NovoIntervalo(inc) => {
                    let b = self.pop();
                    let a = self.pop();
                    match (a, b) {
                        (Valor::Inteiro(a), Valor::Inteiro(b)) => {
                            self.pilha.push(Valor::intervalo(a, b, inc))
                        }
                        (a, b) => erro!(ErroExec::new_tipo(format!(
                            "intervalos são de inteiros, não de {} e {}",
                            a.nome_tipo(),
                            b.nome_tipo()
                        ))),
                    }
                }
                Op::Indice => {
                    self.contadores.acessos += 1;
                    let i = self.pop();
                    let c = self.pop();
                    if let Some(u) = &self.usos {
                        u.na_altura(self.quadros.len(), false);
                        u.indice(&c, &i, false);
                    }
                    // caso comum: vetor e posição válida
                    if let (Valor::Vetor(vet), Valor::Inteiro(k)) = (&c, &i) {
                        let e = usize::try_from(*k)
                            .ok()
                            .and_then(|k| vet.borrow().get(k).map(rapido::copia));
                        if let Some(e) = e {
                            self.pilha.push(e);
                            drop(c);
                            continue;
                        }
                    }
                    if let Some(f) = self.operador(&c, "operador []") {
                        self.pilha.push(f.clone());
                        self.pilha.push(c);
                        self.pilha.push(i);
                        salvar!();
                        tentar!(self.chamar_valor(f, 2));
                        restaurar!();
                        continue;
                    }
                    if let (Valor::Dicionario(d), true) = (&c, dispersao::usa_dispersao(&i)) {
                        salvar!();
                        match tentar!(self.dic_obter(d, &i)) {
                            Some(r) => self.pilha.push(r),
                            None => erro!(chave_ausente(&i)),
                        }
                        continue;
                    }
                    let r = tentar!(indexar(&c, &i));
                    self.pilha.push(r);
                }
                Op::GuardaIndice => {
                    self.contadores.acessos += 1;
                    self.contadores.atribuicoes += 1;
                    let v = self.pop();
                    let i = self.pop();
                    let c = self.pop();
                    if let Some(u) = &self.usos {
                        u.na_altura(self.quadros.len(), false);
                        u.guardar(&c, &i, &v);
                    }
                    // caso comum: vetor e posição válida
                    if let (Valor::Vetor(vet), Valor::Inteiro(k)) = (&c, &i) {
                        let mut vet = vet.borrow_mut();
                        if let Some(lugar) = usize::try_from(*k).ok().and_then(|k| vet.get_mut(k)) {
                            *lugar = v;
                            drop(vet);
                            drop(c);
                            continue;
                        }
                    }
                    if let Some(f) = self.operador(&c, "operador []=") {
                        salvar!();
                        tentar!(self.chamar(&f, &[c, i, v]));
                        continue;
                    }
                    if let (Valor::Dicionario(d), true) = (&c, dispersao::usa_dispersao(&i)) {
                        salvar!();
                        tentar!(self.dic_inserir(d, i, v));
                        continue;
                    }
                    tentar!(guardar_indice(&c, &i, v));
                }
                Op::CampoTupla(i) => {
                    let t = self.pop();
                    match t {
                        Valor::Tupla(t) => match t.get(i as usize) {
                            Some(v) => self.pilha.push(v.clone()),
                            None => erro!(ErroExec::novo(
                                "E3007",
                                format!(
                                    "a tupla tem {} elementos; a posição {i} não existe",
                                    t.len()
                                )
                            )),
                        },
                        v => erro!(ErroExec::new_tipo(format!(
                            "`.{i}` precisa de tupla, mas recebeu {}",
                            v.nome_tipo()
                        ))),
                    }
                }
                Op::Chama(n) => {
                    let n = self.contagem(n);
                    // o caso comum, uma função Gandr, sem clonar o valor inteiro
                    if let Valor::Funcao(c) = &self.pilha[self.pilha.len() - n - 1] {
                        let c = c.clone();
                        if self.acelerador.is_some() && self.acelerar_chamada(&c, n) {
                            continue;
                        }
                        salvar!();
                        tentar!(self.entrar(c, n));
                        restaurar!();
                        continue;
                    }
                    let f = self.pilha[self.pilha.len() - n - 1].clone();
                    match f {
                        Valor::Funcao(c) => {
                            salvar!();
                            tentar!(self.entrar(c, n));
                            restaurar!();
                        }
                        Valor::Nativa(i) => {
                            let args = self.pilha.split_off(self.pilha.len() - n);
                            self.pilha.pop();
                            salvar!();
                            self.span_atual = proto.spans[ip - 1];
                            let g = self.nativas[i as usize];
                            let r = g(self, &args);
                            self.invalidar_eventos();
                            let r = tentar!(r);
                            self.pilha.push(r);
                            for a in args {
                                memoria::soltar(a);
                            }
                        }
                        Valor::Classe(c) => {
                            salvar!();
                            self.span_atual = proto.spans[ip - 1];
                            tentar!(self.construir(c, n));
                            restaurar!();
                        }
                        Valor::Memo(m) => {
                            let args = self.pilha.split_off(self.pilha.len() - n);
                            self.pilha.pop();
                            salvar!();
                            let r = tentar!(self.chamar_memo(&m, args));
                            self.pilha.push(r);
                        }
                        v @ Valor::Objeto(_) if self.operador(&v, "operador chamar").is_some() => {
                            let g = self.operador(&v, "operador chamar").unwrap();
                            let inicio = self.pilha.len() - n - 1;
                            self.pilha.insert(inicio, g.clone());
                            salvar!();
                            tentar!(self.chamar_valor(g, n + 1));
                            restaurar!();
                        }
                        Valor::Nulo => erro!(ErroExec::novo("E3010", "chamada de um valor nulo")
                            .sugerindo("a variável ainda não recebeu uma função")),
                        v => erro!(ErroExec::new_tipo(format!(
                            "{} não é uma função",
                            v.nome_tipo()
                        ))),
                    }
                }
                Op::ChamaMetodo(m, n) => {
                    let n = self.contagem(n);
                    let inicio = self.pilha.len() - n - 1;
                    let receptor = &self.pilha[inicio];
                    let mut idx = m as usize;
                    let codigo = receptor_de(receptor);
                    if codigo != Some(self.metodos[idx].receptor) {
                        let nome = self.metodos[idx].nome;
                        match codigo
                            .and_then(|c| self.metodos_por_nome.get(&(c, sem_acentos(nome))))
                        {
                            Some(i) => idx = *i,
                            None => {
                                if matches!(receptor, Valor::Nulo) {
                                    erro!(ErroExec::novo(
                                        "E3010",
                                        format!("o valor é nulo; não dá para chamar `{nome}`")
                                    )
                                    .sugerindo("confira com `!= nulo` antes, ou use `??`"));
                                }
                                erro!(ErroExec::new_tipo(format!(
                                    "{} não tem o método `{nome}`",
                                    receptor.nome_tipo()
                                )));
                            }
                        }
                    }
                    if let Some(u) = &self.usos {
                        u.na_altura(self.quadros.len(), false);
                        u.metodo(self.metodos[idx].nome, &self.pilha[inicio..]);
                    }
                    let g = self.metodos[idx].f;
                    let total = n + 1;
                    if total <= 4 {
                        // até quatro valores: os argumentos saem da pilha
                        // para um vetor fixo na pilha do Rust, sem alocar
                        let mut buf: [std::mem::MaybeUninit<Valor>; 4] =
                            [const { std::mem::MaybeUninit::uninit() }; 4];
                        // SAFETY: os `total` valores do topo passam para
                        // `buf` (a pilha encolhe sem soltá-los) e são soltos
                        // uma vez cada, logo depois da chamada.
                        let r = unsafe {
                            std::ptr::copy_nonoverlapping(
                                self.pilha.as_ptr().add(inicio),
                                buf.as_mut_ptr() as *mut Valor,
                                total,
                            );
                            self.pilha.set_len(inicio);
                            salvar!();
                            self.span_atual = proto.spans[ip - 1];
                            let args =
                                std::slice::from_raw_parts(buf.as_ptr() as *const Valor, total);
                            let r = g(self, args);
                            for a in &buf[..total] {
                                memoria::soltar(a.assume_init_read());
                            }
                            r
                        };
                        self.invalidar_eventos();
                        let r = tentar!(r);
                        self.pilha.push(r);
                    } else {
                        let args = self.pilha.split_off(inicio);
                        salvar!();
                        self.span_atual = proto.spans[ip - 1];
                        let r = g(self, &args);
                        self.invalidar_eventos();
                        let r = tentar!(r);
                        self.pilha.push(r);
                        for a in args {
                            memoria::soltar(a);
                        }
                    }
                }
                Op::Closure(p) => {
                    let filho = proto.protos[p as usize].clone();
                    let mut capturas = Vec::with_capacity(filho.capturas.len());
                    for c in &filho.capturas {
                        if c.local {
                            let slot = base + c.indice as usize;
                            if !matches!(self.pilha[slot], Valor::Celula(_)) {
                                let v = std::mem::replace(&mut self.pilha[slot], Valor::Nulo);
                                self.pilha[slot] = Valor::Celula(Rc::new(RefCell::new(v)));
                            }
                            let Valor::Celula(cel) = &self.pilha[slot] else {
                                unreachable!()
                            };
                            capturas.push(cel.clone());
                        } else {
                            capturas.push(closure.capturas[c.indice as usize].clone());
                        }
                    }
                    self.pilha.push(Valor::Funcao(Rc::new(Closure {
                        proto: filho,
                        capturas,
                    })));
                }
                Op::Retorna | Op::RetornaNulo => {
                    let r = if matches!(op, Op::Retorna) {
                        self.pop()
                    } else {
                        Valor::Nulo
                    };
                    if self.pilha[base - 1..].iter().any(Valor::pode_ter_ciclo) {
                        // só os que podem ter ciclo mudam algo na soltura
                        for v in self.pilha.drain(base - 1..) {
                            if v.pode_ter_ciclo() {
                                memoria::soltar(v);
                            }
                        }
                    } else {
                        self.pilha.truncate(base - 1);
                    }
                    let q = self.quadros.pop().unwrap();
                    let r = q.construcao.unwrap_or(r);
                    if self.observador.is_some() {
                        let mut obs = self.observador.take().unwrap();
                        obs.retorno(self, &r);
                        self.observador = Some(obs);
                    }
                    self.pilha.push(r);
                    while self
                        .tratadores
                        .last()
                        .is_some_and(|t| t.quadro >= self.quadros.len())
                    {
                        self.tratadores.pop();
                    }
                    if self.quadros.len() <= profundidade {
                        return Ok(());
                    }
                    restaurar!();
                }
                Op::Gerador => {}
                Op::Produzir => {
                    let v = self.pop();
                    self.pausar_gerador(ip, v);
                    return Ok(());
                }
                Op::SePadrao(slot, d) => {
                    if !matches!(self.pilha[base + slot as usize], Valor::Ausente) {
                        ip = d as usize;
                    }
                }
                Op::IterInicio(slot) => {
                    let v = self.pop();
                    let texto = match &v {
                        Valor::Texto(t) if self.usos.is_some() => Some(t.clone()),
                        _ => None,
                    };
                    let it = match v {
                        Valor::Vetor(v) => Iterador::Vetor(v, 0),
                        // Texto só com ASCII e sem "\r" (o par "\r\n" é um
                        // grafema só): cada byte é um caractere, sem a
                        // análise de grafemas.
                        Valor::Texto(t) if t.is_ascii() && !t.as_bytes().contains(&b'\r') => {
                            Iterador::Lista(
                                t.bytes().map(|b| Valor::Caractere(b as char)).collect(),
                                0,
                            )
                        }
                        Valor::Texto(t) => Iterador::Lista(
                            gandr_diagnosticos::grafemas::grafemas(&t)
                                .into_iter()
                                .map(valor_de_grafema)
                                .collect(),
                            0,
                        ),
                        Valor::Dicionario(d) => Iterador::Lista(
                            d.borrow()
                                .entradas
                                .iter()
                                .map(|(k, v)| Valor::tupla(vec![k.clone(), v.clone()]))
                                .collect(),
                            0,
                        ),
                        Valor::Intervalo(ref f) => Iterador::Intervalo(f.0, f.1, f.2),
                        Valor::Extra(ref e) if matches!(**e, extra::Extra::Passo(_)) => {
                            match &**e {
                                extra::Extra::Passo(p) => Iterador::Passo(*p, 0),
                                _ => unreachable!(),
                            }
                        }
                        Valor::Tupla(t) => Iterador::Lista(t.to_vec(), 0),
                        Valor::Conjunto(d) => Iterador::Lista(
                            d.borrow().entradas.iter().map(|(k, _)| k.clone()).collect(),
                            0,
                        ),
                        v @ Valor::Objeto(_) => {
                            salvar!();
                            tentar!(self.iterador_objeto(v))
                        }
                        Valor::Nativo(ref n) => match n.itens() {
                            Some(itens) => Iterador::Lista(itens, 0),
                            None => erro!(ErroExec::new_tipo(format!(
                                "não dá para percorrer {} com `para cada`",
                                n.nome_tipo()
                            ))),
                        },
                        v => erro!(ErroExec::new_tipo(format!(
                            "não dá para percorrer {} com `para cada`",
                            v.nome_tipo()
                        ))),
                    };
                    let it = Valor::Iter(Rc::new(RefCell::new(it)));
                    if let Some(u) = &self.usos {
                        u.percorrer(&it, texto, self.quadros.len());
                    }
                    self.pilha[base + slot as usize] = it;
                }
                Op::IterProximo(slot, d) => {
                    if let Some(u) = &self.usos {
                        u.na_altura(self.quadros.len(), false);
                        u.iterador(&self.pilha[base + slot as usize]);
                    }
                    let prox = match &self.pilha[base + slot as usize] {
                        Valor::Iter(it) => {
                            let obj = match &*it.borrow() {
                                Iterador::Objeto(o) => Some(o.clone()),
                                _ => None,
                            };
                            match obj {
                                Some(o) => {
                                    salvar!();
                                    tentar!(self.proximo_objeto(&o))
                                }
                                None => it.borrow_mut().proximo(),
                            }
                        }
                        _ => None,
                    };
                    match prox {
                        Some(v) => self.pilha.push(v),
                        None => ip = d as usize,
                    }
                }
                Op::ParaInicio(slot, d) => {
                    let s = base + slot as usize;
                    // sem tipo no programa, o limite pode chegar real ou texto
                    for (k, parte) in [(s, "início"), (s + 1, "fim")] {
                        let v = &self.pilha[k];
                        if !matches!(v, Valor::Inteiro(_)) {
                            erro!(ErroExec::new_tipo(format!(
                                "o {parte} do `para` precisa ser inteiro, mas é {}",
                                v.nome_tipo()
                            )));
                        }
                    }
                    match &self.pilha[s + 2] {
                        Valor::Inteiro(0) => erro!(ErroExec::novo(
                            "E3006",
                            "o passo do `para` é zero"
                        )
                        .explicando("com passo zero a variável nunca muda e o laço não termina")),
                        Valor::Inteiro(_) => {}
                        v => erro!(ErroExec::new_tipo(format!(
                            "o passo do `para` precisa ser inteiro, mas é {}",
                            v.nome_tipo()
                        ))),
                    }
                    let _ = d;
                }
                Op::ParaTesta(slot, d) => {
                    let s = base + slot as usize;
                    let acabou = match (&self.pilha[s], &self.pilha[s + 1], &self.pilha[s + 2]) {
                        (Valor::Inteiro(c), Valor::Inteiro(f), Valor::Inteiro(p)) => {
                            if *p > 0 {
                                c > f
                            } else {
                                c < f
                            }
                        }
                        _ => true,
                    };
                    if acabou {
                        ip = d as usize;
                    }
                }
                Op::ParaIncr(slot) => {
                    let s = base + slot as usize;
                    let novo = match (&self.pilha[s], &self.pilha[s + 2]) {
                        (Valor::Inteiro(c), Valor::Inteiro(p)) => {
                            c.checked_add(*p).map(Valor::Inteiro).unwrap_or(Valor::Nulo)
                        }
                        _ => Valor::Nulo,
                    };
                    self.pilha[s] = novo;
                }
                Op::Interpolar(n) => {
                    let ini = self.pilha.len() - n as usize;
                    let mut s = String::with_capacity(64);
                    let simples = self.pilha[ini..]
                        .iter()
                        .all(|p| valor::exibir_simples_em(&mut s, p));
                    if !simples {
                        s.clear();
                        let partes = self.pilha.split_off(ini);
                        salvar!();
                        for p in &partes {
                            if !valor::exibir_simples_em(&mut s, p) {
                                s.push_str(&tentar!(self.exibir_r(p)));
                            }
                        }
                    } else {
                        for v in self.pilha.drain(ini..) {
                            rapido::largar(v);
                        }
                    }
                    self.pilha.push(Valor::texto(&s));
                }
                Op::Formatar(c) => {
                    let v = self.pop();
                    match v.como_real() {
                        Some(x) => self
                            .pilha
                            .push(Valor::texto(&formatar_numero(x, c as usize))),
                        None => erro!(ErroExec::new_tipo(format!(
                            "só números podem ser formatados com casas, não {}",
                            v.nome_tipo()
                        ))),
                    }
                }
                Op::ParaReal => {
                    if let Some(Valor::Inteiro(n)) = self.pilha.last() {
                        let r = *n as f64;
                        *self.pilha.last_mut().unwrap() = Valor::Real(r);
                    }
                }
                Op::ConfereFaixa(l, p) => {
                    if let Some(v) = self.pilha.last() {
                        if let Err(e) = conferir_faixa(v, l, p) {
                            erro!(e);
                        }
                    }
                }
                Op::Desembrulhar => {
                    if matches!(self.pilha.last(), Some(Valor::Nulo)) {
                        erro!(ErroExec::novo("E3010", "o valor é nulo")
                            .explicando("`!` afirma que o valor não é nulo, mas aqui ele era")
                            .sugerindo("confira com `!= nulo` antes, ou use `valor ?? padrao`"));
                    }
                }
                Op::Assercao(com_msg) => {
                    let msg = if com_msg { Some(self.pop()) } else { None };
                    let c = self.pop();
                    if !matches!(c, Valor::Logico(true)) {
                        let texto = match msg {
                            Some(m) => {
                                salvar!();
                                format!("asserção falhou: {}", tentar!(self.exibir_r(&m)))
                            }
                            None => "asserção falhou".to_string(),
                        };
                        erro!(ErroExec::novo("E3040", texto));
                    }
                }
                Op::TipoDe => {
                    let v = self.pop();
                    match &v {
                        Valor::Objeto(o) => self.pilha.push(Valor::Texto(o.classe.nome.clone())),
                        _ => self.pilha.push(Valor::texto(v.nome_tipo())),
                    }
                }
                Op::DefineClasse(i) => {
                    let d = proto.classes[i as usize].clone();
                    let c = tentar!(self.definir_classe(&d));
                    self.pilha.push(c);
                }
                Op::ObtemNome(c) => {
                    let nome = texto_constante(&proto, c);
                    if let (Some(u), Some(alvo)) = (&self.usos, self.pilha.last()) {
                        u.campo(alvo, &nome, false);
                    }
                    salvar!();
                    self.span_atual = proto.spans[ip - 1];
                    if dinamico(&proto, ip) {
                        let alvo = self.pilha.last().unwrap_or(&Valor::Nulo);
                        tentar!(self.conferir_visibilidade(alvo, &nome, proto.classe));
                    }
                    tentar!(self.obter_membro(&nome));
                    restaurar!();
                }
                Op::GuardaNome(c) => {
                    self.contadores.atribuicoes += 1;
                    let nome = texto_constante(&proto, c);
                    if let Some(u) = &self.usos {
                        u.campo(&self.pilha[self.pilha.len() - 2], &nome, true);
                    }
                    salvar!();
                    self.span_atual = proto.spans[ip - 1];
                    if dinamico(&proto, ip) {
                        let alvo = &self.pilha[self.pilha.len() - 2];
                        tentar!(self.conferir_visibilidade(alvo, &nome, proto.classe));
                        self.real_no_campo(&nome);
                    }
                    tentar!(self.guardar_membro(&nome));
                }
                Op::ChamaMetodoNome(c, n) => {
                    let nome = texto_constante(&proto, c);
                    let n = self.contagem(n);
                    salvar!();
                    self.span_atual = proto.spans[ip - 1];
                    if dinamico(&proto, ip) {
                        let alvo = &self.pilha[self.pilha.len() - n - 1];
                        tentar!(self.conferir_visibilidade(alvo, &nome, proto.classe));
                    }
                    tentar!(self.chamar_metodo_nome(&nome, n));
                    restaurar!();
                }
                Op::ChamaSuper(c, n) => {
                    let nome = texto_constante(&proto, c);
                    let n = self.contagem(n);
                    salvar!();
                    self.span_atual = proto.spans[ip - 1];
                    tentar!(self.chamar_super(&nome, n));
                    restaurar!();
                }
                Op::ChamaConstrutor(c, n) => {
                    let nome = texto_constante(&proto, c);
                    let n = self.contagem(n);
                    salvar!();
                    self.span_atual = proto.spans[ip - 1];
                    match self.pilha[self.pilha.len() - n - 1].clone() {
                        Valor::Classe(cl) => tentar!(self.construir_com(cl, n, &nome)),
                        outro => tentar!(self.chamar_valor(outro, n)),
                    }
                    restaurar!();
                }
                Op::CampoObjeto(i) => {
                    let v = self.pop();
                    match &v {
                        Valor::Objeto(o) => {
                            let x = o
                                .campos
                                .borrow()
                                .get(i as usize)
                                .cloned()
                                .unwrap_or(Valor::Nulo);
                            self.pilha.push(x);
                        }
                        _ => self.pilha.push(Valor::Nulo),
                    }
                }
                Op::TestaVariante(i) => {
                    let v = self.pop();
                    let r = matches!(&v, Valor::Objeto(o) if o.variante == Some(i));
                    self.pilha.push(Valor::Logico(r));
                }
                Op::EClasse(g) => {
                    let v = self.pop();
                    let r = matches!(&v, Valor::Objeto(o) if o.classe.ancestrais.contains(&g));
                    self.pilha.push(Valor::Logico(r));
                }
                Op::EhTipo(t) => {
                    let v = self.pop();
                    let r = match t {
                        0 => matches!(v, Valor::Inteiro(_)),
                        1 => matches!(v, Valor::Real(_)),
                        2 => matches!(v, Valor::Texto(_)),
                        3 => matches!(v, Valor::Logico(_)),
                        4 => matches!(v, Valor::Caractere(_)),
                        5 => matches!(v, Valor::Vetor(_)),
                        6 => matches!(v, Valor::Dicionario(_)),
                        7 => matches!(v, Valor::Tupla(_)),
                        8 => matches!(v, Valor::Conjunto(_)),
                        9 => matches!(v, Valor::Nulo),
                        10 => matches!(v, Valor::Funcao(_) | Valor::Nativa(_) | Valor::Memo(_)),
                        _ => false,
                    };
                    self.pilha.push(Valor::Logico(r));
                }
                Op::Tente(d) => self.novo_tratador(d as usize),
                Op::FimTente => {
                    self.tratadores.pop();
                }
                Op::Falhar | Op::Relancar => {
                    let v = self.pop();
                    let e = self.erro_lancado(v, op == Op::Relancar);
                    erro!(e);
                }
                Op::NovoConjunto(n) => {
                    let itens = self.pilha.split_off(self.pilha.len() - n as usize);
                    let pares = itens.into_iter().map(|k| (k, Valor::Nulo)).collect();
                    salvar!();
                    let d = tentar!(self.dic_de_pares(pares));
                    self.pilha.push(Valor::Conjunto(d));
                }
                Op::ContaTroca => self.contadores.trocas += 1,
                Op::Fatia => {
                    self.contadores.acessos += 1;
                    let passo = self.pop();
                    let fim = self.pop();
                    let inicio = self.pop();
                    let c = self.pop();
                    if let Some(u) = &self.usos {
                        u.fatia(&c, fatia::lidas(&c, &inicio, &fim, &passo).into_iter());
                    }
                    let r = tentar!(fatia::fatiar(&c, &inicio, &fim, &passo));
                    self.pilha.push(r);
                }
                Op::Desestruturar(n, resto) => {
                    let v = self.pop();
                    let partes = tentar!(desestruturar::separar(&v, n as usize, resto));
                    self.contadores.acessos += n as u64;
                    self.pilha.extend(partes.into_iter().rev());
                }
                Op::TestaTamanho(n, t) => {
                    let v = self.pop();
                    let r = match (&v, t) {
                        (Valor::Vetor(x), 0) => x.borrow().len() == n as usize,
                        (Valor::Vetor(x), 1) => x.borrow().len() >= n as usize,
                        (Valor::Tupla(x), 2) => x.len() == n as usize,
                        _ => false,
                    };
                    self.pilha.push(Valor::Logico(r));
                }
                Op::ElementoSeq(i) => {
                    self.contadores.acessos += 1;
                    let v = self.pop();
                    let x = match &v {
                        Valor::Vetor(x) => {
                            let x = x.borrow();
                            let k = if i < 0 {
                                x.len() as i64 + i as i64
                            } else {
                                i as i64
                            };
                            usize::try_from(k).ok().and_then(|k| x.get(k).cloned())
                        }
                        _ => None,
                    };
                    self.pilha.push(x.unwrap_or(Valor::Nulo));
                }
                Op::RestoVetor(a, b) => {
                    let v = self.pop();
                    let r = match &v {
                        Valor::Vetor(x) => {
                            let x = x.borrow();
                            let fim = x.len().saturating_sub(b as usize);
                            let ini = (a as usize).min(fim);
                            x[ini..fim].to_vec()
                        }
                        _ => Vec::new(),
                    };
                    self.pilha.push(Valor::vetor(r));
                }
                Op::Memorizar => {
                    let f = self.pop();
                    self.pilha.push(poo::memorizar(f));
                }
                Op::ImportarModulo => {
                    let chave = self.pop();
                    let chave = match &chave {
                        Valor::Texto(t) => t.to_string(),
                        v => v.exibir(&self.nomes_nativas),
                    };
                    let v = self.importar_modulo(&chave)?;
                    self.pilha.push(v);
                }
            }
        }
    }
}

/// As globais e a pilha saem pela fila de liberação: estruturas longas
/// guardadas em variáveis não estouram a pilha do Rust no fim do programa.
/// Os ciclos que o programa deixou são coletados na hora, para não ficarem
/// para a próxima execução na mesma linha (editor, servidor de linguagem).
impl Drop for Vm {
    fn drop(&mut self) {
        memoria::soltar_todos(std::mem::take(&mut self.globais));
        memoria::soltar_todos(std::mem::take(&mut self.pilha));
        if coletor::candidatos_pendentes() > 0 {
            coletor::coletar(false);
        }
    }
}

fn texto_constante(proto: &Proto, c: u32) -> Txt {
    match &proto.constantes[c as usize] {
        Constante::Texto(t) => t.clone(),
        _ => Txt::from(""),
    }
}

impl ErroExec {
    pub fn new_tipo(msg: impl Into<String>) -> Self {
        ErroExec::novo("E3011", msg)
    }
}

/// Confere se o valor cabe no tipo com tamanho (`byte`, `int`, `float`...).
/// `profundidade` diz quantos níveis de vetor percorrer até os elementos.
pub fn conferir_faixa(v: &Valor, largura: u8, profundidade: u8) -> Result<(), ErroExec> {
    use gandr_diagnosticos::numeros::{estouro_inteiro, estouro_real, Largura};
    let Some(l) = Largura::do_codigo(largura) else {
        return Ok(());
    };
    match v {
        Valor::Vetor(itens) if profundidade > 0 => {
            for item in itens.borrow().iter() {
                conferir_faixa(item, largura, profundidade - 1)?;
            }
            Ok(())
        }
        Valor::Inteiro(n) if profundidade == 0 && !l.eh_real() && !l.cabe_inteiro(*n) => {
            let (m, ex, su) = estouro_inteiro(l, *n);
            Err(ErroExec::novo("E3026", m).explicando(ex).sugerindo(su))
        }
        Valor::Real(x) if profundidade == 0 && l.eh_real() && !l.cabe_real(*x) => {
            let (m, ex, su) = estouro_real(*x);
            Err(ErroExec::novo("E3026", m).explicando(ex).sugerindo(su))
        }
        _ => Ok(()),
    }
}

pub fn estouro() -> ErroExec {
    ErroExec::novo("E3001", "estouro de inteiro: o resultado não cabe em 64 bits")
        .explicando("inteiros do Gandr vão de -9223372036854775808 a 9223372036854775807; o Gandr para em vez de dar um resultado errado")
        .sugerindo("se precisa de números maiores, use inteiroGrande (literal com sufixo g, como 10g) ou real (perde precisão)")
}

fn mib(bytes: usize) -> String {
    let m = bytes as f64 / (1024.0 * 1024.0);
    if m >= 1024.0 {
        format!("{} GiB", formatar_numero(m / 1024.0, 1))
    } else if m >= 10.0 {
        format!("{m:.0} MiB")
    } else {
        format!("{} MiB", formatar_numero(m, 1))
    }
}

const EXPLICA_MEMORIA: &str = "costuma ser um laço que acrescenta elementos sem parar, ou uma estrutura muito maior do que o problema precisa";
const SUGERE_MEMORIA: &str =
    "confira a condição de parada dos laços e se os vetores crescem só o necessário";

/// O programa passou do limite de memória.
pub fn erro_memoria(limite: usize, usada: usize) -> ErroExec {
    ErroExec::novo(
        "E3023",
        format!(
            "o programa passou do limite de memória ({}; chegou a {}) e foi interrompido",
            mib(limite),
            mib(usada)
        ),
    )
    .explicando(EXPLICA_MEMORIA)
    .sugerindo(SUGERE_MEMORIA)
}

/// O programa passou do limite de tempo.
pub fn erro_tempo(limite: std::time::Duration) -> ErroExec {
    let ms = limite.as_millis();
    let texto = if ms.is_multiple_of(1000) {
        let s = ms / 1000;
        format!("{s} segundo{}", if s == 1 { "" } else { "s" })
    } else {
        format!("{ms} ms")
    };
    ErroExec::novo(
        "E3024",
        format!("o programa passou do limite de tempo ({texto}) e foi interrompido"),
    )
    .explicando("pode ser um laço que nunca termina, um algoritmo lento demais para a entrada ou uma espera longa com `tempo.dormir`")
    .sugerindo("confira a condição de parada dos laços e tire as esperas que o exercício não pede")
}

/// A posição do parâmetro que fica com os argumentos que sobram (o último, se
/// for `...nome`).
fn ultimo_parametro(p: &Proto) -> usize {
    if p.variadico {
        p.aridade as usize - 1
    } else {
        usize::MAX
    }
}

/// Os limites da execução (passos, memória, tempo) param o programa: um
/// `tente` não os trata.
/// A instrução que acabou de ser lida (em `ip - 1`) acessa um membro de um
/// valor `qualquer`?
fn dinamico(proto: &Proto, ip: usize) -> bool {
    !proto.dinamicos.is_empty() && proto.dinamicos.binary_search(&(ip as u32 - 1)).is_ok()
}

pub fn erro_de_limite(codigo: &str) -> bool {
    matches!(codigo, "E3021" | "E3022" | "E3023" | "E3024" | "E0000")
}

pub(crate) fn chave_invalida(k: &Valor) -> ErroExec {
    ErroExec::novo(
        "E3011",
        format!("{} não pode ser chave de dicionário", k.nome_tipo()),
    )
    .sugerindo("use inteiro, texto, caractere, lógico ou tupla desses como chave")
}

pub(crate) fn divisao_por_zero() -> ErroExec {
    ErroExec::novo("E3002", "divisão por zero")
        .sugerindo("confira se o divisor é diferente de zero antes de dividir")
}

pub fn aritmetica(op: Op, a: &Valor, b: &Valor) -> Resultado<Valor> {
    use Valor::*;
    let nomes = || format!("{} e {}", a.nome_tipo(), b.nome_tipo());
    let simbolo = match op {
        Op::Soma => "+",
        Op::Sub => "-",
        Op::Mul => "*",
        Op::Div => "/",
        Op::DivInt => "\\",
        Op::Resto => "%",
        Op::Pot => "**",
        Op::BitE => "&",
        Op::BitOu => "|",
        Op::BitXou => "^",
        Op::DeslEsq => "<<",
        _ => ">>",
    };
    let erro_tipo = || {
        ErroExec::new_tipo(format!(
            "o operador `{simbolo}` não funciona entre {}",
            nomes()
        ))
    };
    if let Some(r) = exatos::aritmetica(op, a, b) {
        return r;
    }
    Ok(match (op, a, b) {
        (Op::Soma, Inteiro(x), Inteiro(y)) => Inteiro(x.checked_add(*y).ok_or_else(estouro)?),
        (Op::Sub, Inteiro(x), Inteiro(y)) => Inteiro(x.checked_sub(*y).ok_or_else(estouro)?),
        (Op::Mul, Inteiro(x), Inteiro(y)) => Inteiro(x.checked_mul(*y).ok_or_else(estouro)?),
        (Op::Soma, Texto(x), Texto(y)) => Valor::texto_concatenado(x, y),
        (Op::Soma, Vetor(x), Vetor(y)) => {
            let mut v = x.borrow().to_vec();
            v.extend(y.borrow().iter().cloned());
            Valor::vetor(v)
        }
        // `/` entre dois inteiros é a divisão inteira (trunca em direção a zero), como em C# e Java
        (Op::Div | Op::DivInt, Inteiro(x), Inteiro(y)) => {
            if *y == 0 {
                return Err(divisao_por_zero());
            }
            Inteiro(x.checked_div(*y).ok_or_else(estouro)?)
        }
        (Op::Div, _, _) => {
            let (Some(x), Some(y)) = (a.como_real(), b.como_real()) else {
                return Err(erro_tipo());
            };
            if y == 0.0 {
                return Err(divisao_por_zero());
            }
            Real(x / y)
        }
        (Op::Resto, Inteiro(x), Inteiro(y)) => {
            if *y == 0 {
                return Err(divisao_por_zero());
            }
            Inteiro(x.checked_rem(*y).unwrap_or(0))
        }
        (Op::Pot, Inteiro(x), Inteiro(y)) => {
            if *y < 0 {
                return Err(
                    ErroExec::novo("E3004", "expoente negativo em potência de inteiros")
                        .explicando("2 ** -1 é 0,5, que não é inteiro")
                        .sugerindo("use um real na base: 2.0 ** -1"),
                );
            }
            let e = u32::try_from(*y).map_err(|_| estouro())?;
            Inteiro(x.checked_pow(e).ok_or_else(estouro)?)
        }
        (Op::Soma | Op::Sub | Op::Mul | Op::Resto | Op::Pot, _, _) => {
            let (Some(x), Some(y)) = (a.como_real(), b.como_real()) else {
                return Err(erro_tipo());
            };
            Real(match op {
                Op::Soma => x + y,
                Op::Sub => x - y,
                Op::Mul => x * y,
                Op::Resto => {
                    if y == 0.0 {
                        return Err(divisao_por_zero());
                    }
                    x % y
                }
                _ => x.powf(y),
            })
        }
        (Op::BitE, Inteiro(x), Inteiro(y)) => Inteiro(x & y),
        (Op::BitOu, Inteiro(x), Inteiro(y)) => Inteiro(x | y),
        (Op::BitXou, Inteiro(x), Inteiro(y)) => Inteiro(x ^ y),
        (Op::DeslEsq, Inteiro(x), Inteiro(y)) => Inteiro(x << casas(*y)?),
        (Op::DeslDir, Inteiro(x), Inteiro(y)) => Inteiro(x >> casas(*y)?),
        _ => return Err(erro_tipo()),
    })
}

/// Quantas casas `<<` e `>>` andam: de 0 a 63, porque o inteiro tem 64 bits.
fn casas(n: i64) -> Resultado<u32> {
    match u32::try_from(n) {
        Ok(c) if c < 64 => Ok(c),
        _ => Err(ErroExec::novo(
            "E3001",
            format!("não dá para deslocar {n} casas: o inteiro tem 64 bits"),
        )
        .explicando("`<<` e `>>` andam de 0 a 63 casas")),
    }
}

pub fn contem(colecao: &Valor, item: &Valor) -> Resultado<bool> {
    Ok(match colecao {
        Valor::Vetor(v) => v.borrow().iter().any(|x| x.igual(item)),
        Valor::Tupla(v) => v.iter().any(|x| x.igual(item)),
        Valor::Texto(t) => match item {
            Valor::Caractere(c) => t.contains(*c),
            Valor::Texto(s) => t.contains(&**s),
            v => {
                return Err(ErroExec::new_tipo(format!(
                    "não dá para procurar {} dentro de texto",
                    v.nome_tipo()
                )))
            }
        },
        Valor::Dicionario(d) | Valor::Conjunto(d) => {
            Chave::de(item).is_some_and(|k| d.borrow().contem(&k))
        }
        Valor::Intervalo(f) => match item {
            Valor::Inteiro(n) => {
                let (a, b, inc) = **f;
                *n >= a && if inc { *n <= b } else { *n < b }
            }
            _ => false,
        },
        Valor::Extra(e) => match (&**e, item) {
            (extra::Extra::Passo(p), Valor::Inteiro(n)) => p.contem(*n),
            (extra::Extra::Passo(_), _) => false,
            _ => {
                return Err(ErroExec::new_tipo(format!(
                    "`em` não procura dentro de {}",
                    colecao.nome_tipo()
                )))
            }
        },
        v => {
            return Err(ErroExec::new_tipo(format!(
                "`em` procura em coleções, não em {}",
                v.nome_tipo()
            )))
        }
    })
}

pub fn indice_fora(i: i64, n: usize, o_que: &str) -> ErroExec {
    let faixa = if n == 0 {
        format!("o {o_que} está vazio")
    } else {
        format!(
            "o {o_que} tem {n} elemento{} (posições 0 a {})",
            if n == 1 { "" } else { "s" },
            n - 1
        )
    };
    let mut e = ErroExec::novo("E3007", format!("posição {i} fora dos limites: {faixa}"));
    if i < 0 {
        e = e.sugerindo("posições começam em 0; para o último elemento use `v[v.tamanho() - 1]` ou `v.ultimo()`");
    } else if i as usize == n && n > 0 {
        e = e.sugerindo(format!(
            "a última posição é {}, porque a contagem começa em 0",
            n - 1
        ));
    }
    e
}

fn chave_ausente(k: &Valor) -> ErroExec {
    ErroExec::novo(
        "E3008",
        format!("a chave {} não existe no dicionário", k.exibir_literal(&[])),
    )
    .sugerindo("confira antes com `chave em d`, ou use `d.obter(chave, padrao)`")
}

/// Um grafema como valor: caractere se for um escalar só, texto se juntar vários
/// (letra com acento combinado, emoji com tom de pele, bandeira).
pub fn valor_de_grafema(g: &str) -> Valor {
    let mut cs = g.chars();
    match (cs.next(), cs.next()) {
        (Some(c), None) => Valor::Caractere(c),
        _ => Valor::texto(g),
    }
}

pub fn indexar(c: &Valor, i: &Valor) -> Resultado<Valor> {
    match (c, i) {
        (Valor::Vetor(v), Valor::Inteiro(n)) => {
            let v = v.borrow();
            if *n < 0 || *n as usize >= v.len() {
                return Err(indice_fora(*n, v.len(), "vetor"));
            }
            Ok(v[*n as usize].clone())
        }
        (Valor::Texto(t), Valor::Inteiro(n)) => {
            // posições contam grafemas: "e\u{301}"[0] é o "é" inteiro
            let g = gandr_diagnosticos::grafemas::grafemas(t);
            if *n >= 0 {
                if let Some(x) = g.get(*n as usize) {
                    return Ok(valor_de_grafema(x));
                }
            }
            Err(indice_fora(*n, g.len(), "texto"))
        }
        (Valor::Dicionario(d), k) => {
            let Some(chave) = Chave::de(k) else {
                return Err(chave_invalida(k));
            };
            match d.borrow().obter(&chave) {
                Some(v) => Ok(v.clone()),
                None => Err(chave_ausente(k)),
            }
        }
        (Valor::Nulo, _) => Err(ErroExec::novo("E3010", "acesso com [ ] num valor nulo")),
        (Valor::Nativo(n), i) => n.indice(i).unwrap_or_else(|| {
            Err(ErroExec::new_tipo(format!(
                "não dá para acessar {} com um índice {}",
                n.nome_tipo(),
                i.nome_tipo()
            )))
        }),
        (c, i) => Err(ErroExec::new_tipo(format!(
            "não dá para acessar {} com um índice {}",
            c.nome_tipo(),
            i.nome_tipo()
        ))),
    }
}

pub fn guardar_indice(c: &Valor, i: &Valor, v: Valor) -> Resultado<()> {
    match (c, i) {
        (Valor::Vetor(vet), Valor::Inteiro(n)) => {
            let mut vet = vet.borrow_mut();
            if *n < 0 || *n as usize >= vet.len() {
                let mut e = indice_fora(*n, vet.len(), "vetor");
                if *n as usize == vet.len() {
                    e = e.sugerindo("para acrescentar no fim use v.adicionar(valor)");
                }
                return Err(e);
            }
            vet[*n as usize] = v;
            Ok(())
        }
        (Valor::Dicionario(d), k) => {
            let Some(chave) = Chave::de(k) else {
                return Err(chave_invalida(k));
            };
            d.borrow_mut().inserir(chave, k.clone(), v);
            Ok(())
        }
        (Valor::Texto(_), _) => Err(ErroExec::new_tipo(
            "textos não podem ser alterados por posição",
        )),
        (Valor::Nativo(n), i) => match n.guardar(i, v) {
            Some(r) => r,
            None => Err(ErroExec::new_tipo(format!(
                "não dá para guardar com [ ] em {}",
                n.nome_tipo()
            ))),
        },
        (c, _) => Err(ErroExec::new_tipo(format!(
            "não dá para guardar com [ ] em {}",
            c.nome_tipo()
        ))),
    }
}
