//! `gandr testar`: acha os arquivos `*.teste.gandr`, roda os testes de cada um
//! (módulo `testes` no modo coleta) e escreve o resultado em texto, TAP,
//! JUnit ou JSON.

use crate::cobertura::{Cobertura, ObservadorCobertura};
use crate::json::Json;
use crate::rastreio::localizar;
use crate::{compilar_projeto, executar_projeto, ler_do_disco, nova_vm, renderizar_no_projeto};
use gandr_diagnosticos::{Estilo, Fonte};
use gandr_padrao::testador::{self as modulo, Configuracao, ResultadoTeste, Situacao};
use gandr_sintaxe::ast::InstrK;
use gandr_vm::{Captura, Valor};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

/// Opções de `gandr testar`.
#[derive(Debug, Clone, Default)]
pub struct OpcoesTestes {
    pub filtro: Option<String>,
    /// Limite de instruções de cada teste (padrão: 10 milhões).
    pub passos_por_teste: Option<u64>,
    /// Estilo dos diagnósticos de compilação.
    pub estilo: Option<Estilo>,
    /// Tempo máximo de cada teste (os ganchos dele contam junto).
    pub limite_tempo: Option<Duration>,
}

/// Acompanha a execução dos testes: conta a cobertura (se pedida) e
/// interrompe o teste que passa do tempo. O começo de cada teste é visto
/// pela troca do limite de passos, que o testador renova a cada teste.
struct Vigia {
    cobertura: Option<ObservadorCobertura>,
    limite_tempo: Option<Duration>,
    inicio: Instant,
    limite_visto: Option<u64>,
    contador: u32,
    estourou: Rc<std::cell::Cell<bool>>,
}

impl gandr_vm::Observador for Vigia {
    fn passo(&mut self, vm: &gandr_vm::Vm, trecho: gandr_diagnosticos::Span) -> gandr_vm::Controle {
        if let Some(c) = &mut self.cobertura {
            c.passo(vm, trecho);
        }
        if let Some(limite) = self.limite_tempo {
            if vm.limite_passos != self.limite_visto {
                self.limite_visto = vm.limite_passos;
                self.inicio = Instant::now();
            }
            self.contador = self.contador.wrapping_add(1);
            if self.contador.is_multiple_of(256) && self.inicio.elapsed() > limite {
                self.estourou.set(true);
                return gandr_vm::Controle::Parar;
            }
        }
        gandr_vm::Controle::Continuar
    }

    fn chamada(&mut self, vm: &gandr_vm::Vm, funcao: &gandr_bytecode::Proto, argumentos: &[Valor]) {
        if let Some(c) = &mut self.cobertura {
            c.chamada(vm, funcao, argumentos);
        }
    }
}

/// Um teste com a linha onde falhou.
#[derive(Debug, Clone)]
pub struct TesteRodado {
    pub resultado: ResultadoTeste,
    /// Arquivo e linha da falha, se ela tem posição.
    pub local: Option<(String, usize)>,
    /// Arquivo e linha onde o teste está escrito (início do corpo).
    pub declaracao: Option<(String, usize)>,
}

/// Os testes de um arquivo.
#[derive(Debug, Clone)]
pub struct ResultadoArquivo {
    /// Caminho como o usuário vê (relativo à pasta atual quando possível).
    pub arquivo: String,
    pub testes: Vec<TesteRodado>,
    /// Erro de compilação, ou erro fora dos testes, já renderizado.
    pub erro: Option<String>,
    pub duracao: Duration,
}

impl ResultadoArquivo {
    pub fn contar(&self, s: Situacao) -> usize {
        self.testes
            .iter()
            .filter(|t| t.resultado.situacao == s)
            .count()
    }

    /// O arquivo falhou (algum teste falhou ou ele nem compilou).
    pub fn falhou(&self) -> bool {
        self.erro.is_some() || self.contar(Situacao::Falhou) > 0
    }
}

/// O arquivo é de testes (`*.teste.gandr`)?
pub fn eh_arquivo_de_teste(p: &Path) -> bool {
    p.file_name()
        .map(|n| n.to_string_lossy().ends_with(".teste.gandr"))
        .unwrap_or(false)
}

