//! O editor do Gandr como app de computador.
//!
//! A janela mostra a mesma interface do editor web (web/dist). No navegador
//! ela fala com o gandr.wasm em Web Workers; aqui fala com o núcleo nativo
//! pelos comandos abaixo, com as mesmas operações (web/chamadas.js) e as
//! mesmas respostas (gandr_web::despachar).

pub mod canais;
pub mod chatgpt;
pub mod claude_code;
#[cfg(feature = "e2e")]
mod e2e;
pub mod ia;
pub mod iniciais;
#[cfg(target_os = "linux")]
mod links;
pub mod navegador;
pub mod painel;
pub mod pastas;
mod versao;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;

use canais::Canal;
use gandr_web::despachar::Chamada;
use iniciais::{Inicial, Pedido};
use pastas::{Gravacao, Gravar, PastaAberta, Permitidas, Remover};

/// Muda a cada montagem de web/dist (build.rs), para o Cargo recompilar o app
/// com a página nova embutida.
const _MARCA_DA_PAGINA: &str = env!("GANDR_MARCA_DA_PAGINA");

/// Evento que avisa a página de que o programa pediu uma linha.
pub const PEDIR_ENTRADA: &str = "gandr-pedir-entrada";
/// Evento que leva à página um pedaço da saída em fluxo.
pub const SAIDA: &str = "gandr-saida";
/// Evento que avisa a página de que o sistema mandou abrir arquivos.
pub const ABRIR: &str = "gandr-abrir";
/// Evento que mostra na janela o pedido de um editor aberto no navegador.
pub const LIGAR: &str = "gandr-ligar-navegador";
/// Evento que avisa a página de que uma conta de IA mudou por fora dela.
pub const CONTAS: &str = "gandr-contas";

/// Arquivos, pastas e links que o sistema mandou abrir e a página ainda não pegou.
struct Pendentes(Mutex<Vec<Pedido>>);

fn trazer_a_janela(app: &AppHandle) {
    if let Some(j) = app.get_webview_window("main") {
        let _ = j.unminimize();
        let _ = j.show();
        let _ = j.set_focus();
    }
}

/// Guarda os pedidos, avisa a página e traz a janela para a frente.
fn receber(app: &AppHandle, pedidos: Vec<Pedido>) {
    trazer_a_janela(app);
    if pedidos.is_empty() {
        return;
    }
    app.state::<Pendentes>().0.lock().unwrap().extend(pedidos);
    let _ = app.emit(ABRIR, ());
}

#[derive(Clone, Serialize)]
struct PedidoDeEntrada<'a> {
    canal: &'a str,
    saida: &'a str,
}

#[derive(Clone, Serialize)]
struct PedacoDaSaida<'a> {
    canal: &'a str,
    tipo: u32,
    texto: &'a str,
}

pub struct Canais {
    execucao: Canal,
    auxiliar: Canal,
    terminal: Canal,
    /// Os exemplos do Aprender rodam no próprio canal: rodar um deles não para o programa do editor.
    aprender: Canal,
}

impl Canais {
    pub fn novos(avisar: canais::Avisar) -> Canais {
        Canais::com_transmissor(avisar, Arc::new(|_, _, _| {}))
    }

    pub fn com_transmissor(avisar: canais::Avisar, transmitir: canais::Transmitir) -> Canais {
        Canais {
            execucao: Canal::com_transmissor("execução", avisar.clone(), transmitir),
            auxiliar: Canal::novo("auxiliar", avisar.clone()),
            terminal: Canal::novo("terminal", avisar.clone()),
            aprender: Canal::novo("aprender", avisar),
        }
    }

