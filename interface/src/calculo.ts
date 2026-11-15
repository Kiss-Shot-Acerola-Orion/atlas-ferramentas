import { simular_produto, ErroCampo, type ResultadoCarteira } from "./wasm/motor_wasm.js";

export interface Campos { produto: string; indice: string; valor: string; aporte: string; prazo: string; unidade: string; inicio: string; fim: string; taxa: string; cdi: string; ipca: string; selic: string; tr: string; ipcaMensal: boolean }
export interface Ponto { dia: number; aplicado: number; bruto: number; rendimento: number; liquido:number; poupanca:number; tesouro_selic:number; cdb:number }
export interface Comparacao { id: string; nome: string; liquido: number; diferenca: number }
const NUMEROS = ["dias", "aplicado", "bruto", "rendimento", "iof", "ir", "ir_efetivo", "custodia", "liquido", "taxa_efetiva", "rentabilidade_periodo", "rentabilidade_ano", "rentabilidade_mes", "inflacao_periodo", "ganho_real", "poder_de_compra", "cdi_acumulado"] as const;
export type Dados = Record<typeof NUMEROS[number], number> & { aviso?: string; equivalente?: number; equivalente_cdi: boolean; equivalente_indexador: string; equivalente_isento: boolean; referencia_igual?: string; pontos: Ponto[]; comparacoes: Comparacao[] };
export type Calculo = { resultado: Dados; erro?: never } | { resultado?: never; erro: { campo: string; mensagem: string } };

function copiar(r: ResultadoCarteira): Dados {
  const dados = Object.fromEntries(NUMEROS.map(chave => [chave, r[chave]])) as Record<typeof NUMEROS[number], number>;
  const pontos: Ponto[] = [], comparacoes: Comparacao[] = [];
  for (let i = 0; i < r.pontos_len(); i++) {
    const p = r.ponto(i)!;
    try { pontos.push({ dia: p.dia, aplicado: p.aplicado, bruto: p.bruto, rendimento: p.rendimento, liquido:p.liquido, poupanca:p.poupanca, tesouro_selic:p.tesouro_selic, cdb:p.cdb }); } finally { p.free(); }
  }
  for (let i = 0; i < r.comparacoes_len(); i++) {
    const c = r.comparacao(i)!;
    try { comparacoes.push({ id: c.id, nome: c.nome, liquido: c.liquido, diferenca: c.diferenca }); } finally { c.free(); }
  }
  return { ...dados, pontos, comparacoes, aviso: r.aviso, equivalente: r.equivalente, equivalente_cdi: r.equivalente_cdi, equivalente_indexador: r.equivalente_indexador, referencia_igual: r.referencia_igual, equivalente_isento: r.equivalente_isento };
}

export function calcular(c: Campos): Calculo {
  try {
    const r = simular_produto(c.produto, c.indice, c.valor, c.aporte, c.prazo, c.unidade, c.inicio, c.fim, c.taxa, c.cdi, c.ipca, c.selic, c.tr, c.ipcaMensal);
    try { return { resultado: copiar(r) }; } finally { r.free(); }
  } catch (e) {
    if (e instanceof ErroCampo) {
      try { return { erro: { campo: e.campo, mensagem: e.mensagem } }; } finally { e.free(); }
    }
    console.error(e);
    return { erro: { campo: "geral", mensagem: "Não foi possível calcular. Confira os campos." } };
  }
}