fn coletar_pasta(p: &Path, saida: &mut Vec<PathBuf>) {
    let Ok(ler) = std::fs::read_dir(p) else {
        return;
    };
    let mut entradas: Vec<PathBuf> = ler.flatten().map(|e| e.path()).collect();
    entradas.sort();
    for e in entradas {
        let nome = e
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        if e.is_dir() {
            if !nome.starts_with('.') && nome != "target" && nome != "node_modules" {
                coletar_pasta(&e, saida);
            }
        } else if eh_arquivo_de_teste(&e) {
            saida.push(e);
        }
    }
}

/// Arquivos a testar: os passados (arquivos de qualquer nome, ou pastas, onde
/// valem os `*.teste.gandr`). Sem nada, procura na pasta atual.
pub fn achar_arquivos(alvos: &[String]) -> Vec<PathBuf> {
    let mut saida = Vec::new();
    if alvos.is_empty() {
        coletar_pasta(Path::new("."), &mut saida);
    }
    for a in alvos {
        let p = Path::new(a);
        if p.is_dir() {
            coletar_pasta(p, &mut saida);
        } else {
            saida.push(p.to_path_buf());
        }
    }
    let mut vistos = std::collections::HashSet::new();
    saida.retain(|p| vistos.insert(p.clone()));
    saida
}

/// Caminho para mostrar: relativo à pasta atual, se estiver dentro dela.
pub fn caminho_visivel(p: &Path) -> String {
    let atual = std::env::current_dir().ok();
    // a pasta atual pode vir por um atalho ou, no Windows, com o nome curto
    let real = atual
        .as_ref()
        .and_then(|a| gandr_pacotes::caminho_real(a).ok());
    let rel = atual
        .iter()
        .chain(&real)
        .find_map(|a| p.strip_prefix(a).ok())
        .unwrap_or(p);
    let s = rel.to_string_lossy().replace('\\', "/");
    s.strip_prefix("./").map(str::to_string).unwrap_or(s)
}

fn absoluto(p: &Path) -> PathBuf {
    gandr_pacotes::caminho_real(p).unwrap_or_else(|_| {
        std::env::current_dir()
            .map(|d| d.join(p))
            .unwrap_or_else(|_| p.to_path_buf())
    })
}

/// Funções do topo do arquivo marcadas com `@teste`.
pub(crate) fn funcoes_com_teste(texto: &str) -> Vec<String> {
    let r = gandr_sintaxe::analisar(texto);
    let mut nomes = Vec::new();
    for i in &r.programa.instrucoes {
        let mut alvo = &i.tipo;
        while let InstrK::Exportar(dentro) = alvo {
            alvo = &dentro.tipo;
        }
        if let InstrK::Funcao(f) = alvo {
            if f.decoradores.iter().any(|d| d.nome == "teste") {
                if let Some(n) = &f.nome {
                    nomes.push(n.nome.clone());
                }
            }
        }
    }
    nomes
}

/// Limite de tempo (`@limiteTempo`) de cada função `@teste` do topo do arquivo.
pub(crate) fn limites_de_tempo(texto: &str) -> HashMap<String, Duration> {
    let r = gandr_sintaxe::analisar(texto);
    let mut limites = HashMap::new();
    for i in &r.programa.instrucoes {
        let mut alvo = &i.tipo;
        while let InstrK::Exportar(dentro) = alvo {
            alvo = &dentro.tipo;
        }
        if let InstrK::Funcao(f) = alvo {
            let limite = f
                .decoradores
                .iter()
                .find(|d| d.nome == "limiteTempo")
                .and_then(gandr_semantica::decoradores::limite_de_tempo);
            if let (Some(n), Some(l)) = (&f.nome, limite) {
                limites.insert(n.nome.clone(), l);
            }
        }
    }
    limites
}

