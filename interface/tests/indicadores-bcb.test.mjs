import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import {
  coletarIndicadoresBcb,
  dataBrParaIso,
  escolherRegistroRecente,
  formatarValorBr,
  indicadoresIguais,
  subtrairDiasBr,
  urlSerieBcb,
  validarPacoteIndicadores,
} from "../../scripts/lib/indicadores-bcb.mjs";

test("dados/indicadores.json atual passa na validação", async () => {
  const texto = await readFile(new URL("../../dados/indicadores.json", import.meta.url), "utf8");
  const dados = JSON.parse(texto);
  assert.equal(validarPacoteIndicadores(dados), true);
});

test("datas brasileiras são convertidas e validadas corretamente", () => {
  assert.equal(dataBrParaIso("14/11/2026"), "2026-11-14");
  assert.equal(dataBrParaIso("29/02/2024"), "2024-02-29");
  assert.equal(dataBrParaIso("29/02/2026"), null);
  assert.equal(dataBrParaIso("31/04/2026"), null);
  assert.equal(dataBrParaIso("2026-11-14"), null);
  assert.equal(subtrairDiasBr("14/11/2026", 30), "15/10/2026");
});

test("Selic descarta datas futuras e escolhe o registro mais recente válido", () => {
  const registros = [
    { data: "10/11/2026", valor: "13.50" },
    { data: "14/11/2026", valor: "13.75" },
    { data: "20/11/2026", valor: "14.25" }, // data futura: deve ser descartada
  ];
  const escolhido = escolherRegistroRecente("selic", registros, "14/11/2026");
  assert.deepEqual(escolhido, { data: "14/11/2026", valor: "13,75" });
});

test("valores fora da faixa ou respostas vazias são recusados", () => {
  assert.throws(() => escolherRegistroRecente("selic", [], "14/11/2026"));
  assert.throws(() => escolherRegistroRecente("selic", [{ data: "14/11/2026", valor: "-1" }], "14/11/2026"));
  assert.throws(() => escolherRegistroRecente("cdi", [{ data: "14/11/2026", valor: "150" }], "14/11/2026"));
  assert.throws(() => escolherRegistroRecente("tr", [{ data: "14/11/2026", valor: "-0.1" }], "14/11/2026"));
  assert.equal(formatarValorBr(-0.00001, 2, 2), "0,00");
  assert.equal(formatarValorBr(0.1691, 4, 4), "0,1691");
});

test("coletarIndicadoresBcb monta pacote completo e falha se uma série cair", async () => {
  const respostas = {
    432: [
      { data: "13/11/2026", valor: "13.75" },
      { data: "18/11/2026", valor: "14.00" },
    ],
    4389: [{ data: "13/11/2026", valor: "13.65" }],
    13522: [{ data: "01/10/2026", valor: "4.63" }],
    226: [{ data: "13/11/2026", valor: "0.1720" }],
  };

  const fetchSimulado = async (url) => {
    const m = /bcdata\.sgs\.(\d+)\//.exec(url);
    const serie = Number(m?.[1]);
    return {
      ok: true,
      status: 200,
      json: async () => respostas[serie],
    };
  };

  const pacote = await coletarIndicadoresBcb({ fetchFn: fetchSimulado, hojeBr: "14/11/2026" });
  assert.equal(validarPacoteIndicadores(pacote), true);
  assert.equal(pacote.consultado_em, "14/11/2026");
  assert.equal(pacote.indicadores.selic.valor, "13,75");
  assert.equal(pacote.indicadores.tr.valor, "0,1720");
  assert.ok(urlSerieBcb("selic", "14/11/2026").includes("dataFinal=14/11/2026"));

  const copiaMesmoConteudo = structuredClone(pacote);
  copiaMesmoConteudo.consultado_em = "15/11/2026";
  assert.equal(indicadoresIguais(pacote, copiaMesmoConteudo), true);

  const copiaAlterada = structuredClone(pacote);
  copiaAlterada.indicadores.cdi.valor = "13,40";
  assert.equal(indicadoresIguais(pacote, copiaAlterada), false);

  await assert.rejects(
    () =>
      coletarIndicadoresBcb({
        fetchFn: async (url) =>
          url.includes("4389")
            ? { ok: false, status: 503, json: async () => [] }
            : fetchSimulado(url),
        hojeBr: "14/11/2026",
      }),
    /HTTP 503/,
  );
});
