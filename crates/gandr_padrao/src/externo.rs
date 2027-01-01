//! Funções de bibliotecas nativas (blocos `externo "biblioteca" { ... }`).
//!
//! Sem libffi: a biblioteca abre com `dlopen`/`dlsym` (Unix) ou
//! `LoadLibraryW`/`GetProcAddress` (Windows), declarados à mão, e a chamada
//! converte o ponteiro do símbolo para um tipo de função do Rust escolhido
//! numa tabela. Cada argumento cai numa de duas classes, a dos registradores
//! de inteiros (inteiro, inteiro32, lógico, texto) e a dos de ponto flutuante
//! (real); o retorno é `long long`, `int` ou `double`. Com até 6 argumentos
//! são 127 formas de função para cada retorno, geradas pela macro
//! `despachar!`. Isso vale nas convenções de chamada de C dos sistemas de 64
//! bits que o Gandr distribui (System V e Windows em x86-64, AAPCS64 em ARM).
//!
//! A segurança vem antes: o ambiente isolado (corretor, testes, modo
//! isolado) e o editor web recusam sempre, e no terminal a chamada só vale
//! com `--permitir-ffi` ou com a permissão no `pacote.toml` (E3120).

use gandr_semantica::externo::{TipoC, NATIVAS_OCULTAS};
use gandr_vm::Txt;
use gandr_vm::{ErroExec, FnNativa, Resultado, Valor, Vm};
use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::{c_void, CStr, CString};

/// As implementações das funções ocultas, na ordem de `NATIVAS_OCULTAS`.
pub fn ocultas() -> Vec<(&'static str, FnNativa)> {
    let fs: [FnNativa; 6] = [
        carregar,
        chamar,
        gandr_vm::paralelo::nativa_tarefa,
        gandr_vm::paralelo::nativa_aguardar,
        gandr_vm::paralelo::nativa_paralelo,
        escreva_solta,
    ];
    NATIVAS_OCULTAS.iter().copied().zip(fs).collect()
}

/// `escreva` chamada por um valor sem tipo (`f(1, 2)` com `f = escreva`): todos
/// os argumentos são valores para mostrar.
fn escreva_solta(vm: &mut Vm, args: &[Valor]) -> Resultado<Valor> {
    let mut s = String::new();
    for (i, v) in args.iter().enumerate() {
        if i > 0 {
            s.push(' ');
        }
        s.push_str(&vm.exibir_r(v)?);
    }
    s.push('\n');
    vm.escrever(&s);
    Ok(Valor::Ausente)
}

// ----- permissão --------------------------------------------------------------------

fn negado(mensagem: &str, explicacao: &str, sugestao: &str) -> ErroExec {
    ErroExec::novo("E3120", mensagem)
        .explicando(explicacao)
        .sugerindo(sugestao)
}

fn conferir_permissao(vm: &Vm) -> Resultado<()> {
    if cfg!(target_arch = "wasm32") || gandr_vm::ambiente::caixa_fechada() {
        return Err(negado(
            "o editor do Gandr não carrega bibliotecas nativas",
            "no editor (no navegador e no app de computador) o programa roda numa caixa fechada, sem acesso às bibliotecas do sistema",
            "rode o programa no terminal com gandr executar --permitir-ffi",
        ));
    }
    if !cfg!(target_pointer_width = "64") {
        return Err(negado(
            "bibliotecas nativas só funcionam em sistemas de 64 bits",
            "a tabela de chamadas da máquina do Gandr segue as convenções de chamada de 64 bits",
            "use uma versão de 64 bits do Gandr",
        ));
    }
    if !vm.ambiente.ffi_permitida() {
        return Err(negado(
            "este ambiente não deixa chamar bibliotecas nativas",
            "o corretor, os testes e o modo isolado rodam programas que não são de confiança; uma função em C pode fazer qualquer coisa no computador, então lá a FFI fica sempre desligada",
            "tire o `externo` do programa, ou rode-o fora do modo isolado com gandr executar --permitir-ffi",
        ));
    }
    if !vm.permitir_ffi {
        return Err(negado(
            "chamar bibliotecas nativas precisa de permissão",
            "uma função em C roda sem as proteções do Gandr: pode ler e apagar arquivos, travar o programa ou estragar a memória. Por isso a FFI vem desligada e quem roda o programa decide ligar",
            "rode com gandr executar --permitir-ffi programa.gandr, ou ponha `ffi = true` na seção [permissões] do pacote.toml",
        ));
    }
    Ok(())
}

// ----- bibliotecas ------------------------------------------------------------------

struct Biblioteca {
    alca: *mut c_void,
    simbolos: HashMap<String, *mut c_void>,
}

