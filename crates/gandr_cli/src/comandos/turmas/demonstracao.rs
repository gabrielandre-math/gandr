//! `gandr turmas demonstracao`: monta no banco uma turma de demonstração com
//! os exercícios de `exemplos/exercicios` (soma, prova_maior e notas), 16
//! alunos fictícios, uma lista encerrada, uma prova, uma lista aberta,
//! entregas corrigidas de verdade pelo corretor, notas à mão com histórico,
//! dicas e o registro do professor. Serve para ver as telas cheias.
//!
//! As contas de aluno ficam no domínio `demonstracao.invalid` (nunca recebe
//! e-mail) e a turma tem `(demonstração)` no fim do título. Rodar de novo
//! apaga só o que tem essas marcas e monta tudo outra vez.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use gandr_turmas::atividades::{Alvo, Atividade};
use gandr_turmas::banco::{Banco, NovaEntrega, Prova};
use gandr_turmas::contas::{self, Conta};
use gandr_turmas::demonstracao::{self, DOMINIO, MARCA};
use gandr_turmas::imagens::{self, Dono, Uso};
use gandr_turmas::json::Json;
use gandr_turmas::servidor::{nome_de_arquivo, pasta_da_turma};
use gandr_turmas::{tempo, Config, Exercicios, Nota};

use super::banco::ExerciciosDoGandr;
use super::{abrir_banco, ler_config};
use crate::comandos::valor_de;

const DIA: i64 = 86_400;
const HORA: i64 = 3_600;

/// Título, disciplina e período da turma.
const TITULO: &str = "Algoritmos I, turma A";
const DISCIPLINA: &str = "Algoritmos e Estruturas de Dados I";
const PERIODO: &str = "2026.2";

/// Os alunos: nome e a resposta da lista de soma que cada um entrega.
const ALUNOS: [(&str, &str); 16] = [
    ("Ana Souza", "01_ana_souza.gandr"),
    ("Bruno Lima", "02_bruno_lima.gandr"),
    ("Carla Dias", "03_carla_dias.gandr"),
    ("Diego Alves", "04_diego_alves.gandr"),
    ("Elisa Rocha", "05_elisa_rocha.gandr"),
    ("Fábio Nunes", "06_fabio_nunes.gandr"),
    ("Heitor Reis", "08_heitor_reis.gandr"),
    ("Isabela Costa", "09_isabela_costa.gandr"),
    ("João Pedro Almeida", "10_joao_pedro.gandr"),
    ("Lucas Martins", "12_lucas_martins.gandr"),
    ("Mariana Freitas", "13_mariana_freitas.gandr"),
    ("Olívia Ramos", "15_olivia_ramos.gandr"),
    ("Rafaela Campos", "17_rafaela_campos.gandr"),
    ("Tatiane Moura", "19_tatiane_moura.gandr"),
    ("Wagner Silva", "22_wagner_silva.gandr"),
    ("Breno Cavalcanti", "27_breno_cavalcanti.gandr"),
];

// índices na lista de alunos
const ANA: usize = 0;
const BRUNO: usize = 1;
const CARLA: usize = 2;
const DIEGO: usize = 3;
const ELISA: usize = 4;
const FABIO: usize = 5;
const HEITOR: usize = 6;
const ISABELA: usize = 7;
const JOAO: usize = 8;
const LUCAS: usize = 9;
const MARIANA: usize = 10;
const OLIVIA: usize = 11;
const RAFAELA: usize = 12;
const TATIANE: usize = 13;
const WAGNER: usize = 14;
const BRENO: usize = 15;

/// Segunda tentativa na lista de soma: aluno, horas depois da primeira (ou
/// depois do prazo, quando atrasada) e de onde vem a resposta nova.
enum Refeita {
    Arquivo(&'static str),
    Corrigida(&'static str, &'static str),
}

const SEGUNDAS: [(usize, i64, bool, Refeita); 6] = [
    (
        ELISA,
        26,
        false,
        Refeita::Arquivo("31_felipe_rezende.gandr"),
    ),
    (
        FABIO,
        50,
        false,
        Refeita::Arquivo("34_ingrid_vasconcelos.gandr"),
    ),
    (ISABELA, 20, true, Refeita::Arquivo("35_julio_cesar.gandr")),
    (
        JOAO,
        22,
        false,
        Refeita::Arquivo("36_larissa_queiroz.gandr"),
    ),
    (
        LUCAS,
        3,
        false,
        Refeita::Corrigida("escreva(somma)", "escreva(soma)"),
    ),
    (
        RAFAELA,
        28,
        false,
        Refeita::Arquivo("39_otavio_sampaio.gandr"),
    ),
];

/// Respostas da prova além das 8 de `prova_maior/respostas`.
const PROVA_EXTRAS: [&str; 7] = [
    "funcao maiorDe(n: inteiro): inteiro {
    var m = leia.inteiro();
    para i de 2 ate n {
        var x = leia.inteiro();
        se x > m {
            m = x;
        }
    }
    retorna m;
}

var n = leia.inteiro();
escreva(maiorDe(n));
",
    "var total = leia.inteiro();
var maior = leia.inteiro();
var lidos = 1;
enquanto lidos < total {
    var atual = leia.inteiro();
    se atual > maior {
        maior = atual;
    }
    lidos += 1;
}
escreva(maior);
",
    "var n = leia.inteiro();
var numeros: inteiro[] = [];
para i de 1 ate n {
    numeros.adicionar(leia.inteiro());
}
var maior = numeros[0];
para i de 1 ate n - 1 {
    se numeros[i] > maior {
        maior = numeros[i];
    }
}
escreva(maior);
",
    "var n = leia.inteiro();
var resultado = leia.inteiro();
para i de 2 ate n {
    var v = leia.inteiro();
    se v < resultado {
        resultado = v;
    }
}
escreva(resultado);
",
    "var n = leia.inteiro();
var maior = leia.inteiro();
para i de 2 ate n - 1 {
    var x = leia.inteiro();
    se x > maior {
        maior = x;
    }
}
escreva(maior);
",
    "var n = leia.inteiro();
var maior = leia.inteiro();
para i de 2 ate n {
    var x = leia.inteiro();
    se x > maoir {
        maior = x;
    }
}
escreva(maior);
",
    "var quantos = leia.inteiro();
var topo = leia.inteiro();
para i de 2 ate quantos {
    var lido = leia.inteiro();
    se lido > topo { topo = lido; }
}
escreva(topo);
",
];

