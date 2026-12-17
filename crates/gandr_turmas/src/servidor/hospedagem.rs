//! O que o servidor faz sozinho e o que mostra de si: as tarefas de fundo (a
//! fila de e-mails, os avisos de prazo, a cópia de segurança do dia), o
//! `GET /saude`, os e-mails que as rotas mandam e o registro das ações dos
//! professores.

use super::*;
use crate::contas::Conta;
use crate::email::{self, Mensagem};
use crate::{backup, privacidade};

/// De quanto em quanto tempo o zelador acorda, em segundos.
const PASSO_DO_ZELADOR: u64 = 5;
/// De quanto em quanto tempo procura prazos para avisar.
const INTERVALO_DOS_AVISOS: i64 = 600;
/// Quanto do detalhe de uma ação vai para o registro.
const DETALHE_MAXIMO: usize = 300;
/// Chaves que nunca vão para o registro.
const CHAVES_SECRETAS: &[&str] = &["senha", "codigo", "link", "csv", "chave", "gabarito"];

impl Servidor {
    /// Liga a linha de execução que cuida das tarefas de fundo.
    pub(super) fn ligar_zelador(&self) {
        let s = self.clone();
        let _ = std::thread::Builder::new()
            .name("gandr-zelador".into())
            .spawn(move || loop {
                s.trabalhar(tempo::agora());
                std::thread::sleep(std::time::Duration::from_secs(PASSO_DO_ZELADOR));
            });
    }

    /// Uma rodada das tarefas de fundo: avisos de prazo (a cada 10 minutos),
    /// a fila de e-mails e a cópia de segurança, quando chega a hora. Devolve
    /// o que fez (os testes chamam direto, com o relógio que quiserem).
    pub fn trabalhar(&self, agora: i64) -> Json {
        let mut feito = Json::objeto();
        let Some(b) = self.interno.banco.as_ref() else {
            return feito;
        };
        let c = &self.interno.config;
        if let Some(e) = &c.email {
            let na_hora = {
                let mut est = self.estado();
                let vez = agora - est.ultimos_avisos >= INTERVALO_DOS_AVISOS;
                if vez {
                    est.ultimos_avisos = agora;
                }
                vez
            };
            if na_hora {
                feito.inserir("avisos", self.avisar_prazos(b, agora) as i64);
                b.limpar_emails(agora);
            }
            let (foram, falharam) = email::enviar_da_fila(b, e, agora);
            feito.inserir("enviados", foram as i64);
            feito.inserir("falharam", falharam as i64);
        }
        if let Some(cb) = &c.backup {
            if backup::na_hora(cb, agora) {
                match backup::fazer(b, &c.dados, cb, agora) {
                    Ok(p) => {
                        self.estado().erro_do_backup = None;
                        self.registrar(&format!("cópia de segurança em {}", p.display()));
                        feito.inserir("backup", p.display().to_string());
                    }
                    Err(e) => {
                        self.registrar(&format!("a cópia de segurança falhou: {e}"));
                        self.estado().erro_do_backup = Some(e.clone());
                        feito.inserir("erro_do_backup", e);
                    }
                }
            }
        }
        feito
    }

    /// Põe um e-mail na fila, se o servidor tem `[email]`. `false`: não manda
    /// e-mail (o link aparece na tela para o professor copiar).
    pub(super) fn mandar_email(&self, para: &str, assunto: &str, corpo: &str, tipo: &str) -> bool {
        let (Some(_), Some(b)) = (&self.interno.config.email, &self.interno.banco) else {
            return false;
        };
        let c = &self.interno.config;
        let m = Mensagem {
            para: para.to_string(),
            assunto: assunto.to_string(),
            corpo: format!(
                "{corpo}\n\n{}\n{}\n\nVocê recebeu esta mensagem porque tem conta ou convite em {}.\n",
                c.nome, c.endereco, c.nome
            ),
            tipo: tipo.to_string(),
        };
        match b.enfileirar_email(&m, tempo::agora()) {
            Ok(_) => true,
            Err(e) => {
                self.registrar(&format!("não consegui pôr o e-mail na fila: {e}"));
                false
            }
        }
    }

    pub(super) fn email_ligado(&self) -> bool {
        self.interno.config.email.is_some()
    }

    /// Uma data do servidor no fuso do `[servidor]`.
    pub(super) fn data(&self, segundos: i64) -> String {
        tempo::data_hora(segundos, self.interno.config.fuso_minutos)
    }

    /// Avisa por e-mail os alunos que ainda não entregaram atividades que
    /// fecham nas próximas horas (`aviso_de_prazo_horas`; 0 desliga).
    fn avisar_prazos(&self, b: &Banco, agora: i64) -> usize {
        let Some(e) = &self.interno.config.email else {
            return 0;
        };
        if e.aviso_de_prazo_horas <= 0 {
            return 0;
        }
        let Ok(lista) = b.prazos_para_avisar(agora, agora + e.aviso_de_prazo_horas * 3600) else {
            return 0;
        };
        let mut n = 0;
        for a in lista {
            if !b.marcar_aviso(a.atividade, a.conta, agora).unwrap_or(false) {
                continue;
            }
            let corpo = format!(
                "Olá, {}.\n\nA atividade \"{}\", da turma {}, fecha em {} e ainda não tem entrega sua.\n\nPara entregar, entre em {}/editor/turmas.html e abra a turma.",
                primeiro_nome(&a.nome),
                a.titulo,
                a.turma,
                self.data(a.prazo),
                self.interno.config.endereco
            );
            if self.mandar_email(
                &a.email,
                &format!("Prazo de \"{}\" chegando", a.titulo),
                &corpo,
                "prazo",
            ) {
                n += 1;
            }
        }
        n
    }

