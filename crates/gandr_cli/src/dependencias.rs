//! Importação de pacotes: `importar { x } de "nome"` e
//! `importar { x } de "nome/submódulo"` acham os arquivos pelo `pacote.toml`
//! e pela `pacote.trava` do projeto.
//!
//! - `"nome"` carrega o ponto de entrada do pacote (`entrada` no manifesto
//!   dele, `principal.gandr` se não disser);
//! - `"nome/sub"` carrega `sub.gandr` da pasta do ponto de entrada.
//!
//! Um nome só vale como pacote se o `pacote.toml` de quem importa o declarar
//! (o do projeto, ou o do próprio pacote para os arquivos dele). Um arquivo
//! do pacote é verificado no nível que o manifesto do pacote diz, e não no
//! nível da turma. Todos os arquivos são lidos pela mesma função `ler` do
//! carregador, então o servidor de linguagem acha a definição dentro do
//! pacote como acha em qualquer módulo.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use gandr_diagnosticos::{Diagnostico, Span};
use gandr_pacotes::manifesto::{Manifesto, Origem};
use gandr_pacotes::projeto::{normalizar, pasta_do_travado, relativo, Casa};
use gandr_pacotes::trava::{OrigemTravada, Trava, NOME_ARQUIVO};

/// Um pacote que o projeto pode importar.
#[derive(Debug, Clone, PartialEq)]
pub struct Disponivel {
    pub nome: String,
    pub versao: Option<String>,
    pub pasta: PathBuf,
    /// Ponto de entrada, relativo à pasta.
    pub entrada: String,
    /// Nível em que os arquivos do pacote são verificados.
    pub nivel: Option<String>,
    /// Pacotes que este declara (os únicos que os arquivos dele importam).
    pub declarados: Vec<String>,
}

/// Por que um pacote declarado não pode ser importado.
#[derive(Debug, Clone, PartialEq)]
pub enum Problema {
    NaoInstalado(String),
    Incompativel { pedido: String, travado: String },
}

/// Os pacotes de um projeto, montados do `pacote.toml` e da `pacote.trava`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MapaPacotes {
    /// Pasta do `pacote.toml` do projeto.
    pub raiz: PathBuf,
    /// Pacotes declarados pelo projeto (dependências e as de desenvolvimento).
    pub declarados: Vec<String>,
    pub pacotes: Vec<Disponivel>,
    pub problemas: Vec<(String, Problema)>,
    /// Todos os nomes de pacotes da trava e das dependências de caminho.
    pub conhecidos: HashSet<String>,
}

/// O que um `importar` com o nome de um pacote quer dizer.
#[derive(Debug, Clone, PartialEq)]
pub enum Resolvido {
    /// Não é um pacote: segue a regra dos arquivos do projeto.
    NaoEhPacote,
    /// O arquivo do pacote.
    Arquivo(PathBuf),
    /// Um pacote conhecido, mas que quem importa não declarou.
    NaoDeclarado {
        nome: String,
        dono: Option<String>,
    },
    Problema {
        nome: String,
        problema: Problema,
    },
}

