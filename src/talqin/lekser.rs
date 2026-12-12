//! Lekser: Rust ko'rinishiga o'girilgan kodni tokenlarga bo'ladi.

use super::Xato;

#[derive(Debug, Clone, PartialEq)]
pub enum T {
    Nom(String),
    Butun(i64),
    Kasr(f64),
    Satr(String),
    Belgi(char),
    Yorliq(String), // 'tashqi
    Belgisi(&'static str),
    Oxir,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub t: T,
    pub qator: usize,
}

const BELGILAR: &[&str] = &[
    "..=", "...", "<<=", ">>=", "::", "->", "=>", "==", "!=", "<=", ">=", "&&", "||", "+=", "-=", "*=", "/=", "%=",
    "^=", "&=", "|=", "..", "<<", "+", "-", "*", "/", "%", "=", "<", ">", "!", "&", "|", "^", ".", ",", ";", ":", "(",
    ")", "[", "]", "{", "}", "#", "?", "@", "$", "~",
];

pub fn tokenla(manba: &str) -> Result<Vec<Token>, Xato> {
    let b: Vec<char> = manba.chars().collect();
    let n = b.len();
    let mut i = 0;
    let mut qator = 1;
    let mut chiq = Vec::new();

    macro_rules! xato {
        ($($t:tt)*) => { return Err(Xato::yangi(qator, format!($($t)*))) };
    }

    while i < n {
        let c = b[i];
        if c == '\n' {
            qator += 1;
            i += 1;
            continue;
        }
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c == '/' && b.get(i + 1) == Some(&'/') {
            while i < n && b[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c == '/' && b.get(i + 1) == Some(&'*') {
            let mut d = 0;
            while i < n {
                if b[i] == '/' && b.get(i + 1) == Some(&'*') {
                    d += 1;
                    i += 2;
                } else if b[i] == '*' && b.get(i + 1) == Some(&'/') {
                    d -= 1;
                    i += 2;
                    if d == 0 {
                        break;
                    }
                } else {
                    if b[i] == '\n' {
                        qator += 1;
                    }
                    i += 1;
                }
            }
            continue;
        }
        let bosh_qator = qator;
        let mut tok = |t: T| chiq.push(Token { t, qator: bosh_qator });

        // Satrlar
        if c == '"' {
            i += 1;
            let mut s = String::new();
            loop {
                if i >= n {
                    xato!("satr yopilmagan");
                }
                let d = b[i];
                i += 1;
                match d {
                    '"' => break,
                    '\\' => {
                        let (ch, yangi_i) = escape(&b, i, qator)?;
                        i = yangi_i;
                        if let Some(ch) = ch {
                            s.push(ch);
                        }
                    }
                    '\n' => {
                        qator += 1;
                        s.push('\n');
                    }
                    _ => s.push(d),
                }
            }
            tok(T::Satr(s));
            continue;
        }
        // Xom satr r"..." / r#"..."#
        if c == 'r'
            && (b.get(i + 1) == Some(&'"')
                || (b.get(i + 1) == Some(&'#') && matches!(b.get(i + 2), Some('"') | Some('#'))))
        {
            i += 1;
            let mut p = 0;
            while b.get(i) == Some(&'#') {
                p += 1;
                i += 1;
            }
            i += 1; // "
            let mut s = String::new();
            loop {
                if i >= n {
                    xato!("xom satr yopilmagan");
                }
                if b[i] == '"' && (1..=p).all(|k| b.get(i + k) == Some(&'#')) {
                    i += 1 + p;
                    break;
                }
                if b[i] == '\n' {
                    qator += 1;
                }
                s.push(b[i]);
                i += 1;
            }
            tok(T::Satr(s));
            continue;
        }
        // Bayt belgi b'a'
        if c == 'b' && b.get(i + 1) == Some(&'\'') {
            i += 2;
            let (ch, yangi_i) = if b.get(i) == Some(&'\\') {
                let (ch, j) = escape(&b, i + 1, qator)?;
                (ch.unwrap_or('\0'), j)
            } else {
                (b[i], i + 1)
            };
            i = yangi_i;
            if b.get(i) != Some(&'\'') {
                xato!("bayt belgisi noto'g'ri");
            }
            i += 1;
            tok(T::Butun(ch as i64));
            continue;
        }
        // Belgi yoki yorliq
        if c == '\'' {
            if b.get(i + 1) == Some(&'\\') {
                let (ch, j) = escape(&b, i + 2, qator)?;
                if b.get(j) != Some(&'\'') {
                    xato!("belgi literali yopilmagan");
                }
                i = j + 1;
                tok(T::Belgi(ch.unwrap_or('\0')));
            } else if b.get(i + 2) == Some(&'\'') {
                tok(T::Belgi(b[i + 1]));
                i += 3;
            } else {
                i += 1;
                let bosh = i;
                while i < n && (b[i].is_alphanumeric() || b[i] == '_') {
                    i += 1;
                }
                tok(T::Yorliq(b[bosh..i].iter().collect()));
            }
            continue;
        }
        // Nomlar
        if c.is_alphabetic() || c == '_' {
            let bosh = i;
            if c == 'r' && b.get(i + 1) == Some(&'#') {
                i += 2;
            }
            let nom_bosh = i;
            while i < n && (b[i].is_alphanumeric() || b[i] == '_') {
                i += 1;
            }
            let _ = bosh;
            tok(T::Nom(b[nom_bosh..i].iter().collect()));
            continue;
        }
        // Sonlar
        if c.is_ascii_digit() {
            let bosh = i;
            if c == '0' && matches!(b.get(i + 1), Some('x') | Some('b') | Some('o')) {
                let asos = match b[i + 1] {
                    'x' => 16,
                    'b' => 2,
                    _ => 8,
                };
                i += 2;
                let mut s = String::new();
                while i < n && (b[i].is_ascii_hexdigit() || b[i] == '_') {
                    if b[i] != '_' {
                        s.push(b[i]);
                    }
                    i += 1;
                }
                // qo'shimcha (u8, i32 ...)
                while i < n && b[i].is_alphanumeric() {
                    i += 1;
                }
                match i64::from_str_radix(&s, asos) {
                    Ok(v) => tok(T::Butun(v)),
                    Err(_) => xato!("noto'g'ri son"),
                }
                continue;
            }
            let mut kasr = false;
            while i < n && (b[i].is_ascii_digit() || b[i] == '_') {
                i += 1;
            }
            if b.get(i) == Some(&'.') && b.get(i + 1).is_some_and(|c| c.is_ascii_digit()) {
                kasr = true;
                i += 1;
                while i < n && (b[i].is_ascii_digit() || b[i] == '_') {
                    i += 1;
                }
            } else if b.get(i) == Some(&'.')
                && !b
                    .get(i + 1)
                    .is_some_and(|c| *c == '.' || c.is_alphabetic() || *c == '_')
            {
                // 1. ko'rinishi
                kasr = true;
                i += 1;
            }
            if matches!(b.get(i), Some('e') | Some('E'))
                && b.get(i + 1)
                    .is_some_and(|c| c.is_ascii_digit() || *c == '-' || *c == '+')
            {
                kasr = true;
                i += 2;
                while i < n && b[i].is_ascii_digit() {
                    i += 1;
                }
            }
            let matn: String = b[bosh..i].iter().filter(|c| **c != '_').collect();
            let qosh_bosh = i;
            while i < n && (b[i].is_alphanumeric() || b[i] == '_') {
                i += 1;
            }
            let qoshimcha: String = b[qosh_bosh..i].iter().collect();
            if qoshimcha.starts_with('f') {
                kasr = true;
            }
            if kasr {
                tok(T::Kasr(matn.trim_end_matches('.').parse().unwrap_or(0.0)));
            } else {
                match matn.parse::<i64>() {
                    Ok(v) => tok(T::Butun(v)),
                    Err(_) => xato!("son juda katta: {matn}"),
                }
            }
            continue;
        }
        // Belgilar
        let mut topildi = false;
        for b_ in BELGILAR {
            let len = b_.chars().count();
            if i + len <= n && b[i..i + len].iter().copied().eq(b_.chars()) {
                tok(T::Belgisi(b_));
                i += len;
                topildi = true;
                break;
            }
        }
        if !topildi {
            xato!("tanish bo'lmagan belgi: '{c}'");
        }
    }
    chiq.push(Token { t: T::Oxir, qator });
    Ok(chiq)
}

fn escape(b: &[char], i: usize, qator: usize) -> Result<(Option<char>, usize), Xato> {
    let c = *b.get(i).ok_or_else(|| Xato::yangi(qator, "satr tugamadi".into()))?;
    let ch = match c {
        'n' => '\n',
        't' => '\t',
        'r' => '\r',
        '0' => '\0',
        '\\' => '\\',
        '"' => '"',
        '\'' => '\'',
        '\n' => {
            // qator davomi: keyingi bo'shliqlarni tashlab yuboradi
            let mut j = i + 1;
            while j < b.len() && b[j].is_whitespace() {
                j += 1;
            }
            return Ok((None, j));
        }
        'x' => {
            let s: String = b[i + 1..i + 3].iter().collect();
            let v = u32::from_str_radix(&s, 16).map_err(|_| Xato::yangi(qator, "noto'g'ri \\x".into()))?;
            return Ok((char::from_u32(v), i + 3));
        }
        'u' => {
            let mut j = i + 2;
            let mut s = String::new();
            while j < b.len() && b[j] != '}' {
                s.push(b[j]);
                j += 1;
            }
            let v = u32::from_str_radix(&s, 16).map_err(|_| Xato::yangi(qator, "noto'g'ri \\u{..}".into()))?;
            return Ok((char::from_u32(v), j + 1));
        }
        _ => return Err(Xato::yangi(qator, format!("noma'lum escape: \\{c}"))),
    };
    Ok((Some(ch), i + 1))
}