/// Quem entrega a lista das notas (aberta) e com qual resposta de
/// `notas/respostas`.
const NOTAS: [(usize, &str, i64); 6] = [
    (ANA, "01_ana_lima.gandr", 30),
    (BRUNO, "02_bruno_reis.gandr", 34),
    (CARLA, "03_carla_dias.gandr", 41),
    (DIEGO, "04_davi_souza.gandr", 47),
    (HEITOR, "05_elisa_prado.gandr", 52),
    (OLIVIA, "06_felipe_costa.gandr", 60),
];

const AJUDA: &str = "\
Uso: gandr turmas demonstracao --config turmas.toml --professor EMAIL [--exercicios PASTA] [--apagar]

Monta uma turma de demonstração com 16 alunos fictícios, uma lista
encerrada, uma prova e uma lista aberta, com entregas corrigidas pelo
corretor, notas à mão com histórico e dicas. O dono é o professor de
--professor, que já precisa ter conta. Os exercícios vêm de
exemplos/exercicios (procurados na pasta atual e na do turmas.toml, ou em
--exercicios). Rodar de novo troca a demonstração anterior por uma nova;
--apagar só apaga. Mexe apenas na turma com \"(demonstração)\" no título e
nas contas @demonstracao.invalid.
";

pub(super) fn cmd_demonstracao(args: &[String]) -> ExitCode {
    if args.iter().any(|a| a == "--ajuda" || a == "-h") {
        print!("{AJUDA}");
        return ExitCode::SUCCESS;
    }
    let config = match ler_config(args, &["--professor", "--exercicios"]) {
        Ok(c) => c,
        Err(c) => return c,
    };
    let b = match abrir_banco(&config) {
        Ok(b) => b,
        Err(c) => return c,
    };
    let criados = config.dados.join("exercicios");
    let apagado = match b.apagar_demonstracao() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("erro: {e}");
            return ExitCode::from(1);
        }
    };
    for t in &apagado.turmas {
        let _ = std::fs::remove_dir_all(criados.join(pasta_da_turma(t)));
    }
    if args.iter().any(|a| a == "--apagar") {
        println!(
            "demonstração apagada: {} turma(s) e {} conta(s) de aluno",
            apagado.turmas.len(),
            apagado.contas
        );
        return ExitCode::SUCCESS;
    }
    let Some(email) = valor_de(args, &["--professor"]) else {
        eprintln!("erro: diga o e-mail do professor dono da turma em --professor");
        eprint!("{AJUDA}");
        return ExitCode::from(64);
    };
    let professor = match b.conta_por_email(email.trim()) {
        Some((c, _)) if c.professor() => c,
        Some((c, _)) => {
            eprintln!("erro: {} é conta de aluno; diga um professor", c.email);
            return ExitCode::from(1);
        }
        None => {
            eprintln!(
                "erro: nenhuma conta com o e-mail {}; crie com\n  gandr turmas professor --config turmas.toml --nome \"Seu Nome\" --email {}",
                email.trim(),
                email.trim()
            );
            return ExitCode::from(1);
        }
    };
    let Some(exemplos) = achar_exemplos(args) else {
        eprintln!(
            "erro: não achei exemplos/exercicios (com soma, prova_maior e notas); rode da raiz do repositório do Gandr ou diga --exercicios PASTA"
        );
        return ExitCode::from(1);
    };
    match montar(&b, &config, &professor, &exemplos, tempo::agora()) {
        Ok(r) => {
            mostrar(&config, &professor, &r, &apagado);
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("erro: a demonstração não foi montada: {e}");
            if let Ok(a) = b.apagar_demonstracao() {
                for t in &a.turmas {
                    let _ = std::fs::remove_dir_all(criados.join(pasta_da_turma(t)));
                }
            }
            ExitCode::from(1)
        }
    }
}

/// A pasta com soma, prova_maior e notas.
fn achar_exemplos(args: &[String]) -> Option<PathBuf> {
    let mut candidatas: Vec<PathBuf> = Vec::new();
    if let Some(p) = valor_de(args, &["--exercicios"]) {
        candidatas.push(PathBuf::from(p));
    }
    candidatas.push(PathBuf::from("exemplos/exercicios"));
    if let Some(c) = valor_de(args, &["--config"]) {
        if let Some(pasta) = Path::new(&c).parent() {
            candidatas.push(pasta.join("exemplos/exercicios"));
        }
    }
    candidatas.into_iter().find(|p| {
        ["soma", "prova_maior", "notas"].iter().all(|e| {
            p.join(e).join("exercicio.toml").is_file() && p.join(e).join("respostas").is_dir()
        })
    })
}

/// O que foi montado, para mostrar no fim.
pub(super) struct Montado {
    pub turma: String,
    pub alunos: Vec<(String, String)>,
    pub senha: String,
    pub atividades: usize,
    pub entregas: usize,
    pub certas: usize,
    pub notas_a_mao: usize,
    pub dicas: usize,
}