thread_local! {
    /// Bibliotecas abertas, pelo nome escrito no programa. Nunca fecham: um
    /// ponteiro guardado continua valendo até o fim do processo.
    static ABERTAS: RefCell<HashMap<String, Biblioteca>> = RefCell::new(HashMap::new());
}

fn nao_achou(mensagem: String, detalhe: &str, sugestao: &str) -> ErroExec {
    let explicacao = if detalhe.is_empty() {
        "a máquina procura a biblioteca nos lugares de costume do sistema (como faz o carregador de programas) e o símbolo dentro dela pelo nome exato".to_string()
    } else {
        format!("o sistema respondeu: {detalhe}")
    };
    ErroExec::novo("E3121", mensagem)
        .explicando(explicacao)
        .sugerindo(sugestao)
}

/// Os nomes de arquivo a tentar para o nome escrito no programa.
fn candidatos(nome: &str) -> Vec<String> {
    let caminho = nome.contains('/')
        || nome.contains('\\')
        || nome.ends_with(".so")
        || nome.contains(".so.")
        || nome.ends_with(".dylib")
        || nome.to_ascii_lowercase().ends_with(".dll");
    if caminho {
        return vec![nome.to_string()];
    }
    if cfg!(windows) {
        match nome {
            "c" | "m" => vec!["ucrtbase.dll".into(), "msvcrt.dll".into()],
            _ => vec![format!("{nome}.dll"), format!("lib{nome}.dll")],
        }
    } else if cfg!(target_os = "macos") {
        match nome {
            "c" | "m" | "System" => vec!["/usr/lib/libSystem.B.dylib".into()],
            _ => vec![
                format!("lib{nome}.dylib"),
                format!("/usr/local/lib/lib{nome}.dylib"),
                format!("/opt/homebrew/lib/lib{nome}.dylib"),
            ],
        }
    } else {
        match nome {
            "c" => vec!["libc.so.6".into(), "libc.so".into()],
            "m" => vec!["libm.so.6".into(), "libm.so".into()],
            _ => vec![format!("lib{nome}.so"), format!("{nome}.so")],
        }
    }
}

fn abrir_biblioteca(nome: &str) -> Resultado<*mut c_void> {
    let mut primeiro = String::new();
    for c in candidatos(nome) {
        match sistema::abrir(&c) {
            Ok(a) => return Ok(a),
            Err(e) if primeiro.is_empty() => primeiro = e,
            Err(_) => {}
        }
    }
    Err(nao_achou(
        format!("não encontrei a biblioteca \"{nome}\""),
        &primeiro,
        "confira o nome (\"m\" para a libm, \"c\" para a libc) ou dê o caminho do arquivo, como \"./libcontas.so\"",
    ))
}

/// Abre (uma vez) a biblioteca e acha o símbolo, guardando os dois.
fn simbolo(biblioteca: &str, nome: &str) -> Resultado<*mut c_void> {
    ABERTAS.with(|a| {
        let mut a = a.borrow_mut();
        if !a.contains_key(biblioteca) {
            let alca = abrir_biblioteca(biblioteca)?;
            a.insert(
                biblioteca.to_string(),
                Biblioteca {
                    alca,
                    simbolos: HashMap::new(),
                },
            );
        }
        let b = a.get_mut(biblioteca).unwrap();
        if let Some(p) = b.simbolos.get(nome) {
            return Ok(*p);
        }
        let p = sistema::achar(b.alca, nome).map_err(|e| {
            nao_achou(
                format!("a biblioteca \"{biblioteca}\" não tem a função `{nome}`"),
                &e,
                "confira o nome da função em C (maiúsculas contam) e se ela é exportada pela biblioteca",
            )
        })?;
        b.simbolos.insert(nome.to_string(), p);
        Ok(p)
    })
}

fn texto_arg(a: &[Valor], i: usize) -> &str {
    match a.get(i) {
        Some(Valor::Texto(t)) => t,
        _ => "",
    }
}

/// `(externo carregar)(biblioteca, nomes)`.
fn carregar(vm: &mut Vm, a: &[Valor]) -> Resultado<Valor> {
    conferir_permissao(vm)?;
    let biblioteca = texto_arg(a, 0);
    let nomes: Vec<Valor> = match a.get(1) {
        Some(Valor::Vetor(v)) => v.borrow().to_vec(),
        _ => Vec::new(),
    };
    for n in &nomes {
        if let Valor::Texto(n) = n {
            simbolo(biblioteca, n)?;
        }
    }
    Ok(Valor::Nulo)
}

// ----- a chamada --------------------------------------------------------------------

/// Um argumento já convertido, na classe de registrador em que vai.
#[derive(Clone, Copy)]
enum A {
    I(i64),
    F(f64),
}

fn argumento_invalido(mensagem: String, sugestao: &str) -> ErroExec {
    ErroExec::novo("E3122", mensagem)
        .explicando("o valor não cabe no tipo de C declarado no bloco `externo`")
        .sugerindo(sugestao)
}

