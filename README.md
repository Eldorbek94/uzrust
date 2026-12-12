# uzrust — o'zbekcha Rust

Rust bilan bir xil til, faqat kalit so'zlari o'zbekcha. `.uzrs` faylni ikki
xil usulda ishga tushirish mumkin:

1. **Interpretator** (`uzrust talqin`) — kodni bevosita bajaradi. Rust
   kompilyatori kerak emas, darrov ishga tushadi. O'rganish uchun qulay.
2. **Kompilyator** (`uzrust ishga`) — kodni Rust'ga o'girib, haqiqiy `rustc`
   bilan kompilyatsiya qiladi. Rust'ning hamma imkoniyati, tezligi va
   kutubxonalari bilan.

Ikkala rejim bir xil natija beradi: buni avtomatik testlar tekshiradi.

```
tuzilma Talaba {
    ism: Satr,
    ball: u32,
}

funksiya asosiy() {
    deylik ozgar royxat = Vektor::yangi();
    royxat.qosh(Talaba { ism: Satr::dan("Aziz"), ball: 92 });
    royxat.qosh(Talaba { ism: Satr::dan("Malika"), ball: 78 });

    har t ichida &royxat {
        deylik baho = moslash t.ball {
            86..=100 => "a'lo",
            71..=85 => "yaxshi",
            _ => "qoniqarli",
        };
        yozln!("{}: {}", t.ism, baho);
    }
}
```

## O'rnatish

### Tayyor dastur (Rust shart emas)

**Windows** — PowerShell'da:

```powershell
irm https://raw.githubusercontent.com/Eldorbek94/uzrust/main/ornatish.ps1 | iex
```

**Linux / macOS:**

```bash
curl -fsSL https://raw.githubusercontent.com/Eldorbek94/uzrust/main/ornatish.sh | sh
```

