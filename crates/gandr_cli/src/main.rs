//! `gandr`: a linha de comando da linguagem Gandr.

use gandr_cli::{
    compilar_projeto, desmontar_proto, executar_projeto, ler_do_disco, nova_vm,
    renderizar_no_projeto, Modulo, Projeto,
};
use gandr_diagnosticos::{
    explicacao_longa, renderizar_json, renderizar_terminal, titulo_do_codigo, Diagnostico, Estilo,
    Fonte, CODIGOS,
};
use gandr_vm::{Captura, Terminal};
use std::io::{IsTerminal, Write};
use std::path::Path;
use std::process::ExitCode;

mod ajuda;
mod comandos;
mod repl;

const AJUDA: &str = "\
Gandr: linguagem de programação em português para o ensino de computação

Uso:
  gandr <arquivo.gandr> [args...]    executa o programa (args vão para sistema.argumentos())
  gandr -c <código> [args...]        executa o código escrito na própria linha
  gandr - [args...]                  executa o programa lido da entrada padrão
  gandr executar <arquivo.gandr>     executa com opções (antes ou logo depois do arquivo):
        --entrada <arquivo>          lê a entrada de um arquivo em vez do teclado
        --passos <n>                 para o programa depois de n instruções
        --nível <nível>              impõe um nível (algoritmos1, algoritmos2, poo,
                                     estruturas, completo) a todos os arquivos
        --medir                      no fim, escreve a medição do programa inteiro
                                     (comparações, trocas, acessos, passos, tempo)
        --semente <n>                números aleatórios repetíveis (mesma semente,
                                     mesma sequência)
        --grafico <arquivo.svg>      grava o gráfico de cada `contar operacoes` em SVG
        --permitir-ffi               deixa o programa chamar bibliotecas nativas
                                     (blocos `externo`; veja docs/compilacao.md)
        --sem-nativo                 tudo no interpretador, sem compilar as funções
                                     e os laços numéricos para código de máquina
        --passo-a-passo              anda pela execução para frente e para trás,
                                     vendo a linha, as variáveis e a memória
        --                           o que vem depois vai inteiro para o programa
  gandr rastrear <arquivo>           explica cada passo da execução em texto
        --json                       o rastro completo (pilha, montão, saída) em JSON
        --entrada <arquivo>          entrada do programa
        --max-passos <n>             grava no máximo n passos (padrão 10000)
  gandr desenhar <arquivo>           desenha as estruturas marcadas com @visualizar:
                                     um arquivo por chamada de desenhar (ou por passo
                                     em que uma estrutura muda)
        --formato <f>                svg (padrão) ou texto (sem --saida, na tela)
        --saida <pasta>              onde gravar (padrão: desenhos/)
        --entrada <arquivo>          entrada do programa
  gandr formatar <arquivos ou pastas>  formata o código no estilo padrão
        --verificar                  só diz quais arquivos precisam de formatação
        --mostrar                    escreve o resultado na tela em vez de gravar
        --largura <n>                largura máxima da linha (padrão 100)
  gandr migrar <arquivos ou pastas>    põe `;` no fim das instruções (código anterior à regra)
        --verificar                  só diz quais arquivos precisam de `;`
  gandr documentar [arquivos ou pastas]  páginas de referência a partir dos
                                     comentários /// e /** */ (padrão: a pasta atual)
        --saida <pasta>              onde gravar (padrão: docs-gandr/)
        --formato <f>                html (padrão) ou markdown
        --titulo <texto>             título do índice
        --privados                   inclui os membros privados
  gandr diagrama classes <arquivo>   diagrama de classes UML
  gandr diagrama fluxo <arquivo> [função]  fluxograma do programa ou de uma função
  gandr diagrama chamadas <arquivo>  árvore de chamadas de uma execução (recursão)
  gandr diagrama <tipo UML> <arquivo> [foco]  um dos 14 diagramas da UML 2.5 (objetos,
                                     pacotes, componentes, estrutura, implantacao, perfil,
                                     casos_de_uso, atividade, estados, sequencia, comunicacao,
                                     visao_geral, tempo), em svg ou json
        --formato <f>                mermaid (padrão), plantuml, svg, json ou texto
        --saida <arquivo>            grava num arquivo em vez da tela
  gandr traduzir <arquivo>           traduz VisuAlg (.alg), Portugol Studio (.por)
                                     e outros dialetos para Gandr
                                     (esses arquivos também rodam direto com gandr)
  gandr traduzir <arquivo.gandr> --para python|javascript|java
                                     traduz um programa Gandr (e os módulos que ele
                                     importa) para Python 3, JavaScript ou Java
        --saida <pasta>              grava os arquivos e o módulo de apoio na pasta
        --forçar                     traduz mesmo o que não tem tradução fiel
  gandr testar [arquivos ou pastas]  roda os testes (arquivos *.teste.gandr)
        --filtro <texto>             só os testes cujo nome contém o texto (pode
                                     repetir; =nome exige o nome completo)
        --formato <f>                texto (padrão), tap, junit ou json
        --saida <arquivo>            grava o resultado num arquivo
        --cobertura                  cobertura por linha (e cobertura.lcov)
        --lcov <arquivo>             grava a cobertura LCOV neste arquivo
  gandr novo projeto <pasta>         cria um projeto (pacote.toml, programa, módulo e teste)
  gandr novo turma <pasta>           cria a pasta de uma turma: pacote.toml com o nível
                                     padrão e níveis próprios (recursos permitidos e
                                     proibidos, como proibir `ordenar`), exemplos e
                                     um exercício para o corretor
  gandr pacote novo <nome>           cria um pacote (biblioteca) para publicar
  gandr pacote adicionar <nome>[@versão]  põe uma dependência no pacote.toml e instala
        --git <url> [--etiqueta e]   do GitHub (ou --commit, --ramo)
        --caminho <pasta>            de uma pasta local
        --dev                        só para os testes
  gandr pacote remover <nome>        tira uma dependência
  gandr pacote instalar              resolve as versões, baixa e grava a pacote.trava
  gandr pacote atualizar [nomes]     versões mais novas dentro do que o pacote.toml permite
  gandr pacote árvore                mostra as dependências
  gandr pacote buscar <termo>        procura no registro (GANDR_REGISTRO troca o registro)
  gandr pacote empacotar             gera o arquivo do pacote e a entrada do índice
  gandr pacote publicar              publica no registro (num registro remoto, só prepara
                                     o pedido de junção; nada é enviado)
  gandr exercicio novo <pasta>       cria um exercício de exemplo
  gandr exercicio empacotar <exercicio.toml>  gera o JSON do exercício (sem os
                                     testes ocultos) para o editor web
  gandr corrigir <exercicio.toml> <respostas/>  corrige as respostas da turma:
                                     notas.csv e um relatório por aluno
        --saida <pasta>              onde gravar (padrão: correcao/ ao lado)
        --formato <f>                também grava junit ou tap
        --similaridade[=<x>]         pares de respostas parecidas (similaridade.html)
  gandr compilar <arquivo.gandr>     gera um executável que roda sem o gandr instalado
        -o <arquivo>                 nome do executável (padrão: o do programa)
        --alvo atual                 o sistema deste gandr (o único alvo)
        --runtime <gandr>            usa o gandr de outro sistema como runtime
        --permitir-ffi               deixa o programa chamar bibliotecas nativas
        --para c                     gera C legível em vez do executável
        --construir                  com --para c, compila o C com o cc do sistema
  gandr similaridade <respostas/>    compara as respostas duas a duas (tokens,
                                     winnowing e estrutura da árvore)
        --limite <x>                 semelhança mínima (padrão 0.8)
        --base <arquivo>             código do professor, descontado
        --saida <destino>            relatório .html, .json ou .txt
  gandr turmas servir --config turmas.toml
                                     a plataforma de turmas: contas com e-mail e
                                     senha, o editor web e o painel do professor
                                     (guia em docs/turmas.md)
  gandr turmas professor --config turmas.toml --nome <n> --email <e>
                                     cria um professor e mostra o link de
                                     primeiro acesso
  gandr verificar <arquivo.gandr>    só verifica (sintaxe e tipos), sem executar
        --json                       diagnósticos em JSON, para editores
  gandr bytecode <arquivo.gandr>     mostra o bytecode que a máquina virtual executa
  gandr medir-desempenho [pasta]     mede o tempo da máquina virtual nos programas
                                     de benchmarks/ (--rodadas <n>, --só <nome>)
  gandr cst <arquivo.gandr>          mostra a árvore sintática concreta (com espaços
                                     e comentários), para depuração
  gandr explicar <código>            explica um erro, por exemplo: gandr explicar E2001
  gandr explicar --todos             lista todos os códigos de erro
  gandr livro [capítulo]             lista os capítulos do livro-texto ou mostra um (gandr livro 7)
  gandr ajuda <nome> [arquivo]       explica uma palavra-chave, tipo, função, método
                                     (texto.dividir), módulo ou classe do arquivo
                                     (também estruturas.Pilha, algoritmos)
  gandr fonte <módulo>[.<nome>]      mostra o código de um módulo da biblioteca escrito
                                     em Gandr, por exemplo: gandr fonte estruturas.Pilha
  gandr repl                         modo interativo (também: gandr sem argumentos)
  gandr lsp                          servidor de linguagem (LSP) para editores, pela
                                     entrada e saída padrão
  gandr dap                          depurador (DAP) para editores, pela entrada e
                                     saída padrão
  gandr depurar --texto <arquivo>    depurador em texto, com comandos em português
                                     (passo, continuar, pilha, variáveis, parar em
                                     <linha>, voltar); digite ajuda para a lista
        --porta <n>                  atende por TCP em 127.0.0.1:n em vez do teclado
        --entrada <arquivo>          entrada do programa
  gandr <comando> --ajuda            só a parte desta ajuda que fala do comando
  gandr --versão                     mostra a versão
