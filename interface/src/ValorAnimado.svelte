<script lang="ts">
  import { untrack } from "svelte";
  import { reais } from "./formatar";
  let { valor }: { valor:number } = $props();
  let exibido = $state(untrack(()=>valor));
  $effect(()=>{
    const alvo=valor, de=untrack(()=>exibido);
    if(matchMedia("(prefers-reduced-motion: reduce)").matches || alvo===de){exibido=alvo;return;}
    let quadro=0;
    const inicio=performance.now();
    function animar(agora:number){
      const t=Math.min(1,(agora-inicio)/240);
      exibido=de+(alvo-de)*(1-(1-t)**3);
      if(t<1)quadro=requestAnimationFrame(animar);
    }
    quadro=requestAnimationFrame(animar);
    return ()=>cancelAnimationFrame(quadro);
  });
</script>
<span aria-hidden="true">{reais(exibido)}</span>
