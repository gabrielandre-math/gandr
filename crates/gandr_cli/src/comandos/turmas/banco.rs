//! O banco de exercícios do servidor das turmas: os exercícios do `turmas.toml`, as
//! pastas de `bancos` e os criados pelo painel do professor (em
//! `dados/exercicios/turma-xxxx/`). Corrige com o corretor do Gandr, confere
//! rascunhos, grava exercícios novos e pede rascunhos à IA do servidor.

use std::path::{Path, PathBuf};
use std::sync::RwLock;
use std::time::Duration;

use gandr_cli::corretor::{self, Correcao};
use gandr_cli::exercicio::Exercicio;
use gandr_cli::{ia, similaridade};
use gandr_turmas::config::{CorrecaoConfig, IaConfig};
use gandr_turmas::isolamento;
use gandr_turmas::json::Json;
use gandr_turmas::{Config, Exercicios, InfoExercicio, Nota};

/// Quanto de cada texto (entrada, saída) vai para o banco do painel.
const TEXTO_MAXIMO: usize = 4000;
/// Quanto a IA do servidor pode demorar para escrever um exercício.
const PRAZO_DA_IA: Duration = Duration::from_secs(300);
/// Pastas que não são exercícios ao procurar `exercicio.toml`.
const PASTAS_IGNORADAS: &[&str] = &["professor", ".git", "node_modules", "target", "alvo"];

/// Os exercícios que o servidor oferece, corrigidos pelo corretor do Gandr.
pub(super) struct ExerciciosDoGandr {
    /// Id, exercício e o `exercicio.toml` de onde ele veio.
    lista: RwLock<Vec<(String, Exercicio, PathBuf)>>,
    /// O programa `gandr` e os limites, quando a correção roda num processo à parte.
    isolado: Option<(PathBuf, CorrecaoConfig)>,
    /// Onde o painel grava os exercícios das turmas.
    criados: PathBuf,
    pub(super) temporaria: PathBuf,
    ia: Option<IaConfig>,
    /// Exercícios que não puderam ser lidos (mostrados ao subir).
    pub(super) avisos: Vec<String>,
}

