<script lang="ts">
  import { onMount, tick } from "svelte";
  import { calcular, type Campos, type Dados, type Ponto } from "./calculo";
  import { PRODUTOS, INDICES, type Indice } from "./produtos";
  import { seriesComparacao, type Serie, type SerieCompleta } from "./series";
  import { reais, compacto } from "./formatar";
  import Ajuda from "./Ajuda.svelte";
  import CampoNumero from "./CampoNumero.svelte";
  import { limite_fgc, limite_isencao_custodia_selic } from "./wasm/motor_wasm.js";
  let { r, nome, campos, seriesCompartilhadas = $bindable([]) }: { r:Dados; nome:string; campos:Campos; seriesCompartilhadas:SerieCompleta[] } = $props();
  let escolhas=$state(["poupanca","tesouro_selic","cdb"].filter(id=>id!==r.referencia_igual).concat(["","",""]).slice(0,3));
  let produtos=$state(["cdb","cdb","cdb"]);
  let indices=$state<Indice[]>(["prefixado","prefixado","prefixado"]);
  let taxas=$state(["12","12","12"]);
  let ipcaMensalExtra=$state([true,true,true]);
  const referencias=$derived(seriesComparacao(r,nome));
  $effect(()=>{
    const igual=r.referencia_igual;
    if(igual)for(let i=0;i<escolhas.length;i++)if(escolhas[i]===igual)escolhas[i]="";
  });
  const personalizados=$derived(escolhas.map((escolha,i)=>escolha==="personalizado"?calcular({...campos,produto:produtos[i]!,indice:indices[i]!,taxa:taxas[i]!,ipcaMensal:ipcaMensalExtra[i]!}):null));
  function trocarProduto(i:number){indices[i]=PRODUTOS[produtos[i]!]!.indices[0]!;taxas[i]=INDICES[indices[i]!]!.inicial;}
  const configRef:Record<string,{produto:string;indice:string;taxa:string}> = {
    poupanca:{produto:"poupanca",indice:"poupanca",taxa:"0"},
    tesouro_selic:{produto:"tesouro_selic",indice:"selic_mais",taxa:"0"},
    cdb:{produto:"cdb",indice:"cdi",taxa:"100"}
  };
  function numero(texto:string) {
    const s=texto.replace(/\s|%/g,"").replace("−","-");
    return Number(s.includes(",")?s.replace(/\./g,"").replace(",","."):/^[+-]?[1-9]\d{0,2}(\.\d{3})+$/.test(s)?s.replace(/\./g,""):s);
  }
  function chave(produto:string, indice:string, taxa:string, mensal:boolean) {
    return [produto,indice,indice==="poupanca"?0:numero(taxa),produto==="lci"&&indice==="ipca_mais"?mensal:""].join("|");
  }
  const chavePrincipal=$derived(chave(campos.produto,campos.indice,campos.taxa,campos.ipcaMensal));
  const chaves=$derived(escolhas.map((e,i)=>{
    const c=e==="personalizado"?{produto:produtos[i]!,indice:indices[i]!,taxa:taxas[i]!}:configRef[e];
    return c?chave(c.produto,c.indice,c.taxa,e==="personalizado"?ipcaMensalExtra[i]!:true):"";
  }));
  const duplicadas=$derived(chaves.map((c,i)=>!!c&&(c===chavePrincipal||chaves.slice(0,i).includes(c))));
  const avisosDuplicados=$derived(chaves.map((c,i)=>!c?"":c===chavePrincipal?"Igual à sua simulação":chaves.slice(0,i).includes(c)?"Igual a outra comparação":""));
  function nomeExtra(i:number) {
    const produto=produtos[i]!, indice=indices[i]!, n=taxas[i]!;
    const base=produto==="cdb"?"CDB":PRODUTOS[produto]!.nome;
    if(indice==="poupanca")return base;
    if(indice==="prefixado")return base+" prefixado "+n+"% a.a.";
    if(indice==="cdi")return base+" "+n+"% do CDI";
    return base+" "+(indice==="ipca_mais"?"IPCA":indice==="selic_mais"?"Selic":"CDI")+" + "+n+"% a.a.";
  }
  function avisos(s:SerieCompleta) {
    const resultado:{curto:string;texto:string}[]=[];
    if(s.dados.aviso)resultado.push({curto:"Prazo mínimo não atendido",texto:s.dados.aviso});
    if(["cdb","lci","lca","poupanca"].includes(s.produto)&&s.dados.bruto>limite_fgc())
      resultado.push({curto:"Saldo estimado acima do limite FGC",texto:PRODUTOS[s.produto]!.garantia+" O saldo bruto estimado nesta simulação supera o limite por instituição; outras aplicações também podem consumir os limites."});
    if(s.produto==="tesouro_selic")
      resultado.push({curto:"Custódia sobre o que passar de "+reais(limite_isencao_custodia_selic()),texto:"A custódia B3 é estimada sobre o saldo diário que excede "+reais(limite_isencao_custodia_selic())+". A isenção considera apenas esta carteira; outros títulos podem consumir o limite."});
    return resultado;
  }
  let modo=$state("ganho"), selecionado=$state<number|null>(null), larguras=$state<number[]>([]);
  let elemento:HTMLDivElement;
  let mini=$state(false);
  const esquerda=$derived(mini?8:49),base=$derived(mini?83:141),alturaDados=$derived(mini?68:124);
  const series=$derived.by<SerieCompleta[]>(()=>{
    const principal={...referencias[0]!,dados:r,produto:campos.produto};
    return [principal,...escolhas.flatMap((escolha,i)=>{
      if(!escolha||duplicadas[i])return [];
      const ref=referencias.find(s=>s.id===escolha), config=configRef[escolha];
      const resultado=escolha==="personalizado"?personalizados[i]?.resultado:config?calcular({...campos,...config}).resultado:undefined;
      if(!resultado)return [];
      return [{
        id:"escolha-"+i,campo:"liquido" as const,nome:ref?.nome??nomeExtra(i),
        cor:["--serie-poupanca","--serie-tesouro","--serie-cdb"][i]!,
        marca:["■","▲","◆"][i]!,forma:["quadrado","triangulo","losango"][i]!,
        liquido:resultado.liquido,diferenca:resultado.liquido-r.liquido,principal:false,
        dados:resultado,produto:config?.produto??produtos[i]!,
        pontosPorDia:new Map(resultado.pontos.map(p=>[p.dia,p]))
      }];
    })];
  });
  $effect(()=>{seriesCompartilhadas=series;});
  const ultimo=$derived(r.pontos.length-1);
  const indice=$derived(Math.min(selecionado??ultimo,ultimo));
  const atual=$derived(r.pontos[indice]!);
  function medir(){mini=window.innerWidth<=650;if(elemento)larguras=[...elemento.querySelectorAll("svg")].map(svg=>svg.clientWidth);}
  onMount(()=>{medir();window.addEventListener("resize",medir);return()=>window.removeEventListener("resize",medir);});
  $effect(()=>{series;tick().then(medir);});
  const valor=(p:Ponto,s:Serie & {pontosPorDia?:Map<number,Ponto>})=>{const ponto=s.pontosPorDia?s.pontosPorDia.get(p.dia)!:p;return ponto[s.campo]-(modo==="ganho"?ponto.aplicado:0);};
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
    const marcas=Array.from({length:Math.round((teto-piso)/passo)+1},(_,i)=>Math.abs(piso+i*passo)<passo*1e-8?0:piso+i*passo);
    return {piso,teto,marcas};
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
  // Em meses/anos não há data de aplicação: conta a partir de hoje.
  const inicioData=$derived.by(()=>{if(campos.unidade==="datas")return Date.parse(campos.inicio+"T00:00:00Z");const h=new Date();return Date.UTC(h.getFullYear(),h.getMonth(),h.getDate());});
  const data=(i:number)=>new Date(inicioData+r.pontos[i]!.dia*86400000).toLocaleDateString("pt-BR",{timeZone:"UTC"});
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
  <div class="cabecalho"><h2>Quanto cada opção rende</h2><Ajuda rotulo="evolução dos títulos" texto="Todas as opções usam o mesmo valor inicial, aportes, prazo e indicadores. As escolhas não são salvas ao fechar o aplicativo. Os painéis usam a mesma escala e estimam o encerramento em cada prazo, sem preço de venda antecipada."/></div>
  <p class="nota">Escolha até três comparações usando as mesmas hipóteses da sua simulação.</p>
  <div class="escolhas">{#each escolhas as escolha,i}<div class="escolha"><label for={"comparacao-"+i}>Comparação {i+1}</label><select id={"comparacao-"+i} bind:value={escolhas[i]}><option value="">+ Escolher gráfico</option>{#each referencias.slice(1) as ref}<option value={ref.id} disabled={escolhas.some((e,j)=>j!==i&&(e===ref.id||(e==="personalizado"&&personalizados[j]?.resultado?.referencia_igual===ref.id)))}>{ref.nome}</option>{/each}<option value="personalizado">Outro título…</option></select>{#if avisosDuplicados[i]}<p class="duplicado" role="status">{avisosDuplicados[i]}</p>{/if}</div>{/each}</div>
  {#each escolhas as escolha,i}
    {#if escolha==="personalizado"}
      <div class="editor">
        <strong>Editar comparação {i+1}</strong>
        <div class="editor-campos">
          <div class="campo-editor"><label for={"produto-extra-"+i}>Produto</label><select id={"produto-extra-"+i} bind:value={produtos[i]} onchange={()=>trocarProduto(i)}>{#each Object.entries(PRODUTOS) as [id,produto]}<option value={id}>{produto.nome}</option>{/each}</select></div>
          {#if produtos[i]!=="poupanca"}
            <fieldset><legend>Como rende?</legend><div class="indices">{#each PRODUTOS[produtos[i]!]!.indices as id}<label><input type="radio" name={"indice-extra-"+i} value={id} bind:group={indices[i]} onchange={()=>taxas[i]=INDICES[id].inicial}/>{INDICES[id].nome}</label>{/each}</div></fieldset>
            <CampoNumero id={"taxa-extra-"+i} rotulo={indices[i]==="cdi"?"Percentual do CDI":indices[i]!.endsWith("mais")?"Adicional":"Taxa"} sufixo={indices[i]==="cdi"?"% do CDI":"% a.a."} bind:valor={taxas[i]} erro={personalizados[i]?.erro?.campo==="taxa"?personalizados[i]?.erro?.mensagem:undefined}/>
            {#if produtos[i]==="lci"&&indices[i]==="ipca_mais"}<div class="campo-editor"><label for={"atualizacao-extra-"+i}>Atualização do IPCA</label><select id={"atualizacao-extra-"+i} bind:value={ipcaMensalExtra[i]}><option value={true}>Mensal</option><option value={false}>Anual / não mensal</option></select></div>{/if}
          {/if}
        </div>
        {#if personalizados[i]?.erro&&personalizados[i]?.erro?.campo!=="taxa"}<p class="erro" role="alert">{personalizados[i]!.erro!.mensagem}</p>{/if}
      </div>
    {/if}
  {/each}
  <div class="opcoes"><div class="modos" role="group" aria-label="O que mostrar nos gráficos"><button type="button" aria-pressed={modo==="ganho"} onclick={()=>modo="ganho"}>Ganho líquido</button><button type="button" aria-pressed={modo==="saldo"} onclick={()=>modo="saldo"}>Saldo total</button></div><p class="periodo" aria-live="polite">{indice===ultimo?"Vencimento · ":""}{periodo(indice)} · {data(indice)}</p></div>
  <div class="paineis">
    {#each series as serie,i (serie.id)}
      {@const w=Math.max(100,larguras[i]||400)}
      <section class="painel" class:principal={serie.principal} style:--cor-serie={"var("+serie.cor+")"} aria-label={serie.nome}>
        <div class="nome"><i aria-hidden="true">{serie.marca}</i><span>{serie.nome}</span>{#if serie.principal&&!r.referencia_igual}<small>Sua simulação</small>{/if}</div>
        <div class="valor"><strong>{reais(valor(atual,serie))}</strong><span>{modo==="ganho"?"de ganho líquido":"de saldo líquido"}</span></div>
        <svg viewBox={"0 0 "+w+" "+(mini?130:194)} role="slider" tabindex="0" aria-label={"Período do gráfico de "+serie.nome} aria-valuemin="0" aria-valuemax={ultimo} aria-valuenow={indice} aria-valuetext={periodo(indice)+", "+data(indice)+", "+reais(valor(atual,serie))}
          onpointermove={e=>{if(e.pointerType==="mouse"||e.buttons)escolher(e);}} onpointerdown={e=>{e.currentTarget.setPointerCapture(e.pointerId);escolher(e);}} onkeydown={teclado}>
          {#each dominio.marcas as n}<line x1={esquerda} x2={w-12} y1={y(n)} y2={y(n)} stroke="var(--line)"/>{#if !mini}<text x="41" y={y(n)+4} text-anchor="end">{compacto(n)}</text>{/if}{/each}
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
          {#each [...new Set(mini?[0,ultimo]:[0,Math.floor(ultimo/2),ultimo])] as marco}<text x={x(marco,w)} y={mini?108:168} text-anchor={marco===0?"start":marco===ultimo?"end":"middle"}>{periodo(marco)}<tspan x={x(marco,w)} dy="14">{data(marco)}</tspan></text>{/each}
        </svg>
        {#each avisos(serie) as aviso}<p class="aviso-painel">{aviso.curto} <Ajuda rotulo={aviso.curto+" de "+serie.nome} texto={aviso.texto}/></p>{/each}
      </section>
    {/each}
  </div>
  <div class="rodape"><span>Total aplicado neste ponto <strong>{reais(atual.aplicado)}</strong></span><span>{modo==="saldo"?"Área cinza: depósitos realizados":"Ganho líquido = saldo líquido menos depósitos"}</span></div>
  <p class="ajuda-texto">Passe, toque e arraste ou use ← → para consultar o mesmo período em todos os títulos. Eixo vertical ajustado aos valores{modo==="saldo"?"; a área dos depósitos começa no limite inferior do eixo":""}. Sem preço de venda antecipada.</p>
</div>
<style>
  .duplicado{font-size:12px;color:var(--muted)}
  .editor{margin-top:10px;padding:14px;border:1px solid var(--line-2);background:var(--bg)}.editor>strong{font-size:13px}.editor-campos{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:12px;margin-top:12px;align-items:end}.campo-editor{display:grid;gap:6px}.campo-editor label,.editor legend{font-size:13px;font-weight:600}.campo-editor select{width:100%;min-width:0;padding:9px;background:var(--bg);color:var(--ink);border:1px solid var(--line-2);font:400 14px var(--sans)}.editor fieldset{border:0;padding:0;min-width:0}.indices{display:flex;flex-wrap:wrap;gap:4px;margin-top:6px}.indices label{position:relative;padding:8px;border:1px solid var(--line-2);font-size:12px;cursor:pointer}.indices label:has(input:checked){background:var(--ink);color:var(--bg)}.indices input{position:absolute;opacity:0}.indices label:has(input:focus-visible){outline:2px solid var(--accent-text)}.aviso-painel{font-size:11px;color:var(--muted);display:flex;align-items:center;gap:5px}@media(max-width:650px){.editor-campos{grid-template-columns:1fr}}
  .escolhas{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));align-items:start;gap:10px;margin-top:16px}.escolha{display:grid;align-content:start;gap:6px;padding:12px;border:1px dashed var(--line-2);background:var(--bg);min-width:0}.escolha label{font-size:12px;font-weight:600}.escolha select{width:100%;min-width:0;padding:9px;background:var(--bg);color:var(--ink);border:1px solid var(--line-2);font:400 14px var(--sans)}.erro{font-size:12px;color:var(--erro)}@media(max-width:650px){.escolhas{grid-template-columns:1fr}}

  .graficos{margin-top:24px;padding:24px;border:1px solid var(--line-2);border-radius:2px;background:var(--bg-2);min-width:0}.cabecalho{display:flex;align-items:center;justify-content:space-between;gap:14px;margin-bottom:8px}h2{font-size:27px;line-height:1.2}.nota{font-size:13px;color:var(--muted);line-height:1.6}.opcoes{display:flex;gap:12px;align-items:center;justify-content:space-between;flex-wrap:wrap;margin:20px 0 16px}.modos{display:inline-flex;padding:3px;border:1px solid var(--line-2);background:var(--bg);border-radius:2px}.modos button{padding:9px 15px;border:0;background:transparent;color:var(--muted);font:500 13px var(--sans);cursor:pointer}.modos button[aria-pressed="true"]{background:var(--ink);color:var(--bg)}.periodo{font-size:13px;font-weight:600;font-variant-numeric:tabular-nums}.paineis{display:grid;grid-template-columns:minmax(0,1fr) minmax(0,1fr);gap:16px}.painel{min-width:0;border:1px solid var(--line-2);border-top:3px solid var(--cor-serie);border-radius:2px;background:var(--bg);padding:14px 16px 8px}.painel.principal{outline:1px solid var(--accent-text);outline-offset:-1px}.nome{display:flex;align-items:center;gap:7px;min-height:38px;font-size:14px;font-weight:600;line-height:1.4}.nome span{min-width:0}.nome i{color:var(--cor-serie);font-style:normal}.nome small{margin-left:auto;font-size:10px;color:var(--accent-text);text-transform:uppercase;font-weight:600}.valor{display:flex;align-items:baseline;flex-wrap:wrap;gap:4px 10px;margin-top:4px}.valor strong{font:500 32px/1.2 var(--serif);color:var(--cor-serie);font-variant-numeric:tabular-nums;overflow-wrap:anywhere}.valor span{font-size:11px;color:var(--muted)}svg{display:block;width:100%;height:auto;margin-top:8px;touch-action:pan-y;cursor:crosshair;overflow:visible}svg text{font:400 12px var(--sans);fill:var(--muted)}svg:focus-visible{outline:2px solid var(--cor-serie);outline-offset:3px}.rodape{display:flex;justify-content:space-between;gap:6px 15px;flex-wrap:wrap;border-top:1px solid var(--line-2);padding-top:14px;margin-top:18px;color:var(--muted);font-size:12px}.rodape strong{color:var(--ink);font-weight:500;font-variant-numeric:tabular-nums}.ajuda-texto{color:var(--muted);font-size:12px;line-height:1.6;margin-top:12px}@media(max-width:650px){.graficos{padding:17px 14px}h2{font-size:25px}.nota{font-size:12px}.paineis{grid-template-columns:minmax(0,1fr) minmax(0,1fr);gap:10px}.painel{padding:8px 9px 3px}.opcoes{align-items:flex-start;gap:13px}.modos{width:100%}.modos button{flex:1;padding:10px}.nome{font-size:12px;min-height:35px;gap:4px;align-items:flex-start}.nome small{display:none}.valor{margin-top:2px}.valor strong{font-size:clamp(18px,5vw,22px)}.valor span{display:none}svg{margin-top:4px}svg text{font-size:11px}}
</style>
