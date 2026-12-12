//! Ish vaqtidagi qiymatlar.

use super::ast::{Funksiya, Ifoda, Naqsh};
use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::HashMap;
use std::rc::Rc;

pub type Hujayra<T> = Rc<RefCell<T>>;

pub fn hj<T>(x: T) -> Hujayra<T> {
    Rc::new(RefCell::new(x))
}

#[derive(Clone)]
pub enum Q {
    Unit,
    Bool(bool),
    Int(i64),
    Float(f64),
    Char(char),
    Str(Hujayra<String>),
    Vec(Hujayra<Vec<Q>>),
    Tuple(Hujayra<Vec<Q>>),
    Map(Hujayra<Xarita>),
    Set(Hujayra<Xarita>),
    Struct(Hujayra<Obyekt>),
    Enum(Rc<EnumQ>),
    Range(i64, Option<i64>),
    Func(Rc<Funksiya>, Option<Rc<str>>),
    Closure(Rc<Yopilma>),
    Konstruktor(Rc<str>, Rc<str>),
    Ichki(Rc<str>),
    Ref(Joy),
    Kirish(Hujayra<Xarita>, Box<Q>),
    Formatter(Hujayra<String>),
    Standart,
    Stdin,
    Stdout,
}

pub struct Obyekt {
    pub tur: Rc<str>,
    pub maydonlar: Vec<(Rc<str>, Q)>,
    pub kortej: bool,
}

pub struct EnumQ {
    pub tur: Rc<str>,
    pub variant: Rc<str>,
    pub data: EnumData,
}

pub enum EnumData {
    Birlik,
    Kortej(Vec<Q>),
    Nomli(Vec<(Rc<str>, Q)>),
}

pub struct Yopilma {
    pub param: Rc<Vec<Naqsh>>,
    pub tana: Rc<Ifoda>,
    pub muhit: Rc<super::ijro::Muhit>,
    pub ozi_tur: Option<Rc<str>>,
}

#[derive(Clone)]
pub enum Joy {
    Hujayra(Hujayra<Q>),
    Element(Hujayra<Vec<Q>>, usize),
    Maydon(Hujayra<Obyekt>, usize),
    Qiymat(Hujayra<Xarita>, usize),
}

impl Joy {
    pub fn ol(&self) -> Q {
        match self {
            Joy::Hujayra(h) => h.borrow().clone(),
            Joy::Element(v, i) => v.borrow().get(*i).cloned().unwrap_or(Q::Unit),
            Joy::Maydon(o, i) => o.borrow().maydonlar[*i].1.clone(),
            Joy::Qiymat(m, i) => m.borrow().juftlar.get(*i).map(|j| j.1.clone()).unwrap_or(Q::Unit),
        }
    }
    pub fn qoy(&self, q: Q) {
        match self {
            Joy::Hujayra(h) => *h.borrow_mut() = q,
            Joy::Element(v, i) => {
                if let Some(x) = v.borrow_mut().get_mut(*i) {
                    *x = q
                }
            }
            Joy::Maydon(o, i) => o.borrow_mut().maydonlar[*i].1 = q,
            Joy::Qiymat(m, i) => {
                if let Some(x) = m.borrow_mut().juftlar.get_mut(*i) {
                    x.1 = q
                }
            }
        }
    }
}

/// HashMap / BTreeMap / HashSet / BTreeSet uchun umumiy saqlovchi.
pub struct Xarita {
    pub juftlar: Vec<(Q, Q)>,
    pub tartibli: bool,
    indeks: HashMap<String, usize>,
}

