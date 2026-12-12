//! Parser: tokenlardan AST quradi.

use super::ast::*;
use super::lekser::{Token, T};
use super::{uz, Xato};
use std::rc::Rc;

pub struct Parser {
    t: Vec<Token>,
    i: usize,
    cheklov: bool, // shart ichida: `Nom {` tuzilma literali emas
}

type N<T> = Result<T, Xato>;

const KALITLAR: &[&str] = &[
    "fn", "let", "mut", "const", "static", "if", "else", "while", "for", "in", "loop", "break", "continue", "return",
    "match", "struct", "enum", "impl", "trait", "pub", "use", "mod", "true", "false", "as", "type", "where", "ref",
    "move", "async", "await", "unsafe", "extern", "dyn",
];

fn matn(t: &T) -> String {
    match t {
        T::Nom(s) => s.clone(),
        T::Butun(n) => n.to_string(),
        T::Kasr(f) => f.to_string(),
        T::Satr(s) => format!("{s:?}"),
        T::Belgi(c) => format!("{c:?}"),
        T::Yorliq(s) => format!("'{s}"),
        T::Belgisi(b) => b.to_string(),
        T::Oxir => "fayl oxiri".into(),
    }
}

impl Parser {
    pub fn yangi(t: Vec<Token>) -> Self {
        Parser {
            t,
            i: 0,
            cheklov: false,
        }
    }

    // ---------- yordamchilar ----------
    fn joriy(&self) -> &T {
        &self.t[self.i].t
    }
    fn keyingi(&self, k: usize) -> &T {
        &self.t[(self.i + k).min(self.t.len() - 1)].t
    }
    fn qator(&self) -> usize {
        self.t[self.i].qator
    }
    fn olg(&mut self) -> T {
        let t = self.t[self.i].t.clone();
        if self.i < self.t.len() - 1 {
            self.i += 1;
        }
        t
    }
    fn bu(&self, b: &str) -> bool {
        matches!(self.joriy(), T::Belgisi(x) if *x == b)
    }
    fn bu_k(&self, k: usize, b: &str) -> bool {
        matches!(self.keyingi(k), T::Belgisi(x) if *x == b)
    }
    fn kalit(&self, s: &str) -> bool {
        matches!(self.joriy(), T::Nom(x) if x == s)
    }
    fn ye(&mut self, b: &str) -> bool {
        if self.bu(b) {
            self.olg();
            true
        } else {
            false
        }
    }
    fn ye_k(&mut self, s: &str) -> bool {
        if self.kalit(s) {
            self.olg();
            true
        } else {
            false
        }
    }
    fn xato<X>(&self, xabar: impl Into<String>) -> N<X> {
        Err(Xato::yangi(self.qator(), xabar.into()))
    }
    fn kut(&mut self, b: &str) -> N<()> {
        if self.ye(b) {
            Ok(())
        } else {
            let topildi = uz(&matn(self.joriy()));
            let xabar = format!("`{b}` kutilgan edi, lekin `{topildi}` topildi");
            if b == ";" {
                return self.oldingi_qatorda(xabar);
            }
            self.xato(xabar)
        }
    }

    /// `;` yetishmasa, xato oldingi token qatorida ko'rsatiladi.
    fn oldingi_qatorda<X>(&self, xabar: String) -> N<X> {
        let q = if self.i > 0 {
            self.t[self.i - 1].qator
        } else {
            self.qator()
        };
        Err(Xato::yangi(q, xabar))
    }
    fn nom(&mut self) -> N<String> {
        match self.joriy().clone() {
            T::Nom(s) => {
                self.olg();
                Ok(s)
            }
            t => self.xato(format!("nom kutilgan edi, lekin `{}` topildi", uz(&matn(&t)))),
        }
    }

    /// Muvozanatli qavslarni o'tkazib, matnini qaytaradi.
    fn muvozanat(&mut self, och: &str, yop: &str) -> N<String> {
        let mut s = String::new();
        let mut d = 0;
        loop {
            if matches!(self.joriy(), T::Oxir) {
                return self.xato(format!("`{yop}` topilmadi"));
            }
            if self.bu(och) {
                d += 1;
            } else if self.bu(yop) {
                d -= 1;
            } else if och == "<" && self.bu(">>=") {
                d -= 2;
            }
            s.push_str(&matn(&self.olg()));
            if d <= 0 {
                return Ok(s);
            }
        }
    }

    fn atributlar(&mut self) -> N<()> {
        while self.bu("#") {
            self.olg();
            self.ye("!");
            self.muvozanat("[", "]")?;
        }
        Ok(())
    }

    /// Tur yozuvini o'tkazib yuboradi va matn sifatida qaytaradi.
    fn tur(&mut self) -> N<String> {
        let mut s = String::new();
        loop {
            if self.bu("&") || self.bu("&&") || self.bu("*") {
                s.push_str(&matn(&self.olg()));
                continue;
            }
            if let T::Yorliq(_) = self.joriy() {
                self.olg();
                continue;
            }
            if self.kalit("mut") || self.kalit("const") || self.kalit("dyn") || self.kalit("impl") {
                self.olg();
                continue;
            }
            break;
        }
        if self.bu("(") {
            s.push_str(&self.muvozanat("(", ")")?);
        } else if self.bu("[") {
            s.push_str(&self.muvozanat("[", "]")?);
        } else if self.bu("!") {
            self.olg();
            s.push('!');
        } else {
            let n = self.nom()?;
            s.push_str(&n);
            loop {
                if self.bu("::") && matches!(self.keyingi(1), T::Nom(_)) {
                    self.olg();
                    s.push_str("::");
                    s.push_str(&self.nom()?);
                } else if self.bu("<") {
                    s.push_str(&self.muvozanat("<", ">")?);
                } else if self.bu("::") && self.bu_k(1, "<") {
                    self.olg();
                } else {
                    break;
                }
            }
            if (s.ends_with("Fn") || s.ends_with("FnMut") || s.ends_with("FnOnce")) && self.bu("(") {
                s.push_str(&self.muvozanat("(", ")")?);
                if self.ye("->") {
                    s.push_str("->");
                    s.push_str(&self.tur()?);
                }
            }
        }
        while self.bu("+") {
            self.olg();
            if let T::Yorliq(_) = self.joriy() {
                self.olg();
            } else {
                self.tur()?;
            }
        }
        Ok(s)
    }

