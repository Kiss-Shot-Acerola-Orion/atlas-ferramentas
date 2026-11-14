<script lang="ts">
  import { onMount } from "svelte";
  import type { Ponto } from "./calculo";
  import { reais, compacto } from "./formatar";
  let { pontos }: { pontos: Ponto[] } = $props();
  let largura = $state(600);
  let elemento: HTMLDivElement;
  // O gráfico só muda de largura com a janela. Evita realimentar um ResizeObserver
  // ao alterar o viewBox e, por consequência, a altura do próprio SVG.
  onMount(() => {
    const medir = () => largura = elemento.clientWidth;
    medir();
    window.addEventListener("resize", medir);
    return () => window.removeEventListener("resize", medir);
  });
  const w = $derived(Math.max(240, largura || 600));
  const ultimo = $derived(pontos[pontos.length - 1]);
  const teto = $derived(Math.max(...pontos.map(p => Math.max(p.aplicado, p.bruto)), 1) * 1.08);
  const x = (dia: number) => 64 + dia / ultimo.dia * (w - 80);
  const y = (valor: number) => 174 - valor / teto * 152;
  const linha = (campo: "bruto" | "aplicado") => pontos.map(p => `${x(p.dia)},${y(p[campo])}`).join(" ");
</script>
<div class="evolucao" bind:this={elemento}>
  <svg viewBox={`0 0 ${w} 210`} role="img" aria-label={`Evolução: ${reais(ultimo.aplicado)} aplicados e ${reais(ultimo.bruto)} brutos no dia ${ultimo.dia}. Os valores mês a mês estão na tabela abaixo.`}>
    {#each [0, 0.5, 1] as fracao}
      <line x1="64" x2={w - 16} y1={y(teto * fracao)} y2={y(teto * fracao)} stroke="var(--line)" />
      <text x="54" y={y(teto * fracao) + 4} text-anchor="end">{compacto(teto * fracao)}</text>
    {/each}
    <polyline points={linha("aplicado")} fill="none" stroke="var(--muted)" stroke-width="2" stroke-dasharray="5 5" />
    <polyline points={linha("bruto")} fill="none" stroke="var(--accent-text)" stroke-width="3" />
    {#each pontos as p}<circle cx={x(p.dia)} cy={y(p.bruto)} r="3" fill="var(--accent-text)"><title>Dia {p.dia}: aplicado {reais(p.aplicado)}, bruto {reais(p.bruto)}</title></circle>{/each}
    <text x="64" y="202">Início</text><text x={w - 16} y="202" text-anchor="end">Dia {ultimo.dia}</text>
  </svg>
  <div class="legenda"><span><i class="saldo"></i>Saldo bruto</span><span><i class="aplicado"></i>Total aplicado</span><span>Valores em R$</span></div>
</div>
<style>
  .evolucao{width:100%;min-width:0}svg{display:block;width:100%;height:auto}text{font:400 12px var(--sans);fill:var(--muted)}.legenda{display:flex;flex-wrap:wrap;gap:8px 18px;font-size:12px;color:var(--muted)}.legenda span{display:flex;align-items:center;gap:7px}i{display:inline-block;width:22px;border-top:3px solid var(--accent-text)}i.aplicado{border-top:2px dashed var(--muted)}
</style>