struct Montagem<'a> {
    b: &'a Banco,
    exercicios: ExerciciosDoGandr,
    turma: String,
    professor: &'a Conta,
    entregas: usize,
    certas: usize,
}

impl Montagem<'_> {
    /// Corrige a resposta e grava a entrega (e os erros como eventos, como
    /// o servidor faz). Devolve a nota do corretor.
    fn entregar(
        &mut self,
        aluno: &(Conta, String),
        a: &Atividade,
        exercicio: &str,
        codigo: &str,
        quando: i64,
        prova: Option<i64>,
    ) -> Result<Nota, String> {
        let (nota, detalhes) =
            self.exercicios
                .corrigir_detalhado(exercicio, codigo, &aluno.0.nome)?;
        let atrasada =
            prova.is_none() && a.momento(quando) == gandr_turmas::atividades::Momento::Atrasada;
        let final_ = a.nota_final(nota.nota, nota.maximo, atrasada);
        let erros: Vec<(String, Option<i64>)> = detalhes
            .obter("erros")
            .and_then(|x| x.lista())
            .unwrap_or_default()
            .iter()
            .filter_map(|e| {
                let c = e.obter("codigo").and_then(|x| x.texto())?.to_string();
                Some((c, e.obter("linha").and_then(|x| x.inteiro())))
            })
            .collect();
        // antes de entregar, o aluno roda o programa e os testes no editor
        let primeiro_erro = erros.first().cloned();
        self.b.gravar_evento(
            &self.turma,
            &aluno.1,
            exercicio,
            quando - 9 * 60,
            "execucao",
            primeiro_erro.as_ref().map(|e| e.0.as_str()),
            primeiro_erro.as_ref().and_then(|e| e.1),
        )?;
        self.b.gravar_evento(
            &self.turma,
            &aluno.1,
            exercicio,
            quando - 4 * 60,
            "teste",
            primeiro_erro.as_ref().map(|e| e.0.as_str()),
            primeiro_erro.as_ref().and_then(|e| e.1),
        )?;
        self.b.gravar_entrega(&NovaEntrega {
            turma: &self.turma,
            usuario: &aluno.1,
            exercicio,
            quando,
            codigo,
            nota: nota.nota,
            maximo: nota.maximo,
            resumo: &nota.resumo,
            detalhes: &detalhes,
            prova,
            atividade: Some(a.id),
            nota_final: prova.is_none().then_some(final_),
        })?;
        for (c, linha) in &erros {
            self.b.gravar_evento(
                &self.turma,
                &aluno.1,
                exercicio,
                quando,
                "entrega",
                Some(c),
                *linha,
            )?;
        }
        self.b
            .registrar_abertura(&self.turma, &aluno.1, exercicio, quando)?;
        self.entregas += 1;
        if nota.nota >= nota.maximo {
            self.certas += 1;
        }
        Ok(nota)
    }

    fn acao(&self, quando: i64, acao: &str, detalhe: Json) -> Result<(), String> {
        self.b.anotar_acao(
            quando,
            self.professor.id,
            &self.professor.nome,
            Some(&self.turma),
            acao,
            &detalhe.escrever(),
        )
    }

    fn nota(
        &self,
        a: &Atividade,
        aluno: &(Conta, String),
        nota: Option<f64>,
        motivo: &str,
        quando: i64,
    ) -> Result<(), String> {
        self.b
            .dar_nota(a, &aluno.1, nota, motivo, &self.professor.nome, quando)?;
        let mut d = Json::objeto()
            .com("atividade", a.id)
            .com("conta", aluno.0.id)
            .com("motivo", motivo);
        d.inserir("nota", nota.map(Json::from).unwrap_or(Json::Nulo));
        self.acao(quando, "nota", d)
    }

    fn dica(
        &self,
        exercicio: &str,
        aluno: &(Conta, String),
        texto: &str,
        quando: i64,
        lida: bool,
    ) -> Result<(), String> {
        self.b.mandar_dica(
            &self.turma,
            exercicio,
            std::slice::from_ref(&aluno.1),
            texto,
            &self.professor.nome,
            quando,
        )?;
        if lida {
            self.b.dicas_novas(&self.turma, exercicio, &aluno.1)?;
        }
        self.acao(
            quando,
            "dica",
            Json::objeto()
                .com("exercicio", exercicio)
                .com("texto", texto)
                .com("usuarios", Json::Lista(vec![Json::from(aluno.1.as_str())])),
        )
    }
}

