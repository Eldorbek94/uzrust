//! Ichki turlarning metodlari va ichki funksiyalar.

use super::ijro::{kasr, Interp, Oqim, R};
use super::qiymat::*;
use super::uz;
use std::cmp::Ordering;
use std::rc::Rc;

impl Interp {
    fn arg(&self, a: &[Q], i: usize, nom: &str) -> R<Q> {
        match a.get(i) {
            Some(q) => Ok(q.clone()),
            None => self.xato(format!("`{}` metodiga {}-argument kerak", uz(nom), i + 1)),
        }
    }

    fn satr_ol(&self, q: &Q) -> R<String> {
        match d(q) {
            Q::Str(s) => Ok(s.borrow().clone()),
            Q::Char(c) => Ok(c.to_string()),
            q => self.xato(format!("satr kutilgan edi, {} berildi", q.tur_nomi())),
        }
    }

    fn mantiq(&mut self, f: &Q, args: Vec<Q>) -> R<bool> {
        match d(&self.chaqir(f, args)?) {
            Q::Bool(b) => Ok(b),
            q => self.xato(format!(
                "yopilma `rost`/`yolgon` qaytarishi kerak, {} qaytardi",
                q.tur_nomi()
            )),
        }
    }

    fn tartib_ol(&self, q: &Q) -> R<Ordering> {
        match d(q) {
            Q::Enum(e) if e.tur.as_ref() == "Ordering" => Ok(match e.variant.as_ref() {
                "Less" => Ordering::Less,
                "Equal" => Ordering::Equal,
                _ => Ordering::Greater,
            }),
            q => self.xato(format!("Ordering kutilgan edi, {} berildi", q.tur_nomi())),
        }
    }

    fn sol(&self, a: &Q, b: &Q) -> R<Ordering> {
        match solishtir(a, b) {
            Some(o) => Ok(o),
            None => self.xato(format!(
                "{} va {} ni solishtirib bo'lmaydi",
                d(a).tur_nomi(),
                d(b).tur_nomi()
            )),
        }
    }

    fn turlar(v: &Q) -> Vec<String> {
        match v {
            Q::Struct(o) => vec![o.borrow().tur.to_string()],
            Q::Enum(e) => vec![e.tur.to_string()],
            Q::Int(_) => ["i32", "i64", "u32", "u64", "usize", "isize", "u8", "i8", "u16", "i16"]
                .map(String::from)
                .to_vec(),
            Q::Float(_) => vec!["f64".into(), "f32".into()],
            Q::Str(_) => vec!["String".into(), "str".into()],
            Q::Char(_) => vec!["char".into()],
            Q::Bool(_) => vec!["bool".into()],
            Q::Vec(_) => vec!["Vec".into()],
            _ => vec![],
        }
    }

    pub fn metod(&mut self, ob: Q, nom: &str, turbo: Option<&str>, a: Vec<Q>) -> R<Q> {
        // Standart qiymatni (or_default) kerakli turga aylantirish
        if let Q::Ref(j) = &ob {
            if matches!(j.ol(), Q::Standart) {
                let yangi = match nom {
                    "push" | "extend" | "append" | "len" | "iter" | "is_empty" => Some(vektor(vec![])),
                    "push_str" => Some(satr("")),
                    "insert" if a.len() == 2 => Some(Q::Map(hj(Xarita::yangi(false)))),
                    "insert" => Some(Q::Set(hj(Xarita::yangi(false)))),
                    _ => None,
                };
                if let Some(y) = yangi {
                    j.qoy(y);
                }
            }
        }
        let v = d(&ob);
        // foydalanuvchi metodlari
        for t in Self::turlar(&v) {
            if let Some(f) = self.metodlar.get(&t).and_then(|m| m.get(nom)).cloned() {
                if !f.ozi {
                    return self.xato(format!(
                        "`{}` — bog'langan funksiya, uni `{t}::{}(...)` deb chaqiring",
                        uz(nom),
                        uz(nom)
                    ));
                }
                return self.funksiya_chaqir(&f, Some(ob), a, Some(t.as_str().into()));
            }
        }
        // umumiy metodlar
        match nom {
            "clone" | "to_owned" => return Ok(chuqur(&v)),
            "cloned" if !matches!(v, Q::Vec(_) | Q::Enum(_)) => return Ok(chuqur(&v)),
            "to_string" if !matches!(v, Q::Vec(_)) => return Ok(satr(self.korsat(&v, false, false)?)),
            "eq" => return Ok(Q::Bool(teng(&v, &self.arg(&a, 0, nom)?))),
            "ne" => return Ok(Q::Bool(!teng(&v, &self.arg(&a, 0, nom)?))),
            "cmp" | "total_cmp" => return Ok(tartib(self.sol(&v, &self.arg(&a, 0, nom)?)?)),
            "partial_cmp" => return Ok(ixtiyoriy(solishtir(&v, &self.arg(&a, 0, nom)?).map(tartib))),
            "lt" => return Ok(Q::Bool(self.sol(&v, &self.arg(&a, 0, nom)?)?.is_lt())),
            "gt" => return Ok(Q::Bool(self.sol(&v, &self.arg(&a, 0, nom)?)?.is_gt())),
            "le" => return Ok(Q::Bool(self.sol(&v, &self.arg(&a, 0, nom)?)?.is_le())),
            "ge" => return Ok(Q::Bool(self.sol(&v, &self.arg(&a, 0, nom)?)?.is_ge())),
            "into" | "as_ref" | "as_mut" | "borrow" | "borrow_mut" | "as_str" | "as_slice" | "as_mut_slice"
            | "by_ref" | "lock" | "as_deref" | "as_deref_mut" | "peekable" | "into_inner" | "get_ref" | "deref"
            | "to_vec" | "as_path"
                if !matches!(v, Q::Vec(_)) || matches!(nom, "as_slice" | "as_mut_slice" | "by_ref" | "peekable") =>
            {
                if matches!(nom, "lock") && matches!(v, Q::Stdin | Q::Stdout) {
                    return Ok(v);
                }
                return Ok(if matches!(nom, "as_mut" | "borrow_mut") { ob } else { v });
            }
            _ => {}
        }
        match &v {
            Q::Int(n) => self.int_metod(*n, nom, &a),
            Q::Float(f) => self.float_metod(*f, nom, &a),
            Q::Char(c) => self.char_metod(*c, nom, &a),
            Q::Bool(b) => match nom {
                "then" => {
                    if *b {
                        Ok(bor(self.chaqir(&a[0], vec![])?))
                    } else {
                        Ok(yoq())
                    }
                }
                "then_some" => Ok(if *b { bor(self.arg(&a, 0, nom)?) } else { yoq() }),
                "not" => Ok(Q::Bool(!b)),
                _ => self.yoq_metod(&v, nom),
            },
            Q::Str(s) => self.str_metod(s.clone(), nom, turbo, &a),
            Q::Vec(r) => self.vec_metod(r.clone(), nom, turbo, a),
            Q::Range(x, y) => match nom {
                "contains" => {
                    let n = self.butun(&self.arg(&a, 0, nom)?)?;
                    Ok(Q::Bool(n >= *x && y.is_none_or(|y| n < y)))
                }
                "len" => Ok(Q::Int((y.unwrap_or(*x) - x).max(0))),
                "is_empty" => Ok(Q::Bool(y.is_some_and(|y| y <= *x))),
                "take" if y.is_none() => {
                    let k = self.butun(&self.arg(&a, 0, nom)?)?;
                    Ok(vektor((*x..*x + k).map(Q::Int).collect()))
                }
                "next" => Ok(ixtiyoriy(if y.is_none_or(|y| *x < y) {
                    Some(Q::Int(*x))
                } else {
                    None
                })),
                "sum" if y.is_some() => {
                    let (a_, b_) = (*x as i128, y.unwrap() as i128);
                    if b_ <= a_ {
                        return Ok(Q::Int(0));
                    }
                    let s = (a_ + b_ - 1) * (b_ - a_) / 2;
                    i64::try_from(s)
                        .map(Q::Int)
                        .or_else(|_| self.vahima("son toshib ketdi (overflow)"))
                }
                _ => {
                    let l = self.royxat(&v)?;
                    self.vec_metod(hj(l), nom, turbo, a)
                }
            },
            Q::Map(m) => self.map_metod(m.clone(), nom, turbo, a),
            Q::Set(m) => self.set_metod(m.clone(), nom, turbo, a),
            Q::Kirish(m, k) => {
                let x = m.borrow_mut();
                match nom {
                    "or_insert" | "or_insert_with" | "or_default" | "or_insert_with_key" => {
                        let i = match x.top(k) {
                            Some(i) => i,
                            None => {
                                drop(x);
                                let yangi = match nom {
                                    "or_insert" => self.arg(&a, 0, nom)?,
                                    "or_insert_with" => self.chaqir(&a[0], vec![])?,
                                    "or_insert_with_key" => self.chaqir(&a[0], vec![(**k).clone()])?,
                                    _ => Q::Standart,
                                };
                                let mut x = m.borrow_mut();
                                x.qosh((**k).clone(), yangi);
                                x.top(k).unwrap()
                            }
                        };
                        Ok(Q::Ref(Joy::Qiymat(m.clone(), i)))
                    }
                    "and_modify" => {
                        if let Some(i) = x.top(k) {
                            drop(x);
                            self.chaqir(&a[0], vec![Q::Ref(Joy::Qiymat(m.clone(), i))])?;
                        }
                        Ok(v.clone())
                    }
                    "key" => Ok((**k).clone()),
                    _ => {
                        drop(x);
                        self.yoq_metod(&v, nom)
                    }
                }
            }
            Q::Enum(e) => self.enum_metod(&v, e.clone(), nom, turbo, a),
            Q::Tuple(_) => self.yoq_metod(&v, nom),
            Q::Formatter(b) => match nom {
                "write_str" | "pad" => {
                    let s = self.satr_ol(&self.arg(&a, 0, nom)?)?;
                    b.borrow_mut().push_str(&s);
                    Ok(yaxshi(Q::Unit))
                }
                "width" | "precision" => Ok(yoq()),
                "alternate" => Ok(Q::Bool(false)),
                _ => self.yoq_metod(&v, nom),
            },
            Q::Stdin => match nom {
                "read_line" => {
                    let s = self.qator_oqi();
                    let n = s.len();
                    match d(&self.arg(&a, 0, nom)?) {
                        Q::Str(t) => t.borrow_mut().push_str(&s),
                        _ => return self.xato("`read_line` ga `&ozgar Satr` berilishi kerak"),
                    }
                    Ok(yaxshi(Q::Int(n as i64)))
                }
                "read_to_string" => {
                    let mut hammasi = String::new();
                    loop {
                        let s = self.qator_oqi();
                        if s.is_empty() {
                            break;
                        }
                        hammasi.push_str(&s);
                    }
                    let n = hammasi.len();
                    if let Q::Str(t) = d(&self.arg(&a, 0, nom)?) {
                        t.borrow_mut().push_str(&hammasi);
                    }
                    Ok(yaxshi(Q::Int(n as i64)))
                }
                "lines" => {
                    let mut r = Vec::new();
                    loop {
                        let s = self.qator_oqi();
                        if s.is_empty() {
                            break;
                        }
                        r.push(yaxshi(satr(s.trim_end_matches(['\n', '\r']))));
                    }
                    Ok(vektor(r))
                }
                _ => self.yoq_metod(&v, nom),
            },
            Q::Stdout => match nom {
                "flush" => {
                    self.tozala();
                    Ok(yaxshi(Q::Unit))
                }
                _ => self.yoq_metod(&v, nom),
            },
            Q::Struct(_) => self.yoq_metod(&v, nom),
            _ => self.yoq_metod(&v, nom),
        }
    }

