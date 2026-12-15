//! O que o programa enxerga do mundo de fora: relógio, sorteio, arquivos,
//! variáveis do sistema e rede. A máquina pede tudo isso ao [`Ambiente`]
//! (`crate::Ambiente`), nunca direto ao sistema operacional, para que o
//! corretor, os testes e o editor web rodem a resposta isolada.
//!
//! As funções daqui são o comportamento padrão (o disco de verdade), usado
//! pelo terminal. [`Isolado`] embrulha outro ambiente e troca o disco por
//! arquivos em memória (ou recusa arquivos), não deixa ler variáveis do
//! sistema nem usar a rede, fixa a semente do sorteio e faz `tempo.dormir`
//! só adiantar o relógio, sem esperar de verdade.

use crate::{relogio, Ambiente, ErroExec, Resultado};
use std::collections::HashMap;

/// Erro E3060 de um arquivo que não pôde ser usado.
pub fn erro_arquivo(caminho: &str, e: &std::io::Error) -> ErroExec {
    let motivo = match e.kind() {
        std::io::ErrorKind::NotFound => "o arquivo não existe".to_string(),
        _ => gandr_diagnosticos::erro_sistema(e),
    };
    ErroExec::novo(
        "E3060",
        format!("não consegui usar o arquivo \"{caminho}\": {motivo}"),
    )
    .sugerindo(
        "confira o caminho; caminhos relativos partem da pasta onde o programa foi executado",
    )
}

/// Erro E3064: o ambiente não deixa usar o recurso.
pub fn erro_bloqueado(recurso: &str) -> ErroExec {
    ErroExec::novo(
        "E3064",
        format!("este ambiente não deixa usar {recurso}"),
    )
    .explicando("a correção automática, os testes e o editor web rodam o programa isolado, sem acesso ao disco nem à rede")
    .sugerindo("a entrada vem de `leia()` e a resposta sai por `escreva()`")
}

pub(crate) fn ler_do_disco(caminho: &str) -> Resultado<String> {
    std::fs::read_to_string(caminho).map_err(|e| erro_arquivo(caminho, &e))
}

pub(crate) fn gravar_no_disco(caminho: &str, texto: &str, acrescentar: bool) -> Resultado<()> {
    use std::io::Write;
    if acrescentar {
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(caminho)
            .map_err(|e| erro_arquivo(caminho, &e))?;
        f.write_all(texto.as_bytes())
            .map_err(|e| erro_arquivo(caminho, &e))
    } else {
        std::fs::write(caminho, texto.as_bytes()).map_err(|e| erro_arquivo(caminho, &e))
    }
}

pub(crate) fn existe_no_disco(caminho: &str) -> bool {
    std::path::Path::new(caminho).exists()
}

pub(crate) fn remover_do_disco(caminho: &str) -> Resultado<()> {
    std::fs::remove_file(caminho).map_err(|e| erro_arquivo(caminho, &e))
}

/// O que um ambiente isolado faz com os arquivos.
#[derive(Debug, Clone)]
pub enum Arquivos {
    /// Qualquer uso de arquivo é recusado (E3064).
    Recusados,
    /// Arquivos só em memória: o programa lê o que ele mesmo gravou (ou o
    /// que foi posto aqui antes), e nada chega ao disco.
    EmMemoria(HashMap<String, String>),
}

/// Ambiente isolado em volta de outro (que cuida da entrada e da saída).
pub struct Isolado<A: Ambiente> {
    pub interno: A,
    pub arquivos: Arquivos,
    /// Semente fixa do sorteio (a mesma sequência a cada execução).
    pub semente: u64,
    /// Milissegundos "dormidos": adiantam o relógio sem esperar.
    dormido_ms: u64,
}

/// Semente padrão do ambiente isolado.
pub const SEMENTE_ISOLADA: u64 = 0x5EED_6A4D_2026;

impl<A: Ambiente> Isolado<A> {
    /// Isolado com arquivos em memória, começando sem nenhum.
    pub fn novo(interno: A) -> Self {
        Isolado {
            interno,
            arquivos: Arquivos::EmMemoria(HashMap::new()),
            semente: SEMENTE_ISOLADA,
            dormido_ms: 0,
        }
    }

    /// Isolado que recusa qualquer arquivo.
    pub fn sem_arquivos(interno: A) -> Self {
        Isolado {
            arquivos: Arquivos::Recusados,
            ..Isolado::novo(interno)
        }
    }

    pub fn com_semente(mut self, semente: u64) -> Self {
        self.semente = semente;
        self
    }

    fn memoria(&mut self) -> Resultado<&mut HashMap<String, String>> {
        match &mut self.arquivos {
            Arquivos::Recusados => Err(erro_bloqueado("arquivos")),
            Arquivos::EmMemoria(m) => Ok(m),
        }
    }
}

impl<A: Ambiente> Ambiente for Isolado<A> {
    fn escrever(&mut self, texto: &str) {
        self.interno.escrever(texto)
    }

    fn ler_linha(&mut self) -> Option<String> {
        self.interno.ler_linha()
    }

    fn descarregar(&mut self) {
        self.interno.descarregar()
    }

    fn dormir(&mut self, ms: u64) {
        self.dormido_ms = self.dormido_ms.saturating_add(ms);
    }

    fn agora_segundos(&self) -> f64 {
        relogio::agora_segundos() + self.dormido_ms as f64 / 1000.0
    }

    fn semente(&mut self) -> u64 {
        self.semente
    }

    fn ler_arquivo(&mut self, caminho: &str) -> Resultado<String> {
        let m = self.memoria()?;
        m.get(caminho).cloned().ok_or_else(|| {
            erro_arquivo(caminho, &std::io::Error::from(std::io::ErrorKind::NotFound))
        })
    }

    fn gravar_arquivo(&mut self, caminho: &str, texto: &str, acrescentar: bool) -> Resultado<()> {
        let m = self.memoria()?;
        let atual = m.entry(caminho.to_string()).or_default();
        if !acrescentar {
            atual.clear();
        }
        atual.push_str(texto);
        Ok(())
    }

    fn existe_arquivo(&mut self, caminho: &str) -> Resultado<bool> {
        Ok(self.memoria()?.contains_key(caminho))
    }

    fn remover_arquivo(&mut self, caminho: &str) -> Resultado<()> {
        match self.memoria()?.remove(caminho) {
            Some(_) => Ok(()),
            None => Err(erro_arquivo(
                caminho,
                &std::io::Error::from(std::io::ErrorKind::NotFound),
            )),
        }
    }

    fn variavel(&self, _nome: &str) -> Option<String> {
        None
    }

    fn rede_permitida(&self) -> bool {
        false
    }
}