impl Xarita {
    pub fn yangi(tartibli: bool) -> Self {
        Xarita {
            juftlar: Vec::new(),
            tartibli,
            indeks: HashMap::new(),
        }
    }
    pub fn top(&self, k: &Q) -> Option<usize> {
        if self.tartibli {
            self.juftlar
                .binary_search_by(|(x, _)| solishtir(x, k).unwrap_or(Ordering::Equal))
                .ok()
        } else {
            self.indeks.get(&kalit(k)).copied()
        }
    }
    pub fn qosh(&mut self, k: Q, v: Q) -> Option<Q> {
        if let Some(i) = self.top(&k) {
            return Some(std::mem::replace(&mut self.juftlar[i].1, v));
        }
        if self.tartibli {
            let i = self
                .juftlar
                .binary_search_by(|(x, _)| solishtir(x, &k).unwrap_or(Ordering::Equal))
                .unwrap_or_else(|i| i);
            self.juftlar.insert(i, (k, v));
        } else {
            self.indeks.insert(kalit(&k), self.juftlar.len());
            self.juftlar.push((k, v));
        }
        None
    }
    pub fn ochir(&mut self, k: &Q) -> Option<Q> {
        let i = self.top(k)?;
        let (_, v) = self.juftlar.remove(i);
        if !self.tartibli {
            self.indeks.clear();
            for (j, (k, _)) in self.juftlar.iter().enumerate() {
                self.indeks.insert(kalit(k), j);
            }
        }
        Some(v)
    }
    pub fn tozala(&mut self) {
        self.juftlar.clear();
        self.indeks.clear();
    }
}

fn kalit(k: &Q) -> String {
    let mut s = String::new();
    sof_korsat(&d(k), true, false, 0, &mut s);
    s
}

// ---------- yordamchi konstruktorlar ----------
pub fn satr(s: impl Into<String>) -> Q {
    Q::Str(hj(s.into()))
}
pub fn vektor(v: Vec<Q>) -> Q {
    Q::Vec(hj(v))
}
pub fn kortej(v: Vec<Q>) -> Q {
    Q::Tuple(hj(v))
}
pub fn enum_q(tur: &str, variant: &str, data: Vec<Q>) -> Q {
    Q::Enum(Rc::new(EnumQ {
        tur: tur.into(),
        variant: variant.into(),
        data: if data.is_empty() {
            EnumData::Birlik
        } else {
            EnumData::Kortej(data)
        },
    }))
}
pub fn bor(q: Q) -> Q {
    enum_q("Option", "Some", vec![q])
}
pub fn yoq() -> Q {
    enum_q("Option", "None", vec![])
}
pub fn ixtiyoriy(q: Option<Q>) -> Q {
    q.map(bor).unwrap_or_else(yoq)
}
pub fn yaxshi(q: Q) -> Q {
    enum_q("Result", "Ok", vec![q])
}
pub fn xato_q(q: Q) -> Q {
    enum_q("Result", "Err", vec![q])
}
pub fn tartib(o: Ordering) -> Q {
    enum_q(
        "Ordering",
        match o {
            Ordering::Less => "Less",
            Ordering::Equal => "Equal",
            Ordering::Greater => "Greater",
        },
        vec![],
    )
}

/// Havolani ochadi (avtomatik dereference).
pub fn d(q: &Q) -> Q {
    match q {
        Q::Ref(j) => d(&j.ol()),
        q => q.clone(),
    }
}

impl Q {
    pub fn tur_nomi(&self) -> String {
        match self {
            Q::Unit => "()".into(),
            Q::Bool(_) => "bool".into(),
            Q::Int(_) => "butun son".into(),
            Q::Float(_) => "kasr son".into(),
            Q::Char(_) => "belgi".into(),
            Q::Str(_) => "Satr".into(),
            Q::Vec(_) => "Vektor".into(),
            Q::Tuple(_) => "kortej".into(),
            Q::Map(_) => "Lugat".into(),
            Q::Set(_) => "to'plam".into(),
            Q::Struct(o) => o.borrow().tur.to_string(),
            Q::Enum(e) => super::uz(&e.tur),
            Q::Range(..) => "oraliq".into(),
            Q::Func(..) | Q::Closure(_) | Q::Konstruktor(..) | Q::Ichki(_) => "funksiya".into(),
            Q::Ref(j) => d(&j.ol()).tur_nomi(),
            Q::Kirish(..) => "Entry".into(),
            Q::Formatter(_) => "Formatter".into(),
            Q::Standart => "standart qiymat".into(),
            Q::Stdin | Q::Stdout => "io".into(),
        }
    }
}