";

/// Comandos com uma ajuda própria, mais completa que o trecho da geral.
const COM_AJUDA_PROPRIA: [&str; 8] = [
    "testar",
    "corrigir",
    "similaridade",
    "documentar",
    "pacote",
    "pacotes",
    "turmas",
    "medir-desempenho",
];

/// O trecho da ajuda geral que fala de `comando`, com as opções dele.
fn ajuda_do_comando(comando: &str) -> String {
    let mut trecho = String::new();
    let mut dentro = false;
    for linha in AJUDA.lines() {
        if let Some(uso) = linha.strip_prefix("  gandr ") {
            dentro = uso.split_whitespace().next() == Some(comando);
        }
        if dentro {
            trecho.push_str(linha);
            trecho.push('\n');
        }
    }
    trecho
}

fn estilo() -> Estilo {
    if std::env::var_os("NO_COLOR").is_none() && std::io::stderr().is_terminal() {
        Estilo::Colorido
    } else {
        Estilo::Simples
    }
}

pub(crate) fn mostrar(diags: &[Diagnostico], fonte: &Fonte) {
    let e = estilo();
    let mut err = std::io::stderr().lock();
    for d in diags {
        let _ = writeln!(err, "{}", renderizar_terminal(d, fonte, e));
    }
}

fn resumo(diags: &[Diagnostico]) {
    let erros = diags.iter().filter(|d| d.eh_erro()).count();
    if erros > 0 {
        let s = if erros == 1 {
            "1 erro encontrado".to_string()
        } else {
            format!("{erros} erros encontrados")
        };
        eprintln!("{s}; o programa não foi executado.");
    }
}

