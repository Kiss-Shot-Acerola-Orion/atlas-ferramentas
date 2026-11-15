<script lang="ts">
  import type { Dados } from "./calculo";
  import { seriesComparacao } from "./series";
  import { reais } from "./formatar";
  import Ajuda from "./Ajuda.svelte";
  let { r, nome }: { r:Dados; nome:string }=$props();
  const series=$derived(seriesComparacao(r,nome));
  const limite=$derived(Math.ceil(Math.max(...series.map(s=>Math.abs(s.diferenca)),1)/10)*10);
  const diferenca=(n:number)=>(n<0?"−":n>0?"+":"")+reais(Math.abs(n));
</script>
<section class="bloco comparacoes" aria-label="Comparação automática">
  <div class="cabecalho"><h2>Em relação à sua simulação</h2><Ajuda rotulo="comparação automática" texto="Diferença no saldo líquido, com os mesmos depósitos e prazo. Não compara risco nem liquidez e não indica qual produto escolher."/></div>
  <div class="referencia"><span>{series[0]!.nome}{r.referencia_igual?"":" · sua referência"}</span><strong>{reais(r.liquido)}</strong></div>
  <div class="escala"><span>−{reais(limite)}</span><span>Sua simulação · zero</span><span>+{reais(limite)}</span></div>
  {#each series.slice(1) as s}
    <div class="comparacao"><div class="linha"><span>{s.nome}</span><strong class:positivo={s.diferenca>0}>{diferenca(s.diferenca)}</strong></div>
      <svg viewBox="0 0 100 18" preserveAspectRatio="none" role="img" aria-label={s.nome+": "+diferenca(s.diferenca)+" em relação à sua simulação"}>
        <rect width="100" height="18" fill="var(--bg-2)"/>
        <rect x={s.diferenca<0?50-Math.abs(s.diferenca)/limite*50:50} width={Math.abs(s.diferenca)/limite*50} height="18" fill={s.diferenca>0?"var(--ok)":"var(--muted)"}/>
        <line x1="50" x2="50" y1="0" y2="18" stroke="var(--line-2)" stroke-width=".3"/>
      </svg>
    </div>
  {/each}
  <details><summary>Valores da comparação</summary><div class="tabela-scroll"><table><caption class="sr-only">Líquidos finais e diferenças para sua simulação</caption><thead><tr><th>Produto</th><th>Líquido</th><th>Diferença</th></tr></thead><tbody>{#each series as s}<tr><th scope="row">{s.nome}</th><td>{reais(s.liquido)}</td><td>{diferenca(s.diferenca)}</td></tr>{/each}</tbody></table></div></details>
</section>
<style>
  .bloco{min-width:0;padding:22px;border:1px solid var(--line-2);border-radius:2px}.cabecalho{display:flex;align-items:center;justify-content:space-between;gap:14px;margin-bottom:15px}h2{font-size:24px;line-height:1.2}.referencia{display:flex;justify-content:space-between;align-items:baseline;gap:8px 12px;flex-wrap:wrap;background:var(--bg-2);padding:11px 12px;margin:18px 0 20px;font-size:12px}.referencia strong{font-weight:500;font-variant-numeric:tabular-nums}.escala{display:flex;justify-content:space-between;gap:8px;color:var(--muted);font-size:11px;margin:5px 0 17px}.comparacao{margin-bottom:22px}.linha{display:flex;align-items:baseline;justify-content:space-between;gap:8px 12px;flex-wrap:wrap;font-size:14px;margin-bottom:9px}.linha strong{font-size:18px;font-weight:600;font-variant-numeric:tabular-nums}.positivo{color:var(--ok)}svg{display:block;width:100%;height:18px}details{border-bottom:0;border-top:1px solid var(--line);padding:12px 0 0}.tabela-scroll{overflow-x:auto;margin-top:12px}table{border-collapse:collapse;width:100%;font-size:13px}th,td{padding:10px 8px;border-bottom:1px solid var(--line);text-align:right;font-variant-numeric:tabular-nums}th:first-child{text-align:left;font-weight:500}td{white-space:nowrap}@media(max-width:650px){.bloco{padding:18px}h2{font-size:23px}.escala{font-size:10px}}
</style>
