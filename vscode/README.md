# uzrust — VS Code kengaytmasi

[uzrust](https://github.com/Eldorbek94/uzrust) (o'zbekcha kalit so'zli Rust) uchun VS Code kengaytmasi. U `.uzrs` fayllar bilan ishlaydi.

## Imkoniyatlar

- **Rang berish:** `funksiya`, `deylik`, `agar`, `moslash`, `tuzilma` va boshqa barcha o'zbekcha kalit so'zlar ranglanadi. Inglizcha Rust so'zlari ham ranglanadi.
- **Xatolarni ko'rsatish:** yozayotganingizda kod `uzrust tekshir` orqali tekshiriladi. Xato bor qator qizil chiziq bilan belgilanadi.
- **Hover:** sichqonchani kalit so'z ustiga olib borsangiz, uning Rust'dagi nomi ko'rinadi (masalan, `agar` → `if`).
- **Avtoto'ldirish va snippetlar:** `asosiy`, `funksiya`, `agar`, `har`, `moslash`, `tuzilma`, `amalga`, `test` va boshqalar.
- **Buyruqlar:** muharrir tepasidagi ▶ tugmasi bilan yoki `Ctrl+Shift+P` orqali chaqiriladi.
  - `uzrust: Talqin qilish` — interpretatorda ishga tushiradi (F5). Fayl Cargo loyihasining `src/` papkasida bo'lsa, butun loyiha `uzrust ishga` bilan ishga tushiriladi.
  - `uzrust: Kompilyatsiya qilib ishga tushirish` — rustc orqali ishga tushiradi.
  - `uzrust: Rust'ga tarjima qilish` — Rust kodini yonida ko'rsatadi.
  - `uzrust: Muloqot (REPL)` — interaktiv rejimni ochadi.

## O'rnatish

1. Avval `uzrust` dasturini o'rnating (Rust'siz usul: asosiy README'dagi "Tayyor dastur" bo'limi):

   ```bash
   cargo install --git https://github.com/Eldorbek94/uzrust
   ```

2. Kengaytmani `.vsix` faylidan o'rnating. VS Code'da Extensions panelini oching, `…` menyusidan **Install from VSIX…** ni tanlang. Yoki buyruq bilan o'rnating:

   ```bash
   code --install-extension uzrust-0.2.0.vsix
   ```

3. `.vsix` faylini o'zingiz yig'ish uchun:

   ```bash
   cd vscode && npm install && npx vsce package
   ```

## Sozlamalar

| Sozlama | Standart | Ma'nosi |
|---|---|---|
| `uzrust.yol` | `uzrust` | `uzrust` dasturining yo'li. Agar u PATH'da bo'lmasa, to'liq yo'lini yozing. |
| `uzrust.tekshirish` | `true` | Yozish paytida xatolarni ko'rsatish. |

## Ishlab chiquvchilar uchun

```bash
npm run lugat     # src/lugat.rs dan grammatika va lugat.json ni qayta yaratadi
npm test          # grammatika va yordamchi testlar
xvfb-run -a node test/vscode/ishga.js   # haqiqiy VS Code ichida test
```