fn ler_arquivo(caminho: &str) -> Result<String, ExitCode> {
    gandr_cli::ler_programa(std::path::Path::new(caminho)).map_err(|e| {
        eprintln!(
            "erro: não consegui abrir {caminho:?}: {}",
            gandr_diagnosticos::erro_sistema(&e)
        );
        ExitCode::from(66)
    })
}

/// Mensagem em português para um erro do sistema operacional.
fn mostrar_projeto(diags: &[Diagnostico], modulos: &[Modulo]) {
    let e = estilo();
    let mut err = std::io::stderr().lock();
    for d in diags {
        let texto =
            comandos::no_dialeto(d, e).unwrap_or_else(|| renderizar_no_projeto(d, modulos, e));
        let _ = writeln!(err, "{texto}");
    }
}

/// Lê, verifica e compila o arquivo e o que ele importa.
fn carregar(arquivo: &str) -> Result<Projeto, ExitCode> {
    let texto = ler_arquivo(arquivo)?.replace("\r\n", "\n");
    let texto = comandos::texto_gandr(arquivo, texto)?;
    match compilar_projeto(Path::new(arquivo), arquivo, &texto, &ler_do_disco) {
        Ok(p) => Ok(p),
        Err((modulos, d)) => {
            mostrar_projeto(&d, &modulos);
            resumo(&d);
            Err(ExitCode::from(1))
        }
    }
}

