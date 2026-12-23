//! Parser de descida recursiva, com precedência por níveis para expressões.
//!
//! O parser se recupera de erros: quando uma instrução está errada, registra o
//! diagnóstico, pula até o fim da instrução e continua. Assim o aluno vê todos
//! os erros de uma vez, em ordem.

use crate::ast::*;
use crate::canonico::Canonizador;
use crate::cst::construtor::MarcaNo;
use crate::cst::TipoSintaxe;
use crate::lexer::tokenizar;
use crate::token::{fase_da_reservada, ParteTexto, Tk, Token};
use gandr_diagnosticos::{Diagnostico, Span};
use std::rc::Rc;

mod enganos;
mod estrangeiras;
mod externo;
mod formas;
mod marcas;
mod modulos;
mod padroes;
mod poo;

type R<T> = Result<T, ()>;

/// Código do erro de `;` faltando no fim de uma instrução.
pub const E_PONTO_E_VIRGULA: &str = "E1011";

pub struct Resultado {
    pub programa: Programa,
    pub diagnosticos: Vec<Diagnostico>,
    /// Próximo identificador livre (o REPL continua a contagem entre entradas).
    pub proximo_id: Id,
}

/// Analisa um arquivo inteiro.
pub fn analisar(fonte: &str) -> Resultado {
    analisar_a_partir(fonte, 0)
}

/// Analisa um arquivo começando a numeração de identificadores em `primeiro_id`.
pub fn analisar_a_partir(fonte: &str, primeiro_id: Id) -> Resultado {
    analisar_modulo(fonte, primeiro_id, 0)
}

/// Analisa um arquivo cujas posições começam em `base` (cada módulo de um
/// programa ocupa uma faixa própria de posições, para os erros apontarem o arquivo certo).
pub fn analisar_modulo(fonte: &str, primeiro_id: Id, base: u32) -> Resultado {
    let (tokens, diagnosticos) = tokenizar(fonte, base);
    analisar_tokens(fonte, primeiro_id, base, tokens, diagnosticos, None).0
}

/// Ponto de entrada da árvore concreta: analisa os tokens dados (com base 0)
/// guardando as marcas de nó de cada regra. A AST sai igual à de `analisar`.
pub(crate) fn analisar_com_marcas(
    fonte: &str,
    tokens: Vec<Token>,
    diagnosticos: Vec<Diagnostico>,
) -> (Resultado, Vec<MarcaNo>) {
    let (r, marcas) = analisar_tokens(fonte, 0, 0, tokens, diagnosticos, Some(Vec::new()));
    (r, marcas.unwrap_or_default())
}

fn analisar_tokens(
    fonte: &str,
    primeiro_id: Id,
    base: u32,
    mut tokens: Vec<Token>,
    mut diagnosticos: Vec<Diagnostico>,
    marcas: Option<Vec<MarcaNo>>,
) -> (Resultado, Option<Vec<MarcaNo>>) {
    let canon = Canonizador::novo(&tokens);
    canon.aplicar(&mut tokens);
    let mut p = Parser {
        canon,
        fonte,
        base,
        tokens,
        pos: 0,
        ignora_nl: 0,
        membro_apos_virgula: false,
        proximo_id: primeiro_id,
        diags: Vec::new(),
        em_funcao: 0,
        em_laco: 0,
        em_condicao: false,
        operadores_como_nome: Vec::new(),
        anterior: Span::default(),
        seta_e_atribuicao: false,
        em_medir: 0,
        dicas: ConfigDicas::default(),
        marcas,
        profundidade: 0,
        fundo: 0,
        rotulos_ativos: Vec::new(),
        laco_como_valor: false,
        paralelo_pendente: None,
        aninhamento_estourou: false,
        bloco_membros: (false, false),
        classes_abertas: Vec::new(),
        aninhadas: Vec::new(),
        fechos_abertos: Vec::new(),
    };
    let mut programa = p.programa();
    programa.dicas = std::mem::take(&mut p.dicas);
    programa.documentacao = documentacao(fonte, base);
    diagnosticos.append(&mut p.diags);
    let r = Resultado {
        programa,
        diagnosticos,
        proximo_id: p.proximo_id,
    };
    (r, p.marcas.take())
}

struct Parser<'a> {
    fonte: &'a str,
    /// Troca os nomes embutidos escritos sem acento (veja `canonico`).
    canon: Canonizador,
    base: u32,
    tokens: Vec<Token>,
    pos: usize,
    ignora_nl: u32,
    proximo_id: Id,
    diags: Vec<Diagnostico>,
    em_funcao: u32,
    em_laco: u32,
    /// Lendo a condição de `se`, `enquanto` ou `para`: ali um `=` é um `==` esquecido.
    em_condicao: bool,
    /// `e` e `ou` que o programa usou como variável (o erro já foi dado).
    operadores_como_nome: Vec<Tk>,
    anterior: Span,
    seta_e_atribuicao: bool,
    /// Dentro de um `medir { }` ou `contar operações { }` (onde `retorna` não vale).
    em_medir: u32,
    dicas: ConfigDicas,
    /// Marcas de nó para a árvore concreta (`None` no modo normal).
    marcas: Option<Vec<MarcaNo>>,
    /// Nível atual de aninhamento (parênteses, blocos, tipos, operadores à direita).
    profundidade: u32,
    /// Nível mais fundo da árvore dentro da cadeia de operadores sendo lida
    /// (`a + b + c` põe um nó acima do outro sem descer na análise).
    fundo: u32,
    /// Rótulos dos laços em volta (para separar `sustar rótulo` de `sustar valor`).
    rotulos_ativos: Vec<String>,
    /// O membro anterior da classe terminou com vírgula (`x: real, y: real }`).
    membro_apos_virgula: bool,
    /// O `fazer`/`repita` sendo lido é um valor: a instrução não termina na
    /// condição (pode vir `senão` depois).
    laco_como_valor: bool,
    /// Início de um `paralelo` já lido: o próximo `para` é `paralelo para cada`.
    paralelo_pendente: Option<Span>,
    /// O erro de aninhamento já foi dado (só sai uma vez por arquivo).
    aninhamento_estourou: bool,
    /// Dentro de um bloco `estático { }` ou `abstrato { }` de uma classe.
    bloco_membros: (bool, bool),
    /// Nomes completos das classes sendo lidas, da mais externa à atual.
    /// Classes abertas (nome completo) e os nomes curtos das classes
    /// aninhadas no corpo de cada uma.
    classes_abertas: Vec<(String, Vec<String>)>,
    /// Classes aninhadas já lidas; entram como declarações logo depois da
    /// declaração que as contém (`Lista.No` depois de `Lista`).
    aninhadas: Vec<Instr>,
    /// Palavras que fecham os blocos no estilo do VisuAlg abertos em volta
    /// (`fimpara`, `fimse`, `senão`, `até`...), da mais externa à mais interna.
    fechos_abertos: Vec<Tk>,
}

/// Quantos níveis a árvore do programa pode ter. Cada parêntese, bloco, tipo
/// aninhado e cada operador de uma cadeia (`a + b + c`) conta um nível; o limite
/// existe para que um programa fundo demais dê erro em vez de estourar a pilha
/// do analisador, do verificador ou do compilador.
pub const LIMITE_ANINHAMENTO: u32 = 256;

impl<'a> Parser<'a> {
    // ----- utilidades ---------------------------------------------------

    fn novo_id(&mut self) -> Id {
        let id = self.proximo_id;
        self.proximo_id += 1;
        id
    }

    fn pular_ignoradas(&mut self) {
        if self.ignora_nl > 0 {
            while matches!(self.tokens[self.pos].tk, Tk::NovaLinha) {
                self.pos += 1;
            }
        }
    }

    fn olhar(&mut self) -> &Tk {
        self.pular_ignoradas();
        &self.tokens[self.pos].tk
    }

    fn olhar_span(&mut self) -> Span {
        self.pular_ignoradas();
        self.tokens[self.pos].span
    }

    /// Token `n` posições à frente (sem pular quebras de linha).
    fn olhar_adiante(&self, n: usize) -> &Tk {
        let i = (self.pos + n).min(self.tokens.len() - 1);
        &self.tokens[i].tk
    }

    /// Avança sem copiar o token (para quem só quer a posição).
    fn pular(&mut self) -> Span {
        self.pular_ignoradas();
        let t = &self.tokens[self.pos];
        let span = t.span;
        if t.tk != Tk::Fim {
            self.pos += 1;
        }
        self.anterior = span;
        span
    }

    fn avancar(&mut self) -> Token {
        self.pular_ignoradas();
        let t = self.tokens[self.pos].clone();
        if t.tk != Tk::Fim {
            self.pos += 1;
        }
        self.anterior = t.span;
        t
    }

    fn eh(&mut self, tk: &Tk) -> bool {
        // a variante primeiro: quase toda comparação para aí, sem chamar o `==`
        let atual = self.olhar();
        std::mem::discriminant(atual) == std::mem::discriminant(tk) && atual == tk
    }

    fn veio(&mut self, tk: &Tk) -> bool {
        if self.eh(tk) {
            self.pular();
            true
        } else {
            false
        }
    }

    fn eh_palavra(&mut self, palavra: &str) -> bool {
        matches!(self.olhar(), Tk::Nome(n) if gandr_diagnosticos::sem_acentos(n) == palavra)
    }

    fn pular_nls(&mut self) {
        while matches!(self.tokens[self.pos].tk, Tk::NovaLinha | Tk::PontoEVirgula) {
            self.pos += 1;
        }
    }

    fn pular_quebras(&mut self) {
        while self.tokens[self.pos].tk == Tk::NovaLinha {
            self.pos += 1;
        }
    }

    fn desde(&self, inicio: Span) -> Span {
        inicio.juntar(self.anterior)
    }

    /// Como o token na posição `i` aparece nas mensagens de erro: a palavra
    /// reservada fica como foi escrita (`repetir`, `faca`), não na forma
    /// única do token (`repita`, `fazer`).
    fn descrever(&self, i: usize) -> String {
        let t = &self.tokens[i];
        if t.tk.eh_palavra_reservada() && !matches!(t.tk, Tk::Reservada(_)) {
            let ini = t.span.inicio.saturating_sub(self.base) as usize;
            let fim = t.span.fim.saturating_sub(self.base) as usize;
            if let Some(texto) = self.fonte.get(ini..fim) {
                return format!("`{}`", crate::nfc::nfc(texto));
            }
        }
        t.tk.descricao()
    }

    /// A descrição do próximo token (veja [`Parser::descrever`]).
    fn descrever_atual(&mut self) -> String {
        self.pular_ignoradas();
        self.descrever(self.pos)
    }

    /// `senao x > 3 { ... }` (falta o `se`) e `senao escreva("b");` (faltam as
    /// chaves): um erro com a forma certa, e a leitura segue.
    fn senao_sem_chaves(&mut self) -> R<Instr> {
        let s = self.pular();
        let instrucao = matches!(
            self.olhar(),
            Tk::Para
                | Tk::Enquanto
                | Tk::Repita
                | Tk::Escolha
                | Tk::Retorna
                | Tk::Var
                | Tk::Reservada(_)
        );
        let mut i = self.pos;
        while !matches!(
            self.tokens[i].tk,
            Tk::AbreChave | Tk::PontoEVirgula | Tk::NovaLinha | Tk::FechaChave | Tk::Fim
        ) {
            i += 1;
        }
        if !instrucao && self.tokens[i].tk == Tk::AbreChave && i > self.pos {
            let ini = self.olhar_span().inicio.saturating_sub(self.base) as usize;
            let fim = self.tokens[i - 1].span.fim.saturating_sub(self.base) as usize;
            let cond = self.fonte.get(ini..fim).unwrap_or("...").to_string();
            self.diags.push(
                Diagnostico::erro("E1001", "`senao` não leva condição")
                    .em(s, "falta o `se`")
                    .sugerindo(format!(
                        "para testar outra condição escreva `senao se {cond} {{ ... }}`"
                    )),
            );
            let cond = self.condicao()?;
            let entao = self.bloco()?;
            return Ok(Instr {
                tipo: InstrK::Se {
                    cond,
                    entao,
                    senao: None,
                },
                span: self.desde(s),
            });
        }
        self.diags.push(
            Diagnostico::erro("E1001", "faltam as chaves do `senao`")
                .em(s, "o bloco vem entre `{` e `}`")
                .sugerindo("escreva `senao { ... }`, mesmo com uma linha só"),
        );
        self.pular_quebras();
        self.aninhado(|p| Ok(p.declaracao()))
    }

    /// `se x > 3 entao {` e `enquanto x > 3 faca {`: a palavra é da forma que
    /// fecha com `fimse`, e o aluno abriu chaves. Sem o fecho neste bloco, dá o
    /// erro e pula a palavra, para a leitura seguir pelas chaves.
    fn palavra_com_chaves(&mut self, fecho: &Tk, dono: &str) -> bool {
        let mut i = self.pos + 1;
        while self.tokens[i].tk == Tk::NovaLinha {
            i += 1;
        }
        if self.tokens[i].tk != Tk::AbreChave {
            return false;
        }
        let mut nivel = 0i32;
        for t in &self.tokens[i..] {
            match &t.tk {
                Tk::AbreChave => nivel += 1,
                Tk::FechaChave => nivel -= 1,
                t if nivel == 0 && t == fecho => return false,
                _ => {}
            }
            if nivel < 0 {
                break;
            }
        }
        // como o aluno escreveu: `faca`, `fazer`
        let span = self.pular();
        let ini = span.inicio.saturating_sub(self.base) as usize;
        let fim = span.fim.saturating_sub(self.base) as usize;
        let palavra = self.fonte.get(ini..fim).unwrap_or("entao").to_string();
        self.pular_quebras();
        self.diags.push(
            Diagnostico::erro(
                "E1002",
                format!("`{dono}` com `{palavra}` e chaves ao mesmo tempo"),
            )
            .em(span, "com chaves, esta palavra sobra")
            .sugerindo(format!(
                "tire o `{palavra}`: `{dono} ... {{ ... }}`; sem as chaves, o bloco fecha com `{}`",
                fecho.simbolo()
            )),
        );
        true
    }

    fn erro_esperava(&mut self, esperado: &str) {
        let span = self.olhar_span();
        let achado = self.descrever_atual();
        let mut d = Diagnostico::erro(
            "E1001",
            format!("esperava {esperado}, mas encontrei {achado}"),
        )
        .em(span, format!("esperava {esperado} aqui"));
        if let Tk::Reservada(p) = self.olhar().clone() {
            d = d.com_nota(format!(
                "`{p}` é uma palavra reservada e não pode ser usada como nome"
            ));
        }
        if esperado.contains("nome") {
            let tk = self.olhar().clone();
            if let Some(nota) = operador_logico(&tk) {
                d = d.com_nota(nota);
            } else if tk.eh_palavra_reservada() && !matches!(tk, Tk::Reservada(_)) {
                d = d
                    .com_nota(format!(
                        "`{}` é uma palavra da linguagem e não pode ser usada como nome",
                        tk.simbolo()
                    ))
                    .sugerindo("escolha outro nome");
            }
        }
        self.diags.push(d);
    }

    fn esperar(&mut self, tk: Tk, esperado: &str) -> R<Span> {
        if self.eh(&tk) {
            Ok(self.pular())
        } else {
            self.erro_esperava(esperado);
            Err(())
        }
    }

    fn esperar_fecha(&mut self, tk: Tk, abertura: Span) -> R<Span> {
        if self.eh(&tk) {
            return Ok(self.pular());
        }
        let span = self.olhar_span();
        let achado = self.descrever_atual();
        let simbolo = tk.simbolo();
        let abre = match tk {
            Tk::FechaParen => "(",
            Tk::FechaColchete => "[",
            _ => "{",
        };
        self.diags.push(
            Diagnostico::erro(
                "E1002",
                format!("esperava `{simbolo}`, mas encontrei {achado}"),
            )
            .em(span, format!("esperava `{simbolo}` aqui"))
            .tambem(abertura, format!("`{abre}` aberto aqui")),
        );
        Err(())
    }

    fn esperar_nome(&mut self, o_que: &str) -> R<(String, Span)> {
        match self.olhar().clone() {
            Tk::Nome(n) => {
                let s = self.pular();
                Ok((n, s))
            }
            _ => {
                self.erro_esperava(o_que);
                Err(())
            }
        }
    }

