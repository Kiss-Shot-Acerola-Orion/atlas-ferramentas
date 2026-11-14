<script lang="ts">
  import { onMount } from "svelte";
  import type { Ponto } from "./calculo";
  import { reais, compacto } from "./formatar";
  let { pontos }: { pontos: Ponto[] } = $props();
  let largura = $state(600), selecionado = $state<number | null>(null);
  let elemento: HTMLDivElement;
  onMount(() => {
    const medir = () => largura = elemento.clientWidth;
    medir(); window.addEventListener("resize", medir);
    return () => window.removeEventListener("resize", medir);
  });
  const series = [
    {campo:"liquido",nome:"Sua simulação",cor:"var(--accent-text)",traco:""},
    {campo:"poupanca",nome:"Poupança",cor:"var(--muted)",traco:"4 4"},
    {campo:"tesouro_selic",nome:"Tesouro Selic",cor:"var(--ok)",traco:"9 4"},
    {campo:"cdb",nome:"CDB 100% CDI",cor:"var(--ink)",traco:"2 4"},
  ] as const;
  const w = $derived(Math.max(240,largura||600));
  const ultimo = $derived(pontos[pontos.length-1]);
  const valores = $derived(pontos.flatMap(p=>series.map(s=>p[s.campo])));
  const piso = $derived(Math.max(0,Math.min(...valores)*.98));
  const teto = $derived(Math.max(...valores,1)*1.02);
  const indice = $derived(Math.min(selecionado ?? pontos.length-1,pontos.length-1));
  const atual = $derived(pontos[indice]);
  const x = (dia:number) => 70+dia/ultimo.dia*(w-90);
  const y = (v:number) => 260-(v-piso)/(teto-piso)*230;
  const linha = (campo:typeof series[number]["campo"]) => pontos.map(p=>`${x(p.dia)},${y(p[campo])}`).join(" ");
</script>
<div class="evolucao" bind:this={elemento}>
  <p class="explica">Valores líquidos, com os mesmos depósitos e hipóteses.</p>
  <svg viewBox={`0 0 ${w} 300`} role="img" aria-label={`Comparação ao longo do prazo. No dia ${ultimo.dia}: ${series.map(s=>`${s.nome}, ${reais(ultimo[s.campo])}`).join('; ')}. Use o controle abaixo para consultar outros pontos.`}>
    {#each [0,.5,1] as fracao}<line x1="70" x2={w-20} y1={y(piso+(teto-piso)*fracao)} y2={y(piso+(teto-piso)*fracao)} stroke="var(--line)"/><text x="60" y={y(piso+(teto-piso)*fracao)+4} text-anchor="end">{compacto(piso+(teto-piso)*fracao)}</text>{/each}
    {#each series as s}<polyline points={linha(s.campo)} fill="none" stroke={s.cor} stroke-width={s.campo==='liquido'?3:2} stroke-dasharray={s.traco}/>{/each}
    <line x1={x(atual.dia)} x2={x(atual.dia)} y1="25" y2="265" stroke="var(--line-2)"/>
    {#each series as s}<circle cx={x(atual.dia)} cy={y(atual[s.campo])} r="4" fill={s.cor}><title>{s.nome}: {reais(atual[s.campo])}</title></circle>{/each}
    <text x="70" y="290">Início</text><text x={w-20} y="290" text-anchor="end">Dia {ultimo.dia}</text>
  </svg>
  <label class="controle">Comparar no dia {atual.dia}<input aria-label="Prazo do gráfico" type="range" min="0" max={pontos.length-1} step="1" value={indice} oninput={e=>selecionado=Number(e.currentTarget.value)} aria-valuetext={`Dia ${atual.dia}`}/></label>
  <div class="legenda">{#each series as s}<div><span><i style:border-color={s.cor} style:border-top-style={s.traco?'dashed':'solid'}></i>{s.nome}</span><strong>{reais(atual[s.campo])}</strong></div>{/each}</div>
  <p class="explica">Cada ponto estima o encerramento naquele prazo, com depósitos já realizados. Não simula preço de venda antecipada. Eixo vertical ajustado ao intervalo dos saldos.</p>
</div>
<style>
  .evolucao{width:100%;min-width:0}svg{display:block;width:100%;height:auto}text{font:400 12px var(--sans);fill:var(--muted)}.explica{color:var(--muted);font-size:12px;line-height:1.6;margin:0 0 10px}.controle{display:flex;align-items:center;gap:16px;font-size:13px}.controle input{flex:1;min-width:60px;accent-color:var(--accent-text)}.legenda{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:12px;margin:16px 0}.legenda>div{display:grid;gap:5px;font-size:12px}.legenda span{display:flex;align-items:center;gap:6px}.legenda strong{font-weight:500;font-variant-numeric:tabular-nums}i{display:inline-block;width:20px;border-top:3px solid;flex-shrink:0}@media(max-width:650px){.legenda{grid-template-columns:1fr 1fr}.controle{flex-wrap:wrap}.controle input{flex-basis:100%}}
</style>
