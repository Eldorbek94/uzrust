//! Ijrochi: AST ni bevosita bajaradi.

use super::ast::*;
use super::parser::asosiy_nom;
use super::qiymat::*;
use super::{uz, Xato};
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;

pub enum Oqim {
    Toxta(Option<String>, Q),
    Davom(Option<String>),
    Qaytar(Q),
    Xato(Xato),
    Chiqish(i32),
}

impl From<Xato> for Oqim {
    fn from(x: Xato) -> Self {
        Oqim::Xato(x)
    }
}

pub type R<T> = Result<T, Oqim>;

pub struct Muhit {
    vars: RefCell<HashMap<String, (Hujayra<Q>, bool)>>,
    ota: Option<Rc<Muhit>>,
}

impl Muhit {
    pub fn yangi(ota: Option<Rc<Muhit>>) -> Rc<Self> {
        Rc::new(Muhit {
            vars: RefCell::new(HashMap::new()),
            ota,
        })
    }
    pub fn top(&self, n: &str) -> Option<(Hujayra<Q>, bool)> {
        if let Some(x) = self.vars.borrow().get(n) {
            return Some(x.clone());
        }
        self.ota.as_ref()?.top(n)
    }
    pub fn qosh(&self, n: String, q: Q, ozgar: bool) {
        self.vars.borrow_mut().insert(n, (hj(q), ozgar));
    }
}

pub struct TuzilmaDef {
    pub maydonlar: Vec<(String, String)>,
    pub kortej: bool,
}

pub struct Interp {
    pub funksiyalar: HashMap<String, Rc<Funksiya>>,
    pub tuzilmalar: HashMap<String, TuzilmaDef>,
    pub tanlovlar: HashMap<String, Vec<(String, VariantTur)>>,
    pub metodlar: HashMap<String, HashMap<String, Rc<Funksiya>>>,
    xislatlar: HashMap<String, Vec<Rc<Funksiya>>>,
    amallar: Vec<(String, String)>,
    doimiy_ifoda: HashMap<String, (String, Ifoda)>,
    doimiylar: HashMap<String, Q>,
    pub qator: usize,
    chuqurlik: usize,
    pub ozi_tur: Vec<Option<Rc<str>>>,
    pub chiq: String,
    pub sinov: bool,
    pub kirish: Option<VecDeque<String>>,
}

const MAKS_CHUQURLIK: usize = 20_000;

impl Interp {
    pub fn yangi() -> Self {
        Interp {
            funksiyalar: HashMap::new(),
            tuzilmalar: HashMap::new(),
            tanlovlar: HashMap::new(),
            metodlar: HashMap::new(),
            xislatlar: HashMap::new(),
            amallar: Vec::new(),
            doimiy_ifoda: HashMap::new(),
            doimiylar: HashMap::new(),
            qator: 0,
            chuqurlik: 0,
            ozi_tur: vec![None],
            chiq: String::new(),
            sinov: false,
            kirish: None,
        }
    }

    pub fn xato<T>(&self, xabar: impl Into<String>) -> R<T> {
        Err(Oqim::Xato(Xato::yangi(self.qator, xabar.into())))
    }

    pub fn vahima<T>(&self, xabar: impl Into<String>) -> R<T> {
        let mut x = Xato::yangi(self.qator, xabar.into());
        x.vahima = true;
        Err(Oqim::Xato(x))
    }

    // ---------- chiqish ----------
    pub fn yoz(&mut self, s: &str) {
        self.chiq.push_str(s);
        if !self.sinov && self.chiq.len() > 8192 {
            self.tozala();
        }
    }

    pub fn tozala(&mut self) {
        if !self.sinov && !self.chiq.is_empty() {
            use std::io::Write;
            let mut o = std::io::stdout().lock();
            let _ = o.write_all(self.chiq.as_bytes());
            let _ = o.flush();
            self.chiq.clear();
        }
    }

    pub fn xato_yoz(&mut self, s: &str) {
        self.tozala();
        if !self.sinov {
            eprint!("{s}");
        }
    }

    // ---------- yuklash ----------
    pub fn yukla(&mut self, elementlar: Vec<Element>) {
        for e in elementlar {
            self.yukla_bitta(e);
        }
        self.standartlarni_qosh();
    }

    pub fn yukla_bitta(&mut self, e: Element) {
        match e {
            Element::Funksiya(f) => {
                self.funksiyalar.insert(f.nom.clone(), f);
            }
            Element::Tuzilma { nom, maydonlar, kortej } => {
                self.tuzilmalar.insert(nom, TuzilmaDef { maydonlar, kortej });
            }
            Element::Tanlov { nom, variantlar } => {
                variant_tartibini_yoz(&nom, &variantlar.iter().map(|v| v.0.clone()).collect::<Vec<_>>());
                self.tanlovlar.insert(nom, variantlar);
            }
            Element::Amalga { tur, xislat, metodlar } => {
                let t = self.metodlar.entry(tur.clone()).or_default();
                for f in metodlar {
                    let kalit = if xislat.as_deref() == Some("Debug") && f.nom == "fmt" {
                        "fmt#Debug".to_string()
                    } else {
                        f.nom.clone()
                    };
                    t.insert(kalit, f);
                }
                if let Some(x) = xislat {
                    self.amallar.push((tur, x));
                }
            }
            Element::Xislat { nom, metodlar } => {
                self.xislatlar.insert(nom, metodlar);
            }
            Element::Doimiy { nom, tur, qiymat } => {
                self.doimiy_ifoda.insert(nom, (tur, qiymat));
            }
            Element::Modul { elementlar, .. } => {
                for e in elementlar {
                    self.yukla_bitta(e);
                }
            }
            Element::Hech => {}
        }
    }

    fn standartlarni_qosh(&mut self) {
        for (tur, x) in std::mem::take(&mut self.amallar) {
            if let Some(ms) = self.xislatlar.get(&x).cloned() {
                let t = self.metodlar.entry(tur.clone()).or_default();
                for f in ms {
                    if f.tana.is_some() && !t.contains_key(&f.nom) {
                        t.insert(f.nom.clone(), f);
                    }
                }
            }
            self.amallar.push((tur, x));
        }
    }

    pub fn asosiy(&mut self) -> R<Q> {
        let f = match self.funksiyalar.get("main") {
            Some(f) => f.clone(),
            None => {
                return self
                    .xato("`asosiy` funksiyasi topilmadi. Dastur `funksiya asosiy() { ... }` bilan boshlanishi kerak")
            }
        };
        self.qator = f.q;
        let r = self.funksiya_chaqir(&f, None, vec![], None)?;
        if let Q::Enum(e) = &r {
            if e.tur.as_ref() == "Result" && e.variant.as_ref() == "Err" {
                let ichi = enum_ichi(e).pop().unwrap_or(Q::Unit);
                let s = self.korsat(&ichi, true, false)?;
                self.xato_yoz(&format!("Xato: {s}\n"));
                return Err(Oqim::Chiqish(1));
            }
        }
        Ok(r)
    }

