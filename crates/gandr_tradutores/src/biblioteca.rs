//! Funções e métodos da biblioteca do Gandr que os módulos de apoio
//! (`gandr_apoio.py` e `gandr_apoio.js`) implementam com o mesmo nome e o
//! mesmo comportamento. O que não está aqui gera o diagnóstico E4002.

/// Funções nativas (nome canônico, com o espaço de nomes) e métodos dos tipos
/// da biblioteca (`receptor.nome`).
pub static IMPLEMENTADAS: &[&str] = &[
    // entrada e saída
    "escreva",
    "leia",
    "leia.inteiro",
    "leia.real",
    "leia.inteiros",
    "leia.reais",
    // conversões
    "texto",
    "inteiro",
    "inteiro.de",
    "inteiro.máximo",
    "inteiro.mínimo",
    "real",
    "real.de",
    "caractere",
    "lógico",
    "longo",
    "número",
    "inteiroGrande",
    "formatar",
    // números
    "máximo",
    "mínimo",
    "somar",
    "absoluto",
    "arredondar",
    "raiz",
    "potência",
    // coleções
    "tamanho",
    "vetor",
    "intervalo",
    "conjunto",
    "tupla",
    "dicionário",
    "ordenado",
    "ordenar",
    "mapear",
    "filtrar",
    "filtrarPor",
    "reduzir",
    "algum",
    "todos",
    "todosEmCondição",
    "enumerar",
    "zipar",
    "clonar",
    "mesmo",
    "encontrar",
    "primeiroEmCondição",
    "encontrarÍndice",
    "encontrarÚltimo",
    "encontrarÚltimoÍndice",
    "paraCada",
    "inverter",
    "incluído",
    "regex",
    // aleatório
    "aleatório.inteiro",
    "aleatório.real",
    "aleatório.escolher",
    "aleatório.semente",
    "aleatório.embaralhar",
    "aleatório.amostra",
    "aleatórioEntre",
    // matemática
    "matemática.pi",
    "matemática.e",
    "matemática.infinito",
    "matemática.raiz",
    "matemática.potência",
    "matemática.seno",
    "matemática.cosseno",
    "matemática.tangente",
    "matemática.arcoSeno",
    "matemática.arcoCosseno",
    "matemática.arcoTangente",
    "matemática.arcoTangente2",
    "matemática.log",
    "matemática.log10",
    "matemática.log2",
    "matemática.exp",
    "matemática.piso",
    "matemática.teto",
    "matemática.arredondar",
    "matemática.absoluto",
    "matemática.radianos",
    "matemática.graus",
    "matemática.mdc",
    "matemática.mmc",
    "matemática.fatorial",
    "matemática.combinação",
    "matemática.arranjo",
    "matemática.permutação",
    "matemática.combinações",
    "matemática.permutações",
    "matemática.fibonacci",
    "matemática.éPrimo",
    "matemática.primos",
    "matemática.bhaskara",
    "matemática.hipotenusa",
    // tempo e sistema
    "tempo.agora",
    "tempo.milissegundos",
    "tempo.dormir",
    "sistema.argumentos",
    "sistema.sair",
    "sistema.plataforma",
    "sistema.escreverErro",
    // métodos de texto
    "texto.tamanho",
    "texto.vazio",
    "texto.maiúsculo",
    "texto.minúsculo",
    "texto.tudoMaiúsculo",
    "texto.tudoMinúsculo",
    "texto.aparar",
    "texto.apararInício",
    "texto.apararFim",
    "texto.dividir",
    "texto.inclui",
    "texto.contém",
    "texto.começaCom",
    "texto.terminaCom",
    "texto.substituir",
    "texto.substituirTodos",
    "texto.fatiar",
    "texto.subtexto",
    "texto.caracteres",
    "texto.grafemas",
    "texto.repetir",
    "texto.inverter",
    "texto.encontrar",
    "texto.encontrarÚltimo",
    "texto.contar",
    "texto.linhas",
    "texto.éNúmero",
    "texto.semAcentos",
    "texto.comparar",
    "texto.concatenar",
    "texto.partição",
    "texto.centralizar",
    "texto.preencherEsquerda",
    "texto.preencherDireita",
    "texto.éLetra",
    "texto.éDígito",
    "texto.éEspaço",
    // métodos de caractere
    "caractere.éLetra",
    "caractere.éDígito",
    "caractere.éEspaço",
    "caractere.maiúsculo",
    "caractere.minúsculo",
    "caractere.código",
    "caractere.comparar",
    // métodos de números
    "inteiro.comparar",
    "inteiro.éPar",
    "inteiro.éÍmpar",
    "inteiro.éPrimo",
    "inteiro.absoluto",
    "inteiro.paraBinário",
    "inteiro.paraHexadecimal",
    "inteiro.formatar",
    "inteiro.raiz",
    "inteiro.potência",
    "inteiro.mdc",
    "inteiro.mmc",
    "inteiro.limitar",
    "real.comparar",
    "real.arredondar",
    "real.arredondarParaBaixo",
    "real.arredondarParaCima",
    "real.truncar",
    "real.absoluto",
    "real.formatar",
    "real.raiz",
    "real.potência",
    "real.éFinito",
    "real.éNaN",
    "real.limitar",
    // métodos de vetor
    "vetor.tamanho",
    "vetor.vazio",
    "vetor.adicionar",
    "vetor.empilhar",
    "vetor.inserir",
    "vetor.remover",
    "vetor.removerÚltimo",
    "vetor.removerPrimeiro",
    "vetor.inclui",
    "vetor.contém",
    "vetor.índice",
    "vetor.contar",
    "vetor.inverter",
    "vetor.ordenar",
    "vetor.ordenarPor",
    "vetor.juntar",
    "vetor.primeiro",
    "vetor.último",
    "vetor.copiar",
    "vetor.limpar",
    "vetor.fatiar",
    "vetor.mapear",
    "vetor.filtrar",
    "vetor.filtrarPor",
    "vetor.reduzir",
    "vetor.somar",
    "vetor.máximo",
    "vetor.mínimo",
    "vetor.média",
    "vetor.enumerar",
    "vetor.algum",
    "vetor.todos",
    "vetor.trocar",
    "vetor.concatenar",
    "vetor.paraTupla",
    "vetor.embaralhar",
    "vetor.buscaBinária",
    "vetor.únicos",
    "vetor.agrupar",
    "vetor.janelas",
    "vetor.pedaços",
    "vetor.zipar",
    "vetor.encontrar",
    "vetor.encontrarÍndice",
    "vetor.encontrarÚltimo",
    "vetor.encontrarÚltimoÍndice",
    "vetor.paraCada",
    // métodos de dicionário
    "dicionário.tamanho",
    "dicionário.vazio",
    "dicionário.chaves",
    "dicionário.valores",
    "dicionário.itens",
    "dicionário.contém",
    "dicionário.obter",
    "dicionário.remover",
    "dicionário.limpar",
    "dicionário.mesclar",
    "dicionário.concatenar",
    "dicionário.definirSeAusente",
    "dicionário.contar",
    // tuplas, intervalos e conjuntos
    "tupla.tamanho",
    "tupla.paraVetor",
    "tupla.paraTexto",
    "intervalo.paraVetor",
    "intervalo.tamanho",
    "conjunto.tamanho",
    "conjunto.vazio",
    "conjunto.adicionar",
    "conjunto.remover",
    "conjunto.contém",
    "conjunto.união",
    "conjunto.interseção",
    "conjunto.diferença",
    "conjunto.diferençaSimétrica",
    "conjunto.éSubconjunto",
    "conjunto.paraVetor",
    "conjunto.limpar",
];