impl MapaPacotes {
    /// Monta o mapa do projeto cuja pasta é `raiz`, com o manifesto já lido.
    pub fn montar(
        raiz: &Path,
        manifesto: &Manifesto,
        ler: &dyn Fn(&Path) -> Option<String>,
        casa: &Casa,
    ) -> MapaPacotes {
        let raiz = normalizar(raiz);
        let mut mapa = MapaPacotes {
            raiz: raiz.clone(),
            declarados: manifesto.todas(true).map(|d| d.nome.clone()).collect(),
            ..Default::default()
        };
        let trava = ler(&raiz.join(NOME_ARQUIVO))
            .and_then(|t| Trava::de_texto(&t).ok())
            .unwrap_or_default();
        for t in &trava.pacotes {
            mapa.conhecidos.insert(t.nome.clone());
        }
        // pacotes da trava
        for t in &trava.pacotes {
            let pasta = pasta_do_travado(casa, &raiz, t);
            if let Some(d) = disponivel(&t.nome, &pasta, ler) {
                mapa.pacotes.push(Disponivel {
                    versao: Some(t.versao.to_string()),
                    ..d
                });
            }
        }
        // dependências de caminho que a trava ainda não tem (e as delas)
        let mut fila: Vec<(PathBuf, String, String)> = manifesto
            .todas(true)
            .filter_map(|d| match &d.origem {
                Origem::Caminho(c) => Some((raiz.clone(), d.nome.clone(), c.clone())),
                _ => None,
            })
            .collect();
        while let Some((dono, nome, c)) = fila.pop() {
            let pasta = normalizar(&dono.join(&c));
            let ja = mapa.pacotes.iter().position(|p| p.nome == nome);
            if let Some(i) = ja {
                if mapa.pacotes[i].pasta == pasta {
                    continue;
                }
                // o pacote.toml mudou a pasta depois da trava: vale o pacote.toml
                mapa.pacotes.remove(i);
            }
            let Some(d) = disponivel(&nome, &pasta, ler) else {
                continue;
            };
            mapa.conhecidos.insert(nome.clone());
            if let Some(m) =
                ler(&pasta.join("pacote.toml")).and_then(|t| Manifesto::de_texto(&t).ok())
            {
                for x in &m.dependencias {
                    if let Origem::Caminho(c2) = &x.origem {
                        fila.push((pasta.clone(), x.nome.clone(), c2.clone()));
                    }
                }
            }
            mapa.pacotes.push(d);
        }
        // o que o projeto declara e não dá para importar
        for d in manifesto.todas(true) {
            let travado = trava.obter(&d.nome);
            let problema = match (&d.origem, travado) {
                (Origem::Caminho(_), _) => None,
                (_, None) => Some(Problema::NaoInstalado(
                    "a pacote.trava não tem este pacote".into(),
                )),
                (Origem::Registro(r), Some(t)) if !r.aceita(&t.versao) => {
                    Some(Problema::Incompativel {
                        pedido: r.to_string(),
                        travado: t.versao.to_string(),
                    })
                }
                (Origem::Git { url, .. }, Some(t)) if !matches!(&t.origem, OrigemTravada::Git { url: u, .. } if u == url) => {
                    Some(Problema::Incompativel {
                        pedido: d.origem.descricao(),
                        travado: format!(
                            "{} de {}",
                            t.versao,
                            match &t.origem {
                                OrigemTravada::Registro => "o registro".to_string(),
                                OrigemTravada::Caminho(c) => format!("caminho {c}"),
                                OrigemTravada::Git { url, .. } => url.clone(),
                            }
                        ),
                    })
                }
                (_, Some(t)) if !mapa.pacotes.iter().any(|p| p.nome == d.nome) => {
                    Some(Problema::NaoInstalado(format!(
                        "a trava tem a versão {}, mas os arquivos não estão em {}",
                        t.versao,
                        pasta_do_travado(casa, &raiz, t).display()
                    )))
                }
                _ => None,
            };
            if let Some(p) = problema {
                mapa.problemas.push((d.nome.clone(), p));
            }
        }
        mapa
    }

    /// O pacote que contém o arquivo (a pasta mais longa que o contém).
    pub fn dono(&self, arquivo: &Path) -> Option<&Disponivel> {
        let arquivo = normalizar(arquivo);
        self.pacotes
            .iter()
            .filter(|p| arquivo.starts_with(&p.pasta))
            .max_by_key(|p| p.pasta.as_os_str().len())
    }

    /// Nome de um arquivo de pacote para as mensagens (`cores/principal.gandr`).
    pub fn nome_no_pacote(&self, arquivo: &Path) -> Option<String> {
        let p = self.dono(arquivo)?;
        Some(format!(
            "{}/{}",
            p.nome,
            relativo(&p.pasta, &normalizar(arquivo))
        ))
    }

