#!/usr/bin/env node
// src/lugat.rs dan lug'at va rang berish grammatikasini yaratadi.
// Ishlatish: node scripts/lugatdan.js   (vscode/ papkasida)
"use strict";
const fs = require("fs");
const path = require("path");

const ildiz = path.join(__dirname, "..");
const lugatRs = fs.readFileSync(path.join(ildiz, "..", "src", "lugat.rs"), "utf8");
const juftlar = [...lugatRs.matchAll(/\("([^"]+)", "([^"]+)"\)/g)].map((m) => [m[1], m[2]]);
if (juftlar.length === 0) throw new Error("lugat.rs da so'z topilmadi");

// Rust so'zlari bo'yicha toifalar
const TOIFA = {
  boshqaruv: ["if", "else", "while", "for", "in", "loop", "break", "continue", "return", "match", "await"],
  elon: ["fn", "let", "mut", "const", "static", "struct", "enum", "impl", "trait", "pub", "use", "mod", "type",
    "where", "ref", "move", "async", "unsafe", "crate", "super", "extern", "dyn", "as"],
  doimiy: ["true", "false"],
  ozi: ["self", "Self"],
  tur: ["String", "Vec", "Option", "Result", "Box", "HashMap"],
  variant: ["Some", "None", "Ok", "Err"],
};

function sozlar(rust) {
  const uz = juftlar.filter(([, r]) => rust.includes(r)).map(([u]) => u);
  return [...new Set([...uz, ...rust])];
}
const toifa = (nom) => `\\b(?:${sozlar(TOIFA[nom]).join("|")})\\b`;

const PRIMITIV = ["i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128", "usize",
  "f32", "f64", "bool", "char", "str"];

