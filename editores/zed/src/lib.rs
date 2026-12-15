//! Extensão do Gandr para o Zed: liga o servidor de linguagem (`gandr lsp`)
//! e o adaptador de depuração (`gandr dap`) do executável `gandr`.
//!
//! O executável é procurado na configuração do usuário
//! (`lsp.gandr.binary.path` no settings.json) e depois no PATH do projeto.

use zed_extension_api::{
    self as zed, serde_json, settings::LspSettings, DebugAdapterBinary, DebugConfig, DebugRequest,
    DebugScenario, DebugTaskDefinition, LanguageServerId, StartDebuggingRequestArguments,
    StartDebuggingRequestArgumentsRequest, Worktree,
};

const NOME: &str = "gandr";

struct Gandr;

impl Gandr {
    /// Caminho do executável: o configurado pelo usuário ou o do PATH.
    fn executavel(&self, worktree: &Worktree) -> zed::Result<String> {
        if let Ok(config) = LspSettings::for_worktree(NOME, worktree) {
            if let Some(caminho) = config.binary.and_then(|b| b.path) {
                return Ok(caminho);
            }
        }
        worktree.which(NOME).ok_or_else(|| {
            "não encontrei o executável `gandr` no PATH. Instale o Gandr ou \
             indique o caminho em lsp.gandr.binary.path no settings.json do Zed."
                .to_string()
        })
    }
}

impl zed::Extension for Gandr {
    fn new() -> Self {
        Gandr
    }

    fn language_server_command(
        &mut self,
        _id: &LanguageServerId,
        worktree: &Worktree,
    ) -> zed::Result<zed::Command> {
        let mut args = vec!["lsp".to_string()];
        if let Ok(config) = LspSettings::for_worktree(NOME, worktree) {
            if let Some(extra) = config.binary.and_then(|b| b.arguments) {
                args = extra;
            }
        }
        Ok(zed::Command {
            command: self.executavel(worktree)?,
            args,
            env: worktree.shell_env(),
        })
    }

    fn language_server_initialization_options(
        &mut self,
        _id: &LanguageServerId,
        worktree: &Worktree,
    ) -> zed::Result<Option<serde_json::Value>> {
        let config = LspSettings::for_worktree(NOME, worktree).unwrap_or_default();
        Ok(Some(config.initialization_options.unwrap_or_else(
            || serde_json::json!({ "nivel": "", "dicas": { "ativas": true } }),
        )))
    }

    fn language_server_workspace_configuration(
        &mut self,
        _id: &LanguageServerId,
        worktree: &Worktree,
    ) -> zed::Result<Option<serde_json::Value>> {
        let config = LspSettings::for_worktree(NOME, worktree).unwrap_or_default();
        Ok(config
            .settings
            .map(|valor| serde_json::json!({ "gandr": valor })))
    }

    fn get_dap_binary(
        &mut self,
        adapter_name: String,
        config: DebugTaskDefinition,
        user_provided_debug_adapter_path: Option<String>,
        worktree: &Worktree,
    ) -> Result<DebugAdapterBinary, String> {
        if adapter_name != NOME {
            return Err(format!("adaptador desconhecido: {adapter_name}"));
        }
        let comando = match user_provided_debug_adapter_path {
            Some(caminho) => caminho,
            None => self.executavel(worktree)?,
        };
        let valor: serde_json::Value =
            serde_json::from_str(&config.config).map_err(|e| e.to_string())?;
        let request = self.dap_request_kind(adapter_name, valor)?;
        Ok(DebugAdapterBinary {
            command: Some(comando),
            arguments: vec!["dap".to_string()],
            envs: worktree.shell_env(),
            cwd: Some(worktree.root_path()),
            connection: None,
            request_args: StartDebuggingRequestArguments {
                configuration: config.config,
                request,
            },
        })
    }

    fn dap_request_kind(
        &mut self,
        _adapter_name: String,
        config: serde_json::Value,
    ) -> Result<StartDebuggingRequestArgumentsRequest, String> {
        match config.get("request").and_then(|r| r.as_str()) {
            Some("launch") | None => Ok(StartDebuggingRequestArgumentsRequest::Launch),
            Some(outro) => Err(format!(
                "o depurador do Gandr só aceita `launch`, não `{outro}`"
            )),
        }
    }

    fn dap_config_to_scenario(&mut self, config: DebugConfig) -> Result<DebugScenario, String> {
        let DebugRequest::Launch(lancar) = config.request else {
            return Err("o depurador do Gandr só aceita `launch`".to_string());
        };
        let mut json = serde_json::json!({
            "request": "launch",
            "program": lancar.program,
            "args": lancar.args,
            "stopOnEntry": config.stop_on_entry.unwrap_or(false),
        });
        if let Some(pasta) = lancar.cwd {
            json["cwd"] = serde_json::Value::String(pasta);
        }
        Ok(DebugScenario {
            label: config.label,
            adapter: config.adapter,
            build: None,
            config: json.to_string(),
            tcp_connection: None,
        })
    }
}

zed::register_extension!(Gandr);
