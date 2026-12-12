//! Makroslar va satr formatlash (`yozln!`, `shakl!` ...).

use super::ast::{Ifoda, Lit, I};
use super::ijro::{Interp, Muhit, Oqim, R};
use super::qiymat::*;
use super::uz;
use std::rc::Rc;

#[derive(Default)]
struct Spek {
    toldir: Option<char>,
    tekis: Option<char>,
    plus: bool,
    alt: bool,
    nol: bool,
    kenglik: Option<usize>,
    aniqlik: Option<usize>,
    tur: String,
}

impl Interp {
    pub fn makro(&mut self, nom: &str, args: &[Ifoda], m: &Rc<Muhit>) -> R<Q> {
        match nom {
            "println" | "print" | "eprintln" | "eprint" => {
                let mut s = if args.is_empty() {
                    String::new()
                } else {
                    self.formatla(args, m)?
                };
                if nom.ends_with("ln") {
                    s.push('\n');
                }
                if nom.starts_with('e') {
                    self.xato_yoz(&s);
                } else {
                    self.yoz(&s);
                }
                Ok(Q::Unit)
            }
            "format" => Ok(satr(self.formatla(args, m)?)),
            "write" | "writeln" => {
                if args.is_empty() {
                    return self.xato("`write!` ga maqsad kerak");
                }
                let t = d(&self.ifoda(&args[0], m)?);
                let mut s = if args.len() > 1 {
                    self.formatla(&args[1..], m)?
                } else {
                    String::new()
                };
                if nom == "writeln" {
                    s.push('\n');
                }
                match t {
                    Q::Formatter(b) | Q::Str(b) => b.borrow_mut().push_str(&s),
                    Q::Stdout => self.yoz(&s),
                    q => return self.xato(format!("{} ga yozib bo'lmaydi", q.tur_nomi())),
                }
                Ok(yaxshi(Q::Unit))
            }
            "panic" => {
                let s = if args.is_empty() {
                    "aniq vahima".to_string()
                } else {
                    self.formatla(args, m)?
                };
                self.vahima(s)
            }
            "assert" => {
                if args.is_empty() {
                    return self.xato("`tasdiq!` ga shart kerak");
                }
                if !self.shart(&args[0], m)? {
                    let s = if args.len() > 1 {
                        self.formatla(&args[1..], m)?
                    } else {
                        "tasdiq bajarilmadi".to_string()
                    };
                    return self.vahima(s);
                }
                Ok(Q::Unit)
            }
            "assert_eq" | "assert_ne" | "debug_assert_eq" | "debug_assert_ne" => {
                if args.len() < 2 {
                    return self.xato("ikkita qiymat kerak");
                }
                let a = self.ifoda(&args[0], m)?;
                let b = self.ifoda(&args[1], m)?;
                let tengmi = teng(&a, &b);
                if tengmi != nom.ends_with("eq") {
                    let sa = self.korsat(&a, true, false)?;
                    let sb = self.korsat(&b, true, false)?;
                    let izoh = if args.len() > 2 {
                        format!(": {}", self.formatla(&args[2..], m)?)
                    } else {
                        String::new()
                    };
                    let belgi = if nom.ends_with("eq") { "==" } else { "!=" };
                    return self.vahima(format!(
                        "tasdiq bajarilmadi: `chap {belgi} o'ng`{izoh}\n  chap: {sa}\n   o'ng: {sb}"
                    ));
                }
                Ok(Q::Unit)
            }
            "debug_assert" => self.makro("assert", args, m),
            "todo" | "unimplemented" => self.vahima("hali yozilmagan"),
            "unreachable" => self.vahima("yetib bo'lmaydigan kodga yetildi"),
            "dbg" => {
                let mut oxirgi = Q::Unit;
                for a in args {
                    let v = self.ifoda(a, m)?;
                    let s = self.korsat(&v, true, true)?;
                    let q = a.q;
                    self.xato_yoz(&format!("[{q}-qator] {s}\n"));
                    oxirgi = v;
                }
                Ok(oxirgi)
            }
            _ => self.xato(format!("`{}!` makrosi qo'llab-quvvatlanmaydi", uz(nom))),
        }
    }