/// Ko'chirish/nusxa semantikasi uchun sayoz nusxa (ichki Rc'lar bo'lishiladi).
pub fn sayoz(q: &Q) -> Q {
    match q {
        Q::Str(s) => satr(s.borrow().clone()),
        Q::Vec(v) => vektor(v.borrow().clone()),
        Q::Tuple(v) => kortej(v.borrow().clone()),
        Q::Struct(o) => {
            let o = o.borrow();
            Q::Struct(hj(Obyekt {
                tur: o.tur.clone(),
                maydonlar: o.maydonlar.clone(),
                kortej: o.kortej,
            }))
        }
        q => q.clone(),
    }
}

/// `.clone()` — chuqur nusxa.
pub fn chuqur(q: &Q) -> Q {
    match q {
        Q::Str(s) => satr(s.borrow().clone()),
        Q::Vec(v) => vektor(v.borrow().iter().map(chuqur).collect()),
        Q::Tuple(v) => kortej(v.borrow().iter().map(chuqur).collect()),
        Q::Struct(o) => {
            let o = o.borrow();
            Q::Struct(hj(Obyekt {
                tur: o.tur.clone(),
                maydonlar: o.maydonlar.iter().map(|(k, v)| (k.clone(), chuqur(v))).collect(),
                kortej: o.kortej,
            }))
        }
        Q::Enum(e) => Q::Enum(Rc::new(EnumQ {
            tur: e.tur.clone(),
            variant: e.variant.clone(),
            data: match &e.data {
                EnumData::Birlik => EnumData::Birlik,
                EnumData::Kortej(v) => EnumData::Kortej(v.iter().map(chuqur).collect()),
                EnumData::Nomli(v) => EnumData::Nomli(v.iter().map(|(k, x)| (k.clone(), chuqur(x))).collect()),
            },
        })),
        Q::Map(m) | Q::Set(m) => {
            let m = m.borrow();
            let mut y = Xarita::yangi(m.tartibli);
            for (k, v) in &m.juftlar {
                y.qosh(chuqur(k), chuqur(v));
            }
            if matches!(q, Q::Map(_)) {
                Q::Map(hj(y))
            } else {
                Q::Set(hj(y))
            }
        }
        Q::Ref(j) => chuqur(&j.ol()),
        q => q.clone(),
    }
}

pub fn teng(a: &Q, b: &Q) -> bool {
    match (&d(a), &d(b)) {
        (Q::Unit, Q::Unit) => true,
        (Q::Bool(x), Q::Bool(y)) => x == y,
        (Q::Int(x), Q::Int(y)) => x == y,
        (Q::Float(x), Q::Float(y)) => x == y,
        (Q::Int(x), Q::Float(y)) | (Q::Float(y), Q::Int(x)) => (*x as f64) == *y,
        (Q::Char(x), Q::Char(y)) => x == y,
        (Q::Str(x), Q::Str(y)) => *x.borrow() == *y.borrow(),
        (Q::Vec(x), Q::Vec(y)) | (Q::Tuple(x), Q::Tuple(y)) => {
            let (x, y) = (x.borrow(), y.borrow());
            x.len() == y.len() && x.iter().zip(y.iter()).all(|(a, b)| teng(a, b))
        }
        (Q::Map(x), Q::Map(y)) | (Q::Set(x), Q::Set(y)) => {
            let (x, y) = (x.borrow(), y.borrow());
            x.juftlar.len() == y.juftlar.len()
                && x.juftlar
                    .iter()
                    .all(|(k, v)| y.top(k).is_some_and(|i| teng(v, &y.juftlar[i].1)))
        }
        (Q::Struct(x), Q::Struct(y)) => {
            if Rc::ptr_eq(x, y) {
                return true;
            }
            let (x, y) = (x.borrow(), y.borrow());
            x.tur == y.tur
                && x.maydonlar
                    .iter()
                    .zip(y.maydonlar.iter())
                    .all(|(a, b)| teng(&a.1, &b.1))
        }
        (Q::Enum(x), Q::Enum(y)) => {
            x.tur == y.tur
                && x.variant == y.variant
                && match (&x.data, &y.data) {
                    (EnumData::Birlik, EnumData::Birlik) => true,
                    (EnumData::Kortej(a), EnumData::Kortej(b)) => {
                        a.len() == b.len() && a.iter().zip(b).all(|(a, b)| teng(a, b))
                    }
                    (EnumData::Nomli(a), EnumData::Nomli(b)) => a.iter().zip(b).all(|(a, b)| teng(&a.1, &b.1)),
                    _ => false,
                }
        }
        (Q::Range(a, b), Q::Range(c, e)) => a == c && b == e,
        (Q::Standart, Q::Int(0)) | (Q::Int(0), Q::Standart) => true,
        _ => false,
    }
}

