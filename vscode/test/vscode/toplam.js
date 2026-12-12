"use strict";
const assert = require("assert");
const path = require("path");
const vscode = require("vscode");

const kut = (ms) => new Promise((r) => setTimeout(r, ms));

async function shartniKut(f, ms = 15000) {
  const tugash = Date.now() + ms;
  while (Date.now() < tugash) {
    const r = await f();
    if (r) return r;
    await kut(200);
  }
  return f();
}

async function run() {
  const yol = path.join(process.env.UZRUST_NAMUNA, "xato.uzrs");
  const hujjat = await vscode.workspace.openTextDocument(yol);
  const muharrir = await vscode.window.showTextDocument(hujjat);
  assert.strictEqual(hujjat.languageId, "uzrust", "til aniqlanmadi");
  console.log("✓ .uzrs fayli uzrust tili sifatida ochildi");

  // 1) Sintaksis xatosi qizil chiziq bilan ko'rsatiladi
  const xatolar = await shartniKut(() => {
    const d = vscode.languages.getDiagnostics(hujjat.uri);
    return d.length ? d : null;
  });
  assert.ok(xatolar && xatolar.length === 1, "diagnostika chiqmadi");
  assert.match(xatolar[0].message, /`;` kutilgan/);
  assert.strictEqual(xatolar[0].range.start.line, 1);
  console.log(`✓ xato ko'rsatildi: ${xatolar[0].range.start.line + 1}-qator: ${xatolar[0].message}`);

  // 2) Xato tuzatilsa, chiziq yo'qoladi
  await muharrir.edit((e) => e.insert(new vscode.Position(1, 18), ";"));
  const toza = await shartniKut(() => vscode.languages.getDiagnostics(hujjat.uri).length === 0);
  assert.ok(toza, "tuzatilgandan keyin ham xato qoldi");
  console.log("✓ xato tuzatilgach, qizil chiziq yo'qoldi");

  // 3) Ko'rsatma (hover)
  const hover = await vscode.commands.executeCommand("vscode.executeHoverProvider", hujjat.uri, new vscode.Position(2, 5));
  const matn = hover.flatMap((h) => h.contents.map((c) => c.value || c)).join(" ");
  assert.match(matn, /agar.*Rust'da `if`/);
  console.log(`✓ ko'rsatma: ${matn}`);

  // 4) So'z to'ldirish
  const toldirish = await vscode.commands.executeCommand("vscode.executeCompletionItemProvider", hujjat.uri, new vscode.Position(3, 8));
  const nomlar = toldirish.items.map((i) => (typeof i.label === "string" ? i.label : i.label.label));
  assert.ok(nomlar.includes("moslash"), "to'ldirishda `moslash` yo'q");
  assert.ok(nomlar.includes("asosiy"), "snippet `asosiy` yo'q");
  console.log("✓ to'ldirish: kalit so'zlar va snippetlar bor");

  // 5) Buyruqlar ro'yxatdan o'tgan
  const buyruqlar = await vscode.commands.getCommands(true);
  for (const b of ["uzrust.talqin", "uzrust.ishga", "uzrust.tarjima", "uzrust.muloqot"]) {
    assert.ok(buyruqlar.includes(b), `${b} buyrug'i yo'q`);
  }
  console.log("✓ 4 ta buyruq ro'yxatdan o'tgan");

  // 6) "Rust kodini ko'rsatish" yangi oynada Rust kodini ochadi
  await vscode.commands.executeCommand("uzrust.tarjima");
  const rust = await shartniKut(() => vscode.workspace.textDocuments.find((d) => d.languageId === "rust"));
  assert.ok(rust, "Rust hujjati ochilmadi");
  assert.match(rust.getText(), /fn main\(\) \{\n {4}let x = 5;\n {4}if x > 3/);
  console.log("✓ Rust kodi ko'rsatildi");

  // 7) Ishga tushirish terminal ochadi
  await vscode.window.showTextDocument(hujjat);
  await vscode.commands.executeCommand("uzrust.talqin");
  const terminal = await shartniKut(() => vscode.window.terminals.find((t) => t.name === "uzrust"));
  assert.ok(terminal, "terminal ochilmadi");
  console.log("✓ ▶ buyrug'i `uzrust` terminalini ochdi");

  // namuna faylni asl holiga qaytaramiz
  await muharrir.edit((e) => e.delete(new vscode.Range(1, 18, 1, 19)));
  await hujjat.save();
}

module.exports = { run };
