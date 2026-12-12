//! Cargo loyihalari: `src/` dagi `.uzrs` fayllar `.uzrust/src/` ga Rust bo'lib tarjima qilinadi,
//! `Cargo.toml` esa o'sha yerdagi `main.rs` ga ishora qiladi. Shunda crates.io'dagi har qanday
//! kutubxona (axum, tokio, serde, ...) ishlatiladi.

use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{exit, Command, Stdio};

/// Tarjima qilingan fayllar shu papkaga yoziladi (loyiha ildiziga nisbatan).
pub const CHIQISH: &str = ".uzrust/src";

pub struct Loyiha {
    pub ildiz: PathBuf,
    /// (hosil bo'lgan .rs yo'li, asl .uzrs yo'li), ikkalasi ham ildizga nisbatan
    juftlar: Vec<(String, String)>,
}

/// Joriy papkadan yuqoriga qarab uzrust loyihasini (Cargo.toml + src/*.uzrs) qidiradi.
pub fn top() -> Option<PathBuf> {
    let mut papka = std::env::current_dir().ok()?;
    loop {
        if papka.join("Cargo.toml").is_file() && uzrs_bormi(&papka.join("src")) {
            return Some(papka);
        }
        if !papka.pop() {
            return None;
        }
    }
}

fn uzrs_bormi(papka: &Path) -> bool {
    fs::read_dir(papka).map_or(false, |r| {
        r.flatten().any(|e| {
            let y = e.path();
            if y.is_dir() {
                uzrs_bormi(&y)
            } else {
                y.extension().is_some_and(|k| k == "uzrs")
            }
        })
    })
}

/// `src/asosiy.uzrs` → `main.rs`, `src/kutubxona.uzrs` → `lib.rs`, qolganlari nomini saqlaydi.
fn rs_nomi(nisbiy: &Path) -> PathBuf {
    let ustki = nisbiy.parent().map_or(true, |p| p.as_os_str().is_empty());
    let nom = nisbiy.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    let yangi = match nom {
        "asosiy" if ustki => "main",
        "kutubxona" if ustki => "lib",
        _ => nom,
    };
    nisbiy.with_file_name(format!("{yangi}.rs"))
}

/// Barcha `.uzrs` fayllarni tarjima qiladi. Boshqa fayllar (shablonlar, .rs) o'zgarishsiz ko'chiriladi.
/// Fayl mazmuni o'zgarmagan bo'lsa qayta yozilmaydi, shunda cargo hamma narsani qayta kompilyatsiya qilmaydi.
pub fn tarjima(ildiz: &Path, lugat: &HashMap<&str, &str>) -> Loyiha {
    let src = ildiz.join("src");
    let chiqish = ildiz.join(CHIQISH);
    let mut fayllar = Vec::new();
    yigish(&src, &mut fayllar);

    let mut juftlar = Vec::new();
    let mut kerakli = std::collections::HashSet::new();
    for asl in fayllar {
        let nisbiy = asl.strip_prefix(&src).unwrap().to_path_buf();
        let (maqsad, mazmun) = if asl.extension().is_some_and(|k| k == "uzrs") {
            let manba = fs::read_to_string(&asl).unwrap_or_else(|e| {
                eprintln!("xato: '{}' faylini o'qib bo'lmadi: {e}", asl.display());
                exit(1)
            });
            let rs = rs_nomi(&nisbiy);
            juftlar.push((
                format!("{CHIQISH}/{}", yol_matni(&rs)),
                format!("src/{}", yol_matni(&nisbiy)),
            ));
            (chiqish.join(&rs), crate::tarjimon::ogir(&manba, lugat).into_bytes())
        } else {
            (chiqish.join(&nisbiy), fs::read(&asl).unwrap_or_default())
        };
        if fs::read(&maqsad).ok().as_deref() != Some(&mazmun[..]) {
            fs::create_dir_all(maqsad.parent().unwrap()).expect("xato: .uzrust papkasini yaratib bo'lmadi");
            fs::write(&maqsad, &mazmun).expect("xato: tarjimani yozib bo'lmadi");
        }
        kerakli.insert(maqsad);
    }
    eskilarni_ochir(&chiqish, &kerakli);
    // uzunroq yo'llar avval almashtirilsin (src/a/b.rs, src/b.rs dan oldin)
    juftlar.sort_by_key(|(rs, _)| std::cmp::Reverse(rs.len()));
    Loyiha {
        ildiz: ildiz.to_path_buf(),
        juftlar,
    }
}

fn yol_matni(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}

fn yigish(papka: &Path, natija: &mut Vec<PathBuf>) {
    let Ok(r) = fs::read_dir(papka) else { return };
    let mut yozuvlar: Vec<_> = r.flatten().map(|e| e.path()).collect();
    yozuvlar.sort();
    for y in yozuvlar {
        if y.is_dir() {
            yigish(&y, natija);
        } else {
            natija.push(y);
        }
    }
}

/// `src/` dan o'chirilgan fayllarning eski tarjimalarini olib tashlaydi.
fn eskilarni_ochir(papka: &Path, kerakli: &std::collections::HashSet<PathBuf>) {
    let mut bor = Vec::new();
    yigish(papka, &mut bor);
    for f in bor {
        if !kerakli.contains(&f) {
            let _ = fs::remove_file(f);
        }
    }
}

