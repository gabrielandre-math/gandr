//! Análise semântica do Gandr: tipos, resolução de nomes, níveis por
//! disciplina e a assinatura de toda a biblioteca padrão.

pub mod ajuda;
pub mod decoradores;
pub mod dicas;
pub mod externo;
pub mod nativas;
pub mod tipos;
pub mod verificador;

pub use nativas::{metodo_por_nome, nativa_por_nome, Receptor, METODOS, NATIVAS};
pub use tipos::{Conversao, Tipo};
pub use verificador::{chave_padrao, metodo_de_texto_basico, padrao_de_caso, InfoPadrao};
pub use verificador::{
    verificar, Analise, Assinatura, ClasseCompilada, Contexto, FonteArg, InfoCampo, InfoClasse,
    InfoMetodo, ParamSig, Ref, TesteTipo,
};