/// O código da resposta sem o cabeçalho `// aluno:` dos exemplos.
fn sem_cabecalho(texto: &str) -> String {
    let t = texto.replace("\r\n", "\n");
    t.lines()
        .filter(|l| !l.starts_with("// aluno:") && !l.starts_with("// exercício:"))
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

fn ler(arquivo: &Path) -> Result<String, String> {
    std::fs::read_to_string(arquivo)
        .map(|t| sem_cabecalho(&t))
        .map_err(|e| format!("{}: {e}", arquivo.display()))
}

fn montar(
    b: &Banco,
    config: &Config,
    professor: &Conta,
    exemplos: &Path,
    agora: i64,
) -> Result<Montado, String> {
    let criada = agora - 30 * DIA;
    let turma = b.criar_turma(
        &format!("{TITULO} {MARCA}"),
        Some(DISCIPLINA),
        Some(PERIODO),
        professor,
        criada,
    )?;
    b.trocar_codigo(&turma.id, professor.id, agora, agora + 30 * DIA)?;

    // os exercícios ficam na pasta da turma, como os criados pelo painel
    let pasta = pasta_da_turma(&turma.id);
    let destino = config.dados.join("exercicios").join(&pasta);
    for (origem, slug) in [
        ("soma", "soma"),
        ("prova_maior", "maior"),
        ("notas", "notas"),
    ] {
        let d = destino.join(slug);
        std::fs::create_dir_all(&d).map_err(|e| format!("{}: {e}", d.display()))?;
        std::fs::copy(
            exemplos.join(origem).join("exercicio.toml"),
            d.join("exercicio.toml"),
        )
        .map_err(|e| format!("{}: {e}", d.display()))?;
    }
    let soma = format!("{pasta}/soma");
    let maior = format!("{pasta}/maior");
    let notas = format!("{pasta}/notas");
    let mut so_da_turma = config.clone();
    so_da_turma.exercicios.clear();
    so_da_turma.bancos.clear();
    let exercicios = ExerciciosDoGandr::ler(&so_da_turma)?;
    let ids: Vec<String> = exercicios.listar().into_iter().map(|x| x.id).collect();
    for id in [&soma, &maior, &notas] {
        if !ids.contains(id) {
            return Err(format!("o exercício {id} não foi lido"));
        }
    }

    // os alunos, com uma senha só da demonstração
    let senha = gandr_turmas::aleatorio::identificador(9)?;
    let cifrada = contas::cifrar_senha(&senha)?;
    let mut alunos: Vec<(Conta, String)> = Vec::new();
    for (i, (nome, _)) in ALUNOS.iter().enumerate() {
        let email = format!("{}@{DOMINIO}", nome_de_arquivo(nome).replace('-', "."));
        let id = b.criar_conta(nome, &email, "aluno", Some(&cifrada), criada + HORA)?;
        let conta = b.conta(id).ok_or("a conta do aluno sumiu")?;
        let matricula = format!("2026{:05}", 21_001 + i * 7);
        b.entrar_na_turma(&turma.id, &conta, "aluno", Some(&matricula), criada + HORA)?;
        let usuario = gandr_turmas::turmas::usuario_da_conta(id);
        alunos.push((conta, usuario));
    }

    let mut m = Montagem {
        b,
        exercicios,
        turma: turma.id.clone(),
        professor,
        entregas: 0,
        certas: 0,
    };
    m.acao(
        criada + HORA,
        "alunos/importar",
        Json::objeto().com("alunos", ALUNOS.len() as i64),
    )?;

    // Lista 1: soma, encerrada, 3 tentativas e 20% de desconto no atraso
    let abre1 = agora - 24 * DIA;
    let mut lista1 = Atividade {
        id: 0,
        turma: turma.id.clone(),
        alvo: Alvo::Exercicio(soma.clone()),
        titulo: "Lista 1: soma de uma lista".into(),
        abre: Some(abre1),
        prazo: Some(abre1 + 7 * DIA),
        nota_maxima: 10.0,
        tentativas: 3,
        aceita_atraso: true,
        desconto: 20,
        peso: 1.0,
        criada: abre1 - DIA,
    };
    lista1.id = b.criar_atividade(&lista1, professor.id, abre1 - DIA)?;
    m.acao(
        abre1 - DIA,
        "atividades",
        Json::objeto().com("titulo", lista1.titulo.as_str()),
    )?;
    let respostas_soma = exemplos.join("soma/respostas");
    let mut primeira: Vec<i64> = vec![0; ALUNOS.len()];
    for (i, (_, arquivo)) in ALUNOS.iter().enumerate() {
        if i == WAGNER {
            continue; // não entregou a lista 1
        }
        let quando = abre1 + (1 + (i as i64 % 5)) * DIA + (9 + (i as i64 * 3) % 10) * HORA;
        primeira[i] = quando;
        let codigo = ler(&respostas_soma.join(arquivo))?;
        m.b.registrar_abertura(&m.turma, &alunos[i].1, &soma, quando - 2 * HORA)?;
        m.entregar(&alunos[i], &lista1, &soma, &codigo, quando, None)?;
    }
    for (i, horas, atrasada, refeita) in &SEGUNDAS {
        let quando = if *atrasada {
            lista1.prazo.unwrap_or(agora) + horas * HORA
        } else {
            primeira[*i] + horas * HORA
        };
        let codigo = match refeita {
            Refeita::Arquivo(a) => ler(&respostas_soma.join(a))?,
            Refeita::Corrigida(de, para) => {
                ler(&respostas_soma.join(ALUNOS[*i].1))?.replace(de, para)
            }
        };
        m.entregar(&alunos[*i], &lista1, &soma, &codigo, quando, None)?;
    }
    let prazo1 = lista1.prazo.unwrap_or(agora);
    m.dica(
        &soma,
        &alunos[ELISA],
        "Recursão fica para Algoritmos II. Tente acumular a soma num laço para.",
        primeira[ELISA] + 4 * HORA,
        true,
    )?;
    m.dica(
        &soma,
        &alunos[LUCAS],
        "Confira o nome da variável na última linha: somma tem um m a mais.",
        primeira[LUCAS] + HORA,
        true,
    )?;
    let mut notas_a_mao = 0;
    m.nota(
        &lista1,
        &alunos[MARIANA],
        Some(4.0),
        "O laço está certo; o erro foi só o tipo texto na linha 2.",
        prazo1 + 2 * DIA,
    )?;
    m.nota(
        &lista1,
        &alunos[MARIANA],
        Some(5.0),
        "Na revisão em sala ela explicou a correção do tipo.",
        prazo1 + 4 * DIA,
    )?;
    m.nota(
        &lista1,
        &alunos[DIEGO],
        Some(10.0),
        "O teste que falhou lia uma entrada a mais por causa do enunciado, que já foi corrigido.",
        prazo1 + 2 * DIA + 3 * HORA,
    )?;
    m.nota(
        &lista1,
        &alunos[BRENO],
        Some(10.0),
        "Pedido de revisão do erro de execução.",
        prazo1 + 3 * DIA,
    )?;
    m.nota(
        &lista1,
        &alunos[BRENO],
        None,
        "Voltei para a nota do corretor: o erro de execução era da resposta mesmo.",
        prazo1 + 3 * DIA + 5 * HORA,
    )?;
    notas_a_mao += 5;

    // Prova 1: maior número, duas horas, peso 2
    let inicio = agora - 10 * DIA - 2 * HORA;
    let prova = Prova {
        id: 0,
        turma: turma.id.clone(),
        titulo: "Prova 1: maior número".into(),
        inicio,
        fim: inicio + 2 * HORA,
        exercicios: vec![maior.clone()],
        aleatoria: false,
        bloquear_colar: true,
    };
    let modelo_prova = Atividade {
        id: 0,
        turma: turma.id.clone(),
        alvo: Alvo::Prova(0),
        titulo: prova.titulo.clone(),
        abre: Some(prova.inicio),
        prazo: Some(prova.fim),
        nota_maxima: 10.0,
        tentativas: 0,
        aceita_atraso: false,
        desconto: 0,
        peso: 2.0,
        criada: inicio - 5 * DIA,
    };
    let id_prova_atividade =
        b.criar_prova_e_atividade(&prova, &modelo_prova, professor.id, inicio - 5 * DIA)?;
    let prova1 = b
        .atividade(id_prova_atividade)
        .ok_or("a atividade da prova sumiu")?;
    let id_prova = prova1.prova().ok_or("a atividade não abre a prova")?;
    let prova = b.prova(id_prova)?.ok_or("a prova sumiu")?;
    m.acao(
        inicio - 5 * DIA,
        "atividades",
        Json::objeto().com("titulo", prova1.titulo.as_str()),
    )?;
    let mut respostas_prova: Vec<String> = Vec::new();
    let mut arquivos: Vec<PathBuf> = std::fs::read_dir(exemplos.join("prova_maior/respostas"))
        .map_err(|e| e.to_string())?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "gandr"))
        .collect();
    arquivos.sort();
    for a in &arquivos {
        respostas_prova.push(ler(a)?);
    }
    respostas_prova.extend(PROVA_EXTRAS.iter().map(|s| s.to_string()));
    let mut k = 0;
    for (i, aluno) in alunos.iter().enumerate() {
        if i == RAFAELA {
            continue; // faltou à prova
        }
        let Some(codigo) = respostas_prova.get(k) else {
            break;
        };
        let comecou = inicio + (2 + k as i64) * 60;
        m.b.comecar_prova(&prova, &aluno.1, comecou, k as u64)?;
        m.b.registrar_abertura(&m.turma, &aluno.1, &maior, comecou)?;
        let quando = comecou + (25 + (k as i64 * 11) % 70) * 60;
        let codigo = codigo.clone();
        m.entregar(aluno, &prova1, &maior, &codigo, quando, Some(prova.id))?;
        m.b.terminar_prova(prova.id, &aluno.1, quando + 2 * 60)?;
        k += 1;
    }
    // quem tentou colar e quem saiu da janela durante a prova
    m.b.marcar_prova(prova.id, &alunos[JOAO].1, "colagem")?;
    m.b.marcar_prova(prova.id, &alunos[JOAO].1, "colagem")?;
    m.b.marcar_prova(prova.id, &alunos[TATIANE].1, "saida")?;
    let fim = prova.fim;
    m.nota(
        &prova1,
        &alunos[ANA],
        Some(10.0),
        "Critério de legibilidade e nomes avaliado: nomes claros e laço simples.",
        fim + DIA,
    )?;
    m.nota(
        &prova1,
        &alunos[BRUNO],
        Some(10.0),
        "Critério de legibilidade e nomes avaliado: bons nomes e comentários na medida.",
        fim + DIA + 10 * 60,
    )?;
    m.nota(
        &prova1,
        &alunos[CARLA],
        Some(9.0),
        "Critério de legibilidade: nomes bons, mas o enquanto podia ser um para.",
        fim + DIA + 20 * 60,
    )?;
    notas_a_mao += 3;

    // Lista 2: notas da turma, aberta agora, sem limite de tentativas
    let abre2 = agora - 3 * DIA;
    let mut lista2 = Atividade {
        id: 0,
        turma: turma.id.clone(),
        alvo: Alvo::Exercicio(notas.clone()),
        titulo: "Lista 2: média, maior nota e acima da média".into(),
        abre: Some(abre2),
        prazo: Some(agora + 4 * DIA),
        nota_maxima: 10.0,
        tentativas: 0,
        aceita_atraso: false,
        desconto: 0,
        peso: 1.0,
        criada: abre2 - HORA,
    };
    lista2.id = b.criar_atividade(&lista2, professor.id, abre2 - HORA)?;
    let lista2_da_mensagem = (lista2.id, lista2.titulo.clone());
    m.acao(
        abre2 - HORA,
        "atividades",
        Json::objeto().com("titulo", lista2.titulo.as_str()),
    )?;
    let respostas_notas = exemplos.join("notas/respostas");
    for (i, arquivo, horas) in &NOTAS {
        let quando = abre2 + horas * HORA;
        let codigo = ler(&respostas_notas.join(arquivo))?;
        m.b.registrar_abertura(&m.turma, &alunos[*i].1, &notas, quando - 3 * HORA)?;
        m.entregar(&alunos[*i], &lista2, &notas, &codigo, quando, None)?;
    }
    // quem abriu e ainda está travado
    for (i, erro, linha, horas) in [
        (LUCAS, "E2101", 9, 20),
        (ISABELA, "E3002", 7, 26),
        (TATIANE, "E2003", 4, 44),
    ] {
        let quando = abre2 + horas * HORA;
        m.b.registrar_abertura(&m.turma, &alunos[i].1, &notas, quando)?;
        for n in 0..3 {
            m.b.gravar_evento(
                &m.turma,
                &alunos[i].1,
                &notas,
                quando + n * 7 * 60,
                "execucao",
                Some(erro),
                Some(linha),
            )?;
        }
    }
    // os erros que muitos cometem numa turma de verdade, antes de acertar
    // (ou não): ler uma entrada a mais, esquecer de declarar, dividir por
    // zero quando a lista vem vazia e misturar texto com número
    let lista2 = |horas: i64| abre2 + horas * HORA;
    let comuns: [(usize, &str, &str, i64, i64); 19] = [
        (DIEGO, &soma, "E3030", 6, primeira[DIEGO] - 50 * 60),
        (ELISA, &soma, "E3030", 6, primeira[ELISA] - 40 * 60),
        (RAFAELA, &soma, "E3030", 5, primeira[RAFAELA] - 35 * 60),
        (BRENO, &soma, "E3030", 6, primeira[BRENO] - 45 * 60),
        (JOAO, &soma, "E3030", 6, primeira[JOAO] - 30 * 60),
        (CARLA, &soma, "E3030", 5, primeira[CARLA] - 55 * 60),
        (MARIANA, &soma, "E2101", 4, primeira[MARIANA] - 25 * 60),
        (FABIO, &soma, "E2101", 5, primeira[FABIO] - 20 * 60),
        (OLIVIA, &soma, "E2101", 3, primeira[OLIVIA] - 15 * 60),
        (CARLA, &notas, "E3002", 6, lista2(38)),
        (HEITOR, &notas, "E3002", 6, lista2(49)),
        (BRUNO, &notas, "E3002", 7, lista2(31)),
        (LUCAS, &notas, "E3002", 7, lista2(23)),
        (TATIANE, &notas, "E3002", 6, lista2(45)),
        (ANA, &notas, "E3002", 6, lista2(28)),
        (MARIANA, &notas, "E2003", 4, lista2(50)),
        (WAGNER, &notas, "E2003", 4, lista2(55)),
        (DIEGO, &notas, "E2003", 5, lista2(44)),
        (FABIO, &notas, "E3002", 6, lista2(58)),
    ];
    for (i, ex, erro, linha, quando) in comuns {
        m.b.registrar_abertura(&m.turma, &alunos[i].1, ex, quando - 10 * 60)?;
        for n in 0..2 {
            m.b.gravar_evento(
                &m.turma,
                &alunos[i].1,
                ex,
                quando + n * 4 * 60,
                "execucao",
                Some(erro),
                Some(linha),
            )?;
        }
    }
    m.dica(
        &notas,
        &alunos[BRUNO],
        "A saída precisa seguir o formato do enunciado: média:, maior: e acima da média:, uma por linha.",
        abre2 + 40 * HORA,
        false,
    )?;
    m.dica(
        &notas,
        &alunos[OLIVIA],
        "Sua resposta usa recurso de um nível acima. Nesta lista, fique em Algoritmos I.",
        abre2 + 63 * HORA,
        false,
    )?;
    m.dica(
        &notas,
        &alunos[LUCAS],
        "O nome da lista na linha 9 não é o mesmo que você declarou no começo.",
        abre2 + 22 * HORA,
        true,
    )?;

    // a última vez que cada um abriu a turma
    for (i, aluno) in alunos.iter().enumerate() {
        b.marcar_visto(&turma.id, aluno.0.id, agora - (1 + i as i64 % 6) * HORA * 7);
    }
    b.marcar_visto(&turma.id, professor.id, agora - HORA);

    // a escola inventada da demonstração: logo desenhada, capa da galeria e a
    // cor tirada da logo; 7 alunos com ilustração no lugar da foto
    let logo = |bytes: &[u8], uso| -> Result<(), String> {
        let limpa = imagens::limpar(bytes, uso)?;
        b.guardar_imagem(&Dono::Turma(turma.id.clone()), uso, &limpa, criada)?;
        Ok(())
    };
    logo(include_bytes!("demonstracao/logo.png"), Uso::Logo)?;
    logo(
        include_bytes!("demonstracao/logo-escuro.png"),
        Uso::LogoEscuro,
    )?;
    b.definir_aparencia(&turma.id, Some("arvore"), 0.5, Some("#6d3fc0"))?;
    const ILUSTRACOES: [&[u8]; 7] = [
        include_bytes!("demonstracao/aluno-1.jpg"),
        include_bytes!("demonstracao/aluno-2.jpg"),
        include_bytes!("demonstracao/aluno-3.jpg"),
        include_bytes!("demonstracao/aluno-4.jpg"),
        include_bytes!("demonstracao/aluno-5.jpg"),
        include_bytes!("demonstracao/aluno-6.jpg"),
        include_bytes!("demonstracao/aluno-7.jpg"),
    ];
    for (k, i) in [ANA, CARLA, DIEGO, ISABELA, LUCAS, OLIVIA, TATIANE]
        .into_iter()
        .enumerate()
    {
        let limpa = imagens::limpar(ILUSTRACOES[k], Uso::Foto)?;
        b.guardar_imagem(
            &Dono::Conta(alunos[i].0.id),
            Uso::Foto,
            &limpa,
            criada + HORA,
        )?;
    }

    mensagens_da_demonstracao(
        b,
        &turma.id,
        professor,
        &alunos,
        &lista2_da_mensagem,
        prova1.id,
        agora,
    )?;

    let entregas = m.entregas;
    Ok(Montado {
        turma: turma.titulo,
        alunos: alunos
            .iter()
            .map(|(c, _)| (c.nome.clone(), c.email.clone()))
            .collect(),
        senha,
        atividades: 3,
        entregas,
        certas: m.certas,
        notas_a_mao,
        dicas: 5,
    })
}