/// O apoio tem esta função ou este método?
pub fn implementada(nome: &str) -> bool {
    IMPLEMENTADAS.contains(&nome)
}

/// Nome da função de apoio que faz o método `receptor.nome`: `texto_maiúsculo`.
pub fn funcao_metodo(chave: &str) -> String {
    chave.replacen('.', "_", 1)
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Cada nome da lista existe nos dois módulos de apoio.
    #[test]
    fn apoio_tem_tudo() {
        let py = crate::python::APOIO;
        let js = crate::javascript::APOIO;
        for nome in IMPLEMENTADAS {
            let espaco_de_nomes = match nome.split_once('.') {
                Some((espaco, membro)) => {
                    ["leia", "aleatório", "matemática", "tempo", "sistema"].contains(&espaco)
                        || (["inteiro", "real"].contains(&espaco)
                            && ["de", "máximo", "mínimo"].contains(&membro))
                }
                None => false,
            };
            let (py_ok, js_ok) = if espaco_de_nomes {
                let (espaco, membro) = nome.split_once('.').unwrap_or_default();
                (
                    py.contains(&format!("{espaco}.{membro} =")),
                    js.contains(&format!("{espaco}.{membro} ="))
                        || js.contains(&format!("\n  {membro}")),
                )
            } else {
                let f = funcao_metodo(nome);
                (
                    py.contains(&format!("def {f}(")) || py.contains(&format!("\n{f} =")),
                    js.contains(&format!("export function {f}("))
                        || js.contains(&format!("export const {f} =")),
                )
            };
            assert!(py_ok, "{nome} falta em gandr_apoio.py");
            assert!(js_ok, "{nome} falta em gandr_apoio.js");
        }
    }
}