    fn canal(&self, nome: &str) -> Result<&Canal, String> {
        match nome {
            "execução" => Ok(&self.execucao),
            "auxiliar" => Ok(&self.auxiliar),
            "terminal" => Ok(&self.terminal),
            "aprender" => Ok(&self.aprender),
            _ => Err(format!("canal desconhecido: {nome}")),
        }
    }
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn gandr_chamar(
    canais: State<'_, Canais>,
    canal: String,
    nome: String,
    textos: Vec<String>,
    numeros: Vec<f64>,
    semente: Option<f64>,
    perguntar: bool,
    transmitir: Option<bool>,
) -> Result<String, String> {
    let resposta = canais.canal(&canal)?.enviar_transmitindo(
        Chamada {
            nome,
            textos,
            numeros,
            semente,
        },
        perguntar,
        transmitir.unwrap_or(false),
    );
    tauri::async_runtime::spawn_blocking(move || resposta.recv())
        .await
        .map_err(|e| e.to_string())?
        .map_err(|_| "o canal fechou sem responder".to_string())?
}

#[tauri::command]
fn gandr_parar(canais: State<'_, Canais>, canal: String) -> Result<(), String> {
    canais.canal(&canal)?.parar();
    Ok(())
}

#[tauri::command]
fn gandr_responder_entrada(
    canais: State<'_, Canais>,
    canal: String,
    linha: Option<String>,
) -> Result<bool, String> {
    Ok(canais.canal(&canal)?.responder_entrada(linha))
}

/// Salva um arquivo onde o aluno escolher (o "baixar" do navegador).
/// Devolve o caminho, ou nada se ele cancelou.
#[tauri::command]
async fn salvar_como(
    app: AppHandle,
    nome: String,
    conteudo: Vec<u8>,
) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let Some(destino) = app
            .dialog()
            .file()
            .set_file_name(&nome)
            .blocking_save_file()
        else {
            return Ok(None);
        };
        let caminho = destino.into_path().map_err(|e| e.to_string())?;
        std::fs::write(&caminho, conteudo).map_err(|e| format!("{}: {e}", caminho.display()))?;
        Ok(Some(caminho.to_string_lossy().into_owned()))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Onde a saída do programa vai ser gravada (escolhido pelo aluno).
struct DestinoDaSaida(Mutex<Option<PathBuf>>);

/// Pergunta onde salvar a saída do programa. Ela vai depois aos pedaços por
/// `gravar_saida`, que só escreve no arquivo escolhido aqui: uma saída de
/// dezenas de megabytes não cabe bem numa chamada só.
#[tauri::command]
async fn escolher_destino_da_saida(
    app: AppHandle,
    nome: String,
    destino: State<'_, DestinoDaSaida>,
) -> Result<Option<String>, String> {
    let d = app.clone();
    let escolhido = tauri::async_runtime::spawn_blocking(move || {
        d.dialog().file().set_file_name(&nome).blocking_save_file()
    })
    .await
    .map_err(|e| e.to_string())?;
    let Some(escolhido) = escolhido else {
        *destino.0.lock().unwrap() = None;
        return Ok(None);
    };
    let caminho = escolhido.into_path().map_err(|e| e.to_string())?;
    std::fs::write(&caminho, b"").map_err(|e| format!("{}: {e}", caminho.display()))?;
    let texto = caminho.to_string_lossy().into_owned();
    *destino.0.lock().unwrap() = Some(caminho);
    Ok(Some(texto))
}

/// Acrescenta um pedaço da saída ao arquivo escolhido.
#[tauri::command]
fn gravar_saida(texto: String, destino: State<'_, DestinoDaSaida>) -> Result<(), String> {
    use std::io::Write;
    let guardado = destino.0.lock().unwrap();
    let Some(caminho) = guardado.as_ref() else {
        return Err("nenhum arquivo escolhido".into());
    };
    std::fs::OpenOptions::new()
        .append(true)
        .open(caminho)
        .and_then(|mut f| f.write_all(texto.as_bytes()))
        .map_err(|e| format!("{}: {e}", caminho.display()))
}

/// Abre uma pasta do computador como projeto.
#[tauri::command]
async fn abrir_pasta(
    app: AppHandle,
    permitidas: State<'_, Mutex<Permitidas>>,
) -> Result<Option<PastaAberta>, String> {
    let d = app.clone();
    let escolhida =
        tauri::async_runtime::spawn_blocking(move || d.dialog().file().blocking_pick_folder())
            .await
            .map_err(|e| e.to_string())?;
    let Some(escolhida) = escolhida else {
        return Ok(None);
    };
    let raiz = escolhida.into_path().map_err(|e| e.to_string())?;
    permitidas.lock().unwrap().permitir(&raiz);
    pastas::ler_pasta(&raiz).map(Some)
}

/// Lê de novo uma pasta já aberta (ao reabrir o projeto depois de fechar o app).
#[tauri::command]
fn ler_pasta(
    permitidas: State<'_, Mutex<Permitidas>>,
    raiz: String,
) -> Result<PastaAberta, String> {
    let raiz = permitidas.lock().unwrap().conferir(&raiz)?;
    pastas::ler_pasta(&raiz)
}

#[tauri::command]
fn gravar_pasta(
    permitidas: State<'_, Mutex<Permitidas>>,
    raiz: String,
    gravar: Vec<Gravar>,
    remover: Vec<Remover>,
) -> Result<Gravacao, String> {
    let raiz = permitidas.lock().unwrap().conferir(&raiz)?;
    Ok(pastas::gravar_pasta(&raiz, &gravar, &remover))
}

/// Os arquivos, pastas e links que o sistema mandou abrir desde a última chamada.
#[tauri::command]
fn arquivos_iniciais(
    pendentes: State<'_, Pendentes>,
    permitidas: State<'_, Mutex<Permitidas>>,
) -> Vec<Inicial> {
    let pedidos = std::mem::take(&mut *pendentes.0.lock().unwrap());
    iniciais::abrir(&pedidos, &mut permitidas.lock().unwrap())
}

// ===== ajuda da IA ===============================================================================

/// Os últimos quatro caracteres da chave guardada para o provedor (nunca a chave).
#[tauri::command]
fn ia_chave(ia: State<'_, ia::Ia>, provedor: String) -> Result<Option<String>, String> {
    Ok(ia.cofre.ler(&provedor)?.map(|c| ia::final_da_chave(&c)))
}

/// Guarda a chave no cofre do sistema.
#[tauri::command]
fn ia_chave_gravar(
    ia: State<'_, ia::Ia>,
    provedor: String,
    chave: String,
) -> Result<String, String> {
    if gandr_cli::ia::provedor(&provedor).is_none() {
        return Err("provedor desconhecido".into());
    }
    let chave = ia::chave_valida(&chave)?;
    ia.cofre.gravar(&provedor, &chave)?;
    Ok(ia::final_da_chave(&chave))
}

#[tauri::command]
fn ia_chave_apagar(ia: State<'_, ia::Ia>, provedor: String) -> Result<(), String> {
    ia.cofre.apagar(&provedor)
}

// ===== painel do professor ===================================================

/// Liga o app ao servidor do painel (endereço e chave no cofre).
#[tauri::command]
async fn painel_conectar(
    ia: State<'_, ia::Ia>,
    endereco: String,
    chave: String,
) -> Result<String, String> {
    painel::conectar(ia.cofre.as_ref(), &endereco, &chave).await
}

#[tauri::command]
fn painel_estado(ia: State<'_, ia::Ia>) -> String {
    painel::estado(ia.cofre.as_ref())
}

#[tauri::command]
fn painel_desconectar(ia: State<'_, ia::Ia>) -> Result<(), String> {
    painel::desconectar(ia.cofre.as_ref())
}

#[tauri::command]
async fn painel_chamar(
    ia: State<'_, ia::Ia>,
    metodo: String,
    rota: String,
    corpo: Option<String>,
) -> Result<painel::Resposta, String> {
    painel::chamar(ia.cofre.as_ref(), &metodo, &rota, corpo).await
}

#[tauri::command]
async fn painel_baixar(ia: State<'_, ia::Ia>, rota: String) -> Result<Vec<u8>, String> {
    painel::baixar(ia.cofre.as_ref(), &rota).await
}

/// Rascunho de exercício pela IA do app (também pela conta do plano).
#[tauri::command]
async fn painel_ia_exercicio(ia: State<'_, ia::Ia>, pedido: String) -> Result<String, String> {
    Ok(painel::ia_exercicio(&ia, &pedido).await)
}

/// Pede a explicação ao provedor (recusa no modo prova, sem abrir conexão).
#[tauri::command]
async fn ia_pedir(ia: State<'_, ia::Ia>, pedido: String) -> Result<String, String> {
    Ok(ia::pedir(&ia.prova, ia.cofre.as_ref(), &ia.chatgpt, &pedido).await)
}

#[tauri::command]
async fn ia_modelos(
    ia: State<'_, ia::Ia>,
    provedor: String,
    endereco: String,
) -> Result<String, String> {
    Ok(ia::modelos(
        &ia.prova,
        ia.cofre.as_ref(),
        &ia.chatgpt,
        &provedor,
        &endereco,
    )
    .await)
}

/// A conta do ChatGPT guardada, sem rede.
#[tauri::command]
fn ia_chatgpt_estado(ia: State<'_, ia::Ia>) -> String {
    ia.chatgpt.estado(ia.cofre.as_ref())
}

/// Entra com a conta do ChatGPT pelo navegador do sistema.
#[tauri::command]
async fn ia_chatgpt_entrar(ia: State<'_, ia::Ia>, outra: bool) -> Result<String, String> {
    Ok(ia.chatgpt.entrar(&ia.prova, ia.cofre.as_ref(), outra).await)
}

/// Para a espera da volta do navegador.
#[tauri::command]
fn ia_chatgpt_cancelar(ia: State<'_, ia::Ia>) {
    ia.chatgpt.cancelar();
}

#[tauri::command]
async fn ia_chatgpt_sair(ia: State<'_, ia::Ia>) -> Result<(), String> {
    ia.chatgpt.sair(&ia.prova, ia.cofre.as_ref()).await
}

/// Abre a página de uso do plano nas configurações do ChatGPT.
#[tauri::command]
fn ia_chatgpt_uso() -> Result<(), String> {
    chatgpt::abrir_no_navegador(chatgpt::GERENCIAR_USO)
}

/// Como o Claude Code deste computador entrou.
#[tauri::command]
async fn ia_claude_code_estado(ia: State<'_, ia::Ia>) -> Result<String, String> {
    Ok(claude_code::estado(&ia.prova).await)
}

/// Liga o modo prova (a página chama ao abrir um exercício de prova).
#[tauri::command]
fn ia_prova(ia: State<'_, ia::Ia>, exercicio: String) -> bool {
    ia.prova.ligar(&exercicio);
    true
}

/// O modo prova está ligado (pela linha de comando, pelo ambiente ou por um exercício).
#[tauri::command]
fn ia_prova_estado(ia: State<'_, ia::Ia>) -> bool {
    ia.prova.ativa()
}

/// O número da versão nova, se saiu uma. O app de teste não usa a rede.
#[tauri::command]
async fn versao_nova(ia: State<'_, ia::Ia>) -> Result<Option<String>, String> {
    if cfg!(feature = "e2e") {
        return Ok(None);
    }
    Ok(versao::procurar(&ia.prova, versao::PAGINA, env!("CARGO_PKG_VERSION")).await)
}

/// Abre a página de lançamentos no navegador do sistema.
#[tauri::command]
fn versao_nova_abrir() -> Result<(), String> {
    chatgpt::abrir_no_navegador(versao::PAGINA)
}

/// Abre no navegador do sistema a página de relatos do Gandr, já preenchida
/// (web/ui/src/relato.ts). Qualquer outro endereço é recusado.
#[tauri::command]
fn abrir_relato(endereco: String) -> Result<(), String> {
    if !endereco.starts_with("https://github.com/gabrielandre-math/gandr/issues/new?") {
        return Err("endereço recusado".into());
    }
    chatgpt::abrir_no_navegador(&endereco)
}

// ===== as contas para o editor no navegador ======================================================

#[derive(Clone, Serialize)]
struct PedidoDeLigar<'a> {
    pergunta: &'a str,
    codigo: &'a str,
    origem: &'a str,
}