/// `(externo chamar)(biblioteca, nome, assinatura, args...)`.
fn chamar(vm: &mut Vm, a: &[Valor]) -> Resultado<Valor> {
    conferir_permissao(vm)?;
    let biblioteca = texto_arg(a, 0);
    let nome = texto_arg(a, 1);
    let assinatura = texto_arg(a, 2);
    let (params, ret) = assinatura.split_once('>').unwrap_or(("", "V"));
    let tipos: Vec<TipoC> = params.chars().filter_map(TipoC::de_codigo).collect();
    let ret = ret
        .chars()
        .next()
        .and_then(TipoC::de_codigo)
        .unwrap_or(TipoC::Vazio);
    let valores = &a[3.min(a.len())..];
    if tipos.len() != valores.len() || tipos.len() > 6 {
        return Err(ErroExec::novo(
            "E3122",
            format!("a função externa `{nome}` recebeu argumentos que não batem com a declaração"),
        ));
    }
    let p = simbolo(biblioteca, nome)?;
    // os textos precisam existir até a chamada terminar
    let mut textos: Vec<CString> = Vec::new();
    let mut args: Vec<A> = Vec::with_capacity(tipos.len());
    for (i, (t, v)) in tipos.iter().zip(valores).enumerate() {
        let n = i + 1;
        let arg = match (t, v) {
            (TipoC::Inteiro64, Valor::Inteiro(x)) => A::I(*x),
            (TipoC::Inteiro32, Valor::Inteiro(x)) => match i32::try_from(*x) {
                Ok(x) => A::I(x as i64),
                Err(_) => {
                    return Err(argumento_invalido(
                        format!("o argumento {n} de `{nome}` ({x}) não cabe num int do C"),
                        "um inteiro32 vai de -2147483648 a 2147483647; declare o parâmetro como inteiro (long long) se a função em C aceitar",
                    ))
                }
            },
            (TipoC::Real, Valor::Real(x)) => A::F(*x),
            (TipoC::Real, Valor::Inteiro(x)) => A::F(*x as f64),
            (TipoC::Logico, Valor::Logico(b)) => A::I(*b as i64),
            (TipoC::Texto, Valor::Texto(s)) => match CString::new(s.as_bytes()) {
                Ok(c) => {
                    let ptr = c.as_ptr() as usize as i64;
                    textos.push(c);
                    A::I(ptr)
                }
                Err(_) => {
                    return Err(argumento_invalido(
                        format!("o argumento {n} de `{nome}` tem o caractere nulo (\\0) no meio"),
                        "em C o texto termina no primeiro \\0; tire esse caractere antes de chamar",
                    ))
                }
            },
            (t, v) => {
                return Err(argumento_invalido(
                    format!(
                        "o argumento {n} de `{nome}` devia ser {}, veio {}",
                        t.tipo(),
                        v.nome_tipo()
                    ),
                    "passe um valor do tipo declarado no bloco `externo`",
                ))
            }
        };
        args.push(arg);
    }
    // SAFETY: o ponteiro veio de dlsym/GetProcAddress para o nome declarado,
    // e o programa declarou a assinatura; a tabela escolhe a forma de função
    // com as mesmas classes de argumentos e de retorno. Se a declaração não
    // bater com a função em C, o erro é do programa (por isso a permissão).
    let valor = unsafe {
        match ret {
            TipoC::Real => Valor::Real(chamar_f64(p, &args)),
            TipoC::Inteiro32 => Valor::Inteiro(chamar_i32(p, &args) as i64),
            TipoC::Logico => Valor::Logico(chamar_i32(p, &args) != 0),
            TipoC::Inteiro64 => Valor::Inteiro(chamar_i64(p, &args)),
            TipoC::Texto => {
                let r = chamar_i64(p, &args) as usize as *const std::ffi::c_char;
                if r.is_null() {
                    // o tipo do Gandr é texto (sem nulo): o ponteiro nulo vira ""
                    Valor::Texto(Txt::from(""))
                } else {
                    Valor::Texto(Txt::from(CStr::from_ptr(r).to_string_lossy().as_ref()))
                }
            }
            TipoC::Vazio => {
                chamar_i64(p, &args);
                Valor::Nulo
            }
        }
    };
    drop(textos);
    Ok(valor)
}

/// Expande todas as combinações de classes dos argumentos dados e chama o
/// ponteiro `$p` com a forma de função correspondente.
macro_rules! despachar {
    ($p:ident $r:ty; $($t:ty = $v:ident),* ; ) => {{
        let f: unsafe extern "C" fn($($t),*) -> $r = std::mem::transmute_copy(&$p);
        f($($v),*)
    }};
    ($p:ident $r:ty; $($t:ty = $v:ident),* ; $x:ident $($resto:ident)*) => {
        match $x {
            A::I(n) => {
                let $x = n;
                despachar!($p $r; $($t = $v,)* i64 = $x ; $($resto)*)
            }
            A::F(n) => {
                let $x = n;
                despachar!($p $r; $($t = $v,)* f64 = $x ; $($resto)*)
            }
        }
    };
}