    fn sincronizar(&mut self) {
        let mut nivel = 0i32;
        let comeco = self.pos;
        loop {
            match self.tokens[self.pos].tk {
                Tk::Fim => break,
                // a palavra que fecha um bloco no estilo do VisuAlg em volta fica
                // para o bloco (a não ser que a própria instrução comece nela)
                ref t
                    if nivel <= 0
                        && self.pos > comeco
                        && eh_fecho_de_palavra(t)
                        && self.fechos_abertos.contains(t) =>
                {
                    break
                }
                Tk::NovaLinha | Tk::PontoEVirgula if nivel <= 0 => {
                    self.pos += 1;
                    break;
                }
                Tk::FechaChave if nivel <= 0 => break,
                Tk::AbreChave | Tk::AbreParen | Tk::AbreColchete => nivel += 1,
                Tk::FechaChave | Tk::FechaParen | Tk::FechaColchete => nivel -= 1,
                _ => {}
            }
            self.pos += 1;
        }
    }

    fn fim_instrucao(&mut self) -> R<()> {
        match self.tokens[self.pos].tk {
            Tk::PontoEVirgula => {
                self.pular_nls();
                Ok(())
            }
            Tk::NovaLinha => {
                self.falta_ponto_e_virgula();
                self.pular_nls();
                Ok(())
            }
            Tk::FechaChave
            | Tk::Fim
            | Tk::FimPara
            | Tk::FimEnquanto
            | Tk::FimSe
            | Tk::FimEscolha => {
                self.falta_ponto_e_virgula();
                Ok(())
            }
            _ => {
                let span = self.tokens[self.pos].span;
                let achado = self.descrever(self.pos);
                let mut d = Diagnostico::erro(
                    "E1001",
                    format!("esperava o fim da instrução, mas encontrei {achado}"),
                )
                .em(span, "uma nova instrução precisa começar em outra linha");
                if self.tokens[self.pos].tk == Tk::Atribui {
                    d = d.sugerindo("para comparar use ==");
                } else {
                    d = d.sugerindo("separe as instruções com uma quebra de linha ou ;");
                }
                self.diags.push(d);
                Err(())
            }
        }
    }

    /// Toda instrução simples termina em `;`, como em C# e Java. O erro aponta o
    /// último símbolo da instrução e o `;` entra logo depois dele (é o que a
    /// correção rápida do editor e `gandr migrar` fazem).
    pub(super) fn falta_ponto_e_virgula(&mut self) {
        let s = self.anterior;
        self.diags.push(
            Diagnostico::erro(E_PONTO_E_VIRGULA, "falta `;` no fim da instrução")
                .em(s, "a instrução termina aqui")
                .sugerindo(
                    "ponha `;` logo depois; `gandr migrar` coloca em todos os arquivos de uma vez",
                ),
        );
    }

    // ----- programa e instruções --------------------------------------------

    fn programa(&mut self) -> Programa {
        self.pular_nls();
        let mut nivel = None;
        let mut instrucoes = Vec::new();
        let mut substituidos = Vec::new();
        while self.tokens[self.pos].tk == Tk::Cerquilha {
            let m = self.abrir();
            if let Some(n) = self.diretiva() {
                nivel = Some(n);
            }
            self.fechar(m, TipoSintaxe::Diretiva);
            self.pular_nls();
        }
        while self.tokens[self.pos].tk != Tk::Fim {
            if self.tokens[self.pos].tk == Tk::FechaChave {
                let span = self.pular();
                self.marcar(TipoSintaxe::Erro, span);
                self.diags.push(
                    Diagnostico::erro("E1001", "`}` sem `{` correspondente")
                        .em(span, "este `}` não fecha nenhum bloco")
                        .sugerindo("apague este `}`, ou confira se falta um `{` mais acima"),
                );
                self.pular_nls();
                continue;
            }
            if let Some(id) = self.substituir(&mut instrucoes) {
                substituidos.extend(id);
                self.pular_nls();
                continue;
            }
            self.declaracao_em(&mut instrucoes);
            self.pular_nls();
        }
        Programa {
            nivel,
            instrucoes,
            documentacao: Vec::new(),
            dicas: ConfigDicas::default(),
            substituidos,
        }
    }

    fn diretiva(&mut self) -> Option<(Nivel, Span)> {
        let inicio = self.pular();
        if self.eh_palavra("dicas") {
            self.pular();
            self.diretiva_dicas();
            return None;
        }
        if self.eh_palavra("formas") {
            self.pular();
            self.diretiva_formas();
            return None;
        }
        let ok = self.eh_palavra("nivel");
        if !ok {
            let inicio = inicio.juntar(self.olhar_span());
            self.diags.push(
                Diagnostico::erro("E1001", "`#` não começa um comentário no Gandr")
                    .em(inicio, "use `//`")
                    .sugerindo("o comentário começa com `//`; o `#` só serve para `#nivel`, `#dicas` e `#formas`, no topo do arquivo"),
            );
            // a linha era só texto
            while !matches!(self.tokens[self.pos].tk, Tk::NovaLinha | Tk::Fim) {
                self.pos += 1;
            }
            return None;
        }
        self.pular();
        match self.olhar().clone() {
            Tk::Nome(n) => {
                let s = self.pular();
                match Nivel::de_nome(&n) {
                    Some(nv) => Some((nv, self.desde(inicio))),
                    None => {
                        self.diags.push(
                            Diagnostico::erro("E1007", format!("nível desconhecido `{n}`"))
                                .em(s, "nível desconhecido")
                                .sugerindo(
                                    "use algoritmos1, algoritmos2, poo, estruturas ou completo",
                                ),
                        );
                        None
                    }
                }
            }
            _ => {
                self.erro_esperava("o nome do nível (por exemplo algoritmos1)");
                self.sincronizar();
                None
            }
        }
    }

    /// `#dicas desligar D0003, D0005`, `#dicas ligar D0009`, `#dicas desligar`.
    fn diretiva_dicas(&mut self) {
        if self.eh_palavra("erro") || self.eh_palavra("aviso") {
            self.dicas_gravidade();
            return;
        }
        let ligar = if self.eh_palavra("ligar") {
            true
        } else if self.eh_palavra("desligar") {
            false
        } else {
            self.erro_esperava("`ligar`, `desligar`, `erro` ou `aviso` depois de #dicas");
            self.sincronizar();
            return;
        };
        self.pular();
        let mut codigos = Vec::new();
        loop {
            match self.tokens[self.pos].tk.clone() {
                Tk::Nome(c) => {
                    let s = self.pular();
                    let c = c.to_uppercase();
                    let conhecido = (c.starts_with('D') || c.starts_with('W'))
                        && gandr_diagnosticos::titulo_do_codigo(&c).is_some();
                    if conhecido {
                        codigos.push(c);
                    } else {
                        self.diags.push(
                            Diagnostico::erro("E1007", format!("código de dica desconhecido `{c}`"))
                                .em(s, "não é uma dica (D) nem um aviso (W)")
                                .sugerindo("veja os códigos com `gandr explicar D0002`, `gandr explicar W0101`..."),
                        );
                    }
                }
                Tk::Virgula => {
                    self.pular();
                }
                _ => break,
            }
        }
        let cfg = &mut self.dicas;
        match (ligar, codigos.is_empty()) {
            (true, true) => cfg.ligar_todas = true,
            (false, true) => cfg.desligar_todas = true,
            (true, false) => cfg.ligadas.extend(codigos),
            (false, false) => cfg.desligadas.extend(codigos),
        }
    }

    /// Uma declaração e, depois dela, as classes aninhadas que ela trouxe.
    pub(super) fn declaracao_em(&mut self, instrucoes: &mut Vec<Instr>) {
        let i = self.declaracao();
        instrucoes.push(i);
        // dentro do corpo de um método as aninhadas da classe ainda esperam
        // a classe de fora fechar
        if self.classes_abertas.is_empty() {
            instrucoes.append(&mut self.aninhadas);
        }
    }

    fn declaracao(&mut self) -> Instr {
        let (salvo_prof, salvo_fundo) = (self.profundidade, self.fundo);
        self.fundo = self.profundidade;
        let i = self.declaracao_sem_limite();
        (self.profundidade, self.fundo) = (salvo_prof, salvo_fundo);
        i
    }

    /// Desce um nível na árvore; passar do limite dá E1020 (uma vez só).
    fn aprofundar(&mut self) -> R<()> {
        if self.profundidade >= LIMITE_ANINHAMENTO {
            return self.erro_aninhamento();
        }
        self.profundidade += 1;
        self.fundo = self.fundo.max(self.profundidade);
        Ok(())
    }

    /// Começa uma cadeia de operadores à esquerda (`a + b + c`, `a.b.c`): mede
    /// a profundidade dela a partir do nível atual.
    fn inicio_cadeia(&mut self) -> u32 {
        std::mem::replace(&mut self.fundo, self.profundidade)
    }

    /// Mais um nó da cadeia, acima de tudo o que já foi lido nela.
    fn passo_cadeia(&mut self) -> R<()> {
        if self.fundo >= LIMITE_ANINHAMENTO {
            return self.erro_aninhamento();
        }
        self.fundo += 1;
        Ok(())
    }

    fn fim_cadeia(&mut self, salvo: u32) {
        self.fundo = self.fundo.max(salvo);
    }

    fn erro_aninhamento<T>(&mut self) -> R<T> {
        {
            if !self.aninhamento_estourou {
                self.aninhamento_estourou = true;
                let s = self.olhar_span();
                self.diags.push(
                    Diagnostico::erro(
                        "E1020",
                        format!("o programa está aninhado demais (mais de {LIMITE_ANINHAMENTO} níveis)"),
                    )
                    .em(s, "aqui o limite foi passado")
                    .explicando("cada parêntese, bloco ou operador de uma cadeia longa é um nível a mais dentro de outro")
                    .sugerindo("guarde partes da expressão em variáveis ou separe o código em funções"),
                );
            }
            Err(())
        }
    }

    /// Roda `f` um nível abaixo e volta ao nível de antes, com sucesso ou erro.
    fn aninhado<T>(&mut self, f: impl FnOnce(&mut Self) -> R<T>) -> R<T> {
        let salvo = self.profundidade;
        let r = self.aprofundar().and_then(|()| f(self));
        self.profundidade = salvo;
        r
    }

    fn declaracao_sem_limite(&mut self) -> Instr {
        let marca = self.abrir();
        let salvo_nl = self.ignora_nl;
        let inicio = self.tokens[self.pos].span;
        let (primeiro, ndiags) = (self.pos, self.diags.len());
        let i = match self.instrucao() {
            Ok(i) => i,
            Err(()) => {
                let conhecido = self.palavra_de_outra_linguagem(primeiro, ndiags)
                    || self.engano_na_instrucao(primeiro, ndiags);
                self.ignora_nl = salvo_nl;
                self.seta_e_atribuicao = false;
                if !(conhecido && self.seguir_depois_do_engano(primeiro)) {
                    self.sincronizar();
                }
                self.ignora_nl = salvo_nl;
                Instr {
                    tipo: InstrK::Invalida,
                    span: self.desde(inicio),
                }
            }
        };
        self.fechar_instrucao(marca, &i);
        i
    }

    fn instrucao(&mut self) -> R<Instr> {
        let inicio = self.olhar_span();
        let tk = self.olhar().clone();
        let tipo = match tk {
            Tk::Var | Tk::Const => {
                let i = self.decl_var()?;
                self.fim_instrucao()?;
                return Ok(i);
            }
            Tk::Funcao if matches!(self.olhar_adiante(1), Tk::Nome(_)) => {
                let f = self.funcao(true)?;
                InstrK::Funcao(Rc::new(f))
            }
            Tk::Se => return self.se(),
            Tk::Enquanto => return self.enquanto(None),
            Tk::Fazer => return self.fazer(None),
            Tk::Repita => return self.repita(None),
            Tk::Para => return self.para(None),
            Tk::Nome(ref n) if n == "paralelo" && *self.olhar_adiante(1) == Tk::Para => {
                self.ler_paralelo();
                return self.para(None);
            }
            Tk::Escolha => return self.escolha(),
            Tk::FimPara | Tk::FimEnquanto | Tk::FimSe | Tk::FimEscolha => {
                let i = self.pos;
                let s = self.pular();
                let achado = self.descrever(i);
                let (dono, abertura) = match tk {
                    Tk::FimPara => ("laço `para`", "para ... faça"),
                    Tk::FimEnquanto => ("laço `enquanto`", "enquanto ... faça"),
                    Tk::FimSe => ("`se`", "se ... então"),
                    _ => ("`escolha`", "escolha ... caso"),
                };
                self.marcar(TipoSintaxe::Erro, s);
                self.diags.push(
                    Diagnostico::erro("E1001", format!("{achado} sem bloco aberto"))
                        .em(s, format!("este {achado} não fecha nenhum {dono}"))
                        .sugerindo(format!(
                            "apague esta linha ou abra o bloco antes com `{abertura}`"
                        )),
                );
                return Err(());
            }
            Tk::AbreChave => InstrK::Bloco(self.bloco()?),
            Tk::Retorna => {
                let s = self.pular();
                if self.em_medir > 0 {
                    self.diags.push(
                        Diagnostico::erro("E1006", "`retorna` dentro de um bloco medido")
                            .em(s, "o bloco de `medir` ou `contar operacoes` não é uma função")
                            .explicando("o bloco roda como parte do código em volta; `retorna` aqui não teria para onde voltar")
                            .sugerindo("guarde o resultado numa variável declarada fora do bloco"),
                    );
                } else if self.em_funcao == 0 {
                    self.diags.push(
                        Diagnostico::erro("E1006", "`retorna` fora de uma função")
                            .em(s, "não há função para retornar")
                            .sugerindo("para encerrar o programa, deixe o código chegar ao fim"),
                    );
                }
                let valor = if matches!(
                    self.tokens[self.pos].tk,
                    Tk::NovaLinha | Tk::PontoEVirgula | Tk::FechaChave | Tk::Fim
                ) {
                    None
                } else {
                    Some(self.expressao()?)
                };
                self.fim_instrucao()?;
                return Ok(Instr {
                    tipo: InstrK::Retorna(valor),
                    span: self.desde(inicio),
                });
            }
            Tk::Sustar
                if !matches!(
                    self.olhar_adiante(1),
                    Tk::NovaLinha | Tk::PontoEVirgula | Tk::FechaChave | Tk::Fim
                ) && !matches!(self.olhar_adiante(1), Tk::Nome(n) if self.rotulos_ativos.contains(n)
                    && matches!(self.olhar_adiante(2), Tk::NovaLinha | Tk::PontoEVirgula | Tk::FechaChave | Tk::Fim)) =>
            {
                return self.sustar_valor();
            }
            Tk::Sustar | Tk::Continua => {
                let s = self.pular();
                let palavra = if tk == Tk::Sustar {
                    "sustar"
                } else {
                    "continua"
                };
                if self.em_laco == 0 {
                    self.diags.push(
                        Diagnostico::erro("E1006", format!("`{palavra}` fora de um laço"))
                            .em(s, "não há laço para interromper"),
                    );
                }
                let rotulo = match self.tokens[self.pos].tk.clone() {
                    Tk::Nome(n) => {
                        let span = self.pular();
                        Some(Rotulo { nome: n, span })
                    }
                    _ => None,
                };
                self.fim_instrucao()?;
                let tipo = if tk == Tk::Sustar {
                    InstrK::Sustar(rotulo)
                } else {
                    InstrK::Continua(rotulo)
                };
                return Ok(Instr {
                    tipo,
                    span: self.desde(inicio),
                });
            }
            Tk::Assercao => {
                self.pular();
                let cond = self.expressao()?;
                let mensagem = if self.veio(&Tk::Virgula) {
                    Some(self.expressao()?)
                } else {
                    None
                };
                self.fim_instrucao()?;
                return Ok(Instr {
                    tipo: InstrK::Assercao { cond, mensagem },
                    span: self.desde(inicio),
                });
            }
            Tk::Nome(ref n)
                if n == "contar"
                    && matches!(self.olhar_adiante(1), Tk::Nome(m)
                        if gandr_diagnosticos::sem_acentos(m) == "operacoes") =>
            {
                return self.contar_operacoes();
            }
            Tk::Nome(_)
                if *self.olhar_adiante(1) == Tk::DoisPontos
                    && (matches!(
                        self.olhar_adiante(2),
                        Tk::Enquanto | Tk::Para | Tk::Fazer | Tk::Repita
                    ) || self.eh_paralelo_para(2)) =>
            {
                let (nome, span) = self.esperar_nome("um rótulo")?;
                self.pular();
                self.rotulos_ativos.push(nome.clone());
                let rotulo = Some(Rotulo { nome, span });
                if self.eh_paralelo_para(0) {
                    self.ler_paralelo();
                }
                let r = match self.olhar().clone() {
                    Tk::Enquanto => self.enquanto(rotulo),
                    Tk::Para => self.para(rotulo),
                    Tk::Fazer => self.fazer(rotulo),
                    _ => self.repita(rotulo),
                };
                self.rotulos_ativos.pop();
                return r;
            }
            Tk::Nome(ref n)
                if n == "tipo"
                    && matches!(self.olhar_adiante(1), Tk::Nome(_))
                    && *self.olhar_adiante(2) == Tk::Atribui =>
            {
                return self.apelido_tipo();
            }
            Tk::Nome(ref n) if n == "externo" && matches!(self.olhar_adiante(1), Tk::Texto(_)) => {
                return self.externo();
            }
            Tk::Cerquilha => {
                let s = self.pular();
                self.diags.push(
                    Diagnostico::erro("E1007", "diretivas só podem aparecer no topo do arquivo")
                        .em(s, "mova esta diretiva para a primeira linha"),
                );
                return Err(());
            }
            Tk::Arroba => return self.instrucao_decorada(),
            Tk::Reservada(p) => return self.instrucao_reservada(&p),
            _ => return self.instrucao_expressao(true),
        };
        let span = self.desde(inicio);
        if let InstrK::Funcao(_) | InstrK::Bloco(_) = tipo {
            self.pular_nls();
        }
        Ok(Instr { tipo, span })
    }

