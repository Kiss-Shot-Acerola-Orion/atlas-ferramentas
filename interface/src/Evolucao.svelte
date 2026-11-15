<script lang="ts">
  import { onMount, tick } from "svelte";
  import type { Dados, Ponto } from "./calculo";
  import { seriesComparacao, type Serie } from "./series";
  import { reais, compacto } from "./formatar";
  import Ajuda from "./Ajuda.svelte";
  let { r, nome }: { r:Dados; nome:string } = $props();
  let modo=$state("ganho"), selecionado=$state<number|null>(null), larguras=$state<number[]>([]);
  let elemento:HTMLDivElement;
  let mini=$state(false);
  const esquerda=$derived(mini?8:49),base=$derived(mini?83:141),alturaDados=$derived(mini?68:124);
  const series=$derived(seriesComparacao(r,nome));
  const ultimo=$derived(r.pontos.length-1);
  const indice=$derived(Math.min(selecionado??ultimo,ultimo));
  const atual=$derived(r.pontos[indice]!);
  function medir(){mini=window.innerWidth<=650;if(elemento)larguras=[...elemento.querySelectorAll("svg")].map(svg=>svg.clientWidth);}
  onMount(()=>{medir();window.addEventListener("resize",medir);return()=>window.removeEventListener("resize",medir);});
  $effect(()=>{series;tick().then(medir);});
  const valor=(p:Ponto,s:Serie)=>p[s.campo]-(modo==="ganho"?p.aplicado:0);
  const dominio=$derived.by(()=>{
    const valores=r.pontos.flatMap(p=>series.map(s=>valor(p,s)));
    const minimo=Math.min(...valores,modo==="ganho"?0:Infinity), maximo=Math.max(...valores,modo==="ganho"?0:-Infinity);
    const amplitude=maximo-minimo||Math.max(Math.abs(maximo)*.1,1);
    const ordem=10**Math.floor(Math.log10(amplitude/2));
    const passo=Math.ceil(amplitude/2/ordem)*ordem||1;
    let piso=Math.floor(minimo/passo)*passo,teto=Math.ceil(maximo/passo)*passo;
    if(piso===teto)teto=piso+passo;
    if(!Number.isFinite(teto))teto=maximo;
    if(!Number.isFinite(piso))piso=minimo;
    return {piso,teto};
  });
  const x=(i:number,w:number)=>esquerda+r.pontos[i]!.dia/r.dias*(w-esquerda-12);
  const y=(v:number)=>base-(v-dominio.piso)/(dominio.teto-dominio.piso)*alturaDados;
  const linha=(s:Serie,w:number)=>r.pontos.map((p,i)=>x(i,w)+","+y(valor(p,s))).join(" ");
  const area=(s:Serie,w:number)=>"M"+x(0,w)+" "+y(modo==="ganho"?0:dominio.piso)+"L"+linha(s,w).replaceAll(" ","L")+"L"+x(ultimo,w)+" "+y(modo==="ganho"?0:dominio.piso)+"Z";
  const depositos=(w:number)=>"M"+x(0,w)+" "+base+"V"+y(r.pontos[0]!.aplicado)+r.pontos.slice(1).map((p,i)=>"H"+x(i+1,w)+"V"+y(p.aplicado)).join("")+"L"+x(ultimo,w)+" "+base+"Z";
  function periodo(i:number){
    if(i===0)return "Início";
    if(i===ultimo&&Math.abs(r.dias-i*365/12)>4)return r.dias+" dias";
    if(i%12===0)return i/12+(i===12?" ano":" anos");
    return i<=24?i+(i===1?" mês":" meses"):(i/12).toLocaleString("pt-BR",{maximumFractionDigits:1})+" anos";
  }
  function escolher(e:PointerEvent){
    const svg=e.currentTarget as SVGSVGElement, caixa=svg.getBoundingClientRect();
    const dia=Math.max(0,Math.min(1,(e.clientX-caixa.left-esquerda)/(caixa.width-esquerda-12)))*r.dias;
    selecionado=r.pontos.reduce((melhor,p,i)=>Math.abs(p.dia-dia)<Math.abs(r.pontos[melhor]!.dia-dia)?i:melhor,0);
  }
  function teclado(e:KeyboardEvent){
    if(!["ArrowLeft","ArrowRight","Home","End"].includes(e.key))return;
    e.preventDefault();
    selecionado=e.key==="Home"?0:e.key==="End"?ultimo:Math.max(0,Math.min(ultimo,indice+(e.key==="ArrowLeft"?-1:1)));
  }
