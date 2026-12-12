# uzrust — o'zbekcha Rust

Rust bilan bir xil til, faqat kalit so'zlari o'zbekcha. `.uzrs` fayl Rust'ga
o'giriladi va haqiqiy `rustc` kompilyatori bilan kompilyatsiya qilinadi.
Shuning uchun Rust'ning xotira xavfsizligi, tezligi va standart kutubxonasi
to'liq saqlanadi.

```
funksiya asosiy() {
    deylik ozgar sonlar = Vektor::yangi();
    har i ichida 1..=5 {
        sonlar.qosh(i * i);
    }
    agar !sonlar.bosh_mi() {
        yozln!("Kvadratlar: {:?}", sonlar);
    }
}
```

## O'rnatish

Avval Rust kerak (https://rustup.rs). Keyin:

```bash
cargo install --git https://github.com/Eldorbek94/uzrust
```

## Buyruqlar

| Buyruq | Vazifasi |
|---|---|
| `uzrust ishga fayl.uzrs` | Kompilyatsiya qilib ishga tushiradi |
| `uzrust qur fayl.uzrs` | Bajariladigan fayl yaratadi (`.uzrust/` papkasida) |
| `uzrust tarjima fayl.uzrs` | Hosil bo'lgan Rust kodini ko'rsatadi |
| `uzrust teskari fayl.rs` | Rust kodini o'zbekchaga o'giradi |
| `uzrust lugat` | Barcha so'zlar ro'yxati |

## Qoidalar

- Satrlar (`"..."`), izohlar va belgilar (`'a'`) o'zgarmaydi, ularga istalgan
  o'zbekcha matnni, jumladan `o'` va `g'` harflarini yozish mumkin.
- Kalit so'zlarda apostrof yo'q (`ozgar`, `yolgon`, `toxta`), chunki Rust'da
  `'` belgisi band.
- Lug'atdagi so'zlar band. O'zgaruvchiga shunday nom bermoqchi bo'lsangiz,
  `r#` qo'shing: `deylik r#tur = 5;`.
- Asl inglizcha Rust so'zlari ham ishlayveradi, ikkalasini aralashtirsa bo'ladi.
- Kompilyator xatolarida qator raqami asl `.uzrs` faylga mos keladi.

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