    fn generiklar(&mut self) -> N<()> {
        if self.bu("<") {
            self.muvozanat("<", ">")?;
        }
        Ok(())
    }

    fn qayda(&mut self) -> N<()> {
        if self.ye_k("where") {
            while !self.bu("{") && !self.bu(";") && !matches!(self.joriy(), T::Oxir) {
                if self.bu("<") {
                    self.muvozanat("<", ">")?;
                } else {
                    self.olg();
                }
            }
        }
        Ok(())
    }

    // ---------- elementlar ----------
    pub fn dastur(&mut self) -> N<Vec<Element>> {
        let mut v = Vec::new();
        while !matches!(self.joriy(), T::Oxir) {
            v.push(self.element()?);
        }
        Ok(v)
    }

    fn element_boshi(&self) -> bool {
        match self.joriy() {
            T::Belgisi("#") => true,
            T::Nom(s) => match s.as_str() {
                "fn" | "struct" | "enum" | "impl" | "trait" | "use" | "mod" | "pub" | "static" | "extern" => true,
                "const" => !self.bu_k(1, "{"),
                "type" => matches!(self.keyingi(1), T::Nom(_)),
                _ => false,
            },
            _ => false,
        }
    }

    fn korinish(&mut self) -> N<()> {
        if self.ye_k("pub") && self.bu("(") {
            self.muvozanat("(", ")")?;
        }
        Ok(())
    }

    fn element(&mut self) -> N<Element> {
        self.atributlar()?;
        self.korinish()?;
        while self.kalit("async")
            || self.kalit("unsafe")
            || (self.kalit("const") && matches!(self.keyingi(1), T::Nom(s) if s == "fn"))
        {
            self.olg();
        }
        let k = match self.joriy() {
            T::Nom(s) => s.clone(),
            t => {
                let t = uz(&matn(t));
                return self.xato(format!(
                    "`{t}` bu yerda kutilmagan (funksiya, tuzilma va h.k. kutilgan)"
                ));
            }
        };
        match k.as_str() {
            "fn" => Ok(Element::Funksiya(Rc::new(self.funksiya()?))),
            "struct" => {
                self.olg();
                let nom = self.nom()?;
                self.generiklar()?;
                self.qayda()?;
                let mut maydonlar = Vec::new();
                let mut kortej = false;
                if self.ye("{") {
                    while !self.ye("}") {
                        self.atributlar()?;
                        self.korinish()?;
                        let m = self.nom()?;
                        self.kut(":")?;
                        let t = self.tur()?;
                        maydonlar.push((m, t));
                        if !self.ye(",") {
                            self.kut("}")?;
                            break;
                        }
                    }
                } else if self.ye("(") {
                    kortej = true;
                    let mut j = 0;
                    while !self.ye(")") {
                        self.atributlar()?;
                        self.korinish()?;
                        let t = self.tur()?;
                        maydonlar.push((j.to_string(), t));
                        j += 1;
                        if !self.ye(",") {
                            self.kut(")")?;
                            break;
                        }
                    }
                    self.qayda()?;
                    self.kut(";")?;
                } else {
                    self.kut(";")?;
                }
                Ok(Element::Tuzilma { nom, maydonlar, kortej })
            }
            "enum" => {
                self.olg();
                let nom = self.nom()?;
                self.generiklar()?;
                self.qayda()?;
                self.kut("{")?;
                let mut variantlar = Vec::new();
                while !self.ye("}") {
                    self.atributlar()?;
                    let v = self.nom()?;
                    let tur = if self.bu("(") {
                        let mut j = 0;
                        self.olg();
                        while !self.ye(")") {
                            self.tur()?;
                            j += 1;
                            if !self.ye(",") {
                                self.kut(")")?;
                                break;
                            }
                        }
                        VariantTur::Kortej(j)
                    } else if self.ye("{") {
                        let mut m = Vec::new();
                        while !self.ye("}") {
                            m.push(self.nom()?);
                            self.kut(":")?;
                            self.tur()?;
                            if !self.ye(",") {
                                self.kut("}")?;
                                break;
                            }
                        }
                        VariantTur::Nomli(m)
                    } else {
                        VariantTur::Birlik
                    };
                    if self.ye("=") {
                        self.ifoda()?;
                    }
                    variantlar.push((v, tur));
                    if !self.ye(",") {
                        self.kut("}")?;
                        break;
                    }
                }
                Ok(Element::Tanlov { nom, variantlar })
            }
            "impl" => {
                self.olg();
                self.generiklar()?;
                let birinchi = self.tur()?;
                let (xislat, tur) = if self.ye_k("for") {
                    (Some(asosiy_nom(&birinchi)), self.tur()?)
                } else {
                    (None, birinchi)
                };
                self.qayda()?;
                self.kut("{")?;
                let mut metodlar = Vec::new();
                while !self.ye("}") {
                    self.atributlar()?;
                    self.korinish()?;
                    if self.kalit("type") || self.kalit("const") {
                        while !self.ye(";") {
                            self.olg();
                        }
                        continue;
                    }
                    while self.kalit("async") || self.kalit("unsafe") {
                        self.olg();
                    }
                    metodlar.push(Rc::new(self.funksiya()?));
                }
                Ok(Element::Amalga {
                    tur: asosiy_nom(&tur),
                    xislat,
                    metodlar,
                })
            }
            "trait" => {
                self.olg();
                let nom = self.nom()?;
                while !self.bu("{") {
                    if self.bu("<") {
                        self.muvozanat("<", ">")?;
                    } else {
                        self.olg();
                    }
                }
                self.kut("{")?;
                let mut metodlar = Vec::new();
                while !self.ye("}") {
                    self.atributlar()?;
                    if self.kalit("type") || self.kalit("const") {
                        while !self.ye(";") {
                            self.olg();
                        }
                        continue;
                    }
                    metodlar.push(Rc::new(self.funksiya()?));
                }
                Ok(Element::Xislat { nom, metodlar })
            }
            "use" | "type" | "extern" => {
                while !self.ye(";") {
                    if matches!(self.joriy(), T::Oxir) {
                        return self.xato("`;` topilmadi");
                    }
                    self.olg();
                }
                Ok(Element::Hech)
            }
            "mod" => {
                self.olg();
                self.nom()?;
                if self.ye(";") {
                    return Ok(Element::Hech);
                }
                self.kut("{")?;
                let mut elementlar = Vec::new();
                while !self.ye("}") {
                    elementlar.push(self.element()?);
                }
                Ok(Element::Modul { elementlar })
            }
            "const" | "static" => {
                self.olg();
                self.ye_k("mut");
                let nom = self.nom()?;
                self.kut(":")?;
                let tur = self.tur()?;
                self.kut("=")?;
                let qiymat = self.ifoda()?;
                self.kut(";")?;
                Ok(Element::Doimiy { nom, tur, qiymat })
            }
            _ => self.xato(format!(
                "`{}` bu yerda kutilmagan (funksiya, tuzilma va h.k. kutilgan)",
                uz(&k)
            )),
        }
    }

