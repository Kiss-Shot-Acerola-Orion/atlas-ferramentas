<script lang="ts">
  import type { Dados, Campos } from "./calculo";
  import { reais, percentual, taxa } from "./formatar";
  import Ajuda from "./Ajuda.svelte";
  import Evolucao from "./Evolucao.svelte";
  import Comparacao from "./Comparacao.svelte";
  import TabelaComparacao from "./TabelaComparacao.svelte";
  import Inflacao from "./Inflacao.svelte";
  import TabelaMensal from "./TabelaMensal.svelte";
  import ValorAnimado from "./ValorAnimado.svelte";
  import type { SerieCompleta } from "./series";
  let { r, nome, usaCdi, tesouro, temAportes, selic, inicio, campos }: { campos:Campos; r:Dados; nome:string; usaCdi:boolean; tesouro:boolean; temAportes:boolean; selic:boolean; inicio?:string } = $props();
  const ganho=$derived(r.liquido-r.aplicado);
  let segmentoAtivo=$state<number|null>(null);
  let seriesCompartilhadas=$state<SerieCompleta[]>([]);
  const segmentos=$derived([
    {nome:"Ganho líquido",valor:Math.max(0,ganho),cor:"var(--accent)",texto:"var(--btn-text)"},
    {nome:"IR",valor:r.ir,cor:"var(--erro)",texto:"var(--bg)"},
    {nome:"IOF",valor:r.iof,cor:"var(--muted)",texto:"var(--bg)"},
    {nome:"Custódia",valor:r.custodia,cor:"var(--line-2)",texto:"var(--ink)"},
  ].filter(s=>s.valor>0));
  $effect(()=>{r;segmentoAtivo=null;});
  const partesNumero=(texto:string)=>texto.match(/^(.+),(\d{2})(.*)$/);
  const explicacao=(i:number)=>segmentos[i]!.nome+": "+reais(segmentos[i]!.valor)+" · "+percentual(segmentos[i]!.valor/r.rendimento)+" do rendimento bruto";
  const equivalente=$derived.by(()=>{
    if(r.equivalente===undefined)return "";
    const n=r.equivalente;
    if(r.equivalente_indexador==="prefixado")return "prefixad"+(r.equivalente_isento?"a":"o")+" de "+taxa(n)+" ao ano";
    if(r.equivalente_indexador==="cdi")return taxa(n)+" do CDI";
    return (r.equivalente_indexador==="ipca_mais"?"IPCA":"CDI")+(n<0?" − ":" + ")+taxa(Math.abs(n))+" ao ano";
  });
  const detalhes = $derived([
    ["Total aplicado", reais(r.aplicado), "Soma do valor inicial com todos os aportes, sem rendimento."],
    ["Valor bruto", reais(r.bruto), "Saldo no vencimento antes dos impostos e da custódia."],
    ["Rendimento bruto", reais(r.rendimento), "Valor bruto menos o total aplicado."],
    ["IR", reais(r.ir), "Calculado separadamente para cada parcela, com a alíquota correspondente ao seu prazo."],
    ["IR efetivo", percentual(r.ir_efetivo), "Total de IR dividido pelo rendimento bruto. Zero se não houver ganho ou se o produto for isento."],
    ["IOF", reais(r.iof), "Só incide sobre o ganho de parcelas tributadas resgatadas antes de 30 dias."],
    ...(tesouro ? [["Custódia estimada", reais(r.custodia), "Custo B3 estimado diariamente sobre o saldo pela curva. No Tesouro Selic, só sobre o excedente de R$ 10 mil nesta carteira. Não reduz a base do IR."]] : []),
    ["Taxa bruta equivalente", `${percentual(r.taxa_efetiva)} ao ano`, "Taxa antes de impostos. Na poupança, pressupõe doze aniversários completos."],
    ["Rentabilidade líquida", `${percentual(r.rentabilidade_periodo)} no prazo`, temAportes ? "Taxa equivalente dos fluxos, considerando a data de cada aporte; não é simplesmente dividir o ganho pelo total aplicado." : "Rentabilidade depois dos impostos e da custódia."],
    ["Ao ano", percentual(r.rentabilidade_ano), "Taxa anual equivalente do fluxo de aplicações e do resgate. Não é previsão para outros prazos."],
    ["Ao mês", percentual(r.rentabilidade_mes), "Taxa mensal equivalente à taxa anual líquida."],
    ...(usaCdi ? [["CDI acumulado", percentual(r.cdi_acumulado), "CDI hipotético acumulado no prazo inteiro, antes de impostos."]] : []),
    ["Em dinheiro de hoje", reais(r.poder_de_compra), "Líquido expresso em poder de compra da data inicial, usando a inflação suposta."],
  ]);