/// De onde vem o programa a executar.
#[derive(Debug, Clone, PartialEq)]
enum Origem {
    Arquivo(String),
    /// `gandr -c "código"`
    Codigo(String),
    /// `gandr -`: o programa vem pela entrada padrão.
    EntradaPadrao,
}

/// Opções de `gandr executar` (e de `gandr programa.gandr`).
#[derive(Debug, Default, PartialEq)]
struct OpcoesExecutar {
    origem: Option<Origem>,
    entrada: Option<String>,
    passos: Option<u64>,
    passo_a_passo: bool,
    nivel: Option<String>,
    medir: bool,
    semente: Option<u64>,
    grafico: Option<String>,
    permitir_ffi: bool,
    sem_nativo: bool,
    argumentos: Vec<String>,
}

/// Lê as opções. Depois do programa, o que não for opção conhecida vai para
/// o programa; depois de `--`, tudo vai para o programa.
fn ler_opcoes_executar(args: &[String]) -> Result<OpcoesExecutar, String> {
    let mut o = OpcoesExecutar::default();
    let mut i = 0;
    let mut so_argumentos = false;
    while i < args.len() {
        let a = args[i].as_str();
        if so_argumentos {
            o.argumentos.push(a.to_string());
            i += 1;
            continue;
        }
        // depois dos argumentos do programa, nada mais é opção
        let pode_opcao = o.origem.is_none() || o.argumentos.is_empty();
        let mut valor = |nome: &str| -> Result<String, String> {
            i += 1;
            args.get(i)
                .cloned()
                .ok_or_else(|| format!("{nome} precisa de um valor"))
        };
        match a {
            "--" => so_argumentos = true,
            "--entrada" if pode_opcao => o.entrada = Some(valor("--entrada")?),
            "--passos" if pode_opcao => {
                let v = valor("--passos")?;
                o.passos = Some(
                    v.parse::<u64>()
                        .map_err(|_| "--passos precisa de um número".to_string())?,
                );
            }
            "--passo-a-passo" if pode_opcao => o.passo_a_passo = true,
            "--medir" if pode_opcao => o.medir = true,
            "--permitir-ffi" if pode_opcao => o.permitir_ffi = true,
            "--sem-nativo" if pode_opcao => o.sem_nativo = true,
            "--grafico" | "--gráfico" if pode_opcao => o.grafico = Some(valor("--grafico")?),
            "--semente" if pode_opcao => {
                let v = valor("--semente")?;
                o.semente =
                    Some(v.parse::<i64>().map(|n| n as u64).map_err(|_| {
                        format!("--semente precisa de um número inteiro, não {v:?}")
                    })?);
            }
            "--nível" | "--nivel" if pode_opcao => o.nivel = Some(valor("--nível")?),
            "-c" if o.origem.is_none() => o.origem = Some(Origem::Codigo(valor("-c")?)),
            "-" if o.origem.is_none() => o.origem = Some(Origem::EntradaPadrao),
            _ if o.origem.is_none() => {
                if a.starts_with('-') && a.len() > 1 {
                    return Err(format!("opção desconhecida {a:?}"));
                }
                o.origem = Some(Origem::Arquivo(a.to_string()));
            }
            _ => o.argumentos.push(a.to_string()),
        }
        i += 1;
    }
    Ok(o)
}

