//! Interpretator natijasini haqiqiy Rust kompilyatori bergan natija
//! (`.kutilgan` fayllar) bilan solishtiradi.

use std::path::Path;
use std::process::Command;

fn tekshir(papka: &str) {
    let mut soni = 0;
    for kirish in std::fs::read_dir(papka).unwrap() {
        let yol = kirish.unwrap().path();
        if yol.extension().and_then(|e| e.to_str()) != Some("uzrs") {
            continue;
        }
        let kutilgan_yol = yol.with_extension("kutilgan");
        if !Path::new(&kutilgan_yol).exists() {
            continue;
        }
        let chiqish = Command::new(env!("CARGO_BIN_EXE_uzrust"))
            .arg("talqin")
            .arg(&yol)
            .output()
            .unwrap();
        let olingan = String::from_utf8_lossy(&chiqish.stdout);
        let kutilgan = std::fs::read_to_string(&kutilgan_yol).unwrap();
        assert!(
            chiqish.status.success(),
            "{} xato bilan tugadi:\n{}",
            yol.display(),
            String::from_utf8_lossy(&chiqish.stderr)
        );
        assert_eq!(olingan, kutilgan, "{} natijasi mos kelmadi", yol.display());
        soni += 1;
    }
    assert!(soni > 0, "{papka} da dastur topilmadi");
}

#[test]
fn misollar() {
    tekshir("misollar");
}

#[test]
fn dasturlar() {
    tekshir("tests/dasturlar");
}

#[test]
fn xato_xabarlari() {
    let dir = std::env::temp_dir().join("uzrust_sinov");
    std::fs::create_dir_all(&dir).unwrap();
    let holatlar = [
        (
            "funksiya asosiy() {\n    deylik x = 5;\n    x = 6;\n}\n",
            "`x` o'zgarmas",
            1,
        ),
        (
            "funksiya asosiy() {\n    deylik v = vektor![1];\n    v[5];\n}\n",
            "indeks chegaradan tashqarida",
            101,
        ),
        ("funksiya asosiy() {\n    deylik x = 5\n    x;\n}\n", ":2", 1),
        (
            "funksiya asosiy() {\n    vahima!(\"yordam\");\n}\n",
            "vahima: yordam",
            101,
        ),
        ("funksiya boshqa() {}\n", "`asosiy` funksiyasi topilmadi", 1),
        (
            "asinxron funksiya salom() {}\nfunksiya asosiy() {}\n",
            "uzrust yangi mening_saytim --sayt",
            1,
        ),
    ];
    for (i, (kod, kutilgan, chiqish_kodi)) in holatlar.iter().enumerate() {
        let f = dir.join(format!("x{i}.uzrs"));
        std::fs::write(&f, kod).unwrap();
        let ch = Command::new(env!("CARGO_BIN_EXE_uzrust"))
            .arg("talqin")
            .arg(&f)
            .output()
            .unwrap();
        let xato = String::from_utf8_lossy(&ch.stderr);
        assert!(
            xato.contains(kutilgan),
            "{i}-holat: `{kutilgan}` kutilgan edi, olingan:\n{xato}"
        );
        assert_eq!(ch.status.code(), Some(*chiqish_kodi), "{i}-holat chiqish kodi");
    }
}