/// Roda os testes de um arquivo. Se `cobertura` vier, acumula nela as linhas executadas.
pub fn testar_arquivo(
    caminho: &Path,
    opcoes: &OpcoesTestes,
    cobertura: Option<&mut Cobertura>,
) -> ResultadoArquivo {
    let inicio = Instant::now();
    let visivel = caminho_visivel(caminho);
    let estilo = opcoes.estilo.unwrap_or(Estilo::Simples);
    let Some(texto) = ler_do_disco(caminho) else {
        return ResultadoArquivo {
            arquivo: visivel.clone(),
            testes: Vec::new(),
            erro: Some(format!("não consegui ler o arquivo {visivel}")),
            duracao: inicio.elapsed(),
        };
    };
    let abs = absoluto(caminho);
    let nome_abs = abs.to_string_lossy().to_string();
    let mut projeto = match compilar_projeto(&abs, &nome_abs, &texto, &ler_do_disco) {
        Ok(p) => p,
        Err((mut modulos, diags)) => {
            for m in &mut modulos {
                m.fonte = Fonte::new(
                    caminho_visivel(Path::new(&m.fonte.nome)),
                    m.fonte.texto.clone(),
                );
            }
            let erro: String = diags
                .iter()
                .filter(|d| d.eh_erro())
                .map(|d| renderizar_no_projeto(d, &modulos, estilo) + "\n")
                .collect();
            return ResultadoArquivo {
                arquivo: visivel,
                testes: Vec::new(),
                erro: Some(erro),
                duracao: inicio.elapsed(),
            };
        }
    };
    // caminhos absolutos para a cobertura, visíveis para as mensagens
    let nomes_abs: Vec<String> = projeto
        .modulos
        .iter()
        .map(|m| m.fonte.nome.clone())
        .collect();
    for m in &mut projeto.modulos {
        m.fonte = Fonte::new(
            caminho_visivel(Path::new(&m.fonte.nome)),
            m.fonte.texto.clone(),
        );
    }

    let captura = Captura::default();
    let saida = captura.saida.clone();
    // os testes rodam isolados: arquivos só em memória, sem rede
    let mut vm = nova_vm(Box::new(gandr_vm::Isolado::novo(captura)));
    let contagens: Rc<RefCell<HashMap<u32, u64>>> = Rc::default();
    let chamadas: Rc<RefCell<HashMap<usize, u64>>> = Rc::default();
    let estourou = Rc::new(std::cell::Cell::new(false));
    if cobertura.is_some() || opcoes.limite_tempo.is_some() {
        vm.observador = Some(Box::new(Vigia {
            cobertura: cobertura.is_some().then(|| ObservadorCobertura {
                contagens: contagens.clone(),
                chamadas: chamadas.clone(),
            }),
            limite_tempo: opcoes.limite_tempo,
            inicio: Instant::now(),
            limite_visto: None,
            contador: 0,
            estourou: estourou.clone(),
        }));
    }
    let pasta = abs.parent().map(Path::to_path_buf).unwrap_or_default();
    let limite = opcoes.passos_por_teste.unwrap_or(10_000_000);
    modulo::configurar(Configuracao {
        coletar: true,
        filtro: opcoes.filtro.clone(),
        saida: Some(saida.clone()),
        passos_por_teste: Some(limite),
        executor: Some(Box::new(move |programa: &str, entrada: &str| {
            executar_outro(&pasta, programa, entrada)
        })),
    });
    // o código de fora dos testes também tem limite (um laço infinito no topo para)
    vm.limite_passos = Some(limite);
    let mut erro = None;
    if let Err(mut e) = executar_projeto(&mut vm, &projeto) {
        if e.codigo == "E3022" && estourou.get() {
            e.mensagem = mensagem_de_tempo(opcoes.limite_tempo);
        }
        if e.codigo != "E0000" {
            let d = e.para_diagnostico();
            erro = Some(renderizar_no_projeto(&d, &projeto.modulos, estilo));
        }
    }
    // funções com @teste (no arquivo principal)
    let limites = limites_de_tempo(&texto);
    for nome in funcoes_com_teste(&texto) {
        let achada = projeto
            .nomes_globais
            .iter()
            .enumerate()
            .rev()
            .filter(|(_, n)| n.as_deref() == Some(nome.as_str()))
            .map(|(i, _)| i)
            .find(
                |&i| matches!(vm.globais.get(i), Some(Valor::Funcao(c)) if *c.proto.nome == *nome),
            );
        if let Some(i) = achada {
            let limite = limites.get(&nome).copied();
            modulo::registrar_com_limite(&nome, vm.globais[i].clone(), limite);
        }
    }
    modulo::executar_coletados(&mut vm);
    let resultados = modulo::resultados();
    modulo::reiniciar();
    vm.observador = None;
    drop(vm);

    let testes = resultados
        .into_iter()
        .map(|mut r| {
            if estourou.get() && r.codigo == Some("E3022") {
                r.mensagem = Some(mensagem_de_tempo(opcoes.limite_tempo));
            }
            let onde = |s| {
                let (m, linha, _) = localizar(&projeto, s);
                (projeto.modulos[m].fonte.nome.clone(), linha)
            };
            let local = r.trecho.map(onde);
            let declaracao = r.local.map(|s| {
                let (m, linha, _) = localizar(&projeto, s);
                let f = &projeto.modulos[m].fonte;
                let linha = gandr_padrao::testador::linha_da_declaracao(&f.texto, linha, &r.nome);
                (f.nome.clone(), linha)
            });
            TesteRodado {
                resultado: r,
                local,
                declaracao,
            }
        })
        .collect();
    if let Some(c) = cobertura {
        c.acumular_tudo(
            &projeto,
            &nomes_abs,
            &contagens.borrow(),
            &chamadas.borrow(),
        );
    }
    ResultadoArquivo {
        arquivo: visivel,
        testes,
        erro,
        duracao: inicio.elapsed(),
    }
}

