import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import init, { simular, simular_produto, ErroCampo, limite_fgc, limite_isencao_custodia_selic } from "../src/wasm/motor_wasm.js";

await init({ module_or_path: await readFile(new URL("../src/wasm/motor_wasm_bg.wasm", import.meta.url)) });

test("A ponte transporta os limites das tabelas para os avisos", () => {
  assert.equal(limite_fgc(), 250000);
  assert.equal(limite_isencao_custodia_selic(), 10000);
});

function carteira(campos = {}) {
  const c = { produto: "cdb", indice: "prefixado", valor: "10000", aporte: "", prazo: "12", unidade: "meses", inicio: "", fim: "", taxa: "12", cdi: "13,65", ipca: "4,5", selic: "15", tr: "0", mensal: true, ...campos };
  return simular_produto(c.produto,c.indice,c.valor,c.aporte,c.prazo,c.unidade,c.inicio,c.fim,c.taxa,c.cdi,c.ipca,c.selic,c.tr,c.mensal);
}

test("Fase 1c transporta indexadores equivalentes e identifica apenas referências idênticas", () => {
  for(const [campos,indexador,igual] of [
    [{}, "prefixado", undefined],
    [{indice:"cdi",taxa:"100"}, "cdi", "cdb"],
    [{indice:"cdi",taxa:"110"}, "cdi", undefined],
    [{indice:"cdi_mais",taxa:"2"}, "cdi_mais", undefined],
    [{indice:"ipca_mais",taxa:"6"}, "ipca_mais", undefined],
    [{produto:"tesouro_selic",indice:"selic_mais",taxa:"0"}, "cdi", "tesouro_selic"],
    [{produto:"tesouro_selic",indice:"selic_mais",taxa:"1"}, "cdi", undefined],
    [{produto:"poupanca",indice:"poupanca"}, "cdi", "poupanca"],
  ]) {
    const r=carteira(campos);
    try {
      assert.equal(r.equivalente_indexador,indexador);
      assert.equal(r.referencia_igual,igual);
      assert.ok(Number.isFinite(r.equivalente));
      if(indexador==="prefixado")assert.ok(Math.abs(r.equivalente-9.9)<1e-8);
      const ids=[];
      for(let i=0;i<r.comparacoes_len();i++){const c=r.comparacao(i);try{ids.push(c.id);}finally{c.free();}}
      assert.deepEqual(ids,["poupanca","tesouro_selic","cdb"]);
    } finally {r.free();}
  }
});

test("Fase 1b preserva A a K, sem aportes", () => {
  for (const [indice,taxa,valor,dias,liquido,produto] of [
    ["prefixado","12","10000","365",10990,"cdb"],
    ["cdi","100","5000","180",5252.39,"cdb"],
    ["cdi","110","20000","720",25280.05,"cdb"],
    ["cdi_mais","2","8000","721",10304.70,"cdb"],
    ["ipca_mais","6","15000","1095",19579.13,"cdb"],
    ["cdi","90","10000","365",11220.54,"lci"],
    ["prefixado","12","10000","20",10032.34,"cdb"],
    ["prefixado","12","10000","181",10462.46,"cdb"],
    ["prefixado","12","10000","360",10946.10,"cdb"],
    ["prefixado","12","10000","361",10978.53,"cdb"],
    ["prefixado","12","10000","30",10072.53,"cdb"],
  ]) {
    const r=carteira({indice,taxa,valor,prazo:dias,unidade:"dias",produto});
    try { assert.ok(Math.abs(r.liquido-liquido)<0.01, `${indice}, dia ${dias}: ${r.liquido}`); } finally { r.free(); }
  }
});

test("Fase 1b confere L, M, N, O e P com WASM real", () => {
  for(const [campos,liquido] of [
    [{valor:"1000",aporte:"100"},2250.35],
    [{valor:"5000",aporte:"500",prazo:"24"},18730.55],
    [{produto:"poupanca",indice:"poupanca"},10616.78],
    [{produto:"poupanca",indice:"poupanca",tr:"0,1"},10744.88],
    [{produto:"poupanca",indice:"poupanca",selic:"8"},10560],
  ]) {
    const r=carteira(campos);
    try {
      assert.ok(Math.abs(r.liquido-liquido)<0.01, `${r.liquido} ≠ ${liquido}`);
      const ultimo=r.ponto(r.pontos_len()-1);
      try {
        assert.equal(ultimo.bruto,r.bruto); assert.equal(ultimo.aplicado,r.aplicado);
        assert.ok(Math.abs(ultimo.liquido-r.liquido)<0.01);
        for(const [i,valor] of [ultimo.poupanca,ultimo.tesouro_selic,ultimo.cdb].entries()) {
          const comparacao=r.comparacao(i);
          try{assert.ok(Math.abs(valor-comparacao.liquido)<0.01);}finally{comparacao.free();}
        }
      } finally { ultimo.free(); }
      assert.equal(r.comparacoes_len(),3);
    } finally { r.free(); }
  }
});

test("Tesouro Selic a 15%: carteira abaixo e acima da isenção, sem deduzir custódia do IR", () => {
  for(const [valor,bruto,ir,custodia,liquido] of [
    ["8000",9200,210,0,8990],
    ["20000",23000,525,22.94,22452.06],
  ]) {
    const r=carteira({produto:"tesouro_selic",indice:"selic_mais",taxa:"0",valor});
    try {for(const [obtido,esperado] of [[r.bruto,bruto],[r.ir,ir],[r.custodia,custodia],[r.liquido,liquido]])assert.ok(Math.abs(obtido-esperado)<0.01,`${obtido} ≠ ${esperado}`);}finally{r.free();}
  }
});

test("Fase 1b libera resultados repetidos e preserva erros de produto/datas/aporte", () => {
  for(let i=0;i<100;i++){const r=carteira({valor:String(1000+i)});try{assert.ok(r.liquido>1000);}finally{r.free();}}
  for(const [campos,campo] of [
    [{aporte:"100",unidade:"dias",prazo:"365"},"aporte"],
    [{produto:"lci",indice:"cdi_mais"},"geral"],
    [{unidade:"datas",inicio:"2026-02-30",fim:"2027-01-01"},"data_inicio"],
    [{unidade:"datas",inicio:"2026-01-01",fim:"2025-01-01"},"data_fim"],
  ]) assert.throws(()=>carteira(campos),e=>{try{assert.equal(e.campo,campo);return true;}finally{e.free();}});
});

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
