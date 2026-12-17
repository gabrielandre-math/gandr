//! Verificação ligada a módulos: a declaração `módulo nome` e a reexportação
//! (`exportar { x } de m`, `exportar { x como y }`) e a importação dinâmica
//! (`importar("nome")`).

use super::*;
use crate::nativas::MODULOS_PADRAO;

impl<'c> Verificador<'c> {
    /// `módulo nome`: o nome declarado precisa ser o do arquivo.
    pub(super) fn instr_modulo(&mut self, d: &Decl) {
        let chave = self.ctx.modulo_atual.clone();
        if chave.is_empty() {
            return;
        }
        let arquivo = chave
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or(&chave)
            .trim_end_matches(".gandr")
            .to_string();
        if sem_acentos(&arquivo).to_lowercase() != sem_acentos(&d.nome).to_lowercase() {
            let e = Diagnostico::erro(
                "E2039",
                format!(
                    "o arquivo declara `modulo {}`, mas se chama `{arquivo}`",
                    d.nome
                ),
            )
            .em(d.span, "nome diferente do arquivo")
            .explicando("o nome de um módulo é o nome do arquivo, sem o `.gandr`; quem importa usa esse nome")
            .sugerindo(format!("escreva `modulo {arquivo}` ou renomeie o arquivo"));
            self.erro(e);
        }
    }

    /// `exportar { a, b como c } de m` passa adiante nomes exportados por `m`;
    /// sem `de`, exporta nomes já declarados neste arquivo.
    pub(super) fn reexportar(&mut self, imp: &Importacao) {
        let FormaImportacao::Nomes(nomes) = &imp.forma else {
            return;
        };
        if imp.modulo.is_empty() {
            for (n, s, d) in nomes {
                match self.ctx.por_nome.get(n.as_str()).copied() {
                    Some(g) if self.procurar(n).is_some() => {
                        self.globais_usadas.insert(g);
                        self.a.exportados.push((d.nome.clone(), g));
                    }
                    _ => {
                        let e = Diagnostico::erro(
                            "E2039",
                            format!("`{n}` não foi declarado neste arquivo"),
                        )
                        .em(*s, "nome desconhecido")
                        .explicando("`exportar { ... }` sem `de` exporta funções, variáveis e classes declaradas antes, no topo do arquivo")
                        .sugerindo(format!("declare `{n}` antes desta linha, ou escreva `exportar` na própria declaração"));
                        self.erro(e);
                    }
                }
            }
            return;
        }
        let padrao = MODULOS_PADRAO
            .iter()
            .any(|m| sem_acentos(m) == sem_acentos(&imp.modulo));
        if padrao && !imp.caminho {
            let e = Diagnostico::erro(
                "E2039",
                format!("os nomes de `{}` não podem ser reexportados", imp.modulo),
            )
            .em(imp.span_modulo, "módulo da biblioteca padrão")
            .explicando("a biblioteca padrão está disponível em todo arquivo; só módulos do usuário são reexportados")
            .sugerindo(format!("importe direto de `{}` onde for usar", imp.modulo));
            self.erro(e);
            return;
        }
        self.exigir_nivel(Nivel::Algoritmos2, imp.span_modulo, "o uso de módulos");
        let Some(chave) = self.ctx.resolucao.get(&imp.modulo).cloned() else {
            return;
        };
        let exportados = self.ctx.modulos.get(&chave).cloned().unwrap_or_default();
        for (n, s, d) in nomes {
            match achar_exportado(&exportados, n) {
                Some(&(_, g)) => {
                    self.globais_usadas.insert(g);
                    self.a.exportados.push((d.nome.clone(), g));
                }
                None => {
                    let opcoes: Vec<&str> = exportados.iter().map(|(e, _)| e.as_str()).collect();
                    let mut e =
                        Diagnostico::erro("E2039", format!("`{}` não exporta `{n}`", imp.modulo))
                            .em(*s, "nome não exportado");
                    if let Some(x) = mais_parecido(n, opcoes.iter().copied()) {
                        e = e.sugerindo(format!("você quis dizer `{x}`?"));
                    } else if !opcoes.is_empty() {
                        e = e.com_nota(format!("o módulo exporta: {}", opcoes.join(", ")));
                    }
                    self.erro(e);
                }
            }
        }
    }
}

