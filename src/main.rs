mod loyiha;
mod lugat;
mod talqin;
mod tarjimon;

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{exit, Command};

const YORDAM: &str = "\
uzrust — o'zbekcha kalit so'zli Rust

Foydalanish:
  uzrust talqin  <fayl.uzrs>                    Interpretator bilan ishga tushiradi (Rust shart emas)
  uzrust muloqot                                Interaktiv rejim (kod yozib, darrov natija ko'rish)
  uzrust tekshir <fayl.uzrs | -> [--qisqa]      Ishga tushirmasdan sintaksis xatolarini tekshiradi
  uzrust ishga   <fayl.uzrs> [-- argumentlar]   Rust bilan kompilyatsiya qilib ishga tushiradi
  uzrust qur     <fayl.uzrs>                    Bajariladigan fayl yaratadi
  uzrust tarjima <fayl.uzrs>                    Rust kodini ekranga chiqaradi
  uzrust teskari <fayl.rs>                      Rust kodini o'zbekchaga o'giradi
  uzrust lugat                                  Barcha so'zlar ro'yxati
  uzrust versiya                                Versiyani ko'rsatadi

Cargo loyihalari (crates.io kutubxonalari bilan):
  uzrust yangi <nom> [--sayt]                   Yangi loyiha (--sayt: axum veb-sayt namunasi)
  uzrust ishga [--release] [-- argumentlar]     Loyihani kompilyatsiya qilib ishga tushiradi
  uzrust qur   [--release]                      Loyihani kompilyatsiya qiladi
  uzrust cargo <buyruq...>                      Istalgan cargo buyrug'i (add, test, check, ...)";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let buyruq = args.first().map(String::as_str).unwrap_or("");

    let uz_rust: HashMap<&str, &str> = lugat::LUGAT.iter().copied().collect();
    // bir nechta o'zbekcha so'z bir Rust so'ziga mos kelsa, birinchisi tanlanadi
    let rust_uz: HashMap<&str, &str> = lugat::LUGAT.iter().rev().map(|(u, r)| (*r, *u)).collect();

    match buyruq {
        "versiya" | "--version" | "-V" => println!("uzrust {}", env!("CARGO_PKG_VERSION")),
        "lugat" => {
            for (u, r) in lugat::LUGAT {
                println!("{u:<14} → {r}");
            }
        }
        "talqin" | "interpret" => {
            let yol = fayl_arg(&args).to_string();
            let manba = oqi(&yol);
            exit(katta_stekda(move || talqin::ishga_tushir(&manba, &yol)));
        }
        "tekshir" | "check" => {
            let yol = fayl_arg(&args);
            let manba = if yol == "-" {
                let mut s = String::new();
                std::io::Read::read_to_string(&mut std::io::stdin(), &mut s).expect("xato: kiritishni o'qib bo'lmadi");
                s
            } else {
                oqi(yol)
            };
            let qisqa = args.iter().any(|a| a == "--qisqa");
            match talqin::tekshir(&manba) {
                Ok(()) => {
                    if !qisqa {
                        println!("Xato topilmadi.");
                    }
                }
                Err(x) => {
                    if qisqa {
                        // VS Code kengaytmasi uchun: qator<TAB>xabar
                        println!("{}\t{}", x.qator, x.xabar);
                    } else {
                        eprint!("{}", talqin::xato_matni(&x, &manba, yol));
                    }
                    exit(1);
                }
            }
        }
        "muloqot" | "repl" => exit(katta_stekda(|| {
            talqin::muloqot();
            0
        })),
        "tarjima" => print!("{}", tarjimon::ogir(&oqi(fayl_arg(&args)), &uz_rust)),
        "teskari" => print!("{}", tarjimon::ogir(&oqi(fayl_arg(&args)), &rust_uz)),
        "yangi" | "new" => {
            let nom = fayl_arg(&args);
            loyiha::yangi(nom, args.iter().any(|a| a == "--sayt"));
        }
        "cargo" => {
            let l = loyiha_tarjimasi(&uz_rust);
            let qolgan: Vec<&str> = args.iter().skip(1).map(String::as_str).collect();
            exit(l.cargo(&qolgan));
        }
        "qur" | "build" if loyiha_rejimi(&args) => {
            let l = loyiha_tarjimasi(&uz_rust);
            let mut c = vec!["build"];
            c.extend(args.iter().skip(1).map(String::as_str));
            exit(l.cargo(&c));
        }
        "ishga" | "run" if loyiha_rejimi(&args) => {
            let l = loyiha_tarjimasi(&uz_rust);
            let (cargo_args, dastur_args) = match args.iter().skip(1).position(|a| a == "--") {
                Some(i) => (&args[1..i + 1], &args[i + 2..]),
                None => (&args[1..], &args[args.len()..]),
            };
            let c: Vec<&str> = cargo_args.iter().map(String::as_str).collect();
            exit(l.ishga(&c, dastur_args));
        }
        "qur" | "build" => {
            let bin = qur(fayl_arg(&args), &uz_rust);
            println!("Tayyor: {}", bin.display());
        }
        "ishga" | "run" => {
            let bin = qur(fayl_arg(&args), &uz_rust);
            let dastur_args: Vec<&String> = args.iter().skip(2).skip_while(|a| *a == "--").collect();
            let holat = Command::new(&bin).args(dastur_args).status().unwrap_or_else(|e| {
                eprintln!("xato: dasturni ishga tushirib bo'lmadi: {e}");
                exit(1)
            });
            exit(holat.code().unwrap_or(1));
        }
        _ => {
            println!("{YORDAM}");
            if !buyruq.is_empty() && buyruq != "yordam" && buyruq != "--help" {
                exit(2);
            }
        }
    }
}

