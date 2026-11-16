// Fotografia manual do SGS/BCB consultada em 14/11/2026. Sem requisições no app.
// Datas posteriores a esta consulta foram descartadas (em especial na série 432).
export const DATA_CONSULTA = "14/11/2026";
export const INDICADORES = {
  selic: { valor: "13,75", data: "14/11/2026", rotulo: "Selic esperada (% ao ano)", serie: 432, fonte: "https://api.bcb.gov.br/dados/serie/bcdata.sgs.432/dados?formato=json&dataInicial=01/11/2026&dataFinal=14/11/2026" },
  cdi: { valor: "13,65", data: "12/11/2026", rotulo: "CDI esperado (% ao ano)", serie: 4389, fonte: "https://api.bcb.gov.br/dados/serie/bcdata.sgs.4389/dados/ultimos/3?formato=json" },
  ipca: { valor: "4,63", data: "01/10/2026", rotulo: "IPCA esperado (% ao ano)", serie: 13522, fonte: "https://api.bcb.gov.br/dados/serie/bcdata.sgs.13522/dados/ultimos/3?formato=json", nota: "IPCA acumulado em 12 meses; a data identifica o mês da série, não o dia de divulgação." },
  tr: { valor: "0,1691", data: "12/11/2026", rotulo: "TR esperada (% ao mês)", serie: 226, fonte: "https://api.bcb.gov.br/dados/serie/bcdata.sgs.226/dados/ultimos/3?formato=json", nota: "TR mensal do período iniciado nesta data; suposta constante para a simulação." },
} as const;
export type IndicadorId = keyof typeof INDICADORES;
