// Prints the bit hashes of lib.rs's solve_hash, to compare with `sketch-solver-spike bits`.
import { readFileSync } from "node:fs";
const m = new WebAssembly.Module(readFileSync(process.argv[2]));
console.log("imports:", WebAssembly.Module.imports(m).length);
const { solve_hash } = new WebAssembly.Instance(m, {}).exports;
for (const w of [0, 1]) {
  const h = [...Array(7).keys()].map((k) => BigInt.asUintN(64, solve_hash(w, k)).toString(16).padStart(16, "0"));
  console.log("hash", ["ezpz", "own "][w], h.join(" "));
}
