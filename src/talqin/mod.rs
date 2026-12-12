//! uzrust interpretatori: `.uzrs` kodini Rust kompilyatorisiz bevosita bajaradi.

pub mod ast;
mod format;
pub mod ijro;
mod lekser;
mod metodlar;
mod parser;
pub mod qiymat;

use crate::lugat::LUGAT;
use ijro::{Interp, Muhit, Oqim};
use std::collections::{HashMap, VecDeque};
use std::io::{BufRead, Write};
use std::sync::OnceLock;

#[derive(Debug, Clone)]
pub struct Xato {
    pub qator: usize,
    pub xabar: String,
    pub vahima: bool,
}

impl Xato {
    pub fn yangi(qator: usize, xabar: String) -> Self {
        Xato {
            qator,
            xabar,
            vahima: false,
        }
    }
}

/// Rust nomini o'zbekchasiga qaytaradi (xato xabarlari uchun).
pub fn uz(s: &str) -> String {
    static M: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    let m = M.get_or_init(|| LUGAT.iter().rev().map(|(u, r)| (*r, *u)).collect());
    m.get(s).map(|x| x.to_string()).unwrap_or_else(|| s.to_string())
}

fn rust_kodi(manba: &str) -> String {
    static M: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    let m = M.get_or_init(|| LUGAT.iter().copied().collect());
    crate::tarjimon::ogir(manba, m)
}

/// Interpretatorda `async`/`await` yo'q: bunday kod (masalan, sayt) Cargo loyihasida ishlaydi.
fn asinxronsiz(tokenlar: &[lekser::Token]) -> Result<(), Xato> {
    match tokenlar
        .iter()
        .find(|t| matches!(&t.t, lekser::T::Nom(s) if s == "async" || s == "await"))
    {
        Some(t) => Err(Xato::yangi(
            t.qator,
            "`asinxron`/`kut` interpretatorda (talqin, muloqot) ishlamaydi. \
             Sayt kabi dasturlar Cargo loyihasida ishga tushiriladi:\n  \
             uzrust yangi mening_saytim --sayt\n  cd mening_saytim\n  uzrust ishga"
                .to_string(),
        )),
        None => Ok(()),
    }
}

fn yukla(manba: &str) -> Result<Interp, Xato> {
    let tokenlar = lekser::tokenla(&rust_kodi(manba))?;
    asinxronsiz(&tokenlar)?;
    let elementlar = parser::Parser::yangi(tokenlar).dastur()?;
    let mut i = Interp::yangi();
    i.yukla(elementlar);
    Ok(i)
}

/// Kodni ishga tushirmasdan faqat sintaksisini tekshiradi.
pub fn tekshir(manba: &str) -> Result<(), Xato> {
    let tokenlar = lekser::tokenla(&rust_kodi(manba))?;
    parser::Parser::yangi(tokenlar).dastur()?;
    Ok(())
}

pub fn xato_matni(x: &Xato, manba: &str, fayl: &str) -> String {
    let sarlavha = if x.vahima { "vahima" } else { "xato" };
    let mut s = format!("{sarlavha}: {}\n", x.xabar);
    if x.qator > 0 {
        s.push_str(&format!("  --> {fayl}:{}\n", x.qator));
        if let Some(q) = manba.lines().nth(x.qator - 1) {
            let n = x.qator.to_string();
            let bosh = " ".repeat(n.len());
            s.push_str(&format!("{bosh} |\n{n} | {q}\n{bosh} |\n"));
        }
    }
    s
}

/// Faylni bajaradi va chiqish kodini qaytaradi.
pub fn ishga_tushir(manba: &str, fayl: &str) -> i32 {
    let mut i = match yukla(manba) {
        Ok(i) => i,
        Err(x) => {
            eprint!("{}", xato_matni(&x, manba, fayl));
            return 1;
        }
    };
    let r = i.asosiy();
    i.tozala();
    match r {
        Ok(_) => 0,
        Err(Oqim::Chiqish(n)) => n,
        Err(Oqim::Xato(x)) => {
            eprint!("{}", xato_matni(&x, manba, fayl));
            if x.vahima {
                101
            } else {
                1
            }
        }
        Err(_) => 1,
    }
}

