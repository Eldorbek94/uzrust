//! Kodni so'zma-so'z o'giradi. Satrlar, izohlar, belgi literallari va
//! lifetime'lar o'zgarmaydi; faqat identifikatorlar lug'at orqali almashtiriladi.
//! Qatorlar soni o'zgarmaydi, shuning uchun kompilyator xatolaridagi qator
//! raqamlari asl .uzrs faylga mos keladi.

use std::collections::HashMap;

pub fn ogir(manba: &str, lugat: &HashMap<&str, &str>) -> String {
    let b: Vec<char> = manba.chars().collect();
    let mut chiq = String::with_capacity(manba.len());
    let mut i = 0;
    let n = b.len();

    while i < n {
        let c = b[i];

        // Bir qatorli izoh
        if c == '/' && i + 1 < n && b[i + 1] == '/' {
            while i < n && b[i] != '\n' {
                chiq.push(b[i]);
                i += 1;
            }
            continue;
        }
        // Ko'p qatorli (ichma-ich) izoh
        if c == '/' && i + 1 < n && b[i + 1] == '*' {
            let mut chuqurlik = 0;
            while i < n {
                if b[i] == '/' && i + 1 < n && b[i + 1] == '*' {
                    chuqurlik += 1;
                    chiq.push_str("/*");
                    i += 2;
                } else if b[i] == '*' && i + 1 < n && b[i + 1] == '/' {
                    chuqurlik -= 1;
                    chiq.push_str("*/");
                    i += 2;
                    if chuqurlik == 0 {
                        break;
                    }
                } else {
                    chiq.push(b[i]);
                    i += 1;
                }
            }
            continue;
        }
        // Oddiy satr
        if c == '"' {
            i = satr_nusxa(&b, i, &mut chiq);
            continue;
        }
        // Belgi literali yoki lifetime
        if c == '\'' {
            if i + 1 < n && b[i + 1] == '\\' {
                // '\n', '\'', '\u{..}'
                chiq.push('\'');
                i += 1;
                while i < n {
                    chiq.push(b[i]);
                    if b[i] == '\\' && i + 1 < n {
                        chiq.push(b[i + 1]);
                        i += 2;
                        continue;
                    }
                    i += 1;
                    if b[i - 1] == '\'' {
                        break;
                    }
                }
            } else if i + 2 < n && b[i + 2] == '\'' {
                chiq.extend(&b[i..i + 3]);
                i += 3;
            } else {
                // lifetime: 'a, 'static — tarjima qilinmaydi
                chiq.push('\'');
                i += 1;
                while i < n && (b[i].is_alphanumeric() || b[i] == '_') {
                    chiq.push(b[i]);
                    i += 1;
                }
            }
            continue;
        }
        // Identifikator
        if c.is_alphabetic() || c == '_' {
            let bosh = i;
            while i < n && (b[i].is_alphanumeric() || b[i] == '_') {
                i += 1;
            }
            let soz: String = b[bosh..i].iter().collect();
            let keyingi = b.get(i).copied();

            // Xom identifikator r#nom — o'zgarmaydi
            if soz == "r" && keyingi == Some('#') && b.get(i + 1).is_some_and(|c| c.is_alphabetic() || *c == '_') {
                chiq.push_str("r#");
                i += 1;
                while i < n && (b[i].is_alphanumeric() || b[i] == '_') {
                    chiq.push(b[i]);
                    i += 1;
                }
                continue;
            }
            // Xom satr r"..", r#".."#, br"..", cr".."
            if matches!(soz.as_str(), "r" | "br" | "cr") && matches!(keyingi, Some('"') | Some('#')) {
                chiq.push_str(&soz);
                let mut panjara = 0;
                while i < n && b[i] == '#' {
                    chiq.push('#');
                    panjara += 1;
                    i += 1;
                }
                if i < n && b[i] == '"' {
                    chiq.push('"');
                    i += 1;
                    while i < n {
                        if b[i] == '"' && (1..=panjara).all(|k| b.get(i + k) == Some(&'#')) {
                            chiq.push('"');
                            for _ in 0..panjara {
                                chiq.push('#');
                            }
                            i += 1 + panjara;
                            break;
                        }
                        chiq.push(b[i]);
                        i += 1;
                    }
                }
                continue;
            }
            // b"..", c".." — prefiksli satr
            if matches!(soz.as_str(), "b" | "c") && keyingi == Some('"') {
                chiq.push_str(&soz);
                i = satr_nusxa(&b, i, &mut chiq);
                continue;
            }

            match lugat.get(soz.as_str()) {
                Some(t) => chiq.push_str(t),
                None => chiq.push_str(&soz),
            }
            continue;
        }
        // Raqamlar (1u8, 0xFF kabi qo'shimchalar tarjima qilinmasin)
        if c.is_ascii_digit() {
            while i < n && (b[i].is_alphanumeric() || b[i] == '_') {
                chiq.push(b[i]);
                i += 1;
            }
            continue;
        }

        chiq.push(c);
        i += 1;
    }
    chiq
}

/// `"` dan boshlab yopuvchi `"` gacha nusxa oladi; keyingi indeksni qaytaradi.
fn satr_nusxa(b: &[char], mut i: usize, chiq: &mut String) -> usize {
    chiq.push('"');
    i += 1;
    while i < b.len() {
        let c = b[i];
        chiq.push(c);
        i += 1;
        if c == '\\' && i < b.len() {
            chiq.push(b[i]);
            i += 1;
        } else if c == '"' {
            break;
        }
    }
    i
}

#[cfg(test)]
mod testlar {
    use super::*;

    fn uz() -> HashMap<&'static str, &'static str> {
        crate::lugat::LUGAT.iter().copied().collect()
    }

    #[test]
    fn kalit_sozlar() {
        assert_eq!(ogir("deylik ozgar x = 5;", &uz()), "let mut x = 5;");
    }

    #[test]
    fn satr_va_izoh_ozgarmaydi() {
        let k = "yozln!(\"agar \\\" deylik\"); // agar\n/* agar /* ichki */ toki */ agar";
        assert_eq!(
            ogir(k, &uz()),
            "println!(\"agar \\\" deylik\"); // agar\n/* agar /* ichki */ toki */ if"
        );
    }

    #[test]
    fn lifetime_va_belgi() {
        assert_eq!(
            ogir("funksiya f<'ozi>(x: &'ozi str) -> char { 'a' } '\\''", &uz()),
            "fn f<'ozi>(x: &'ozi str) -> char { 'a' } '\\''"
        );
    }

    #[test]
    fn xom_satr_va_identifikator() {
        assert_eq!(
            ogir("deylik r#agar = r#\"agar \" toki\"#; b\"agar\"", &uz()),
            "let r#agar = r#\"agar \" toki\"#; b\"agar\""
        );
    }
}