    /// Instrução que começa com expressão: chamada, atribuição ou `i++`.
    fn instrucao_expressao(&mut self, com_fim: bool) -> R<Instr> {
        let inicio = self.olhar_span();
        self.seta_e_atribuicao = true;
        let alvo = self.expressao();
        self.seta_e_atribuicao = false;
        let mut alvo = alvo?;
        if com_fim && self.eh(&Tk::Virgula) {
            // atribuição múltipla: a, b = b, a
            let mut alvos = vec![alvo];
            while self.veio(&Tk::Virgula) {
                self.seta_e_atribuicao = true;
                let e = self.expressao();
                self.seta_e_atribuicao = false;
                alvos.push(e?);
            }
            for a in &alvos {
                self.validar_alvo(a)?;
            }
            if !matches!(self.olhar(), Tk::Atribui | Tk::SetaEsquerda) {
                self.erro_esperava("`=` (atribuição múltipla: a, b = 1, 2)");
                return Err(());
            }
            let span_op = self.pular();
            self.pular_quebras();
            let mut valores = vec![self.expressao()?];
            while self.veio(&Tk::Virgula) {
                valores.push(self.expressao()?);
            }
            let span_alvo = alvos[0].span.juntar(alvos[alvos.len() - 1].span);
            alvo = self.expr(ExprK::Tupla(alvos), span_alvo);
            let valor = if valores.len() == 1 {
                valores.pop().unwrap()
            } else {
                let sv = valores[0].span.juntar(valores[valores.len() - 1].span);
                self.expr(ExprK::Tupla(valores), sv)
            };
            if com_fim {
                self.fim_instrucao()?;
            }
            return Ok(Instr {
                tipo: InstrK::Atribuicao {
                    alvo,
                    op: None,
                    valor,
                    span_op,
                },
                span: self.desde(inicio),
            });
        }
        let op_tk = self.olhar().clone();
        let op = match op_tk {
            Tk::Atribui | Tk::SetaEsquerda => Some(None),
            Tk::MaisIgual => Some(Some(OpBin::Soma)),
            Tk::MenosIgual => Some(Some(OpBin::Sub)),
            Tk::VezesIgual => Some(Some(OpBin::Mul)),
            Tk::DivIgual => Some(Some(OpBin::Div)),
            Tk::DivIntIgual => Some(Some(OpBin::DivInt)),
            Tk::ModIgual => Some(Some(OpBin::Resto)),
            Tk::PotIgual => Some(Some(OpBin::Pot)),
            Tk::EIgual => Some(Some(OpBin::BitE)),
            Tk::OuBitIgual => Some(Some(OpBin::BitOu)),
            Tk::XouIgual => Some(Some(OpBin::BitXou)),
            Tk::DeslocaEsqIgual => Some(Some(OpBin::DeslEsq)),
            Tk::DeslocaDirIgual => Some(Some(OpBin::DeslDir)),
            Tk::CoalescenciaIgual => Some(Some(OpBin::Coalescencia)),
            _ => None,
        };
        let tipo = if let Some(op) = op {
            let span_op = self.pular();
            self.pular_quebras();
            self.validar_alvo(&alvo)?;
            // `x =+ 1`: o sinal colado no `=` e separado do número
            let sinal = match self.olhar() {
                Tk::Mais => Some("+"),
                Tk::Menos => Some("-"),
                _ => None,
            }
            .filter(|_| op_tk == Tk::Atribui && self.olhar_span().inicio == span_op.fim);
            let depois = self.tokens.get(self.pos + 1).map(|t| t.span.inicio);
            let trocado = sinal.filter(|_| depois != Some(self.olhar_span().fim));
            let span_sinal = span_op.juntar(self.olhar_span());
            let valor = self.expressao()?;
            if let Some(s) = trocado {
                let verbo = if s == "+" { "somar" } else { "tirar" };
                self.diags.push(
                    Diagnostico::aviso("W0120", format!("`={s}` não é `{s}=`"))
                        .em(span_sinal, "isto troca o valor da variável")
                        .sugerindo(format!(
                            "para {verbo} no valor que já está lá use `{s}=`: `x {s}= 1`"
                        )),
                );
            }
            InstrK::Atribuicao {
                alvo,
                op,
                valor,
                span_op,
            }
        } else if matches!(op_tk, Tk::MaisMais | Tk::MenosMenos) {
            self.pular();
            self.validar_alvo(&alvo)?;
            InstrK::Incremento {
                alvo,
                delta: if op_tk == Tk::MaisMais { 1 } else { -1 },
            }
        } else {
            InstrK::Expr(alvo)
        };
        if com_fim {
            self.fim_instrucao()?;
        }
        Ok(Instr {
            tipo,
            span: self.desde(inicio),
        })
    }

    fn validar_alvo(&mut self, alvo: &Expr) -> R<()> {
        match &alvo.tipo {
            ExprK::Nome(_) | ExprK::Indice(..) | ExprK::Membro { .. } => Ok(()),
            ExprK::CampoTupla(..) => {
                self.diags.push(
                    Diagnostico::erro("E1004", "tuplas não podem ser alteradas")
                        .em(alvo.span, "posição de tupla")
                        .explicando("tuplas são imutáveis; crie uma tupla nova")
                        .sugerindo("se precisa alterar posições, use um vetor"),
                );
                Err(())
            }
            _ => {
                self.diags.push(
                    Diagnostico::erro("E1004", "não dá para atribuir a isto")
                        .em(alvo.span, "isto não guarda valor")
                        .explicando("do lado esquerdo do = só pode ficar uma variável, como x, ou uma posição, como v[i]"),
                );
                Err(())
            }
        }
    }

    fn decl_var(&mut self) -> R<Instr> {
        let inicio = self.olhar_span();
        let constante = self.avancar().tk == Tk::Const;
        let mut alvos = vec![self.alvo()?];
        while self.veio(&Tk::Virgula) {
            alvos.push(self.alvo()?);
        }
        let anotacao = if self.veio(&Tk::DoisPontos) {
            Some(self.tipo()?)
        } else {
            None
        };
        let mut valores = Vec::new();
        if self.eh(&Tk::Atribui) || self.eh(&Tk::SetaEsquerda) {
            self.pular();
            self.pular_quebras();
            valores.push(self.expressao()?);
            while self.veio(&Tk::Virgula) {
                valores.push(self.expressao()?);
            }
        } else if constante {
            let s = self.olhar_span();
            self.diags.push(
                Diagnostico::erro("E1001", "constante precisa de valor")
                    .em(s, "esperava `=` e o valor")
                    .explicando(
                        "uma constante não muda depois de criada, então o valor vem na declaração",
                    ),
            );
            return Err(());
        }
        if valores.is_empty() {
            if let Some(a) = alvos.iter().find(|a| a.eh_desestruturacao()) {
                self.diags.push(
                    Diagnostico::erro("E1022", "desestruturação precisa de um valor")
                        .em(a.span(), "de onde viriam estes valores?")
                        .sugerindo("escreva o valor depois de `=`, como `var [a, b] = v`"),
                );
                return Err(());
            }
        }
        let span = self.desde(inicio);
        if alvos.len() == 1 && valores.len() <= 1 {
            return Ok(Instr {
                tipo: InstrK::Var {
                    alvo: alvos.pop().unwrap(),
                    anotacao,
                    valor: valores.pop(),
                    constante,
                },
                span,
            });
        }
        if !valores.is_empty() && valores.len() != alvos.len() {
            self.diags.push(
                Diagnostico::erro(
                    "E1001",
                    format!("{} nomes e {} valores", alvos.len(), valores.len()),
                )
                .em(span, "cada nome precisa de um valor"),
            );
            return Err(());
        }
        // `var a, b = 1, 2` vira duas declarações.
        let mut instrs = Vec::new();
        let mut valores = valores.into_iter();
        for alvo in alvos {
            instrs.push(Instr {
                tipo: InstrK::Var {
                    alvo,
                    anotacao: anotacao.clone(),
                    valor: valores.next(),
                    constante,
                },
                span,
            });
        }
        Ok(Instr {
            tipo: InstrK::Bloco(Bloco {
                instrucoes: instrs,
                span,
            }),
            span,
        })
        .map(|mut i| {
            // Bloco "transparente": marcado com span igual; o verificador trata
            // blocos vindos de declaração múltipla sem abrir escopo.
            i.tipo = match i.tipo {
                InstrK::Bloco(b) => InstrK::Bloco(Bloco {
                    instrucoes: b.instrucoes,
                    span: Span::new(0, 0),
                }),
                t => t,
            };
            i
        })
    }

    fn alvo(&mut self) -> R<Alvo> {
        if self.eh(&Tk::AbreParen) {
            let inicio = self.pular();
            self.ignora_nl += 1;
            let mut v = vec![self.alvo()?];
            while self.veio(&Tk::Virgula) {
                if self.eh(&Tk::FechaParen) {
                    break;
                }
                v.push(self.alvo()?);
            }
            self.esperar_fecha(Tk::FechaParen, inicio)?;
            self.ignora_nl -= 1;
            return Ok(Alvo::Tupla(v, self.desde(inicio)));
        }
        if self.eh(&Tk::AbreColchete) {
            return self.alvo_vetor();
        }
        if self.eh(&Tk::AbreChave) {
            return self.alvo_registro();
        }
        let (nome, span) = match self.operador_como_nome() {
            Some(achado) => achado,
            None => self.esperar_nome("um nome")?,
        };
        let id = self.novo_id();
        Ok(Alvo::Nome(Decl { id, nome, span }))
    }

    /// `var e = 2.71`: dá o erro uma vez e segue como se `e` fosse o nome, para
    /// cada uso dele não dar outro.
    fn operador_como_nome(&mut self) -> Option<(String, Span)> {
        let tk = self.olhar().clone();
        let nota = operador_logico(&tk)?;
        if !matches!(
            self.olhar_adiante(1),
            Tk::Atribui | Tk::DoisPontos | Tk::PontoEVirgula | Tk::Virgula
        ) {
            return None;
        }
        let span = self.pular();
        let nome = tk.simbolo().to_string();
        self.diags.push(
            Diagnostico::erro("E1001", format!("`{nome}` não pode ser nome de variável"))
                .em(span, "escolha outro nome")
                .com_nota(nota),
        );
        self.operadores_como_nome.push(tk);
        Some((nome, span))
    }

    /// `[a, b, ...resto]`
    fn alvo_vetor(&mut self) -> R<Alvo> {
        let inicio = self.pular();
        self.ignora_nl += 1;
        let mut itens = Vec::new();
        let mut resto: Option<Decl> = None;
        let mut avisado = false;
        while !self.eh(&Tk::FechaColchete) {
            if let (Some(r), false) = (&resto, avisado) {
                let s = self.olhar_span();
                self.diags.push(
                    Diagnostico::erro("E1022", "nada pode vir depois do resto")
                        .em(s, "depois de `...` não vem mais nada")
                        .tambem(r.span, "o resto")
                        .com_nota(format!(
                            "`...{}` fica com todos os elementos que sobram, por isso vem por último",
                            r.nome
                        )),
                );
                avisado = true;
            }
            if self.veio(&Tk::Reticencias) {
                let (nome, span) = self.esperar_nome("o nome do resto")?;
                let id = self.novo_id();
                resto = Some(Decl { id, nome, span });
            } else {
                itens.push(self.alvo()?);
            }
            if !self.veio(&Tk::Virgula) {
                break;
            }
        }
        if itens.is_empty() && resto.is_none() {
            self.erro_esperava("um nome dentro de `[ ]`");
            return Err(());
        }
        self.esperar_fecha(Tk::FechaColchete, inicio)?;
        self.ignora_nl -= 1;
        Ok(Alvo::Vetor {
            itens,
            resto,
            span: self.desde(inicio),
        })
    }

    /// `{nome, idade}` ou `{nome: n, endereço: {cidade}}`
    fn alvo_registro(&mut self) -> R<Alvo> {
        let inicio = self.pular();
        self.ignora_nl += 1;
        let mut campos = Vec::new();
        while !self.eh(&Tk::FechaChave) {
            if self.eh(&Tk::Reticencias) {
                let s = self.olhar_span();
                self.diags.push(
                    Diagnostico::erro("E1022", "`...` não separa campos de um registro")
                        .em(s, "resto só existe em `[ ]`")
                        .com_nota(
                            "nomeie cada campo que quer separar: `var {nome, idade} = pessoa`",
                        ),
                );
                self.pular();
            }
            let (campo, span) = self.esperar_nome("o nome de um campo")?;
            let alvo = if self.veio(&Tk::DoisPontos) {
                self.alvo()?
            } else {
                let id = self.novo_id();
                Alvo::Nome(Decl {
                    id,
                    nome: campo.clone(),
                    span,
                })
            };
            campos.push(CampoAlvo { campo, span, alvo });
            if !self.veio(&Tk::Virgula) {
                break;
            }
        }
        if campos.is_empty() {
            self.erro_esperava("o nome de um campo dentro de `{ }`");
            return Err(());
        }
        self.esperar_fecha(Tk::FechaChave, inicio)?;
        self.ignora_nl -= 1;
        Ok(Alvo::Registro(campos, self.desde(inicio)))
    }

    fn bloco(&mut self) -> R<Bloco> {
        self.aninhado(Self::bloco_sem_limite)
    }

    fn bloco_sem_limite(&mut self) -> R<Bloco> {
        let salvo = self.ignora_nl;
        self.ignora_nl = 0;
        let abre = self.esperar(Tk::AbreChave, "`{` para abrir o bloco")?;
        self.pular_nls();
        let mut instrucoes = Vec::new();
        loop {
            match self.tokens[self.pos].tk {
                Tk::FechaChave => {
                    self.pular();
                    break;
                }
                Tk::Fim => {
                    let s = self.tokens[self.pos].span;
                    self.diags.push(
                        Diagnostico::erro("E1002", "bloco não foi fechado")
                            .em(s, "o arquivo acabou aqui")
                            .tambem(abre, "`{` aberto aqui")
                            .sugerindo("acrescente `}` para fechar o bloco"),
                    );
                    break;
                }
                ref t if eh_fecho_de_palavra(t) && self.fechos_abertos.contains(t) => {
                    let s = self.tokens[self.pos].span;
                    let achado = self.descrever(self.pos);
                    self.diags.push(
                        Diagnostico::erro("E1002", format!("faltou `}}` antes de {achado}"))
                            .em(
                                s,
                                format!("o bloco de `{{` ainda estava aberto neste {achado}"),
                            )
                            .tambem(abre, "`{` aberto aqui")
                            .sugerindo("acrescente `}` para fechar o bloco"),
                    );
                    break;
                }
                _ => {
                    self.declaracao_em(&mut instrucoes);
                    self.pular_nls();
                }
            }
        }
        self.ignora_nl = salvo;
        let span = self.desde(abre);
        self.marcar(TipoSintaxe::Bloco, span);
        Ok(Bloco { instrucoes, span })
    }

    /// Bloco no estilo do VisuAlg: as instruções depois de `abre` (o `faça`,
    /// `então`, `senão` ou `repita` que acabou de ser lido) até uma das palavras
    /// de `fechos`, que fica para quem chamou ler. `dono` é a palavra que abriu
    /// a instrução (`para`, `se`...), para as mensagens.
    ///
    /// Devolve o bloco e se ele chegou ao fecho. Se não chegou, o erro já foi
    /// dado e o próximo token é o fim do arquivo, um `}` ou o fecho de um bloco
    /// de fora.
    fn bloco_palavras(
        &mut self,
        abre: Span,
        fechos: &[Tk],
        dono: (&str, Span),
    ) -> R<(Bloco, bool)> {
        self.aninhado(|p| p.bloco_palavras_sem_limite(abre, fechos, dono))
    }