Yoki [Releases](https://github.com/Eldorbek94/uzrust/releases/latest) sahifasidan arxivni qo'lda yuklab oling.
Uni oching va `uzrust` dasturini PATH'dagi papkaga qo'ying. Tekshirish: `uzrust versiya`.

Tayyor dastur bilan `uzrust talqin`, `uzrust muloqot`, `uzrust tekshir` va `uzrust tarjima` darrov ishlaydi.
`uzrust ishga`, `uzrust qur` va Cargo loyihalari (saytlar) uchun qo'shimcha ravishda Rust kerak: https://rustup.rs

### Rust orqali

```bash
cargo install --git https://github.com/Eldorbek94/uzrust
```

### Yangi versiya chiqarish

`Cargo.toml` dagi `version` ni oshirib (masalan `0.3.0`), `main` ga yuklang. Shu versiya uchun Release hali
bo'lmasa, `v0.3.0` tegi avtomatik yaratiladi. GitHub Actions testlarni ishga tushiradi va Windows, Linux, macOS (Intel va Apple) uchun dasturlarni yig'adi.
VS Code kengaytmasi (`.vsix`) ham yig'iladi. Hammasi Releases sahifasiga qo'yiladi.

## Buyruqlar

| Buyruq | Vazifasi |
|---|---|
| `uzrust talqin fayl.uzrs` | Interpretator bilan ishga tushiradi (rustc shart emas) |
| `uzrust muloqot` | Interaktiv rejim: kod yozib, natijani darrov ko'rish |
| `uzrust ishga fayl.uzrs` | Rust bilan kompilyatsiya qilib ishga tushiradi |
| `uzrust qur fayl.uzrs` | Bajariladigan fayl yaratadi (`.uzrust/` papkasida) |
| `uzrust tekshir fayl.uzrs` | Kodni ishga tushirmasdan sintaksis xatolarini qidiradi |
| `uzrust tarjima fayl.uzrs` | Hosil bo'lgan Rust kodini ko'rsatadi |
| `uzrust teskari fayl.rs` | Rust kodini o'zbekchaga o'giradi |
| `uzrust lugat` | Barcha so'zlar ro'yxati |
| `uzrust versiya` | Versiyani ko'rsatadi |

## Cargo loyihalari va veb-saytlar

Bitta fayldan kattaroq dasturlar uchun uzrust Cargo bilan ishlaydi. Unda crates.io'dagi istalgan
kutubxona ishlatiladi: axum, tokio, serde, rand va boshqalar.

```bash
uzrust yangi mening_saytim --sayt   # --sayt: axum veb-sayt namunasi bilan
cd mening_saytim
uzrust ishga                        # brauzerda: http://127.0.0.1:3000
```

| Buyruq | Vazifasi |
|---|---|
| `uzrust yangi <nom> [--sayt]` | Yangi loyiha yaratadi |
| `uzrust ishga [--release] [-- argumentlar]` | Loyihani kompilyatsiya qilib ishga tushiradi |
| `uzrust qur [--release]` | Loyihani kompilyatsiya qiladi |
| `uzrust cargo <buyruq...>` | Istalgan cargo buyrug'i: `uzrust cargo add serde`, `uzrust cargo test` |

Qanday ishlaydi:
- `src/` dagi har bir `.uzrs` fayl `.uzrust/src/` ga Rust bo'lib tarjima qilinadi.
- `src/asosiy.uzrs` `main.rs` ga aylanadi, `src/kutubxona.uzrs` esa `lib.rs` ga.
- `Cargo.toml` dagi `[[bin]] path` o'sha `main.rs` ni ko'rsatadi.
- `modul nom;` oddiy Rust'dagidek `src/nom.uzrs` yoki `src/nom/mod.uzrs` faylini ulaydi.
- Boshqa fayllar `.uzrust/src/` ga o'zgarishsiz ko'chiriladi: HTML shablonlar, `.rs` fayllar.
- Kompilyator xatolari asl `.uzrs` fayl va qatorni ko'rsatadi.

To'liq namuna: [misollar/sayt](misollar/sayt). Bu axum'da yozilgan "Mehmonlar daftari" sayti: bir nechta sahifa, forma va JSON API (`/api/xabarlar`).

```bash
cd misollar/sayt && uzrust ishga
```

## VS Code kengaytmasi

`vscode/` papkasida VS Code uchun kengaytma bor. U quyidagilarni beradi:

- rang berish;
- yozish paytida xatolarni qizil chiziq bilan ko'rsatish;
- kalit so'z ustiga borganda uning Rust'dagi nomini ko'rsatish;
- avtoto'ldirish va snippetlar;
- ▶ tugmasi (F5) bilan ishga tushirish.

O'rnatish:

```bash
cd vscode && npm install && npx vsce package
```

```bash
code --install-extension uzrust-0.2.0.vsix
```

Batafsil: [vscode/README.md](vscode/README.md).

## Qoidalar

- Satrlar (`"..."`), izohlar va belgilar (`'a'`) o'zgarmaydi, ularga istalgan
  o'zbekcha matnni, jumladan `o'` va `g'` harflarini yozish mumkin.
- Kalit so'zlarda apostrof yo'q (`ozgar`, `yolgon`, `toxta`), chunki Rust'da
  `'` belgisi band.
- Lug'atdagi so'zlar band. O'zgaruvchiga shunday nom bermoqchi bo'lsangiz,
  `r#` qo'shing: `deylik r#tur = 5;`.
- Asl inglizcha Rust so'zlari ham ishlayveradi, ikkalasini aralashtirsa bo'ladi.
- Xato xabarlarida qator raqami asl `.uzrs` faylga mos keladi.

## Interpretator nimalarni biladi

- O'zgaruvchilar, `ozgar`, soyalash (shadowing), bloklar ifoda sifatida
- `agar` / `aks`, `agar deylik`, `toki`, `toki deylik`, `tsikl`, `har ... ichida`,
  yorliqli `toxta 'tashqi`, `toxta qiymat`
- `moslash`: literallar, oraliqlar, `|`, shartlar (`agar`), kortejlar, bo'laklar
  (`[birinchi, .., oxirgi]`), tuzilma va tanlov naqshlari, `@`
- `tuzilma` (oddiy, kortej, birlik), `tanlov` (ma'lumotli variantlar bilan),
  `amalga`, `xislat` (standart metodlar bilan), `amalga X uchun Y`
- `fmt::Display` va `Debug`, operatorlarni qayta yuklash (`Add`, `Sub`, `Neg` ...)
- Funksiyalar, generiklar, yopilmalar (closure), `kochir`, funksiyani qiymat sifatida uzatish
- `Ixtiyoriy`, `Natija`, `?` operatori, `och()`, `expect()`, `map()`, `and_then()` ...
- `Vektor`, `Satr`, `Lugat` (HashMap), `BTreeMap`, `HashSet`, `BTreeSet`
  va ularning ko'p ishlatiladigan metodlari
- Takrorlovchilar: `map`, `filter`, `fold`, `zip`, `enumerate`, `rev`, `sum`,
  `max_by_key`, `partition`, `windows`, `yig()` ...
- `yozln!`, `shakl!`, `write!`, `vahima!`, `tasdiq!`, `vektor!`, `matches!` va
  formatlash (`{:>8}`, `{:.2}`, `{:?}`, `{:#?}`, `{:x}`, `{nom}`)
- `doimiy`, `statik`, `modul`, klaviaturadan o'qish (`io::stdin().read_line`)

## Interpretator cheklovlari

To'liq Rust kerak bo'lsa, `uzrust ishga` dan foydalaning. Interpretatorda:

- Turlar tekshirilmaydi (bu ishni kompilyator qiladi). Xato dastur
  interpretatorda ishlab, kompilyatorda xato berishi mumkin.
- Barcha butun sonlar 64-bitli: `i32` chegarasidan oshish sezilmaydi.
- `Lugat` (HashMap) elementlari qo'shilgan tartibda aylanadi. Rust'da bu
  tartib tasodifiy, shuning uchun tartib muhim bo'lsa `BTreeMap` ishlating.
- Tashqi kutubxonalar (crate'lar), iplar (thread), fayllar bilan ishlash,
  `Rc<RefCell<..>>` ning to'liq semantikasi qo'llab-quvvatlanmaydi.
- Tezlik: oddiy o'quv dasturlari uchun yetarli, lekin og'ir hisob-kitoblarda
  kompilyatsiya qilingan dasturdan ancha sekin.

## Testlar

```bash
cargo test
```

`tests/dasturlar/` va `misollar/` dagi har bir `.uzrs` dastur interpretatorda
ishga tushiriladi. Natija haqiqiy Rust kompilyatori bergan natija bilan
(`.kutilgan` fayl) solishtiriladi.

Kengaytma testlari:

```bash
cd vscode && npm test
```

## Lug'at

| O'zbekcha | Rust |
|---|---|
| `funksiya` | `fn` |
| `deylik` | `let` |
| `ozgar` | `mut` |
| `doimiy` | `const` |
| `statik` | `static` |
| `agar` | `if` |
| `aks` | `else` |
| `toki` | `while` |
| `har` | `for` |
| `ichida` | `in` |
| `uchun` | `for` |
| `tsikl` | `loop` |
| `toxta` | `break` |
| `davom` | `continue` |
| `qaytar` | `return` |
| `moslash` | `match` |
| `tuzilma` | `struct` |
| `tanlov` | `enum` |
| `amalga` | `impl` |
| `xislat` | `trait` |
| `ochiq` | `pub` |
| `ishlat` | `use` |
| `modul` | `mod` |
| `rost` | `true` |
| `yolgon` | `false` |
| `ozi` | `self` |
| `Ozi` | `Self` |
| `sifatida` | `as` |
| `tur` | `type` |
| `qayda` | `where` |
| `havola` | `ref` |
| `kochir` | `move` |
| `asinxron` | `async` |
| `kut` | `await` |
| `xavfli` | `unsafe` |
| `sandiq` | `crate` |
| `ota` | `super` |
| `tashqi` | `extern` |
| `dinamik` | `dyn` |
| `asosiy` | `main` |
| `yoz` | `print` |
| `yozln` | `println` |
| `xatoyoz` | `eprintln` |
| `shakl` | `format` |
| `vektor` | `vec` |
| `vahima` | `panic` |
| `tasdiq` | `assert` |
| `tasdiq_teng` | `assert_eq` |
| `Satr` | `String` |
| `Vektor` | `Vec` |
| `Ixtiyoriy` | `Option` |
| `Bor` | `Some` |
| `Yoq` | `None` |
| `Natija` | `Result` |
| `Yaxshi` | `Ok` |
| `Xato` | `Err` |
| `Quti` | `Box` |
| `Lugat` | `HashMap` |
| `yangi` | `new` |
| `dan` | `from` |
| `uzunlik` | `len` |
| `qosh` | `push` |
| `bosh_mi` | `is_empty` |
| `takror` | `iter` |
| `nusxa` | `clone` |
| `satrga` | `to_string` |
| `och` | `unwrap` |
| `yig` | `collect` |
| `yigindi` | `sum` |
| `bormi` | `contains` |
| `kiritish` | `insert` |
| `olish` | `get` |

## Litsenziya

MIT — hamma uchun ochiq, bemalol foydalaning va hissa qo'shing.