/// Fayl ko'rsatilmagan (yoki faqat `--release` kabi bayroqlar berilgan) bo'lsa — loyiha rejimi.
fn loyiha_rejimi(args: &[String]) -> bool {
    args.get(1).map_or(true, |a| a.starts_with('-'))
}

fn loyiha_tarjimasi(lugat: &HashMap<&str, &str>) -> loyiha::Loyiha {
    let ildiz = loyiha::top().unwrap_or_else(|| {
        eprintln!(
            "xato: bu yerda uzrust loyihasi topilmadi (Cargo.toml va src/*.uzrs kerak).\n\
             Yangi loyiha: uzrust yangi <nom>   Bitta fayl: uzrust ishga <fayl.uzrs>"
        );
        exit(2)
    });
    loyiha::tarjima(&ildiz, lugat)
}

/// Interpretator chuqur rekursiya uchun katta stekda ishlaydi.
fn katta_stekda(f: impl FnOnce() -> i32 + Send + 'static) -> i32 {
    std::thread::Builder::new()
        .stack_size(1 << 30)
        .spawn(f)
        .expect("ip yaratib bo'lmadi")
        .join()
        .unwrap_or(101)
}

fn fayl_arg(args: &[String]) -> &str {
    args.get(1).map(String::as_str).unwrap_or_else(|| {
        eprintln!("xato: fayl ko'rsatilmagan\n\n{YORDAM}");
        exit(2)
    })
}

fn oqi(yol: &str) -> String {
    fs::read_to_string(yol).unwrap_or_else(|e| {
        eprintln!("xato: '{yol}' faylini o'qib bo'lmadi: {e}");
        exit(1)
    })
}

/// .uzrs faylni Rust'ga o'girib, rustc bilan kompilyatsiya qiladi.
fn qur(yol: &str, lugat: &HashMap<&str, &str>) -> PathBuf {
    let manba = oqi(yol);
    let rust_kod = tarjimon::ogir(&manba, lugat);

    let nom = Path::new(yol).file_stem().and_then(|s| s.to_str()).unwrap_or("dastur");
    let papka = Path::new(yol).parent().unwrap_or(Path::new(".")).join(".uzrust");
    fs::create_dir_all(&papka).expect("xato: .uzrust papkasini yaratib bo'lmadi");
    let rs = papka.join(format!("{nom}.rs"));
    let bin = papka.join(if cfg!(windows) {
        format!("{nom}.exe")
    } else {
        nom.to_string()
    });
    fs::write(&rs, rust_kod).expect("xato: oraliq faylni yozib bo'lmadi");

    let chiqish = Command::new("rustc")
        .args(["--edition", "2021", "--color", "never", "-o"])
        .arg(&bin)
        .arg(&rs)
        .output()
        .unwrap_or_else(|e| {
            eprintln!("xato: rustc topilmadi (Rust o'rnatilganmi?): {e}");
            exit(1)
        });

    let xabar = String::from_utf8_lossy(&chiqish.stderr);
    if !xabar.trim().is_empty() {
        eprint!("{}", xabarni_ogir(&xabar, &rs.to_string_lossy(), yol));
    }
    if !chiqish.status.success() {
        exit(1);
    }
    bin
}

/// Kompilyator xabarlarini o'zbekchalashtiradi va fayl yo'lini asl .uzrs ga almashtiradi.
fn xabarni_ogir(xabar: &str, rs_yol: &str, asl_yol: &str) -> String {
    atamalar(&xabar.replace(rs_yol, asl_yol))
}

/// Kompilyator atamalarini o'zbekchaga o'giradi.
pub fn atamalar(xabar: &str) -> String {
    let mut s = xabar.to_string();
    for (en, uz) in [
        ("error[", "xato["),
        ("error:", "xato:"),
        ("warning:", "ogohlantirish:"),
        ("help:", "maslahat:"),
        ("note:", "eslatma:"),
        ("aborting due to", "to'xtatildi, sababi:"),
        ("previous error", "oldingi xato"),
        ("generated", "ta yaratildi"),
    ] {
        s = s.replace(en, uz);
    }
    s
}
