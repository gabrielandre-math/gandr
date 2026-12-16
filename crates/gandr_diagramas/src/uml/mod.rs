//! UML 2.5: o modelo comum dos 14 diagramas, a saída em JSON (que o editor
//! do Gandr lê e grava), a saída em SVG e os geradores que partem do código.
//!
//! O modelo é o mesmo para todos os diagramas: nós com uma forma (classe,
//! estado, linha de vida, ator...) e ligações com um tipo (herança,
//! transição, mensagem...). Cada nó já vem com posição e tamanho, então o
//! desenho e o editor não precisam dispor nada.
//!
//! Os geradores daqui leem só a árvore sintática. Os que dependem de uma
//! execução (sequência, comunicação, objetos, estados e tempo) ficam em
//! `gandr_cli::uml`, que usa este mesmo modelo.

mod disposicao;
mod estaticos;
mod json;
mod medida;
mod svg;

pub use disposicao::{dispor_camadas, Camadas};
pub use estaticos::{
    atividade, casos_de_uso, classes, componentes, estrutura_composta, implantacao, pacotes,
    perfil, visao_geral, Modulo,
};
pub use medida::{altura_caixa, largura_caixa, largura_texto, ALTURA_LINHA, CABECA_VIDA};
pub use svg::desenhar;

/// Os 14 diagramas da UML 2.5, na ordem da especificação.
pub const TIPOS: [Tipo; 14] = [
    Tipo::Classes,
    Tipo::Objetos,
    Tipo::Pacotes,
    Tipo::Componentes,
    Tipo::EstruturaComposta,
    Tipo::Implantacao,
    Tipo::Perfil,
    Tipo::CasosDeUso,
    Tipo::Atividade,
    Tipo::Estados,
    Tipo::Sequencia,
    Tipo::Comunicacao,
    Tipo::VisaoGeral,
    Tipo::Tempo,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tipo {
    Classes,
    Objetos,
    Pacotes,
    Componentes,
    EstruturaComposta,
    Implantacao,
    Perfil,
    CasosDeUso,
    Atividade,
    Estados,
    Sequencia,
    Comunicacao,
    VisaoGeral,
    Tempo,
}

/// De onde sai um diagrama gerado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origem {
    /// Lido do código, sem rodar.
    Codigo,
    /// Tirado de uma execução do programa.
    Execucao,
    /// Desenhado pelo aluno (ou um rascunho para ele completar).
    Rascunho,
}

impl Tipo {
    /// Nome usado no JSON, na linha de comando e no editor.
    pub fn id(self) -> &'static str {
        match self {
            Tipo::Classes => "classes",
            Tipo::Objetos => "objetos",
            Tipo::Pacotes => "pacotes",
            Tipo::Componentes => "componentes",
            Tipo::EstruturaComposta => "estrutura",
            Tipo::Implantacao => "implantacao",
            Tipo::Perfil => "perfil",
            Tipo::CasosDeUso => "casos_de_uso",
            Tipo::Atividade => "atividade",
            Tipo::Estados => "estados",
            Tipo::Sequencia => "sequencia",
            Tipo::Comunicacao => "comunicacao",
            Tipo::VisaoGeral => "visao_geral",
            Tipo::Tempo => "tempo",
        }
    }

    /// Nome do diagrama em português.
    pub fn nome(self) -> &'static str {
        match self {
            Tipo::Classes => "Diagrama de classes",
            Tipo::Objetos => "Diagrama de objetos",
            Tipo::Pacotes => "Diagrama de pacotes",
            Tipo::Componentes => "Diagrama de componentes",
            Tipo::EstruturaComposta => "Diagrama de estrutura composta",
            Tipo::Implantacao => "Diagrama de implantação",
            Tipo::Perfil => "Diagrama de perfil",
            Tipo::CasosDeUso => "Diagrama de casos de uso",
            Tipo::Atividade => "Diagrama de atividade",
            Tipo::Estados => "Diagrama de máquina de estados",
            Tipo::Sequencia => "Diagrama de sequência",
            Tipo::Comunicacao => "Diagrama de comunicação",
            Tipo::VisaoGeral => "Diagrama de visão geral da interação",
            Tipo::Tempo => "Diagrama de tempo",
        }
    }

    /// Prefixo da moldura (`sd`, `stm`, `act`...), como na especificação.
    pub fn moldura(self) -> &'static str {
        match self {
            Tipo::Classes | Tipo::Objetos | Tipo::Pacotes => "pkg",
            Tipo::Componentes => "cmp",
            Tipo::EstruturaComposta => "class",
            Tipo::Implantacao => "dep",
            Tipo::Perfil => "profile",
            Tipo::CasosDeUso => "uc",
            Tipo::Atividade => "act",
            Tipo::Estados => "stm",
            Tipo::Sequencia | Tipo::Comunicacao | Tipo::VisaoGeral | Tipo::Tempo => "sd",
        }
    }

    pub fn de_id(id: &str) -> Option<Tipo> {
        let id = id.trim().to_lowercase().replace('-', "_");
        let id = match id.as_str() {
            "classe" => "classes",
            "objeto" => "objetos",
            "pacote" => "pacotes",
            "componente" => "componentes",
            "estrutura_composta" | "composta" => "estrutura",
            "implantação" | "implantacao" | "deploy" => "implantacao",
            "casos_uso" | "caso_de_uso" | "casos" | "uso" => "casos_de_uso",
            "estado" | "maquina_de_estados" | "máquina_de_estados" => "estados",
            "sequência" => "sequencia",
            "comunicação" => "comunicacao",
            "visão_geral" | "visao" | "interacao" | "interação" => "visao_geral",
            outro => outro,
        }
        .to_string();
        TIPOS.iter().copied().find(|t| t.id() == id)
    }

    /// O diagrama depende de uma execução do programa.
    pub fn da_execucao(self) -> bool {
        matches!(
            self,
            Tipo::Objetos | Tipo::Estados | Tipo::Sequencia | Tipo::Comunicacao | Tipo::Tempo
        )
    }
}