    fn funksiya(&mut self) -> N<Funksiya> {
        let q = self.qator();
        if !self.ye_k("fn") {
            return self.xato("`funksiya` kutilgan edi");
        }
        let nom = self.nom()?;
        self.generiklar()?;
        self.kut("(")?;
        let mut param = Vec::new();
        let mut ozi = false;
        while !self.ye(")") {
            self.atributlar()?;
            // &self, &mut self, self, mut self, &'a self
            let saqla = self.i;
            self.ye("&");
            if let T::Yorliq(_) = self.joriy() {
                self.olg();
            }
            self.ye_k("mut");
            if self.ye_k("self") {
                ozi = true;
                if self.ye(":") {
                    self.tur()?;
                }
            } else {
                self.i = saqla;
                let n = self.naqsh_bir()?;
                self.kut(":")?;
                let t = self.tur()?;
                param.push((n, t));
            }
            if !self.ye(",") {
                self.kut(")")?;
                break;
            }
        }
        let qaytish = if self.ye("->") { Some(self.tur()?) } else { None };
        self.qayda()?;
        let tana = if self.ye(";") {
            None
        } else {
            Some(Rc::new(self.blok()?))
        };
        Ok(Funksiya {
            nom,
            q,
            param,
            ozi,
            qaytish,
            tana,
        })
    }

    // ---------- bloklar va gaplar ----------
    pub fn blok_ochiq(&mut self) -> N<Blok> {
        self.blok()
    }

    fn blok(&mut self) -> N<Blok> {
        self.kut("{")?;
        let saqla = self.cheklov;
        self.cheklov = false;
        let mut gaplar = Vec::new();
        let mut oxirgi = None;
        loop {
            if self.ye("}") {
                break;
            }
            if self.ye(";") {
                continue;
            }
            if matches!(self.joriy(), T::Oxir) {
                return self.xato("blok yopilmagan: `}` topilmadi");
            }
            if self.element_boshi() {
                gaplar.push(Gap::Element(self.element()?));
                continue;
            }
            if self.ye_k("let") {
                let n = self.naqsh()?;
                let t = if self.ye(":") { Some(self.tur()?) } else { None };
                let init = if self.ye("=") { Some(self.ifoda()?) } else { None };
                let aks = if self.ye_k("else") {
                    Some(Rc::new(self.blok()?))
                } else {
                    None
                };
                self.kut(";")?;
                gaplar.push(Gap::Deylik(n, t, init, aks));
                continue;
            }
            let blokli = self.blokli_boshi();
            let e = if blokli { self.blokli_ifoda()? } else { self.ifoda()? };
            let e = if blokli && (self.bu(".") || self.bu("?")) {
                // match ... {}.metod() — davom ettiramiz
                let e = self.postfiks_davom(e)?;
                self.binar_davom(e)?
            } else {
                e
            };
            if self.ye(";") {
                gaplar.push(Gap::Ifoda(e));
            } else if self.bu("}") {
                oxirgi = Some(e);
            } else if blokli {
                gaplar.push(Gap::Ifoda(e));
            } else {
                let t = uz(&matn(self.joriy()));
                return self.oldingi_qatorda(format!("`;` kutilgan edi, lekin `{t}` topildi"));
            }
        }
        self.cheklov = saqla;
        Ok(Blok { gaplar, oxirgi })
    }