    fn yoq_metod(&self, v: &Q, nom: &str) -> R<Q> {
        self.xato(format!("{} turida `{}` metodi yo'q", v.tur_nomi(), uz(nom)))
    }

    pub fn qator_oqi(&mut self) -> String {
        self.tozala();
        if let Some(k) = &mut self.kirish {
            return k.pop_front().map(|s| s + "\n").unwrap_or_default();
        }
        let mut s = String::new();
        let _ = std::io::stdin().read_line(&mut s);
        s
    }

    fn int_metod(&mut self, n: i64, nom: &str, a: &[Q]) -> R<Q> {
        let x = || -> R<Q> { Ok(d(a.first().unwrap_or(&Q::Unit))) };
        let ix = |s: &Self| -> R<i64> { s.butun(&s.arg(a, 0, nom)?) };
        let toshdi = |s: &Self| s.vahima::<Q>("son toshib ketdi (overflow)");
        Ok(match nom {
            "abs" => match n.checked_abs() {
                Some(v) => Q::Int(v),
                None => return toshdi(self),
            },
            "pow" => match n.checked_pow(ix(self)? as u32) {
                Some(v) => Q::Int(v),
                None => return toshdi(self),
            },
            "min" | "max" => {
                let y = x()?;
                if let Q::Float(_) = y {
                    return self.float_metod(n as f64, nom, a);
                }
                let y = self.butun(&y)?;
                Q::Int(if nom == "min" { n.min(y) } else { n.max(y) })
            }
            "clamp" => Q::Int(n.clamp(self.butun(&a[0])?, self.butun(&a[1])?)),
            "signum" => Q::Int(n.signum()),
            "is_positive" => Q::Bool(n > 0),
            "is_negative" => Q::Bool(n < 0),
            "rem_euclid" => {
                let y = ix(self)?;
                if y == 0 {
                    return self.vahima("nolga bo'lish");
                }
                Q::Int(n.rem_euclid(y))
            }
            "div_euclid" => {
                let y = ix(self)?;
                if y == 0 {
                    return self.vahima("nolga bo'lish");
                }
                Q::Int(n.div_euclid(y))
            }
            "checked_add" => ixtiyoriy(n.checked_add(ix(self)?).map(Q::Int)),
            "checked_sub" => ixtiyoriy(n.checked_sub(ix(self)?).map(Q::Int)),
            "checked_mul" => ixtiyoriy(n.checked_mul(ix(self)?).map(Q::Int)),
            "checked_div" => ixtiyoriy(n.checked_div(ix(self)?).map(Q::Int)),
            "checked_rem" => ixtiyoriy(n.checked_rem(ix(self)?).map(Q::Int)),
            "checked_pow" => ixtiyoriy(n.checked_pow(ix(self)? as u32).map(Q::Int)),
            "saturating_sub" => Q::Int(n.saturating_sub(ix(self)?)),
            "saturating_add" => Q::Int(n.saturating_add(ix(self)?)),
            "saturating_mul" => Q::Int(n.saturating_mul(ix(self)?)),
            "wrapping_add" => Q::Int(n.wrapping_add(ix(self)?)),
            "wrapping_sub" => Q::Int(n.wrapping_sub(ix(self)?)),
            "wrapping_mul" => Q::Int(n.wrapping_mul(ix(self)?)),
            "abs_diff" => Q::Int((n - ix(self)?).abs()),
            "count_ones" => Q::Int(n.count_ones() as i64),
            "trailing_zeros" => Q::Int(n.trailing_zeros() as i64),
            "isqrt" => Q::Int((n as f64).sqrt() as i64),
            "is_power_of_two" => Q::Bool(n > 0 && (n & (n - 1)) == 0),
            "sqrt" | "powi" | "powf" | "sin" | "cos" | "floor" | "ceil" | "round" => {
                return self.float_metod(n as f64, nom, a)
            }
            _ => return self.yoq_metod(&Q::Int(n), nom),
        })
    }

    fn float_metod(&mut self, f: f64, nom: &str, a: &[Q]) -> R<Q> {
        let y = |s: &Self| -> R<f64> { Ok(kasr(&d(&s.arg(a, 0, nom)?))) };
        Ok(Q::Float(match nom {
            "sqrt" => f.sqrt(),
            "cbrt" => f.cbrt(),
            "abs" => f.abs(),
            "powi" => f.powi(self.butun(&self.arg(a, 0, nom)?)? as i32),
            "powf" => f.powf(y(self)?),
            "floor" => f.floor(),
            "ceil" => f.ceil(),
            "round" => f.round(),
            "trunc" => f.trunc(),
            "fract" => f.fract(),
            "sin" => f.sin(),
            "cos" => f.cos(),
            "tan" => f.tan(),
            "asin" => f.asin(),
            "acos" => f.acos(),
            "atan" => f.atan(),
            "atan2" => f.atan2(y(self)?),
            "exp" => f.exp(),
            "ln" => f.ln(),
            "log10" => f.log10(),
            "log2" => f.log2(),
            "log" => f.log(y(self)?),
            "min" => f.min(y(self)?),
            "max" => f.max(y(self)?),
            "clamp" => f.clamp(kasr(&d(&a[0])), kasr(&d(&a[1]))),
            "signum" => f.signum(),
            "hypot" => f.hypot(y(self)?),
            "to_degrees" => f.to_degrees(),
            "to_radians" => f.to_radians(),
            "recip" => f.recip(),
            "mul_add" => f.mul_add(kasr(&d(&a[0])), kasr(&d(&a[1]))),
            "is_nan" => return Ok(Q::Bool(f.is_nan())),
            "is_finite" => return Ok(Q::Bool(f.is_finite())),
            "is_infinite" => return Ok(Q::Bool(f.is_infinite())),
            "is_sign_negative" => return Ok(Q::Bool(f.is_sign_negative())),
            "is_sign_positive" => return Ok(Q::Bool(f.is_sign_positive())),
            _ => return self.yoq_metod(&Q::Float(f), nom),
        }))
    }