fn mostrar(config: &Config, professor: &Conta, r: &Montado, apagado: &demonstracao::Apagado) {
    if !apagado.turmas.is_empty() {
        println!("a demonstração anterior foi apagada e montada de novo");
    }
    println!("turma de demonstração pronta: {}", r.turma);
    println!(
        "  {} alunos, {} atividades, {} entregas corrigidas ({} com a nota cheia), {} mudanças de nota à mão e {} dicas",
        r.alunos.len(),
        r.atividades,
        r.entregas,
        r.certas,
        r.notas_a_mao,
        r.dicas
    );
    println!();
    println!(
        "entre como professor com {} em {}",
        professor.email,
        contas::link_da_tela(&config.endereco, "", "").trim_end_matches("#=")
    );
    println!("para entrar como aluno, use um destes e-mails com a senha abaixo:");
    for (nome, email) in &r.alunos {
        println!("  {email}  ({nome})");
    }
    println!("senha dos alunos da demonstração: {}", r.senha);
    println!("(a senha muda cada vez que este comando roda e só vale para essas contas)");
    println!();
    println!(
        "se o servidor já estava rodando, pare e suba de novo para ele ler os exercícios da turma"
    );
    println!("para apagar a demonstração: gandr turmas demonstracao --config turmas.toml --apagar");
}

