<script lang="ts">
  import type { Ponto } from "./calculo";
  import { reais } from "./formatar";
  let { pontos, inicio }: { pontos:Ponto[]; inicio?:string }=$props();
  const hoje=new Date().getFullYear();
  const grupos=$derived.by(()=>{
    const mapa=new Map<number,{p:Ponto;i:number}[]>();
    pontos.forEach((p,i)=>{
      const ano=inicio?new Date(Date.parse(inicio+"T00:00:00Z")+p.dia*86400000).getUTCFullYear():Math.max(1,Math.ceil(i/12));
      if(!mapa.has(ano))mapa.set(ano,[]);
      mapa.get(ano)!.push({p,i});
    });
    return [...mapa.entries()];
  });
</script>
{#snippet tabela(linhas:{p:Ponto;i:number}[])}
  <div class="tabela-scroll"><table><caption>A última linha inclui o vencimento, mesmo em mês incompleto.</caption><thead><tr><th>Mês / prazo</th><th>Aplicado</th><th>Bruto</th><th>Líquido</th></tr></thead><tbody>{#each linhas as {p,i}}<tr><th scope="row">{i===0?"Início":i===pontos.length-1?"Vencimento (dia "+p.dia+")":"Mês "+i+" (dia "+p.dia+")"}</th><td>{reais(p.aplicado)}</td><td>{reais(p.bruto)}</td><td>{reais(p.liquido)}</td></tr>{/each}</tbody></table></div>
{/snippet}
<details class="mensal"><summary>Tabela mês a mês</summary>
  {#if pontos.length>24}
    {#each grupos as [ano,linhas],i}<details class="ano" open={inicio?ano===(grupos.some(([a])=>a===hoje)?hoje:grupos[0]![0]):i===0}><summary>{inicio?ano:"Ano "+ano}</summary>{@render tabela(linhas)}</details>{/each}
  {:else}{@render tabela(pontos.map((p,i)=>({p,i})))}{/if}
</details>
<style>
  .mensal{padding:16px 0}.ano{padding:12px 0;margin-top:8px}.tabela-scroll{overflow-x:auto;margin-top:12px}table{width:100%;border-collapse:collapse;font-size:13px}th,td{padding:10px 8px;border-bottom:1px solid var(--line);text-align:right;font-variant-numeric:tabular-nums}th:first-child{text-align:left;font-weight:500}thead th{font-weight:600}td{white-space:nowrap}caption{text-align:left;color:var(--muted);font-size:12px;padding:8px}
</style>