    fn char_metod(&mut self, c: char, nom: &str, a: &[Q]) -> R<Q> {
        let radix = |s: &Self| -> R<u32> { Ok(s.butun(&s.arg(a, 0, nom)?)? as u32) };
        Ok(match nom {
            "is_alphabetic" => Q::Bool(c.is_alphabetic()),
            "is_numeric" => Q::Bool(c.is_numeric()),
            "is_alphanumeric" => Q::Bool(c.is_alphanumeric()),
            "is_whitespace" => Q::Bool(c.is_whitespace()),
            "is_uppercase" => Q::Bool(c.is_uppercase()),
            "is_lowercase" => Q::Bool(c.is_lowercase()),
            "is_control" => Q::Bool(c.is_control()),
            "is_ascii" => Q::Bool(c.is_ascii()),
            "is_ascii_digit" => Q::Bool(c.is_ascii_digit()),
            "is_ascii_alphabetic" => Q::Bool(c.is_ascii_alphabetic()),
            "is_ascii_alphanumeric" => Q::Bool(c.is_ascii_alphanumeric()),
            "is_ascii_uppercase" => Q::Bool(c.is_ascii_uppercase()),
            "is_ascii_lowercase" => Q::Bool(c.is_ascii_lowercase()),
            "is_ascii_punctuation" => Q::Bool(c.is_ascii_punctuation()),
            "is_ascii_whitespace" => Q::Bool(c.is_ascii_whitespace()),
            "is_digit" => Q::Bool(c.is_digit(radix(self)?)),
            "to_digit" => ixtiyoriy(c.to_digit(radix(self)?).map(|d| Q::Int(d as i64))),
            "to_uppercase" => satr(c.to_uppercase().collect::<String>()),
            "to_lowercase" => satr(c.to_lowercase().collect::<String>()),
            "to_ascii_uppercase" => Q::Char(c.to_ascii_uppercase()),
            "to_ascii_lowercase" => Q::Char(c.to_ascii_lowercase()),
            "eq_ignore_ascii_case" => match d(&self.arg(a, 0, nom)?) {
                Q::Char(b) => Q::Bool(c.eq_ignore_ascii_case(&b)),
                _ => Q::Bool(false),
            },
            "len_utf8" => Q::Int(c.len_utf8() as i64),
            "max" | "min" => {
                let b = d(&self.arg(a, 0, nom)?);
                let o = self.sol(&Q::Char(c), &b)?;
                if (nom == "max") == o.is_ge() {
                    Q::Char(c)
                } else {
                    b
                }
            }
            _ => return self.yoq_metod(&Q::Char(c), nom),
        })
    }

    /// Satr metodlari uchun "naqsh" argumenti: satr, belgi yoki yopilma.
    fn str_mos(&mut self, p: &Q, c: char) -> R<bool> {
        match d(p) {
            Q::Char(x) => Ok(x == c),
            Q::Closure(_) | Q::Func(..) | Q::Ichki(_) => self.mantiq(p, vec![Q::Char(c)]),
            Q::Vec(v) => Ok(v.borrow().iter().any(|x| matches!(d(x), Q::Char(y) if y == c))),
            _ => Ok(false),
        }
    }

    fn str_top(&mut self, s: &str, p: &Q) -> R<Option<(usize, usize)>> {
        if let Q::Str(t) = d(p) {
            let t = t.borrow();
            return Ok(s.find(t.as_str()).map(|i| (i, t.len())));
        }
        for (i, c) in s.char_indices() {
            if self.str_mos(p, c)? {
                return Ok(Some((i, c.len_utf8())));
            }
        }
        Ok(None)
    }

    fn str_metod(&mut self, sh: Hujayra<String>, nom: &str, turbo: Option<&str>, a: &[Q]) -> R<Q> {
        let s = sh.borrow().clone();
        let a0 = || a.first().map(d).unwrap_or(Q::Unit);
        Ok(match nom {
            "len" => Q::Int(s.len() as i64),
            "is_empty" => Q::Bool(s.is_empty()),
            "capacity" => Q::Int(s.capacity() as i64),
            "chars" => vektor(s.chars().map(Q::Char).collect()),
            "bytes" | "as_bytes" | "into_bytes" => vektor(s.bytes().map(|b| Q::Int(b as i64)).collect()),
            "char_indices" => vektor(
                s.char_indices()
                    .map(|(i, c)| kortej(vec![Q::Int(i as i64), Q::Char(c)]))
                    .collect(),
            ),
            "lines" => vektor(s.lines().map(satr).collect()),
            "split_whitespace" | "split_ascii_whitespace" => vektor(s.split_whitespace().map(satr).collect()),
            "split" | "split_terminator" | "splitn" | "rsplit" => {
                let (n, p) = if nom == "splitn" {
                    (self.butun(&a[0])? as usize, d(&a[1]))
                } else {
                    (usize::MAX, a0())
                };
                let mut r: Vec<Q> = match &p {
                    Q::Str(t) => {
                        let t = t.borrow();
                        s.splitn(n, t.as_str()).map(satr).collect()
                    }
                    _ => {
                        let mut r = Vec::new();
                        let mut bosh = 0;
                        for (i, c) in s.char_indices() {
                            if r.len() + 1 < n && self.str_mos(&p, c)? {
                                r.push(satr(&s[bosh..i]));
                                bosh = i + c.len_utf8();
                            }
                        }
                        r.push(satr(&s[bosh..]));
                        r
                    }
                };
                if nom == "split_terminator"
                    && r.last()
                        .is_some_and(|x| matches!(x, Q::Str(t) if t.borrow().is_empty()))
                {
                    r.pop();
                }
                if nom == "rsplit" {
                    r.reverse();
                }
                vektor(r)
            }
            "split_once" | "rsplit_once" => {
                let p = a0();
                let joy = if nom == "rsplit_once" {
                    match &p {
                        Q::Str(t) => s.rfind(t.borrow().as_str()).map(|i| (i, t.borrow().len())),
                        Q::Char(c) => s.rfind(*c).map(|i| (i, c.len_utf8())),
                        _ => None,
                    }
                } else {
                    self.str_top(&s, &p)?
                };
                ixtiyoriy(joy.map(|(i, l)| kortej(vec![satr(&s[..i]), satr(&s[i + l..])])))
            }
            "split_at" => {
                let i = self.butun(&a0())? as usize;
                if !s.is_char_boundary(i) || i > s.len() {
                    return self.vahima("satr belgi chegarasida bo'linmadi");
                }
                kortej(vec![satr(&s[..i]), satr(&s[i..])])
            }
            "trim" => satr(s.trim()),
            "trim_start" => satr(s.trim_start()),
            "trim_end" => satr(s.trim_end()),
            "trim_matches" | "trim_start_matches" | "trim_end_matches" => {
                let p = a0();
                let mut bosh = 0;
                let mut oxir = s.len();
                if nom != "trim_end_matches" {
                    for (i, c) in s.char_indices() {
                        if !self.str_mos(&p, c)? {
                            bosh = i;
                            break;
                        }
                        bosh = i + c.len_utf8();
                    }
                }
                if nom != "trim_start_matches" {
                    for (i, c) in s.char_indices().rev() {
                        if i < bosh || !self.str_mos(&p, c)? {
                            break;
                        }
                        oxir = i;
                    }
                }
                satr(if bosh <= oxir { &s[bosh..oxir] } else { "" })
            }
            "strip_prefix" => {
                let p = self.satr_ol(&a0())?;
                ixtiyoriy(s.strip_prefix(p.as_str()).map(satr))
            }
            "strip_suffix" => {
                let p = self.satr_ol(&a0())?;
                ixtiyoriy(s.strip_suffix(p.as_str()).map(satr))
            }
            "to_uppercase" => satr(s.to_uppercase()),
            "to_lowercase" => satr(s.to_lowercase()),
            "to_ascii_uppercase" => satr(s.to_ascii_uppercase()),
            "to_ascii_lowercase" => satr(s.to_ascii_lowercase()),
            "contains" => Q::Bool(self.str_top(&s, &a0())?.is_some()),
            "starts_with" => match a0() {
                Q::Str(t) => Q::Bool(s.starts_with(t.borrow().as_str())),
                p => Q::Bool(match s.chars().next() {
                    Some(c) => self.str_mos(&p, c)?,
                    None => false,
                }),
            },
            "ends_with" => match a0() {
                Q::Str(t) => Q::Bool(s.ends_with(t.borrow().as_str())),
                p => Q::Bool(match s.chars().last() {
                    Some(c) => self.str_mos(&p, c)?,
                    None => false,
                }),
            },
            "find" => ixtiyoriy(self.str_top(&s, &a0())?.map(|(i, _)| Q::Int(i as i64))),
            "rfind" => match a0() {
                Q::Str(t) => ixtiyoriy(s.rfind(t.borrow().as_str()).map(|i| Q::Int(i as i64))),
                Q::Char(c) => ixtiyoriy(s.rfind(c).map(|i| Q::Int(i as i64))),
                _ => return self.xato("`rfind` ga satr yoki belgi bering"),
            },
            "matches" => match a0() {
                Q::Str(t) => vektor(s.matches(t.borrow().as_str()).map(satr).collect()),
                p => {
                    let mut r = Vec::new();
                    for c in s.chars() {
                        if self.str_mos(&p, c)? {
                            r.push(satr(c.to_string()));
                        }
                    }
                    vektor(r)
                }
            },
            "replace" | "replacen" => {
                let eski = a0();
                let yangi = self.satr_ol(&a[1])?;
                let n = if nom == "replacen" {
                    self.butun(&a[2])? as usize
                } else {
                    usize::MAX
                };
                match eski {
                    Q::Str(t) => satr(s.replacen(t.borrow().as_str(), &yangi, n)),
                    Q::Char(c) => satr(s.replacen(c, &yangi, n)),
                    _ => return self.xato("`replace` ga satr yoki belgi bering"),
                }
            }
            "repeat" => satr(s.repeat(self.butun(&a0())?.max(0) as usize)),
            "parse" => {
                let t = turbo.unwrap_or("");
                let x = s.as_str();
                if t.starts_with('f') {
                    match x.parse::<f64>() {
                        Ok(f) => yaxshi(Q::Float(f)),
                        Err(e) => xato_q(satr(e.to_string())),
                    }
                } else if t == "char" {
                    match x.parse::<char>() {
                        Ok(c) => yaxshi(Q::Char(c)),
                        Err(e) => xato_q(satr(e.to_string())),
                    }
                } else if t == "bool" {
                    match x.parse::<bool>() {
                        Ok(b) => yaxshi(Q::Bool(b)),
                        Err(e) => xato_q(satr(e.to_string())),
                    }
                } else if t == "String" {
                    yaxshi(satr(x))
                } else {
                    match x.parse::<i64>() {
                        Ok(n) if !t.starts_with('u') || n >= 0 => yaxshi(Q::Int(n)),
                        Ok(_) => xato_q(satr("invalid digit found in string")),
                        Err(e) => {
                            if t.is_empty() {
                                if let Ok(f) = x.parse::<f64>() {
                                    return Ok(yaxshi(Q::Float(f)));
                                }
                            }
                            xato_q(satr(e.to_string()))
                        }
                    }
                }
            }
            "push_str" => {
                let t = self.satr_ol(&a0())?;
                sh.borrow_mut().push_str(&t);
                Q::Unit
            }
            "push" => {
                match a0() {
                    Q::Char(c) => sh.borrow_mut().push(c),
                    _ => return self.xato("`qosh` ga belgi bering (satr uchun `push_str`)"),
                }
                Q::Unit
            }
            "pop" => ixtiyoriy(sh.borrow_mut().pop().map(Q::Char)),
            "insert" => {
                let i = self.butun(&a[0])? as usize;
                let c = match d(&a[1]) {
                    Q::Char(c) => c,
                    _ => return self.xato("`kiritish` ga belgi bering"),
                };
                if !s.is_char_boundary(i) {
                    return self.vahima("satr belgi chegarasida emas");
                }
                sh.borrow_mut().insert(i, c);
                Q::Unit
            }
            "insert_str" => {
                let i = self.butun(&a[0])? as usize;
                let t = self.satr_ol(&a[1])?;
                if !s.is_char_boundary(i) {
                    return self.vahima("satr belgi chegarasida emas");
                }
                sh.borrow_mut().insert_str(i, &t);
                Q::Unit
            }
            "remove" => {
                let i = self.butun(&a0())? as usize;
                if !s.is_char_boundary(i) || i >= s.len() {
                    return self.vahima("satr indeksi noto'g'ri");
                }
                Q::Char(sh.borrow_mut().remove(i))
            }
            "clear" => {
                sh.borrow_mut().clear();
                Q::Unit
            }
            "truncate" => {
                let i = self.butun(&a0())? as usize;
                if i < s.len() {
                    if !s.is_char_boundary(i) {
                        return self.vahima("satr belgi chegarasida emas");
                    }
                    sh.borrow_mut().truncate(i);
                }
                Q::Unit
            }
            "is_char_boundary" => Q::Bool(s.is_char_boundary(self.butun(&a0())? as usize)),
            "get" => match a0() {
                Q::Range(x, y) => ixtiyoriy(s.get(x as usize..y.unwrap_or(s.len() as i64) as usize).map(satr)),
                _ => return self.xato("`olish` ga oraliq bering"),
            },
            "eq_ignore_ascii_case" => Q::Bool(s.eq_ignore_ascii_case(&self.satr_ol(&a0())?)),
            "is_ascii" => Q::Bool(s.is_ascii()),
            "next" => {
                let c = s.chars().next();
                if let Some(c) = c {
                    sh.borrow_mut().drain(..c.len_utf8());
                }
                ixtiyoriy(c.map(Q::Char))
            }
            "max" | "min" => {
                let b = a0();
                let o = self.sol(&satr(s.clone()), &b)?;
                if (nom == "max") == o.is_ge() {
                    satr(s)
                } else {
                    b
                }
            }
            "collect" | "count" | "rev" | "last" | "nth" => {
                let l: Vec<Q> = s.chars().map(Q::Char).collect();
                return self.vec_metod(hj(l), nom, turbo, a.to_vec());
            }
            _ => return self.yoq_metod(&satr(s), nom),
        })
    }