    /// O que `importar ... de "modulo"`, escrito no arquivo `de`, quer dizer.
    pub fn resolver(&self, de: &Path, modulo: &str) -> Resolvido {
        if self.pacotes.is_empty() && self.declarados.is_empty() && self.conhecidos.is_empty() {
            return Resolvido::NaoEhPacote;
        }
        if modulo.starts_with(['.', '/', '\\']) || modulo.ends_with(".gandr") {
            return Resolvido::NaoEhPacote;
        }
        let (nome, resto) = match modulo.split_once('/') {
            Some((n, r)) => (n, Some(r)),
            None => (modulo, None),
        };
        let dono = self.dono(de);
        let declarados = match dono {
            Some(p) => &p.declarados,
            None => &self.declarados,
        };
        if !declarados.iter().any(|d| d == nome) {
            if self.conhecidos.contains(nome) {
                return Resolvido::NaoDeclarado {
                    nome: nome.to_string(),
                    dono: dono.map(|p| p.nome.clone()),
                };
            }
            return Resolvido::NaoEhPacote;
        }
        if dono.is_none() {
            if let Some((_, p)) = self.problemas.iter().find(|(n, _)| n == nome) {
                return Resolvido::Problema {
                    nome: nome.to_string(),
                    problema: p.clone(),
                };
            }
        }
        let Some(p) = self.pacotes.iter().find(|p| p.nome == nome) else {
            return Resolvido::Problema {
                nome: nome.to_string(),
                problema: Problema::NaoInstalado("a pacote.trava não tem este pacote".into()),
            };
        };
        let entrada = normalizar(&p.pasta.join(&p.entrada));
        match resto {
            None | Some("") => Resolvido::Arquivo(entrada),
            Some(sub) => {
                let dir = entrada.parent().map(Path::to_path_buf).unwrap_or_default();
                let mut s = sub.to_string();
                if !s.ends_with(".gandr") {
                    s.push_str(".gandr");
                }
                Resolvido::Arquivo(normalizar(&dir.join(s)))
            }
        }
    }
}

fn disponivel(
    nome: &str,
    pasta: &Path,
    ler: &dyn Fn(&Path) -> Option<String>,
) -> Option<Disponivel> {
    let m = Manifesto::de_texto(&ler(&pasta.join("pacote.toml"))?).ok()?;
    Some(Disponivel {
        nome: nome.to_string(),
        versao: m.versao_texto.clone(),
        pasta: pasta.to_path_buf(),
        entrada: m.entrada().to_string(),
        nivel: m.nivel.clone(),
        declarados: m.dependencias.iter().map(|d| d.nome.clone()).collect(),
    })
}

