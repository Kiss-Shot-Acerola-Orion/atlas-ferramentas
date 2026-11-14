import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import init, { simular, ErroCampo } from "../src/wasm/motor_wasm.js";

await init({ module_or_path: await readFile(new URL("../src/wasm/motor_wasm_bg.wasm", import.meta.url)) });

test("WASM preserva os casos A, F e G", () => {
  for (const [campos, esperado] of [
    [["10.000,00", "1", "anos", "prefixado", "12", "", "4,5", false], 10990],
    [["10000", "365", "dias", "cdi", "90", "13,65", "4,5", true], 11220.54],
    [["10000", "20", "dias", "prefixado", "12", "", "4,5", false], 10032.34],
  ]) {
    const resultado = simular(...campos);
    try {
      assert.ok(Math.abs(resultado.liquido - esperado) <= 0.01);
    } finally {
      resultado.free();
    }
  }
});

test("WASM devolve erros estruturados para campos vazios e números extremos", () => {
  for (const [campos, campo] of [
    [["", "1", "anos", "prefixado", "12", "", "4,5", false], "valor"],
    [["10000", "1", "anos", "cdi", "10000", "-99", "4,5", false], "taxa"],
    [["10000", "100", "anos", "prefixado", "12", "", "1" + "0".repeat(308), false], "geral"],
    [["10000", "1", "semanas", "prefixado", "12", "", "4,5", false], "prazo"],
    [["10000", "1", "anos", "desconhecido", "12", "", "4,5", false], "geral"],
  ]) {
    assert.throws(() => simular(...campos), (erro) => {
      assert.ok(erro instanceof ErroCampo);
      try {
        assert.equal(erro.campo, campo);
        assert.ok(erro.mensagem.length > 0);
      } finally {
        erro.free();
      }
      return true;
    });
  }
});