    fn yig(&self, v: Vec<Q>, turbo: Option<&str>) -> Q {
        match turbo {
            Some(t) => self.kutilgan(vektor(v), t),
            None => vektor(v),
        }
    }

    fn vec_metod(&mut self, r: Hujayra<Vec<Q>>, nom: &str, turbo: Option<&str>, a: Vec<Q>) -> R<Q> {
        let len = r.borrow().len();
        let a0 = || a.first().cloned().unwrap_or(Q::Unit);
        let el = || r.borrow().clone();
        Ok(match nom {
            // --- o'zgartiruvchi metodlar ---
            "push" | "push_back" => {
                r.borrow_mut().push(a0());
                Q::Unit
            }
            "push_front" => {
                r.borrow_mut().insert(0, a0());
                Q::Unit
            }
            "pop" | "pop_back" => ixtiyoriy(r.borrow_mut().pop()),
            "pop_front" => ixtiyoriy(if len > 0 { Some(r.borrow_mut().remove(0)) } else { None }),
            "next" => ixtiyoriy(if len > 0 { Some(r.borrow_mut().remove(0)) } else { None }),
            "next_back" => ixtiyoriy(r.borrow_mut().pop()),
            "peek" => ixtiyoriy(r.borrow().first().cloned()),
            "insert" => {
                let i = self.butun(&a[0])?;
                if i < 0 || i as usize > len {
                    return self.vahima(format!("kiritish indeksi ({i}) uzunlikdan ({len}) katta"));
                }
                r.borrow_mut().insert(i as usize, a[1].clone());
                Q::Unit
            }
            "remove" | "swap_remove" => {
                let i = self.butun(&a0())?;
                if i < 0 || i as usize >= len {
                    return self.vahima(format!("o'chirish indeksi ({i}) chegaradan tashqarida (uzunlik {len})"));
                }
                if nom == "remove" {
                    r.borrow_mut().remove(i as usize)
                } else {
                    r.borrow_mut().swap_remove(i as usize)
                }
            }
            "swap" => {
                let (i, j) = (self.butun(&a[0])?, self.butun(&a[1])?);
                if i < 0 || j < 0 || i as usize >= len || j as usize >= len {
                    return self.vahima("indeks chegaradan tashqarida");
                }
                r.borrow_mut().swap(i as usize, j as usize);
                Q::Unit
            }
            "clear" => {
                r.borrow_mut().clear();
                Q::Unit
            }
            "truncate" => {
                r.borrow_mut().truncate(self.butun(&a0())?.max(0) as usize);
                Q::Unit
            }
            "resize" => {
                let n = self.butun(&a[0])?.max(0) as usize;
                let v = a[1].clone();
                r.borrow_mut().resize_with(n, || chuqur(&v));
                Q::Unit
            }
            "fill" => {
                let v = a0();
                for x in r.borrow_mut().iter_mut() {
                    *x = chuqur(&v);
                }
                Q::Unit
            }
            "extend" | "extend_from_slice" | "append" => {
                let q = a0();
                let yangi = self.royxat(&q)?;
                r.borrow_mut().extend(yangi);
                if nom == "append" {
                    if let Q::Ref(j) = &q {
                        if let Q::Vec(o) = d(&j.ol()) {
                            o.borrow_mut().clear();
                        }
                    }
                }
                Q::Unit
            }
            "drain" => {
                let (x, y) = match d(&a0()) {
                    Q::Range(x, y) => (x.max(0) as usize, y.map(|y| y as usize).unwrap_or(len)),
                    _ => (0, len),
                };
                if x > y || y > len {
                    return self.vahima("drain oralig'i noto'g'ri");
                }
                vektor(r.borrow_mut().drain(x..y).collect())
            }
            "split_off" => {
                let i = self.butun(&a0())? as usize;
                if i > len {
                    return self.vahima("indeks chegaradan tashqarida");
                }
                vektor(r.borrow_mut().split_off(i))
            }
            "retain" => {
                let f = a0();
                let mut yangi = Vec::new();
                for x in el() {
                    if self.mantiq(&f, vec![x.clone()])? {
                        yangi.push(x);
                    }
                }
                *r.borrow_mut() = yangi;
                Q::Unit
            }
            "dedup" => {
                let mut v = el();
                v.dedup_by(|a, b| teng(a, b));
                *r.borrow_mut() = v;
                Q::Unit
            }
            "reverse" => {
                r.borrow_mut().reverse();
                Q::Unit
            }
            "sort" | "sort_unstable" => {
                let mut v = el();
                let mut xato = None;
                v.sort_by(|a, b| {
                    solishtir(a, b).unwrap_or_else(|| {
                        xato = Some(());
                        Ordering::Equal
                    })
                });
                if xato.is_some() {
                    return self.xato("bu elementlarni saralab bo'lmaydi");
                }
                *r.borrow_mut() = v;
                Q::Unit
            }
            "sort_by" | "sort_unstable_by" | "sort_by_key" | "sort_unstable_by_key" | "sort_by_cached_key" => {
                let f = a0();
                let mut v = el();
                let mut xato: Option<Oqim> = None;
                if nom.contains("key") {
                    let mut kalitlar = Vec::new();
                    for x in &v {
                        kalitlar.push(self.chaqir(&f, vec![x.clone()])?);
                    }
                    let mut juft: Vec<(Q, Q)> = kalitlar.into_iter().zip(v).collect();
                    juft.sort_by(|a, b| solishtir(&a.0, &b.0).unwrap_or(Ordering::Equal));
                    v = juft.into_iter().map(|x| x.1).collect();
                } else {
                    v.sort_by(|a, b| {
                        if xato.is_some() {
                            return Ordering::Equal;
                        }
                        match self
                            .chaqir(&f, vec![a.clone(), b.clone()])
                            .and_then(|o| self.tartib_ol(&o))
                        {
                            Ok(o) => o,
                            Err(e) => {
                                xato = Some(e);
                                Ordering::Equal
                            }
                        }
                    });
                }
                if let Some(e) = xato {
                    return Err(e);
                }
                *r.borrow_mut() = v;
                Q::Unit
            }
            "get_mut" => {
                let i = self.butun(&a0())?;
                ixtiyoriy(if i >= 0 && (i as usize) < len {
                    Some(Q::Ref(Joy::Element(r.clone(), i as usize)))
                } else {
                    None
                })
            }
            "first_mut" => ixtiyoriy(if len > 0 {
                Some(Q::Ref(Joy::Element(r.clone(), 0)))
            } else {
                None
            }),
            "last_mut" => ixtiyoriy(if len > 0 {
                Some(Q::Ref(Joy::Element(r.clone(), len - 1)))
            } else {
                None
            }),
            "iter_mut" | "values_mut" => vektor((0..len).map(|i| Q::Ref(Joy::Element(r.clone(), i))).collect()),
            // --- o'qiydigan metodlar ---
            "len" | "count" | "capacity" => Q::Int(len as i64),
            "is_empty" => Q::Bool(len == 0),
            "iter" | "into_iter" | "copied" | "to_vec" | "into_values" | "drain_all" => vektor(el()),
            "cloned" => vektor(el().iter().map(chuqur).collect()),
            "contains" => {
                let x = a0();
                Q::Bool(r.borrow().iter().any(|y| teng(y, &x)))
            }
            "first" => ixtiyoriy(r.borrow().first().cloned()),
            "last" => ixtiyoriy(r.borrow().last().cloned()),
            "get" => match d(&a0()) {
                Q::Int(i) => ixtiyoriy(if i >= 0 {
                    r.borrow().get(i as usize).cloned()
                } else {
                    None
                }),
                Q::Range(x, y) => {
                    let y = y.map(|y| y as usize).unwrap_or(len);
                    ixtiyoriy(if x >= 0 && x as usize <= y && y <= len {
                        Some(vektor(r.borrow()[x as usize..y].to_vec()))
                    } else {
                        None
                    })
                }
                _ => return self.xato("`olish` ga indeks bering"),
            },
            "nth" => {
                let i = self.butun(&a0())?;
                ixtiyoriy(if i >= 0 {
                    r.borrow().get(i as usize).cloned()
                } else {
                    None
                })
            }
            "join" => {
                let sep = self.satr_ol(&a0())?;
                let mut s = Vec::new();
                for x in el() {
                    s.push(self.satr_ol(&x)?);
                }
                satr(s.join(&sep))
            }
            "concat" => {
                let v = el();
                if v.iter().all(|x| matches!(d(x), Q::Vec(_))) {
                    let mut r = Vec::new();
                    for x in v {
                        r.extend(self.royxat(&x)?);
                    }
                    vektor(r)
                } else {
                    let mut s = String::new();
                    for x in v {
                        s.push_str(&self.satr_ol(&x)?);
                    }
                    satr(s)
                }
            }
            "windows" | "chunks" | "chunks_exact" => {
                let n = self.butun(&a0())?;
                if n <= 0 {
                    return self.vahima("o'lcham 0 bo'lishi mumkin emas");
                }
                let v = el();
                let n = n as usize;
                if nom == "windows" {
                    vektor(v.windows(n).map(|w| vektor(w.to_vec())).collect())
                } else if nom == "chunks" {
                    vektor(v.chunks(n).map(|w| vektor(w.to_vec())).collect())
                } else {
                    vektor(v.chunks_exact(n).map(|w| vektor(w.to_vec())).collect())
                }
            }
            "starts_with" | "ends_with" => {
                let b = self.royxat(&a0())?;
                let v = el();
                Q::Bool(
                    b.len() <= v.len()
                        && if nom == "starts_with" {
                            v.iter().zip(&b).all(|(x, y)| teng(x, y))
                        } else {
                            v[v.len() - b.len()..].iter().zip(&b).all(|(x, y)| teng(x, y))
                        },
                )
            }
            "binary_search" => {
                let x = a0();
                match r
                    .borrow()
                    .binary_search_by(|y| solishtir(y, &x).unwrap_or(Ordering::Equal))
                {
                    Ok(i) => yaxshi(Q::Int(i as i64)),
                    Err(i) => xato_q(Q::Int(i as i64)),
                }
            }
            "split_first" => {
                let v = el();
                ixtiyoriy(
                    v.split_first()
                        .map(|(x, q)| kortej(vec![x.clone(), vektor(q.to_vec())])),
                )
            }
            "split_last" => {
                let v = el();
                ixtiyoriy(v.split_last().map(|(x, q)| kortej(vec![x.clone(), vektor(q.to_vec())])))
            }
            "repeat" => {
                let n = self.butun(&a0())?.max(0) as usize;
                let v = el();
                vektor((0..n).flat_map(|_| v.iter().map(chuqur)).collect())
            }
            // --- takrorlovchi (iterator) metodlari ---
            "map" => {
                let f = a0();
                let mut o = Vec::with_capacity(len);
                for x in el() {
                    o.push(self.chaqir(&f, vec![x])?);
                }
                vektor(o)
            }
            "filter" => {
                let f = a0();
                let mut o = Vec::new();
                for x in el() {
                    if self.mantiq(&f, vec![x.clone()])? {
                        o.push(x);
                    }
                }
                vektor(o)
            }
            "filter_map" | "flat_map" | "find_map" => {
                let f = a0();
                let mut o = Vec::new();
                for x in el() {
                    let y = self.chaqir(&f, vec![x])?;
                    let ys = self.royxat(&y)?;
                    if nom == "find_map" && !ys.is_empty() {
                        return Ok(bor(ys[0].clone()));
                    }
                    o.extend(ys);
                }
                if nom == "find_map" {
                    return Ok(yoq());
                }
                vektor(o)
            }
            "flatten" => {
                let mut o = Vec::new();
                for x in el() {
                    o.extend(self.royxat(&x)?);
                }
                vektor(o)
            }
            "enumerate" => vektor(
                el().into_iter()
                    .enumerate()
                    .map(|(i, x)| kortej(vec![Q::Int(i as i64), x]))
                    .collect(),
            ),
            "zip" => {
                let b = self.royxat(&a0())?;
                vektor(el().into_iter().zip(b).map(|(x, y)| kortej(vec![x, y])).collect())
            }
            "unzip" => {
                let mut x = Vec::new();
                let mut y = Vec::new();
                for q in el() {
                    if let Q::Tuple(t) = d(&q) {
                        let t = t.borrow();
                        x.push(t[0].clone());
                        y.push(t[1].clone());
                    }
                }
                kortej(vec![vektor(x), vektor(y)])
            }
            "chain" => {
                let mut v = el();
                v.extend(self.royxat(&a0())?);
                vektor(v)
            }
            "rev" => {
                let mut v = el();
                v.reverse();
                vektor(v)
            }
            "skip" => vektor(el().into_iter().skip(self.butun(&a0())?.max(0) as usize).collect()),
            "take" => vektor(el().into_iter().take(self.butun(&a0())?.max(0) as usize).collect()),
            "step_by" => {
                let n = self.butun(&a0())?;
                if n <= 0 {
                    return self.vahima("qadam 0 bo'lishi mumkin emas");
                }
                vektor(el().into_iter().step_by(n as usize).collect())
            }
            "take_while" | "skip_while" => {
                let f = a0();
                let v = el();
                let mut i = 0;
                while i < v.len() && self.mantiq(&f, vec![v[i].clone()])? {
                    i += 1;
                }
                vektor(if nom == "take_while" {
                    v[..i].to_vec()
                } else {
                    v[i..].to_vec()
                })
            }
            "inspect" | "for_each" => {
                let f = a0();
                for x in el() {
                    self.chaqir(&f, vec![x])?;
                }
                if nom == "inspect" {
                    vektor(el())
                } else {
                    Q::Unit
                }
            }
            "collect" => self.yig(el(), turbo),
            "sum" | "product" => {
                let v = el();
                let kasrmi = turbo.is_some_and(|t| t.starts_with('f')) || v.iter().any(|x| matches!(d(x), Q::Float(_)));
                if kasrmi {
                    let mut s = if nom == "sum" { 0.0 } else { 1.0 };
                    for x in &v {
                        let f = kasr(&d(x));
                        if nom == "sum" {
                            s += f
                        } else {
                            s *= f
                        }
                    }
                    Q::Float(s)
                } else {
                    let mut s: i64 = if nom == "sum" { 0 } else { 1 };
                    for x in &v {
                        let n = self.butun(x)?;
                        s = match if nom == "sum" {
                            s.checked_add(n)
                        } else {
                            s.checked_mul(n)
                        } {
                            Some(s) => s,
                            None => return self.vahima("son toshib ketdi (overflow)"),
                        };
                    }
                    Q::Int(s)
                }
            }
            "min" | "max" => {
                if a.len() == 1 && !matches!(d(&a[0]), Q::Vec(_)) {
                    return self.yoq_metod(&vektor(el()), nom);
                }
                let mut eng: Option<Q> = None;
                for x in el() {
                    eng = Some(match eng {
                        None => x,
                        Some(e) => {
                            let o = self.sol(&x, &e)?;
                            if (nom == "max" && o.is_ge()) || (nom == "min" && o.is_lt()) {
                                x
                            } else {
                                e
                            }
                        }
                    });
                }
                ixtiyoriy(eng)
            }
            "min_by_key" | "max_by_key" | "min_by" | "max_by" => {
                let f = a0();
                let mut eng: Option<(Q, Q)> = None;
                for x in el() {
                    let k = if nom.ends_with("key") {
                        self.chaqir(&f, vec![x.clone()])?
                    } else {
                        x.clone()
                    };
                    eng = Some(match eng {
                        None => (k, x),
                        Some((ek, e)) => {
                            let o = if nom.ends_with("key") {
                                self.sol(&k, &ek)?
                            } else {
                                let t = self.chaqir(&f, vec![x.clone(), e.clone()])?;
                                self.tartib_ol(&t)?
                            };
                            if (nom.starts_with("max") && o.is_ge()) || (nom.starts_with("min") && o.is_lt()) {
                                (k, x)
                            } else {
                                (ek, e)
                            }
                        }
                    });
                }
                ixtiyoriy(eng.map(|x| x.1))
            }
            "any" | "all" => {
                let f = a0();
                for x in el() {
                    let b = self.mantiq(&f, vec![x])?;
                    if nom == "any" && b {
                        return Ok(Q::Bool(true));
                    }
                    if nom == "all" && !b {
                        return Ok(Q::Bool(false));
                    }
                }
                Q::Bool(nom == "all")
            }
            "find" | "position" | "rposition" => {
                let f = a0();
                let v = el();
                let tartib: Vec<usize> = if nom == "rposition" {
                    (0..v.len()).rev().collect()
                } else {
                    (0..v.len()).collect()
                };
                for i in tartib {
                    if self.mantiq(&f, vec![v[i].clone()])? {
                        return Ok(bor(if nom == "find" { v[i].clone() } else { Q::Int(i as i64) }));
                    }
                }
                yoq()
            }
            "fold" => {
                let mut acc = a[0].clone();
                let f = a[1].clone();
                for x in el() {
                    acc = self.chaqir(&f, vec![acc, x])?;
                }
                acc
            }
            "reduce" => {
                let f = a0();
                let mut v = el().into_iter();
                let Some(mut acc) = v.next() else { return Ok(yoq()) };
                for x in v {
                    acc = self.chaqir(&f, vec![acc, x])?;
                }
                bor(acc)
            }
            "scan" => {
                let mut acc = a[0].clone();
                let f = a[1].clone();
                let mut o = Vec::new();
                for x in el() {
                    let h = hj(acc);
                    let y = self.chaqir(&f, vec![Q::Ref(Joy::Hujayra(h.clone())), x])?;
                    acc = h.borrow().clone();
                    match d(&y) {
                        Q::Enum(e) if e.variant.as_ref() == "Some" => o.push(enum_ichi(&e).pop().unwrap()),
                        _ => break,
                    }
                }
                vektor(o)
            }
            "partition" => {
                let f = a0();
                let mut x = Vec::new();
                let mut y = Vec::new();
                for q in el() {
                    if self.mantiq(&f, vec![q.clone()])? {
                        x.push(q)
                    } else {
                        y.push(q)
                    }
                }
                let t = turbo.unwrap_or("");
                kortej(vec![self.kutilgan(vektor(x), t), self.kutilgan(vektor(y), t)])
            }
            "dedup_by_key" => {
                let f = a0();
                let mut o: Vec<Q> = Vec::new();
                let mut oxirgi: Option<Q> = None;
                for x in el() {
                    let k = self.chaqir(&f, vec![x.clone()])?;
                    if !oxirgi.as_ref().is_some_and(|o| teng(o, &k)) {
                        o.push(x);
                    }
                    oxirgi = Some(k);
                }
                *r.borrow_mut() = o;
                Q::Unit
            }
            "iter_sorted" => vektor(el()),
            _ => return self.yoq_metod(&vektor(vec![]), nom),
        })
    }