    // ---------- funksiya chaqirish ----------
    pub fn funksiya_chaqir(&mut self, f: &Rc<Funksiya>, ozi: Option<Q>, args: Vec<Q>, tur: Option<Rc<str>>) -> R<Q> {
        let tana = match &f.tana {
            Some(t) => t.clone(),
            None => return self.xato(format!("`{}` funksiyasining tanasi yo'q", uz(&f.nom))),
        };
        if args.len() != f.param.len() {
            return self.xato(format!(
                "`{}` funksiyasi {} ta argument kutadi, lekin {} ta berildi",
                uz(&f.nom),
                f.param.len(),
                args.len()
            ));
        }
        if self.chuqurlik >= MAKS_CHUQURLIK {
            return self.xato("rekursiya juda chuqur (cheksiz rekursiya bo'lishi mumkin)");
        }
        let m = Muhit::yangi(None);
        if let Some(o) = ozi {
            m.qosh("self".into(), o, true);
        }
        for ((naqsh, t), v) in f.param.iter().zip(args) {
            let v = self.kutilgan(v, t);
            self.bogla(naqsh, v, &m)?;
        }
        let chaqiruv_qatori = self.qator;
        self.chuqurlik += 1;
        self.ozi_tur.push(tur);
        let r = self.blok(&tana, &m);
        self.ozi_tur.pop();
        self.chuqurlik -= 1;
        let v = match r {
            Ok(v) => v,
            Err(Oqim::Qaytar(v)) => v,
            Err(Oqim::Toxta(..)) | Err(Oqim::Davom(_)) => {
                return self.xato("`toxta`/`davom` tsikldan tashqarida ishlatildi")
            }
            Err(e) => return Err(e),
        };
        self.qator = chaqiruv_qatori;
        Ok(match &f.qaytish {
            // `&` bilan qaytsa — havola (nusxa emas), aks holda ko'chirish/nusxa
            Some(t) if t.starts_with('&') => v,
            Some(t) => self.kutilgan(sayoz(&v), t),
            None => v,
        })
    }

    pub fn chaqir(&mut self, f: &Q, args: Vec<Q>) -> R<Q> {
        match d(f) {
            Q::Func(f, tur) => {
                if f.ozi {
                    let mut args = args;
                    if args.is_empty() {
                        return self.xato(format!("`{}` metodi `ozi` ni kutadi", uz(&f.nom)));
                    }
                    let o = args.remove(0);
                    self.funksiya_chaqir(&f, Some(o), args, tur)
                } else {
                    self.funksiya_chaqir(&f, None, args, tur)
                }
            }
            Q::Closure(c) => {
                if args.len() != c.param.len() {
                    return self.xato(format!(
                        "yopilma {} ta argument kutadi, lekin {} ta berildi",
                        c.param.len(),
                        args.len()
                    ));
                }
                if self.chuqurlik >= MAKS_CHUQURLIK {
                    return self.xato("rekursiya juda chuqur");
                }
                let m = Muhit::yangi(Some(c.muhit.clone()));
                for (n, v) in c.param.iter().zip(args) {
                    self.bogla(n, v, &m)?;
                }
                self.chuqurlik += 1;
                self.ozi_tur.push(c.ozi_tur.clone());
                let r = self.ifoda(&c.tana, &m);
                self.ozi_tur.pop();
                self.chuqurlik -= 1;
                match r {
                    Ok(v) | Err(Oqim::Qaytar(v)) => Ok(v),
                    Err(e) => Err(e),
                }
            }
            Q::Konstruktor(tur, v) => {
                if v.is_empty() {
                    let maydonlar = args
                        .into_iter()
                        .enumerate()
                        .map(|(i, q)| (Rc::from(i.to_string().as_str()), q))
                        .collect();
                    Ok(Q::Struct(hj(Obyekt {
                        tur,
                        maydonlar,
                        kortej: true,
                    })))
                } else {
                    let kutilgan = self
                        .tanlovlar
                        .get(tur.as_ref())
                        .and_then(|vs| vs.iter().find(|x| x.0 == v.as_ref()))
                        .map(|x| x.1.clone());
                    if let Some(VariantTur::Kortej(n)) = kutilgan {
                        if n != args.len() {
                            return self.xato(format!(
                                "`{tur}::{v}` {n} ta qiymat kutadi, lekin {} ta berildi",
                                args.len()
                            ));
                        }
                    }
                    Ok(Q::Enum(Rc::new(EnumQ {
                        tur,
                        variant: v,
                        data: EnumData::Kortej(args),
                    })))
                }
            }
            Q::Ichki(n) => self.ichki(&n, args),
            q => self.xato(format!(
                "`{}` turidagi qiymatni funksiya sifatida chaqirib bo'lmaydi",
                q.tur_nomi()
            )),
        }
    }

    // ---------- bloklar ----------
    pub fn blok(&mut self, b: &Blok, ota: &Rc<Muhit>) -> R<Q> {
        let m = Muhit::yangi(Some(ota.clone()));
        self.blok_ichida(b, &m)
    }

    pub fn blok_ichida(&mut self, b: &Blok, m: &Rc<Muhit>) -> R<Q> {
        for g in &b.gaplar {
            if let Gap::Element(e) = g {
                self.yukla_bitta(e.clone());
            }
        }
        for g in &b.gaplar {
            match g {
                Gap::Deylik(n, t, init, aks) => self.deylik(n, t.as_deref(), init.as_ref(), aks.as_ref(), m)?,
                Gap::Ifoda(e) => {
                    self.ifoda(e, m)?;
                }
                Gap::Element(_) => {}
            }
        }
        match &b.oxirgi {
            Some(e) => self.ifoda(e, m),
            None => Ok(Q::Unit),
        }
    }

    fn deylik(
        &mut self,
        n: &Naqsh,
        t: Option<&str>,
        init: Option<&Ifoda>,
        aks: Option<&Rc<Blok>>,
        m: &Rc<Muhit>,
    ) -> R<()> {
        let Some(init) = init else {
            let mut nomlar = Vec::new();
            naqsh_nomlari(n, &mut nomlar);
            for x in nomlar {
                m.qosh(x, Q::Unit, true);
            }
            return Ok(());
        };
        let mut v = self.qiymat(init, m)?;
        if let Some(t) = t {
            v = self.kutilgan(v, t);
        }
        let mut bog = Vec::new();
        if self.mos(n, &v, &mut bog)? {
            for (k, q, o) in bog {
                m.qosh(k, q, o);
            }
            Ok(())
        } else if let Some(a) = aks {
            self.blok(a, m)?;
            self.xato("`deylik ... aks` bloki chiqib ketishi kerak (qaytar/toxta)")
        } else {
            self.xato("`deylik` naqshi qiymatga mos kelmadi")
        }
    }

    fn bogla(&mut self, n: &Naqsh, v: Q, m: &Rc<Muhit>) -> R<()> {
        let mut bog = Vec::new();
        if !self.mos(n, &v, &mut bog)? {
            return self.xato("argument naqshga mos kelmadi");
        }
        for (k, q, o) in bog {
            m.qosh(k, q, o);
        }
        Ok(())
    }