/// Nome e texto do programa a executar, já traduzido se for de um dialeto.
fn texto_do_programa(origem: &Origem) -> Result<(String, String), ExitCode> {
    let (nome, texto) = match origem {
        Origem::Arquivo(a) => (a.clone(), ler_arquivo(a)?),
        Origem::Codigo(c) => ("-c".to_string(), c.clone()),
        Origem::EntradaPadrao => {
            let mut t = String::new();
            if let Err(e) = std::io::Read::read_to_string(&mut std::io::stdin(), &mut t) {
                eprintln!("erro: não consegui ler o programa da entrada padrão: {e}");
                return Err(ExitCode::from(66));
            }
            ("-".to_string(), t)
        }
    };
    let texto = texto.replace("\r\n", "\n");
    let texto = comandos::texto_gandr(&nome, texto)?;
    Ok((nome, texto))
}

fn cmd_executar(args: &[String]) -> ExitCode {
    let o = match ler_opcoes_executar(args) {
        Ok(o) => o,
        Err(m) => {
            eprintln!("erro: {m}");
            return ExitCode::from(64);
        }
    };
    let Some(origem) = o.origem.clone() else {
        eprintln!("erro: diga qual arquivo executar, por exemplo: gandr ola.gandr (ou gandr -c \"escreva(1)\")");
        return ExitCode::from(64);
    };
    if o.passo_a_passo {
        let Origem::Arquivo(arquivo) = &origem else {
            eprintln!("erro: o passo a passo precisa de um arquivo");
            return ExitCode::from(64);
        };
        return comandos::passo_a_passo(arquivo, args);
    }
    let (nome, texto) = match texto_do_programa(&origem) {
        Ok(t) => t,
        Err(c) => return c,
    };
    let mut opcoes = match gandr_cli::OpcoesProjeto::do_caminho(Path::new(&nome), &ler_do_disco) {
        Ok(op) => op,
        Err(d) => {
            mostrar_projeto(&[d], &[]);
            return ExitCode::from(1);
        }
    };
    if let Some(n) = &o.nivel {
        if gandr_cli::pacote::resolver_nivel(n, opcoes.pacote.as_ref()).is_none() {
            let proprios: Vec<String> = opcoes
                .pacote
                .iter()
                .flat_map(|p| p.niveis.iter().map(|n| n.nome.clone()))
                .collect();
            let extra = if proprios.is_empty() {
                String::new()
            } else {
                format!(", ou um da turma: {}", proprios.join(", "))
            };
            eprintln!(
                "erro: nível desconhecido {n:?}; use algoritmos1, algoritmos2, poo, estruturas ou completo{extra}"
            );
            return ExitCode::from(64);
        }
    }
    opcoes.nivel = o.nivel.clone();
    let p = match gandr_cli::compilar_projeto_com(
        Path::new(&nome),
        &nome,
        &texto,
        &ler_do_disco,
        &opcoes,
    ) {
        Ok(p) => p,
        Err((modulos, d)) => {
            mostrar_projeto(&d, &modulos);
            resumo(&d);
            return ExitCode::from(1);
        }
    };
    mostrar_projeto(&p.avisos, &p.modulos);
    let mut saida_capturada = None;
    let ambiente: Box<dyn gandr_vm::Ambiente> = match &o.entrada {
        Some(caminho) => match ler_arquivo(caminho) {
            Ok(t) => {
                let cap = Captura::com_entrada(&t);
                saida_capturada = Some(cap.saida.clone());
                Box::new(cap)
            }
            Err(c) => return c,
        },
        None => Box::new(Terminal::default()),
    };
    let copia = std::rc::Rc::new(std::cell::RefCell::new(String::new()));
    let ambiente: Box<dyn gandr_vm::Ambiente> = if o.grafico.is_some() {
        Box::new(gandr_cli::grafico::Espelho {
            dentro: ambiente,
            copia: copia.clone(),
        })
    } else {
        ambiente
    };
    let mut vm = nova_vm(ambiente);
    vm.limite_passos = o.passos;
    if !o.sem_nativo {
        gandr_cli::ligar_nativo(&mut vm);
    }
    vm.argumentos = o.argumentos.clone();
    vm.permitir_ffi = o.permitir_ffi || opcoes.pacote.as_ref().is_some_and(|p| p.permite_ffi());
    if let Some(s) = o.semente {
        // o mesmo embaralhamento de aleatorio.semente(n) e do editor
        vm.aleatorio = gandr_vm::relogio::misturar(s);
    }
    let inicio = gandr_vm::relogio::Instante::now();
    let _vigia = gandr_vm::vigia::Vigia::nova();
    let r = executar_projeto(&mut vm, &p);
    let medicao = if o.medir {
        let ms = inicio.elapsed().as_secs_f64() * 1000.0;
        let contadores = vm.contadores;
        let m = vm.nova_medicao(&contadores, ms);
        Some(vm.exibir(&m))
    } else {
        None
    };
    drop(vm);
    if let Some(s) = saida_capturada {
        print!("{}", s.borrow());
    }
    let codigo = terminar(r, &p.modulos);
    if let Some(m) = medicao {
        eprintln!("{m}");
    }
    if let Some(base) = &o.grafico {
        let contagens = gandr_cli::grafico::contagens_da_saida(&copia.borrow());
        if contagens.is_empty() {
            eprintln!("aviso: o programa não usou `contar operacoes`; nenhum gráfico gravado");
        }
        for (k, c) in contagens.iter().enumerate() {
            let destino = gandr_cli::grafico::nome_do_arquivo(base, k);
            match std::fs::write(&destino, gandr_cli::grafico::svg(c)) {
                Ok(()) => eprintln!("gráfico gravado em {destino}"),
                Err(e) => {
                    eprintln!("erro: não consegui gravar {destino:?}: {e}");
                    return ExitCode::from(73);
                }
            }
        }
    }
    codigo
}

