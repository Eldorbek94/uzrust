// VS Code'ga bog'liq bo'lmagan yordamchi funksiyalar (alohida sinash uchun).
"use strict";

/**
 * `uzrust tekshir --qisqa` chiqishini o'qiydi: "qator<TAB>xabar".
 * Qator 1 dan boshlanadi. Xato bo'lmasa null qaytaradi.
 */
function tekshirNatijasi(chiqish) {
  const qator = chiqish.split(/\r?\n/).find((q) => q.includes("\t"));
  if (!qator) return null;
  const [raqam, ...qolgan] = qator.split("\t");
  const n = Number.parseInt(raqam, 10);
  if (!Number.isFinite(n)) return null;
  return { qator: Math.max(n, 1), xabar: qolgan.join("\t").trim() };
}

/** Terminal uchun buyruq: dastur yo'li va fayl yo'lini qo'shtirnoqqa oladi. */
function terminalBuyrugi(dastur, buyruq, fayl, windows) {
  const q = (s) => `"${s.replace(/"/g, '\\"')}"`;
  const d = /\s/.test(dastur) ? q(dastur) : dastur;
  // PowerShell'da qo'shtirnoqdagi dasturni ishga tushirish uchun `&` kerak
  const boshi = windows && d.startsWith('"') ? "& " : "";
  return fayl ? `${boshi}${d} ${buyruq} ${q(fayl)}` : `${boshi}${d} ${buyruq}`;
}

/**
 * Fayl uzrust Cargo loyihasi ichidami? Yuqoriga qarab `Cargo.toml` qidiradi va fayl
 * o'sha papkadagi `src/` ichida bo'lsa, loyiha ildizini qaytaradi, aks holda null.
 * `faylBormi` — sinash uchun almashtirsa bo'ladigan funksiya.
 */
function loyihaIldizi(fayl, faylBormi, yol = require("path")) {
  let papka = yol.dirname(fayl);
  for (;;) {
    if (faylBormi(yol.join(papka, "Cargo.toml"))) {
      const nisbiy = yol.relative(yol.join(papka, "src"), fayl);
      return nisbiy && !nisbiy.startsWith("..") && !yol.isAbsolute(nisbiy) ? papka : null;
    }
    const ota = yol.dirname(papka);
    if (ota === papka) return null;
    papka = ota;
  }
}

/** Ko'rsatma (hover) matni. */
function korsatmaMatni(soz, lugat) {
  const rust = lugat[soz];
  if (!rust) return null;
  return `**${soz}** — Rust'da \`${rust}\``;
}

module.exports = { tekshirNatijasi, terminalBuyrugi, korsatmaMatni, loyihaIldizi };