    fn blokli_boshi(&self) -> bool {
        match self.joriy() {
            T::Belgisi("{") => true,
            T::Yorliq(_) => self.bu_k(1, ":"),
            T::Nom(s) => {
                matches!(s.as_str(), "if" | "match" | "while" | "loop" | "for") || (s == "unsafe" && self.bu_k(1, "{"))
            }
            _ => false,
        }
    }

    fn blokli_ifoda(&mut self) -> N<Ifoda> {
        self.asosiy()
    }

    // ---------- ifodalar ----------
    pub fn ifoda(&mut self) -> N<Ifoda> {
        let q = self.qator();
        let chap = self.oraliq()?;
        let op = match self.joriy() {
            T::Belgisi("=") => None,
            T::Belgisi(b @ ("+=" | "-=" | "*=" | "/=" | "%=" | "^=" | "&=" | "|=" | "<<=" | ">>=")) => {
                Some(&b[..b.len() - 1])
            }
            _ => return Ok(chap),
        };
        let op: Option<&'static str> = op.map(|o| match o {
            "+" => "+",
            "-" => "-",
            "*" => "*",
            "/" => "/",
            "%" => "%",
            "^" => "^",
            "&" => "&",
            "|" => "|",
            "<<" => "<<",
            _ => ">>",
        });
        self.olg();
        let ong = self.ifoda()?;
        Ok(Ifoda {
            q,
            k: I::Tayinla(op, Box::new(chap), Box::new(ong)),
        })
    }

    fn ifoda_boshlanadimi(&self) -> bool {
        match self.joriy() {
            T::Oxir => false,
            T::Belgisi(b) => !matches!(*b, ")" | "]" | "}" | "," | ";" | "=>" | "=") && !(*b == "{" && self.cheklov),
            _ => true,
        }
    }

    fn oraliq(&mut self) -> N<Ifoda> {
        let q = self.qator();
        if self.bu("..") || self.bu("..=") {
            let ichiga = self.bu("..=");
            self.olg();
            let oxir = if self.ifoda_boshlanadimi() {
                Some(Box::new(self.binar(0)?))
            } else {
                None
            };
            return Ok(Ifoda {
                q,
                k: I::Oraliq(None, oxir, ichiga),
            });
        }
        let chap = self.binar(0)?;
        self.oraliq_davom(chap)
    }

    fn oraliq_davom(&mut self, chap: Ifoda) -> N<Ifoda> {
        let q = chap.q;
        if self.bu("..") || self.bu("..=") {
            let ichiga = self.bu("..=");
            self.olg();
            let oxir = if self.ifoda_boshlanadimi() {
                Some(Box::new(self.binar(0)?))
            } else {
                None
            };
            return Ok(Ifoda {
                q,
                k: I::Oraliq(Some(Box::new(chap)), oxir, ichiga),
            });
        }
        Ok(chap)
    }

    fn binar_davom(&mut self, chap: Ifoda) -> N<Ifoda> {
        let mut e = chap;
        for d in (0..DARAJALAR.len()).rev() {
            e = self.binar_dan(d, e)?;
        }
        let e = self.oraliq_davom(e)?;
        if self.bu("=")
            || matches!(self.joriy(), T::Belgisi(b) if b.ends_with('=') && b.len() >= 2 && !matches!(*b, "==" | "!=" | "<=" | ">="))
        {
            let q = e.q;
            let op = match self.joriy() {
                T::Belgisi("=") => None,
                T::Belgisi("+=") => Some("+"),
                T::Belgisi("-=") => Some("-"),
                T::Belgisi("*=") => Some("*"),
                T::Belgisi("/=") => Some("/"),
                T::Belgisi("%=") => Some("%"),
                _ => return self.xato("qo'llab-quvvatlanmagan tayinlash"),
            };
            self.olg();
            let ong = self.ifoda()?;
            return Ok(Ifoda {
                q,
                k: I::Tayinla(op, Box::new(e), Box::new(ong)),
            });
        }
        Ok(e)
    }

    fn binar(&mut self, d: usize) -> N<Ifoda> {
        if d >= DARAJALAR.len() {
            return self.sifatida();
        }
        let chap = self.binar(d + 1)?;
        self.binar_dan(d, chap)
    }

    fn binar_dan(&mut self, d: usize, mut chap: Ifoda) -> N<Ifoda> {
        loop {
            let op = match self.joriy() {
                T::Belgisi(b) if DARAJALAR[d].contains(b) => *b,
                _ => return Ok(chap),
            };
            let q = self.qator();
            self.olg();
            let ong = self.binar(d + 1)?;
            chap = Ifoda {
                q,
                k: I::Binar(op, Box::new(chap), Box::new(ong)),
            };
            if d == 2 {
                // taqqoslashlar zanjirlanmaydi
                return Ok(chap);
            }
        }
    }

    fn sifatida(&mut self) -> N<Ifoda> {
        let mut e = self.unar()?;
        while self.kalit("as") {
            self.olg();
            let t = self.tur()?;
            e = Ifoda {
                q: e.q,
                k: I::Sifatida(Box::new(e), t),
            };
        }
        Ok(e)
    }

    fn unar(&mut self) -> N<Ifoda> {
        let q = self.qator();
        match self.joriy() {
            T::Belgisi("-") => {
                self.olg();
                let e = self.unar()?;
                Ok(Ifoda {
                    q,
                    k: I::Unar("-", Box::new(e)),
                })
            }
            T::Belgisi("!") => {
                self.olg();
                let e = self.unar()?;
                Ok(Ifoda {
                    q,
                    k: I::Unar("!", Box::new(e)),
                })
            }
            T::Belgisi("*") => {
                self.olg();
                let e = self.unar()?;
                Ok(Ifoda {
                    q,
                    k: I::Deref(Box::new(e)),
                })
            }
            T::Belgisi("&") | T::Belgisi("&&") => {
                self.olg();
                let ozgar = self.ye_k("mut");
                let e = self.unar()?;
                Ok(Ifoda {
                    q,
                    k: I::Havola(ozgar, Box::new(e)),
                })
            }
            _ => {
                let e = self.asosiy()?;
                self.postfiks_davom(e)
            }
        }
    }

    fn postfiks_davom(&mut self, mut e: Ifoda) -> N<Ifoda> {
        loop {
            let q = self.qator();
            if self.bu("(") {
                let args = self.argumentlar(")")?;
                e = Ifoda {
                    q,
                    k: I::Chaqir(Box::new(e), args),
                };
            } else if self.bu(".") {
                self.olg();
                match self.olg() {
                    T::Nom(n) if n == "await" => {}
                    T::Nom(n) => {
                        let mut turbo = None;
                        if self.bu("::") && self.bu_k(1, "<") {
                            self.olg();
                            turbo = Some(self.muvozanat("<", ">")?);
                        }
                        if self.bu("(") {
                            let args = self.argumentlar(")")?;
                            e = Ifoda {
                                q,
                                k: I::Metod(Box::new(e), n, turbo, args),
                            };
                        } else {
                            e = Ifoda {
                                q,
                                k: I::Maydon(Box::new(e), n),
                            };
                        }
                    }
                    T::Butun(n) => {
                        e = Ifoda {
                            q,
                            k: I::Maydon(Box::new(e), n.to_string()),
                        }
                    }
                    T::Kasr(f) => {
                        let s = f.to_string();
                        for qism in s.split('.') {
                            e = Ifoda {
                                q,
                                k: I::Maydon(Box::new(e), qism.to_string()),
                            };
                        }
                    }
                    t => return self.xato(format!("`.` dan keyin `{}` kutilmagan", uz(&matn(&t)))),
                }
            } else if self.bu("[") {
                self.olg();
                let saqla = self.cheklov;
                self.cheklov = false;
                let ich = self.ifoda()?;
                self.cheklov = saqla;
                self.kut("]")?;
                e = Ifoda {
                    q,
                    k: I::Indeks(Box::new(e), Box::new(ich)),
                };
            } else if self.bu("?") {
                self.olg();
                e = Ifoda {
                    q,
                    k: I::Sorov(Box::new(e)),
                };
            } else {
                return Ok(e);
            }
        }
    }

    fn argumentlar(&mut self, yop: &str) -> N<Vec<Ifoda>> {
        self.olg(); // ochuvchi qavs
        let saqla = self.cheklov;
        self.cheklov = false;
        let mut v = Vec::new();
        while !self.ye(yop) {
            v.push(self.ifoda()?);
            if !self.ye(",") {
                self.kut(yop)?;
                break;
            }
        }
        self.cheklov = saqla;
        Ok(v)
    }

    fn shartli<X>(&mut self, f: impl FnOnce(&mut Self) -> N<X>) -> N<X> {
        let saqla = self.cheklov;
        self.cheklov = true;
        let r = f(self);
        self.cheklov = saqla;
        r
    }

    fn asosiy(&mut self) -> N<Ifoda> {
        let q = self.qator();
        let t = self.joriy().clone();
        let k = match t {
            T::Butun(n) => {
                self.olg();
                I::Lit(Lit::Butun(n))
            }
            T::Kasr(f) => {
                self.olg();
                I::Lit(Lit::Kasr(f))
            }
            T::Satr(s) => {
                self.olg();
                I::Lit(Lit::Satr(s.into()))
            }
            T::Belgi(c) => {
                self.olg();
                I::Lit(Lit::Belgi(c))
            }
            T::Yorliq(y) => {
                self.olg();
                self.kut(":")?;
                return self.yorliqli(Some(y));
            }
            T::Belgisi("(") => {
                self.olg();
                let saqla = self.cheklov;
                self.cheklov = false;
                if self.ye(")") {
                    self.cheklov = saqla;
                    return Ok(Ifoda {
                        q,
                        k: I::Lit(Lit::Unit),
                    });
                }
                let birinchi = self.ifoda()?;
                let k = if self.ye(")") {
                    self.cheklov = saqla;
                    return Ok(birinchi);
                } else {
                    let mut v = vec![birinchi];
                    while self.ye(",") {
                        if self.bu(")") {
                            break;
                        }
                        v.push(self.ifoda()?);
                    }
                    self.kut(")")?;
                    I::Kortej(v)
                };
                self.cheklov = saqla;
                k
            }
            T::Belgisi("[") => {
                self.olg();
                let saqla = self.cheklov;
                self.cheklov = false;
                let k = if self.ye("]") {
                    I::Massiv(vec![])
                } else {
                    let birinchi = self.ifoda()?;
                    if self.ye(";") {
                        let n = self.ifoda()?;
                        self.kut("]")?;
                        I::VektorTakror(Box::new(birinchi), Box::new(n))
                    } else {
                        let mut v = vec![birinchi];
                        while self.ye(",") {
                            if self.bu("]") {
                                break;
                            }
                            v.push(self.ifoda()?);
                        }
                        self.kut("]")?;
                        I::Massiv(v)
                    }
                };
                self.cheklov = saqla;
                k
            }
            T::Belgisi("{") => I::Blok(Rc::new(self.blok()?)),
            T::Belgisi("|") | T::Belgisi("||") => return self.yopilma(),
            T::Nom(ref s) => match s.as_str() {
                "true" | "false" => {
                    self.olg();
                    I::Lit(Lit::Bool(s == "true"))
                }
                "unsafe" | "async" if self.bu_k(1, "{") => {
                    self.olg();
                    I::Blok(Rc::new(self.blok()?))
                }
                "move" => {
                    self.olg();
                    return self.yopilma();
                }
                "if" => return self.agar(),
                "match" => {
                    self.olg();
                    let x = self.shartli(|p| p.ifoda())?;
                    self.kut("{")?;
                    let mut shoxlar = Vec::new();
                    while !self.ye("}") {
                        self.atributlar()?;
                        let naqsh = self.naqsh()?;
                        let shart = if self.ye_k("if") { Some(self.ifoda()?) } else { None };
                        self.kut("=>")?;
                        let tana = self.ifoda()?;
                        let blokli = matches!(tana.k, I::Blok(_));
                        shoxlar.push(Shox { naqsh, shart, tana });
                        if !self.ye(",") && !blokli {
                            self.kut("}")?;
                            break;
                        }
                    }
                    I::Moslash(Box::new(x), shoxlar)
                }
                "while" | "loop" | "for" => return self.yorliqli(None),
                "return" => {
                    self.olg();
                    let e = if self.ifoda_boshlanadimi() {
                        Some(Box::new(self.ifoda()?))
                    } else {
                        None
                    };
                    I::Qaytar(e)
                }
                "break" => {
                    self.olg();
                    let y = if let T::Yorliq(y) = self.joriy().clone() {
                        self.olg();
                        Some(y)
                    } else {
                        None
                    };
                    let e = if self.ifoda_boshlanadimi() {
                        Some(Box::new(self.ifoda()?))
                    } else {
                        None
                    };
                    I::Toxta(y, e)
                }
                "continue" => {
                    self.olg();
                    let y = if let T::Yorliq(y) = self.joriy().clone() {
                        self.olg();
                        Some(y)
                    } else {
                        None
                    };
                    I::Davom(y)
                }
                _ => return self.yol_ifoda(),
            },
            t => return self.xato(format!("`{}` bu yerda kutilmagan", uz(&matn(&t)))),
        };
        Ok(Ifoda { q, k })
    }

    fn yorliqli(&mut self, yorliq: Option<String>) -> N<Ifoda> {
        let q = self.qator();
        let k = if self.ye_k("loop") {
            I::Tsikl(yorliq, Rc::new(self.blok()?))
        } else if self.ye_k("while") {
            if self.ye_k("let") {
                let n = self.naqsh()?;
                self.kut("=")?;
                let x = self.shartli(|p| p.ifoda())?;
                I::TokiDeylik(yorliq, Rc::new(n), Box::new(x), Rc::new(self.blok()?))
            } else {
                let x = self.shartli(|p| p.ifoda())?;
                I::Toki(yorliq, Box::new(x), Rc::new(self.blok()?))
            }
        } else if self.ye_k("for") {
            let n = self.naqsh()?;
            if !self.ye_k("in") {
                return self.xato("`ichida` kutilgan edi");
            }
            let x = self.shartli(|p| p.ifoda())?;
            I::Har(yorliq, Rc::new(n), Box::new(x), Rc::new(self.blok()?))
        } else if self.bu("{") {
            I::Blok(Rc::new(self.blok()?))
        } else {
            return self.xato("yorliqdan keyin tsikl kutilgan edi");
        };
        Ok(Ifoda { q, k })
    }

    fn agar(&mut self) -> N<Ifoda> {
        let q = self.qator();
        self.olg(); // if
        let k = if self.ye_k("let") {
            let n = self.naqsh()?;
            self.kut("=")?;
            let x = self.shartli(|p| p.ifoda())?;
            let b = Rc::new(self.blok()?);
            I::AgarDeylik(Rc::new(n), Box::new(x), b, self.aks()?)
        } else {
            let x = self.shartli(|p| p.ifoda())?;
            let b = Rc::new(self.blok()?);
            I::Agar(Box::new(x), b, self.aks()?)
        };
        Ok(Ifoda { q, k })
    }

    fn aks(&mut self) -> N<Option<Box<Ifoda>>> {
        if !self.ye_k("else") {
            return Ok(None);
        }
        if self.kalit("if") {
            return Ok(Some(Box::new(self.agar()?)));
        }
        let q = self.qator();
        Ok(Some(Box::new(Ifoda {
            q,
            k: I::Blok(Rc::new(self.blok()?)),
        })))
    }

    fn yopilma(&mut self) -> N<Ifoda> {
        let q = self.qator();
        let mut param = Vec::new();
        if !self.ye("||") {
            self.kut("|")?;
            while !self.ye("|") {
                param.push(self.naqsh_bir()?);
                if self.ye(":") {
                    self.tur()?;
                }
                if !self.ye(",") {
                    self.kut("|")?;
                    break;
                }
            }
        }
        let tana = if self.ye("->") {
            self.tur()?;
            let bq = self.qator();
            Ifoda {
                q: bq,
                k: I::Blok(Rc::new(self.blok()?)),
            }
        } else {
            let saqla = self.cheklov;
            self.cheklov = false;
            let e = self.ifoda()?;
            self.cheklov = saqla;
            e
        };
        Ok(Ifoda {
            q,
            k: I::Yopilma(Rc::new(param), Rc::new(tana)),
        })
    }

    fn yol(&mut self) -> N<Vec<String>> {
        let mut yol = vec![];
        if self.bu("<") {
            // <T as Trait>::f — soddalashtiramiz
            self.muvozanat("<", ">")?;
            yol.push("Self".to_string());
        } else {
            yol.push(self.nom()?);
        }
        loop {
            if self.bu("::") && self.bu_k(1, "<") {
                self.olg();
                self.muvozanat("<", ">")?;
            } else if self.bu("::") {
                self.olg();
                yol.push(self.nom()?);
            } else if self.bu("<")
                && yol.len() == 1
                && yol[0].chars().next().is_some_and(|c| c.is_uppercase())
                && self.generik_yolmi()
            {
                // Vec<i32>::new() — kamdan-kam
                self.muvozanat("<", ">")?;
            } else {
                return Ok(yol);
            }
        }
    }

    fn generik_yolmi(&self) -> bool {
        // `Nom<...>::` shaklini tekshiradi
        let mut d = 0;
        let mut k = 0;
        loop {
            match self.keyingi(k) {
                T::Belgisi("<") => d += 1,
                T::Belgisi(">") => {
                    d -= 1;
                    if d == 0 {
                        return matches!(self.keyingi(k + 1), T::Belgisi("::"));
                    }
                }
                T::Belgisi(";") | T::Belgisi("{") | T::Oxir => return false,
                _ => {}
            }
            k += 1;
            if k > 64 {
                return false;
            }
        }
    }

    fn yol_ifoda(&mut self) -> N<Ifoda> {
        let q = self.qator();
        let yol = self.yol()?;
        // makro
        if yol.len() == 1
            && self.bu("!")
            && matches!(self.keyingi(1), T::Belgisi("(") | T::Belgisi("[") | T::Belgisi("{"))
        {
            self.olg();
            return self.makro(yol.into_iter().next().unwrap(), q);
        }
        // tuzilma literali
        let oxirgi = yol.last().unwrap();
        if self.bu("{") && !self.cheklov && oxirgi.chars().next().is_some_and(|c| c.is_uppercase()) {
            self.olg();
            let mut maydonlar = Vec::new();
            let mut asos = None;
            while !self.ye("}") {
                if self.ye("..") {
                    asos = Some(Box::new(self.ifoda()?));
                    self.kut("}")?;
                    break;
                }
                let fq = self.qator();
                let m = match self.olg() {
                    T::Nom(n) => n,
                    T::Butun(n) => n.to_string(),
                    t => return self.xato(format!("maydon nomi kutilgan edi, `{}` topildi", uz(&matn(&t)))),
                };
                let v = if self.ye(":") {
                    self.ifoda()?
                } else {
                    Ifoda {
                        q: fq,
                        k: I::Nom(m.clone()),
                    }
                };
                maydonlar.push((m, v));
                if !self.ye(",") {
                    self.kut("}")?;
                    break;
                }
            }
            return Ok(Ifoda {
                q,
                k: I::TuzilmaLit(yol, maydonlar, asos),
            });
        }
        if yol.len() == 1 {
            Ok(Ifoda {
                q,
                k: I::Nom(yol.into_iter().next().unwrap()),
            })
        } else {
            Ok(Ifoda { q, k: I::Yol(yol) })
        }
    }

    fn makro(&mut self, nom: String, q: usize) -> N<Ifoda> {
        let yop = match self.joriy() {
            T::Belgisi("(") => ")",
            T::Belgisi("[") => "]",
            _ => "}",
        };
        if nom == "matches" {
            self.olg();
            let x = self.ifoda()?;
            self.kut(",")?;
            let naqsh = self.naqsh()?;
            let shart = if self.ye_k("if") { Some(self.ifoda()?) } else { None };
            self.ye(",");
            self.kut(yop)?;
            let rost = Ifoda {
                q,
                k: I::Lit(Lit::Bool(true)),
            };
            let yolgon = Ifoda {
                q,
                k: I::Lit(Lit::Bool(false)),
            };
            return Ok(Ifoda {
                q,
                k: I::Moslash(
                    Box::new(x),
                    vec![
                        Shox {
                            naqsh,
                            shart,
                            tana: rost,
                        },
                        Shox {
                            naqsh: Naqsh::Har,
                            shart: None,
                            tana: yolgon,
                        },
                    ],
                ),
            });
        }
        if nom == "vec" {
            self.olg();
            if self.ye(yop) {
                return Ok(Ifoda {
                    q,
                    k: I::Massiv(vec![]),
                });
            }
            let birinchi = self.ifoda()?;
            if self.ye(";") {
                let n = self.ifoda()?;
                self.kut(yop)?;
                return Ok(Ifoda {
                    q,
                    k: I::VektorTakror(Box::new(birinchi), Box::new(n)),
                });
            }
            let mut v = vec![birinchi];
            while self.ye(",") {
                if self.bu(yop) {
                    break;
                }
                v.push(self.ifoda()?);
            }
            self.kut(yop)?;
            return Ok(Ifoda { q, k: I::Massiv(v) });
        }
        let args = self.argumentlar(yop)?;
        Ok(Ifoda {
            q,
            k: I::Makro(nom, args),
        })
    }

    // ---------- naqshlar ----------
    pub fn naqsh(&mut self) -> N<Naqsh> {
        self.ye("|");
        let birinchi = self.naqsh_bir()?;
        if !self.bu("|") {
            return Ok(birinchi);
        }
        let mut v = vec![birinchi];
        while self.ye("|") {
            v.push(self.naqsh_bir()?);
        }
        Ok(Naqsh::Yoki(v))
    }

    fn lit_naqsh(&mut self) -> N<Option<Lit>> {
        let manfiy = self.bu("-");
        let k = if manfiy { 1 } else { 0 };
        let l = match self.keyingi(k).clone() {
            T::Butun(n) => Lit::Butun(if manfiy { -n } else { n }),
            T::Kasr(f) => Lit::Kasr(if manfiy { -f } else { f }),
            T::Belgi(c) if !manfiy => Lit::Belgi(c),
            T::Satr(s) if !manfiy => Lit::Satr(s.into()),
            T::Nom(s) if !manfiy && (s == "true" || s == "false") => Lit::Bool(s == "true"),
            _ => return Ok(None),
        };
        self.olg();
        if manfiy {
            self.olg();
        }
        Ok(Some(l))
    }

    fn naqsh_bir(&mut self) -> N<Naqsh> {
        if let Some(l) = self.lit_naqsh()? {
            if self.bu("..=") || self.bu("...") || self.bu("..") {
                let ichiga = !self.bu("..");
                self.olg();
                return match self.lit_naqsh()? {
                    Some(o) => Ok(Naqsh::Oraliq(l, o, ichiga)),
                    None if !ichiga => Ok(Naqsh::Oraliq(l.clone(), Lit::Butun(i64::MAX), true)),
                    None => self.xato("oraliq oxiri kutilgan edi"),
                };
            }
            return Ok(Naqsh::Lit(l));
        }
        match self.joriy().clone() {
            T::Belgisi("..") => {
                self.olg();
                Ok(Naqsh::Qolgan)
            }
            T::Belgisi("&") | T::Belgisi("&&") => {
                self.olg();
                self.ye_k("mut");
                Ok(Naqsh::Havola(Box::new(self.naqsh_bir()?)))
            }
            T::Belgisi("(") => {
                self.olg();
                let mut v = Vec::new();
                let mut vergul = false;
                while !self.ye(")") {
                    v.push(self.naqsh()?);
                    if !self.ye(",") {
                        self.kut(")")?;
                        break;
                    }
                    vergul = true;
                }
                if v.len() == 1 && !vergul {
                    return Ok(v.pop().unwrap());
                }
                Ok(Naqsh::Kortej(v))
            }
            T::Belgisi("[") => {
                self.olg();
                let mut v = Vec::new();
                while !self.ye("]") {
                    v.push(self.naqsh()?);
                    if !self.ye(",") {
                        self.kut("]")?;
                        break;
                    }
                }
                Ok(Naqsh::Bolak(v))
            }
            T::Nom(s) if s == "_" => {
                self.olg();
                Ok(Naqsh::Har)
            }
            T::Nom(s) if s == "ref" || s == "mut" => {
                self.olg();
                let ozgar = s == "mut" || self.ye_k("mut");
                let n = self.nom()?;
                Ok(Naqsh::Bogla(n, ozgar, None))
            }
            T::Nom(_) => {
                let yol = self.yol()?;
                if self.bu("(") {
                    self.olg();
                    let mut v = Vec::new();
                    while !self.ye(")") {
                        v.push(self.naqsh()?);
                        if !self.ye(",") {
                            self.kut(")")?;
                            break;
                        }
                    }
                    return Ok(Naqsh::Variant(yol, Some(v)));
                }
                if self.bu("{") {
                    self.olg();
                    let mut v = Vec::new();
                    while !self.ye("}") {
                        if self.ye("..") {
                            self.kut("}")?;
                            break;
                        }
                        self.ye_k("ref");
                        let ozgar = self.ye_k("mut");
                        let m = self.nom()?;
                        let n = if self.ye(":") {
                            self.naqsh()?
                        } else {
                            Naqsh::Bogla(m.clone(), ozgar, None)
                        };
                        v.push((m, n));
                        if !self.ye(",") {
                            self.kut("}")?;
                            break;
                        }
                    }
                    return Ok(Naqsh::Tuzilma(yol, v));
                }
                if yol.len() == 1 {
                    let n = yol.into_iter().next().unwrap();
                    if self.ye("@") {
                        let ich = self.naqsh_bir()?;
                        return Ok(Naqsh::Bogla(n, false, Some(Box::new(ich))));
                    }
                    if n.chars().next().is_some_and(|c| c.is_uppercase()) {
                        return Ok(Naqsh::Variant(vec![n], None));
                    }
                    if KALITLAR.contains(&n.as_str()) {
                        return self.xato(format!("`{}` naqsh bo'la olmaydi", uz(&n)));
                    }
                    return Ok(Naqsh::Bogla(n, false, None));
                }
                Ok(Naqsh::Variant(yol, None))
            }
            t => self.xato(format!("naqsh kutilgan edi, `{}` topildi", uz(&matn(&t)))),
        }
    }
}

const DARAJALAR: &[&[&str]] = &[
    &["||"],
    &["&&"],
    &["==", "!=", "<", ">", "<=", ">="],
    &["|"],
    &["^"],
    &["&"],
    &["<<"],
    &["+", "-"],
    &["*", "/", "%"],
];

/// `Vec<T>` → `Vec`, `&mut foo::Bar<T>` → `Bar`
pub fn asosiy_nom(t: &str) -> String {
    let t = t.trim_start_matches(['&', '*']);
    let t = t.split('<').next().unwrap_or(t);
    t.rsplit("::").next().unwrap_or(t).to_string()
}