/// O app de verdade por trás do servidor do navegador.
struct Janela(AppHandle);

impl navegador::App for Janela {
    fn em_prova(&self) -> bool {
        self.0.state::<ia::Ia>().prova.ativa()
    }
    fn perguntar(&self, pergunta: &str, codigo: &str, origem: &str) {
        trazer_a_janela(&self.0);
        let _ = self.0.emit(
            LIGAR,
            PedidoDeLigar {
                pergunta,
                codigo,
                origem,
            },
        );
    }
    fn desistir(&self, pergunta: &str) {
        let _ = self.0.emit(
            LIGAR,
            PedidoDeLigar {
                pergunta,
                codigo: "",
                origem: "",
            },
        );
    }
    fn chatgpt(&self) -> String {
        let ia = self.0.state::<ia::Ia>();
        ia.chatgpt.estado(ia.cofre.as_ref())
    }
    fn chatgpt_entrar(&self, outra: bool) -> String {
        let ia = self.0.state::<ia::Ia>();
        let r =
            tauri::async_runtime::block_on(ia.chatgpt.entrar(&ia.prova, ia.cofre.as_ref(), outra));
        // a tela do app mostra a mesma conta
        let _ = self.0.emit(CONTAS, ());
        r
    }
    fn chatgpt_cancelar(&self) {
        self.0.state::<ia::Ia>().chatgpt.cancelar();
    }
    fn chatgpt_sair(&self) -> String {
        let ia = self.0.state::<ia::Ia>();
        let r = tauri::async_runtime::block_on(ia.chatgpt.sair(&ia.prova, ia.cofre.as_ref()));
        let _ = self.0.emit(CONTAS, ());
        match r {
            Ok(()) => "{}".into(),
            Err(e) => ia::erro("cofre", e).json().escrever(),
        }
    }
    fn claude(&self) -> String {
        let ia = self.0.state::<ia::Ia>();
        tauri::async_runtime::block_on(claude_code::estado(&ia.prova))
    }
    fn modelos(&self, provedor: &str) -> String {
        let ia = self.0.state::<ia::Ia>();
        tauri::async_runtime::block_on(ia::modelos(
            &ia.prova,
            ia.cofre.as_ref(),
            &ia.chatgpt,
            provedor,
            "",
        ))
    }
    fn pedir(&self, pedido: &str) -> String {
        let ia = self.0.state::<ia::Ia>();
        tauri::async_runtime::block_on(ia::pedir(&ia.prova, ia.cofre.as_ref(), &ia.chatgpt, pedido))
    }
}

