//! Sintaksis daraxti (AST).

use std::rc::Rc;

pub type Qt = usize; // qator raqami

#[derive(Debug, Clone)]
pub enum Lit {
    Unit,
    Bool(bool),
    Butun(i64),
    Kasr(f64),
    Belgi(char),
    Satr(Rc<str>),
}

#[derive(Debug, Clone)]
pub struct Ifoda {
    pub q: Qt,
    pub k: I,
}

#[derive(Debug, Clone)]
pub enum I {
    Lit(Lit),
    Nom(String),
    Yol(Vec<String>),
    Unar(&'static str, Box<Ifoda>),
    Binar(&'static str, Box<Ifoda>, Box<Ifoda>),
    Tayinla(Option<&'static str>, Box<Ifoda>, Box<Ifoda>),
    Chaqir(Box<Ifoda>, Vec<Ifoda>),
    Metod(Box<Ifoda>, String, Option<String>, Vec<Ifoda>),
    Maydon(Box<Ifoda>, String),
    Indeks(Box<Ifoda>, Box<Ifoda>),
    TuzilmaLit(Vec<String>, Vec<(String, Ifoda)>, Option<Box<Ifoda>>),
    Blok(Rc<Blok>),
    Agar(Box<Ifoda>, Rc<Blok>, Option<Box<Ifoda>>),
    AgarDeylik(Rc<Naqsh>, Box<Ifoda>, Rc<Blok>, Option<Box<Ifoda>>),
    Toki(Option<String>, Box<Ifoda>, Rc<Blok>),
    TokiDeylik(Option<String>, Rc<Naqsh>, Box<Ifoda>, Rc<Blok>),
    Tsikl(Option<String>, Rc<Blok>),
    Har(Option<String>, Rc<Naqsh>, Box<Ifoda>, Rc<Blok>),
    Toxta(Option<String>, Option<Box<Ifoda>>),
    Davom(Option<String>),
    Qaytar(Option<Box<Ifoda>>),
    Moslash(Box<Ifoda>, Vec<Shox>),
    Yopilma(Rc<Vec<Naqsh>>, Rc<Ifoda>),
    Makro(String, Vec<Ifoda>),
    VektorTakror(Box<Ifoda>, Box<Ifoda>),
    Oraliq(Option<Box<Ifoda>>, Option<Box<Ifoda>>, bool),
    Kortej(Vec<Ifoda>),
    Massiv(Vec<Ifoda>),
    Havola(bool, Box<Ifoda>),
    Deref(Box<Ifoda>),
    Sorov(Box<Ifoda>),
    Sifatida(Box<Ifoda>, String),
}

#[derive(Debug, Clone)]
pub struct Shox {
    pub naqsh: Naqsh,
    pub shart: Option<Ifoda>,
    pub tana: Ifoda,
}

#[derive(Debug, Clone)]
pub enum Naqsh {
    Har,
    Bogla(String, bool, Option<Box<Naqsh>>), // nom, ozgar, nom @ naqsh
    Lit(Lit),
    Oraliq(Lit, Lit, bool),
    Kortej(Vec<Naqsh>),
    Variant(Vec<String>, Option<Vec<Naqsh>>),
    Tuzilma(Vec<String>, Vec<(String, Naqsh)>),
    Yoki(Vec<Naqsh>),
    Havola(Box<Naqsh>),
    Bolak(Vec<Naqsh>),
    Qolgan,
}

#[derive(Debug, Clone)]
pub enum Gap {
    Deylik(Naqsh, Option<String>, Option<Ifoda>, Option<Rc<Blok>>),
    Ifoda(Ifoda),
    Element(Element),
}

#[derive(Debug, Clone)]
pub struct Blok {
    pub gaplar: Vec<Gap>,
    pub oxirgi: Option<Ifoda>,
}

#[derive(Debug, Clone)]
pub struct Funksiya {
    pub nom: String,
    pub q: Qt,
    pub param: Vec<(Naqsh, String)>,
    pub ozi: bool,
    pub qaytish: Option<String>,
    pub tana: Option<Rc<Blok>>,
}

#[derive(Debug, Clone)]
pub enum VariantTur {
    Birlik,
    Kortej(usize),
    Nomli(Vec<String>),
}

#[derive(Debug, Clone)]
pub enum Element {
    Funksiya(Rc<Funksiya>),
    Tuzilma {
        nom: String,
        maydonlar: Vec<(String, String)>,
        kortej: bool,
    },
    Tanlov {
        nom: String,
        variantlar: Vec<(String, VariantTur)>,
    },
    Amalga {
        tur: String,
        xislat: Option<String>,
        metodlar: Vec<Rc<Funksiya>>,
    },
    Xislat {
        nom: String,
        metodlar: Vec<Rc<Funksiya>>,
    },
    Doimiy {
        nom: String,
        tur: String,
        qiymat: Ifoda,
    },
    Modul {
        elementlar: Vec<Element>,
    },
    Hech,
}