    // ---------- naqshlar ----------
    pub fn mos(&mut self, n: &Naqsh, q: &Q, bog: &mut Vec<(String, Q, bool)>) -> R<bool> {
        Ok(match n {
            Naqsh::Har | Naqsh::Qolgan => true,
            Naqsh::Bogla(nom, o, ich) => {
                if let Some(ich) = ich {
                    if !self.mos(ich, q, bog)? {
                        return Ok(false);
                    }
                }
                bog.push((nom.clone(), q.clone(), *o));
                true
            }
            Naqsh::Lit(l) => teng(&lit(l), q),
            Naqsh::Oraliq(a, b, ichiga) => {
                let v = d(q);
                let (a, b) = (lit(a), lit(b));
                matches!(solishtir(&v, &a), Some(o) if o.is_ge())
                    && matches!(solishtir(&v, &b), Some(o) if o.is_lt() || (*ichiga && o.is_eq()))
            }
            Naqsh::Havola(p) => self.mos(p, &d(q), bog)?,
            Naqsh::Yoki(ps) => {
                for p in ps {
                    let mut b = Vec::new();
                    if self.mos(p, q, &mut b)? {
                        bog.extend(b);
                        return Ok(true);
                    }
                }
                false
            }
            Naqsh::Kortej(ps) => match d(q) {
                Q::Tuple(v) => {
                    let v = v.borrow().clone();
                    self.ketma_ket(ps, &v, bog)?
                }
                _ => false,
            },
            Naqsh::Bolak(ps) => match d(q) {
                Q::Vec(v) => {
                    let v = v.borrow().clone();
                    self.ketma_ket(ps, &v, bog)?
                }
                _ => false,
            },
            Naqsh::Variant(yol, ich) => {
                let nom = yol.last().unwrap();
                match d(q) {
                    Q::Enum(e) => {
                        if e.variant.as_ref() != nom {
                            return Ok(false);
                        }
                        if yol.len() >= 2 {
                            let t = &yol[yol.len() - 2];
                            if t != "Self" && self.tanlovlar.contains_key(t) && e.tur.as_ref() != t {
                                return Ok(false);
                            }
                        }
                        match ich {
                            None => true,
                            Some(ps) => {
                                let v = enum_ichi(&e);
                                self.ketma_ket(ps, &v, bog)?
                            }
                        }
                    }
                    Q::Struct(o) => {
                        let ozi = self.joriy_ozi();
                        let tur = o.borrow().tur.clone();
                        if tur.as_ref() != nom && !(nom == "Self" && ozi.as_deref() == Some(&*tur)) {
                            return Ok(false);
                        }
                        match ich {
                            None => true,
                            Some(ps) => {
                                let v: Vec<Q> = o.borrow().maydonlar.iter().map(|x| x.1.clone()).collect();
                                self.ketma_ket(ps, &v, bog)?
                            }
                        }
                    }
                    v => {
                        if ich.is_none() && yol.len() == 1 && self.doimiy_ifoda.contains_key(nom) {
                            let c = self.global(nom)?;
                            teng(&c, &v)
                        } else {
                            false
                        }
                    }
                }
            }
            Naqsh::Tuzilma(yol, maydonlar) => {
                let nom = yol.last().unwrap();
                let juftlar: Vec<(Rc<str>, Q)> = match d(q) {
                    Q::Struct(o) => {
                        let o = o.borrow();
                        let ozi = self.joriy_ozi();
                        if o.tur.as_ref() != nom && !(nom == "Self" && ozi.as_deref() == Some(&*o.tur)) {
                            return Ok(false);
                        }
                        o.maydonlar.clone()
                    }
                    Q::Enum(e) => {
                        if e.variant.as_ref() != nom {
                            return Ok(false);
                        }
                        match &e.data {
                            EnumData::Nomli(v) => v.clone(),
                            _ => return Ok(false),
                        }
                    }
                    _ => return Ok(false),
                };
                for (m, p) in maydonlar {
                    let Some((_, v)) = juftlar.iter().find(|(k, _)| k.as_ref() == m) else {
                        return self.xato(format!("`{nom}` da `{m}` maydoni yo'q"));
                    };
                    if !self.mos(p, v, bog)? {
                        return Ok(false);
                    }
                }
                true
            }
        })
    }