    /// Qiymatni matnga aylantiradi; kerak bo'lsa foydalanuvchi `fmt` metodini chaqiradi.
    pub fn korsat(&mut self, q: &Q, debug: bool, chiroyli: bool) -> R<String> {
        let mut s = String::new();
        let mut xato: Option<Oqim> = None;
        let ok = {
            let mut f = |v: &Q, debug: bool, out: &mut String| -> Option<bool> {
                if xato.is_some() {
                    return Some(true);
                }
                let tur = match v {
                    Q::Struct(o) => o.borrow().tur.to_string(),
                    Q::Enum(e) => e.tur.to_string(),
                    _ => return None,
                };
                let kalit = if debug { "fmt#Debug" } else { "fmt" };
                let fun = self.metodlar.get(&tur).and_then(|m| m.get(kalit)).cloned()?;
                let buf = hj(String::new());
                match self.funksiya_chaqir(
                    &fun,
                    Some(v.clone()),
                    vec![Q::Formatter(buf.clone())],
                    Some(tur.as_str().into()),
                ) {
                    Ok(_) => out.push_str(&buf.borrow()),
                    Err(e) => xato = Some(e),
                }
                Some(true)
            };
            korsat_umumiy(q, debug, chiroyli, 0, &mut s, &mut f)
        };
        if let Some(e) = xato {
            return Err(e);
        }
        if !ok {
            let t = d(q).tur_nomi();
            return self.xato(format!("`{t}` qiymatini `{{}}` bilan chiqarib bo'lmaydi. `{{:?}}` ishlating yoki `fmt::Display` ni amalga oshiring"));
        }
        Ok(s)
    }

    pub fn formatla(&mut self, args: &[Ifoda], m: &Rc<Muhit>) -> R<String> {
        let fmt = match &args[0].k {
            I::Lit(Lit::Satr(s)) => s.to_string(),
            _ => {
                return self
                    .xato("formatning birinchi argumenti satr literali bo'lishi kerak, masalan: yozln!(\"{}\", x)")
            }
        };
        let mut pozitsion = Vec::new();
        let mut nomli: Vec<(String, Q)> = Vec::new();
        for a in &args[1..] {
            if let I::Tayinla(None, chap, ong) = &a.k {
                if let I::Nom(n) = &chap.k {
                    let v = self.ifoda(ong, m)?;
                    nomli.push((n.clone(), v));
                    continue;
                }
            }
            pozitsion.push(self.ifoda(a, m)?);
        }
        let qator = args[0].q;
        let ch: Vec<char> = fmt.chars().collect();
        let mut out = String::new();
        let mut i = 0;
        let mut keyingi = 0;
        while i < ch.len() {
            let c = ch[i];
            if c == '{' && ch.get(i + 1) == Some(&'{') {
                out.push('{');
                i += 2;
                continue;
            }
            if c == '}' && ch.get(i + 1) == Some(&'}') {
                out.push('}');
                i += 2;
                continue;
            }
            if c != '{' {
                out.push(c);
                i += 1;
                continue;
            }
            let mut j = i + 1;
            while j < ch.len() && ch[j] != '}' {
                j += 1;
            }
            if j >= ch.len() {
                self.qator = qator;
                return self.xato("format satrida `}` yetishmayapti");
            }
            let ich: String = ch[i + 1..j].iter().collect();
            i = j + 1;
            let (arg, spek) = match ich.split_once(':') {
                Some((a, s)) => (a.trim().to_string(), s.to_string()),
                None => (ich.trim().to_string(), String::new()),
            };
            let mut sp = self.spek(&spek, &mut keyingi, &pozitsion, &nomli, m)?;
            let qiymat = if arg.is_empty() {
                let v = pozitsion.get(keyingi).cloned();
                keyingi += 1;
                v
            } else if let Ok(n) = arg.parse::<usize>() {
                pozitsion.get(n).cloned()
            } else if let Some((_, v)) = nomli.iter().find(|(k, _)| *k == arg) {
                Some(v.clone())
            } else {
                match m.top(&arg) {
                    Some((h, _)) => Some(h.borrow().clone()),
                    None => {
                        self.qator = qator;
                        match self.global(&arg) {
                            Ok(q) => Some(q),
                            Err(_) => {
                                return self.xato(format!("format satridagi `{}` o'zgaruvchisi topilmadi", uz(&arg)))
                            }
                        }
                    }
                }
            };
            let Some(v) = qiymat else {
                self.qator = qator;
                return self.xato("format satrida `{}` lar soni argumentlardan ko'p");
            };
            let v = d(&v);
            if sp.tur == "#?" {
                sp.tur = "?".into();
                sp.alt = true;
            }
            let matn = self.bir_qiymat(&v, &sp)?;
            out.push_str(&matn);
        }
        Ok(out)
    }