</script>
<section class="resultado" aria-label="Resultado da simulação">
  <section class="resumo surface" aria-label="Resumo">
    <p class="etiqueta">Você recebe no vencimento</p><output class="valor-final" aria-label={"Valor líquido: "+reais(r.liquido)}><ValorAnimado valor={r.liquido}/></output>
    <div class="chips"><span class="chip" class:perda={ganho<0}><strong>{reais(Math.abs(ganho))}</strong> de {ganho<0?"perda líquida":"ganho líquido"} sobre <strong>{reais(r.aplicado)}</strong> aplicados</span><span class="chip"><strong>{percentual(r.rentabilidade_periodo)}</strong> no prazo</span><span class="chip" class:perda={r.ganho_real<0}><strong>{percentual(Math.abs(r.ganho_real))}</strong> {r.ganho_real<0?"abaixo":"acima"} da inflação</span></div>
    <div class="cabecalho-barra"><strong>Como se divide o rendimento</strong><span>sobre {reais(r.aplicado)} aplicados</span></div>
    {#if r.rendimento>0&&ganho>=0}
      <svg class="destino" viewBox="0 0 1000 32" preserveAspectRatio="none" role="group" aria-label="Divisão do rendimento bruto">
        {#each segmentos as s,i}{@const largura=s.valor/r.rendimento*1000}{@const posicao=segmentos.slice(0,i).reduce((soma,p)=>soma+p.valor/r.rendimento*1000,0)}
          <rect x={posicao} width={largura} height="32" fill={s.cor} tabindex="0" role="button" aria-label={explicacao(i)} onmouseenter={()=>segmentoAtivo=i} onclick={()=>segmentoAtivo=i} onkeydown={e=>{if(e.key==="Enter"||e.key===" "){e.preventDefault();segmentoAtivo=i;}if(e.key==="Escape")segmentoAtivo=null;}}><title>{explicacao(i)}</title></rect>
        {/each}
      </svg>
      <div class="legenda-destino">{#each segmentos as s,i}<button type="button" onclick={()=>segmentoAtivo=i} title={explicacao(i)}><i style:background={s.cor}></i>{s.nome} · {reais(s.valor)}</button>{/each}<span>Rendimento bruto: {reais(r.rendimento)}</span></div>
      {#if segmentoAtivo!==null&&segmentos[segmentoAtivo]}<p class="detalhe-segmento" role="status">{explicacao(segmentoAtivo)}</p>{/if}
    {:else}<p class="perda-explicita">{ganho<0?"Perda líquida de "+reais(-ganho)+". ":""}Não há rendimento líquido positivo para repartir.</p><p class="pequeno">Rendimento bruto: {reais(r.rendimento)} · Custódia: {reais(r.custodia)}</p>{/if}
  </section>
  {#if r.aviso}<p class="alerta" role="note">{r.aviso}</p>{/if}
  <Evolucao {r} {nome} {campos} bind:seriesCompartilhadas/>
  <div class="colunas"><Comparacao {r} series={seriesCompartilhadas}/><Inflacao {r} {temAportes}/></div>
  <TabelaComparacao series={seriesCompartilhadas}/>
  <section class="equivalencia" aria-label="Taxa equivalente"><div class="cabecalho"><h2>Taxa equivalente</h2><Ajuda rotulo="taxa equivalente" texto="Iguala o saldo líquido do mesmo prazo e depósitos, considerando os impostos por parcela e a custódia original. É uma equivalência matemática: não garante oferta, liquidez ou prazo mínimo."/></div>
    {#if r.equivalente!==undefined}<p>{r.equivalente_isento?"Uma LCI/LCA":"Um CDB"} {r.equivalente_indexador==="prefixado"?"":"pagando "}<strong>{equivalente}</strong> teria o mesmo resultado.</p>
      {#if selic}<p class="nota">O modelo não oferece LCI/LCA atrelada à Selic; a equivalência usa o CDI como referência.</p>{/if}
    {:else}<p class="nota">Não há taxa equivalente válida com estas hipóteses. Confira o indexador e os valores.</p>{/if}
  </section>
  <details class="detalhes"><summary>Ver detalhes</summary><dl>{#each detalhes as [rotulo,valor,ajuda]}{@const partes=partesNumero(valor!)}<div><dt>{rotulo}{#if ["IR efetivo","Custódia estimada","Taxa bruta equivalente","IOF"].includes(rotulo!)}<Ajuda texto={ajuda!} rotulo={rotulo!}/>{/if}</dt><dd>{#if partes}<span class="inteiro">{partes[1]},</span><span>{partes[2]}</span><span class="unidade">{partes[3]!.trim()}</span>{:else}{valor}{/if}</dd></div>{/each}</dl></details>
  <TabelaMensal pontos={r.pontos} {inicio}/>
</section>
<style>
  .detalhes dd{grid-template-columns:minmax(max-content,1fr) 2.5ch 8ch;white-space:nowrap;overflow-wrap:normal}.detalhes dd span{white-space:nowrap}
  dd{display:grid;grid-template-columns:minmax(0,1fr) 2ch 8ch}.inteiro{text-align:right}.unidade{padding-left:3px;text-align:left;font-size:12px;color:var(--muted)}
  .resultado{min-width:0}.resumo{padding:26px 28px;border:1px solid var(--line-2);border-radius:2px}.etiqueta{font:600 11px var(--sans);letter-spacing:.1em;text-transform:uppercase;color:var(--accent-text)}.valor-final{display:block;font:400 clamp(38px,5vw,56px)/1.1 var(--serif);color:var(--accent-text);margin:9px 0 14px;font-variant-numeric:tabular-nums;overflow-wrap:anywhere}.chips{display:flex;gap:8px;flex-wrap:wrap;margin-bottom:25px}.chip{border:1px solid var(--line-2);border-radius:2px;padding:6px 9px;font-size:12px}.chip strong{font-weight:600}.chip.perda{color:var(--erro)}.cabecalho-barra{display:flex;justify-content:space-between;align-items:baseline;gap:8px;flex-wrap:wrap;font-size:13px;margin-bottom:10px}.cabecalho-barra strong{font-weight:500}.cabecalho-barra span{font-size:12px;color:var(--muted)}.destino{display:block;width:100%;height:32px}.destino rect{cursor:pointer}.destino rect:focus-visible{outline:2px solid var(--ink);outline-offset:-3px}.legenda-destino{display:flex;gap:8px 18px;flex-wrap:wrap;margin-top:12px;font-size:12px;color:var(--muted);align-items:center}.legenda-destino button{display:inline-flex;gap:6px;align-items:center;font:inherit;border:0;background:transparent;padding:4px 0;color:inherit;cursor:pointer}.legenda-destino i{width:9px;height:9px;flex-shrink:0}.detalhe-segmento{margin-top:12px;font-size:13px}.perda-explicita{font-size:14px;color:var(--erro);margin-top:12px}.pequeno{font-size:12px;margin-top:8px;color:var(--muted)}.colunas{display:grid;grid-template-columns:minmax(0,1fr) minmax(0,1fr);gap:20px;margin-top:24px;align-items:stretch}.equivalencia{padding:26px 0;border-bottom:1px solid var(--line)}.cabecalho{display:flex;justify-content:space-between;align-items:center;gap:14px;margin-bottom:15px}h2{font-size:24px;line-height:1.2}.equivalencia p{font-size:14px}.equivalencia strong{color:var(--accent-text);font-weight:600}.equivalencia .nota{font-size:12px;color:var(--muted);margin-top:10px}.alerta{padding:14px 16px;border-left:3px solid var(--accent-text);background:var(--bg-2);font-size:14px;margin-top:16px}.detalhes{padding:16px 0}dl{margin:10px 0 0}dl>div{display:flex;align-items:baseline;justify-content:space-between;gap:8px 16px;flex-wrap:wrap;padding:12px 0;border-bottom:1px solid var(--line)}dt{display:flex;align-items:center;gap:8px;font-size:14px;flex:1 1 180px}dd{margin:0 0 0 auto;font-variant-numeric:tabular-nums;text-align:right;font-size:14px;overflow-wrap:anywhere;max-width:100%}@media(max-width:1250px){.colunas{grid-template-columns:1fr;gap:18px}}@media(max-width:650px){.resumo{padding:22px 20px}.chip{font-size:11px;padding:6px 8px}.chip:first-child{flex-basis:100%}.chips{gap:6px;margin-bottom:20px}.valor-final{font-size:45px}.cabecalho-barra span{width:100%}.colunas{gap:18px}}
</style>
