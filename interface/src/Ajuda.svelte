<script lang="ts">
  let { texto, rotulo }: { texto: string; rotulo: string } = $props();
  const id = $props.id();
  let aberto = $state(false);
</script>
<span class="ajuda">
  <button type="button" aria-label={`Explicar ${rotulo}`} aria-expanded={aberto} aria-describedby={aberto ? id : undefined} onclick={() => aberto = true} onmouseenter={() => aberto = true} onmouseleave={e => { if (document.activeElement !== e.currentTarget) aberto = false; }} onblur={() => aberto = false} onkeydown={e => { if (e.key === "Escape") { aberto = false; e.stopPropagation(); } }}>?</button>
  {#if aberto}<span class="explicacao" {id} role="tooltip">{texto}</span>{/if}
</span>
<style>
  .ajuda{display:inline-block;font-weight:400}
  button{display:grid;place-items:center;width:24px;height:24px;padding:0;background:var(--bg);border:1px solid var(--line-2);border-radius:2px;font:500 13px var(--sans);cursor:help;color:var(--muted)}
  .explicacao{position:absolute;z-index:10;top:calc(100% + 5px);left:0;right:0;padding:14px;background:var(--bg);border:1px solid var(--line-2);box-shadow:var(--card-shadow);color:var(--ink);font:400 14px/1.5 var(--sans);white-space:normal}
  @media(pointer:coarse){button{width:38px;height:38px}}
</style>