    fn bloco_palavras_sem_limite(
        &mut self,
        abre: Span,
        fechos: &[Tk],
        (dono, dono_span): (&str, Span),
    ) -> R<(Bloco, bool)> {
        let salvo = self.ignora_nl;
        self.ignora_nl = 0;
        let de_fora = self.fechos_abertos.len();
        self.fechos_abertos.extend(fechos.iter().cloned());
        // o fecho de cada bloco é o último da lista (`fimse` em `senão`/`fimse`)
        let fecho = fechos.last().cloned().unwrap_or(Tk::Fim);
        let nome_fecho = fecho.simbolo();
        self.pular_nls();
        let mut instrucoes = Vec::new();
        let chegou = loop {
            let tk = self.tokens[self.pos].tk.clone();
            if fechos.contains(&tk) {
                break true;
            }
            let s = self.tokens[self.pos].span;
            let achado = self.descrever(self.pos);
            let de_bloco_de_fora =
                eh_fecho_de_palavra(&tk) && self.fechos_abertos[..de_fora].contains(&tk);
            match tk {
                Tk::Fim | Tk::FechaChave => {
                    let onde = if tk == Tk::Fim {
                        "o arquivo acabou aqui".to_string()
                    } else {
                        format!("este `}}` chegou antes do `{nome_fecho}`")
                    };
                    self.diags.push(
                        Diagnostico::erro(
                            "E1002",
                            format!("faltou `{nome_fecho}` para fechar o `{dono}`"),
                        )
                        .em(s, onde)
                        .tambem(dono_span, format!("`{dono}` aberto aqui"))
                        .sugerindo(acrescente(&fecho, "no fim do bloco")),
                    );
                    break false;
                }
                _ if de_bloco_de_fora => {
                    self.diags.push(
                        Diagnostico::erro(
                            "E1002",
                            format!("faltou `{nome_fecho}` antes de {achado}"),
                        )
                        .em(s, format!("o `{dono}` ainda estava aberto aqui"))
                        .tambem(dono_span, format!("`{dono}` aberto aqui"))
                        .sugerindo(acrescente(&fecho, "antes desta linha")),
                    );
                    break false;
                }
                Tk::FimPara | Tk::FimEnquanto | Tk::FimSe | Tk::FimEscolha => {
                    // fecho trocado que não fecha nada em volta: vale como o certo
                    self.diags.push(
                        Diagnostico::erro(
                            "E1002",
                            format!("esperava `{nome_fecho}`, mas encontrei {achado}"),
                        )
                        .em(s, format!("o `{dono}` fecha com `{nome_fecho}`"))
                        .tambem(dono_span, format!("`{dono}` aberto aqui"))
                        .sugerindo(format!("troque {achado} por `{nome_fecho}`")),
                    );
                    break true;
                }
                _ => {
                    self.declaracao_em(&mut instrucoes);
                    self.pular_nls();
                }
            }
        };
        self.fechos_abertos.truncate(de_fora);
        self.ignora_nl = salvo;
        let span = self.desde(abre);
        self.marcar(TipoSintaxe::Bloco, span);
        Ok((Bloco { instrucoes, span }, chegou))
    }

    /// Corpo de `para` e `enquanto`: `{ ... }` ou `faça ... fimpara`
    /// (`fimenquanto`). Lê também o fecho.
    fn corpo_laco_ou_palavras(&mut self, fecho: Tk, dono: (&str, Span)) -> R<Bloco> {
        if !self.eh(&Tk::Fazer) {
            if !self.eh(&Tk::AbreChave) {
                self.erro_esperava("`{` ou `faca` para abrir o corpo do laço");
                return Err(());
            }
            return self.corpo_laco();
        }
        if self.palavra_com_chaves(&fecho, dono.0) {
            return self.corpo_laco();
        }
        let abre = self.pular();
        self.em_laco += 1;
        let r = self.bloco_palavras(abre, &[fecho], dono);
        self.em_laco -= 1;
        let (corpo, chegou) = r?;
        if chegou {
            self.pular();
        }
        Ok(corpo)
    }

    /// A partir do `se` em `posicao`, a linha tem um `então` antes de abrir um bloco.
    fn linha_tem_entao(&self, posicao: usize) -> bool {
        let mut nivel = 0i32;
        for t in &self.tokens[posicao..] {
            match t.tk {
                Tk::NovaLinha | Tk::Fim => return false,
                Tk::Entao if nivel == 0 => return true,
                Tk::AbreChave if nivel == 0 => return false,
                Tk::AbreParen | Tk::AbreColchete | Tk::AbreChave => nivel += 1,
                Tk::FechaParen | Tk::FechaColchete | Tk::FechaChave => nivel -= 1,
                _ => {}
            }
        }
        false
    }

    fn condicao(&mut self) -> R<Expr> {
        let salvo = std::mem::replace(&mut self.em_condicao, true);
        let c = self.expressao().and_then(|c| self.igual_na_condicao(c));
        self.em_condicao = salvo;
        c
    }

    /// `se x = 5` e `se (x = 5)`: um erro só, e a leitura segue como se fosse
    /// `==`, para o resto do programa não dar erros falsos.
    fn igual_na_condicao(&mut self, esq: Expr) -> R<Expr> {
        if !self.em_condicao || !self.eh(&Tk::Atribui) {
            return Ok(esq);
        }
        let s = self.pular();
        // `x =< 3`
        let trocado = match self.olhar() {
            Tk::Menor => Some(("=<", "<=", "menor ou igual", OpCmp::MenorIgual)),
            Tk::Maior => Some(("=>", ">=", "maior ou igual", OpCmp::MaiorIgual)),
            Tk::Exclamacao => Some(("=!", "!=", "diferente", OpCmp::Diferente)),
            _ => None,
        }
        .filter(|_| self.olhar_span().inicio == s.fim);
        if let Some((escrito, certo, nome, op)) = trocado {
            let s = s.juntar(self.pular());
            self.diags.push(
                Diagnostico::erro("E1024", format!("`{escrito}` não existe no Gandr"))
                    .em(s, format!("use `{certo}`"))
                    .sugerindo(format!("{nome} é `{certo}`, com o `=` depois")),
            );
            let dir = self.expressao()?;
            let span = esq.span.juntar(dir.span);
            return Ok(self.expr(ExprK::Comparacao(Box::new(esq), vec![(op, dir, s)]), span));
        }
        self.diags.push(
            Diagnostico::erro("E1005", "atribuição dentro de condição")
                .em(s, "isto atribui, não compara")
                .sugerindo("para comparar use =="),
        );
        let dir = self.expressao()?;
        let span = esq.span.juntar(dir.span);
        Ok(self.expr(
            ExprK::Comparacao(Box::new(esq), vec![(OpCmp::Igual, dir, s)]),
            span,
        ))
    }

    fn se(&mut self) -> R<Instr> {
        let inicio = self.pular();
        if self.eh(&Tk::Var) {
            return self.se_var(inicio);
        }
        let cond = self.condicao()?;
        if self.eh(&Tk::Entao) && !self.palavra_com_chaves(&Tk::FimSe, "se") {
            return self.se_entao(inicio, cond);
        }
        let entao = self.bloco()?;
        let salvo = self.pos;
        self.pular_quebras();
        // `senão {` ou `senão se` na mesma linha. Um `senão` sozinho na linha é
        // de um `se ... então` em volta, e também `senão se ... então` quando há
        // um `se ... então` aberto (lá o `se` é uma instrução dentro do `senão`).
        let do_bloco = match self.olhar_adiante(1) {
            Tk::AbreChave => true,
            Tk::Se => {
                !(self.fechos_abertos.contains(&Tk::Senao) && self.linha_tem_entao(self.pos + 1))
            }
            _ => false,
        };
        let senao = if self.eh(&Tk::Senao) && !do_bloco && !self.fechos_abertos.contains(&Tk::Senao)
        {
            Some(Box::new(self.senao_sem_chaves()?))
        } else if self.eh(&Tk::Senao) && do_bloco {
            self.pular();
            if self.eh(&Tk::Se) {
                Some(Box::new(self.aninhado(Self::se)?))
            } else {
                let b = self.bloco()?;
                let span = b.span;
                Some(Box::new(Instr {
                    tipo: InstrK::Bloco(b),
                    span,
                }))
            }
        } else {
            self.pos = salvo;
            None
        };
        self.pular_nls();
        Ok(Instr {
            tipo: InstrK::Se { cond, entao, senao },
            span: self.desde(inicio),
        })
    }

    /// `se cond então ... senão ... fimse`, com o `então` à frente. No `senão`, um
    /// `se` é uma instrução como outra qualquer, com o próprio `fimse`.
    fn se_entao(&mut self, inicio: Span, cond: Expr) -> R<Instr> {
        let abre = self.pular();
        let (entao, chegou) = self.bloco_palavras(abre, &[Tk::Senao, Tk::FimSe], ("se", inicio))?;
        let mut senao = None;
        if chegou && self.eh(&Tk::Senao) {
            let abre_senao = self.pular();
            let (b, chegou_fim) = self.bloco_palavras(abre_senao, &[Tk::FimSe], ("se", inicio))?;
            if chegou_fim {
                self.pular();
            }
            let span = b.span;
            senao = Some(Box::new(Instr {
                tipo: InstrK::Bloco(b),
                span,
            }));
        } else if chegou {
            self.pular();
        }
        self.pular_nls();
        Ok(Instr {
            tipo: InstrK::Se { cond, entao, senao },
            span: self.desde(inicio),
        })
    }

    /// `se cond { a } senão { b }` usado como valor: vira o mesmo nó do operador ternário.
    fn se_expressao(&mut self) -> R<Expr> {
        let inicio = self.pular();
        let cond = self.condicao()?;
        let a = self.bloco_valor()?;
        let salvo = self.pos;
        self.pular_quebras();
        if !self.eh(&Tk::Senao) {
            self.pos = salvo;
            let s = self.desde(inicio);
            self.diags.push(
                Diagnostico::erro("E1001", "`se` usado como valor precisa de `senao`")
                    .em(
                        s,
                        "sem `senao`, qual seria o valor quando a condição for falsa?",
                    )
                    .sugerindo("acrescente `senao { outro_valor }`"),
            );
            return Err(());
        }
        self.pular();
        let b = if self.eh(&Tk::Se) {
            self.se_expressao()?
        } else {
            self.bloco_valor()?
        };
        let span = self.desde(inicio);
        Ok(self.expr(
            ExprK::Ternario(Box::new(cond), Box::new(a), Box::new(b)),
            span,
        ))
    }

    fn bloco_valor(&mut self) -> R<Expr> {
        let abre = self.esperar(Tk::AbreChave, "`{` com o valor")?;
        let salvo = self.ignora_nl;
        self.ignora_nl += 1;
        let e = self.expressao();
        self.ignora_nl = salvo;
        let e = e?;
        self.esperar_fecha(Tk::FechaChave, abre)?;
        Ok(e)
    }

    /// `tipo Nome = tipo`
    fn apelido_tipo(&mut self) -> R<Instr> {
        let inicio = self.pular();
        let (nome, span_nome) = self.esperar_nome("o nome do tipo")?;
        self.pular();
        let tipo = self.tipo()?;
        self.fim_instrucao()?;
        Ok(Instr {
            tipo: InstrK::ApelidoTipo {
                nome,
                span_nome,
                tipo,
            },
            span: self.desde(inicio),
        })
    }

    /// `sustar valor` ou `sustar rótulo valor`.
    fn sustar_valor(&mut self) -> R<Instr> {
        let inicio = self.pular();
        if self.em_laco == 0 {
            self.diags.push(
                Diagnostico::erro("E1006", "`sustar` fora de um laço")
                    .em(inicio, "não há laço para interromper"),
            );
        }
        let rotulo = match self.olhar().clone() {
            Tk::Nome(n) if self.rotulos_ativos.contains(&n) => {
                let span = self.pular();
                Some(Rotulo { nome: n, span })
            }
            _ => None,
        };
        let valor = self.expressao()?;
        self.fim_instrucao()?;
        Ok(Instr {
            tipo: InstrK::SustarValor { valor, rotulo },
            span: self.desde(inicio),
        })
    }

    /// Laço numa posição de valor, com `senão` opcional. Depois de `=` ou de
    /// `retorna`, o laço pode ter rótulo (`var x = externo: para ...`).
    fn laco_expressao(&mut self) -> R<Expr> {
        let inicio = self.olhar_span();
        let rotulo = if matches!(self.olhar(), Tk::Nome(_)) && !self.eh_paralelo_para(0) {
            let (nome, span) = self.esperar_nome("um rótulo")?;
            self.pular();
            self.rotulos_ativos.push(nome.clone());
            Some(Rotulo { nome, span })
        } else {
            None
        };
        if self.eh_paralelo_para(0) {
            self.ler_paralelo();
        }
        let rotulado = rotulo.is_some();
        self.laco_como_valor = matches!(self.olhar(), Tk::Fazer | Tk::Repita);
        let laco = match self.olhar() {
            Tk::Para => self.para(rotulo),
            Tk::Enquanto => self.enquanto(rotulo),
            Tk::Fazer => self.fazer(rotulo),
            _ => self.repita(rotulo),
        };
        self.laco_como_valor = false;
        if rotulado {
            self.rotulos_ativos.pop();
        }
        let laco = laco?;
        // o laço engole as quebras de linha depois do `}`: devolve-as
        while self.pos > 0
            && matches!(
                self.tokens[self.pos - 1].tk,
                Tk::NovaLinha | Tk::PontoEVirgula
            )
        {
            self.pos -= 1;
        }
        let salvo = self.pos;
        self.pular_quebras();
        let senao = if self.veio(&Tk::Senao) {
            Some(Box::new(self.bloco_valor()?))
        } else {
            self.pos = salvo;
            None
        };
        let span = self.desde(inicio);
        Ok(self.expr(
            ExprK::Laco {
                laco: Box::new(laco),
                senao,
            },
            span,
        ))
    }

    /// `paralelo para` a partir do token `k` adiante.
    fn eh_paralelo_para(&self, k: usize) -> bool {
        matches!(self.olhar_adiante(k), Tk::Nome(n) if n == "paralelo")
            && *self.olhar_adiante(k + 1) == Tk::Para
    }

    /// Consome o `paralelo` de `paralelo para cada`.
    fn ler_paralelo(&mut self) {
        let s = self.pular();
        self.paralelo_pendente = Some(s);
    }

    /// `rótulo: para ...` logo depois de `=` ou de `retorna`.
    fn laco_rotulado_como_valor(&self) -> bool {
        *self.olhar_adiante(1) == Tk::DoisPontos
            && (matches!(
                self.olhar_adiante(2),
                Tk::Enquanto | Tk::Para | Tk::Fazer | Tk::Repita
            ) || self.eh_paralelo_para(2))
            && self.pos > 0
            && matches!(self.tokens[self.pos - 1].tk, Tk::Atribui | Tk::Retorna)
    }

    fn corpo_laco(&mut self) -> R<Bloco> {
        self.em_laco += 1;
        let b = self.bloco();
        self.em_laco -= 1;
        b
    }

    fn enquanto(&mut self, rotulo: Option<Rotulo>) -> R<Instr> {
        let inicio = rotulo
            .as_ref()
            .map(|r| r.span)
            .unwrap_or_else(|| self.olhar_span());
        self.pular();
        if self.eh(&Tk::Var) {
            return self.enquanto_var(inicio, rotulo);
        }
        let cond = self.condicao()?;
        let corpo = self.corpo_laco_ou_palavras(Tk::FimEnquanto, ("enquanto", inicio))?;
        self.pular_nls();
        Ok(Instr {
            tipo: InstrK::Enquanto {
                cond,
                corpo,
                rotulo,
            },
            span: self.desde(inicio),
        })
    }

    fn fazer(&mut self, rotulo: Option<Rotulo>) -> R<Instr> {
        let inicio = rotulo
            .as_ref()
            .map(|r| r.span)
            .unwrap_or_else(|| self.olhar_span());
        let como_valor = std::mem::take(&mut self.laco_como_valor);
        self.pular();
        let corpo = self.corpo_laco()?;
        self.pular_quebras();
        self.esperar(Tk::Enquanto, "`enquanto` depois do bloco de `fazer`")?;
        let cond = self.condicao()?;
        if !como_valor {
            self.fim_instrucao()?;
        }
        Ok(Instr {
            tipo: InstrK::Fazer {
                corpo,
                cond,
                rotulo,
            },
            span: self.desde(inicio),
        })
    }

