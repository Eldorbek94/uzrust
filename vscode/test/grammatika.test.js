// Rang berish grammatikasini VS Code dvigateli (vscode-textmate) bilan sinaydi.
"use strict";
const test = require("node:test");
const assert = require("node:assert");
const fs = require("fs");
const path = require("path");
const vsctm = require("vscode-textmate");
const oniguruma = require("vscode-oniguruma");

async function grammatika() {
  const wasm = fs.readFileSync(require.resolve("vscode-oniguruma/release/onig.wasm")).buffer;
  await oniguruma.loadWASM(wasm);
  const registry = new vsctm.Registry({
    onigLib: Promise.resolve({
      createOnigScanner: (s) => new oniguruma.OnigScanner(s),
      createOnigString: (s) => new oniguruma.OnigString(s),
    }),
    loadGrammar: async () => {
      const yol = path.join(__dirname, "..", "syntaxes", "uzrust.tmLanguage.json");
      return vsctm.parseRawGrammar(fs.readFileSync(yol, "utf8"), yol);
    },
  });
  return registry.loadGrammar("source.uzrust");
}

/** Har bir tokenni [matn, eng aniq scope] ko'rinishida qaytaradi. */
function tokenla(g, kod) {
  let holat = vsctm.INITIAL;
  const natija = [];
  for (const qator of kod.split("\n")) {
    const r = g.tokenizeLine(qator, holat);
    for (const t of r.tokens) {
      const matn = qator.slice(t.startIndex, t.endIndex);
      if (matn.trim()) natija.push([matn, t.scopes[t.scopes.length - 1]]);
    }
    holat = r.ruleStack;
  }
  return natija;
}

function scope(tokenlar, matn) {
  const t = tokenlar.find(([m]) => m === matn);
  assert.ok(t, `\`${matn}\` tokeni topilmadi: ${JSON.stringify(tokenlar)}`);
  return t[1];
}

test("kalit so'zlar, turlar va funksiyalar", async () => {
  const g = await grammatika();
  const t = tokenla(g, `funksiya asosiy() {
    deylik ozgar v: Vektor<i32> = Vektor::yangi();
    agar rost { qaytar; } aks { toxta; }
    har x ichida 0..10 { yozln!("{}", x); }
    moslash ozi.tur { Bor(n) => n, Yoq => 0 }
}`);
  assert.match(scope(t, "funksiya"), /^keyword/);
  assert.strictEqual(scope(t, "asosiy"), "entity.name.function.uzrust");
  assert.strictEqual(scope(t, "deylik"), "keyword.other.uzrust");
  assert.strictEqual(scope(t, "ozgar"), "keyword.other.uzrust");
  assert.strictEqual(scope(t, "Vektor"), "support.type.std.uzrust");
  assert.strictEqual(scope(t, "i32"), "storage.type.primitive.uzrust");
  assert.strictEqual(scope(t, "yangi"), "entity.name.function.uzrust");
  assert.strictEqual(scope(t, "agar"), "keyword.control.uzrust");
  assert.strictEqual(scope(t, "rost"), "constant.language.bool.uzrust");
  assert.strictEqual(scope(t, "har"), "keyword.control.uzrust");
  assert.strictEqual(scope(t, "ichida"), "keyword.control.uzrust");
  assert.strictEqual(scope(t, "yozln!"), "entity.name.function.macro.uzrust");
  assert.strictEqual(scope(t, "moslash"), "keyword.control.uzrust");
  assert.strictEqual(scope(t, "ozi"), "variable.language.self.uzrust");
  assert.strictEqual(scope(t, "Bor"), "support.constant.variant.uzrust");
});

test("satr, izoh, belgi va lifetime ichidagi so'zlar kalit so'z emas", async () => {
  const g = await grammatika();
  const t = tokenla(g, `deylik s = "agar o'zbek {nom:>5} \\n"; // agar izoh
/* toki
   har */ deylik c = 'a';
funksiya f<'ozi>(x: &'ozi str) {}`);
  assert.strictEqual(scope(t, "agar o'zbek "), "string.quoted.double.uzrust");
  assert.strictEqual(scope(t, "{nom:>5}"), "constant.other.placeholder.uzrust");
  assert.strictEqual(scope(t, "\\n"), "constant.character.escape.uzrust");
  assert.strictEqual(scope(t, "// agar izoh"), "comment.line.double-slash.uzrust");
  assert.strictEqual(scope(t, "   har "), "comment.block.uzrust");
  assert.strictEqual(scope(t, "'a'"), "string.quoted.single.uzrust");
  assert.strictEqual(scope(t, "'ozi"), "storage.modifier.lifetime.uzrust");
  // satrdan keyin oddiy kod yana to'g'ri rang oladi
  assert.strictEqual(tokenla(g, `"x"; agar`).pop()[1], "keyword.control.uzrust");
});

test("sonlar, atributlar va tur e'lonlari", async () => {
  const g = await grammatika();
  const t = tokenla(g, `#[derive(Debug)]
tuzilma Nuqta { x: f64 }
deylik a = 3.14; deylik b = 0xFF; deylik c = 1_000u32;`);
  assert.strictEqual(scope(t, "derive"), "entity.other.attribute-name.uzrust");
  assert.strictEqual(scope(t, "tuzilma"), "keyword.declaration.uzrust");
  assert.strictEqual(scope(t, "Nuqta"), "entity.name.type.uzrust");
  assert.strictEqual(scope(t, "3.14"), "constant.numeric.float.uzrust");
  assert.strictEqual(scope(t, "0xFF"), "constant.numeric.hex.uzrust");
  assert.strictEqual(scope(t, "1_000u32"), "constant.numeric.integer.uzrust");
});

test("lug'atdagi har bir so'z grammatikada bor", async () => {
  const g = await grammatika();
  const lugat = require("../lugat.json");
  const tekin = ["asosiy", "yangi", "dan", "uzunlik", "qosh", "bosh_mi", "takror", "nusxa", "satrga", "och", "yig",
    "yigindi", "bormi", "kiritish", "olish", "yoz", "yozln", "xatoyoz", "shakl", "vektor", "vahima", "tasdiq",
    "tasdiq_teng", "Ozi"];
  for (const soz of Object.keys(lugat)) {
    if (tekin.includes(soz)) continue; // metod/makro/funksiya nomlari umumiy qoidalar bilan ranglanadi
    const [[, s]] = tokenla(g, soz);
    assert.ok(!s.startsWith("source"), `\`${soz}\` grammatikada yo'q`);
  }
});
