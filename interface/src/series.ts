import type { Dados, Ponto } from "./calculo";
export interface Serie { id:string; campo:keyof Ponto; nome:string; cor:string; marca:string; forma:string; liquido:number; diferenca:number; principal:boolean }
const referencias = [
  {id:"poupanca",campo:"poupanca",nome:"Poupança",cor:"--muted",marca:"■",forma:"quadrado"},
  {id:"tesouro_selic",campo:"tesouro_selic",nome:"Tesouro Selic",cor:"--ok",marca:"▲",forma:"triangulo"},
  {id:"cdb",campo:"cdb",nome:"CDB 100% do CDI",cor:"--erro",marca:"◆",forma:"losango"},
] as const;
export function seriesComparacao(r:Dados,nome:string):Serie[]{
  const igual=referencias.find(s=>s.id===r.referencia_igual);
  return [
    {id:"simulacao",campo:"liquido",nome:igual?igual.nome+" · é a sua simulação":nome,cor:"--accent-text",marca:"●",forma:"circulo",liquido:r.liquido,diferenca:0,principal:true},
    ...referencias.filter(s=>s.id!==r.referencia_igual).map(s=>({...s,liquido:r.comparacoes.find(c=>c.id===s.id)!.liquido,diferenca:r.comparacoes.find(c=>c.id===s.id)!.diferenca,principal:false}))
  ];
}
