//! Cargo loyiha rejimi: `uzrust yangi`, `uzrust ishga`, xato yo'llari.

use std::path::PathBuf;
use std::process::Command;

fn uzrust() -> Command {
    Command::new(env!("CARGO_BIN_EXE_uzrust"))
}

fn vaqtinchalik(nom: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("uzrust-loyiha-{nom}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

#[test]
fn yangi_ishga_va_xato() {
    let papka = vaqtinchalik("salom");
    let h = uzrust().args(["yangi", "salom"]).current_dir(&papka).status().unwrap();
    assert!(h.success());
    let loyiha = papka.join("salom");

    // modul bilan ikkinchi fayl
    std::fs::write(
        loyiha.join("src/asosiy.uzrs"),
        "modul hisob;\nfunksiya asosiy() {\n    yozln!(\"5! = {}\", hisob::faktorial(5));\n}\n",
    )
    .unwrap();
    std::fs::write(
        loyiha.join("src/hisob.uzrs"),
        "ochiq funksiya faktorial(n: u64) -> u64 {\n    agar n <= 1 { 1 } aks { n * faktorial(n - 1) }\n}\n",
    )
    .unwrap();
    let ch = uzrust().arg("ishga").current_dir(&loyiha).output().unwrap();
    assert!(ch.status.success(), "{}", String::from_utf8_lossy(&ch.stderr));
    assert_eq!(String::from_utf8_lossy(&ch.stdout), "5! = 120\n");

    // xato asl .uzrs fayl va qatorga ko'rsatilishi kerak
    std::fs::write(
        loyiha.join("src/hisob.uzrs"),
        "ochiq funksiya faktorial(n: u64) -> u64 {\n    agar n <= 1 { 1 } aks { n * faktoryal(n - 1) }\n}\n",
    )
    .unwrap();
    let ch = uzrust().arg("ishga").current_dir(loyiha.join("src")).output().unwrap();
    let xato = String::from_utf8_lossy(&ch.stderr);
    assert!(!ch.status.success());
    assert!(xato.contains("src/hisob.uzrs:2:"), "{xato}");
    assert!(xato.contains("xato["), "{xato}");

    // o'chirilgan faylning eski tarjimasi qolmasligi kerak
    std::fs::remove_file(loyiha.join("src/hisob.uzrs")).unwrap();
    std::fs::write(
        loyiha.join("src/asosiy.uzrs"),
        "funksiya asosiy() { yozln!(\"ok\"); }\n",
    )
    .unwrap();
    let ch = uzrust().arg("ishga").current_dir(&loyiha).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&ch.stdout), "ok\n");
    assert!(!loyiha.join(".uzrust/src/hisob.rs").exists());

    let _ = std::fs::remove_dir_all(&papka);
}

#[test]
fn loyihasiz_tushunarli_xato() {
    let papka = vaqtinchalik("bosh");
    let ch = uzrust().arg("ishga").current_dir(&papka).output().unwrap();
    assert_eq!(ch.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&ch.stderr).contains("loyihasi topilmadi"));
    let _ = std::fs::remove_dir_all(&papka);
}
