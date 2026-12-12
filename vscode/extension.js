"use strict";
const vscode = require("vscode");
const cp = require("child_process");
const fs = require("fs");
const { tekshirNatijasi, terminalBuyrugi, korsatmaMatni, loyihaIldizi } = require("./yordamchi");
const lugat = require("./lugat.json");

const TIL = "uzrust";
let diagnostika;
let topilmadiDeyildi = false;
const kutishlar = new Map();

function sozlama() {
  const c = vscode.workspace.getConfiguration("uzrust");
  return { yol: c.get("yol") || "uzrust", tekshirish: c.get("tekshirish", true) };
}

function dasturTopilmadi() {
  if (topilmadiDeyildi) return;
  topilmadiDeyildi = true;
  vscode.window
    .showErrorMessage(
      "`uzrust` dasturi topilmadi. O'rnating: cargo install --git https://github.com/Eldorbek94/uzrust " +
        "yoki sozlamalarda `uzrust.yol` ni ko'rsating.",
      "Sozlamalarni ochish",
    )
    .then((t) => {
      if (t) vscode.commands.executeCommand("workbench.action.openSettings", "uzrust.yol");
    });
}

// ---------- xatolarni tekshirish ----------
function tekshir(hujjat) {
  if (hujjat.languageId !== TIL || !sozlama().tekshirish) return;
  const { yol } = sozlama();
  const jarayon = cp.spawn(yol, ["tekshir", "-", "--qisqa"], { windowsHide: true });
  let chiqish = "";
  jarayon.stdout.on("data", (d) => (chiqish += d));
  jarayon.on("error", (x) => {
    if (x.code === "ENOENT") dasturTopilmadi();
  });
  jarayon.on("close", () => {
    const natija = tekshirNatijasi(chiqish);
    if (!natija) {
      diagnostika.delete(hujjat.uri);
      return;
    }
    const n = Math.min(natija.qator, hujjat.lineCount) - 1;
    const qator = hujjat.lineAt(n);
    const oraliq = new vscode.Range(n, qator.firstNonWhitespaceCharacterIndex, n, Math.max(qator.text.length, 1));
    const d = new vscode.Diagnostic(oraliq, natija.xabar, vscode.DiagnosticSeverity.Error);
    d.source = "uzrust";
    diagnostika.set(hujjat.uri, [d]);
  });
  jarayon.stdin.on("error", () => {});
  jarayon.stdin.end(hujjat.getText());
}

function kechiktirib(hujjat) {
  const k = hujjat.uri.toString();
  clearTimeout(kutishlar.get(k));
  kutishlar.set(k, setTimeout(() => tekshir(hujjat), 400));
}

// ---------- buyruqlar ----------
async function joriyFayl() {
  const m = vscode.window.activeTextEditor;
  if (!m || m.document.languageId !== TIL) {
    vscode.window.showWarningMessage("Avval .uzrs faylni oching.");
    return null;
  }
  if (m.document.isUntitled) {
    vscode.window.showWarningMessage("Faylni avval saqlang (.uzrs kengaytmasi bilan).");
    return null;
  }
  await m.document.save();
  return m.document.uri.fsPath;
}

function terminal() {
  const bor = vscode.window.terminals.find((t) => t.name === "uzrust");
  return bor || vscode.window.createTerminal("uzrust");
}

function terminaldaIshga(buyruq, fayl) {
  const t = terminal();
  t.show(true);
  t.sendText(terminalBuyrugi(sozlama().yol, buyruq, fayl, process.platform === "win32"));
}

async function ishgaTushir(buyruq) {
  const fayl = await joriyFayl();
  if (!fayl) return;
  // Cargo loyihasi ichidagi fayl: butun loyiha `uzrust ishga` bilan ishga tushiriladi
  const ildiz = loyihaIldizi(fayl, (f) => fs.existsSync(f));
  if (ildiz) {
    const t = terminal();
    t.show(true);
    t.sendText(`cd "${ildiz.replace(/"/g, '\\"')}"`);
    t.sendText(terminalBuyrugi(sozlama().yol, "ishga", null, process.platform === "win32"));
    return;
  }
  terminaldaIshga(buyruq, fayl);
}

async function rustKodiniKorsat() {
  const fayl = await joriyFayl();
  if (!fayl) return;
  cp.execFile(sozlama().yol, ["tarjima", fayl], { windowsHide: true }, async (x, chiqish, xatoChiqish) => {
    if (x && x.code === "ENOENT") return dasturTopilmadi();
    if (x) return vscode.window.showErrorMessage(xatoChiqish || String(x));
    const hujjat = await vscode.workspace.openTextDocument({ language: "rust", content: chiqish });
    vscode.window.showTextDocument(hujjat, vscode.ViewColumn.Beside);
  });
}

// ---------- ko'rsatma va to'ldirish ----------
const korsatma = {
  provideHover(hujjat, joy) {
    const oraliq = hujjat.getWordRangeAtPosition(joy);
    if (!oraliq) return;
    const matn = korsatmaMatni(hujjat.getText(oraliq), lugat);
    if (matn) return new vscode.Hover(new vscode.MarkdownString(matn), oraliq);
  },
};

const toldirish = {
  provideCompletionItems() {
    return Object.entries(lugat).map(([uz, rust]) => {
      const t = new vscode.CompletionItem(uz, vscode.CompletionItemKind.Keyword);
      t.detail = `Rust: ${rust}`;
      return t;
    });
  },
};

function activate(ctx) {
  diagnostika = vscode.languages.createDiagnosticCollection("uzrust");
  ctx.subscriptions.push(
    diagnostika,
    vscode.commands.registerCommand("uzrust.talqin", () => ishgaTushir("talqin")),
    vscode.commands.registerCommand("uzrust.ishga", () => ishgaTushir("ishga")),
    vscode.commands.registerCommand("uzrust.tarjima", rustKodiniKorsat),
    vscode.commands.registerCommand("uzrust.muloqot", () => terminaldaIshga("muloqot")),
    vscode.languages.registerHoverProvider(TIL, korsatma),
    vscode.languages.registerCompletionItemProvider(TIL, toldirish),
    vscode.workspace.onDidOpenTextDocument(tekshir),
    vscode.workspace.onDidChangeTextDocument((e) => kechiktirib(e.document)),
    vscode.workspace.onDidCloseTextDocument((h) => diagnostika.delete(h.uri)),
    vscode.workspace.onDidChangeConfiguration((e) => {
      if (e.affectsConfiguration("uzrust")) {
        topilmadiDeyildi = false;
        vscode.workspace.textDocuments.forEach(tekshir);
      }
    }),
  );
  vscode.workspace.textDocuments.forEach(tekshir);
}

function deactivate() {}

module.exports = { activate, deactivate };