/// O diagnóstico de um `importar` de pacote que não pode ser atendido.
pub fn diagnostico(r: &Resolvido, span: Span) -> Option<Diagnostico> {
    match r {
        Resolvido::NaoDeclarado { nome, dono: None } => Some(
            Diagnostico::erro(
                "E2160",
                format!("o pacote `{nome}` não está declarado no pacote.toml"),
            )
            .em(span, "pacote não declarado")
            .explicando(format!(
                "para importar um pacote, o projeto precisa declarar `{nome}` na seção [dependencias] do pacote.toml (ele só está instalado por ser dependência de outro pacote)"
            ))
            .sugerindo(format!("rode `gandr pacote adicionar {nome}`")),
        ),
        Resolvido::NaoDeclarado {
            nome,
            dono: Some(d),
        } => Some(
            Diagnostico::erro(
                "E2160",
                format!("o pacote `{d}` importa `{nome}` sem declarar no pacote.toml dele"),
            )
            .em(span, "pacote não declarado")
            .explicando(format!(
                "cada pacote só importa os pacotes da seção [dependencias] do próprio pacote.toml; `{d}` não declara `{nome}`"
            ))
            .sugerindo(format!(
                "avise quem mantém `{d}`, ou declare `{nome}` no pacote.toml de `{d}`"
            )),
        ),
        Resolvido::Problema {
            nome,
            problema: Problema::NaoInstalado(motivo),
        } => Some(
            Diagnostico::erro("E2161", format!("o pacote `{nome}` não está instalado"))
                .em(span, "pacote não instalado")
                .explicando(format!(
                    "o pacote.toml declara `{nome}`, mas {motivo}"
                ))
                .sugerindo("rode `gandr pacote instalar` na pasta do projeto"),
        ),
        Resolvido::Problema {
            nome,
            problema: Problema::Incompativel { pedido, travado },
        } => Some(
            Diagnostico::erro(
                "E2162",
                format!("o pacote.toml pede `{nome}` {pedido}, mas o instalado é {travado}"),
            )
            .em(span, "versão incompatível")
            .explicando(
                "o pacote.toml mudou depois da última instalação, e a versão da pacote.trava não atende mais ao que ele pede",
            )
            .sugerindo("rode `gandr pacote instalar` para escolher uma versão compatível"),
        ),
        _ => None,
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::collections::HashMap;

    fn arquivos(lista: &[(&str, &str)]) -> HashMap<PathBuf, String> {
        lista
            .iter()
            .map(|(p, t)| (PathBuf::from(p), t.to_string()))
            .collect()
    }

    #[test]
    fn resolve_pacotes_da_trava_e_de_caminho() {
        let casa = Casa {
            raiz: PathBuf::from("/casa"),
        };
        let fs = arquivos(&[
            ("/proj/pacote.trava", "versao = 1\n[[pacote]]\nnome = \"cores\"\nversao = \"1.2.0\"\norigem = \"registro\"\nsoma = \"x\"\ndependencias = [\"texto\"]\n\n[[pacote]]\nnome = \"texto\"\nversao = \"1.0.0\"\norigem = \"registro\"\nsoma = \"y\"\ndependencias = []\n"),
            ("/casa/pacotes/cores/1.2.0/pacote.toml", "[pacote]\nnome = \"cores\"\nentrada = \"fonte/cores.gandr\"\n[dependencias]\ntexto = \"^1\"\n"),
            ("/casa/pacotes/texto/1.0.0/pacote.toml", "[pacote]\nnome = \"texto\"\nnivel = \"poo\"\n"),
            ("/geo/pacote.toml", "[pacote]\nnome = \"geo\"\n"),
        ]);
        let ler = |p: &Path| fs.get(p).cloned();
        let m = Manifesto::de_texto(
            "[dependencias]\ncores = \"^1.0\"\ngeo = { caminho = \"../geo\" }\nnovo = \"^2\"\n",
        )
        .unwrap();
        let mapa = MapaPacotes::montar(Path::new("/proj"), &m, &ler, &casa);
        let r = |de: &str, m: &str| mapa.resolver(Path::new(de), m);
        assert_eq!(
            r("/proj/a.gandr", "cores"),
            Resolvido::Arquivo("/casa/pacotes/cores/1.2.0/fonte/cores.gandr".into())
        );
        assert_eq!(
            r("/proj/a.gandr", "cores/paleta"),
            Resolvido::Arquivo("/casa/pacotes/cores/1.2.0/fonte/paleta.gandr".into())
        );
        assert_eq!(
            r("/proj/sub/a.gandr", "geo"),
            Resolvido::Arquivo("/geo/principal.gandr".into())
        );
        assert!(matches!(
            r("/proj/a.gandr", "texto"),
            Resolvido::NaoDeclarado { dono: None, .. }
        ));
        // dentro de cores, `texto` está declarado
        assert_eq!(
            r("/casa/pacotes/cores/1.2.0/fonte/cores.gandr", "texto"),
            Resolvido::Arquivo("/casa/pacotes/texto/1.0.0/principal.gandr".into())
        );
        assert!(matches!(
            r("/proj/a.gandr", "novo"),
            Resolvido::Problema {
                problema: Problema::NaoInstalado(_),
                ..
            }
        ));
        assert_eq!(r("/proj/a.gandr", "util"), Resolvido::NaoEhPacote);
        assert_eq!(r("/proj/a.gandr", "./cores"), Resolvido::NaoEhPacote);
        assert_eq!(
            mapa.nome_no_pacote(Path::new("/casa/pacotes/cores/1.2.0/fonte/cores.gandr")),
            Some("cores/fonte/cores.gandr".into())
        );
        assert_eq!(
            mapa.dono(Path::new("/casa/pacotes/texto/1.0.0/x.gandr"))
                .and_then(|p| p.nivel.clone()),
            Some("poo".into())
        );
        // versão incompatível com a trava
        let m2 = Manifesto::de_texto("[dependencias]\ncores = \"^2.0\"\n").unwrap();
        let mapa2 = MapaPacotes::montar(Path::new("/proj"), &m2, &ler, &casa);
        assert!(matches!(
            mapa2.resolver(Path::new("/proj/a.gandr"), "cores"),
            Resolvido::Problema {
                problema: Problema::Incompativel { .. },
                ..
            }
        ));
    }
}