fn mensagem_de_tempo(limite: Option<Duration>) -> String {
    let ms = limite.map(|d| d.as_millis()).unwrap_or(0);
    format!(
        "o teste passou do limite de tempo de {ms} ms (laço infinito ou algoritmo lento demais?)"
    )
}

/// `afirmar.saída`: roda outro programa (caminho relativo ao arquivo de testes).
fn executar_outro(pasta: &Path, programa: &str, entrada: &str) -> Result<String, String> {
    let p = pasta.join(programa);
    if !p.is_file() {
        return Err(format!("não encontrei o programa {programa}"));
    }
    let r = crate::rodar_arquivo(&p, entrada, Some(10_000_000));
    if let Some(d) = r.diagnosticos.iter().find(|d| d.eh_erro()) {
        return Err(format!(
            "o programa {programa} parou com o erro {}: {}",
            d.codigo, d.mensagem
        ));
    }
    Ok(r.saida)
}

// ----- formatos de saída ------------------------------------------------------------

/// Cores ANSI (só no terminal).
#[derive(Clone, Copy)]
pub struct Cores(pub bool);

impl Cores {
    fn pintar(self, codigo: &str, t: &str) -> String {
        if self.0 {
            format!("\x1b[{codigo}m{t}\x1b[0m")
        } else {
            t.to_string()
        }
    }
    pub fn verde(self, t: &str) -> String {
        self.pintar("32", t)
    }
    pub fn vermelho(self, t: &str) -> String {
        self.pintar("31", t)
    }
    pub fn amarelo(self, t: &str) -> String {
        self.pintar("33", t)
    }
    pub fn fraco(self, t: &str) -> String {
        self.pintar("2", t)
    }
    pub fn negrito(self, t: &str) -> String {
        self.pintar("1", t)
    }
}

/// `1,2 ms`, `35 ms`, `1,4 s`.
pub fn texto_duracao(d: Duration) -> String {
    let ms = d.as_secs_f64() * 1000.0;
    let s = if ms < 10.0 {
        format!("{ms:.1} ms")
    } else if ms < 1000.0 {
        format!("{ms:.0} ms")
    } else {
        format!("{:.1} s", ms / 1000.0)
    };
    s.replace('.', ",")
}

/// Todos os resultados juntos (para o resumo).
pub fn todos(arquivos: &[ResultadoArquivo]) -> Vec<ResultadoTeste> {
    arquivos
        .iter()
        .flat_map(|a| a.testes.iter().map(|t| t.resultado.clone()))
        .collect()
}