impl Origem {
    pub fn id(self) -> &'static str {
        match self {
            Origem::Codigo => "codigo",
            Origem::Execucao => "execucao",
            Origem::Rascunho => "rascunho",
        }
    }
}

/// Uma linha de texto dentro de um compartimento.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Linha {
    pub texto: String,
    /// Membro estático (sublinhado, como pede a UML).
    pub sublinhado: bool,
    /// Membro abstrato (itálico).
    pub italico: bool,
}

impl Linha {
    pub fn de(texto: impl Into<String>) -> Linha {
        Linha {
            texto: texto.into(),
            ..Linha::default()
        }
    }
}

/// Um elemento do diagrama. As coordenadas são do canto superior esquerdo.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct No {
    pub id: String,
    /// `classe`, `interface`, `enumeracao`, `tipo_dado`, `objeto`, `pacote`,
    /// `componente`, `no_implantacao`, `artefato`, `parte`, `porta`, `bola`,
    /// `soquete`, `colaboracao`, `estereotipo`, `metaclasse`, `ator`,
    /// `caso_uso`, `sistema`, `estado`, `inicial`, `final`, `escolha`,
    /// `barra`, `historico`, `terminar`, `acao`, `acao_chamada`, `decisao`,
    /// `final_fluxo`, `envio`, `recepcao`, `no_objeto`, `particao`,
    /// `linha_vida`, `linha_vida_ator`, `ativacao`, `fragmento`, `ref`,
    /// `moldura`, `linha_tempo`, `nota`.
    pub forma: String,
    pub nome: String,
    /// Sem as aspas angulares: `interface`, `enumeração`, `dispositivo`.
    pub estereotipo: Option<String>,
    /// Compartimentos abaixo do nome (atributos e operações numa classe; as
    /// guardas dos operandos num fragmento; os estados de uma linha do tempo).
    pub secoes: Vec<Vec<Linha>>,
    pub x: f64,
    pub y: f64,
    pub l: f64,
    pub a: f64,
    /// Nó que contém este (pacote, partição, nó de implantação, linha de vida
    /// de uma ativação).
    pub pai: Option<String>,
    /// Nome em itálico (classe abstrata).
    pub italico: bool,
    /// Nome sublinhado (objeto, especificação de instância).
    pub sublinhado: bool,
    /// Ordenadas onde os operandos de um fragmento se dividem.
    pub divisoes: Vec<f64>,
    /// Na linha do tempo, cada mudança de estado: (x relativo, índice do estado).
    pub serie: Vec<(f64, usize)>,
}

/// Mensagem escrita ao lado de uma ligação do diagrama de comunicação.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Mensagem {
    pub texto: String,
    /// Vai de `de` para `para` (falso: volta).
    pub ida: bool,
}