macro_rules! chamada {
    ($nome:ident, $r:ty) => {
        /// # Safety
        /// `p` tem de apontar para uma função de C com essas classes de
        /// argumentos e esse retorno.
        unsafe fn $nome(p: *mut c_void, args: &[A]) -> $r {
            match *args {
                [] => despachar!(p $r; ;),
                [a0] => despachar!(p $r; ; a0),
                [a0, a1] => despachar!(p $r; ; a0 a1),
                [a0, a1, a2] => despachar!(p $r; ; a0 a1 a2),
                [a0, a1, a2, a3] => despachar!(p $r; ; a0 a1 a2 a3),
                [a0, a1, a2, a3, a4] => despachar!(p $r; ; a0 a1 a2 a3 a4),
                [a0, a1, a2, a3, a4, a5] => despachar!(p $r; ; a0 a1 a2 a3 a4 a5),
                _ => unreachable!("mais de 6 argumentos"),
            }
        }
    };
}

chamada!(chamar_i64, i64);
chamada!(chamar_i32, i32);
chamada!(chamar_f64, f64);

// ----- o sistema --------------------------------------------------------------------

#[cfg(unix)]
mod sistema {
    use std::ffi::{c_char, c_int, c_void, CStr, CString};

    const RTLD_NOW: c_int = 2;

    extern "C" {
        fn dlopen(arquivo: *const c_char, modo: c_int) -> *mut c_void;
        fn dlsym(alca: *mut c_void, simbolo: *const c_char) -> *mut c_void;
        fn dlerror() -> *mut c_char;
    }

    fn ultimo_erro() -> String {
        // SAFETY: dlerror devolve nulo ou um texto terminado em zero.
        unsafe {
            let e = dlerror();
            if e.is_null() {
                String::new()
            } else {
                CStr::from_ptr(e).to_string_lossy().into_owned()
            }
        }
    }

    pub fn abrir(arquivo: &str) -> Result<*mut c_void, String> {
        let c = CString::new(arquivo).map_err(|_| "nome com \\0".to_string())?;
        // SAFETY: c é um texto válido terminado em zero.
        let a = unsafe { dlopen(c.as_ptr(), RTLD_NOW) };
        if a.is_null() {
            Err(ultimo_erro())
        } else {
            Ok(a)
        }
    }

    pub fn achar(alca: *mut c_void, nome: &str) -> Result<*mut c_void, String> {
        let c = CString::new(nome).map_err(|_| "nome com \\0".to_string())?;
        // SAFETY: alca veio de dlopen e c termina em zero.
        let p = unsafe {
            ultimo_erro();
            dlsym(alca, c.as_ptr())
        };
        if p.is_null() {
            Err(ultimo_erro())
        } else {
            Ok(p)
        }
    }
}

#[cfg(windows)]
mod sistema {
    use std::ffi::{c_char, c_void, CString};

    #[link(name = "kernel32")]
    extern "system" {
        fn LoadLibraryW(arquivo: *const u16) -> *mut c_void;
        fn GetProcAddress(modulo: *mut c_void, nome: *const c_char) -> *mut c_void;
        fn GetLastError() -> u32;
    }

    pub fn abrir(arquivo: &str) -> Result<*mut c_void, String> {
        let largo: Vec<u16> = arquivo.encode_utf16().chain(std::iter::once(0)).collect();
        // SAFETY: largo termina em zero.
        let a = unsafe { LoadLibraryW(largo.as_ptr()) };
        if a.is_null() {
            Err(format!("erro {} do Windows", unsafe { GetLastError() }))
        } else {
            Ok(a)
        }
    }

    pub fn achar(modulo: *mut c_void, nome: &str) -> Result<*mut c_void, String> {
        let c = CString::new(nome).map_err(|_| "nome com \\0".to_string())?;
        // SAFETY: modulo veio de LoadLibraryW e c termina em zero.
        let p = unsafe { GetProcAddress(modulo, c.as_ptr()) };
        if p.is_null() {
            Err(format!("erro {} do Windows", unsafe { GetLastError() }))
        } else {
            Ok(p)
        }
    }
}

#[cfg(not(any(unix, windows)))]
mod sistema {
    use std::ffi::c_void;

    pub fn abrir(_: &str) -> Result<*mut c_void, String> {
        Err("este sistema não carrega bibliotecas".into())
    }

    pub fn achar(_: *mut c_void, _: &str) -> Result<*mut c_void, String> {
        Err("este sistema não carrega bibliotecas".into())
    }
}
