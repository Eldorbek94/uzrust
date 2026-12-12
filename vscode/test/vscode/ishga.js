// Kengaytmani haqiqiy VS Code ichida sinaydi: node test/vscode/ishga.js
"use strict";
const path = require("path");
const { runTests } = require("@vscode/test-electron");

(async () => {
  const ildiz = path.resolve(__dirname, "..", "..");
  const bin = path.resolve(ildiz, "..", "target", "release");
  try {
    await runTests({
      extensionDevelopmentPath: ildiz,
      extensionTestsPath: path.join(__dirname, "toplam.js"),
      launchArgs: [path.join(__dirname, "namuna"), "--disable-extensions", "--disable-gpu"],
      extensionTestsEnv: { PATH: `${bin}${path.delimiter}${process.env.PATH}` },
    });
  } catch (e) {
    console.error("VS Code testlari o'tmadi:", e);
    process.exit(1);
  }
})();