    fn map_metod(&mut self, m: Hujayra<Xarita>, nom: &str, turbo: Option<&str>, a: Vec<Q>) -> R<Q> {
        let a0 = || a.first().map(d).unwrap_or(Q::Unit);
        Ok(match nom {
            "insert" => {
                let r = m.borrow_mut().qosh(d(&a[0]), a[1].clone());
                ixtiyoriy(r)
            }
            "get" => {
                let x = m.borrow();
                ixtiyoriy(x.top(&a0()).map(|i| x.juftlar[i].1.clone()))
            }
            "get_mut" => {
                let i = m.borrow().top(&a0());
                ixtiyoriy(i.map(|i| Q::Ref(Joy::Qiymat(m.clone(), i))))
            }
            "contains_key" => Q::Bool(m.borrow().top(&a0()).is_some()),
            "remove" => ixtiyoriy(m.borrow_mut().ochir(&a0())),
            "len" => Q::Int(m.borrow().juftlar.len() as i64),
            "is_empty" => Q::Bool(m.borrow().juftlar.is_empty()),
            "clear" => {
                m.borrow_mut().tozala();
                Q::Unit
            }
            "keys" | "into_keys" => vektor(m.borrow().juftlar.iter().map(|x| x.0.clone()).collect()),
            "values" | "into_values" => vektor(m.borrow().juftlar.iter().map(|x| x.1.clone()).collect()),
            "values_mut" => vektor(
                (0..m.borrow().juftlar.len())
                    .map(|i| Q::Ref(Joy::Qiymat(m.clone(), i)))
                    .collect(),
            ),
            "iter_mut" => {
                let k: Vec<Q> = m.borrow().juftlar.iter().map(|x| x.0.clone()).collect();
                vektor(
                    k.into_iter()
                        .enumerate()
                        .map(|(i, k)| kortej(vec![k, Q::Ref(Joy::Qiymat(m.clone(), i))]))
                        .collect(),
                )
            }
            "entry" => Q::Kirish(m.clone(), Box::new(a0())),
            "extend" => {
                for q in self.royxat(&a0())? {
                    if let Q::Tuple(t) = d(&q) {
                        let t = t.borrow();
                        m.borrow_mut().qosh(t[0].clone(), t[1].clone());
                    }
                }
                Q::Unit
            }
            "retain" => {
                let f = a0();
                let juftlar: Vec<(Q, Q)> = m.borrow().juftlar.clone();
                for (i, (k, _)) in juftlar.iter().enumerate().rev() {
                    let saqla = self.mantiq(&f, vec![k.clone(), Q::Ref(Joy::Qiymat(m.clone(), i))])?;
                    if !saqla {
                        m.borrow_mut().ochir(k);
                    }
                }
                Q::Unit
            }
            "first_key_value" | "last_key_value" => {
                let x = m.borrow();
                let j = if nom.starts_with("first") {
                    x.juftlar.first()
                } else {
                    x.juftlar.last()
                };
                ixtiyoriy(j.map(|(k, v)| kortej(vec![k.clone(), v.clone()])))
            }
            _ => {
                let l = self.royxat(&Q::Map(m))?;
                return self.vec_metod(hj(l), nom, turbo, a);
            }
        })
    }