/// Uma ligação entre dois nós.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Ligacao {
    pub id: String,
    /// `associacao`, `associacao_dirigida`, `agregacao`, `composicao`,
    /// `heranca`, `realizacao`, `dependencia`, `inclusao`, `extensao`,
    /// `generalizacao_uc`, `transicao`, `fluxo`, `mensagem`, `assincrona`,
    /// `resposta`, `criacao`, `conector`, `ancora`, `extensao_perfil`,
    /// `ligacao_objeto`.
    pub tipo: String,
    pub de: String,
    pub para: String,
    pub rotulo: Option<String>,
    /// Multiplicidade e papel na ponta `de` e na ponta `para`.
    pub mult_de: Option<String>,
    pub mult_para: Option<String>,
    /// Altura da mensagem num diagrama de sequência.
    pub y: Option<f64>,
    /// Pontos de passagem entre as duas pontas.
    pub pontos: Vec<(f64, f64)>,
    /// Mensagens do diagrama de comunicação.
    pub mensagens: Vec<Mensagem>,
}

impl Ligacao {
    pub fn nova(id: impl Into<String>, tipo: &str, de: &str, para: &str) -> Ligacao {
        Ligacao {
            id: id.into(),
            tipo: tipo.into(),
            de: de.into(),
            para: para.into(),
            ..Ligacao::default()
        }
    }

    pub fn com_rotulo(mut self, r: impl Into<String>) -> Ligacao {
        let r = r.into();
        self.rotulo = (!r.is_empty()).then_some(r);
        self
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Diagrama {
    pub tipo: Tipo,
    pub titulo: String,
    pub origem: Origem,
    pub nos: Vec<No>,
    pub ligacoes: Vec<Ligacao>,
    /// Avisos para o aluno (o que não deu para tirar do código).
    pub avisos: Vec<String>,
}

impl Default for Diagrama {
    fn default() -> Self {
        Diagrama::novo(Tipo::Objetos, "", Origem::Rascunho)
    }
}

impl Diagrama {
    pub fn novo(tipo: Tipo, titulo: impl Into<String>, origem: Origem) -> Diagrama {
        Diagrama {
            tipo,
            titulo: titulo.into(),
            origem,
            nos: Vec::new(),
            ligacoes: Vec::new(),
            avisos: Vec::new(),
        }
    }

    pub fn no(&self, id: &str) -> Option<&No> {
        self.nos.iter().find(|n| n.id == id)
    }

    /// Retângulo que cobre todos os nós: (x0, y0, x1, y1).
    pub fn limites(&self) -> (f64, f64, f64, f64) {
        let mut l = (
            f64::INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
        );
        for n in &self.nos {
            l.0 = l.0.min(n.x);
            l.1 = l.1.min(n.y);
            l.2 = l.2.max(n.x + n.l);
            l.3 = l.3.max(n.y + n.a);
        }
        for g in &self.ligacoes {
            for &(x, y) in &g.pontos {
                l.0 = l.0.min(x);
                l.1 = l.1.min(y);
                l.2 = l.2.max(x);
                l.3 = l.3.max(y);
            }
        }
        if !l.0.is_finite() {
            return (0.0, 0.0, 0.0, 0.0);
        }
        l
    }

    /// Leva o desenho para começar em (`margem`, `margem`).
    pub fn ancorar(&mut self, margem: f64) {
        let (x0, y0, _, _) = self.limites();
        let (dx, dy) = (margem - x0, margem - y0);
        for n in &mut self.nos {
            n.x += dx;
            n.y += dy;
        }
        for g in &mut self.ligacoes {
            if let Some(y) = &mut g.y {
                *y += dy;
            }
            for p in &mut g.pontos {
                p.0 += dx;
                p.1 += dy;
            }
        }
    }

    /// Cópia com as medidas no décimo, como o JSON as grava: o desenho feito daqui
    /// é o mesmo que o editor faz do JSON.
    pub fn arredondado(&self) -> Diagrama {
        let q = |v: &mut f64| *v = (*v * 10.0).round() / 10.0;
        let mut d = self.clone();
        for n in &mut d.nos {
            q(&mut n.x);
            q(&mut n.y);
            q(&mut n.l);
            q(&mut n.a);
            n.divisoes.iter_mut().for_each(q);
            n.serie.iter_mut().for_each(|p| q(&mut p.0));
        }
        for g in &mut d.ligacoes {
            if let Some(y) = &mut g.y {
                q(y);
            }
            for p in &mut g.pontos {
                q(&mut p.0);
                q(&mut p.1);
            }
        }
        d
    }

    /// JSON que o editor lê (ver `web/ui/src/uml/modelo.ts`).
    pub fn json(&self) -> String {
        json::diagrama(self)
    }
}