pub fn solishtir(a: &Q, b: &Q) -> Option<Ordering> {
    match (&d(a), &d(b)) {
        (Q::Int(x), Q::Int(y)) => Some(x.cmp(y)),
        (Q::Float(x), Q::Float(y)) => x.partial_cmp(y),
        (Q::Int(x), Q::Float(y)) => (*x as f64).partial_cmp(y),
        (Q::Float(x), Q::Int(y)) => x.partial_cmp(&(*y as f64)),
        (Q::Char(x), Q::Char(y)) => Some(x.cmp(y)),
        (Q::Bool(x), Q::Bool(y)) => Some(x.cmp(y)),
        (Q::Str(x), Q::Str(y)) => Some(x.borrow().as_str().cmp(y.borrow().as_str())),
        (Q::Unit, Q::Unit) => Some(Ordering::Equal),
        (Q::Vec(x), Q::Vec(y)) | (Q::Tuple(x), Q::Tuple(y)) => {
            let (x, y) = (x.borrow(), y.borrow());
            for (a, b) in x.iter().zip(y.iter()) {
                match solishtir(a, b)? {
                    Ordering::Equal => continue,
                    o => return Some(o),
                }
            }
            Some(x.len().cmp(&y.len()))
        }
        (Q::Struct(x), Q::Struct(y)) => {
            let (x, y) = (x.borrow(), y.borrow());
            for (a, b) in x.maydonlar.iter().zip(y.maydonlar.iter()) {
                match solishtir(&a.1, &b.1)? {
                    Ordering::Equal => continue,
                    o => return Some(o),
                }
            }
            Some(Ordering::Equal)
        }
        (Q::Enum(x), Q::Enum(y)) if x.tur.as_ref() == "Option" => match (x.variant.as_ref(), y.variant.as_ref()) {
            ("None", "None") => Some(Ordering::Equal),
            ("None", _) => Some(Ordering::Less),
            (_, "None") => Some(Ordering::Greater),
            _ => solishtir(&enum_ichi(x)[0], &enum_ichi(y)[0]),
        },
        (Q::Enum(x), Q::Enum(y)) if x.tur == y.tur && variant_tartibi(&x.tur, &x.variant).is_some() => {
            let (a, b) = (
                variant_tartibi(&x.tur, &x.variant)?,
                variant_tartibi(&y.tur, &y.variant)?,
            );
            if a != b {
                return Some(a.cmp(&b));
            }
            for (p, q) in enum_ichi(x).iter().zip(enum_ichi(y).iter()) {
                match solishtir(p, q)? {
                    Ordering::Equal => continue,
                    o => return Some(o),
                }
            }
            Some(Ordering::Equal)
        }
        (Q::Enum(x), Q::Enum(y)) if x.tur.as_ref() == "Ordering" => {
            let r = |v: &str| match v {
                "Less" => 0,
                "Equal" => 1,
                _ => 2,
            };
            Some(r(&x.variant).cmp(&r(&y.variant)))
        }
        _ => None,
    }
}