/// A resposta da pessoa ao pedido de um editor no navegador.
#[tauri::command]
fn navegador_responder(
    nav: State<'_, Arc<navegador::Navegador>>,
    pergunta: String,
    permitir: bool,
) -> bool {
    nav.responder(&pergunta, permitir)
}

/// Quantos navegadores podem usar as contas deste computador.
#[tauri::command]
fn navegador_quantos(nav: State<'_, Arc<navegador::Navegador>>) -> usize {
    nav.quantos()
}

#[tauri::command]
fn navegador_desligar(nav: State<'_, Arc<navegador::Navegador>>) {
    nav.desligar_todos();
}

/// O app foi aberto no modo prova (`--prova` ou `GANDR_PROVA`).
#[cfg(any(target_os = "windows", target_os = "linux"))]
fn em_prova() -> bool {
    ia::Prova::pela_linha(std::env::args(), std::env::var("GANDR_PROVA").ok(), None).ativa()
}

pub fn rodar() {
    let construtor = tauri::Builder::default();
    // No Windows e no Linux, abrir um arquivo ou um link com o app aberto começa
    // outro processo: ele passa o pedido para a janela que já existe e fecha. O
    // modo prova fica de fora, para `--prova` nunca cair numa janela com a IA.
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    let construtor = if em_prova() || cfg!(feature = "e2e") {
        construtor
    } else {
        construtor.plugin(tauri_plugin_single_instance::init(|app, args, pasta| {
            let pasta = PathBuf::from(pasta);
            receber(app, iniciais::pedidos_da_linha(args, &pasta));
        }))
    };
    #[cfg(feature = "e2e")]
    let construtor = construtor.on_page_load(e2e::ao_carregar);
    construtor
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let h = app.handle().clone();
            let avisar: canais::Avisar = Arc::new(move |canal: &str, saida: &str| {
                let _ = h.emit(PEDIR_ENTRADA, PedidoDeEntrada { canal, saida });
            });
            let h = app.handle().clone();
            let transmitir: canais::Transmitir =
                Arc::new(move |canal: &str, tipo: u32, texto: &str| {
                    let _ = h.emit(SAIDA, PedacoDaSaida { canal, tipo, texto });
                });
            app.manage(Canais::com_transmissor(avisar, transmitir));
            let arquivo = app
                .path()
                .app_data_dir()
                .ok()
                .map(|d| d.join("pastas.json"));
            app.manage(Mutex::new(Permitidas::carregar(arquivo)));
            app.manage(DestinoDaSaida(Mutex::new(None)));
            let registro = app.path().app_data_dir().ok().map(|d| d.join("prova.log"));
            app.manage(ia::Ia {
                prova: ia::Prova::pela_linha(
                    std::env::args(),
                    std::env::var("GANDR_PROVA").ok(),
                    registro,
                ),
                cofre: Box::new(ia::CofreDoSistema),
                chatgpt: chatgpt::ChatGpt::da_openai(),
            });
            app.manage(Pendentes(Mutex::new(iniciais::pedidos_da_linha(
                std::env::args(),
                &std::env::current_dir().unwrap_or_default(),
            ))));
            #[cfg(target_os = "linux")]
            if !cfg!(feature = "e2e") {
                std::thread::spawn(links::registrar);
            }
            let nav = Arc::new(navegador::Navegador::carregar(
                app.path()
                    .app_data_dir()
                    .ok()
                    .map(|d| d.join("navegadores.json")),
            ));
            app.manage(nav.clone());
            // no modo prova o editor do navegador não tem com quem falar
            if !cfg!(feature = "e2e") && !app.state::<ia::Ia>().prova.ativa() {
                navegador::servir(
                    &navegador::PORTAS,
                    nav,
                    Arc::new(Janela(app.handle().clone())),
                );
            }
            #[cfg(feature = "e2e")]
            e2e::preparar(app);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            gandr_chamar,
            gandr_parar,
            gandr_responder_entrada,
            salvar_como,
            escolher_destino_da_saida,
            gravar_saida,
            abrir_pasta,
            ler_pasta,
            gravar_pasta,
            arquivos_iniciais,
            ia_chave,
            ia_chave_gravar,
            ia_chave_apagar,
            ia_pedir,
            ia_modelos,
            ia_prova,
            ia_prova_estado,
            ia_chatgpt_estado,
            ia_chatgpt_entrar,
            ia_chatgpt_cancelar,
            ia_chatgpt_sair,
            ia_chatgpt_uso,
            ia_claude_code_estado,
            navegador_responder,
            navegador_quantos,
            navegador_desligar,
            versao_nova,
            versao_nova_abrir,
            abrir_relato,
            painel_conectar,
            painel_estado,
            painel_desconectar,
            painel_chamar,
            painel_baixar,
            painel_ia_exercicio,
            #[cfg(feature = "e2e")]
            e2e::e2e_capturar,
            #[cfg(feature = "e2e")]
            e2e::e2e_fim
        ])
        .build(tauri::generate_context!())
        .expect("o app do Gandr não abriu")
        .run(|_app, _evento| {
            // No macOS os arquivos do Finder e os links chegam por aqui, também com o app aberto.
            #[cfg(any(target_os = "macos", target_os = "ios"))]
            if let tauri::RunEvent::Opened { urls } = _evento {
                let pedidos = urls
                    .iter()
                    .filter_map(|u| match u.scheme() {
                        "file" => u.to_file_path().ok().map(Pedido::Caminho),
                        _ => Some(Pedido::Link(u.to_string())),
                    })
                    .collect();
                receber(_app, pedidos);
            }
        });
}