    fn repita(&mut self, rotulo: Option<Rotulo>) -> R<Instr> {
        let inicio = rotulo
            .as_ref()
            .map(|r| r.span)
            .unwrap_or_else(|| self.olhar_span());
        let como_valor = std::mem::take(&mut self.laco_como_valor);
        let abre = self.pular();
        let corpo = if self.eh(&Tk::AbreChave) {
            let corpo = self.corpo_laco()?;
            self.pular_quebras();
            self.esperar(Tk::Ate, "`ate` depois do bloco de `repita`")?;
            corpo
        } else {
            // estilo do VisuAlg: `repita` sozinho na linha, `até cond` no fim
            if !matches!(self.tokens[self.pos].tk, Tk::NovaLinha | Tk::PontoEVirgula) {
                self.erro_esperava("`{` ou uma quebra de linha depois de `repita`");
                return Err(());
            }
            self.em_laco += 1;
            let r = self.bloco_palavras(abre, &[Tk::Ate], ("repita", inicio));
            self.em_laco -= 1;
            let (corpo, chegou) = r?;
            if !chegou {
                // o erro já foi dado; a instrução fica sem condição e o fecho
                // de fora (ou o fim) fica para quem está em volta
                let s = self.desde(inicio);
                let cond = self.expr(ExprK::Invalida, s);
                return Ok(Instr {
                    tipo: InstrK::Repita {
                        corpo,
                        cond,
                        rotulo,
                    },
                    span: s,
                });
            }
            self.pular();
            corpo
        };
        let cond = self.condicao()?;
        if !como_valor {
            self.fim_instrucao()?;
        }
        Ok(Instr {
            tipo: InstrK::Repita {
                corpo,
                cond,
                rotulo,
            },
            span: self.desde(inicio),
        })
    }

    /// Procura, a partir de um `(`, o `)` correspondente. Devolve a posição dele
    /// e se havia `;` no primeiro nível.
    fn achar_fecha_paren(&self, abre: usize) -> (usize, bool) {
        let mut nivel = 0;
        let mut tem_ponto_virgula = false;
        let mut i = abre;
        while i < self.tokens.len() {
            match self.tokens[i].tk {
                Tk::AbreParen | Tk::AbreColchete | Tk::AbreChave => nivel += 1,
                Tk::FechaParen | Tk::FechaColchete | Tk::FechaChave => {
                    nivel -= 1;
                    if nivel == 0 {
                        return (i, tem_ponto_virgula);
                    }
                }
                Tk::PontoEVirgula if nivel == 1 => tem_ponto_virgula = true,
                Tk::Fim => break,
                _ => {}
            }
            i += 1;
        }
        (i, tem_ponto_virgula)
    }

    fn para(&mut self, rotulo: Option<Rotulo>) -> R<Instr> {
        let paralelo = self.paralelo_pendente.take();
        let inicio = rotulo
            .as_ref()
            .map(|r| r.span)
            .or(paralelo)
            .unwrap_or_else(|| self.olhar_span());
        self.pular();

        if paralelo.is_some() && !self.eh_palavra("cada") {
            self.erro_esperava("`cada` depois de `paralelo para`");
            return Err(());
        }
        if self.eh_palavra("cada") {
            self.pular();
            let alvo = self.alvo()?;
            if !self.veio(&Tk::Em) {
                if self.eh_palavra("de") {
                    self.pular();
                } else {
                    self.erro_esperava("`em` depois do nome em `para cada`");
                    return Err(());
                }
            }
            let iteravel = self.expressao()?;
            let corpo = self.corpo_laco_ou_palavras(Tk::FimPara, ("para", inicio))?;
            self.pular_nls();
            return Ok(Instr {
                tipo: InstrK::ParaCada {
                    alvo,
                    iteravel,
                    corpo,
                    rotulo,
                    paralelo: paralelo.is_some(),
                },
                span: self.desde(inicio),
            });
        }

        if self.eh(&Tk::AbreParen) {
            let (_, estilo_c) = self.achar_fecha_paren(self.pos);
            if estilo_c {
                let abre = self.pular();
                self.ignora_nl += 1;
                let ini = if self.eh(&Tk::PontoEVirgula) {
                    None
                } else if self.eh(&Tk::Var) || self.eh(&Tk::Const) {
                    Some(Box::new(self.decl_var()?))
                } else {
                    Some(Box::new(self.instrucao_expressao(false)?))
                };
                self.esperar(Tk::PontoEVirgula, "`;` depois da inicialização")?;
                let cond = if self.eh(&Tk::PontoEVirgula) {
                    None
                } else {
                    Some(self.condicao()?)
                };
                self.esperar(Tk::PontoEVirgula, "`;` depois da condição")?;
                let passo = if self.eh(&Tk::FechaParen) {
                    None
                } else {
                    Some(Box::new(self.instrucao_expressao(false)?))
                };
                self.esperar_fecha(Tk::FechaParen, abre)?;
                self.ignora_nl -= 1;
                let corpo = self.corpo_laco_ou_palavras(Tk::FimPara, ("para", inicio))?;
                self.pular_nls();
                return Ok(Instr {
                    tipo: InstrK::ParaC {
                        inicio: ini,
                        cond,
                        passo,
                        corpo,
                        rotulo,
                    },
                    span: self.desde(inicio),
                });
            }
            let alvo = self.alvo()?;
            self.esperar(Tk::Em, "`em` depois da tupla em `para`")?;
            let iteravel = self.expressao()?;
            let corpo = self.corpo_laco_ou_palavras(Tk::FimPara, ("para", inicio))?;
            self.pular_nls();
            return Ok(Instr {
                tipo: InstrK::ParaCada {
                    alvo,
                    iteravel,
                    corpo,
                    rotulo,
                    paralelo: false,
                },
                span: self.desde(inicio),
            });
        }

        let (nome, span_nome) = self.esperar_nome("o nome da variável do laço")?;
        let decl = Decl {
            id: self.novo_id(),
            nome,
            span: span_nome,
        };
        if self.veio(&Tk::Em) {
            let iteravel = self.expressao()?;
            let corpo = self.corpo_laco_ou_palavras(Tk::FimPara, ("para", inicio))?;
            self.pular_nls();
            return Ok(Instr {
                tipo: InstrK::ParaCada {
                    alvo: Alvo::Nome(decl),
                    iteravel,
                    corpo,
                    rotulo,
                    paralelo: false,
                },
                span: self.desde(inicio),
            });
        }
        if !self.eh_palavra("de") {
            self.erro_esperava("`de` (para i de 1 até 10) ou `em` (para x em lista)");
            return Err(());
        }
        self.pular();
        let ini = self.expressao()?;
        self.esperar(Tk::Ate, "`ate` (para i de 1 até 10)")?;
        let fim = self.expressao()?;
        let passo = if self.eh_palavra("passo") {
            self.pular();
            Some(self.expressao()?)
        } else {
            None
        };
        let corpo = self.corpo_laco_ou_palavras(Tk::FimPara, ("para", inicio))?;
        self.pular_nls();
        Ok(Instr {
            tipo: InstrK::ParaNumerico {
                var: decl,
                inicio: ini,
                fim,
                passo,
                corpo,
                rotulo,
            },
            span: self.desde(inicio),
        })
    }

    fn escolha(&mut self) -> R<Instr> {
        let inicio = self.pular();
        let valor = self.expressao()?;
        // estilo do VisuAlg: `escolha x` sozinho na linha, `fimescolha` no fim,
        // `outrocaso` no lugar de `padrão` e o `:` dos casos opcional
        let palavras = !self.eh(&Tk::AbreChave);
        let abre = if palavras {
            if !matches!(self.tokens[self.pos].tk, Tk::NovaLinha | Tk::PontoEVirgula) {
                self.erro_esperava("`{` ou uma quebra de linha depois do valor de `escolha`");
                return Err(());
            }
            inicio
        } else {
            self.pular()
        };
        let fecho = if palavras {
            Tk::FimEscolha
        } else {
            Tk::FechaChave
        };
        let nome_fecho = fecho.simbolo();
        let salvo = self.ignora_nl;
        self.ignora_nl = 0;
        let de_fora = self.fechos_abertos.len();
        self.fechos_abertos.push(fecho.clone());
        self.pular_nls();
        let mut casos = Vec::new();
        let mut padrao = None;
        loop {
            let tk = self.tokens[self.pos].tk.clone();
            if tk == fecho {
                self.pular();
                break;
            }
            match tk {
                Tk::Caso => {
                    let m = self.abrir();
                    let ini_caso = self.pular();
                    let (padroes, guarda) = self.padroes_do_caso()?;
                    self.dois_pontos_do_caso(palavras, "`:` depois dos valores do `caso`")?;
                    let corpo = self.corpo_caso();
                    self.fechar(m, TipoSintaxe::CasoEscolha);
                    casos.push(Caso {
                        padroes,
                        guarda,
                        corpo,
                        span: self.desde(ini_caso),
                    });
                }
                Tk::Padrao => {
                    let m = self.abrir();
                    let i = self.pos;
                    let s = self.pular();
                    let palavra = self.descrever(i);
                    self.dois_pontos_do_caso(palavras, &format!("`:` depois de {palavra}"))?;
                    if padrao.is_some() {
                        self.diags.push(
                            Diagnostico::erro("E1001", format!("{palavra} repetido"))
                                .em(s, "este `escolha` já tem um caso padrão"),
                        );
                    }
                    padrao = Some(self.corpo_caso());
                    self.fechar(m, TipoSintaxe::CasoEscolha);
                }
                Tk::Fim | Tk::FechaChave => {
                    let s = self.tokens[self.pos].span;
                    let onde = if tk == Tk::Fim {
                        "o arquivo acabou aqui".to_string()
                    } else {
                        format!("este `}}` chegou antes do `{nome_fecho}`")
                    };
                    let d = if palavras {
                        Diagnostico::erro(
                            "E1002",
                            format!("faltou `{nome_fecho}` para fechar o `escolha`"),
                        )
                        .tambem(inicio, "`escolha` aberto aqui")
                        .sugerindo(format!("acrescente `{nome_fecho}` depois do último caso"))
                    } else {
                        Diagnostico::erro("E1002", "`escolha` não foi fechado")
                            .tambem(abre, "`{` aberto aqui")
                    };
                    self.diags.push(d.em(s, onde));
                    break;
                }
                ref t if eh_fecho_de_palavra(t) && self.fechos_abertos[..de_fora].contains(t) => {
                    let s = self.tokens[self.pos].span;
                    let achado = self.descrever(self.pos);
                    self.diags.push(
                        Diagnostico::erro(
                            "E1002",
                            format!("faltou `{nome_fecho}` antes de {achado}"),
                        )
                        .em(s, "o `escolha` ainda estava aberto aqui")
                        .tambem(
                            abre,
                            if palavras {
                                "`escolha` aberto aqui"
                            } else {
                                "`{` aberto aqui"
                            },
                        )
                        .sugerindo(format!("acrescente `{nome_fecho}` antes desta linha")),
                    );
                    break;
                }
                _ => {
                    if palavras {
                        self.erro_esperava("`caso`, `outrocaso` ou `fimescolha`");
                    } else {
                        self.erro_esperava("`caso`, `padrao` ou `}`");
                    }
                    self.sincronizar();
                }
            }
            self.pular_nls();
        }
        self.fechos_abertos.truncate(de_fora);
        self.ignora_nl = salvo;
        self.pular_nls();
        Ok(Instr {
            tipo: InstrK::Escolha {
                valor,
                casos,
                padrao,
            },
            span: self.desde(inicio),
        })
    }

    /// O `:` de um caso. No estilo do VisuAlg ele é opcional se a linha acaba ali.
    fn dois_pontos_do_caso(&mut self, palavras: bool, esperado: &str) -> R<()> {
        if self.veio(&Tk::DoisPontos)
            || (palavras && matches!(self.tokens[self.pos].tk, Tk::NovaLinha | Tk::PontoEVirgula))
        {
            return Ok(());
        }
        self.erro_esperava(esperado);
        Err(())
    }

    fn corpo_caso(&mut self) -> Bloco {
        let inicio = self.tokens[self.pos].span;
        self.pular_nls();
        let mut instrucoes = Vec::new();
        loop {
            let tk = &self.tokens[self.pos].tk;
            if matches!(tk, Tk::Caso | Tk::Padrao | Tk::FechaChave | Tk::Fim)
                || (eh_fecho_de_palavra(tk) && self.fechos_abertos.contains(tk))
            {
                break;
            }
            self.declaracao_em(&mut instrucoes);
            self.pular_nls();
        }
        Bloco {
            instrucoes,
            span: self.desde(inicio),
        }
    }

    // ----- funções ----------------------------------------------------------

    fn parametros(&mut self) -> R<Vec<Param>> {
        let lista = self.abrir();
        let abre = self.esperar(Tk::AbreParen, "`(` com os parâmetros")?;
        self.ignora_nl += 1;
        let mut params: Vec<Param> = Vec::new();
        while !self.eh(&Tk::FechaParen) {
            let reticencias = if self.eh(&Tk::Reticencias) {
                Some(self.pular())
            } else {
                None
            };
            if let Some(anterior) = params.iter().find(|p| p.variadico) {
                let d = Diagnostico::erro("E1021", "nenhum parâmetro pode vir depois do variádico")
                    .em(self.olhar_span(), "parâmetro depois do variádico")
                    .com_nota(format!(
                        "`...{}` recebe todos os argumentos que sobram, por isso fica por último",
                        anterior.decl.nome
                    ));
                self.diags.push(d);
            }
            let m = self.abrir();
            let (nome, span) = self.esperar_nome("o nome do parâmetro")?;
            let tipo = if self.veio(&Tk::DoisPontos) {
                Some(self.tipo()?)
            } else {
                None
            };
            let padrao = if self.veio(&Tk::Atribui) {
                Some(self.expressao()?)
            } else {
                None
            };
            self.fechar(m, TipoSintaxe::Parametro);
            if params.iter().any(|p| p.decl.nome == nome) {
                self.diags.push(
                    Diagnostico::erro("E1009", format!("parâmetro `{nome}` repetido"))
                        .em(span, "nome repetido"),
                );
            } else if padrao.is_none()
                && reticencias.is_none()
                && params.iter().any(|p| p.padrao.is_some())
            {
                self.diags.push(
                    Diagnostico::erro(
                        "E1009",
                        "parâmetro sem valor padrão depois de um com valor padrão",
                    )
                    .em(
                        span,
                        "este parâmetro precisa vir antes dos que têm valor padrão",
                    ),
                );
            }
            if let (Some(r), Some(pd)) = (reticencias, &padrao) {
                self.diags.push(
                    Diagnostico::erro("E1021", "parâmetro variádico não tem valor padrão")
                        .em(pd.span, "valor padrão num parâmetro variádico")
                        .com_nota("sem argumentos a mais, o variádico já recebe um vetor vazio")
                        .tambem(r, "variádico"),
                );
            }
            let id = self.novo_id();
            params.push(Param {
                decl: Decl { id, nome, span },
                tipo,
                padrao,
                variadico: reticencias.is_some(),
            });
            if !self.veio(&Tk::Virgula) {
                break;
            }
        }
        self.esperar_fecha(Tk::FechaParen, abre)?;
        self.ignora_nl -= 1;
        self.fechar(lista, TipoSintaxe::ListaParametros);
        Ok(params)
    }

    fn corpo_funcao(&mut self) -> R<Bloco> {
        let salvo_laco = self.em_laco;
        let salvo_medir = self.em_medir;
        self.em_laco = 0;
        self.em_medir = 0;
        self.em_funcao += 1;
        let b = self.bloco();
        self.em_funcao -= 1;
        self.em_laco = salvo_laco;
        self.em_medir = salvo_medir;
        b
    }

    /// Bloco de `medir` ou de `contar operações`: roda como uma função sem
    /// parâmetros (ou com o parâmetro `n`), mas para o aluno é só um bloco.
    fn bloco_medido(&mut self) -> R<Bloco> {
        let salvo_laco = self.em_laco;
        self.em_laco = 0;
        self.em_medir += 1;
        let b = self.bloco();
        self.em_medir -= 1;
        self.em_laco = salvo_laco;
        b
    }

    fn lambda(&mut self, params: Vec<Param>, corpo: CorpoFuncao, span: Span) -> Expr {
        let f = Funcao {
            id: self.novo_id(),
            nome: None,
            params,
            retorno: None,
            corpo,
            span,
            decoradores: Vec::new(),
            genericos: Vec::new(),
        };
        self.expr(ExprK::Lambda(Rc::new(f)), span)
    }

    /// `medir { ... }` vira `medir(função() { ... })`.
    fn medir(&mut self) -> R<Expr> {
        let span_nome = self.pular();
        let corpo = self.bloco_medido()?;
        let span_bloco = corpo.span;
        let span = span_nome.juntar(span_bloco);
        let lambda = self.lambda(Vec::new(), CorpoFuncao::Bloco(corpo), span_bloco);
        let nome = self.expr(ExprK::Nome("medir".into()), span_nome);
        Ok(self.expr(
            ExprK::Chamada {
                funcao: Box::new(nome),
                args: vec![Arg {
                    nome: None,
                    valor: lambda,
                    espalhar: None,
                }],
            },
            span,
        ))
    }