/// Saída para pessoas: a árvore de testes com ✓ e ✗, as falhas e o resumo.
pub fn formato_texto(arquivos: &[ResultadoArquivo], total: Duration, cores: Cores) -> String {
    let mut s = String::new();
    for a in arquivos {
        s.push_str(&cores.negrito(&a.arquivo));
        s.push('\n');
        if let Some(e) = &a.erro {
            if a.testes.is_empty() {
                s.push_str(&cores.vermelho("  o arquivo não compilou:"));
                s.push('\n');
            } else {
                s.push_str(&cores.vermelho("  o arquivo parou com um erro fora dos testes:"));
                s.push('\n');
            }
            for l in e.lines() {
                s.push_str("    ");
                s.push_str(l);
                s.push('\n');
            }
        }
        let mut aberto: Vec<String> = Vec::new();
        for t in &a.testes {
            let r = &t.resultado;
            let comum = aberto
                .iter()
                .zip(r.grupos.iter())
                .take_while(|(x, y)| x == y)
                .count();
            aberto.truncate(comum);
            for g in &r.grupos[comum..] {
                s.push_str(&"  ".repeat(aberto.len() + 1));
                s.push_str(g);
                s.push('\n');
                aberto.push(g.clone());
            }
            let recuo = "  ".repeat(aberto.len() + 1);
            match r.situacao {
                Situacao::Passou => {
                    s.push_str(&format!(
                        "{recuo}{} {} {}\n",
                        cores.verde("✓"),
                        r.nome,
                        cores.fraco(&format!("({})", texto_duracao(r.duracao)))
                    ));
                }
                Situacao::Pulado => {
                    s.push_str(&format!(
                        "{recuo}{} {} (pulado)\n",
                        cores.amarelo("○"),
                        r.nome
                    ));
                }
                Situacao::Falhou => {
                    s.push_str(&format!(
                        "{recuo}{} {} {}\n",
                        cores.vermelho("✗"),
                        cores.vermelho(&r.nome),
                        cores.fraco(&format!("({})", texto_duracao(r.duracao)))
                    ));
                    if let Some(m) = &r.mensagem {
                        for l in m.lines() {
                            s.push_str(&format!("{recuo}    {l}\n"));
                        }
                    }
                    if let Some((arq, linha)) = &t.local {
                        s.push_str(&format!(
                            "{recuo}    {}\n",
                            cores.fraco(&format!("em {arq}, linha {linha}"))
                        ));
                    }
                    if !r.saida.is_empty() {
                        s.push_str(&format!(
                            "{recuo}    {}\n",
                            cores.fraco("o teste escreveu:")
                        ));
                        for l in r.saida.lines() {
                            s.push_str(&format!("{recuo}      {l}\n"));
                        }
                    }
                }
            }
        }
        if a.testes.is_empty() && a.erro.is_none() {
            s.push_str(&cores.fraco("  nenhum teste encontrado"));
            s.push('\n');
        }
    }
    let r = todos(arquivos);
    let falhas_arquivo = arquivos.iter().filter(|a| a.erro.is_some()).count();
    let mut resumo = modulo::texto_resumo(&r);
    if falhas_arquivo > 0 {
        resumo.push_str(&format!(
            ", {falhas_arquivo} {} com erro",
            if falhas_arquivo == 1 {
                "arquivo"
            } else {
                "arquivos"
            }
        ));
    }
    let algum_falhou = arquivos.iter().any(ResultadoArquivo::falhou);
    let resumo = if algum_falhou {
        cores.vermelho(&resumo)
    } else {
        cores.verde(&resumo)
    };
    s.push('\n');
    s.push_str(&format!(
        "{resumo} {}\n",
        cores.fraco(&format!("({})", texto_duracao(total)))
    ));
    s
}

/// Escapa texto para XML.
pub fn xml(t: &str) -> String {
    let mut s = String::with_capacity(t.len());
    for c in t.chars() {
        match c {
            '&' => s.push_str("&amp;"),
            '<' => s.push_str("&lt;"),
            '>' => s.push_str("&gt;"),
            '"' => s.push_str("&quot;"),
            '\'' => s.push_str("&apos;"),
            c if (c as u32) < 0x20 && c != '\n' && c != '\t' && c != '\r' => {}
            c => s.push(c),
        }
    }
    s
}

/// Um caso para os formatos de integração contínua (testes e corretor).
#[derive(Debug, Clone)]
pub struct CasoCi {
    pub classe: String,
    pub nome: String,
    pub situacao: Situacao,
    pub mensagem: Option<String>,
    pub duracao: Duration,
}

