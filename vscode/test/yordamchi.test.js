"use strict";
const test = require("node:test");
const assert = require("node:assert");
const { tekshirNatijasi, terminalBuyrugi, korsatmaMatni } = require("../yordamchi");

test("tekshir natijasini o'qish", () => {
  assert.deepStrictEqual(tekshirNatijasi("2\t`;` kutilgan edi\n"), { qator: 2, xabar: "`;` kutilgan edi" });
  assert.strictEqual(tekshirNatijasi(""), null);
  assert.deepStrictEqual(tekshirNatijasi("0\tx"), { qator: 1, xabar: "x" });
});

test("terminal buyrug'i", () => {
  assert.strictEqual(terminalBuyrugi("uzrust", "talqin", "/a b/c.uzrs", false), 'uzrust talqin "/a b/c.uzrs"');
  assert.strictEqual(
    terminalBuyrugi("C:\\Program Files\\uzrust.exe", "talqin", "C:\\x.uzrs", true),
    '& "C:\\Program Files\\uzrust.exe" talqin "C:\\x.uzrs"',
  );
  assert.strictEqual(terminalBuyrugi("uzrust", "muloqot", null, false), "uzrust muloqot");
});

test("ko'rsatma matni", () => {
  assert.strictEqual(korsatmaMatni("agar", { agar: "if" }), "**agar** — Rust'da `if`");
  assert.strictEqual(korsatmaMatni("x", { agar: "if" }), null);
});

test("loyihaIldizi: src/ ichidagi fayl loyihaga tegishli", () => {
  const { loyihaIldizi } = require("../yordamchi");
  const path = require("path").posix;
  const bor = (f) => f === "/uy/sayt/Cargo.toml" || f === "/uy/Cargo.toml";
  assert.equal(loyihaIldizi("/uy/sayt/src/asosiy.uzrs", bor, path), "/uy/sayt");
  assert.equal(loyihaIldizi("/uy/sayt/src/sahifa/mod.uzrs", bor, path), "/uy/sayt");
  // Cargo.toml bor, lekin fayl src/ da emas
  assert.equal(loyihaIldizi("/uy/misollar/salom.uzrs", bor, path), null);
  assert.equal(loyihaIldizi("/boshqa/a.uzrs", () => false, path), null);
});