fn terminar(r: Result<(), gandr_vm::ErroExec>, modulos: &[Modulo]) -> ExitCode {
    let _ = std::io::stdout().flush();
    match r {
        Ok(_) => ExitCode::SUCCESS,
        // sistema.sair(código)
        Err(e) if e.codigo == "E0000" => {
            ExitCode::from(e.mensagem.parse::<i64>().unwrap_or(0).clamp(0, 255) as u8)
        }
        Err(e) => {
            mostrar_projeto(&[e.para_diagnostico()], modulos);
            ExitCode::from(2)
        }
    }
}

fn cmd_verificar(args: &[String]) -> ExitCode {
    let json = args.iter().any(|a| a == "--json");
    let Some(arquivo) = args.iter().find(|a| !a.starts_with("--")) else {
        eprintln!("erro: diga qual arquivo verificar");
        return ExitCode::from(64);
    };
    let texto = match ler_arquivo(arquivo) {
        Ok(t) => t.replace("\r\n", "\n"),
        Err(c) => return c,
    };
    let fonte = Fonte::new(arquivo.clone(), texto.clone());
    let texto = match comandos::texto_gandr(arquivo, texto) {
        Ok(t) => t,
        Err(c) => return c,
    };
    let (diags, modulos, ok) =
        match compilar_projeto(Path::new(arquivo), arquivo, &texto, &ler_do_disco) {
            Ok(p) => (p.avisos, p.modulos, true),
            Err((m, d)) => (d, m, false),
        };
    if json {
        match comandos::para_o_original(&diags) {
            Some((d, f)) => println!("{}", renderizar_json(&d, &f)),
            None => println!("{}", renderizar_json(&diags, &fonte)),
        }
    } else {
        mostrar_projeto(&diags, &modulos);
        if ok {
            let avisos = diags.len();
            if avisos == 0 {
                eprintln!("{arquivo}: nenhum problema encontrado.");
            } else {
                eprintln!(
                    "{arquivo}: sem erros ({avisos} {}).",
                    if avisos == 1 { "aviso" } else { "avisos" }
                );
            }
        } else {
            resumo(&diags);
        }
    }
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

fn cmd_bytecode(args: &[String]) -> ExitCode {
    let Some(arquivo) = args.first() else {
        eprintln!("erro: diga qual arquivo mostrar");
        return ExitCode::from(64);
    };
    let p = match carregar(arquivo) {
        Ok(p) => p,
        Err(c) => return c,
    };
    for (m, proto) in p.modulos.iter().zip(&p.protos) {
        if p.modulos.len() > 1 {
            println!("== {} ==", m.fonte.nome);
        }
        print!("{}", desmontar_proto(proto));
    }
    ExitCode::SUCCESS
}

fn cmd_cst(args: &[String]) -> ExitCode {
    let Some(arquivo) = args.first() else {
        eprintln!("erro: diga qual arquivo mostrar");
        return ExitCode::from(64);
    };
    let texto = match ler_arquivo(arquivo) {
        Ok(t) => t,
        Err(c) => return c,
    };
    let (cst, diags) = gandr_sintaxe::analisar_cst(&texto);
    print!("{}", cst.despejar());
    mostrar(&diags, &Fonte::new(arquivo.as_str(), texto.as_str()));
    if diags.iter().any(|d| d.eh_erro()) {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

fn cmd_explicar(args: &[String]) -> ExitCode {
    match args.first().map(String::as_str) {
        None | Some("--todos") => {
            for (codigo, titulo) in CODIGOS.iter().map(|e| (e.codigo, e.titulo)) {
                println!("{codigo}  {titulo}");
            }
            ExitCode::SUCCESS
        }
        Some(c) => {
            let c = c.to_uppercase();
            match (titulo_do_codigo(&c), explicacao_longa(&c)) {
                (Some(t), Some(e)) => {
                    println!("{c}: {t}\n\n{e}");
                    ExitCode::SUCCESS
                }
                _ => {
                    eprintln!(
                        "erro: não conheço o código {c}. Veja a lista com: gandr explicar --todos"
                    );
                    ExitCode::from(64)
                }
            }
        }
    }
}

/// Pilha da linha que executa os comandos: grande para que funções da
/// biblioteca que chamam de volta funções do programa (`mapear`, `ordenar`,
/// `paraTexto`) possam se aninhar até o limite de chamadas da linguagem. O
/// sistema só reserva de verdade a parte usada.
const PILHA_PRINCIPAL: usize = 512 * 1024 * 1024;

fn main() -> ExitCode {
    gandr_vm::memoria::ajustar_alocador_do_sistema();
    gandr_cli::panico::instalar();
    let linha = std::thread::Builder::new()
        .name("gandr".into())
        .stack_size(PILHA_PRINCIPAL)
        .spawn(|| {
            gandr_vm::memoria::definir_orcamento_pilha(PILHA_PRINCIPAL - 16 * 1024 * 1024);
            principal()
        });
    match linha {
        Ok(l) => l.join().unwrap_or(ExitCode::from(70)),
        // Sem memória para a linha grande: segue na principal, com o orçamento padrão.
        Err(_) => principal(),
    }
}

fn principal() -> ExitCode {
    // um executável gerado por `gandr compilar` roda o programa que leva
    // dentro, com todos os argumentos para ele
    if let Some(programa) = gandr_cli::executavel::programa_embutido() {
        return comandos::compilar::executar_embutido(programa);
    }
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() > 1 && ["--ajuda", "--help", "-h"].contains(&args[1].as_str()) {
        let comando = gandr_diagnosticos::sem_acentos(&args[0]);
        let trecho = ajuda_do_comando(&comando);
        if COM_AJUDA_PROPRIA.contains(&comando.as_str()) {
            args[1] = "--ajuda".into();
        } else if !trecho.is_empty() {
            print!("Uso:\n{trecho}");
            return ExitCode::SUCCESS;
        }
    }
    match args.first().map(String::as_str) {
        None | Some("repl") => repl::cmd_repl(),
        Some("executar") => cmd_executar(&args[1..]),
        // Comando interno, sem documentação: provoca um defeito para os testes
        // conferirem a mensagem do E3099 e o código de saída.
        Some("--interno-defeito") => panic!("defeito provocado de propósito"),
        Some("verificar") => cmd_verificar(&args[1..]),
        Some("compilar") => comandos::compilar::cmd_compilar(&args[1..]),
        Some("bytecode") | Some("ver-bytecode") => cmd_bytecode(&args[1..]),
        Some("cst") => cmd_cst(&args[1..]),
        Some("explicar") => cmd_explicar(&args[1..]),
        Some("traduzir") => comandos::cmd_traduzir(&args[1..]),
        Some("formatar") => comandos::cmd_formatar(&args[1..]),
        Some("migrar") => comandos::migrar::cmd_migrar(&args[1..]),
        Some("documentar") => comandos::documentar::cmd_documentar(&args[1..]),
        Some("diagrama") => comandos::cmd_diagrama(&args[1..]),
        Some("rastrear") => comandos::cmd_rastrear(&args[1..]),
        Some("desenhar") => comandos::desenhar::cmd_desenhar(&args[1..]),
        Some("testar") => comandos::cmd_testar(&args[1..]),
        Some("exercicio") | Some("exercício") => comandos::cmd_exercicio(&args[1..]),
        Some("corrigir") => comandos::cmd_corrigir(&args[1..]),
        Some("similaridade") => comandos::similaridade::cmd_similaridade(&args[1..]),
        Some("turmas") => comandos::turmas::cmd_turmas(&args[1..]),
        Some("lsp") => comandos::lsp::cmd_lsp(&args[1..]),
        Some("dap") => comandos::dap::cmd_dap(&args[1..]),
        Some("novo") => comandos::novo::cmd_novo(&args[1..]),
        Some("pacote") | Some("pacotes") => comandos::pacotes::cmd_pacote(&args[1..]),
        Some("depurar") => comandos::depurar::cmd_depurar(&args[1..]),
        Some("medir-desempenho") => ExitCode::from(gandr_cli::desempenho::cmd(&args[1..])),
        Some("--versão" | "--versao" | "--version" | "-V" | "-v") => {
            println!("gandr {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Some("ajuda") if args.len() > 1 => ajuda::cmd_ajuda(&args[1..]),
        Some("fonte") => ajuda::cmd_fonte(&args[1..]),
        Some("livro") => comandos::livro::cmd_livro(&args[1..]),
        Some("ajuda") | Some("--ajuda") | Some("-h") | Some("--help") => {
            print!("{AJUDA}");
            ExitCode::SUCCESS
        }
        Some(
            "-c" | "-" | "--" | "--entrada" | "--passos" | "--passo-a-passo" | "--medir"
            | "--semente" | "--nível" | "--nivel" | "--grafico" | "--gráfico" | "--permitir-ffi"
            | "--sem-nativo",
        ) => cmd_executar(&args),
        Some(a) if a.starts_with('-') => {
            eprintln!("erro: opção desconhecida {a:?}\n");
            eprint!("{AJUDA}");
            ExitCode::from(64)
        }
        Some(_) => cmd_executar(&args),
    }
}