impl Verificador<'_> {
    /// `importar("nome")`: o módulo é achado e verificado antes da execução
    /// (por isso o nome vem escrito entre aspas), mas o código do topo dele só
    /// roda quando a expressão é avaliada. O valor é um objeto com os nomes
    /// exportados, de tipo `qualquer`.
    pub(super) fn importar_dinamico(&mut self, e: &Expr, arg: &Expr) -> Tipo {
        self.exigir_nivel(Nivel::Completo, e.span, "a importação dinâmica");
        let ExprK::Texto(nome) = &arg.tipo else {
            self.valor(arg, Some(&Tipo::Texto));
            let d = Diagnostico::erro(
                "E2039",
                "o nome do módulo em `importar(...)` precisa vir escrito entre aspas",
            )
            .em(arg.span, "nome calculado na execução")
            .explicando("o módulo é procurado e verificado antes de o programa rodar; para isso o nome precisa estar no código")
            .sugerindo("escreva o nome direto, como `importar(\"geometria\")`, e escolha entre módulos com `se` ou `escolha`");
            self.erro(d);
            return Tipo::Qualquer;
        };
        self.a.tipos.insert(arg.id, Tipo::Texto);
        let padrao = MODULOS_PADRAO
            .iter()
            .any(|m| sem_acentos(m) == sem_acentos(nome));
        if padrao {
            let d = Diagnostico::erro(
                "E2039",
                format!("`{nome}` é da biblioteca padrão e não se importa com `importar(...)`"),
            )
            .em(arg.span, "módulo da biblioteca padrão")
            .explicando("a importação dinâmica carrega arquivos do projeto; a biblioteca padrão já está sempre disponível")
            .sugerindo(format!("escreva `importar {nome}` no topo do arquivo"));
            self.erro(d);
            return Tipo::Qualquer;
        }
        match self.ctx.resolucao.get(&**nome).cloned() {
            Some(chave) => {
                if let Some(exp) = self.ctx.modulos.get(&chave) {
                    let gs: Vec<u32> = exp.iter().map(|(_, g)| *g).collect();
                    self.globais_usadas.extend(gs);
                }
                self.a.importacoes_dinamicas.insert(e.id, chave);
            }
            None => {
                let d = Diagnostico::erro("E2039", format!("módulo `{nome}` não encontrado"))
                    .em(arg.span, "arquivo não encontrado")
                    .explicando("a importação dinâmica procura o arquivo `.gandr` na pasta do arquivo que importa")
                    .sugerindo("confira o nome do arquivo; o caminho é relativo à pasta deste arquivo");
                self.erro(d);
            }
        }
        Tipo::Qualquer
    }

    /// Algum módulo do projeto exporta este nome? (o valor de `importar("nome")`
    /// é `qualquer`, e `m.funcao()` é resolvido pelo nome na execução)
    pub(super) fn exportado_por_modulo(&self, nome: &str) -> bool {
        self.ctx
            .modulos
            .values()
            .any(|e| e.iter().any(|(n, _)| n == nome))
    }
}

/// O nome exportado `n`, pela grafia exata ou, se não houver, sem olhar os acentos.
pub(super) fn achar_exportado<'a>(
    exportados: &'a [(String, u32)],
    n: &str,
) -> Option<&'a (String, u32)> {
    exportados.iter().find(|(e, _)| e == n).or_else(|| {
        let alvo = gandr_diagnosticos::sem_acentos(n);
        exportados
            .iter()
            .find(|(e, _)| gandr_diagnosticos::sem_acentos(e) == alvo)
    })
}