</script>
<div class="graficos" bind:this={elemento}>
  <div class="cabecalho"><h2>Quanto cada opção rende</h2><Ajuda rotulo="evolução dos títulos" texto="Os painéis usam a mesma escala e os mesmos depósitos. Os pontos estimam o encerramento em cada prazo, sem representar preço de venda antecipada."/></div>
  <p class="nota">Uma curva por título. Mesma escala para comparar com clareza.</p>
  <div class="opcoes"><div class="modos" role="group" aria-label="O que mostrar nos gráficos"><button type="button" aria-pressed={modo==="ganho"} onclick={()=>modo="ganho"}>Ganho líquido</button><button type="button" aria-pressed={modo==="saldo"} onclick={()=>modo="saldo"}>Saldo total</button></div><p class="periodo" aria-live="polite">{indice===ultimo?"Vencimento · ":""}{periodo(indice)}</p></div>
  <div class="paineis">
    {#each series as serie,i (serie.id)}
      {@const w=Math.max(100,larguras[i]||400)}
      <section class="painel" class:principal={serie.principal} style:--cor-serie={"var("+serie.cor+")"} aria-label={serie.nome}>
        <div class="nome"><i aria-hidden="true">{serie.marca}</i><span>{serie.nome}</span>{#if serie.principal&&!r.referencia_igual}<small>Sua simulação</small>{/if}</div>
        <div class="valor"><strong>{reais(valor(atual,serie))}</strong><span>{modo==="ganho"?"de ganho líquido":"de saldo líquido"}</span></div>
        <svg viewBox={"0 0 "+w+" "+(mini?116:180)} role="slider" tabindex="0" aria-label={"Período do gráfico de "+serie.nome} aria-valuemin="0" aria-valuemax={ultimo} aria-valuenow={indice} aria-valuetext={periodo(indice)+", "+reais(valor(atual,serie))}
          onpointermove={e=>{if(e.pointerType==="mouse"||e.buttons)escolher(e);}} onpointerdown={e=>{e.currentTarget.setPointerCapture(e.pointerId);escolher(e);}} onkeydown={teclado}>
          {#each [0,.5,1] as fracao}{@const n=dominio.piso+(dominio.teto-dominio.piso)*fracao}<line x1={esquerda} x2={w-12} y1={y(n)} y2={y(n)} stroke="var(--line)"/>{#if !mini}<text x="41" y={y(n)+4} text-anchor="end">{compacto(n)}</text>{/if}{/each}
          {#if modo==="saldo"}<path d={depositos(w)} fill="var(--line)" opacity=".7"/>{/if}
          <path d={area(serie,w)} fill={"var("+serie.cor+")"} fill-opacity=".10"/>
          <polyline points={linha(serie,w)} fill="none" stroke={"var("+serie.cor+")"} stroke-width={serie.principal?4:3} stroke-linecap="round" stroke-linejoin="round"/>
          <line x1={x(indice,w)} x2={x(indice,w)} y1={base-alturaDados-4} y2={base+3} stroke="var(--line-2)" stroke-dasharray="3 4"/>
          <g fill={"var("+serie.cor+")"} stroke="var(--bg)" stroke-width="1.5">
            {#if serie.forma==="quadrado"}<rect x={x(indice,w)-4} y={y(valor(atual,serie))-4} width="8" height="8"/>
            {:else if serie.forma==="triangulo"}<path d={"M"+x(indice,w)+" "+(y(valor(atual,serie))-5)+"l5 10h-10Z"}/>
            {:else if serie.forma==="losango"}<path d={"M"+x(indice,w)+" "+(y(valor(atual,serie))-5)+"l5 5l-5 5l-5 -5Z"}/>
            {:else}<circle cx={x(indice,w)} cy={y(valor(atual,serie))} r="4.5"/>{/if}
          </g>
          {#each [...new Set(mini?[0,ultimo]:[0,Math.floor(ultimo/2),ultimo])] as marco}<text x={x(marco,w)} y={mini?108:168} text-anchor={marco===0?"start":marco===ultimo?"end":"middle"}>{periodo(marco)}</text>{/each}
        </svg>
      </section>
    {/each}
  </div>
  <div class="rodape"><span>Total aplicado neste ponto <strong>{reais(atual.aplicado)}</strong></span><span>{modo==="saldo"?"Área cinza: depósitos realizados":"Ganho líquido = saldo líquido menos depósitos"}</span></div>
  <p class="ajuda-texto">Passe, toque e arraste ou use ← → para consultar o mesmo período em todos os títulos. Eixo vertical ajustado aos valores{modo==="saldo"?"; a área dos depósitos começa no limite inferior do eixo":""}. Sem preço de venda antecipada.</p>
</div>
<style>
  .graficos{margin-top:24px;padding:24px;border:1px solid var(--line-2);border-radius:2px;background:var(--bg-2);min-width:0}.cabecalho{display:flex;align-items:center;justify-content:space-between;gap:14px;margin-bottom:8px}h2{font-size:27px;line-height:1.2}.nota{font-size:13px;color:var(--muted);line-height:1.6}.opcoes{display:flex;gap:12px;align-items:center;justify-content:space-between;flex-wrap:wrap;margin:20px 0 16px}.modos{display:inline-flex;padding:3px;border:1px solid var(--line-2);background:var(--bg);border-radius:2px}.modos button{padding:9px 15px;border:0;background:transparent;color:var(--muted);font:500 13px var(--sans);cursor:pointer}.modos button[aria-pressed="true"]{background:var(--ink);color:var(--bg)}.periodo{font-size:13px;font-weight:600;font-variant-numeric:tabular-nums}.paineis{display:grid;grid-template-columns:minmax(0,1fr) minmax(0,1fr);gap:16px}.painel{min-width:0;border:1px solid var(--line-2);border-top:3px solid var(--cor-serie);border-radius:2px;background:var(--bg);padding:14px 16px 8px}.painel.principal{outline:1px solid var(--accent-text);outline-offset:-1px}.nome{display:flex;align-items:center;gap:7px;min-height:38px;font-size:14px;font-weight:600;line-height:1.4}.nome span{min-width:0}.nome i{color:var(--cor-serie);font-style:normal}.nome small{margin-left:auto;font-size:10px;color:var(--accent-text);text-transform:uppercase;font-weight:600}.valor{display:flex;align-items:baseline;flex-wrap:wrap;gap:4px 10px;margin-top:4px}.valor strong{font:500 32px/1.2 var(--serif);color:var(--cor-serie);font-variant-numeric:tabular-nums;overflow-wrap:anywhere}.valor span{font-size:11px;color:var(--muted)}svg{display:block;width:100%;height:auto;margin-top:8px;touch-action:pan-y;cursor:crosshair;overflow:visible}svg text{font:400 12px var(--sans);fill:var(--muted)}svg:focus-visible{outline:2px solid var(--cor-serie);outline-offset:3px}.rodape{display:flex;justify-content:space-between;gap:6px 15px;flex-wrap:wrap;border-top:1px solid var(--line-2);padding-top:14px;margin-top:18px;color:var(--muted);font-size:12px}.rodape strong{color:var(--ink);font-weight:500;font-variant-numeric:tabular-nums}.ajuda-texto{color:var(--muted);font-size:12px;line-height:1.6;margin-top:12px}@media(max-width:650px){.graficos{padding:17px 14px}h2{font-size:25px}.nota{font-size:12px}.paineis{grid-template-columns:minmax(0,1fr) minmax(0,1fr);gap:10px}.painel{padding:8px 9px 3px}.opcoes{align-items:flex-start;gap:13px}.modos{width:100%}.modos button{flex:1;padding:10px}.nome{font-size:12px;min-height:35px;gap:4px;align-items:flex-start}.nome small{display:none}.valor{margin-top:2px}.valor strong{font-size:clamp(18px,5vw,22px)}.valor span{display:none}svg{margin-top:4px}svg text{font-size:11px}}
</style>