/// Testlar uchun: chiqishni satr sifatida qaytaradi.
#[allow(dead_code)]
pub fn sinov(manba: &str, kirish: &[&str]) -> Result<String, String> {
    let mut i = yukla(manba).map_err(|x| xato_matni(&x, manba, "sinov"))?;
    i.sinov = true;
    i.kirish = Some(kirish.iter().map(|s| s.to_string()).collect::<VecDeque<_>>());
    match i.asosiy() {
        Ok(_) | Err(Oqim::Chiqish(0)) => Ok(i.chiq),
        Err(Oqim::Xato(x)) => Err(format!("{}{}", i.chiq, xato_matni(&x, manba, "sinov"))),
        Err(_) => Err(i.chiq),
    }
}

fn muvozanat(s: &str) -> i32 {
    let mut d = 0;
    let mut satrda = false;
    let mut oldingi = ' ';
    for c in s.chars() {
        if satrda {
            if c == '"' && oldingi != '\\' {
                satrda = false;
            }
        } else {
            match c {
                '"' => satrda = true,
                '{' | '(' | '[' => d += 1,
                '}' | ')' | ']' => d -= 1,
                _ => {}
            }
        }
        oldingi = c;
    }
    d
}

/// Interaktiv rejim (REPL).
pub fn muloqot() {
    println!("uzrust muloqot rejimi. Kod yozing va Enter bosing. Chiqish: `chiqish` yoki Ctrl+D.");
    let mut i = Interp::yangi();
    let m = Muhit::yangi(None);
    let kirish = std::io::stdin();
    let mut qatorlar = kirish.lock().lines();
    loop {
        print!(">> ");
        let _ = std::io::stdout().flush();
        let Some(Ok(mut matn)) = qatorlar.next() else { break };
        if matn.trim() == "chiqish" {
            break;
        }
        while muvozanat(&matn) > 0 {
            print!(".. ");
            let _ = std::io::stdout().flush();
            match qatorlar.next() {
                Some(Ok(q)) => {
                    matn.push('\n');
                    matn.push_str(&q);
                }
                _ => break,
            }
        }
        let t = matn.trim();
        if t.is_empty() {
            continue;
        }
        if t.starts_with("deylik ") && !t.ends_with(';') && !t.ends_with('}') {
            matn.push(';');
        }
        if let Err(x) = muloqot_qadam(&mut i, &m, &matn) {
            i.tozala();
            eprint!("{}", xato_matni(&x, &matn, "muloqot"));
        }
        i.tozala();
    }
    println!();
}

fn muloqot_qadam(i: &mut Interp, m: &std::rc::Rc<Muhit>, matn: &str) -> Result<(), Xato> {
    let rust = rust_kodi(matn);
    let tokenlar = lekser::tokenla(&rust)?;
    asinxronsiz(&tokenlar)?;
    let element_mi = matches!(&tokenlar[0].t, lekser::T::Nom(s) if matches!(s.as_str(), "fn" | "struct" | "enum" | "impl" | "trait" | "use" | "const" | "static" | "mod" | "pub" | "unsafe" | "extern" | "type"))
        || matches!(&tokenlar[0].t, lekser::T::Belgisi("#"));
    if element_mi {
        let el = parser::Parser::yangi(tokenlar).dastur()?;
        i.yukla(el);
        return Ok(());
    }
    let tokenlar = lekser::tokenla(&format!("{{{rust}\n}}"))?;
    let blok = parser::Parser::yangi(tokenlar).blok_ochiq()?;
    match i.blok_ichida(&blok, m) {
        Ok(v) => {
            if !matches!(v, qiymat::Q::Unit) {
                match i.korsat(&v, true, false) {
                    Ok(s) => i.yoz(&format!("{s}\n")),
                    Err(Oqim::Xato(x)) => return Err(x),
                    Err(_) => {}
                }
            }
            Ok(())
        }
        Err(Oqim::Xato(x)) => Err(x),
        Err(Oqim::Chiqish(n)) => {
            i.tozala();
            std::process::exit(n)
        }
        Err(_) => Ok(()),
    }
}