    fn spek(&self, s: &str, keyingi: &mut usize, poz: &[Q], nomli: &[(String, Q)], m: &Rc<Muhit>) -> R<Spek> {
        let c: Vec<char> = s.chars().collect();
        let mut sp = Spek::default();
        let mut i = 0;
        let tekis = |c: char| matches!(c, '<' | '>' | '^');
        if c.len() >= 2 && tekis(c[1]) {
            sp.toldir = Some(c[0]);
            sp.tekis = Some(c[1]);
            i = 2;
        } else if !c.is_empty() && tekis(c[0]) {
            sp.tekis = Some(c[0]);
            i = 1;
        }
        if c.get(i) == Some(&'+') {
            sp.plus = true;
            i += 1;
        }
        if c.get(i) == Some(&'#') {
            sp.alt = true;
            i += 1;
        }
        if c.get(i) == Some(&'0') {
            sp.nol = true;
            i += 1;
        }
        let son_yoki_nom = |i: &mut usize| -> R<Option<usize>> {
            let bosh = *i;
            while *i < c.len() && (c[*i].is_alphanumeric() || c[*i] == '_') {
                *i += 1;
            }
            let t: String = c[bosh..*i].iter().collect();
            if t.is_empty() {
                return Ok(None);
            }
            if c.get(*i) == Some(&'$') {
                *i += 1;
                let q = if let Ok(n) = t.parse::<usize>() {
                    poz.get(n).cloned()
                } else if let Some((_, v)) = nomli.iter().find(|(k, _)| *k == t) {
                    Some(v.clone())
                } else {
                    m.top(&t).map(|x| x.0.borrow().clone())
                };
                return match q {
                    Some(q) => Ok(Some(self.butun(&q)? as usize)),
                    None => self.xato(format!("`{t}` topilmadi")),
                };
            }
            match t.parse::<usize>() {
                Ok(n) => Ok(Some(n)),
                Err(_) => {
                    *i = bosh;
                    Ok(None)
                }
            }
        };
        sp.kenglik = son_yoki_nom(&mut i)?;
        if c.get(i) == Some(&'.') {
            i += 1;
            if c.get(i) == Some(&'*') {
                i += 1;
                let q = poz.get(*keyingi).cloned().unwrap_or(Q::Int(0));
                *keyingi += 1;
                sp.aniqlik = Some(self.butun(&q)? as usize);
            } else {
                sp.aniqlik = son_yoki_nom(&mut i)?;
            }
        }
        sp.tur = c[i..].iter().collect();
        Ok(sp)
    }

    fn bir_qiymat(&mut self, v: &Q, sp: &Spek) -> R<String> {
        let mut raqam = false;
        let mut s = match (sp.tur.as_str(), v) {
            ("x" | "X" | "o" | "b", Q::Int(n)) => {
                raqam = true;
                let (t, prefiks) = match sp.tur.as_str() {
                    "x" => (format!("{n:x}"), "0x"),
                    "X" => (format!("{n:X}"), "0x"),
                    "o" => (format!("{n:o}"), "0o"),
                    _ => (format!("{n:b}"), "0b"),
                };
                if sp.alt {
                    format!("{prefiks}{t}")
                } else {
                    t
                }
            }
            ("e", Q::Float(f)) => format!("{f:e}"),
            ("e", Q::Int(n)) => format!("{:e}", *n as f64),
            (_, Q::Float(f)) => {
                raqam = true;
                match sp.aniqlik {
                    Some(p) => format!("{f:.p$}"),
                    None if sp.tur == "?" => format!("{f:?}"),
                    None => format!("{f}"),
                }
            }
            (_, Q::Int(n)) => {
                raqam = true;
                n.to_string()
            }
            ("?", _) => self.korsat(v, true, sp.alt)?,
            ("", _) => {
                let t = self.korsat(v, false, false)?;
                match (sp.aniqlik, v) {
                    (Some(p), Q::Str(_)) => t.chars().take(p).collect(),
                    _ => t,
                }
            }
            (t, _) => return self.xato(format!("`{{:{t}}}` formati qo'llab-quvvatlanmaydi")),
        };
        if raqam && sp.plus && !s.starts_with('-') {
            s.insert(0, '+');
        }
        let oddiy = matches!(v, Q::Int(_) | Q::Float(_) | Q::Str(_) | Q::Char(_) | Q::Bool(_));
        if let Some(k) = sp.kenglik {
            let uzun = s.chars().count();
            if uzun < k && oddiy {
                let farq = k - uzun;
                if sp.nol && raqam && sp.tekis.is_none() {
                    let (ishora, qolgan) = if s.starts_with(['-', '+']) {
                        s.split_at(1)
                    } else {
                        ("", s.as_str())
                    };
                    let (prefiks, raqamlar) = if sp.alt
                        && qolgan.len() > 2
                        && qolgan.starts_with('0')
                        && qolgan[1..2].chars().all(|c| c.is_alphabetic())
                    {
                        qolgan.split_at(2)
                    } else {
                        ("", qolgan)
                    };
                    s = format!("{ishora}{prefiks}{}{raqamlar}", "0".repeat(farq));
                } else {
                    let t = sp.toldir.unwrap_or(' ').to_string();
                    let tekis = sp.tekis.unwrap_or(if raqam { '>' } else { '<' });
                    s = match tekis {
                        '<' => format!("{s}{}", t.repeat(farq)),
                        '>' => format!("{}{s}", t.repeat(farq)),
                        _ => format!("{}{s}{}", t.repeat(farq / 2), t.repeat(farq - farq / 2)),
                    };
                }
            }
        }
        Ok(s)
    }
}
