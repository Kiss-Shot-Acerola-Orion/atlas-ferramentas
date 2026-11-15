<script lang="ts">
  import Ajuda from "./Ajuda.svelte";
  let { id, rotulo, valor = $bindable(), explicacao, referencia, erro, desativado = false, prefixo = "", sufixo = "", placeholder = "" }: {
    id:string; rotulo:string; valor:string; explicacao?:string; referencia?:string; erro?:string; desativado?:boolean; prefixo?:string; sufixo?:string; placeholder?:string
  } = $props();
  const descrito = $derived([referencia ? id+"-ref" : "", erro ? id+"-erro" : ""].filter(Boolean).join(" ") || undefined);
</script>
<div class="campo-grupo">
  <div class="rotulo-linha"><label for={id}>{rotulo}{#if prefixo||sufixo}<span class="sr-only"> ({prefixo||sufixo})</span>{/if}</label>{#if explicacao}<Ajuda texto={explicacao} rotulo={rotulo}/>{/if}</div>
  <div class="entrada-com-unidade" class:desativada={desativado} class:invalida={!!erro}>
    {#if prefixo}<span aria-hidden="true">{prefixo}</span>{/if}
    <input {id} class="campo" inputmode="decimal" autocomplete="off" bind:value={valor} disabled={desativado} {placeholder} aria-invalid={!!erro} aria-describedby={descrito}/>
    {#if sufixo}<span aria-hidden="true">{sufixo}</span>{/if}
  </div>
  {#if referencia}<p id={id+"-ref"} class="referencia">{referencia}</p>{/if}
  {#if erro}<p id={id+"-erro"} class="msg-erro">{erro}</p>{/if}
</div>