thread_local! {
    /// Foydalanuvchi tanlovlarining variant tartibi (derive(PartialOrd) uchun).
    static VARIANT_TARTIBI: RefCell<HashMap<(String, String), usize>> = RefCell::new(HashMap::new());
}

pub fn variant_tartibini_yoz(tur: &str, variantlar: &[String]) {
    VARIANT_TARTIBI.with(|t| {
        let mut t = t.borrow_mut();
        for (i, v) in variantlar.iter().enumerate() {
            t.insert((tur.to_string(), v.clone()), i);
        }
    });
}

fn variant_tartibi(tur: &str, v: &str) -> Option<usize> {
    VARIANT_TARTIBI.with(|t| t.borrow().get(&(tur.to_string(), v.to_string())).copied())
}

pub fn enum_ichi(e: &EnumQ) -> Vec<Q> {
    match &e.data {
        EnumData::Birlik => vec![],
        EnumData::Kortej(v) => v.clone(),
        EnumData::Nomli(v) => v.iter().map(|x| x.1.clone()).collect(),
    }
}

/// Foydalanuvchi `fmt` ini chaqirmaydigan sof ko'rsatish (Debug yoki Display).
/// Natija `false` bo'lsa, qiymat Display'ni qo'llab-quvvatlamaydi.
pub fn sof_korsat(q: &Q, debug: bool, chiroyli: bool, chuq: usize, s: &mut String) -> bool {
    korsat_umumiy(q, debug, chiroyli, chuq, s, &mut |_, _, _| None)
}

pub type Foydalanuvchi<'a> = dyn FnMut(&Q, bool, &mut String) -> Option<bool> + 'a;