/// Uma suíte de casos (um arquivo de testes, ou um aluno no corretor).
#[derive(Debug, Clone)]
pub struct SuiteCi {
    pub nome: String,
    pub casos: Vec<CasoCi>,
    pub erro: Option<String>,
    pub duracao: Duration,
}

/// JUnit XML.
pub fn junit(suites: &[SuiteCi]) -> String {
    let conta = |s: Situacao| -> usize {
        suites
            .iter()
            .map(|x| x.casos.iter().filter(|c| c.situacao == s).count())
            .sum()
    };
    let total: usize = suites
        .iter()
        .map(|s| s.casos.len() + usize::from(s.erro.is_some()))
        .sum();
    let erros = suites.iter().filter(|s| s.erro.is_some()).count();
    let tempo: f64 = suites.iter().map(|s| s.duracao.as_secs_f64()).sum();
    let mut x = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    x.push_str(&format!(
        "<testsuites name=\"gandr\" tests=\"{total}\" failures=\"{}\" errors=\"{erros}\" skipped=\"{}\" time=\"{tempo:.3}\">\n",
        conta(Situacao::Falhou),
        conta(Situacao::Pulado)
    ));
    for s in suites {
        let falhas = s
            .casos
            .iter()
            .filter(|c| c.situacao == Situacao::Falhou)
            .count();
        let pulados = s
            .casos
            .iter()
            .filter(|c| c.situacao == Situacao::Pulado)
            .count();
        x.push_str(&format!(
            "  <testsuite name=\"{}\" tests=\"{}\" failures=\"{falhas}\" errors=\"{}\" skipped=\"{pulados}\" time=\"{:.3}\">\n",
            xml(&s.nome),
            s.casos.len() + usize::from(s.erro.is_some()),
            usize::from(s.erro.is_some()),
            s.duracao.as_secs_f64()
        ));
        if let Some(e) = &s.erro {
            x.push_str(&format!(
                "    <testcase classname=\"{}\" name=\"(compilação)\" time=\"0.000\">\n      <error message=\"o arquivo não rodou\">{}</error>\n    </testcase>\n",
                xml(&s.nome),
                xml(e)
            ));
        }
        for c in &s.casos {
            x.push_str(&format!(
                "    <testcase classname=\"{}\" name=\"{}\" time=\"{:.3}\"",
                xml(&c.classe),
                xml(&c.nome),
                c.duracao.as_secs_f64()
            ));
            match c.situacao {
                Situacao::Passou => x.push_str("/>\n"),
                Situacao::Pulado => x.push_str(">\n      <skipped/>\n    </testcase>\n"),
                Situacao::Falhou => {
                    let m = c.mensagem.clone().unwrap_or_default();
                    let primeira = m.lines().next().unwrap_or("").to_string();
                    x.push_str(&format!(
                        ">\n      <failure message=\"{}\">{}</failure>\n    </testcase>\n",
                        xml(&primeira),
                        xml(&m)
                    ));
                }
            }
        }
        x.push_str("  </testsuite>\n");
    }
    x.push_str("</testsuites>\n");
    x
}

/// TAP versão 13.
pub fn tap(suites: &[SuiteCi]) -> String {
    let total: usize = suites
        .iter()
        .map(|s| s.casos.len() + usize::from(s.erro.is_some()))
        .sum();
    let mut t = format!("TAP version 13\n1..{total}\n");
    let mut n = 0;
    for s in suites {
        if let Some(e) = &s.erro {
            n += 1;
            t.push_str(&format!(
                "not ok {n} - {}: o arquivo não rodou\n  ---\n  mensagem: |\n",
                s.nome
            ));
            for l in e.lines() {
                t.push_str(&format!("    {l}\n"));
            }
            t.push_str("  ...\n");
        }
        for c in &s.casos {
            n += 1;
            let nome = format!("{}: {}", c.classe, c.nome).replace('#', "\\#");
            match c.situacao {
                Situacao::Passou => t.push_str(&format!("ok {n} - {nome}\n")),
                Situacao::Pulado => t.push_str(&format!("ok {n} - {nome} # SKIP pulado\n")),
                Situacao::Falhou => {
                    t.push_str(&format!("not ok {n} - {nome}\n"));
                    if let Some(m) = &c.mensagem {
                        t.push_str("  ---\n  mensagem: |\n");
                        for l in m.lines() {
                            t.push_str(&format!("    {l}\n"));
                        }
                        t.push_str("  ...\n");
                    }
                }
            }
        }
    }
    t
}

