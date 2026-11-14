<script lang="ts">
  import Ajuda from "./Ajuda.svelte";
  let { id, rotulo, valor = $bindable(), explicacao, referencia, erro, desativado = false }: { id: string; rotulo: string; valor: string; explicacao?: string; referencia?: string; erro?: string; desativado?: boolean } = $props();
  const descrito = $derived([referencia ? `${id}-ref` : "", erro ? `${id}-erro` : ""].filter(Boolean).join(" ") || undefined);
</script>
<div class="campo-grupo">
  <div class="rotulo-linha"><label for={id}>{rotulo}</label>{#if explicacao}<Ajuda texto={explicacao} rotulo={rotulo} />{/if}</div>
  <input {id} class="campo" inputmode="decimal" autocomplete="off" bind:value={valor} disabled={desativado} aria-invalid={!!erro} aria-describedby={descrito} />
  {#if referencia}<p id={`${id}-ref`} class="referencia">{referencia}</p>{/if}
  {#if erro}<p id={`${id}-erro`} class="msg-erro">{erro}</p>{/if}
</div>