impl ExerciciosDoGandr {
    pub(super) fn ler(config: &Config) -> Result<ExerciciosDoGandr, String> {
        let mut lista: Vec<(String, Exercicio, PathBuf)> = Vec::new();
        let mut avisos = Vec::new();
        for e in &config.exercicios {
            let ex = Exercicio::ler(&e.arquivo).map_err(|m| {
                format!(
                    "erro E2133: exercício {:?} ({}): {m}",
                    e.id,
                    e.arquivo.display()
                )
            })?;
            lista.push((e.id.clone(), ex, e.arquivo.clone()));
        }
        for banco in &config.bancos {
            let nome = banco
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| "banco".into());
            for pasta in procurar(banco) {
                let rel = pasta
                    .strip_prefix(banco)
                    .map(|r| r.to_string_lossy().replace('\\', "/"))
                    .unwrap_or_default();
                let id = if rel.is_empty() {
                    nome.clone()
                } else {
                    format!("{nome}/{rel}")
                };
                juntar(&mut lista, &mut avisos, id, &pasta);
            }
        }
        let criados = config.dados.join("exercicios");
        if let Ok(turmas) = std::fs::read_dir(&criados) {
            let mut turmas: Vec<PathBuf> = turmas.flatten().map(|e| e.path()).collect();
            turmas.sort();
            for t in turmas.into_iter().filter(|t| t.is_dir()) {
                let turma = t
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                if !turma.starts_with("turma-") {
                    continue;
                }
                let mut pastas: Vec<PathBuf> = std::fs::read_dir(&t)
                    .map(|d| d.flatten().map(|e| e.path()).collect())
                    .unwrap_or_default();
                pastas.sort();
                for p in pastas
                    .into_iter()
                    .filter(|p| p.join("exercicio.toml").is_file())
                {
                    let slug = p
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    juntar(&mut lista, &mut avisos, format!("{turma}/{slug}"), &p);
                }
            }
        }
        let temporaria = std::env::temp_dir().join(format!("gandr-turmas-{}", std::process::id()));
        Ok(ExerciciosDoGandr {
            lista: RwLock::new(lista),
            isolado: None,
            criados,
            temporaria,
            ia: config.ia.clone(),
            avisos,
        })
    }

    pub(super) fn quantos(&self) -> usize {
        self.lista.read().map(|l| l.len()).unwrap_or(0)
    }

    /// Passa a corrigir num processo à parte (`programa turmas corrigir-um`),
    /// com os limites de `limites`.
    pub(super) fn isolar(&mut self, programa: PathBuf, limites: CorrecaoConfig) {
        self.isolado = Some((programa, limites));
    }

    fn achar(&self, id: &str) -> Option<Exercicio> {
        self.achar_com_arquivo(id).map(|(e, _)| e)
    }

    fn achar_com_arquivo(&self, id: &str) -> Option<(Exercicio, PathBuf)> {
        let l = self.lista.read().ok()?;
        l.iter()
            .find(|(i, _, _)| i == id)
            .map(|(_, e, a)| (e.clone(), a.clone()))
    }

    /// Corrige num processo à parte: grava a resposta, roda
    /// `gandr turmas corrigir-um` com os limites e lê o JSON que ele escreve.
    fn correcao_isolada(
        &self,
        programa: &Path,
        limites: &CorrecaoConfig,
        toml: &Path,
        codigo: &str,
        aluno: &str,
    ) -> Result<(Nota, Json), String> {
        let pasta = self
            .temporaria
            .join(gandr_turmas::aleatorio::identificador(12)?);
        std::fs::create_dir_all(&pasta).map_err(|e| e.to_string())?;
        let arquivo = pasta.join(format!(
            "{}.gandr",
            gandr_turmas::servidor::nome_de_arquivo(aluno)
        ));
        let r = std::fs::write(&arquivo, codigo)
            .map_err(|e| e.to_string())
            .map(|_| {
                isolamento::rodar(
                    programa,
                    &[
                        "turmas".into(),
                        "corrigir-um".into(),
                        toml.into(),
                        arquivo.clone().into(),
                    ],
                    limites,
                )
            });
        let _ = std::fs::remove_dir_all(&pasta);
        match r? {
            Ok(saida) => {
                let j = Json::ler(saida.trim())
                    .map_err(|e| format!("a correção respondeu fora do formato: {e}"))?;
                let nota = j
                    .obter("nota")
                    .and_then(Json::numero)
                    .ok_or("a correção respondeu sem nota")?;
                Ok((
                    Nota {
                        nota,
                        maximo: j.obter("maximo").and_then(Json::numero).unwrap_or(10.0),
                        resumo: j
                            .obter("resumo")
                            .and_then(Json::texto)
                            .unwrap_or_default()
                            .to_string(),
                    },
                    j.obter("detalhes").cloned().unwrap_or_else(Json::objeto),
                ))
            }
            Err(parou) => {
                let frase = parou.frase();
                let mut resumo = frase.clone();
                if let Some(c) = resumo.get_mut(0..1) {
                    c.make_ascii_uppercase();
                }
                Ok((
                    Nota {
                        nota: 0.0,
                        maximo: 10.0,
                        resumo: format!("{resumo}."),
                    },
                    Json::objeto()
                        .com("casos", Json::Lista(Vec::new()))
                        .com("diagnosticos", Json::Lista(Vec::new()))
                        .com("observacoes", Json::Lista(vec![Json::from(frase)]))
                        .com("erros", Json::Lista(Vec::new())),
                ))
            }
        }
    }

    /// Corrige `codigo` (de `aluno`) no exercício `ex`, numa pilha grande. O arquivo
    /// fica numa pasta só dele, com o nome do aluno e o código como veio, para que as
    /// linhas dos diagnósticos sejam as do código que o professor vê no painel.
    fn correcao(&self, ex: &Exercicio, codigo: &str, aluno: &str) -> Result<Correcao, String> {
        let pasta = self
            .temporaria
            .join(gandr_turmas::aleatorio::identificador(12)?);
        std::fs::create_dir_all(&pasta).map_err(|e| e.to_string())?;
        let arquivo = pasta.join(format!(
            "{}.gandr",
            gandr_turmas::servidor::nome_de_arquivo(aluno)
        ));
        let c = std::fs::write(&arquivo, codigo)
            .map_err(|e| e.to_string())
            .and_then(|_| pilha_grande(|| corretor::corrigir_resposta(ex, &arquivo)));
        let _ = std::fs::remove_dir_all(&pasta);
        c
    }

    fn rascunho_do_exercicio(&self, id: &str, ex: &Exercicio) -> Json {
        let gabarito = std::fs::read_to_string(ex.pasta.join("professor/gabarito.gandr"))
            .map(|s| s.replace("\r\n", "\n"))
            .unwrap_or_default();
        let testes: Vec<Json> = ex
            .testes
            .iter()
            .map(|t| {
                Json::objeto()
                    .com("nome", t.nome.as_str())
                    .com("entrada", t.entrada.as_str())
                    .com("saida", t.saida.as_str())
                    .com("peso", t.peso)
                    .com("oculto", t.oculto)
            })
            .collect();
        let mut j = Json::objeto()
            .com("id", id)
            .com("titulo", ex.titulo.as_str())
            .com(
                "nivel",
                ex.nivel.map(|n| Json::from(n.nome())).unwrap_or(Json::Nulo),
            )
            .com("enunciado", ex.enunciado.as_str())
            .com("arquivo_inicial", ex.arquivo_inicial.as_str())
            .com("gabarito", gabarito)
            .com(
                "funcoes_proibidas",
                Json::Lista(ex.funcoes_proibidas.iter().map(Json::from).collect()),
            )
            .com("ia", ex.ia.as_deref().map(Json::from).unwrap_or(Json::Nulo))
            .com("testes", Json::Lista(testes))
            .com("editavel", id.starts_with("turma-"));
        let numero = |v: Option<u64>| v.map(|n| Json::from(n as i64)).unwrap_or(Json::Nulo);
        j.inserir("limite_tempo_ms", numero(ex.limite_tempo_ms));
        j.inserir("limite_memoria_mb", numero(ex.limite_memoria_mb));
        j.inserir("limite_passos", numero(ex.limite_passos));
        j.inserir(
            "desconto_funcao_proibida",
            ex.desconto_funcao_proibida
                .map(Json::from)
                .unwrap_or(Json::Nulo),
        );
        j.inserir(
            "testes_gandr",
            ex.testes_gandr
                .as_ref()
                .map(|(_, t)| Json::from(t.as_str()))
                .unwrap_or(Json::Nulo),
        );
        j
    }

    /// Lê o rascunho numa pasta temporária (o exercício e, se houver, o
    /// arquivo de testes em Gandr).
    fn ler_rascunho(&self, rascunho: &Json, pasta: &Path) -> Result<Exercicio, String> {
        let toml = toml_do_rascunho(rascunho)?;
        std::fs::create_dir_all(pasta).map_err(|e| e.to_string())?;
        if let Some(t) = texto_cheio(rascunho, "testes_gandr") {
            std::fs::write(pasta.join("testes.gandr"), t).map_err(|e| e.to_string())?;
        }
        std::fs::write(pasta.join("exercicio.toml"), &toml).map_err(|e| e.to_string())?;
        Exercicio::de_texto(&toml, pasta)
    }

    fn validar_em(&self, rascunho: &Json, pasta: &Path) -> Json {
        let mut erros: Vec<Json> = Vec::new();
        let mut avisos: Vec<Json> = Vec::new();
        let ex = match self.ler_rascunho(rascunho, pasta) {
            Ok(e) => e,
            Err(m) => {
                return Json::objeto().com("ok", false).com("erro", m.as_str()).com(
                    "erros",
                    vec![Json::from(format!("o exercício não pôde ser lido: {m}"))],
                )
            }
        };
        if ex.testes.is_empty() && ex.testes_gandr.is_none() {
            erros.push("o exercício não tem nenhum teste".into());
        }
        if !ex.testes.is_empty() && ex.testes.iter().all(|t| !t.oculto) {
            avisos.push("nenhum teste oculto: o aluno vê todos os casos".into());
        }
        if ex.testes.iter().filter(|t| !t.oculto).count() == 0 && !ex.testes.is_empty() {
            avisos.push("nenhum teste visível: o aluno não tem um exemplo para conferir".into());
        }
        let gabarito = texto_de(rascunho, "gabarito");
        if gabarito.trim().is_empty() {
            erros.push("falta a solução de referência (gabarito)".into());
            return Json::objeto()
                .com("ok", false)
                .com("erros", erros)
                .com("avisos", avisos)
                .com("casos", Json::Lista(Vec::new()));
        }
        let c = match self.correcao(&ex, &gabarito, "gabarito") {
            Ok(c) => c,
            Err(m) => {
                return Json::objeto().com("ok", false).com("erro", m.as_str()).com(
                    "erros",
                    vec![Json::from(format!("não consegui rodar o gabarito: {m}"))],
                )
            }
        };
        for caso in c.casos.iter().filter(|x| !x.passou) {
            let mut m = format!("o gabarito falhou no teste {:?}", caso.nome);
            match &caso.motivo {
                Some(motivo) => m.push_str(&format!(": {motivo}")),
                None => m.push_str(&format!(
                    ": esperava {:?} e saiu {:?}",
                    cortar(&caso.esperado, 300),
                    cortar(&caso.obtido, 300)
                )),
            }
            erros.push(m.into());
        }
        for d in c.diagnosticos.iter().take(5) {
            erros.push(format!("diagnóstico do gabarito: {}", cortar(d, 800)).into());
        }
        if c.nota < 10.0 - 1e-9 && erros.is_empty() {
            erros.push(format!("o gabarito tirou {} de 10", corretor::numero_br(c.nota)).into());
        }
        // o código inicial não deveria passar em tudo
        if erros.is_empty() && !ex.arquivo_inicial.trim().is_empty() {
            if let Ok(inicial) = self.correcao(&ex, &ex.arquivo_inicial, "inicial") {
                if inicial.total() > 0 && inicial.passados() == inicial.total() {
                    avisos.push("o código inicial já passa em todos os testes".into());
                }
            }
        }
        Json::objeto()
            .com("ok", erros.is_empty())
            .com("nota", c.nota)
            .com("maximo", 10.0)
            .com("casos", casos_json(&c))
            .com("erros", erros)
            .com("avisos", avisos)
    }

    fn recarregar(&self, id: &str, pasta: &Path) -> Result<(), String> {
        let toml = pasta.join("exercicio.toml");
        let ex = Exercicio::ler(&toml)?;
        let mut l = self
            .lista
            .write()
            .map_err(|_| "lista de exercícios travada".to_string())?;
        match l.iter_mut().find(|(i, _, _)| i == id) {
            Some(x) => {
                x.1 = ex;
                x.2 = toml;
            }
            None => l.push((id.to_string(), ex, toml)),
        }
        Ok(())
    }
}