const grammatika = {
  $schema: "https://raw.githubusercontent.com/martinring/tmlanguage/master/tmlanguage.json",
  name: "uzrust",
  scopeName: "source.uzrust",
  comment: "Avtomatik yaratilgan: scripts/lugatdan.js. Qo'lda tahrirlamang.",
  patterns: [
    { include: "#izohlar" },
    { include: "#atributlar" },
    { include: "#satrlar" },
    { include: "#belgilar" },
    { include: "#sonlar" },
    { include: "#funksiya_elon" },
    { include: "#tur_elon" },
    { include: "#makroslar" },
    { include: "#kalitlar" },
    { include: "#turlar" },
    { include: "#chaqiruvlar" },
    { include: "#operatorlar" },
  ],
  repository: {
    izohlar: {
      patterns: [
        { name: "comment.line.documentation.uzrust", match: "//[/!].*$" },
        { name: "comment.line.double-slash.uzrust", match: "//.*$" },
        { name: "comment.block.uzrust", begin: "/\\*", end: "\\*/", patterns: [{ include: "#izohlar" }] },
      ],
    },
    atributlar: {
      name: "meta.attribute.uzrust",
      begin: "#!?\\[",
      end: "\\]",
      patterns: [{ include: "#satrlar" }, { match: "\\b\\w+\\b", name: "entity.other.attribute-name.uzrust" }],
    },
    satrlar: {
      patterns: [
        {
          name: "string.quoted.double.raw.uzrust",
          begin: '(?:\\b[bc])?\\br(#*)"',
          end: '"\\1',
        },
        {
          name: "string.quoted.double.uzrust",
          begin: '(?:\\b[bc])?"',
          end: '"',
          patterns: [{ include: "#escape" }, { include: "#format" }],
        },
      ],
    },
    escape: { name: "constant.character.escape.uzrust", match: "\\\\(?:[nrt0\\\\'\"]|x[0-9a-fA-F]{2}|u\\{[0-9a-fA-F]{1,6}\\})" },
    format: { name: "constant.other.placeholder.uzrust", match: "\\{\\{|\\}\\}|\\{[\\w.]*(?::[^}]*)?\\}" },
    belgilar: {
      patterns: [
        {
          name: "string.quoted.single.uzrust",
          match: "(?:\\bb)?'(?:\\\\(?:[nrt0\\\\'\"]|x[0-9a-fA-F]{2}|u\\{[0-9a-fA-F]{1,6}\\})|[^\\\\'])'",
        },
        { name: "storage.modifier.lifetime.uzrust", match: "'\\w+\\b(?!')" },
      ],
    },
    sonlar: {
      patterns: [
        { name: "constant.numeric.hex.uzrust", match: "\\b0x[0-9a-fA-F_]+(?:[iu](?:8|16|32|64|128|size))?\\b" },
        { name: "constant.numeric.binary.uzrust", match: "\\b0b[01_]+(?:[iu](?:8|16|32|64|128|size))?\\b" },
        { name: "constant.numeric.octal.uzrust", match: "\\b0o[0-7_]+(?:[iu](?:8|16|32|64|128|size))?\\b" },
        {
          name: "constant.numeric.float.uzrust",
          match: "\\b\\d[\\d_]*(?:\\.\\d[\\d_]*(?:[eE][+-]?\\d+)?(?:f32|f64)?|[eE][+-]?\\d+(?:f32|f64)?|f32|f64)\\b",
        },
        { name: "constant.numeric.integer.uzrust", match: "\\b\\d[\\d_]*(?:[iu](?:8|16|32|64|128|size))?\\b" },
      ],
    },
    funksiya_elon: {
      match: `\\b(${sozlar(["fn"]).join("|")})\\s+(r#)?([\\p{L}_][\\p{L}\\p{N}_]*)`,
      captures: {
        1: { name: "keyword.other.fn.uzrust" },
        3: { name: "entity.name.function.uzrust" },
      },
    },
    tur_elon: {
      match: `\\b(${sozlar(["struct", "enum", "trait", "type"]).join("|")})\\s+([\\p{L}_][\\p{L}\\p{N}_]*)`,
      captures: {
        1: { name: "keyword.declaration.uzrust" },
        2: { name: "entity.name.type.uzrust" },
      },
    },
    makroslar: {
      match: "\\b([\\p{L}_][\\p{L}\\p{N}_]*!)(?=\\s*[(\\[{])",
      name: "entity.name.function.macro.uzrust",
    },
    kalitlar: {
      patterns: [
        { name: "keyword.control.uzrust", match: toifa("boshqaruv") },
        { name: "keyword.other.uzrust", match: toifa("elon") },
        { name: "constant.language.bool.uzrust", match: toifa("doimiy") },
        { name: "variable.language.self.uzrust", match: toifa("ozi") },
        { name: "support.constant.variant.uzrust", match: toifa("variant") },
      ],
    },
    turlar: {
      patterns: [
        { name: "support.type.std.uzrust", match: toifa("tur") },
        { name: "storage.type.primitive.uzrust", match: `\\b(?:${PRIMITIV.join("|")})\\b` },
        { name: "entity.name.type.uzrust", match: "\\b\\p{Lu}[\\p{L}\\p{N}_]*\\b" },
      ],
    },
    chaqiruvlar: {
      match: "\\b([\\p{L}_][\\p{L}\\p{N}_]*)(?=\\s*(?:::<.*?>)?\\s*\\()",
      captures: { 1: { name: "entity.name.function.uzrust" } },
    },
    operatorlar: {
      patterns: [
        { name: "keyword.operator.comparison.uzrust", match: "==|!=|<=|>=" },
        { name: "keyword.operator.logical.uzrust", match: "&&|\\|\\||!" },
        { name: "keyword.operator.arrow.uzrust", match: "->|=>" },
        { name: "keyword.operator.range.uzrust", match: "\\.\\.=?" },
        { name: "keyword.operator.assignment.uzrust", match: "[+\\-*/%^&|]?=" },
        { name: "keyword.operator.arithmetic.uzrust", match: "[+\\-*/%]" },
        { name: "keyword.operator.namespace.uzrust", match: "::" },
      ],
    },
  },
};

fs.writeFileSync(path.join(ildiz, "syntaxes", "uzrust.tmLanguage.json"), JSON.stringify(grammatika, null, 2) + "\n");
fs.writeFileSync(
  path.join(ildiz, "lugat.json"),
  JSON.stringify(Object.fromEntries(juftlar), null, 2) + "\n",
);
console.log(`${juftlar.length} ta so'z: syntaxes/uzrust.tmLanguage.json va lugat.json yaratildi`);