    /// `GET /saude`: o servidor responde, o banco responde, a fila de
    /// correções, os e-mails e a última cópia de segurança. 503 se o banco
    /// não responde.
    pub(super) fn saude(&self) -> Resposta {
        let c = &self.interno.config;
        let banco_ok = self
            .interno
            .banco
            .as_ref()
            .map(|b| b.responde())
            .unwrap_or(false);
        let ocupadas = *self
            .interno
            .fila
            .ocupadas
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let mut j = Json::objeto()
            .com("ok", banco_ok)
            .com("versao", env!("CARGO_PKG_VERSION"))
            .com("no_ar_ha_segundos", tempo::agora() - self.interno.inicio)
            .com("banco", banco_ok)
            .com(
                "correcoes",
                Json::objeto()
                    .com("ocupadas", ocupadas as i64)
                    .com("limite", self.interno.fila.limite as i64)
                    .com("processo_a_parte", c.correcao.isolar),
            );
        j.inserir(
            "emails",
            match (&c.email, &self.interno.banco) {
                (Some(_), Some(b)) => b.situacao_dos_emails(),
                _ => Json::Nulo,
            },
        );
        j.inserir(
            "backup",
            match &c.backup {
                Some(cb) => {
                    let mut u = backup::ultima(cb);
                    if let Some(e) = &self.estado().erro_do_backup {
                        u.inserir("erro", e.as_str());
                    }
                    u
                }
                None => Json::Nulo,
            },
        );
        Resposta::json(if banco_ok { 200 } else { 503 }, j.escrever())
            .com("Cache-Control", "no-store")
    }

    /// Anota no registro da turma uma ação de professor que deu certo.
    pub(super) fn anotar_acao(&self, conta: &Conta, turma: Option<&str>, acao: &str, j: &Json) {
        let Some(b) = self.interno.banco.as_ref() else {
            return;
        };
        let detalhe = detalhe_da_acao(j);
        let _ = b.anotar_acao(tempo::agora(), conta.id, &conta.nome, turma, acao, &detalhe);
    }

    /// Os textos dos termos de uso e da política (os do `[privacidade]` ou os
    /// padrões).
    pub(super) fn textos_de_privacidade(&self) -> (String, String) {
        let pv = &self.interno.config.privacidade;
        let ler = |arquivo: &Option<PathBuf>, padrao: &str| {
            arquivo
                .as_ref()
                .and_then(|a| std::fs::read_to_string(a).ok())
                .unwrap_or_else(|| padrao.to_string())
        };
        (
            ler(&pv.termos, privacidade::TERMOS_PADRAO),
            ler(&pv.politica, privacidade::POLITICA_PADRAO),
        )
    }

    pub(super) fn versao_dos_termos(&self) -> &str {
        &self.interno.config.privacidade.versao
    }

    /// Exclui a conta e as respostas dela guardadas em `entregas`.
    pub(super) fn excluir_conta(&self, conta: &Conta) -> Result<(), String> {
        let b = self
            .interno
            .banco
            .as_ref()
            .ok_or("o servidor não abriu o banco")?;
        b.excluir_conta(conta.id)?;
        if let Some(pasta) = &self.interno.config.entregas {
            apagar_respostas(
                pasta,
                &crate::turmas::usuario_da_conta(conta.id),
                &conta.nome,
            );
        }
        self.registrar(&format!("conta {} excluída a pedido do dono", conta.id));
        Ok(())
    }
}

/// Apaga em `pasta` (e nas de dentro) as respostas `<nome>-<sufixo>.gandr` do
/// usuário, com o mesmo nome que `guardar` dá.
pub fn apagar_respostas(pasta: &Path, usuario: &str, nome: &str) -> usize {
    let resumo = gandr_pacotes::soma::sha256_bytes(usuario.as_bytes());
    let sufixo: String = resumo.iter().take(3).map(|b| format!("{b:02x}")).collect();
    let alvo = format!("{}-{sufixo}.gandr", nome_de_arquivo(nome));
    fn andar(p: &Path, alvo: &str, fundo: usize, n: &mut usize) {
        let Ok(d) = std::fs::read_dir(p) else { return };
        for e in d.flatten() {
            let caminho = e.path();
            if caminho.is_dir() {
                if fundo > 0 {
                    andar(&caminho, alvo, fundo - 1, n);
                }
            } else if e.file_name().to_string_lossy() == alvo
                && std::fs::remove_file(&caminho).is_ok()
            {
                *n += 1;
            }
        }
    }
    let mut n = 0;
    andar(pasta, &alvo, 4, &mut n);
    n
}

/// O primeiro nome, para começar o e-mail.
pub(super) fn primeiro_nome(nome: &str) -> &str {
    nome.split_whitespace().next().unwrap_or(nome)
}

/// O corpo do pedido sem segredos, cortado.
pub(super) fn detalhe_da_acao(j: &Json) -> String {
    let mut limpo = j.clone();
    if let Json::Objeto(campos) = &mut limpo {
        campos.retain(|(k, _)| !CHAVES_SECRETAS.contains(&k.as_str()));
    }
    let t = limpo.escrever();
    if t.chars().count() <= DETALHE_MAXIMO {
        t
    } else {
        let mut s: String = t.chars().take(DETALHE_MAXIMO).collect();
        s.push_str("...");
        s
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn detalhe_sem_segredos() {
        let j = Json::ler(r#"{"conta":3,"senha":"x","csv":"a,b","titulo":"T"}"#).unwrap();
        assert_eq!(detalhe_da_acao(&j), r#"{"conta":3,"titulo":"T"}"#);
        let longo = Json::objeto().com("titulo", "a".repeat(400));
        assert!(detalhe_da_acao(&longo).ends_with("..."));
        assert_eq!(primeiro_nome("Ana Lima"), "Ana");
    }
}