    /// `contar operações(tamanho) para n em [10, 100] { ... }` vira
    /// `contarOperações([10, 100], função(n) { ... }, (n) => tamanho)`.
    fn contar_operacoes(&mut self) -> R<Instr> {
        let inicio = self.pular(); // contar
        let span_nome = inicio.juntar(self.pular()); // operações
        let tamanho = if self.eh(&Tk::AbreParen) {
            let abre = self.pular();
            self.ignora_nl += 1;
            let e = self.expressao();
            self.ignora_nl -= 1;
            let e = e?;
            self.esperar_fecha(Tk::FechaParen, abre)?;
            Some(e)
        } else {
            None
        };
        self.esperar(
            Tk::Para,
            "`para` (contar operações(n) para n em [100, 1000] { ... })",
        )?;
        let (nome, span_n) = self.esperar_nome("o nome da variável do tamanho")?;
        self.esperar(Tk::Em, "`em` e a lista de tamanhos")?;
        let lista = self.expressao()?;
        let corpo = self.bloco_medido()?;
        let span_bloco = corpo.span;
        let param = |p: &mut Self| Param {
            decl: Decl {
                id: p.novo_id(),
                nome: nome.clone(),
                span: span_n,
            },
            tipo: None,
            padrao: None,
            variadico: false,
        };
        let p1 = param(self);
        let bloco = self.lambda(vec![p1], CorpoFuncao::Bloco(corpo), span_bloco);
        let mut args = vec![
            Arg {
                nome: None,
                valor: lista,
                espalhar: None,
            },
            Arg {
                nome: None,
                valor: bloco,
                espalhar: None,
            },
        ];
        if let Some(t) = tamanho {
            let p2 = param(self);
            let st = t.span;
            let f = self.lambda(vec![p2], CorpoFuncao::Expr(Box::new(t)), st);
            args.push(Arg {
                nome: None,
                valor: f,
                espalhar: None,
            });
        }
        let funcao = self.expr(ExprK::Nome("contarOperacoes".into()), span_nome);
        let span = self.desde(inicio);
        let chamada = self.expr(
            ExprK::Chamada {
                funcao: Box::new(funcao),
                args,
            },
            span,
        );
        self.pular_nls();
        Ok(Instr {
            tipo: InstrK::Expr(chamada),
            span,
        })
    }

    fn funcao(&mut self, com_nome: bool) -> R<Funcao> {
        let inicio = self.pular(); // `função`
        let nome = if com_nome {
            let (n, s) = self.esperar_nome("o nome da função")?;
            Some(Decl {
                id: self.novo_id(),
                nome: n,
                span: s,
            })
        } else {
            None
        };
        let genericos = self.genericos()?;
        let params = self.parametros()?;
        let retorno = if self.veio(&Tk::DoisPontos) {
            Some(self.tipo()?)
        } else {
            None
        };
        let corpo = CorpoFuncao::Bloco(self.corpo_funcao()?);
        Ok(Funcao {
            id: self.novo_id(),
            nome,
            params,
            retorno,
            corpo,
            span: self.desde(inicio),
            decoradores: Vec::new(),
            genericos,
        })
    }

    /// Função de seta: `(a, b) => a + b`, `x => x * 2`, `(x: inteiro) => { ... }`.
    fn funcao_seta(&mut self) -> R<Expr> {
        let inicio = self.olhar_span();
        let params = if let Tk::Nome(n) = self.olhar().clone() {
            let span = self.pular();
            vec![Param {
                decl: Decl {
                    id: self.novo_id(),
                    nome: n,
                    span,
                },
                tipo: None,
                padrao: None,
                variadico: false,
            }]
        } else {
            self.parametros()?
        };
        let retorno = if self.veio(&Tk::DoisPontos) {
            Some(self.tipo()?)
        } else {
            None
        };
        self.esperar(Tk::SetaDupla, "`=>`")?;
        let corpo = if self.eh(&Tk::AbreChave) {
            CorpoFuncao::Bloco(self.corpo_funcao()?)
        } else {
            let salvo = self.ignora_nl;
            self.ignora_nl = 0;
            self.em_funcao += 1;
            let e = self.expressao();
            self.em_funcao -= 1;
            self.ignora_nl = salvo;
            CorpoFuncao::Expr(Box::new(e?))
        };
        let span = self.desde(inicio);
        let f = Funcao {
            id: self.novo_id(),
            nome: None,
            params,
            retorno,
            corpo,
            span,
            decoradores: Vec::new(),
            genericos: Vec::new(),
        };
        self.marcar(TipoSintaxe::ExprLambda, span);
        Ok(Expr {
            id: self.novo_id(),
            tipo: ExprK::Lambda(Rc::new(f)),
            span,
        })
    }

    // ----- tipos ------------------------------------------------------------

    pub(super) fn tipo(&mut self) -> R<TipoAst> {
        self.aninhado(Self::tipo_sem_limite)
    }

    fn tipo_sem_limite(&mut self) -> R<TipoAst> {
        let inicio = self.olhar_span();
        let mut t = match self.olhar().clone() {
            Tk::Nome(mut nome) => {
                self.pular();
                while self.eh(&Tk::Ponto) && matches!(self.olhar_adiante(1), Tk::Nome(_)) {
                    self.pular();
                    if let Tk::Nome(n) = self.avancar().tk {
                        nome.push('.');
                        nome.push_str(&n);
                    }
                }
                let nome = self.qualificar(nome);
                let mut argumentos = Vec::new();
                if self.eh(&Tk::Menor) {
                    self.pular();
                    loop {
                        argumentos.push(self.tipo()?);
                        if !self.veio(&Tk::Virgula) {
                            break;
                        }
                    }
                    self.fechar_generico()?;
                }
                TipoAst::Nome {
                    nome,
                    argumentos,
                    span: self.desde(inicio),
                }
            }
            Tk::AbreParen => {
                let abre = self.pular();
                let mut v = Vec::new();
                let mut virgula_final = false;
                while !self.eh(&Tk::FechaParen) {
                    v.push(self.tipo()?);
                    virgula_final = self.veio(&Tk::Virgula);
                    if !virgula_final {
                        break;
                    }
                }
                self.esperar_fecha(Tk::FechaParen, abre)?;
                if v.len() == 1 && !virgula_final && !self.eh(&Tk::SetaDupla) {
                    // (T) só agrupa: (() => inteiro)[] é um vetor de funções; tupla de um é (T,)
                    v.pop().unwrap()
                } else if self.veio(&Tk::SetaDupla) {
                    // (inteiro, inteiro) => inteiro: tipo de função na forma de seta
                    let ret = self.tipo()?;
                    TipoAst::Funcao(v, Box::new(ret), self.desde(inicio))
                } else {
                    TipoAst::Tupla(v, self.desde(inicio))
                }
            }
            Tk::Funcao => {
                self.pular();
                let abre = self.esperar(Tk::AbreParen, "`(` com os tipos dos parâmetros")?;
                let mut params = Vec::new();
                while !self.eh(&Tk::FechaParen) {
                    params.push(self.tipo()?);
                    if !self.veio(&Tk::Virgula) {
                        break;
                    }
                }
                self.esperar_fecha(Tk::FechaParen, abre)?;
                let ret = if self.veio(&Tk::DoisPontos) {
                    self.tipo()?
                } else {
                    TipoAst::Nome {
                        nome: "vazio".into(),
                        argumentos: vec![],
                        span: self.anterior,
                    }
                };
                TipoAst::Funcao(params, Box::new(ret), self.desde(inicio))
            }
            _ => {
                self.erro_esperava("um tipo (inteiro, real, texto, lógico...)");
                return Err(());
            }
        };
        while self.eh(&Tk::AbreColchete) && *self.olhar_adiante(1) == Tk::FechaColchete {
            self.pular();
            self.pular();
            t = TipoAst::Vetor(Box::new(t), self.desde(inicio));
        }
        if self.veio(&Tk::Interrogacao) {
            t = TipoAst::Opcional(Box::new(t), self.desde(inicio));
        }
        self.marcar(TipoSintaxe::Tipo, t.span());
        Ok(t)
    }

    pub(super) fn fechar_generico(&mut self) -> R<()> {
        match self.olhar().clone() {
            Tk::Maior => {
                self.pular();
                Ok(())
            }
            Tk::DeslocaDir => {
                // `>>` fechando dois genéricos: consome metade.
                let span = self.tokens[self.pos].span;
                self.tokens[self.pos] = Token {
                    tk: Tk::Maior,
                    span: Span {
                        inicio: span.inicio + 1,
                        fim: span.fim,
                    },
                };
                self.anterior = Span {
                    inicio: span.inicio,
                    fim: span.inicio + 1,
                };
                Ok(())
            }
            Tk::DeslocaDirIgual => {
                // `>>=` depois de dois genéricos: o primeiro `>` fecha, sobra `>=`.
                let span = self.tokens[self.pos].span;
                self.tokens[self.pos] = Token {
                    tk: Tk::MaiorIgual,
                    span: Span {
                        inicio: span.inicio + 1,
                        fim: span.fim,
                    },
                };
                self.anterior = Span {
                    inicio: span.inicio,
                    fim: span.inicio + 1,
                };
                Ok(())
            }
            Tk::MaiorIgual => {
                let span = self.tokens[self.pos].span;
                self.tokens[self.pos] = Token {
                    tk: Tk::Atribui,
                    span: Span {
                        inicio: span.inicio + 1,
                        fim: span.fim,
                    },
                };
                self.anterior = Span {
                    inicio: span.inicio,
                    fim: span.inicio + 1,
                };
                Ok(())
            }
            _ => {
                self.erro_esperava("`>` para fechar os tipos");
                Err(())
            }
        }
    }

    // ----- expressões ---------------------------------------------------------

    fn expr(&mut self, tipo: ExprK, span: Span) -> Expr {
        self.marcar_expr(&tipo, span);
        Expr {
            id: self.novo_id(),
            tipo,
            span,
        }
    }

    pub fn expressao(&mut self) -> R<Expr> {
        self.aninhado(Self::ternario)
    }

    fn ternario(&mut self) -> R<Expr> {
        let cond = self.coalescencia()?;
        if self.eh(&Tk::Interrogacao) {
            self.pular();
            self.pular_quebras();
            self.ignora_nl += 1;
            let a = self.aninhado(Self::ternario);
            self.ignora_nl -= 1;
            let a = a?;
            self.esperar(Tk::DoisPontos, "`:` no operador `? :`")?;
            self.pular_quebras();
            let b = self.aninhado(Self::ternario)?;
            let span = cond.span.juntar(b.span);
            return Ok(self.expr(
                ExprK::Ternario(Box::new(cond), Box::new(a), Box::new(b)),
                span,
            ));
        }
        Ok(cond)
    }

    fn coalescencia(&mut self) -> R<Expr> {
        let a = self.ou()?;
        if self.veio(&Tk::Coalescencia) {
            self.pular_quebras();
            let b = self.aninhado(Self::coalescencia)?;
            let span = a.span.juntar(b.span);
            return Ok(self.expr(ExprK::Coalescencia(Box::new(a), Box::new(b)), span));
        }
        Ok(a)
    }

    fn ou(&mut self) -> R<Expr> {
        let salvo = self.inicio_cadeia();
        let mut a = self.e()?;
        while self.veio(&Tk::Ou) {
            self.pular_quebras();
            let b = self.e()?;
            self.passo_cadeia()?;
            let span = a.span.juntar(b.span);
            a = self.expr(ExprK::Logica(OpLogico::Ou, Box::new(a), Box::new(b)), span);
        }
        self.fim_cadeia(salvo);
        Ok(a)
    }

    fn e(&mut self) -> R<Expr> {
        let salvo = self.inicio_cadeia();
        let mut a = self.nao()?;
        while self.veio(&Tk::E) {
            self.pular_quebras();
            let b = self.nao()?;
            self.passo_cadeia()?;
            let span = a.span.juntar(b.span);
            a = self.expr(ExprK::Logica(OpLogico::E, Box::new(a), Box::new(b)), span);
        }
        self.fim_cadeia(salvo);
        Ok(a)
    }

    fn nao(&mut self) -> R<Expr> {
        if self.eh(&Tk::Nao) {
            let s = self.pular();
            let e = self.aninhado(Self::nao)?;
            let span = s.juntar(e.span);
            return Ok(self.expr(ExprK::Unaria(OpUn::Nao, Box::new(e)), span));
        }
        self.comparacao()
    }

    fn comparacao(&mut self) -> R<Expr> {
        let esq = self.bit_ou()?;
        let esq = self.talvez_eh(esq)?;
        if matches!(esq.tipo, ExprK::Eh { .. }) {
            return Ok(esq);
        }
        let mut cadeia = Vec::new();
        loop {
            let atual = self.olhar().clone();
            let seguinte = self.olhar_adiante(1).clone();
            let seta_atrib = self.seta_e_atribuicao && self.ignora_nl == 0;
            let (op, n) = match atual {
                Tk::IgualIgual => (OpCmp::Igual, 1),
                Tk::Diferente => (OpCmp::Diferente, 1),
                Tk::Menor => (OpCmp::Menor, 1),
                Tk::MenorIgual => (OpCmp::MenorIgual, 1),
                Tk::Maior => (OpCmp::Maior, 1),
                Tk::MaiorIgual => (OpCmp::MaiorIgual, 1),
                Tk::Em => (OpCmp::Em, 1),
                Tk::Contem => (OpCmp::Contem, 1),
                Tk::Nao if seguinte == Tk::Em => (OpCmp::NaoEm, 2),
                Tk::Nao if seguinte == Tk::Contem => (OpCmp::NaoContem, 2),
                Tk::SetaEsquerda if !seta_atrib => {
                    // `x<-1` dentro de uma condição é `x < -1`.
                    let s = self.pular();
                    self.pular_quebras();
                    let inicio_menos = Span {
                        inicio: s.inicio + 1,
                        fim: s.fim,
                    };
                    let v = self.bit_ou()?;
                    let span = inicio_menos.juntar(v.span);
                    let neg = self.expr(ExprK::Unaria(OpUn::Neg, Box::new(v)), span);
                    cadeia.push((
                        OpCmp::Menor,
                        neg,
                        Span {
                            inicio: s.inicio,
                            fim: s.inicio + 1,
                        },
                    ));
                    continue;
                }
                _ => break,
            };
            let s1 = self.pular();
            let span_op = if n == 2 { s1.juntar(self.pular()) } else { s1 };
            self.pular_quebras();
            let dir = self.bit_ou()?;
            cadeia.push((op, dir, span_op));
        }
        if cadeia.is_empty() {
            return Ok(esq);
        }
        let span = esq.span.juntar(cadeia.last().unwrap().1.span);
        Ok(self.expr(ExprK::Comparacao(Box::new(esq), cadeia), span))
    }

