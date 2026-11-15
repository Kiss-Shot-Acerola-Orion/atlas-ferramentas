<script lang="ts">
  let { texto, rotulo, selo = "" }: { texto:string; rotulo:string; selo?:string } = $props();
  const id = $props.id();
  let aberto = $state(false), x = $state(0), y = $state(0), largura = $state(300);
  let botao:HTMLButtonElement;
  function posicionar() {
    const caixa = botao.getBoundingClientRect();
    const formulario=botao.closest('form')?.getBoundingClientRect();
    if(caixa.bottom<Math.max(0,formulario?.top??0)||caixa.top>Math.min(window.innerHeight,formulario?.bottom??window.innerHeight)){aberto=false;return;}
    largura = Math.min(340,window.innerWidth-32);
    x = Math.max(16,Math.min(caixa.left,window.innerWidth-largura-16));
    y = Math.max(8,Math.min(caixa.bottom+7,window.innerHeight-180));
  }
  function abrir(){aberto=true;posicionar();}
  $effect(() => {
    if(!aberto) return;
    document.addEventListener("scroll",posicionar,true);
    window.addEventListener("resize",posicionar);
    return () => {document.removeEventListener("scroll",posicionar,true);window.removeEventListener("resize",posicionar);};
  });
</script>
<span class="ajuda">
  <button bind:this={botao} type="button" class:selo={!!selo} aria-label={"Explicar "+rotulo} aria-expanded={aberto} aria-describedby={aberto?id:undefined}
    onclick={abrir} onmouseenter={abrir} onmouseleave={e=>{if(document.activeElement!==e.currentTarget)aberto=false;}} onblur={()=>aberto=false}
    onkeydown={e=>{if(e.key==="Escape"){aberto=false;e.stopPropagation();}}}>{selo||"?"}</button>
  {#if aberto}<span class="explicacao" {id} role="tooltip" style:left={x+"px"} style:top={y+"px"} style:width={largura+"px"}>{texto}</span>{/if}
</span>
<style>
  .ajuda{display:inline-flex;flex-shrink:0;font-weight:400}
  button{display:grid;place-items:center;width:24px;height:24px;padding:0;background:transparent;border:1px solid var(--line-2);border-radius:2px;font:500 13px var(--sans);cursor:help;color:var(--muted)}
  button.selo{width:auto;height:auto;min-height:28px;padding:4px 7px;font-size:11px;background:var(--bg-2);border-color:var(--line);white-space:nowrap}
  .explicacao{position:fixed;z-index:20;padding:14px;background:var(--bg);border:1px solid var(--line-2);box-shadow:var(--card-shadow);color:var(--ink);font:400 14px/1.5 var(--sans);white-space:normal}
  @media(pointer:coarse){button{width:38px;height:38px}button.selo{min-height:38px}}
</style>