pub fn korsat_umumiy(q: &Q, debug: bool, chiroyli: bool, chuq: usize, s: &mut String, f: &mut Foydalanuvchi) -> bool {
    let q = d(q);
    if matches!(q, Q::Struct(_) | Q::Enum(_)) {
        if let Some(natija) = f(&q, debug, s) {
            return natija;
        }
    }
    let ich = |s: &mut String, c: usize| {
        for _ in 0..c {
            s.push_str("    ");
        }
    };
    // ro'yxat yozish yordamchisi
    fn royxat(
        s: &mut String,
        och: &str,
        yop: &str,
        el: &[(Option<String>, Q)],
        chiroyli: bool,
        chuq: usize,
        f: &mut Foydalanuvchi,
        bitta_vergul: bool,
    ) -> bool {
        s.push_str(och);
        if el.is_empty() {
            s.push_str(yop);
            return true;
        }
        if chiroyli {
            s.push('\n');
            for (k, v) in el {
                for _ in 0..chuq + 1 {
                    s.push_str("    ");
                }
                if let Some(k) = k {
                    s.push_str(k);
                }
                if !korsat_umumiy(v, true, true, chuq + 1, s, f) {
                    return false;
                }
                s.push_str(",\n");
            }
            for _ in 0..chuq {
                s.push_str("    ");
            }
        } else {
            for (i, (k, v)) in el.iter().enumerate() {
                if i > 0 {
                    s.push_str(", ");
                }
                if let Some(k) = k {
                    s.push_str(k);
                }
                if !korsat_umumiy(v, true, false, chuq, s, f) {
                    return false;
                }
            }
            if bitta_vergul && el.len() == 1 {
                s.push(',');
            }
        }
        s.push_str(yop);
        true
    }
    let _ = ich;
    match &q {
        Q::Unit => {
            if !debug {
                return false;
            }
            s.push_str("()");
        }
        Q::Bool(b) => s.push_str(if *b { "true" } else { "false" }),
        Q::Int(n) => s.push_str(&n.to_string()),
        Q::Float(x) => s.push_str(&if debug { format!("{x:?}") } else { format!("{x}") }),
        Q::Char(c) => s.push_str(&if debug { format!("{c:?}") } else { c.to_string() }),
        Q::Str(t) => s.push_str(&if debug {
            format!("{:?}", t.borrow())
        } else {
            t.borrow().clone()
        }),
        Q::Standart => s.push('0'),
        Q::Vec(v) => {
            if !debug {
                return false;
            }
            let el: Vec<_> = v.borrow().iter().map(|x| (None, x.clone())).collect();
            return royxat(s, "[", "]", &el, chiroyli, chuq, f, false);
        }
        Q::Tuple(v) => {
            if !debug {
                return false;
            }
            let el: Vec<_> = v.borrow().iter().map(|x| (None, x.clone())).collect();
            return royxat(s, "(", ")", &el, chiroyli, chuq, f, true);
        }
        Q::Map(m) => {
            if !debug {
                return false;
            }
            let m = m.borrow();
            s.push('{');
            if chiroyli && !m.juftlar.is_empty() {
                s.push('\n');
                for (k, v) in &m.juftlar {
                    for _ in 0..chuq + 1 {
                        s.push_str("    ");
                    }
                    korsat_umumiy(k, true, true, chuq + 1, s, f);
                    s.push_str(": ");
                    korsat_umumiy(v, true, true, chuq + 1, s, f);
                    s.push_str(",\n");
                }
                for _ in 0..chuq {
                    s.push_str("    ");
                }
            } else {
                for (i, (k, v)) in m.juftlar.iter().enumerate() {
                    if i > 0 {
                        s.push_str(", ");
                    }
                    korsat_umumiy(k, true, false, chuq, s, f);
                    s.push_str(": ");
                    korsat_umumiy(v, true, false, chuq, s, f);
                }
            }
            s.push('}');
        }
        Q::Set(m) => {
            if !debug {
                return false;
            }
            let el: Vec<_> = m.borrow().juftlar.iter().map(|x| (None, x.0.clone())).collect();
            return royxat(s, "{", "}", &el, chiroyli, chuq, f, false);
        }
        Q::Struct(o) => {
            if !debug {
                return false;
            }
            let o = o.borrow();
            s.push_str(&o.tur);
            if o.maydonlar.is_empty() {
                return true;
            }
            if o.kortej {
                let el: Vec<_> = o.maydonlar.iter().map(|x| (None, x.1.clone())).collect();
                return royxat(s, "(", ")", &el, chiroyli, chuq, f, false);
            }
            let el: Vec<_> = o
                .maydonlar
                .iter()
                .map(|(k, v)| (Some(format!("{k}: ")), v.clone()))
                .collect();
            return royxat(
                s,
                if chiroyli { " {" } else { " { " },
                if chiroyli { "}" } else { " }" },
                &el,
                chiroyli,
                chuq,
                f,
                false,
            );
        }
        Q::Enum(e) => {
            if !debug {
                return false;
            }
            s.push_str(&e.variant);
            match &e.data {
                EnumData::Birlik => {}
                EnumData::Kortej(v) => {
                    let el: Vec<_> = v.iter().map(|x| (None, x.clone())).collect();
                    return royxat(s, "(", ")", &el, chiroyli, chuq, f, false);
                }
                EnumData::Nomli(v) => {
                    let el: Vec<_> = v.iter().map(|(k, x)| (Some(format!("{k}: ")), x.clone())).collect();
                    return royxat(
                        s,
                        if chiroyli { " {" } else { " { " },
                        if chiroyli { "}" } else { " }" },
                        &el,
                        chiroyli,
                        chuq,
                        f,
                        false,
                    );
                }
            }
        }
        Q::Range(a, b) => {
            if !debug {
                return false;
            }
            s.push_str(&format!("{a}.."));
            if let Some(b) = b {
                s.push_str(&b.to_string());
            }
        }
        _ => {
            if !debug {
                return false;
            }
            s.push_str(&format!("<{}>", q.tur_nomi()));
        }
    }
    true
}