/// Os resultados de `gandr testar` como suítes de integração contínua.
pub fn suites(arquivos: &[ResultadoArquivo]) -> Vec<SuiteCi> {
    arquivos
        .iter()
        .map(|a| SuiteCi {
            nome: a.arquivo.clone(),
            erro: if a.testes.is_empty() {
                a.erro.clone()
            } else {
                None
            },
            duracao: a.duracao,
            casos: a
                .testes
                .iter()
                .map(|t| {
                    let r = &t.resultado;
                    let mut mensagem = r.mensagem.clone();
                    if let (Some(m), Some((arq, linha))) = (&mut mensagem, &t.local) {
                        m.push_str(&format!("\n(em {arq}, linha {linha})"));
                    }
                    let mut classe = a.arquivo.clone();
                    for g in &r.grupos {
                        classe.push_str(" > ");
                        classe.push_str(g);
                    }
                    CasoCi {
                        classe,
                        nome: r.nome.clone(),
                        situacao: r.situacao,
                        mensagem,
                        duracao: r.duracao,
                    }
                })
                .chain(
                    a.erro
                        .iter()
                        .filter(|_| !a.testes.is_empty())
                        .map(|e| CasoCi {
                            classe: a.arquivo.clone(),
                            nome: "(erro fora dos testes)".into(),
                            situacao: Situacao::Falhou,
                            mensagem: Some(e.clone()),
                            duracao: Duration::ZERO,
                        }),
                )
                .collect(),
        })
        .collect()
}

fn ms(d: Duration) -> f64 {
    (d.as_secs_f64() * 1_000_000.0).round() / 1000.0
}

/// JSON (formato `gandr-testes-1`), para editores e ferramentas.
pub fn formato_json(arquivos: &[ResultadoArquivo], total: Duration) -> String {
    let lista: Vec<Json> = arquivos
        .iter()
        .map(|a| {
            let testes: Vec<Json> = a
                .testes
                .iter()
                .map(|t| {
                    let r = &t.resultado;
                    Json::objeto()
                        .com(
                            "grupos",
                            Json::Lista(r.grupos.iter().map(|g| Json::from(g.as_str())).collect()),
                        )
                        .com("nome", r.nome.as_str())
                        .com(
                            "situacao",
                            match r.situacao {
                                Situacao::Passou => "passou",
                                Situacao::Falhou => "falhou",
                                Situacao::Pulado => "pulado",
                            },
                        )
                        .com("mensagem", r.mensagem.clone())
                        .com("codigo", r.codigo)
                        .com("arquivo", t.local.as_ref().map(|l| l.0.clone()))
                        .com("linha", t.local.as_ref().map(|l| l.1))
                        .com("local_arquivo", t.declaracao.as_ref().map(|l| l.0.clone()))
                        .com("local_linha", t.declaracao.as_ref().map(|l| l.1))
                        .com("duracao_ms", ms(r.duracao))
                        .com("saida", r.saida.as_str())
                })
                .collect();
            Json::objeto()
                .com("arquivo", a.arquivo.as_str())
                .com("erro", a.erro.clone())
                .com("duracao_ms", ms(a.duracao))
                .com("testes", Json::Lista(testes))
        })
        .collect();
    let r = todos(arquivos);
    let conta = |s: Situacao| r.iter().filter(|t| t.situacao == s).count();
    Json::objeto()
        .com("formato", "gandr-testes-1")
        .com("arquivos", Json::Lista(lista))
        .com(
            "resumo",
            Json::objeto()
                .com("total", r.len())
                .com("passaram", conta(Situacao::Passou))
                .com("falharam", conta(Situacao::Falhou))
                .com("pulados", conta(Situacao::Pulado))
                .com(
                    "arquivos_com_erro",
                    arquivos.iter().filter(|a| a.erro.is_some()).count(),
                )
                .com("duracao_ms", ms(total)),
        )
        .escrever()
}