    fn ketma_ket(&mut self, ps: &[Naqsh], v: &[Q], bog: &mut Vec<(String, Q, bool)>) -> R<bool> {
        let qolgan = ps.iter().position(|p| {
            matches!(p, Naqsh::Qolgan) || matches!(p, Naqsh::Bogla(_, _, Some(i)) if matches!(**i, Naqsh::Qolgan))
        });
        match qolgan {
            None => {
                if ps.len() != v.len() {
                    return Ok(false);
                }
                for (p, x) in ps.iter().zip(v) {
                    if !self.mos(p, x, bog)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            Some(k) => {
                let s = ps.len() - k - 1;
                if v.len() < k + s {
                    return Ok(false);
                }
                for (p, x) in ps[..k].iter().zip(&v[..k]) {
                    if !self.mos(p, x, bog)? {
                        return Ok(false);
                    }
                }
                for (p, x) in ps[k + 1..].iter().zip(&v[v.len() - s..]) {
                    if !self.mos(p, x, bog)? {
                        return Ok(false);
                    }
                }
                if let Naqsh::Bogla(nom, o, _) = &ps[k] {
                    bog.push((nom.clone(), vektor(v[k..v.len() - s].to_vec()), *o));
                }
                Ok(true)
            }
        }
    }

    pub fn joriy_ozi(&self) -> Option<Rc<str>> {
        self.ozi_tur.last().cloned().flatten()
    }

    // ---------- ifodalar ----------
    /// Qiymatni ko'chirish/nusxa semantikasi bilan hisoblaydi.
    pub fn qiymat(&mut self, e: &Ifoda, m: &Rc<Muhit>) -> R<Q> {
        let v = self.ifoda(e, m)?;
        let joy_yoki_blok = matches!(
            e.k,
            I::Nom(_)
                | I::Maydon(..)
                | I::Indeks(..)
                | I::Deref(_)
                | I::Blok(_)
                | I::Agar(..)
                | I::AgarDeylik(..)
                | I::Moslash(..)
        );
        if joy_yoki_blok && !matches!(v, Q::Ref(_)) {
            Ok(sayoz(&v))
        } else {
            Ok(v)
        }
    }

    pub fn shart(&mut self, e: &Ifoda, m: &Rc<Muhit>) -> R<bool> {
        match d(&self.ifoda(e, m)?) {
            Q::Bool(b) => Ok(b),
            q => {
                self.qator = e.q;
                self.xato(format!(
                    "shart `rost` yoki `yolgon` bo'lishi kerak, lekin {} berildi",
                    q.tur_nomi()
                ))
            }
        }
    }

    pub fn ifoda(&mut self, e: &Ifoda, m: &Rc<Muhit>) -> R<Q> {
        self.qator = e.q;
        match &e.k {
            I::Lit(l) => Ok(lit(l)),
            I::Nom(n) => match m.top(n) {
                Some((h, _)) => Ok(h.borrow().clone()),
                None => self.global(n),
            },
            I::Yol(y) => self.yol_qiymat(y),
            I::Unar(op, x) => {
                let v = d(&self.ifoda(x, m)?);
                self.qator = e.q;
                match (*op, v) {
                    ("-", Q::Int(n)) => n
                        .checked_neg()
                        .map(Q::Int)
                        .ok_or(())
                        .or_else(|_| self.xato("son toshib ketdi")),
                    ("-", Q::Float(f)) => Ok(Q::Float(-f)),
                    ("!", Q::Bool(b)) => Ok(Q::Bool(!b)),
                    ("!", Q::Int(n)) => Ok(Q::Int(!n)),
                    ("-", v @ (Q::Struct(_) | Q::Enum(_))) => match self.metod_top(&v, "neg") {
                        Some((f, t)) => self.funksiya_chaqir(&f, Some(v), vec![], Some(t)),
                        None => self.xato(format!("`{}` uchun `-` amali (Neg) amalga oshirilmagan", v.tur_nomi())),
                    },
                    (op, v) => self.xato(format!("`{op}` amalini {} uchun bajarib bo'lmaydi", v.tur_nomi())),
                }
            }
            I::Binar(op, a, b) => {
                if *op == "&&" || *op == "||" {
                    let a = self.shart(a, m)?;
                    if (*op == "&&" && !a) || (*op == "||" && a) {
                        return Ok(Q::Bool(a));
                    }
                    return Ok(Q::Bool(self.shart(b, m)?));
                }
                let a = self.ifoda(a, m)?;
                let b = self.ifoda(b, m)?;
                self.qator = e.q;
                if let Some(r) = self.operator_yuklama(op, &a, &b)? {
                    return Ok(r);
                }
                self.amal(op, &a, &b)
            }
            I::Tayinla(op, chap, ong) => {
                let v = self.qiymat(ong, m)?;
                let joy = self.joy(chap, m)?;
                self.qator = e.q;
                let yangi = match op {
                    Some(op) => {
                        let eski = joy.ol();
                        match self.operator_yuklama(op, &eski, &v)? {
                            Some(r) => r,
                            None => self.amal(op, &eski, &v)?,
                        }
                    }
                    None => v,
                };
                joy.qoy(yangi);
                Ok(Q::Unit)
            }
            I::Chaqir(f, args) => {
                let fq = self.ifoda(f, m)?;
                let mut av = Vec::with_capacity(args.len());
                for a in args {
                    av.push(self.qiymat(a, m)?);
                }
                self.qator = e.q;
                self.chaqir(&fq, av)
            }
            I::Metod(o, nom, turbo, args) => {
                let ob = self.ifoda(o, m)?;
                if (nom == "take" || nom == "replace") && matches!(d(&ob), Q::Enum(ref x) if x.tur.as_ref() == "Option")
                {
                    let j = self.joy(o, m)?;
                    let eski = j.ol();
                    let yangi = if nom == "take" {
                        yoq()
                    } else {
                        bor(self.qiymat(&args[0], m)?)
                    };
                    j.qoy(yangi);
                    return Ok(eski);
                }
                let mut av = Vec::with_capacity(args.len());
                for a in args {
                    av.push(self.qiymat(a, m)?);
                }
                self.qator = e.q;
                self.metod(ob, nom, turbo.as_deref(), av)
            }
            I::Maydon(o, f) => {
                let v = d(&self.ifoda(o, m)?);
                self.qator = e.q;
                self.maydon(&v, f)
            }
            I::Indeks(o, i) => {
                let v = d(&self.ifoda(o, m)?);
                let i = d(&self.ifoda(i, m)?);
                self.qator = e.q;
                self.indeks(&v, &i)
            }
            I::TuzilmaLit(yol, maydonlar, asos) => self.tuzilma_lit(yol, maydonlar, asos.as_deref(), m),
            I::Blok(b) => self.blok(b, m),
            I::Agar(sh, b, aks) => {
                if self.shart(sh, m)? {
                    self.blok(b, m)
                } else if let Some(a) = aks {
                    self.ifoda(a, m)
                } else {
                    Ok(Q::Unit)
                }
            }
            I::AgarDeylik(n, x, b, aks) => {
                let v = self.ifoda(x, m)?;
                let mut bog = Vec::new();
                if self.mos(n, &v, &mut bog)? {
                    let ich = Muhit::yangi(Some(m.clone()));
                    for (k, q, o) in bog {
                        ich.qosh(k, q, o);
                    }
                    self.blok_ichida(b, &ich)
                } else if let Some(a) = aks {
                    self.ifoda(a, m)
                } else {
                    Ok(Q::Unit)
                }
            }
            I::Toki(y, sh, b) => {
                while self.shart(sh, m)? {
                    match self.blok(b, m) {
                        Ok(_) => {}
                        Err(Oqim::Toxta(l, _)) if meniki(&l, y) => break,
                        Err(Oqim::Davom(l)) if meniki(&l, y) => continue,
                        Err(e) => return Err(e),
                    }
                }
                Ok(Q::Unit)
            }
            I::TokiDeylik(y, n, x, b) => {
                loop {
                    let v = self.ifoda(x, m)?;
                    let mut bog = Vec::new();
                    if !self.mos(n, &v, &mut bog)? {
                        break;
                    }
                    let ich = Muhit::yangi(Some(m.clone()));
                    for (k, q, o) in bog {
                        ich.qosh(k, q, o);
                    }
                    match self.blok_ichida(b, &ich) {
                        Ok(_) => {}
                        Err(Oqim::Toxta(l, _)) if meniki(&l, y) => break,
                        Err(Oqim::Davom(l)) if meniki(&l, y) => continue,
                        Err(e) => return Err(e),
                    }
                }
                Ok(Q::Unit)
            }
            I::Tsikl(y, b) => loop {
                match self.blok(b, m) {
                    Ok(_) => {}
                    Err(Oqim::Toxta(l, v)) if meniki(&l, y) => return Ok(v),
                    Err(Oqim::Davom(l)) if meniki(&l, y) => continue,
                    Err(e) => return Err(e),
                }
            },
            I::Har(y, n, x, b) => {
                let t = self.takror_manba(x, m)?;
                let qadam = |s: &mut Self, v: Q| -> R<bool> {
                    let ich = Muhit::yangi(Some(m.clone()));
                    s.bogla(n, v, &ich)?;
                    match s.blok_ichida(b, &ich) {
                        Ok(_) => Ok(true),
                        Err(Oqim::Toxta(l, _)) if meniki(&l, y) => Ok(false),
                        Err(Oqim::Davom(l)) if meniki(&l, y) => Ok(true),
                        Err(e) => Err(e),
                    }
                };
                match t {
                    Takror::Oraliq(a, b) => {
                        let mut i = a;
                        while b.is_none_or(|b| i < b) {
                            if !qadam(self, Q::Int(i))? {
                                break;
                            }
                            i += 1;
                        }
                    }
                    Takror::Royxat(v) => {
                        for x in v {
                            if !qadam(self, x)? {
                                break;
                            }
                        }
                    }
                }
                Ok(Q::Unit)
            }
            I::Toxta(y, v) => {
                let v = match v {
                    Some(v) => self.qiymat(v, m)?,
                    None => Q::Unit,
                };
                Err(Oqim::Toxta(y.clone(), v))
            }
            I::Davom(y) => Err(Oqim::Davom(y.clone())),
            I::Qaytar(v) => {
                let v = match v {
                    Some(v) => self.ifoda(v, m)?,
                    None => Q::Unit,
                };
                Err(Oqim::Qaytar(v))
            }
            I::Moslash(x, shoxlar) => {
                let v = self.ifoda(x, m)?;
                for sh in shoxlar {
                    let mut bog = Vec::new();
                    if self.mos(&sh.naqsh, &v, &mut bog)? {
                        let ich = Muhit::yangi(Some(m.clone()));
                        for (k, q, o) in bog {
                            ich.qosh(k, q, o);
                        }
                        if let Some(g) = &sh.shart {
                            if !self.shart(g, &ich)? {
                                continue;
                            }
                        }
                        return self.ifoda(&sh.tana, &ich);
                    }
                }
                self.qator = e.q;
                let mut s = String::new();
                sof_korsat(&v, true, false, 0, &mut s);
                self.vahima(format!("`moslash`: {s} qiymatiga hech bir shox mos kelmadi"))
            }
            I::Yopilma(p, t) => Ok(Q::Closure(Rc::new(Yopilma {
                param: p.clone(),
                tana: t.clone(),
                muhit: m.clone(),
                ozi_tur: self.joriy_ozi(),
            }))),
            I::Makro(n, args) => self.makro(n, args, m),
            I::VektorTakror(x, n) => {
                let x = self.qiymat(x, m)?;
                let n = self.ifoda(n, m)?;
                let n = self.butun(&n)?;
                if n < 0 {
                    return self.xato("vektor uzunligi manfiy bo'lishi mumkin emas");
                }
                Ok(vektor((0..n).map(|_| chuqur(&x)).collect()))
            }
            I::Oraliq(a, b, ichiga) => {
                let a = match a {
                    Some(a) => {
                        let a = self.ifoda(a, m)?;
                        self.butun(&a)?
                    }
                    None => 0,
                };
                let b = match b {
                    Some(b) => {
                        let b = self.ifoda(b, m)?;
                        Some(self.butun(&b)? + if *ichiga { 1 } else { 0 })
                    }
                    None => None,
                };
                Ok(Q::Range(a, b))
            }
            I::Kortej(v) => {
                let mut r = Vec::new();
                for x in v {
                    r.push(self.qiymat(x, m)?);
                }
                Ok(kortej(r))
            }
            I::Massiv(v) => {
                let mut r = Vec::new();
                for x in v {
                    r.push(self.qiymat(x, m)?);
                }
                Ok(vektor(r))
            }
            I::Havola(ozgar, x) => {
                if *ozgar {
                    match &x.k {
                        I::Nom(n) => {
                            if let Some((h, o)) = m.top(n) {
                                if !o {
                                    return self.xato(format!("`{n}` o'zgarmas, undan `&ozgar` havola olib bo'lmaydi. `deylik ozgar {n}` deb e'lon qiling"));
                                }
                                return Ok(Q::Ref(Joy::Hujayra(h)));
                            }
                            self.ifoda(x, m)
                        }
                        I::Maydon(..) | I::Indeks(..) => Ok(Q::Ref(self.joy(x, m)?)),
                        _ => self.ifoda(x, m),
                    }
                } else {
                    self.ifoda(x, m)
                }
            }
            I::Deref(x) => Ok(d(&self.ifoda(x, m)?)),
            I::Sorov(x) => {
                let v = d(&self.ifoda(x, m)?);
                match &v {
                    Q::Enum(en) if en.tur.as_ref() == "Option" => match en.variant.as_ref() {
                        "Some" => Ok(enum_ichi(en).pop().unwrap()),
                        _ => Err(Oqim::Qaytar(yoq())),
                    },
                    Q::Enum(en) if en.tur.as_ref() == "Result" => match en.variant.as_ref() {
                        "Ok" => Ok(enum_ichi(en).pop().unwrap()),
                        _ => Err(Oqim::Qaytar(v.clone())),
                    },
                    q => self.xato(format!(
                        "`?` faqat Ixtiyoriy yoki Natija uchun ishlaydi, {} uchun emas",
                        q.tur_nomi()
                    )),
                }
            }
            I::Sifatida(x, t) => {
                let v = d(&self.ifoda(x, m)?);
                self.sifatida(v, t)
            }
        }
    }

    fn metod_top(&self, v: &Q, nom: &str) -> Option<(Rc<Funksiya>, Rc<str>)> {
        let tur = match v {
            Q::Struct(o) => o.borrow().tur.clone(),
            Q::Enum(e) => e.tur.clone(),
            _ => return None,
        };
        self.metodlar.get(tur.as_ref())?.get(nom).map(|f| (f.clone(), tur))
    }

    /// Foydalanuvchi turlari uchun `+ - * / %` (Add, Sub, ... xislatlari).
    fn operator_yuklama(&mut self, op: &str, a: &Q, b: &Q) -> R<Option<Q>> {
        let a = d(a);
        if !matches!(a, Q::Struct(_) | Q::Enum(_)) {
            return Ok(None);
        }
        let nom = match op {
            "+" => "add",
            "-" => "sub",
            "*" => "mul",
            "/" => "div",
            "%" => "rem",
            _ => return Ok(None),
        };
        match self.metod_top(&a, nom) {
            Some((f, t)) => Ok(Some(self.funksiya_chaqir(&f, Some(sayoz(&a)), vec![d(b)], Some(t))?)),
            None => self.xato(format!(
                "`{}` turi uchun `{op}` amali amalga oshirilmagan",
                a.tur_nomi()
            )),
        }
    }

    pub fn butun(&self, q: &Q) -> R<i64> {
        match d(q) {
            Q::Int(n) => Ok(n),
            Q::Standart => Ok(0),
            q => self.xato(format!("butun son kutilgan edi, {} berildi", q.tur_nomi())),
        }
    }

    pub fn global(&mut self, n: &str) -> R<Q> {
        if let Some(f) = self.funksiyalar.get(n) {
            return Ok(Q::Func(f.clone(), None));
        }
        if let Some(q) = self.doimiylar.get(n) {
            return Ok(q.clone());
        }
        if let Some((t, e)) = self.doimiy_ifoda.get(n).cloned() {
            let saqla = self.qator;
            let v = self.qiymat(&e, &Muhit::yangi(None))?;
            let v = self.kutilgan(v, &t);
            self.qator = saqla;
            self.doimiylar.insert(n.to_string(), v.clone());
            return Ok(v);
        }
        if let Some(t) = self.tuzilmalar.get(n) {
            return Ok(if t.kortej && !t.maydonlar.is_empty() {
                Q::Konstruktor(n.into(), "".into())
            } else {
                Q::Struct(hj(Obyekt {
                    tur: n.into(),
                    maydonlar: vec![],
                    kortej: t.kortej,
                }))
            });
        }
        match n {
            "None" => return Ok(yoq()),
            "Some" | "Ok" | "Err" => return Ok(Q::Ichki(n.into())),
            "Self" => {
                if let Some(t) = self.joriy_ozi() {
                    return self.global(&t.to_string());
                }
            }
            _ => {}
        }
        // `ishlat Tanlov::*` bilan kiritilgan variantlar
        for (t, vs) in &self.tanlovlar {
            if let Some((_, vt)) = vs.iter().find(|(v, _)| v == n) {
                return Ok(match vt {
                    VariantTur::Birlik => enum_q(t, n, vec![]),
                    _ => Q::Konstruktor(t.as_str().into(), n.into()),
                });
            }
        }
        self.xato(format!("`{}` topilmadi", uz(n)))
    }

    fn yol_qiymat(&mut self, y: &[String]) -> R<Q> {
        let mut y: Vec<String> = y.to_vec();
        if y[0] == "Self" {
            if let Some(t) = self.joriy_ozi() {
                y[0] = t.to_string();
            }
        }
        let n = y.len();
        let (a, b) = (y[n - 2].as_str(), y[n - 1].as_str());
        if let Some(vs) = self.tanlovlar.get(a) {
            if let Some((_, vt)) = vs.iter().find(|(v, _)| v == b) {
                return Ok(match vt {
                    VariantTur::Birlik => enum_q(a, b, vec![]),
                    _ => Q::Konstruktor(a.into(), b.into()),
                });
            }
        }
        if let Some(f) = self.metodlar.get(a).and_then(|t| t.get(b)) {
            return Ok(Q::Func(f.clone(), Some(a.into())));
        }
        if let Some(q) = ichki_doimiy(a, b) {
            return Ok(q);
        }
        if self.tanlovlar.contains_key(a) && b.chars().next().is_some_and(|c| c.is_uppercase()) {
            return self.xato(format!("`{a}` tanlovida `{b}` varianti yo'q"));
        }
        if self.tuzilmalar.contains_key(a) || self.tanlovlar.contains_key(a) {
            return self.xato(format!("`{a}` turida `{}` funksiyasi yo'q", uz(b)));
        }
        if self.funksiyalar.contains_key(b) || self.doimiy_ifoda.contains_key(b) || self.tuzilmalar.contains_key(b) {
            return self.global(b);
        }
        Ok(Q::Ichki(format!("{a}::{b}").into()))
    }

    fn tuzilma_lit(
        &mut self,
        yol: &[String],
        maydonlar: &[(String, Ifoda)],
        asos: Option<&Ifoda>,
        m: &Rc<Muhit>,
    ) -> R<Q> {
        let mut nom = yol.last().unwrap().clone();
        if nom == "Self" {
            if let Some(t) = self.joriy_ozi() {
                nom = t.to_string();
            }
        }
        // Tanlov::Variant { .. }
        if yol.len() >= 2 {
            let mut t = yol[yol.len() - 2].clone();
            if t == "Self" {
                if let Some(o) = self.joriy_ozi() {
                    t = o.to_string();
                }
            }
            if let Some(VariantTur::Nomli(nomlar)) = self
                .tanlovlar
                .get(&t)
                .and_then(|vs| vs.iter().find(|(v, _)| *v == nom))
                .map(|x| x.1.clone())
            {
                let mut data = Vec::new();
                for mn in &nomlar {
                    let Some((_, e)) = maydonlar.iter().find(|(k, _)| k == mn) else {
                        return self.xato(format!("`{nom}` variantida `{mn}` maydoni berilmagan"));
                    };
                    data.push((Rc::from(mn.as_str()), self.qiymat(e, m)?));
                }
                return Ok(Q::Enum(Rc::new(EnumQ {
                    tur: t.into(),
                    variant: nom.into(),
                    data: EnumData::Nomli(data),
                })));
            }
        }
        let Some(def) = self.tuzilmalar.get(&nom) else {
            return self.xato(format!("`{nom}` tuzilmasi topilmadi"));
        };
        let def_maydonlar = def.maydonlar.clone();
        let kortej = def.kortej;
        for (k, _) in maydonlar {
            if !def_maydonlar.iter().any(|(m, _)| m == k) {
                return self.xato(format!("`{nom}` tuzilmasida `{k}` maydoni yo'q"));
            }
        }
        let asos_q = match asos {
            Some(a) => Some(d(&self.qiymat(a, m)?)),
            None => None,
        };
        let mut r = Vec::new();
        for (mn, mt) in &def_maydonlar {
            let v = match maydonlar.iter().find(|(k, _)| k == mn) {
                Some((_, e)) => {
                    let v = self.qiymat(e, m)?;
                    self.kutilgan(v, mt)
                }
                None => match &asos_q {
                    Some(Q::Struct(o)) => {
                        let o = o.borrow();
                        o.maydonlar
                            .iter()
                            .find(|(k, _)| k.as_ref() == mn)
                            .map(|x| chuqur(&x.1))
                            .unwrap_or(Q::Unit)
                    }
                    _ => return self.xato(format!("`{nom}` tuzilmasida `{mn}` maydoni berilmagan")),
                },
            };
            r.push((Rc::from(mn.as_str()), v));
        }
        Ok(Q::Struct(hj(Obyekt {
            tur: nom.into(),
            maydonlar: r,
            kortej,
        })))
    }

    pub fn maydon(&mut self, v: &Q, f: &str) -> R<Q> {
        match v {
            Q::Struct(o) => {
                let o = o.borrow();
                match o.maydonlar.iter().find(|(k, _)| k.as_ref() == f) {
                    Some((_, q)) => Ok(q.clone()),
                    None => self.xato(format!("`{}` tuzilmasida `{f}` maydoni yo'q", o.tur)),
                }
            }
            Q::Tuple(t) => {
                let i: usize = f
                    .parse()
                    .map_err(|_| Oqim::Xato(Xato::yangi(self.qator, format!("kortejda `{f}` maydoni yo'q"))))?;
                match t.borrow().get(i) {
                    Some(q) => Ok(q.clone()),
                    None => self.xato(format!("kortejda {i}-element yo'q")),
                }
            }
            Q::Range(a, b) => match f {
                "start" => Ok(Q::Int(*a)),
                "end" => Ok(Q::Int(b.unwrap_or(i64::MAX))),
                _ => self.xato(format!("oraliqda `{f}` maydoni yo'q")),
            },
            q => self.xato(format!("{} turida `{f}` maydoni yo'q", q.tur_nomi())),
        }
    }

    pub fn indeks(&mut self, v: &Q, i: &Q) -> R<Q> {
        match (v, i) {
            (Q::Vec(x), Q::Int(i)) => {
                let x = x.borrow();
                if *i < 0 || *i as usize >= x.len() {
                    return self.vahima(format!("indeks chegaradan tashqarida: uzunlik {}, indeks {i}", x.len()));
                }
                Ok(x[*i as usize].clone())
            }
            (Q::Vec(x), Q::Range(a, b)) => {
                let x = x.borrow();
                let b = b.unwrap_or(x.len() as i64);
                if *a < 0 || b < *a || b as usize > x.len() {
                    return self.vahima(format!("bo'lak chegaradan tashqarida: {a}..{b}, uzunlik {}", x.len()));
                }
                Ok(vektor(x[*a as usize..b as usize].to_vec()))
            }
            (Q::Str(s), Q::Range(a, b)) => {
                let s = s.borrow();
                let b = b.unwrap_or(s.len() as i64);
                match s.get(*a as usize..b as usize) {
                    Some(t) if *a >= 0 => Ok(satr(t)),
                    _ => self.vahima(format!("satr bo'lagi noto'g'ri: {a}..{b} (uzunlik {} bayt)", s.len())),
                }
            }
            (Q::Map(x), k) => {
                let x = x.borrow();
                match x.top(k) {
                    Some(j) => Ok(x.juftlar[j].1.clone()),
                    None => self.vahima("lug'atda bunday kalit yo'q"),
                }
            }
            (Q::Str(_), Q::Int(_)) => self.xato("satrni raqam bilan indekslab bo'lmaydi. `.chars().nth(i)` ishlating"),
            (v, i) => self.xato(format!(
                "{} ni {} bilan indekslab bo'lmaydi",
                v.tur_nomi(),
                i.tur_nomi()
            )),
        }
    }

    /// Tayinlash uchun joy (lvalue).
    pub fn joy(&mut self, e: &Ifoda, m: &Rc<Muhit>) -> R<Joy> {
        match &e.k {
            I::Nom(n) => match m.top(n) {
                Some((h, o)) => {
                    if !o {
                        if let Q::Ref(j) = &*h.borrow() {
                            return Ok(j.clone());
                        }
                        return self.xato(format!(
                            "`{n}` o'zgarmas. O'zgartirish uchun `deylik ozgar {n}` deb e'lon qiling"
                        ));
                    }
                    Ok(Joy::Hujayra(h))
                }
                None => self.xato(format!("`{}` topilmadi", uz(n))),
            },
            I::Deref(x) => {
                let v = self.ifoda(x, m)?;
                match v {
                    Q::Ref(j) => {
                        let mut j = j;
                        while let Q::Ref(ich) = j.ol() {
                            j = ich;
                        }
                        Ok(j)
                    }
                    _ => self.joy(x, m),
                }
            }
            I::Maydon(o, f) => {
                let v = d(&self.ifoda(o, m)?);
                self.qator = e.q;
                match &v {
                    Q::Struct(ob) => {
                        let i = ob.borrow().maydonlar.iter().position(|(k, _)| k.as_ref() == f);
                        match i {
                            Some(i) => Ok(Joy::Maydon(ob.clone(), i)),
                            None => self.xato(format!("`{}` tuzilmasida `{f}` maydoni yo'q", ob.borrow().tur)),
                        }
                    }
                    Q::Tuple(t) => match f.parse::<usize>() {
                        Ok(i) if i < t.borrow().len() => Ok(Joy::Element(t.clone(), i)),
                        _ => self.xato(format!("kortejda `{f}` maydoni yo'q")),
                    },
                    q => self.xato(format!("{} turida `{f}` maydoni yo'q", q.tur_nomi())),
                }
            }
            I::Indeks(o, i) => {
                let v = d(&self.ifoda(o, m)?);
                let i = d(&self.ifoda(i, m)?);
                self.qator = e.q;
                match (&v, &i) {
                    (Q::Vec(x), Q::Int(n)) => {
                        let len = x.borrow().len();
                        if *n < 0 || *n as usize >= len {
                            return self.vahima(format!("indeks chegaradan tashqarida: uzunlik {len}, indeks {n}"));
                        }
                        Ok(Joy::Element(x.clone(), *n as usize))
                    }
                    (Q::Map(x), k) => match x.borrow().top(k) {
                        Some(j) => Ok(Joy::Qiymat(x.clone(), j)),
                        None => self.vahima("lug'atda bunday kalit yo'q"),
                    },
                    _ => self.xato(format!("{} ga indeks orqali yozib bo'lmaydi", v.tur_nomi())),
                }
            }
            I::Metod(..) | I::Chaqir(..) => match self.ifoda(e, m)? {
                Q::Ref(j) => Ok(j),
                _ => self.xato("bu ifodaga qiymat yozib bo'lmaydi"),
            },
            _ => self.xato("bu ifodaga qiymat yozib bo'lmaydi"),
        }
    }

    fn takror_manba(&mut self, x: &Ifoda, m: &Rc<Muhit>) -> R<Takror> {
        if let I::Havola(true, ich) = &x.k {
            let v = d(&self.ifoda(ich, m)?);
            return Ok(Takror::Royxat(match &v {
                Q::Vec(r) => (0..r.borrow().len())
                    .map(|i| Q::Ref(Joy::Element(r.clone(), i)))
                    .collect(),
                Q::Map(r) => {
                    let keys: Vec<Q> = r.borrow().juftlar.iter().map(|x| x.0.clone()).collect();
                    keys.into_iter()
                        .enumerate()
                        .map(|(i, k)| kortej(vec![k, Q::Ref(Joy::Qiymat(r.clone(), i))]))
                        .collect()
                }
                _ => self.royxat(&v)?,
            }));
        }
        let v = d(&self.ifoda(x, m)?);
        self.qator = x.q;
        match v {
            Q::Range(a, b) => Ok(Takror::Oraliq(a, b)),
            Q::Str(_) => self.xato("satrni to'g'ridan-to'g'ri aylanib bo'lmaydi. `.chars()` ishlating"),
            v => Ok(Takror::Royxat(self.royxat(&v)?)),
        }
    }

    /// Takrorlanadigan qiymatni ro'yxatga aylantiradi.
    pub fn royxat(&self, v: &Q) -> R<Vec<Q>> {
        match d(v) {
            Q::Vec(x) => Ok(x.borrow().clone()),
            Q::Range(a, Some(b)) => {
                if b - a > 100_000_000 {
                    return self.xato("oraliq juda katta");
                }
                Ok((a..b).map(Q::Int).collect())
            }
            Q::Range(_, None) => self.xato("cheksiz oraliqni ro'yxatga aylantirib bo'lmaydi (`.take(n)` ishlating)"),
            Q::Map(x) => Ok(x
                .borrow()
                .juftlar
                .iter()
                .map(|(k, v)| kortej(vec![k.clone(), v.clone()]))
                .collect()),
            Q::Set(x) => Ok(x.borrow().juftlar.iter().map(|(k, _)| k.clone()).collect()),
            Q::Str(s) => Ok(s.borrow().chars().map(Q::Char).collect()),
            Q::Enum(e) if e.tur.as_ref() == "Option" => Ok(enum_ichi(&e)),
            Q::Enum(e) if e.tur.as_ref() == "Result" => Ok(if e.variant.as_ref() == "Ok" {
                enum_ichi(&e)
            } else {
                vec![]
            }),
            q => self.xato(format!("{} turini aylanib bo'lmaydi", q.tur_nomi())),
        }
    }

    // ---------- amallar ----------
    pub fn amal(&self, op: &str, a: &Q, b: &Q) -> R<Q> {
        let (mut a, mut b) = (d(a), d(b));
        if matches!(a, Q::Standart) {
            a = nol(&b);
        }
        if matches!(b, Q::Standart) {
            b = nol(&a);
        }
        let toshdi = || self.vahima::<Q>("son toshib ketdi (overflow)");
        match op {
            "==" => return Ok(Q::Bool(teng(&a, &b))),
            "!=" => return Ok(Q::Bool(!teng(&a, &b))),
            "<" | ">" | "<=" | ">=" => {
                let Some(o) = solishtir(&a, &b) else {
                    return self.xato(format!("{} va {} ni solishtirib bo'lmaydi", a.tur_nomi(), b.tur_nomi()));
                };
                return Ok(Q::Bool(match op {
                    "<" => o.is_lt(),
                    ">" => o.is_gt(),
                    "<=" => o.is_le(),
                    _ => o.is_ge(),
                }));
            }
            _ => {}
        }
        match (&a, &b) {
            (Q::Int(x), Q::Int(y)) => {
                let (x, y) = (*x, *y);
                let r = match op {
                    "+" => x.checked_add(y),
                    "-" => x.checked_sub(y),
                    "*" => x.checked_mul(y),
                    "/" | "%" => {
                        if y == 0 {
                            return self.vahima("nolga bo'lish");
                        }
                        if op == "/" {
                            x.checked_div(y)
                        } else {
                            x.checked_rem(y)
                        }
                    }
                    "&" => Some(x & y),
                    "|" => Some(x | y),
                    "^" => Some(x ^ y),
                    "<<" => x.checked_shl(y as u32),
                    ">>" => x.checked_shr(y as u32),
                    _ => return self.xato(format!("`{op}` amali butun sonlar uchun yo'q")),
                };
                match r {
                    Some(r) => Ok(Q::Int(r)),
                    None => toshdi(),
                }
            }
            (Q::Float(_), Q::Float(_)) | (Q::Int(_), Q::Float(_)) | (Q::Float(_), Q::Int(_)) => {
                let x = kasr(&a);
                let y = kasr(&b);
                Ok(Q::Float(match op {
                    "+" => x + y,
                    "-" => x - y,
                    "*" => x * y,
                    "/" => x / y,
                    "%" => x % y,
                    _ => return self.xato(format!("`{op}` amali kasr sonlar uchun yo'q")),
                }))
            }
            (Q::Str(x), Q::Str(y)) if op == "+" => Ok(satr(format!("{}{}", x.borrow(), y.borrow()))),
            (Q::Str(x), Q::Char(c)) if op == "+" => Ok(satr(format!("{}{c}", x.borrow()))),
            (Q::Bool(x), Q::Bool(y)) => Ok(Q::Bool(match op {
                "&" => *x & *y,
                "|" => *x | *y,
                "^" => *x ^ *y,
                _ => return self.xato(format!("`{op}` amali mantiqiy qiymatlar uchun yo'q")),
            })),
            (Q::Set(x), Q::Set(y)) if matches!(op, "&" | "|" | "-") => {
                let (x, y) = (x.borrow(), y.borrow());
                let mut r = Xarita::yangi(x.tartibli);
                for (k, _) in &x.juftlar {
                    let bor = y.top(k).is_some();
                    if op == "|" || (op == "&" && bor) || (op == "-" && !bor) {
                        r.qosh(k.clone(), Q::Unit);
                    }
                }
                if op == "|" {
                    for (k, _) in &y.juftlar {
                        r.qosh(k.clone(), Q::Unit);
                    }
                }
                Ok(Q::Set(hj(r)))
            }
            _ => self.xato(format!(
                "`{op}` amalini {} va {} uchun bajarib bo'lmaydi",
                a.tur_nomi(),
                b.tur_nomi()
            )),
        }
    }

    fn sifatida(&self, v: Q, t: &str) -> R<Q> {
        let t = t.trim();
        let n = match &v {
            Q::Int(n) => Some(*n),
            Q::Float(f) => Some(*f as i64),
            Q::Char(c) => Some(*c as i64),
            Q::Bool(b) => Some(*b as i64),
            _ => None,
        };
        match t {
            "i8" | "i16" | "i32" | "i64" | "i128" | "isize" | "u8" | "u16" | "u32" | "u64" | "u128" | "usize" => {
                let Some(n) = n else {
                    return self.xato(format!("{} ni `{t}` ga aylantirib bo'lmaydi", v.tur_nomi()));
                };
                Ok(Q::Int(match t {
                    "i8" => n as i8 as i64,
                    "i16" => n as i16 as i64,
                    "i32" => n as i32 as i64,
                    "u8" => n as u8 as i64,
                    "u16" => n as u16 as i64,
                    "u32" => n as u32 as i64,
                    "u64" | "usize" | "u128" => {
                        if let Q::Float(f) = v {
                            if f < 0.0 {
                                0
                            } else {
                                n
                            }
                        } else {
                            n
                        }
                    }
                    _ => n,
                }))
            }
            "f64" | "f32" => match v {
                Q::Int(n) => Ok(Q::Float(if t == "f32" { n as f32 as f64 } else { n as f64 })),
                Q::Float(f) => Ok(Q::Float(if t == "f32" { f as f32 as f64 } else { f })),
                _ => self.xato(format!("{} ni `{t}` ga aylantirib bo'lmaydi", v.tur_nomi())),
            },
            "char" => match v {
                Q::Int(n) if (0..=255).contains(&n) => Ok(Q::Char(n as u8 as char)),
                Q::Char(_) => Ok(v),
                _ => self.xato("faqat u8 ni `char` ga aylantirish mumkin"),
            },
            _ => Ok(v),
        }
    }

    /// E'lon qilingan tur bo'yicha qiymatni moslashtiradi (masalan, `yig()` natijasi).
    pub fn kutilgan(&self, v: Q, tur: &str) -> Q {
        let t = tur.trim_start_matches('&').trim_start_matches("mut");
        let asos = asosiy_nom(t);
        let ichki_tur = t.find('<').map(|i| &t[i + 1..t.len().saturating_sub(1)]).unwrap_or("");
        match (asos.as_str(), &v) {
            ("f64" | "f32", Q::Int(n)) => Q::Float(*n as f64),
            ("String" | "str", Q::Vec(x)) => {
                let x = x.borrow();
                let mut s = String::new();
                for q in x.iter() {
                    match d(q) {
                        Q::Char(c) => s.push(c),
                        Q::Str(t) => s.push_str(&t.borrow()),
                        _ => return v.clone(),
                    }
                }
                satr(s)
            }
            ("Vec" | "VecDeque", Q::Str(s)) => vektor(s.borrow().chars().map(Q::Char).collect()),
            ("Vec" | "VecDeque", Q::Vec(x)) if ichki_tur.starts_with("f64") || ichki_tur.starts_with("f32") => vektor(
                x.borrow()
                    .iter()
                    .map(|q| {
                        if let Q::Int(n) = q {
                            Q::Float(*n as f64)
                        } else {
                            q.clone()
                        }
                    })
                    .collect(),
            ),
            ("Vec" | "VecDeque", Q::Set(x)) => vektor(x.borrow().juftlar.iter().map(|x| x.0.clone()).collect()),
            ("Vec" | "VecDeque", Q::Map(x)) => vektor(
                x.borrow()
                    .juftlar
                    .iter()
                    .map(|(k, v)| kortej(vec![k.clone(), v.clone()]))
                    .collect(),
            ),
            ("HashMap" | "BTreeMap", Q::Vec(x)) => {
                let mut r = Xarita::yangi(asos == "BTreeMap");
                for q in x.borrow().iter() {
                    if let Q::Tuple(t) = d(q) {
                        let t = t.borrow();
                        if t.len() == 2 {
                            r.qosh(t[0].clone(), t[1].clone());
                            continue;
                        }
                    }
                    return v.clone();
                }
                Q::Map(hj(r))
            }
            ("HashSet" | "BTreeSet", Q::Vec(x)) => {
                let mut r = Xarita::yangi(asos == "BTreeSet");
                for q in x.borrow().iter() {
                    r.qosh(q.clone(), Q::Unit);
                }
                Q::Set(hj(r))
            }
            ("BTreeMap", Q::Map(x)) if !x.borrow().tartibli => {
                let mut r = Xarita::yangi(true);
                for (k, v) in &x.borrow().juftlar {
                    r.qosh(k.clone(), v.clone());
                }
                Q::Map(hj(r))
            }
            ("Result" | "Option", Q::Vec(x)) => {
                let x = x.borrow();
                if !x.iter().all(|q| matches!(d(q), Q::Enum(e) if e.tur.as_ref() == asos)) {
                    return v.clone();
                }
                let ich = ichki_tur.split(',').next().unwrap_or("");
                let mut r = Vec::new();
                for q in x.iter() {
                    if let Q::Enum(e) = d(q) {
                        if matches!(e.variant.as_ref(), "Err" | "None") {
                            return q.clone();
                        }
                        r.push(enum_ichi(&e).pop().unwrap());
                    }
                }
                let ichi = self.kutilgan(vektor(r), ich);
                if asos == "Result" {
                    yaxshi(ichi)
                } else {
                    bor(ichi)
                }
            }
            ("Option", Q::Enum(e)) if e.variant.as_ref() == "Some" && (ichki_tur == "f64" || ichki_tur == "f32") => {
                bor(self.kutilgan(enum_ichi(e).pop().unwrap(), ichki_tur))
            }
            _ => v,
        }
    }
}

pub enum Takror {
    Oraliq(i64, Option<i64>),
    Royxat(Vec<Q>),
}

fn meniki(l: &Option<String>, y: &Option<String>) -> bool {
    l.is_none() || l == y
}

pub fn lit(l: &Lit) -> Q {
    match l {
        Lit::Unit => Q::Unit,
        Lit::Bool(b) => Q::Bool(*b),
        Lit::Butun(n) => Q::Int(*n),
        Lit::Kasr(f) => Q::Float(*f),
        Lit::Belgi(c) => Q::Char(*c),
        Lit::Satr(s) => satr(s.to_string()),
    }
}

pub fn kasr(q: &Q) -> f64 {
    match q {
        Q::Int(n) => *n as f64,
        Q::Float(f) => *f,
        _ => 0.0,
    }
}

fn nol(q: &Q) -> Q {
    match q {
        Q::Float(_) => Q::Float(0.0),
        Q::Str(_) => satr(""),
        _ => Q::Int(0),
    }
}

fn naqsh_nomlari(n: &Naqsh, v: &mut Vec<String>) {
    match n {
        Naqsh::Bogla(x, _, ich) => {
            v.push(x.clone());
            if let Some(i) = ich {
                naqsh_nomlari(i, v);
            }
        }
        Naqsh::Kortej(ps) | Naqsh::Bolak(ps) | Naqsh::Yoki(ps) => ps.iter().for_each(|p| naqsh_nomlari(p, v)),
        Naqsh::Variant(_, Some(ps)) => ps.iter().for_each(|p| naqsh_nomlari(p, v)),
        Naqsh::Tuzilma(_, ms) => ms.iter().for_each(|(_, p)| naqsh_nomlari(p, v)),
        Naqsh::Havola(p) => naqsh_nomlari(p, v),
        _ => {}
    }
}

fn ichki_doimiy(a: &str, b: &str) -> Option<Q> {
    Some(match (a, b) {
        ("i8", "MAX") => Q::Int(i8::MAX as i64),
        ("i8", "MIN") => Q::Int(i8::MIN as i64),
        ("i16", "MAX") => Q::Int(i16::MAX as i64),
        ("i16", "MIN") => Q::Int(i16::MIN as i64),
        ("i32", "MAX") => Q::Int(i32::MAX as i64),
        ("i32", "MIN") => Q::Int(i32::MIN as i64),
        ("i64" | "isize" | "u64" | "usize", "MAX") => Q::Int(i64::MAX),
        ("i64" | "isize", "MIN") => Q::Int(i64::MIN),
        ("u8", "MAX") => Q::Int(255),
        ("u16", "MAX") => Q::Int(u16::MAX as i64),
        ("u32", "MAX") => Q::Int(u32::MAX as i64),
        ("u8" | "u16" | "u32" | "u64" | "usize", "MIN") => Q::Int(0),
        ("f64" | "f32", "MAX") => Q::Float(f64::MAX),
        ("f64" | "f32", "MIN") => Q::Float(f64::MIN),
        ("f64" | "f32", "INFINITY") => Q::Float(f64::INFINITY),
        ("f64" | "f32", "NEG_INFINITY") => Q::Float(f64::NEG_INFINITY),
        ("f64" | "f32", "EPSILON") => Q::Float(f64::EPSILON),
        ("f64" | "f32", "NAN") => Q::Float(f64::NAN),
        ("consts", "PI") => Q::Float(std::f64::consts::PI),
        ("consts", "E") => Q::Float(std::f64::consts::E),
        ("consts", "TAU") => Q::Float(std::f64::consts::TAU),
        ("consts", "SQRT_2") => Q::Float(std::f64::consts::SQRT_2),
        ("consts", "LN_2") => Q::Float(std::f64::consts::LN_2),
        ("Ordering", "Less" | "Equal" | "Greater") => enum_q("Ordering", b, vec![]),
        ("Option", "None") => yoq(),
        ("Option", "Some") | ("Result", "Ok") | ("Result", "Err") => Q::Ichki(b.into()),
        ("char", "MAX") => Q::Char(char::MAX),
        _ => return None,
    })
}
