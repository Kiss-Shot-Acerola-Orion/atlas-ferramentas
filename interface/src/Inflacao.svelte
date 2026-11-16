<script lang="ts">
  import type { Dados } from "./calculo";
  import { percentual } from "./formatar";
  import Ajuda from "./Ajuda.svelte";
  let { r, temAportes }: { r:Dados; temAportes:boolean }=$props();
  const nominal=$derived(r.rentabilidade_periodo), inflacao=$derived(r.inflacao_periodo);
  const diferenca=$derived(nominal-inflacao);
  const limite=$derived(Math.max(nominal,inflacao,.000001));
  const largura=(n:number)=>Math.max(0,n)/limite*100;
  const negativo=$derived(r.ganho_real<0);
  const partes=$derived(nominal>=0&&inflacao>=0);
  const maximo=$derived(Math.max(Math.abs(nominal),Math.abs(inflacao),.000001));
</script>
<section class="bloco inflacao" aria-label="Rendimento e inflação">
  <div class="cabecalho"><h2>Rendimento e inflação</h2><Ajuda rotulo="ganho real" texto={(temAportes?"Com aportes, o ganho real corrige cada depósito desde sua data. ":"")+"A barra compara rendimento e inflação. A diferença nominal é "+percentual(diferenca).replace("%"," p.p.")+"; o ganho real é "+percentual(r.ganho_real)+". Ele é calculado pela relação entre os fatores, não pela subtração simples dos percentuais."}/></div>
  <div class="titulo"><span>Rendimento líquido no prazo</span><strong>{percentual(nominal)}</strong></div>
  {#if partes}
    <svg class="barra" viewBox="0 0 100 32" preserveAspectRatio="none" role="img" aria-label={"Rendimento "+percentual(nominal)+", inflação "+percentual(inflacao)+". "+(diferenca<0?"A inflação ultrapassa o rendimento.":"A parte dourada mostra o que sobrou após a inflação.")}>
      <rect width="100" height="32" fill="var(--bg-2)"/>
      <rect width={largura(Math.min(nominal,inflacao))} height="32" fill="var(--muted)"/>
      {#if diferenca>=0}<rect x={largura(inflacao)} width={largura(diferenca)} height="32" fill="var(--accent)"/>
      {:else}<rect x={largura(nominal)} width={largura(-diferenca)} height="32" fill="var(--erro)"/><line x1={largura(nominal)} x2={largura(nominal)} y1="0" y2="32" stroke="var(--ink)" stroke-width=".5"/>{/if}
    </svg>
    <div class="partes"><span><i class="amostra inflacao-amostra" aria-hidden="true"></i>Inflação<strong>{percentual(inflacao)}</strong></span><span class:perda={diferenca<0}><i class="amostra" class:excesso={diferenca<0} aria-hidden="true"></i>{diferenca<0?"A inflação passou do rendimento":"O que sobrou"}</span></div>
  {:else}
    <div class="divergentes" aria-label="Comparação com taxas negativas">{#each [{nome:"Rendimento líquido",valor:nominal,cor:"var(--accent-text)"},{nome:inflacao<0?"Deflação":"Inflação",valor:inflacao,cor:"var(--muted)"}] as s}<div><span>{s.nome}</span><strong>{percentual(s.valor)}</strong></div><svg viewBox="0 0 100 18" preserveAspectRatio="none" role="img" aria-label={s.nome+": "+percentual(s.valor)}><rect width="100" height="18" fill="var(--bg-2)"/><rect x={s.valor<0?50-Math.abs(s.valor)/maximo*50:50} width={Math.abs(s.valor)/maximo*50} height="18" fill={s.cor}/><line x1="50" x2="50" y1="0" y2="18" stroke="var(--line-2)" stroke-width=".3"/></svg>{/each}</div>
  {/if}
  <p class="ganho-real" class:perda={negativo}>{#if negativo}{inflacao>=0?"A inflação foi maior que o rendimento: seu dinheiro perdeu ":"Mesmo com a queda dos preços, seu dinheiro perdeu "}<strong>{percentual(Math.abs(r.ganho_real))}</strong> de poder de compra.{:else}Descontando a inflação, seu dinheiro cresceu <strong>{percentual(r.ganho_real)}</strong> de verdade.{/if}</p>
</section>
<style>
  .amostra{display:inline-block!important;width:10px!important;height:10px!important;margin:0 6px 0 0!important}.inflacao-amostra{background:var(--muted)!important}
  .bloco{min-width:0;padding:22px;border:1px solid var(--line-2);border-radius:2px}.cabecalho{display:flex;align-items:center;justify-content:space-between;gap:14px;margin-bottom:15px}h2{font-size:24px;line-height:1.2}.titulo{display:flex;justify-content:space-between;align-items:baseline;gap:10px;margin:21px 0 12px;font-size:14px}.titulo strong{font-size:20px;font-weight:500;font-variant-numeric:tabular-nums}.barra{display:block;width:100%;height:32px}.partes{display:grid;grid-template-columns:1fr 1fr;gap:12px;margin-top:12px;font-size:12px;color:var(--muted)}.partes strong{display:block;font-size:16px;color:var(--ink);font-weight:500;margin-top:4px;font-variant-numeric:tabular-nums}.ganho-real{border-top:1px solid var(--line);padding-top:20px;margin:22px 0 0;font-size:16px;line-height:1.7}.ganho-real strong{font:600 22px/1.2 var(--sans);color:var(--accent-text);font-variant-numeric:tabular-nums}.perda,.perda strong{color:var(--erro)}.amostra{display:block;width:28px;height:8px;background:var(--accent);margin-top:9px}.amostra.excesso{background:var(--erro)}.divergentes>div{display:flex;justify-content:space-between;font-size:13px;margin:13px 0 5px}.divergentes strong{font-weight:500;font-variant-numeric:tabular-nums}.divergentes svg{display:block;width:100%;height:18px}@media(max-width:650px){.bloco{padding:18px}h2{font-size:23px}}
</style>
