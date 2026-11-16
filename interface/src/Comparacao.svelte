<script lang="ts">
  import type { Dados } from "./calculo";
  import type { SerieCompleta } from "./series";
  import { reais } from "./formatar";
  import Ajuda from "./Ajuda.svelte";
  let { r, series }: { r:Dados; series:SerieCompleta[] }=$props();
  const limite=$derived(Math.ceil(Math.max(...series.map(s=>Math.abs(s.diferenca)),1)/10)*10);
  const diferenca=(n:number)=>n===0?"Mesmo valor":reais(Math.abs(n))+(n>0?" a mais":" a menos");
</script>
<section class="bloco comparacoes" aria-label="Comparação dos títulos">
  <div class="cabecalho"><h2>Em relação à sua simulação</h2><Ajuda rotulo="comparação dos títulos" texto="Diferença no saldo líquido, com os mesmos depósitos e prazo. Não compara risco nem liquidez e não indica qual produto escolher."/></div>
  <p class="referencia">Comparado com a sua simulação (<strong>{reais(r.liquido)}</strong>):</p>
  {#if series.length<=1}<p class="vazio">Escolha uma comparação nos gráficos para vê-la aqui.</p>{/if}
  {#each series.slice(1) as s}
    <div class="comparacao"><div class="linha"><span><i style:color={"var("+s.cor+")"} aria-hidden="true">{s.marca}</i> {s.nome}</span><strong class:positivo={s.diferenca>0} class:negativo={s.diferenca<0}>{diferenca(s.diferenca)}</strong></div>
      <svg viewBox="0 0 100 18" preserveAspectRatio="none" role="img" aria-label={s.nome+": "+diferenca(s.diferenca)+" em relação à sua simulação"}>
        <rect width="100" height="18" fill="var(--bg-2)"/>
        <rect x={s.diferenca<0?50-Math.abs(s.diferenca)/limite*50:50} width={Math.abs(s.diferenca)/limite*50} height="18" fill={s.diferenca>0?"var(--ok)":s.diferenca<0?"var(--erro)":"var(--muted)"}/>
        <line x1="50" x2="50" y1="0" y2="18" stroke="var(--line-2)" stroke-width=".3"/>
      </svg>
    </div>
  {/each}
</section>
<style>
  .bloco{min-width:0;padding:22px;border:1px solid var(--line-2);border-radius:2px}.cabecalho{display:flex;align-items:center;justify-content:space-between;gap:14px;margin-bottom:15px}h2{font-size:24px;line-height:1.2}.referencia{margin:18px 0 20px;font-size:14px;line-height:1.6}.referencia strong{font-weight:500;font-variant-numeric:tabular-nums}.comparacao{margin-bottom:22px}.linha{display:flex;align-items:baseline;justify-content:space-between;gap:8px 12px;flex-wrap:wrap;font-size:14px;margin-bottom:9px}.linha strong{font-size:18px;font-weight:600;font-variant-numeric:tabular-nums}.positivo{color:var(--ok)}.negativo{color:var(--erro)}svg{display:block;width:100%;height:18px}i{font-style:normal}.vazio{font-size:13px;color:var(--muted);margin-bottom:20px}@media(max-width:650px){.bloco{padding:18px}h2{font-size:23px}}
</style>