impl Loyiha {
    /// Cargo'ni ishga tushiradi. Xabarlardagi `.uzrust/src/*.rs` yo'llari asl `.uzrs` ga
    /// almashtiriladi va o'zbekchalashtiriladi. Natija: cargo'ning chiqish kodi.
    pub fn cargo(&self, args: &[&str]) -> i32 {
        let mut bola = Command::new("cargo")
            .args(args)
            .env("CARGO_TERM_COLOR", "never")
            .current_dir(&self.ildiz)
            .stderr(Stdio::piped())
            .spawn()
            .unwrap_or_else(|e| {
                eprintln!("xato: cargo topilmadi (Rust o'rnatilganmi? https://rustup.rs): {e}");
                exit(1)
            });
        for qator in BufReader::new(bola.stderr.take().unwrap())
            .lines()
            .map_while(Result::ok)
        {
            eprintln!("{}", self.ogir(&qator));
        }
        bola.wait().ok().and_then(|h| h.code()).unwrap_or(1)
    }

    fn ogir(&self, qator: &str) -> String {
        let mut s = qator.to_string();
        for (rs, uzrs) in &self.juftlar {
            s = s.replace(rs.as_str(), uzrs);
            // Windows'da cargo yo'llarni `\` bilan yozadi
            s = s.replace(&rs.replace('/', "\\"), uzrs);
        }
        cargo_xabari(&crate::atamalar(&s))
    }

    /// `cargo build` dan keyin bajariladigan faylni ishga tushiradi (stdin/stdout to'g'ridan-to'g'ri).
    pub fn ishga(&self, cargo_args: &[&str], dastur_args: &[String]) -> i32 {
        let mut qurish = vec!["build"];
        qurish.extend_from_slice(cargo_args);
        let kod = self.cargo(&qurish);
        if kod != 0 {
            return kod;
        }
        let mut ishga = vec!["run", "-q"];
        ishga.extend_from_slice(cargo_args);
        Command::new("cargo")
            .args(&ishga)
            .arg("--")
            .args(dastur_args)
            .current_dir(&self.ildiz)
            .status()
            .ok()
            .and_then(|h| h.code())
            .unwrap_or(1)
    }
}

/// Cargo'ning holat qatorlarini (Compiling, Finished, ...) o'zbekchalashtiradi.
fn cargo_xabari(qator: &str) -> String {
    let bosh = qator.trim_start();
    let joy = &qator[..qator.len() - bosh.len()];
    for (en, uz) in [
        ("Compiling", "Kompilyatsiya"),
        ("Checking", "Tekshirilmoqda"),
        ("Finished", "Tayyor"),
        ("Running", "Ishga tushdi"),
        ("Downloading", "Yuklanmoqda"),
        ("Downloaded", "Yuklandi"),
        ("Updating", "Yangilanmoqda"),
        ("Locking", "Qulflanmoqda"),
        ("Adding", "Qo'shildi"),
        ("Blocking", "Kutilmoqda"),
        ("Fresh", "O'zgarmagan"),
    ] {
        if let Some(qolgan) = bosh.strip_prefix(en) {
            if qolgan.starts_with(' ') {
                return format!("{joy}{uz}{qolgan}");
            }
        }
    }
    qator.to_string()
}

const ODDIY: &str = r#"funksiya asosiy() {
    deylik ism = "dunyo";
    yozln!("Salom, {}!", ism);
}
"#;

const SAYT: &str = r#"// uzrust'da yozilgan veb-sayt (axum + tokio).
// Ishga tushirish: uzrust ishga, keyin brauzerda http://127.0.0.1:3000

ishlat axum::{routing::get, Router};
ishlat axum::response::Html;

asinxron funksiya bosh_sahifa() -> Html<&'static str> {
    Html("<h1>Salom!</h1><p>Bu sayt uzrust'da yozilgan.</p>")
}

#[tokio::main]
asinxron funksiya asosiy() {
    deylik ilova = Router::yangi().route("/", get(bosh_sahifa));
    deylik tinglovchi = tokio::net::TcpListener::bind("127.0.0.1:3000").kut.och();
    yozln!("Sayt ishga tushdi: http://127.0.0.1:3000");
    axum::serve(tinglovchi, ilova).kut.och();
}
"#;

/// `uzrust yangi <nom> [--sayt]`: yangi loyiha papkasini yaratadi.
pub fn yangi(nom: &str, sayt: bool) {
    let papka = Path::new(nom);
    if papka.exists() {
        eprintln!("xato: '{nom}' allaqachon mavjud");
        exit(1);
    }
    let paket = papka
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("dastur")
        .replace(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '-', "_");
    let bogliqlar = if sayt {
        "axum = \"0.8\"\ntokio = { version = \"1\", features = [\"full\"] }\n"
    } else {
        ""
    };
    let cargo_toml = format!(
        "[package]\nname = \"{paket}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n\
         # uzrust: src/*.uzrs fayllar {CHIQISH}/ ga tarjima qilinadi.\n\
         # Kutubxona kerak bo'lsa: uzrust cargo add <nom>\n\
         [[bin]]\nname = \"{paket}\"\npath = \"{CHIQISH}/main.rs\"\n\n[dependencies]\n{bogliqlar}"
    );
    fs::create_dir_all(papka.join("src")).unwrap_or_else(|e| {
        eprintln!("xato: '{nom}' papkasini yaratib bo'lmadi: {e}");
        exit(1)
    });
    fs::write(papka.join("Cargo.toml"), cargo_toml).unwrap();
    fs::write(papka.join("src/asosiy.uzrs"), if sayt { SAYT } else { ODDIY }).unwrap();
    fs::write(papka.join(".gitignore"), "/target\n/.uzrust\n").unwrap();
    println!("Yaratildi: {nom}/");
    println!("  {nom}/Cargo.toml");
    println!("  {nom}/src/asosiy.uzrs");
    println!("\nIshga tushirish:\n  cd {nom}\n  uzrust ishga");
}