    fn set_metod(&mut self, m: Hujayra<Xarita>, nom: &str, turbo: Option<&str>, a: Vec<Q>) -> R<Q> {
        let a0 = || a.first().map(d).unwrap_or(Q::Unit);
        let boshqa = |s: &Self| -> R<Hujayra<Xarita>> {
            match d(&s.arg(&a, 0, nom)?) {
                Q::Set(x) => Ok(x),
                _ => s.xato("to'plam kutilgan edi"),
            }
        };
        Ok(match nom {
            "insert" => Q::Bool(m.borrow_mut().qosh(a0(), Q::Unit).is_none()),
            "contains" => Q::Bool(m.borrow().top(&a0()).is_some()),
            "remove" => Q::Bool(m.borrow_mut().ochir(&a0()).is_some()),
            "len" => Q::Int(m.borrow().juftlar.len() as i64),
            "is_empty" => Q::Bool(m.borrow().juftlar.is_empty()),
            "clear" => {
                m.borrow_mut().tozala();
                Q::Unit
            }
            "extend" => {
                for q in self.royxat(&a0())? {
                    m.borrow_mut().qosh(q, Q::Unit);
                }
                Q::Unit
            }
            "union" | "intersection" | "difference" | "symmetric_difference" => {
                let b = boshqa(self)?;
                let (x, y) = (m.borrow(), b.borrow());
                let mut r = Vec::new();
                for (k, _) in &x.juftlar {
                    let bor = y.top(k).is_some();
                    if nom == "union"
                        || (nom == "intersection" && bor)
                        || (nom != "intersection" && nom != "union" && !bor)
                    {
                        r.push(k.clone());
                    }
                }
                if nom == "union" || nom == "symmetric_difference" {
                    for (k, _) in &y.juftlar {
                        if x.top(k).is_none() {
                            r.push(k.clone());
                        }
                    }
                }
                vektor(r)
            }
            "is_subset" | "is_superset" | "is_disjoint" => {
                let b = boshqa(self)?;
                let (x, y) = (m.borrow(), b.borrow());
                Q::Bool(match nom {
                    "is_subset" => x.juftlar.iter().all(|(k, _)| y.top(k).is_some()),
                    "is_superset" => y.juftlar.iter().all(|(k, _)| x.top(k).is_some()),
                    _ => x.juftlar.iter().all(|(k, _)| y.top(k).is_none()),
                })
            }
            "retain" => {
                let f = a0();
                let k: Vec<Q> = m.borrow().juftlar.iter().map(|x| x.0.clone()).collect();
                for x in k {
                    if !self.mantiq(&f, vec![x.clone()])? {
                        m.borrow_mut().ochir(&x);
                    }
                }
                Q::Unit
            }
            "first" => ixtiyoriy(m.borrow().juftlar.first().map(|x| x.0.clone())),
            "last" => ixtiyoriy(m.borrow().juftlar.last().map(|x| x.0.clone())),
            _ => {
                let l = self.royxat(&Q::Set(m))?;
                return self.vec_metod(hj(l), nom, turbo, a);
            }
        })
    }