impl Exercicios for ExerciciosDoGandr {
    fn listar(&self) -> Vec<InfoExercicio> {
        self.lista
            .read()
            .map(|l| {
                l.iter()
                    .map(|(id, e, _)| InfoExercicio {
                        id: id.clone(),
                        titulo: e.titulo.clone(),
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    fn json_publico(&self, id: &str) -> Option<String> {
        self.achar(id).map(|e| e.json_publico().escrever())
    }

    fn corrigir(&self, id: &str, codigo: &str, aluno: &str) -> Result<Nota, String> {
        self.corrigir_detalhado(id, codigo, aluno).map(|(n, _)| n)
    }

    fn corrigir_detalhado(
        &self,
        id: &str,
        codigo: &str,
        aluno: &str,
    ) -> Result<(Nota, Json), String> {
        let (ex, toml) = self
            .achar_com_arquivo(id)
            .ok_or_else(|| format!("exercício {id:?} desconhecido"))?;
        if let Some((programa, limites)) = &self.isolado {
            return self.correcao_isolada(programa, limites, &toml, codigo, aluno);
        }
        let c = self.correcao(&ex, codigo, aluno)?;
        Ok(nota_e_detalhes(&c))
    }

    fn fonte(&self, id: &str) -> Option<Json> {
        let ex = self.achar(id)?;
        Some(self.rascunho_do_exercicio(id, &ex))
    }

    fn validar(&self, rascunho: &Json) -> Json {
        let pasta = match gandr_turmas::aleatorio::identificador(12) {
            Ok(n) => self.temporaria.join(format!("rascunho-{n}")),
            Err(e) => return Json::objeto().com("ok", false).com("erro", e),
        };
        let r = self.validar_em(rascunho, &pasta);
        let _ = std::fs::remove_dir_all(&pasta);
        r
    }

    fn salvar(&self, pasta: &str, rascunho: &Json, id: Option<&str>) -> Result<String, String> {
        if !pasta.starts_with("turma-") || pasta.contains(['/', '\\', '.']) {
            return Err(format!("pasta de turma inválida: {pasta:?}"));
        }
        let base = self.criados.join(pasta);
        let (id, destino) = match id {
            Some(id) => {
                let slug = id
                    .strip_prefix(&format!("{pasta}/"))
                    .filter(|s| !s.is_empty() && *s == slug_de(s))
                    .ok_or_else(|| format!("o exercício {id:?} não é desta turma"))?;
                (id.to_string(), base.join(slug))
            }
            None => {
                let raiz = slug_de(&texto_de(rascunho, "titulo"));
                let mut slug = raiz.clone();
                let mut n = 2;
                while base.join(&slug).exists() || self.achar(&format!("{pasta}/{slug}")).is_some()
                {
                    slug = format!("{raiz}-{n}");
                    n += 1;
                }
                (format!("{pasta}/{slug}"), base.join(&slug))
            }
        };
        let toml = toml_do_rascunho(rascunho)?;
        std::fs::create_dir_all(destino.join("professor")).map_err(|e| e.to_string())?;
        let testes = destino.join("testes.gandr");
        match texto_cheio(rascunho, "testes_gandr") {
            Some(t) => gravar(&testes, &t)?,
            None => {
                let _ = std::fs::remove_file(&testes);
            }
        }
        gravar(
            &destino.join("professor/gabarito.gandr"),
            &texto_de(rascunho, "gabarito"),
        )?;
        gravar(&destino.join("exercicio.toml"), &toml)?;
        self.recarregar(&id, &destino)?;
        Ok(id)
    }

    fn similaridade(&self, id: &str, respostas: &[(String, String, String)]) -> Json {
        let ex = self.achar(id);
        let base = ex.as_ref().map(|e| e.arquivo_inicial.clone());
        let mut lista: Vec<similaridade::Resposta> = respostas
            .iter()
            .map(|(usuario, _, codigo)| similaridade::Resposta {
                aluno: usuario.clone(),
                arquivo: format!("{usuario}.gandr"),
                codigo: codigo.clone(),
            })
            .collect();
        // A solução de referência entra na comparação: duas respostas que se parecem
        // tanto entre si quanto cada uma com ela só seguiram o caminho esperado.
        let gabarito = ex
            .as_ref()
            .and_then(|e| std::fs::read_to_string(e.pasta.join("professor/gabarito.gandr")).ok())
            .filter(|g| !g.trim().is_empty());
        let n = respostas.len();
        if let Some(g) = &gabarito {
            lista.push(similaridade::Resposta {
                aluno: String::new(),
                arquivo: "gabarito.gandr".into(),
                codigo: g.clone(),
            });
        }
        let todos = similaridade::comparar(&lista, base.as_deref(), 0.0);
        let mut com_gabarito = vec![0.0; n];
        for p in todos.iter().filter(|p| p.b == n && p.a < n) {
            com_gabarito[p.a] = p.semelhanca;
        }
        let mut pares: Vec<_> = todos
            .into_iter()
            .filter(|p| p.a < n && p.b < n && p.semelhanca >= 0.5)
            .collect();
        // tão perto da solução de referência quanto uma da outra (5 pontos de folga)
        let como_gabarito = |p: &similaridade::Par| {
            gabarito.is_some() && com_gabarito[p.a].min(com_gabarito[p.b]) + 0.05 >= p.semelhanca
        };
        // os pares que fogem do caminho esperado vêm primeiro
        pares.sort_by(|a, b| {
            como_gabarito(a).cmp(&como_gabarito(b)).then(
                b.semelhanca
                    .partial_cmp(&a.semelhanca)
                    .unwrap_or(std::cmp::Ordering::Equal),
            )
        });
        let pessoa = |i: usize| {
            let (u, n, c) = &respostas[i];
            Json::objeto()
                .com("usuario", u.as_str())
                .com("nome", n.as_str())
                .com("codigo", c.as_str())
        };
        let pares: Vec<Json> = pares
            .iter()
            .take(30)
            .map(|p| {
                let (ca, cb) = (&respostas[p.a].2, &respostas[p.b].2);
                let trechos: Vec<Json> = p
                    .trechos
                    .iter()
                    .map(|t| {
                        Json::objeto()
                            .com("inicio_a", t.inicio_a as i64)
                            .com("fim_a", t.fim_a as i64)
                            .com("inicio_b", t.inicio_b as i64)
                            .com("fim_b", t.fim_b as i64)
                            .com("linha_a", linha_do_byte(ca, t.inicio_a))
                            .com("ate_a", linha_do_byte(ca, t.fim_a.saturating_sub(1)))
                            .com("linha_b", linha_do_byte(cb, t.inicio_b))
                            .com("ate_b", linha_do_byte(cb, t.fim_b.saturating_sub(1)))
                            .com("tokens", t.tokens as i64)
                    })
                    .collect();
                Json::objeto()
                    .com("a", pessoa(p.a))
                    .com("b", pessoa(p.b))
                    .com("semelhanca", p.semelhanca)
                    .com("como_gabarito", como_gabarito(p))
                    .com("trechos", trechos)
            })
            .collect();
        Json::objeto().com("pares", pares)
    }

    fn ia(&self) -> Option<Json> {
        let c = self.ia.as_ref()?;
        let nome = ia::provedor(&c.provedor)
            .map(|p| p.nome)
            .unwrap_or(c.provedor.as_str());
        Some(
            Json::objeto()
                .com("provedor", c.provedor.as_str())
                .com("nome", nome)
                .com("modelo", c.modelo.as_str()),
        )
    }

    fn ia_gerar(&self, pedido: &Json) -> Result<Json, String> {
        let c = self
            .ia
            .as_ref()
            .ok_or("a IA não está ligada neste servidor (veja [ia] no turmas.toml)")?;
        let prov = ia::provedor(&c.provedor)
            .ok_or_else(|| format!("provedor de IA desconhecido: {:?}", c.provedor))?;
        if matches!(
            prov.protocolo,
            ia::Protocolo::ChatGpt | ia::Protocolo::ClaudeCode
        ) {
            return Err(format!(
                "{} pela conta do plano só funciona no app do Gandr no computador do professor; no servidor use uma chave de API ou o Ollama",
                prov.nome
            ));
        }
        let mut j = gandr_cli::json::Json::ler(&pedido.escrever()).map_err(|e| e.to_string())?;
        if let Some(base) = pedido.obter("base_id").and_then(Json::texto) {
            let fonte = self
                .fonte(base)
                .ok_or_else(|| format!("o exercício {base:?} não existe"))?;
            j.inserir("base", fonte.escrever());
        }
        j.inserir("tipo", "exercicio");
        j.inserir("nivel", "completo");
        j.inserir("provedor", c.provedor.as_str());
        j.inserir("endereco", c.endereco.as_str());
        j.inserir("modelo", c.modelo.as_str());
        let chave = match &c.chave_ambiente {
            Some(v) => Some(std::env::var(v).map_err(|_| {
                format!("a variável de ambiente {v} (a chave da IA) não está definida no servidor")
            })?),
            None => None,
        };
        let mut insistir = false;
        for _ in 0..2 {
            j.inserir("insistir", insistir);
            let p = ia::Pedido::ler(&j.escrever()).map_err(|e| e.mensagem)?;
            let req = ia::requisicao(&p).map_err(|e| e.mensagem)?;
            let mut cab: Vec<(String, String)> = req.cabecalhos.clone();
            if let Some(nome) = req.chave_cabecalho {
                match &chave {
                    Some(k) => cab.push((nome.to_string(), format!("{}{}", req.chave_prefixo, k.trim()))),
                    None if prov.chave => {
                        return Err(format!(
                            "{} precisa de chave: diga em `chave_ambiente` ([ia] do turmas.toml) a variável que a guarda",
                            prov.nome
                        ))
                    }
                    None => {}
                }
            }
            let cab: Vec<(&str, &str)> =
                cab.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
            let r = gandr_turmas::http::requisitar_com_prazo(
                req.metodo,
                &req.url,
                &cab,
                req.corpo.as_bytes(),
                PRAZO_DA_IA,
            )
            .map_err(|e| format!("a IA não respondeu: {e}"))?;
            let corpo = String::from_utf8_lossy(&r.corpo);
            let resposta =
                ia::ler_resposta(&c.provedor, r.status, &corpo, ia::Nivel::Completo, insistir)
                    .map_err(|e| e.mensagem)?;
            if resposta.insistir {
                insistir = true;
                continue;
            }
            let rascunho = ia::rascunho_de_exercicio(&resposta.texto).map_err(|e| e.mensagem)?;
            return Json::ler(&rascunho.escrever());
        }
        Err("a IA respondeu fora do formato duas vezes; tente de novo".into())
    }
}

/// A nota e os detalhes (casos, diagnósticos, observações e erros) de uma correção.
pub(super) fn nota_e_detalhes(c: &Correcao) -> (Nota, Json) {
    let erros: Vec<Json> = erros_da_correcao(c)
        .into_iter()
        .map(|(codigo, linha)| {
            Json::objeto()
                .com("codigo", codigo)
                .com("linha", linha.map(Json::from).unwrap_or(Json::Nulo))
        })
        .collect();
    let detalhes = Json::objeto()
        .com("casos", casos_json(c))
        .com(
            "diagnosticos",
            Json::Lista(
                c.diagnosticos
                    .iter()
                    .map(|d| Json::from(cortar(d, TEXTO_MAXIMO)))
                    .collect(),
            ),
        )
        .com(
            "observacoes",
            Json::Lista(c.observacoes.iter().map(Json::from).collect()),
        )
        .com("erros", erros);
    (
        Nota {
            nota: c.nota,
            maximo: 10.0,
            resumo: resumo(c),
        },
        detalhes,
    )
}

/// Corrige `resposta` no exercício de `toml`, numa pilha grande (o que o
/// processo à parte de `gandr turmas corrigir-um` faz).
pub(super) fn corrigir_arquivo(toml: &Path, resposta: &Path) -> Result<(Nota, Json), String> {
    let ex = Exercicio::ler(toml)?;
    let c = pilha_grande(|| corretor::corrigir_resposta(&ex, resposta))?;
    Ok(nota_e_detalhes(&c))
}

/// Junta o exercício da pasta à lista (o primeiro de cada id fica).
fn juntar(
    lista: &mut Vec<(String, Exercicio, PathBuf)>,
    avisos: &mut Vec<String>,
    id: String,
    pasta: &Path,
) {
    if lista.iter().any(|(i, _, _)| *i == id) {
        avisos.push(format!(
            "o exercício {id:?} aparece duas vezes; fica o primeiro"
        ));
        return;
    }
    let toml = pasta.join("exercicio.toml");
    match Exercicio::ler(&toml) {
        Ok(ex) => lista.push((id, ex, toml)),
        Err(m) => avisos.push(format!("{}: {m}", pasta.join("exercicio.toml").display())),
    }
}

/// As pastas com `exercicio.toml` dentro de `raiz` (em ordem).
fn procurar(raiz: &Path) -> Vec<PathBuf> {
    fn andar(p: &Path, fundo: usize, v: &mut Vec<PathBuf>) {
        if p.join("exercicio.toml").is_file() {
            v.push(p.to_path_buf());
        }
        if fundo == 0 {
            return;
        }
        let Ok(d) = std::fs::read_dir(p) else { return };
        let mut filhos: Vec<PathBuf> = d
            .flatten()
            .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
            .map(|e| e.path())
            .filter(|c| {
                let n = c
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                !PASTAS_IGNORADAS.contains(&n.as_str()) && !n.starts_with('.')
            })
            .collect();
        filhos.sort();
        for f in filhos {
            andar(&f, fundo - 1, v);
        }
    }
    let mut v = Vec::new();
    andar(raiz, 6, &mut v);
    v
}

fn pilha_grande<T: Send>(f: impl FnOnce() -> T + Send) -> Result<T, String> {
    std::thread::scope(|s| {
        std::thread::Builder::new()
            .stack_size(64 * 1024 * 1024)
            .spawn_scoped(s, f)
            .map_err(|e| e.to_string())?
            .join()
            .map_err(|_| "erro interno ao corrigir a resposta".to_string())
    })
}

fn gravar(caminho: &Path, texto: &str) -> Result<(), String> {
    let tmp = caminho.with_extension("gravando");
    std::fs::write(&tmp, texto)
        .and_then(|_| std::fs::rename(&tmp, caminho))
        .map_err(|e| {
            format!(
                "{}: {}",
                caminho.display(),
                gandr_diagnosticos::erro_sistema(&e)
            )
        })
}

fn texto_de(j: &Json, chave: &str) -> String {
    match j.obter(chave) {
        Some(Json::Texto(s)) => s.replace("\r\n", "\n"),
        _ => String::new(),
    }
}

fn texto_cheio(j: &Json, chave: &str) -> Option<String> {
    Some(texto_de(j, chave)).filter(|t| !t.trim().is_empty())
}

fn cortar(s: &str, n: usize) -> String {
    match s.char_indices().nth(n) {
        Some((i, _)) => format!("{}...", &s[..i]),
        None => s.to_string(),
    }
}

fn linha_do_byte(s: &str, byte: usize) -> i64 {
    let fim = byte.min(s.len());
    s.as_bytes()[..fim].iter().filter(|&&b| b == b'\n').count() as i64 + 1
}

fn casos_json(c: &Correcao) -> Json {
    Json::Lista(
        c.casos
            .iter()
            .map(|x| {
                Json::objeto()
                    .com("nome", x.nome.as_str())
                    .com("oculto", x.oculto)
                    .com("passou", x.passou)
                    .com("tolerado", x.tolerado)
                    .com("peso", x.peso)
                    .com("entrada", cortar(&x.entrada, TEXTO_MAXIMO))
                    .com("esperado", cortar(&x.esperado, TEXTO_MAXIMO))
                    .com("obtido", cortar(&x.obtido, TEXTO_MAXIMO))
                    .com(
                        "motivo",
                        x.motivo.as_deref().map(Json::from).unwrap_or(Json::Nulo),
                    )
                    .com("ms", x.duracao.as_millis() as i64)
            })
            .collect(),
    )
}

/// Os códigos de erro (e a linha) de uma correção: dos diagnósticos de
/// compilação (`erro[E2101]` e ` --> arquivo:2:9`) e dos motivos dos testes
/// (`parou com o erro E3007 na linha 2`, os limites).
pub(super) fn erros_da_correcao(c: &Correcao) -> Vec<(String, Option<i64>)> {
    let mut v: Vec<(String, Option<i64>)> = Vec::new();
    let mut por = |codigo: String, linha: Option<i64>| {
        if !v.contains(&(codigo.clone(), linha)) {
            v.push((codigo, linha));
        }
    };
    for d in &c.diagnosticos {
        let mut resto = d.as_str();
        while let Some(i) = resto.find("erro[E") {
            let depois = &resto[i + 5..];
            let codigo: String = depois
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric())
                .collect();
            let linha = depois.find(" --> ").and_then(|j| {
                let alvo = depois[j + 5..].lines().next().unwrap_or("");
                let mut partes = alvo.rsplit(':');
                partes.next();
                partes.next().and_then(|l| l.trim().parse::<i64>().ok())
            });
            if codigo_valido(&codigo) {
                por(codigo, linha);
            }
            resto = &depois[1..];
        }
    }
    for caso in c.casos.iter().filter(|x| !x.passou) {
        let Some(m) = caso.motivo.as_deref() else {
            continue;
        };
        let linha = m.find("na linha ").and_then(|i| {
            m[i + 9..]
                .chars()
                .take_while(char::is_ascii_digit)
                .collect::<String>()
                .parse::<i64>()
                .ok()
        });
        let codigo: String = if let Some(i) = m.find("o erro E") {
            m[i + 7..]
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric())
                .collect()
        } else if m.contains("limite de tempo") {
            "E3024".into()
        } else if m.contains("limite de memória") {
            "E3023".into()
        } else if m.contains("passos") && m.contains("limite") {
            "E3021".into()
        } else if m.contains("chamadas aninhadas") {
            "E3020".into()
        } else if m.contains("mais entradas") {
            "E3030".into()
        } else {
            continue;
        };
        if codigo_valido(&codigo) {
            por(codigo, linha);
        }
    }
    v
}

fn codigo_valido(c: &str) -> bool {
    c.len() >= 2 && c.len() <= 8 && c.starts_with('E') && c[1..].chars().all(|x| x.is_ascii_digit())
}

/// "Passou em 3 de 4 testes. ..." para o aluno e para o livro de notas.
fn resumo(c: &Correcao) -> String {
    let mut partes = Vec::new();
    if c.total() > 0 {
        partes.push(format!(
            "Passou em {} de {} {}.",
            c.passados(),
            c.total(),
            if c.total() == 1 { "teste" } else { "testes" }
        ));
    }
    for o in c.observacoes.iter().take(3) {
        // cada observação vira uma frase: "Não compilou (...)."
        let o = o.trim().trim_end_matches('.');
        // o marcador interno vira a frase que o aluno e o professor leem
        let o = &o.replacen("falta avaliar à mão", "o professor ainda vai corrigir", 1);
        let mut letras = o.chars();
        if let Some(primeira) = letras.next() {
            partes.push(format!("{}{}.", primeira.to_uppercase(), letras.as_str()));
        }
    }
    if partes.is_empty() {
        partes.push(format!("Nota {}.", corretor::numero_br(c.nota)));
    }
    partes.join(" ")
}

/// O nome da pasta a partir do título: sem acentos, minúsculo, com hífens.
fn slug_de(titulo: &str) -> String {
    let mut s = String::new();
    for c in gandr_diagnosticos::sem_acentos(titulo)
        .to_lowercase()
        .chars()
    {
        if c.is_ascii_alphanumeric() {
            s.push(c);
        } else if !s.ends_with('-') && !s.is_empty() {
            s.push('-');
        }
        if s.len() >= 40 {
            break;
        }
    }
    let s = s.trim_end_matches('-').to_string();
    if s.is_empty() {
        "exercicio".into()
    } else {
        s
    }
}

/// Um texto TOML básico ("..."), com tudo escapado.
fn toml_texto(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.replace("\r\n", "\n").chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 || c as u32 == 0x7f => {
                o.push_str(&format!("\\u{:04x}", c as u32))
            }
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

/// O `exercicio.toml` de um rascunho do painel.
pub(super) fn toml_do_rascunho(r: &Json) -> Result<String, String> {
    let titulo = texto_de(r, "titulo");
    if titulo.trim().is_empty() {
        return Err("falta o título".into());
    }
    let enunciado = texto_de(r, "enunciado");
    if enunciado.trim().is_empty() {
        return Err("falta o enunciado".into());
    }
    let mut t = String::from("# Criado pelo painel do professor.\n");
    t.push_str(&format!("titulo = {}\n", toml_texto(titulo.trim())));
    if let Some(n) = texto_cheio(r, "nivel") {
        t.push_str(&format!("nivel = {}\n", toml_texto(n.trim())));
    }
    t.push_str(&format!("enunciado = {}\n", toml_texto(&enunciado)));
    t.push_str(&format!(
        "arquivo_inicial = {}\n",
        toml_texto(&texto_de(r, "arquivo_inicial"))
    ));
    let proibidas: Vec<String> = r
        .obter("funcoes_proibidas")
        .and_then(Json::lista)
        .unwrap_or(&[])
        .iter()
        .filter_map(|x| x.texto())
        .map(str::trim)
        .filter(|x| !x.is_empty())
        .map(toml_texto)
        .collect();
    if !proibidas.is_empty() {
        t.push_str(&format!("funcoes_proibidas = [{}]\n", proibidas.join(", ")));
    }
    if let Some(d) = r.obter("desconto_funcao_proibida").and_then(Json::numero) {
        if (0.0..=10.0).contains(&d) {
            t.push_str(&format!("desconto_funcao_proibida = {d}\n"));
        }
    }
    for chave in ["limite_tempo_ms", "limite_memoria_mb", "limite_passos"] {
        if let Some(n) = r.obter(chave).and_then(Json::numero) {
            if n >= 1.0 && n.fract() == 0.0 && n < 1e15 {
                t.push_str(&format!("{chave} = {}\n", n as u64));
            }
        }
    }
    if let Some(n) = texto_cheio(r, "ia") {
        t.push_str(&format!("ia = {}\n", toml_texto(n.trim())));
    }
    if texto_cheio(r, "testes_gandr").is_some() {
        t.push_str("testes_gandr = \"testes.gandr\"\n");
    }
    for (i, x) in r
        .obter("testes")
        .and_then(Json::lista)
        .unwrap_or(&[])
        .iter()
        .enumerate()
    {
        let mut nome = texto_de(x, "nome").trim().to_string();
        if nome.is_empty() {
            nome = format!("teste {}", i + 1);
        }
        t.push_str("\n[[teste]]\n");
        t.push_str(&format!("nome = {}\n", toml_texto(&nome)));
        t.push_str(&format!(
            "entrada = {}\n",
            toml_texto(&texto_de(x, "entrada"))
        ));
        t.push_str(&format!("saida = {}\n", toml_texto(&texto_de(x, "saida"))));
        if let Some(p) = x.obter("peso").and_then(Json::numero) {
            if p > 0.0 && (p - 1.0).abs() > 1e-12 {
                t.push_str(&format!("peso = {p}\n"));
            }
        }
        if x.obter("oculto").and_then(Json::logico) == Some(true) {
            t.push_str("oculto = true\n");
        }
    }
    Ok(t)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn config(dados: &Path) -> Config {
        let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let toml = format!(
            "[servidor]\nendereco = \"https://gandr.exemplo.edu\"\ndados = \"{}\"\n\n[[exercicio]]\nid = \"soma\"\narquivo = \"{}\"\n",
            dados.display(),
            raiz.join("exemplos/exercicios/soma/exercicio.toml").display()
        )
        .replace('\\', "/");
        Config::de_texto(&toml, &raiz).unwrap()
    }

    fn rascunho() -> Json {
        Json::ler(
            r#"{"titulo":"Dobro \"rápido\"","enunciado":"Leia n e\nescreva o dobro.","arquivo_inicial":"var n = leia.inteiro();\n",
            "gabarito":"var n = leia.inteiro();\nescreva(n * 2);\n","funcoes_proibidas":["ordenar"],"ia":"pistas","limite_tempo_ms":1500,
            "testes":[{"nome":"um","entrada":"1\n","saida":"2\n"},{"nome":"grande","entrada":"50\n","saida":"100\n","oculto":true}]}"#,
        )
        .unwrap()
    }

    #[test]
    fn valida_salva_e_relê_um_exercicio_da_turma() {
        let dados = std::env::temp_dir().join(format!("gandr-banco-teste-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dados);
        let ex = ExerciciosDoGandr::ler(&config(&dados)).unwrap();
        let v = ex.validar(&rascunho());
        assert_eq!(
            v.obter("ok").and_then(Json::logico),
            Some(true),
            "{}",
            v.escrever()
        );
        let mut ruim = rascunho();
        ruim.inserir("gabarito", "escreva(0);\n");
        let v = ex.validar(&ruim);
        assert_eq!(v.obter("ok").and_then(Json::logico), Some(false));
        assert!(
            v.escrever().contains("o gabarito falhou no teste"),
            "{}",
            v.escrever()
        );
        let id = ex.salvar("turma-abc", &rascunho(), None).unwrap();
        assert_eq!(id, "turma-abc/dobro-rapido");
        let id2 = ex.salvar("turma-abc", &rascunho(), None).unwrap();
        assert_eq!(id2, "turma-abc/dobro-rapido-2");
        assert!(ex
            .salvar("turma-abc", &rascunho(), Some("turma-xyz/dobro"))
            .is_err());
        assert!(ex.salvar("../fora", &rascunho(), None).is_err());
        let f = ex.fonte(&id).unwrap();
        assert_eq!(
            f.obter("titulo").and_then(Json::texto),
            Some("Dobro \"rápido\"")
        );
        assert_eq!(
            f.obter("gabarito").and_then(Json::texto),
            Some("var n = leia.inteiro();\nescreva(n * 2);\n")
        );
        assert_eq!(f.obter("editavel").and_then(Json::logico), Some(true));
        // o aluno não vê o teste oculto nem o gabarito
        let publico = ex.json_publico(&id).unwrap();
        assert!(
            !publico.contains("100") && !publico.contains("n * 2"),
            "{publico}"
        );
        // depois de reiniciar o servidor, os exercícios da turma continuam lá
        let de_novo = ExerciciosDoGandr::ler(&config(&dados)).unwrap();
        assert!(de_novo.listar().iter().any(|x| x.id == id));
        let (n, det) = de_novo
            .corrigir_detalhado(&id, "var v = [1];\nescreva(v[5]);\n", "Bruno")
            .unwrap();
        assert!(n.nota < 1.0);
        assert!(
            det.escrever().contains("\"codigo\":\"E3007\""),
            "{}",
            det.escrever()
        );
        let _ = std::fs::remove_dir_all(&dados);
    }

    #[test]
    fn corrige_com_o_corretor_do_gandr() {
        let ex =
            ExerciciosDoGandr::ler(&config(&std::env::temp_dir().join("gandr-sem-dados"))).unwrap();
        assert_eq!(ex.listar()[0].titulo, "Soma de uma lista de números");
        assert!(ex
            .json_publico("soma")
            .unwrap()
            .contains("gandr-exercicio-1"));
        assert!(ex.json_publico("outro").is_none());
        let certa = "var n = leia.inteiro();\nvar soma = 0;\npara i de 1 até n {\n    soma += leia.inteiro();\n}\nescreva(soma);\n";
        let n = ex.corrigir("soma", certa, "Ana Lima").unwrap();
        assert_eq!(n.nota, 10.0, "{}", n.resumo);
        assert!(n.resumo.starts_with("Passou em"), "{}", n.resumo);
        let errada = ex.corrigir("soma", "escreva(0);\n", "Bruno").unwrap();
        assert!(errada.nota < 5.0);
        let proibida = ex
            .corrigir("soma", "var n = leia.inteiro();\nvar v: inteiro[] = [];\npara i de 1 até n { v.adicionar(leia.inteiro()); }\nescreva(somar(v));\n", "Carla")
            .unwrap();
        assert!(proibida.resumo.contains("somar"), "{}", proibida.resumo);
        let (_, det) = ex
            .corrigir_detalhado("soma", "escreva(y);\n", "Diego")
            .unwrap();
        assert!(det.escrever().contains("E2101"), "{}", det.escrever());
    }

    #[test]
    fn corrige_num_processo_a_parte() {
        // o gandr de verdade fica ao lado da pasta deps dos testes
        let Some(gandr) = std::env::current_exe()
            .ok()
            .and_then(|e| e.parent()?.parent().map(|p| p.join("gandr")))
            .filter(|g| g.is_file())
        else {
            eprintln!("sem o binário gandr ao lado dos testes; pulei");
            return;
        };
        let mut ex =
            ExerciciosDoGandr::ler(&config(&std::env::temp_dir().join("gandr-sem-dados"))).unwrap();
        ex.isolar(
            gandr,
            CorrecaoConfig {
                isolar: true,
                cpu_segundos: 20,
                memoria_mb: 2048,
                tempo_segundos: 60,
            },
        );
        let certa = "var n = leia.inteiro();\nvar soma = 0;\npara i de 1 até n {\n    soma += leia.inteiro();\n}\nescreva(soma);\n";
        let (n, det) = ex.corrigir_detalhado("soma", certa, "Ana Lima").unwrap();
        assert_eq!(n.nota, 10.0, "{}", n.resumo);
        assert!(
            det.escrever().contains("\"passou\":true"),
            "{}",
            det.escrever()
        );
        let (_, det) = ex
            .corrigir_detalhado("soma", "escreva(y);\n", "Diego")
            .unwrap();
        assert!(det.escrever().contains("E2101"), "{}", det.escrever());
        // um processo que passa do tempo de relógio leva zero com o motivo
        ex.isolado.as_mut().unwrap().1.tempo_segundos = 0;
        let (n, det) = ex.corrigir_detalhado("soma", certa, "Bruno").unwrap();
        assert_eq!(n.nota, 0.0);
        assert!(
            n.resumo.starts_with("A correção passou de 0 s"),
            "{}",
            n.resumo
        );
        assert!(det.escrever().contains("encerrada"), "{}", det.escrever());
    }

    #[test]
    fn semelhanca_entre_respostas() {
        let ex =
            ExerciciosDoGandr::ler(&config(&std::env::temp_dir().join("gandr-sem-dados"))).unwrap();
        let a = "var n = leia.inteiro();\nvar total = 0;\npara i de 1 até n {\n    total += leia.inteiro();\n}\nescreva(total);\n";
        let b = "var n = leia.inteiro();\nvar acumulado = 0;\npara k de 1 até n {\n    acumulado += leia.inteiro();\n}\nescreva(acumulado);\n";
        let r = vec![
            ("u1".to_string(), "Ana".to_string(), a.to_string()),
            ("u2".to_string(), "Bia".to_string(), b.to_string()),
        ];
        let j = ex.similaridade("soma", &r);
        let pares = j.obter("pares").and_then(Json::lista).unwrap();
        assert_eq!(pares.len(), 1, "{}", j.escrever());
        assert!(pares[0].obter("semelhanca").and_then(Json::numero).unwrap() > 0.8);
        // sem solução de referência no exercício, nenhum par passa por caminho esperado
        assert_eq!(
            pares[0].obter("como_gabarito").and_then(Json::logico),
            Some(false),
            "{}",
            j.escrever()
        );
        // com a solução de referência (a do currículo de Algoritmos 1)
        let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let toml = format!(
            "[servidor]\nendereco = \"https://gandr.exemplo.edu\"\ndados = \"{}\"\n\n[[exercicio]]\nid = \"soma\"\narquivo = \"{}\"\n",
            std::env::temp_dir().join("gandr-sem-dados").display(),
            raiz.join("exercicios/algoritmos1/05_lacos/01_soma_1_a_n/exercicio.toml").display()
        )
        .replace('\\', "/");
        let ex = ExerciciosDoGandr::ler(&Config::de_texto(&toml, &raiz).unwrap()).unwrap();
        let a = "var n = leia.inteiro();\nvar total = 0;\npara i de 1 até n {\n    total += i;\n}\nescreva(total);\n";
        let b = "var n = leia.inteiro();\nvar acumulado = 0;\npara k de 1 até n {\n    acumulado += k;\n}\nescreva(acumulado);\n";
        let r = vec![
            ("u1".to_string(), "Ana".to_string(), a.to_string()),
            ("u2".to_string(), "Bia".to_string(), b.to_string()),
        ];
        let j = ex.similaridade("soma", &r);
        let pares = j.obter("pares").and_then(Json::lista).unwrap();
        assert_eq!(pares.len(), 1, "{}", j.escrever());
        // as duas seguem a solução de referência: o par aparece, mas não como suspeito
        assert_eq!(
            pares[0].obter("como_gabarito").and_then(Json::logico),
            Some(true),
            "{}",
            j.escrever()
        );
        // um caminho incomum repetido por duas pessoas continua suspeito
        let c = "var n = leia.inteiro();\nvar v: inteiro[] = [];\nenquanto v.tamanho() < n {\n    v.adicionar(leia.inteiro());\n}\nvar t = 0;\nvar j = v.tamanho() - 1;\nenquanto j >= 0 {\n    t = t + v[j];\n    j = j - 1;\n}\nescreva(t);\n";
        let d = c
            .replace("var t ", "var acc ")
            .replace("t = t +", "acc = acc +")
            .replace("escreva(t);", "escreva(acc);")
            .replace("j", "k");
        let r = vec![
            ("u1".to_string(), "Ana".to_string(), c.to_string()),
            ("u2".to_string(), "Bia".to_string(), d.clone()),
        ];
        let j = ex.similaridade("soma", &r);
        let pares = j.obter("pares").and_then(Json::lista).unwrap();
        assert_eq!(pares.len(), 1, "{}", j.escrever());
        assert_eq!(
            pares[0].obter("como_gabarito").and_then(Json::logico),
            Some(false),
            "{}",
            j.escrever()
        );
    }
}