    fn binaria_esq(&mut self, proximo: fn(&mut Self) -> R<Expr>, ops: &[(Tk, OpBin)]) -> R<Expr> {
        let salvo = self.inicio_cadeia();
        let mut a = proximo(self)?;
        'externo: loop {
            for (tk, op) in ops {
                if self.eh(tk) {
                    self.pular();
                    self.pular_quebras();
                    let b = proximo(self)?;
                    self.passo_cadeia()?;
                    let span = a.span.juntar(b.span);
                    a = self.expr(ExprK::Binaria(*op, Box::new(a), Box::new(b)), span);
                    continue 'externo;
                }
            }
            break;
        }
        self.fim_cadeia(salvo);
        Ok(a)
    }

    fn bit_ou(&mut self) -> R<Expr> {
        self.binaria_esq(Self::bit_xou, &[(Tk::Barrinha, OpBin::BitOu)])
    }

    fn bit_xou(&mut self) -> R<Expr> {
        self.binaria_esq(Self::bit_e, &[(Tk::Circunflexo, OpBin::BitXou)])
    }

    fn bit_e(&mut self) -> R<Expr> {
        self.binaria_esq(Self::deslocamento, &[(Tk::EComercial, OpBin::BitE)])
    }

    fn deslocamento(&mut self) -> R<Expr> {
        self.binaria_esq(
            Self::intervalo,
            &[
                (Tk::DeslocaEsq, OpBin::DeslEsq),
                (Tk::DeslocaDir, OpBin::DeslDir),
            ],
        )
    }

    fn intervalo(&mut self) -> R<Expr> {
        let a = self.aditiva()?;
        let inclusivo = match self.olhar() {
            Tk::PontoPonto => false,
            Tk::PontoPontoIgual => true,
            _ => return Ok(a),
        };
        self.pular();
        let b = self.aditiva()?;
        let mut span = a.span.juntar(b.span);
        let passo = if self.eh_palavra("passo") {
            self.pular();
            let k = self.aditiva()?;
            span = span.juntar(k.span);
            Some(Box::new(k))
        } else {
            None
        };
        Ok(self.expr(
            ExprK::Intervalo {
                inicio: Box::new(a),
                fim: Box::new(b),
                inclusivo,
                passo,
            },
            span,
        ))
    }

    fn aditiva(&mut self) -> R<Expr> {
        self.binaria_esq(
            Self::multiplicativa,
            &[(Tk::Mais, OpBin::Soma), (Tk::Menos, OpBin::Sub)],
        )
    }

    fn multiplicativa(&mut self) -> R<Expr> {
        self.binaria_esq(
            Self::unaria,
            &[
                (Tk::Asterisco, OpBin::Mul),
                (Tk::Barra, OpBin::Div),
                (Tk::BarraInvertida, OpBin::DivInt),
                (Tk::Porcento, OpBin::Resto),
            ],
        )
    }

    fn unaria(&mut self) -> R<Expr> {
        if let Tk::Reservada(p) = self.olhar() {
            let palavra = gandr_diagnosticos::sem_acentos(p);
            if palavra == "tarefa" || palavra == "aguardar" {
                let s = self.pular();
                let e = self.aninhado(Self::unaria)?;
                let span = s.juntar(e.span);
                let tipo = if palavra == "tarefa" {
                    ExprK::Tarefa(Box::new(e))
                } else {
                    ExprK::Aguardar(Box::new(e))
                };
                return Ok(self.expr(tipo, span));
            }
        }
        let op = match self.olhar() {
            Tk::Menos => OpUn::Neg,
            Tk::Mais => OpUn::Pos,
            Tk::Til => OpUn::BitNao,
            Tk::Exclamacao => OpUn::Nao,
            _ => return self.potencia(),
        };
        let s = self.pular();
        let e = self.aninhado(Self::unaria)?;
        let span = s.juntar(e.span);
        Ok(self.expr(ExprK::Unaria(op, Box::new(e)), span))
    }

    fn potencia(&mut self) -> R<Expr> {
        let base = self.posfixa()?;
        if self.veio(&Tk::Potencia) {
            self.pular_quebras();
            let exp = self.aninhado(Self::unaria)?;
            let span = base.span.juntar(exp.span);
            return Ok(self.expr(
                ExprK::Binaria(OpBin::Pot, Box::new(base), Box::new(exp)),
                span,
            ));
        }
        Ok(base)
    }

    fn posfixa(&mut self) -> R<Expr> {
        let salvo_fundo = self.inicio_cadeia();
        let mut e = self.primaria()?;
        // objeto de um `?.` ainda aberto: o resto da cadeia vira o corpo
        let mut seguro: Option<Expr> = None;
        let mut primeira = true;
        loop {
            // o nó feito na volta anterior fica acima de tudo o que já foi lido
            if !std::mem::take(&mut primeira) {
                self.passo_cadeia()?;
            }
            // uma linha que começa com `.` ou `?.` continua a cadeia (estilo fluente)
            if self.tokens[self.pos].tk == Tk::NovaLinha {
                let mut j = self.pos;
                while self.tokens[j].tk == Tk::NovaLinha {
                    j += 1;
                }
                let continua = match &self.tokens[j].tk {
                    Tk::Ponto => true,
                    Tk::Interrogacao => {
                        j + 1 < self.tokens.len() && self.tokens[j + 1].tk == Tk::Ponto
                    }
                    _ => false,
                };
                if continua {
                    self.pos = j;
                }
            }
            if self.eh(&Tk::Interrogacao) && matches!(self.olhar_adiante(1), Tk::Ponto) {
                self.pular();
                if let Some(obj) = seguro.take() {
                    let span = obj.span.juntar(e.span);
                    e = self.expr(
                        ExprK::Seguro {
                            objeto: Box::new(obj),
                            corpo: Box::new(e),
                        },
                        span,
                    );
                }
                let s = e.span;
                seguro = Some(e);
                e = self.expr(ExprK::Alvo, s);
                continue;
            }
            match self.olhar().clone() {
                Tk::AbreParen => {
                    let args = self.argumentos()?;
                    let span = e.span.juntar(self.anterior);
                    e = self.expr(
                        ExprK::Chamada {
                            funcao: Box::new(e),
                            args,
                        },
                        span,
                    );
                }
                Tk::Ponto => {
                    self.pular();
                    let t = self.avancar();
                    let nome = match t.tk {
                        Tk::Nome(n) => n,
                        Tk::Inteiro(i) => {
                            let span = e.span.juntar(t.span);
                            e = self.expr(ExprK::CampoTupla(Box::new(e), i as usize), span);
                            continue;
                        }
                        ref tk if tk.eh_palavra_reservada() => {
                            gandr_diagnosticos::sem_acentos(&crate::nfc::nfc(
                                &self.fonte[(t.span.inicio - self.base) as usize
                                    ..(t.span.fim - self.base) as usize],
                            ))
                        }
                        _ => {
                            self.pos -= 1;
                            self.erro_esperava("o nome de um método depois do ponto");
                            return Err(());
                        }
                    };
                    let span = e.span.juntar(t.span);
                    e = self.expr(
                        ExprK::Membro {
                            objeto: Box::new(e),
                            nome,
                            span_nome: t.span,
                        },
                        span,
                    );
                }
                Tk::AbreColchete => {
                    let abre = self.pular();
                    self.ignora_nl += 1;
                    if self.eh(&Tk::DoisPontos) {
                        e = self.fatia(e, None, abre)?;
                        continue;
                    }
                    let i = self.expressao()?;
                    if self.eh(&Tk::DoisPontos) {
                        e = self.fatia(e, Some(i), abre)?;
                        continue;
                    }
                    self.esperar_fecha(Tk::FechaColchete, abre)?;
                    self.ignora_nl -= 1;
                    let span = e.span.juntar(self.anterior);
                    e = self.expr(ExprK::Indice(Box::new(e), Box::new(i)), span);
                }
                Tk::Exclamacao => {
                    self.pular();
                    let span = e.span.juntar(self.anterior);
                    e = self.expr(ExprK::Desembrulhar(Box::new(e)), span);
                }
                _ => break,
            }
        }
        if let Some(obj) = seguro {
            let span = obj.span.juntar(e.span);
            e = self.expr(
                ExprK::Seguro {
                    objeto: Box::new(obj),
                    corpo: Box::new(e),
                },
                span,
            );
        }
        self.fim_cadeia(salvo_fundo);
        Ok(e)
    }

    /// Resto de `objeto[inicio:fim:passo]`, com o cursor no primeiro `:`.
    fn fatia(&mut self, objeto: Expr, inicio: Option<Expr>, abre: Span) -> R<Expr> {
        self.pular(); // `:`
        let limite = |p: &mut Self| -> R<Option<Box<Expr>>> {
            if p.eh(&Tk::DoisPontos) || p.eh(&Tk::FechaColchete) {
                Ok(None)
            } else {
                Ok(Some(Box::new(p.expressao()?)))
            }
        };
        let fim = limite(self)?;
        let passo = if self.veio(&Tk::DoisPontos) {
            limite(self)?
        } else {
            None
        };
        self.esperar_fecha(Tk::FechaColchete, abre)?;
        self.ignora_nl -= 1;
        let span = objeto.span.juntar(self.anterior);
        Ok(self.expr(
            ExprK::Fatia {
                objeto: Box::new(objeto),
                inicio: inicio.map(Box::new),
                fim,
                passo,
            },
            span,
        ))
    }

    /// Resto de uma compreensão, com o cursor no primeiro `para`: as cláusulas
    /// `para cada alvo em iterável` e `se condição` e o fechamento da coleção.
    pub(super) fn compreensao(
        &mut self,
        colecao: TipoColecao,
        elemento: Expr,
        valor: Option<Expr>,
        abre: Span,
    ) -> R<Expr> {
        let mut clausulas = Vec::new();
        loop {
            if self.veio(&Tk::Para) {
                if !self.eh_palavra("cada") {
                    self.erro_esperava("`cada` (numa compreensão: `para cada x em v`)");
                    return Err(());
                }
                self.pular();
                let alvo = self.alvo()?;
                self.esperar(Tk::Em, "`em` depois do nome em `para cada`")?;
                let iteravel = self.expressao()?;
                clausulas.push(Clausula::Para { alvo, iteravel });
            } else if self.veio(&Tk::Se) {
                clausulas.push(Clausula::Se(self.expressao()?));
            } else {
                break;
            }
        }
        let fecha = match colecao {
            TipoColecao::Vetor => Tk::FechaColchete,
            TipoColecao::Dicionario | TipoColecao::Conjunto => Tk::FechaChave,
        };
        self.esperar_fecha(fecha, abre)?;
        self.ignora_nl -= 1;
        let s = self.desde(abre);
        Ok(self.expr(
            ExprK::Compreensao(Box::new(Compreensao {
                colecao,
                elemento,
                valor,
                clausulas,
            })),
            s,
        ))
    }

    /// `...` antes de um argumento: `f(...lista)`. O verificador confere
    /// onde pode aparecer; aqui só guarda a posição.
    pub(crate) fn reticencias_do_argumento(&mut self) -> Option<Span> {
        if self.eh(&Tk::Reticencias) {
            Some(self.pular())
        } else {
            None
        }
    }

    fn argumentos(&mut self) -> R<Vec<Arg>> {
        let lista = self.abrir();
        let abre = self.pular();
        self.ignora_nl += 1;
        let mut args = Vec::new();
        while !self.eh(&Tk::FechaParen) {
            let nome = match (self.olhar().clone(), self.olhar_adiante(1).clone()) {
                (Tk::Nome(n), Tk::DoisPontos) => {
                    let s = self.pular();
                    self.pular();
                    Some((n, s))
                }
                _ => None,
            };
            let espalhar = self.reticencias_do_argumento();
            let valor = self.expressao()?;
            args.push(Arg {
                nome,
                valor,
                espalhar,
            });
            if !self.veio(&Tk::Virgula) {
                break;
            }
        }
        self.esperar_fecha(Tk::FechaParen, abre)?;
        self.ignora_nl -= 1;
        self.fechar(lista, TipoSintaxe::ListaArgumentos);
        Ok(args)
    }

    fn primaria(&mut self) -> R<Expr> {
        let tk = self.olhar().clone();
        let span = self.olhar_span();
        let tipo = match tk {
            Tk::Inteiro(n) => ExprK::Inteiro(n),
            Tk::Real(n) => ExprK::Real(n),
            Tk::Texto(t) => ExprK::Texto(Rc::from(t.as_str())),
            Tk::Caractere(c) => ExprK::Caractere(c),
            Tk::Regex(p, o) => ExprK::Regex {
                padrao: Rc::from(p.as_str()),
                opcoes: Rc::from(o.as_str()),
            },
            Tk::Grande(n) => ExprK::Grande(Rc::from(n.as_str())),
            Tk::Verdadeiro => ExprK::Logico(true),
            Tk::Falso => ExprK::Logico(false),
            Tk::Nulo => ExprK::Nulo,
            Tk::Nome(_) if self.laco_rotulado_como_valor() => return self.laco_expressao(),
            Tk::Nome(ref n) if n == "paralelo" && *self.olhar_adiante(1) == Tk::Para => {
                return self.laco_expressao()
            }
            Tk::TextoInterpolado(partes) => {
                self.pular();
                let mut saida = Vec::new();
                for p in partes {
                    match p {
                        ParteTexto::Literal(t) => saida.push(ParteInterp::Texto(t)),
                        ParteTexto::Codigo {
                            texto,
                            inicio,
                            casas,
                        } => {
                            let e = self.sub_expressao(&texto, inicio)?;
                            saida.push(ParteInterp::Expr { expr: e, casas });
                        }
                    }
                }
                return Ok(self.expr(ExprK::Interpolacao(saida), span));
            }
            Tk::Nome(n) => {
                if *self.olhar_adiante(1) == Tk::SetaDupla {
                    return self.funcao_seta();
                }
                if n == "medir" && *self.olhar_adiante(1) == Tk::AbreChave {
                    return self.medir();
                }
                if n == "tipo" && matches!(self.olhar_adiante(1), Tk::Nome(d) if d == "de") {
                    self.pular();
                    self.pular();
                    let e = self.unaria()?;
                    let span = span.juntar(e.span);
                    return Ok(self.expr(ExprK::TipoDe(Box::new(e)), span));
                }
                ExprK::Nome(self.qualificar(n))
            }
            Tk::AbreParen => {
                let (fecha, _) = self.achar_fecha_paren(self.pos);
                if self.tokens.get(fecha + 1).map(|t| &t.tk) == Some(&Tk::SetaDupla)
                    || (self.tokens.get(fecha + 1).map(|t| &t.tk) == Some(&Tk::DoisPontos)
                        && self.parece_seta_tipada(fecha))
                {
                    return self.funcao_seta();
                }
                let abre = self.pular();
                self.ignora_nl += 1;
                if self.eh(&Tk::FechaParen) {
                    self.pular();
                    self.ignora_nl -= 1;
                    self.diags.push(
                        Diagnostico::erro("E1003", "parênteses vazios")
                            .em(self.desde(abre), "faltou uma expressão")
                            .explicando("tuplas vazias não existem; uma tupla de um elemento se escreve (x,)"),
                    );
                    return Err(());
                }
                let primeiro = self.expressao()?;
                let primeiro = self.igual_na_condicao(primeiro)?;
                let r = if self.eh(&Tk::Virgula) {
                    let mut itens = vec![primeiro];
                    while self.veio(&Tk::Virgula) {
                        if self.eh(&Tk::FechaParen) {
                            break;
                        }
                        itens.push(self.expressao()?);
                    }
                    self.esperar_fecha(Tk::FechaParen, abre)?;
                    let s = self.desde(abre);
                    self.expr(ExprK::Tupla(itens), s)
                } else {
                    self.esperar_fecha(Tk::FechaParen, abre)?;
                    let mut e = primeiro;
                    e.span = self.desde(abre);
                    self.marcar(TipoSintaxe::ExprParenteses, e.span);
                    e
                };
                self.ignora_nl -= 1;
                return Ok(r);
            }
            Tk::AbreColchete => {
                let abre = self.pular();
                self.ignora_nl += 1;
                let mut itens = Vec::new();
                while !self.eh(&Tk::FechaColchete) {
                    itens.push(self.expressao()?);
                    if itens.len() == 1 && self.eh(&Tk::Para) {
                        let elemento = itens.pop().unwrap();
                        return self.compreensao(TipoColecao::Vetor, elemento, None, abre);
                    }
                    if !self.veio(&Tk::Virgula) {
                        break;
                    }
                }
                self.esperar_fecha(Tk::FechaColchete, abre)?;
                self.ignora_nl -= 1;
                let s = self.desde(abre);
                return Ok(self.expr(ExprK::Vetor(itens), s));
            }
            Tk::AbreChave => {
                let abre = self.pular();
                self.ignora_nl += 1;
                let mut pares = Vec::new();
                if self.veio(&Tk::DoisPontos) {
                    // {:} é o dicionário vazio
                } else {
                    while !self.eh(&Tk::FechaChave) {
                        let k = self.expressao()?;
                        self.esperar(Tk::DoisPontos, "`:` entre a chave e o valor")?;
                        let v = self.expressao()?;
                        if pares.is_empty() && self.eh(&Tk::Para) {
                            return self.compreensao(TipoColecao::Dicionario, k, Some(v), abre);
                        }
                        pares.push((k, v));
                        if !self.veio(&Tk::Virgula) {
                            break;
                        }
                    }
                }
                self.esperar_fecha(Tk::FechaChave, abre)?;
                self.ignora_nl -= 1;
                let s = self.desde(abre);
                return Ok(self.expr(ExprK::Dicionario(pares), s));
            }
            Tk::Funcao => {
                if matches!(self.olhar_adiante(1), Tk::Nome(_)) {
                    self.erro_esperava("`(` (funções dentro de expressões não têm nome)");
                    return Err(());
                }
                let salvo = self.ignora_nl;
                let f = self.funcao(false);
                self.ignora_nl = salvo;
                let f = f?;
                let s = f.span;
                return Ok(self.expr(ExprK::Lambda(Rc::new(f)), s));
            }
            Tk::Se => return self.se_expressao(),
            Tk::Para | Tk::Enquanto | Tk::Fazer | Tk::Repita => return self.laco_expressao(),
            Tk::Cerquilha => return self.conjunto(),
            Tk::Reservada(ref p) if poo::reservada(&tk).as_deref() == Some("isto") => {
                let _ = p;
                ExprK::Nome("isto".into())
            }
            Tk::Reservada(_) if poo::reservada(&tk).as_deref() == Some("super") => {
                return self.super_();
            }
            Tk::Reservada(_) if poo::reservada(&tk).as_deref() == Some("novo") => {
                return self.novo();
            }
            Tk::Reservada(_) if poo::reservada(&tk).as_deref() == Some("importar") => {
                return self.importar_dinamico();
            }
            Tk::E | Tk::Ou if self.operadores_como_nome.contains(&tk) => {
                ExprK::Nome(tk.simbolo().to_string())
            }
            Tk::Reservada(p) => {
                let n = gandr_diagnosticos::sem_acentos(&p);
                if matches!(
                    n.as_str(),
                    "classe" | "interface" | "registro" | "enumeracao"
                ) {
                    self.diags.push(
                        Diagnostico::erro("E1003", format!("`{p}` não é um valor"))
                            .em(span, "aqui era esperado um valor")
                            .explicando("declarações de classe ficam no topo do arquivo, fora de expressões"),
                    );
                } else {
                    self.diags.push(
                        Diagnostico::erro("E1008", format!("`{p}` ainda não está implementado"))
                            .em(span, "recurso ainda não disponível")
                            .explicando(format!(
                                "`{p}` faz parte da especificação do Gandr e chega na {}",
                                fase_da_reservada(&p)
                            )),
                    );
                }
                return Err(());
            }
            Tk::Atribui => {
                self.diags.push(
                    Diagnostico::erro("E1005", "atribuição não é expressão")
                        .em(span, "aqui era esperado um valor")
                        .sugerindo("para comparar use =="),
                );
                return Err(());
            }
            _ => {
                let achado = self.descrever(self.pos);
                let mut d = Diagnostico::erro(
                    "E1003",
                    format!("esperava uma expressão, mas encontrei {achado}"),
                )
                .em(span, "esperava um valor aqui");
                if let Some(nota) = operador_logico(&self.tokens[self.pos].tk) {
                    d = d.com_nota(nota);
                }
                self.diags.push(d);
                return Err(());
            }
        };
        self.pular();
        Ok(self.expr(tipo, span))
    }

    /// `(x: inteiro): inteiro => ...`: depois do `)` vem `:` tipo e `=>`.
    fn parece_seta_tipada(&self, fecha: usize) -> bool {
        let mut i = fecha + 2;
        let mut nivel = 0;
        while i < self.tokens.len() {
            match self.tokens[i].tk {
                Tk::SetaDupla if nivel == 0 => return true,
                Tk::AbreParen | Tk::Menor | Tk::AbreColchete => nivel += 1,
                Tk::FechaParen | Tk::Maior | Tk::FechaColchete => nivel -= 1,
                Tk::Nome(_) | Tk::Interrogacao | Tk::Virgula | Tk::Funcao | Tk::DoisPontos => {}
                _ => return false,
            }
            i += 1;
        }
        false
    }

    /// Analisa o código de uma interpolação `${...}`.
    fn sub_expressao(&mut self, texto: &str, inicio: u32) -> R<Expr> {
        let (mut tokens, mut diags) = tokenizar(texto, inicio);
        self.canon.aplicar(&mut tokens);
        self.diags.append(&mut diags);
        let tokens_salvos = std::mem::replace(&mut self.tokens, tokens);
        let pos_salva = self.pos;
        let nl_salvo = self.ignora_nl;
        let seta_salva = self.seta_e_atribuicao;
        let anterior_salvo = self.anterior;
        self.pos = 0;
        self.ignora_nl = 1;
        self.seta_e_atribuicao = false;
        let r = self.expressao();
        let sobra = r.is_ok() && !matches!(self.olhar(), Tk::Fim);
        if sobra {
            let s = self.olhar_span();
            self.diags.push(
                Diagnostico::erro("E0007", "sobrou código na interpolação")
                    .em(s, "a interpolação deve conter uma única expressão"),
            );
        }
        self.tokens = tokens_salvos;
        self.pos = pos_salva;
        self.ignora_nl = nl_salvo;
        self.seta_e_atribuicao = seta_salva;
        self.anterior = anterior_salvo;
        if sobra {
            Err(())
        } else {
            r
        }
    }
}