    fn enum_metod(&mut self, v: &Q, e: Rc<EnumQ>, nom: &str, turbo: Option<&str>, a: Vec<Q>) -> R<Q> {
        let a0 = || a.first().cloned().unwrap_or(Q::Unit);
        let ichi = || enum_ichi(&e).pop().unwrap_or(Q::Unit);
        let var = e.variant.as_ref();
        match e.tur.as_ref() {
            "Option" => {
                let bor_mi = var == "Some";
                Ok(match nom {
                    "unwrap" => {
                        if !bor_mi {
                            return self
                                .vahima("`Yoq` qiymatida `och()` chaqirildi (Option::unwrap() on a None value)");
                        }
                        ichi()
                    }
                    "expect" => {
                        if !bor_mi {
                            let x = self.satr_ol(&a0())?;
                            return self.vahima(x);
                        }
                        ichi()
                    }
                    "unwrap_or" => {
                        if bor_mi {
                            ichi()
                        } else {
                            a0()
                        }
                    }
                    "unwrap_or_else" => {
                        if bor_mi {
                            ichi()
                        } else {
                            self.chaqir(&a0(), vec![])?
                        }
                    }
                    "unwrap_or_default" => {
                        if bor_mi {
                            ichi()
                        } else {
                            Q::Standart
                        }
                    }
                    "is_some" => Q::Bool(bor_mi),
                    "is_none" => Q::Bool(!bor_mi),
                    "is_some_and" => Q::Bool(bor_mi && self.mantiq(&a0(), vec![ichi()])?),
                    "is_none_or" => Q::Bool(!bor_mi || self.mantiq(&a0(), vec![ichi()])?),
                    "map" => {
                        if bor_mi {
                            bor(self.chaqir(&a0(), vec![ichi()])?)
                        } else {
                            yoq()
                        }
                    }
                    "map_or" => {
                        if bor_mi {
                            self.chaqir(&a[1], vec![ichi()])?
                        } else {
                            a0()
                        }
                    }
                    "map_or_else" => {
                        if bor_mi {
                            self.chaqir(&a[1], vec![ichi()])?
                        } else {
                            self.chaqir(&a0(), vec![])?
                        }
                    }
                    "and_then" => {
                        if bor_mi {
                            self.chaqir(&a0(), vec![ichi()])?
                        } else {
                            yoq()
                        }
                    }
                    "and" => {
                        if bor_mi {
                            a0()
                        } else {
                            yoq()
                        }
                    }
                    "or" => {
                        if bor_mi {
                            v.clone()
                        } else {
                            a0()
                        }
                    }
                    "or_else" => {
                        if bor_mi {
                            v.clone()
                        } else {
                            self.chaqir(&a0(), vec![])?
                        }
                    }
                    "xor" => {
                        let b = d(&a0());
                        let b_bor = matches!(&b, Q::Enum(x) if x.variant.as_ref() == "Some");
                        if bor_mi && !b_bor {
                            v.clone()
                        } else if !bor_mi && b_bor {
                            b
                        } else {
                            yoq()
                        }
                    }
                    "ok_or" => {
                        if bor_mi {
                            yaxshi(ichi())
                        } else {
                            xato_q(a0())
                        }
                    }
                    "ok_or_else" => {
                        if bor_mi {
                            yaxshi(ichi())
                        } else {
                            xato_q(self.chaqir(&a0(), vec![])?)
                        }
                    }
                    "filter" => {
                        if bor_mi && self.mantiq(&a0(), vec![ichi()])? {
                            v.clone()
                        } else {
                            yoq()
                        }
                    }
                    "flatten" => {
                        if bor_mi {
                            ichi()
                        } else {
                            yoq()
                        }
                    }
                    "zip" => match d(&a0()) {
                        Q::Enum(b) if bor_mi && b.variant.as_ref() == "Some" => {
                            bor(kortej(vec![ichi(), enum_ichi(&b).pop().unwrap()]))
                        }
                        _ => yoq(),
                    },
                    "copied" => v.clone(),
                    "cloned" => chuqur(v),
                    "iter" | "into_iter" => vektor(enum_ichi(&e)),
                    "contains" => Q::Bool(bor_mi && teng(&ichi(), &a0())),
                    _ => return self.yoq_metod(v, nom),
                })
            }
            "Result" => {
                let ok = var == "Ok";
                Ok(match nom {
                    "unwrap" => {
                        if !ok {
                            let s = self.korsat(&ichi(), true, false)?;
                            return self.vahima(format!("`Xato` qiymatida `och()` chaqirildi: {s}"));
                        }
                        ichi()
                    }
                    "expect" => {
                        if !ok {
                            let x = self.satr_ol(&a0())?;
                            let s = self.korsat(&ichi(), true, false)?;
                            return self.vahima(format!("{x}: {s}"));
                        }
                        ichi()
                    }
                    "unwrap_err" | "expect_err" => {
                        if ok {
                            return self.vahima("`Yaxshi` qiymatida `unwrap_err` chaqirildi");
                        }
                        ichi()
                    }
                    "unwrap_or" => {
                        if ok {
                            ichi()
                        } else {
                            a0()
                        }
                    }
                    "unwrap_or_else" => {
                        if ok {
                            ichi()
                        } else {
                            self.chaqir(&a0(), vec![ichi()])?
                        }
                    }
                    "unwrap_or_default" => {
                        if ok {
                            ichi()
                        } else {
                            Q::Standart
                        }
                    }
                    "is_ok" => Q::Bool(ok),
                    "is_err" => Q::Bool(!ok),
                    "is_ok_and" => Q::Bool(ok && self.mantiq(&a0(), vec![ichi()])?),
                    "is_err_and" => Q::Bool(!ok && self.mantiq(&a0(), vec![ichi()])?),
                    "ok" => {
                        if ok {
                            bor(ichi())
                        } else {
                            yoq()
                        }
                    }
                    "err" => {
                        if ok {
                            yoq()
                        } else {
                            bor(ichi())
                        }
                    }
                    "map" => {
                        if ok {
                            yaxshi(self.chaqir(&a0(), vec![ichi()])?)
                        } else {
                            v.clone()
                        }
                    }
                    "map_err" => {
                        if ok {
                            v.clone()
                        } else {
                            xato_q(self.chaqir(&a0(), vec![ichi()])?)
                        }
                    }
                    "map_or" => {
                        if ok {
                            self.chaqir(&a[1], vec![ichi()])?
                        } else {
                            a0()
                        }
                    }
                    "and_then" => {
                        if ok {
                            self.chaqir(&a0(), vec![ichi()])?
                        } else {
                            v.clone()
                        }
                    }
                    "or_else" => {
                        if ok {
                            v.clone()
                        } else {
                            self.chaqir(&a0(), vec![ichi()])?
                        }
                    }
                    "and" => {
                        if ok {
                            a0()
                        } else {
                            v.clone()
                        }
                    }
                    "or" => {
                        if ok {
                            v.clone()
                        } else {
                            a0()
                        }
                    }
                    "iter" | "into_iter" => vektor(if ok { vec![ichi()] } else { vec![] }),
                    "copied" => v.clone(),
                    "cloned" => chuqur(v),
                    _ => return self.yoq_metod(v, nom),
                })
            }
            "Ordering" => {
                let o = self.tartib_ol(v)?;
                Ok(match nom {
                    "reverse" => tartib(o.reverse()),
                    "then" => tartib(o.then(self.tartib_ol(&a0())?)),
                    "then_with" => {
                        if o.is_eq() {
                            self.chaqir(&a0(), vec![])?
                        } else {
                            v.clone()
                        }
                    }
                    "is_lt" => Q::Bool(o.is_lt()),
                    "is_le" => Q::Bool(o.is_le()),
                    "is_gt" => Q::Bool(o.is_gt()),
                    "is_ge" => Q::Bool(o.is_ge()),
                    "is_eq" => Q::Bool(o.is_eq()),
                    "is_ne" => Q::Bool(o.is_ne()),
                    _ => return self.yoq_metod(v, nom),
                })
            }
            _ => {
                let _ = turbo;
                self.yoq_metod(v, nom)
            }
        }
    }