/// Mensagens, conversas e notificações da demonstração: um aviso lido pela
/// maioria, uma mensagem para quem não entregou a Lista 2 com duas respostas,
/// uma agendada, um rascunho, uma conversa aberta por uma aluna e a regra do
/// lembrete ligada. Nada sai por e-mail: as contas são @demonstracao.invalid.
fn mensagens_da_demonstracao(
    b: &Banco,
    turma: &str,
    professor: &Conta,
    alunos: &[(Conta, String)],
    lista2: &(i64, String),
    prova1: i64,
    agora: i64,
) -> Result<(), String> {
    use gandr_turmas::avisos::Nova;
    use gandr_turmas::mensagens::corpo_de_texto;
    let link_turma = format!("/editor/turmas.html#abrir={turma}");
    let nota = |conta: i64,
                tipo: &'static str,
                titulo: String,
                texto: String,
                link: String,
                grupo: Option<String>,
                autor: Option<String>,
                quando: i64| {
        b.guardar_notificacao(
            &Nova {
                conta,
                tipo,
                turma: Some(turma.to_string()),
                titulo,
                titulo_varios: None,
                texto,
                link,
                grupo,
                autor,
            },
            false,
            quando,
        )
    };

    // 1. aviso para a turma toda, há dois dias; 12 dos 16 já leram
    let enviado = agora - 2 * DIA - 3 * HORA;
    let aviso = b.salvar_mensagem(
        None,
        turma,
        professor.id,
        &Json::objeto()
            .com("tipo", "aviso")
            .com("assunto", "A Prova 1 vai ser no laboratório 3")
            .com(
                "corpo",
                corpo_de_texto("Olá, {primeiro_nome}.\n\nA Prova 1 mudou de sala: vai ser no laboratório 3, no mesmo horário. Chegue uns minutos antes para abrir o editor com calma.\n\nAté lá."),
            )
            .com("destino", Json::objeto().com("tipo", "turma")),
        enviado - 600,
    )?;
    b.mensagem_enviada(aviso, enviado);
    for (i, (c, _)) in alunos.iter().enumerate() {
        let (n, _) = nota(
            c.id,
            "aviso",
            "A Prova 1 vai ser no laboratório 3".into(),
            format!(
                "Olá, {}. A Prova 1 mudou de sala: vai ser no laboratório 3, no mesmo horário.",
                c.nome.split(' ').next().unwrap_or("")
            ),
            format!("{link_turma}&mensagem={aviso}"),
            None,
            Some(professor.nome.clone()),
            enviado,
        )?;
        b.anotar_destinatario(aviso, c.id, Some(n), None, None);
        if i % 4 != 3 {
            let quando = enviado + (i as i64 + 1) * 47 * 60;
            b.ler_mensagem(aviso, c.id, quando);
            b.ler_notificacoes(c.id, &[n], true, quando)?;
        }
    }

    // 2. para quem ainda não entregou a Lista 2, ontem, aceitando resposta
    let ontem = agora - DIA + 2 * HORA;
    let destino = Json::objeto().com("tipo", "nao_entregou");
    let faltam = b.destinatarios(turma, &destino, Some(lista2.0), agora);
    let cobranca = b.salvar_mensagem(
        None,
        turma,
        professor.id,
        &Json::objeto()
            .com("tipo", "mensagem")
            .com("assunto", "{atividade}: ainda sem a sua entrega")
            .com(
                "corpo",
                corpo_de_texto("Olá, {primeiro_nome}.\n\nAinda não recebi a sua entrega da {atividade}, que fecha {prazo}. Se travou em alguma parte, me responda por aqui que eu ajudo.\n\n{link}"),
            )
            .com("destino", destino)
            .com("atividade", lista2.0)
            .com("responder", true),
        ontem - 900,
    )?;
    b.mensagem_enviada(cobranca, ontem);
    for (k, d) in faltam.iter().enumerate() {
        let (n, _) = nota(
            d.conta,
            "mensagem",
            format!("{}: ainda sem a sua entrega", lista2.1),
            format!(
                "Olá, {}. Ainda não recebi a sua entrega da {}.",
                d.nome.split(' ').next().unwrap_or(""),
                lista2.1
            ),
            format!("{link_turma}&mensagem={cobranca}"),
            None,
            Some(professor.nome.clone()),
            ontem,
        )?;
        b.anotar_destinatario(cobranca, d.conta, Some(n), None, None);
        if k % 3 != 2 {
            b.ler_mensagem(cobranca, d.conta, ontem + (k as i64 + 1) * 31 * 60);
        }
    }
    let respostas = [
        "Professor, travei no acima da média: a média dá certo mas a contagem sai sempre zero.",
        "Vou entregar hoje à noite, estava sem computador.",
    ];
    for (k, d) in faltam.iter().take(2).enumerate() {
        let quando = ontem + (3 + k as i64 * 2) * HORA;
        b.ler_mensagem(cobranca, d.conta, quando - 600);
        b.responder(cobranca, d.conta, d.conta, respostas[k], quando)?;
        nota(
            professor.id,
            "mensagem_aluno",
            format!("{} respondeu: {}", d.nome, lista2.1),
            respostas[k].into(),
            format!("/editor/painel.html?turma={turma}#parte=mensagens&mensagem={cobranca}"),
            Some(format!("resposta:{cobranca}:{}", d.conta)),
            Some(d.nome.clone()),
            quando,
        )?;
    }

    // 3. agendada para amanhã às 8h
    let amanha = (agora / DIA + 1) * DIA + 11 * HORA;
    let agendada = b.salvar_mensagem(
        None,
        turma,
        professor.id,
        &Json::objeto()
            .com("tipo", "aviso")
            .com("assunto", "Lista 3 no ar na segunda")
            .com("corpo", corpo_de_texto("Olá, {primeiro_nome}.\n\nA Lista 3, de pilhas e filas, abre na segunda às 8h. Ela vale o dobro da Lista 2."))
            .com("destino", Json::objeto().com("tipo", "turma")),
        agora - 2 * HORA,
    )?;
    b.agendar_mensagem(agendada, turma, amanha, agora - HORA)?;

    // 4. rascunho começado
    b.salvar_mensagem(
        None,
        turma,
        professor.id,
        &Json::objeto()
            .com("tipo", "aviso")
            .com("assunto", "Uma dica para a Lista 2")
            .com("corpo", corpo_de_texto("Olá, {primeiro_nome}.\n\nVi que muita gente parou no mesmo ponto da {atividade}: a contagem dos que ficaram acima da média. Uma dica: calcule a média antes de começar a contar."))
            .com("destino", Json::objeto().com("tipo", "nao_entregou"))
            .com("atividade", lista2.0),
        agora - 40 * 60,
    )?;

    // 5. conversa aberta pela Carla, sem resposta ainda
    let carla = &alunos[CARLA].0;
    let quando = agora - 3 * HORA;
    let conversa = b.salvar_mensagem(
        None,
        turma,
        carla.id,
        &Json::objeto()
            .com("tipo", "conversa")
            .com("assunto", "Posso refazer a Prova 1?")
            .com("corpo", Json::Lista(vec![]))
            .com("destino", Json::objeto().com("tipo", "professores")),
        quando,
    )?;
    b.mensagem_enviada(conversa, quando);
    let texto = "Professor, no dia da Prova 1 eu estava com febre e fui mal. Tem alguma chance de fazer uma segunda chamada?";
    b.responder(conversa, carla.id, carla.id, texto, quando)?;
    b.anotar_destinatario(conversa, professor.id, None, None, None);
    nota(
        professor.id,
        "mensagem_aluno",
        format!("{} escreveu: Posso refazer a Prova 1?", carla.nome),
        texto.into(),
        format!("/editor/painel.html?turma={turma}#parte=mensagens&mensagem={conversa}"),
        Some(format!("conversa:{conversa}")),
        Some(carla.nome.clone()),
        quando,
    )?;

    // notificações do professor: entregas juntas, prova para avaliar
    for (k, (c, _)) in alunos.iter().take(5).enumerate() {
        b.guardar_notificacao(
            &Nova {
                conta: professor.id,
                tipo: "entrega",
                turma: Some(turma.to_string()),
                titulo: format!("{} entregou a {}", c.nome, lista2.1),
                titulo_varios: Some(format!("{{n}} entregas na {}", lista2.1)),
                texto: format!("{}, nota 10 de 10", c.nome),
                link: format!(
                    "/editor/painel.html?turma={turma}#parte=corrigir&atividade={}",
                    lista2.0
                ),
                grupo: Some(format!("entrega:{}", lista2.0)),
                autor: Some(c.nome.clone()),
            },
            false,
            agora - (5 - k as i64) * 40 * 60,
        )?;
    }
    nota(
        professor.id,
        "avaliar",
        "12 entregas da Prova 1 para avaliar à mão".into(),
        "Os testes já deram a nota; falta o seu olhar no código.".into(),
        format!("/editor/painel.html?turma={turma}#parte=corrigir&atividade={prova1}"),
        Some(format!("avaliar:{prova1}")),
        None,
        agora - 6 * HORA,
    )?;
    nota(
        professor.id,
        "aluno_entrou",
        format!("{} entrou na turma", alunos[BRENO].0.nome),
        "Pelo código de entrada.".into(),
        format!("/editor/painel.html?turma={turma}#parte=alunos"),
        None,
        None,
        agora - 4 * DIA,
    )?;

    // a regra do lembrete, ligada
    b.salvar_regra(
        turma,
        "lembrete",
        &Json::objeto().com("ligada", true),
        agora - 3 * DIA,
    )?;
    Ok(())
}