/// Acha os comentários de documentação (`///` e `/** */`) e a linha que cada
/// um documenta (pulando as linhas de decoradores).
/// Sugestão para um fecho que faltou (`até` precisa da condição).
fn acrescente(fecho: &Tk, onde: &str) -> String {
    if *fecho == Tk::Ate {
        format!("acrescente `ate` com a condição de parada {onde}")
    } else {
        format!("acrescente `{}` {onde}", fecho.simbolo())
    }
}

/// As palavras que fecham um bloco no estilo do VisuAlg (`senão` e `até` também
/// fecham: o bloco de `então` e o de `repita`).
/// `e` e `ou` não servem de nome: quem vem do Java escreve `pegue (e)`.
fn operador_logico(tk: &Tk) -> Option<&'static str> {
    match tk {
        Tk::E => Some("`e` é o operador lógico (`x > 0 e x < 10`) e não pode ser usado como nome"),
        Tk::Ou => {
            Some("`ou` é o operador lógico (`x < 0 ou x > 10`) e não pode ser usado como nome")
        }
        _ => None,
    }
}

fn eh_fecho_de_palavra(tk: &Tk) -> bool {
    matches!(
        tk,
        Tk::FimPara | Tk::FimEnquanto | Tk::FimSe | Tk::FimEscolha | Tk::Senao | Tk::Ate
    )
}

fn documentacao(fonte: &str, base: u32) -> Vec<Documentacao> {
    let mut linhas: Vec<(usize, &str)> = Vec::new();
    let mut pos = 0;
    for l in fonte.split('\n') {
        linhas.push((pos, l));
        pos += l.len() + 1;
    }
    let mut docs = Vec::new();
    let mut i = 0;
    while i < linhas.len() {
        let t = linhas[i].1.trim();
        let mut texto: Vec<String> = Vec::new();
        if t.starts_with("///") && !t.starts_with("////") {
            while i < linhas.len() {
                let t = linhas[i].1.trim();
                if !(t.starts_with("///") && !t.starts_with("////")) {
                    break;
                }
                let r = &t[3..];
                texto.push(r.strip_prefix(' ').unwrap_or(r).trim_end().to_string());
                i += 1;
            }
        } else if t.starts_with("/**") && !t.starts_with("/***") {
            let mut primeira = true;
            while i < linhas.len() {
                let mut t = linhas[i].1.trim();
                if primeira {
                    t = &t[3..];
                    primeira = false;
                }
                let fim = t.find("*/");
                let parte = match fim {
                    Some(f) => &t[..f],
                    None => t,
                };
                let parte = parte
                    .trim()
                    .strip_prefix('*')
                    .unwrap_or(parte.trim())
                    .trim();
                if !parte.is_empty() || !texto.is_empty() {
                    texto.push(parte.to_string());
                }
                i += 1;
                if fim.is_some() {
                    break;
                }
            }
            while texto.last().is_some_and(|l| l.is_empty()) {
                texto.pop();
            }
        } else {
            i += 1;
            continue;
        }
        // a declaração documentada: a próxima linha, depois dos decoradores
        let inicio = match linhas.get(i) {
            Some((p, l)) if !l.trim().is_empty() && !l.trim().starts_with("//") => *p,
            _ => continue,
        };
        while linhas
            .get(i)
            .is_some_and(|(_, l)| l.trim().starts_with('@'))
        {
            i += 1;
        }
        let Some((p, l)) = linhas.get(i) else {
            continue;
        };
        docs.push(Documentacao {
            inicio: base + inicio as u32,
            fim: base + (p + l.len()) as u32 + 1,
            texto: texto.join("\n").trim().to_string(),
        });
    }
    docs
}

#[cfg(test)]
mod testes {
    use super::*;

    fn ok(fonte: &str) -> Programa {
        let r = analisar(fonte);
        assert!(r.diagnosticos.is_empty(), "{:#?}", r.diagnosticos);
        r.programa
    }

    fn codigos(fonte: &str) -> Vec<&'static str> {
        analisar(fonte)
            .diagnosticos
            .iter()
            .map(|d| d.codigo)
            .collect()
    }

    #[test]
    fn classes_aninhadas_estaticas_e_acessores() {
        let p = ok("estático classe Util { }\n\
                    classe Fila {\n\
                        privado classe No { valor: inteiro = 0; }\n\
                        público enumeração Cor { A, B }\n\
                        saldo: real { obter; privado definir; } = 0.0;\n\
                        nome: texto { obter; }\n\
                    }");
        let classes: Vec<&Classe> = p
            .instrucoes
            .iter()
            .filter_map(|i| match &i.tipo {
                InstrK::Classe(c) => Some(&**c),
                _ => None,
            })
            .collect();
        let nomes: Vec<&str> = classes.iter().map(|c| c.nome.nome.as_str()).collect();
        assert_eq!(nomes, ["Util", "Fila", "Fila.No", "Fila.Cor"]);
        assert!(classes[0].estatica && !classes[1].estatica);
        assert_eq!(classes[2].externa.as_deref(), Some("Fila"));
        assert_eq!(classes[2].nome_curto(), "No");
        assert_eq!(classes[2].visibilidade, Visibilidade::Privado);
        let fila = classes[1];
        let saldo = fila.membros.iter().find(|m| m.nome() == "saldo").unwrap();
        assert_eq!(
            saldo.acessores.as_ref().unwrap().definir,
            Some(Visibilidade::Privado)
        );
        let nome = fila.membros.iter().find(|m| m.nome() == "nome").unwrap();
        assert_eq!(nome.acessores.as_ref().unwrap().definir, None);
        // `estático` só em classe, e sem abstrata nem final
        assert_eq!(codigos("estático enumeração Cor { A }"), ["E1010"]);
        assert_eq!(codigos("estático registro P { x: real; }"), ["E1010"]);
        assert_eq!(codigos("estático classe abstrata U { }"), ["E1010"]);
        assert_eq!(codigos("estático classe final U { }"), ["E1010"]);
        // o bloco de acessores: `obter` primeiro, um `definir`, não mais aberto
        assert_eq!(
            codigos("classe C { x: real { definir; obter; } = 0.0; }"),
            ["E1010"]
        );
        assert_eq!(
            codigos("classe C { x: real { obter; definir; definir; } = 0.0; }"),
            ["E1010"]
        );
        assert_eq!(
            codigos("classe C { privado x: real { obter; protegido definir; } = 0.0; }"),
            ["E1010"]
        );
    }

    #[test]
    fn pegue_com_filtro_quando() {
        let p = ok("tente { x(); } pegue (erro: ErroDeValor) quando erro.mensagem == \"a\" { } pegue quando verdadeiro { }");
        match &p.instrucoes[0].tipo {
            InstrK::Tente { pegues, .. } => {
                assert!(pegues[0].decl.is_some() && pegues[0].filtro.is_some());
                assert!(pegues[1].decl.is_none() && pegues[1].filtro.is_some());
            }
            outro => panic!("{outro:?}"),
        }
        // `quando` segue livre como nome fora do `pegue`
        ok("var quando = 3; escreva(quando);");
        // o filtro é condição: `=` ali é engano de `==`
        assert!(!codigos("tente { } pegue quando x = 1 { }").is_empty());
    }

    #[test]
    fn argumentos_espalhados() {
        let p = ok("f(1, ...v, fim: 2); novo C(...[1]);");
        match &p.instrucoes[0].tipo {
            InstrK::Expr(Expr {
                tipo: ExprK::Chamada { args, .. },
                ..
            }) => {
                let marcas: Vec<bool> = args.iter().map(|a| a.espalhar.is_some()).collect();
                assert_eq!(marcas, [false, true, false]);
                // o trecho das reticências fica guardado para as mensagens
                let r = args[1].espalhar.unwrap();
                assert_eq!(r.fim - r.inicio, 3);
            }
            outro => panic!("{outro:?}"),
        }
        match &p.instrucoes[1].tipo {
            InstrK::Expr(Expr {
                tipo: ExprK::Novo { args, .. },
                ..
            }) => assert!(args[0].espalhar.is_some()),
            outro => panic!("{outro:?}"),
        }
        // `...` sozinho, sem o valor, é erro de sintaxe
        assert!(!codigos("f(...);").is_empty());
    }

    #[test]
    fn precedencia_potencia_e_negativo() {
        let p = ok("var x = -2 ** 2;");
        match &p.instrucoes[0].tipo {
            InstrK::Var { valor: Some(e), .. } => match &e.tipo {
                ExprK::Unaria(OpUn::Neg, dentro) => {
                    assert!(matches!(dentro.tipo, ExprK::Binaria(OpBin::Pot, ..)))
                }
                outro => panic!("{outro:?}"),
            },
            _ => panic!(),
        }
    }

    #[test]
    fn comparacao_encadeada() {
        let p = ok("escreva(0 <= i < n);");
        match &p.instrucoes[0].tipo {
            InstrK::Expr(Expr {
                tipo: ExprK::Chamada { args, .. },
                ..
            }) => {
                assert!(matches!(&args[0].valor.tipo, ExprK::Comparacao(_, c) if c.len() == 2));
            }
            _ => panic!(),
        }
    }

    #[test]
    fn instrucoes_de_controle() {
        ok("se x > 1 {\n escreva(1);\n} senão se x < 0 {\n} senão {\n}\n\
            enquanto i < 10 { i += 1; }\n\
            fazer { i--; } enquanto i > 0;\n\
            repita { i++; } até i == 3;\n\
            para i de 10 até 1 passo -1 { }\n\
            para cada x em v { }\n\
            para cada (k, v) em d { }\n\
            para (var j = 0; j < 3; j++) { }\n\
            escolha x {\n caso 1, 2: escreva(\"a\");\n caso 3..=5:\n  escreva(\"b\");\n padrão: escreva(\"c\");\n}");
    }

    #[test]
    fn funcoes_e_lambdas() {
        ok("função f(a: inteiro, b = 2): inteiro {\n retorna a + b;\n}\n\
            var g = (x) => x * 2;\n var h = x => x + 1;\n var k = função(x: real): real { retorna x; };\n\
            var t = (x: inteiro): inteiro => x;");
    }

    #[test]
    fn seta_dentro_de_condicao_e_menor_menos() {
        let p = ok("x <- 3;\nse x<-1 { }");
        assert!(matches!(p.instrucoes[0].tipo, InstrK::Atribuicao { .. }));
    }

    #[test]
    fn continuacao_de_linha() {
        ok("var x = 1 +\n 2;\nvar v = [\n 1,\n 2,\n];\nvar d = {\n \"a\": 1\n};\nescreva(\n x\n);");
    }

    #[test]
    fn recupera_e_mostra_varios_erros() {
        let c = codigos("var = 3\nescreva(\nvar y = 2 +\nse x = 1 { }\n");
        assert!(c.len() >= 2, "{c:?}");
    }

    #[test]
    fn atribuicao_em_condicao() {
        assert_eq!(codigos("se x = 3 { }"), vec!["E1005"]);
    }

    #[test]
    fn retorna_fora_de_funcao() {
        assert_eq!(codigos("retorna 1;"), vec!["E1006"]);
        assert_eq!(codigos("sustar;"), vec!["E1006"]);
    }

    #[test]
    fn aninhamento_demais_da_erro_sem_estourar_a_pilha() {
        // pilha grande: sem otimizações cada nível da análise ocupa bastante
        std::thread::Builder::new()
            .stack_size(256 * 1024 * 1024)
            .spawn(|| {
                let fundo = format!("x = {}1{};", "(".repeat(5000), ")".repeat(5000));
                assert_eq!(codigos(&fundo), vec!["E1020"]);
                let soma = format!("x = {};", vec!["1"; 5000].join(" + "));
                assert_eq!(codigos(&soma), vec!["E1020"]);
                let menos = format!("x = {}1;", "- ".repeat(5000));
                assert_eq!(codigos(&menos), vec!["E1020"]);
                let ok = format!("x = {}1{};", "(".repeat(100), ")".repeat(100));
                assert!(codigos(&ok).is_empty());
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn reservadas_futuras() {
        assert_eq!(codigos("x = assincrona"), vec!["E1008"]);
        assert_eq!(codigos("produzir 1;"), vec!["E1006"]);
        assert!(codigos("função f(): Iterável<inteiro> { produzir 1; }").is_empty());
        assert!(codigos("var t = tarefa f(1);\nvar r = aguardar t;").is_empty());
        assert!(codigos("paralelo para cada x em v { escreva(x); }").is_empty());
        assert!(codigos("var x = rot: paralelo para cada y em v { sustar y; };").is_empty());
        assert_eq!(codigos("paralelo para i de 1 até 3 { }"), vec!["E1001"]);
        assert!(codigos("classe Conta { }").is_empty());
    }

    #[test]
    fn interpolacao_com_erro_aponta_dentro() {
        let r = analisar("escreva(\"a ${1 +} b\")");
        assert_eq!(r.diagnosticos[0].codigo, "E1003");
        let s = r.diagnosticos[0].span_principal().unwrap();
        assert_eq!(s.inicio, 16);
    }

    #[test]
    fn diretiva_de_nivel() {
        let p = ok("#nível algoritmos1\nescreva(1);");
        assert_eq!(p.nivel.unwrap().0, Nivel::Algoritmos1);
    }
}
