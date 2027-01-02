// Gera docs/FUNCIONALIDADES.md e a copia do front a partir do registro.
// Uso: node docs/gerar-funcionalidades.mjs
import { readFileSync, writeFileSync } from "node:fs";
const txt = readFileSync(new URL("./funcionalidades.json", import.meta.url), "utf8");
const doc = JSON.parse(txt);
writeFileSync(new URL("../frontend/src/lib/funcionalidades.json", import.meta.url), txt);
const rows = doc.funcionalidades.map((f) =>
  "| " + [f.id, f.nome, f.modulo || "—", f.tela || "—", f.componente || "—", f.api || "—", f.estado].join(" | ") + " |");
const md = "# Funcionalidades do VerticeLab\n\n" +
  "Gerado de docs/funcionalidades.json (node docs/gerar-funcionalidades.mjs). Nao editar a mao.\n\n" +
  doc.regra + "\n\n" +
  "| id | nome | modulo | tela/hash | componente | API | estado |\n|---|---|---|---|---|---|---|\n" +
  rows.join("\n") + "\n";
writeFileSync(new URL("./FUNCIONALIDADES.md", import.meta.url), md);
console.log(doc.funcionalidades.length + " funcionalidades");