    /// Ichki funksiyalar: `Satr::dan`, `Vektor::yangi`, `std::process::exit` va h.k.
    pub fn ichki(&mut self, nom: &str, mut a: Vec<Q>) -> R<Q> {
        let a0 = |a: &Vec<Q>| a.first().cloned().unwrap_or(Q::Unit);
        let (tur, f) = match nom.rsplit_once("::") {
            Some((t, f)) => (t.rsplit("::").next().unwrap_or(t), f),
            None => ("", nom),
        };
        Ok(match (tur, f) {
            ("", "Some") => bor(a0(&a)),
            ("", "Ok") => yaxshi(a0(&a)),
            ("", "Err") => xato_q(a0(&a)),
            ("String", "new" | "with_capacity") => satr(""),
            ("String", "from" | "from_str") => satr(self.satr_ol(&a0(&a))?),
            ("String", "from_utf8") => {
                let b: Vec<u8> = self
                    .royxat(&a0(&a))?
                    .iter()
                    .map(|q| self.butun(q).unwrap_or(0) as u8)
                    .collect();
                match String::from_utf8(b) {
                    Ok(s) => yaxshi(satr(s)),
                    Err(e) => xato_q(satr(e.to_string())),
                }
            }
            ("Vec" | "VecDeque" | "BinaryHeap", "new" | "with_capacity") => vektor(vec![]),
            ("Vec" | "VecDeque", "from") => vektor(self.royxat(&a0(&a))?.iter().map(chuqur).collect()),
            ("HashMap" | "BTreeMap", "new" | "with_capacity") => Q::Map(hj(Xarita::yangi(tur == "BTreeMap"))),
            ("HashSet" | "BTreeSet", "new" | "with_capacity") => Q::Set(hj(Xarita::yangi(tur == "BTreeSet"))),
            ("HashMap" | "BTreeMap" | "HashSet" | "BTreeSet", "from" | "from_iter") => {
                let v = vektor(self.royxat(&a0(&a))?);
                self.kutilgan(v, tur)
            }
            ("Box" | "Rc" | "Arc" | "RefCell" | "Cell" | "Mutex" | "RwLock", "new" | "clone" | "from") => a0(&a),
            ("io", "stdin") => Q::Stdin,
            ("io", "stdout") => Q::Stdout,
            ("process", "exit") => {
                let n = self.butun(&a0(&a))?;
                return Err(Oqim::Chiqish(n as i32));
            }
            ("cmp", "max" | "min") => {
                let (x, y) = (a[0].clone(), a[1].clone());
                let o = self.sol(&x, &y)?;
                if f == "max" {
                    if o.is_gt() {
                        x
                    } else {
                        y
                    }
                } else if o.is_le() {
                    x
                } else {
                    y
                }
            }
            ("mem", "swap") => match (&a[0], &a[1]) {
                (Q::Ref(x), Q::Ref(y)) => {
                    let (p, q) = (x.ol(), y.ol());
                    x.qoy(q);
                    y.qoy(p);
                    Q::Unit
                }
                _ => return self.xato("`mem::swap` ga ikkita `&ozgar` havola bering"),
            },
            ("mem", "replace" | "take") => match &a[0] {
                Q::Ref(x) => {
                    let eski = x.ol();
                    let yangi = if f == "replace" {
                        a[1].clone()
                    } else {
                        match d(&eski) {
                            Q::Vec(_) => vektor(vec![]),
                            Q::Str(_) => satr(""),
                            Q::Int(_) => Q::Int(0),
                            Q::Float(_) => Q::Float(0.0),
                            Q::Bool(_) => Q::Bool(false),
                            Q::Map(m) => Q::Map(hj(Xarita::yangi(m.borrow().tartibli))),
                            Q::Set(m) => Q::Set(hj(Xarita::yangi(m.borrow().tartibli))),
                            Q::Enum(e) if e.tur.as_ref() == "Option" => yoq(),
                            _ => Q::Standart,
                        }
                    };
                    x.qoy(yangi);
                    eski
                }
                _ => return self.xato("`&ozgar` havola kutilgan edi"),
            },
            ("mem", "drop") | ("", "drop") => Q::Unit,
            ("char", "from_u32") => ixtiyoriy(char::from_u32(self.butun(&a0(&a))? as u32).map(Q::Char)),
            ("char", "from_digit") => {
                ixtiyoriy(char::from_digit(self.butun(&a[0])? as u32, self.butun(&a[1])? as u32).map(Q::Char))
            }
            ("char", "from") => match d(&a0(&a)) {
                Q::Int(n) => Q::Char(n as u8 as char),
                q => q,
            },
            ("f64" | "f32", "from") => Q::Float(kasr(&d(&a0(&a)))),
            (
                "i8" | "i16" | "i32" | "i64" | "i128" | "isize" | "u8" | "u16" | "u32" | "u64" | "u128" | "usize",
                "from",
            ) => match d(&a0(&a)) {
                Q::Char(c) => Q::Int(c as i64),
                Q::Bool(b) => Q::Int(b as i64),
                q => q,
            },
            ("i8" | "i16" | "i32" | "i64" | "isize" | "u8" | "u16" | "u32" | "u64" | "usize", "from_str_radix") => {
                let s = self.satr_ol(&a[0])?;
                match i64::from_str_radix(&s, self.butun(&a[1])? as u32) {
                    Ok(n) => yaxshi(Q::Int(n)),
                    Err(e) => xato_q(satr(e.to_string())),
                }
            }
            ("i8" | "i16" | "i32" | "i64" | "isize" | "u8" | "u16" | "u32" | "u64" | "usize", "try_from") => {
                let n = self.butun(&a0(&a))?;
                let ok = match tur {
                    "u8" => (0..=255).contains(&n),
                    "i8" => (-128..=127).contains(&n),
                    "u16" => (0..=65535).contains(&n),
                    "i32" => i32::try_from(n).is_ok(),
                    "u32" => u32::try_from(n).is_ok(),
                    "u64" | "usize" => n >= 0,
                    _ => true,
                };
                if ok {
                    yaxshi(Q::Int(n))
                } else {
                    xato_q(satr("out of range integral type conversion attempted"))
                }
            }
            (_, "default") => match tur {
                "String" => satr(""),
                "Vec" => vektor(vec![]),
                "i32" | "i64" | "u32" | "u64" | "usize" | "isize" | "u8" => Q::Int(0),
                "f64" | "f32" => Q::Float(0.0),
                "bool" => Q::Bool(false),
                _ => {
                    return self.xato(format!(
                        "`{tur}::default()` qo'llab-quvvatlanmaydi; `{tur}` uchun `yangi()` funksiyasini yozing"
                    ))
                }
            },
            _ => {
                // UFCS: `f64::max(a, b)`, `Shakl::yuza(&s)` → a.max(b)
                if !a.is_empty() {
                    let ob = a.remove(0);
                    return self.metod(ob, f, None, a);
                }
                return self.xato(format!(
                    "`{}` topilmadi",
                    nom.split("::").map(uz).collect::<Vec<_>>().join("::")
                ));
            }
        })
    }
}
