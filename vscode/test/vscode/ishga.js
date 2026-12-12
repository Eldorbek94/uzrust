// Kengaytmani haqiqiy VS Code ichida sinaydi: node test/vscode/ishga.js
"use strict";
const fs = require("fs");
const os = require("os");
const path = require("path");
const { runTests } = require("@vscode/test-electron");

(async () => {
  const ildiz = path.resolve(__dirname, "..", "..");
  const bin = path.resolve(ildiz, "..", "target", "release");
  // Test faylni o'zgartiradi, shuning uchun namuna vaqtinchalik papkaga nusxalanadi
  const ishPapka = fs.mkdtempSync(path.join(os.tmpdir(), "uzrust-test-"));
  fs.cpSync(path.join(__dirname, "namuna"), ishPapka, { recursive: true });
  try {
    await runTests({
      extensionDevelopmentPath: ildiz,
      extensionTestsPath: path.join(__dirname, "toplam.js"),
      launchArgs: [ishPapka, "--disable-extensions", "--disable-gpu"],
      extensionTestsEnv: { PATH: `${bin}${path.delimiter}${process.env.PATH}`, UZRUST_NAMUNA: ishPapka },
    });
  } catch (e) {
    console.error("VS Code testlari o'tmadi:", e);
    process.exitCode = 1;
  } finally {
    fs.rmSync(ishPapka, { recursive: true, force: true });
  }
})();
