<script lang="ts">
  import type { SerieCompleta } from "./series";
  import { PRODUTOS } from "./produtos";
  import { reais, percentual } from "./formatar";
  let { series }: { series:SerieCompleta[] }=$props();
  const maior=$derived(Math.max(...series.map(s=>s.liquido)));
  const isento=(produto:string)=>["lci","lca","debenture","poupanca"].includes(produto);
  const protecao=(produto:string)=>produto.startsWith("tesouro")?"Tesouro":produto==="debenture"?"Nenhuma":"FGC";
  const linhas = [
    {nome:"Valor líquido no vencimento", valor:(s:SerieCompleta)=>reais(s.dados.liquido)},
    {nome:"Ganho líquido", valor:(s:SerieCompleta)=>reais(s.dados.liquido-s.dados.aplicado)},
    {nome:"Rentabilidade no prazo", valor:(s:SerieCompleta)=>percentual(s.dados.rentabilidade_periodo)},
    {nome:"IR", valor:(s:SerieCompleta)=>isento(s.produto)?"—":reais(s.dados.ir)},
    {nome:"IOF", valor:(s:SerieCompleta)=>isento(s.produto)?"—":reais(s.dados.iof)},
    {nome:"Custódia", valor:(s:SerieCompleta)=>s.produto.startsWith("tesouro")?reais(s.dados.custodia):"—"},
    {nome:"Ganho acima da inflação", valor:(s:SerieCompleta)=>percentual(s.dados.ganho_real)},
    {nome:"Proteção", valor:(s:SerieCompleta)=>protecao(s.produto)},
    {nome:"Liquidez ou prazo mínimo", valor:(s:SerieCompleta)=>PRODUTOS[s.produto]!.liquidez},
    {nome:"Isento de IR", valor:(s:SerieCompleta)=>isento(s.produto)?"Sim":"Não"}
  ];
</script>
<details class="comparacao-lado"><summary>Comparar lado a lado</summary><div class="tabela-scroll"><table>
  <caption class="sr-only">Comparação dos títulos selecionados</caption>
  <thead><tr><th scope="col">Informação</th>{#each series as s}<th scope="col"><i style:color={"var("+s.cor+")"} aria-hidden="true">{s.marca}</i> {s.nome}</th>{/each}</tr></thead>
  <tbody>{#each linhas as linha}<tr><th scope="row">{linha.nome}</th>{#each series as s}<td>{linha.valor(s)}{#if linha.nome==="Valor líquido no vencimento"&&s.liquido===maior} <span class="maior" role="img" aria-label="Maior valor líquido" title="Maior valor líquido">●</span>{/if}</td>{/each}</tr>{/each}</tbody>
</table></div></details>
<style>
  details{min-width:0;margin-top:18px;padding:16px 0;border-bottom:1px solid var(--line)}.tabela-scroll{max-width:100%;margin-top:12px}table{border-collapse:separate;border-spacing:0;width:100%;table-layout:fixed;font-size:13px}th,td{padding:10px 8px;border-bottom:1px solid var(--line);text-align:left;vertical-align:top;font-variant-numeric:tabular-nums;line-height:1.5;overflow-wrap:anywhere}th:first-child{font-weight:600}thead th{background:var(--bg);font-weight:600}i{font-style:normal}.maior{color:var(--muted);font-size:10px}
  @media(max-width:650px){.tabela-scroll{overflow-x:auto}table{width:max-content;table-layout:auto}th,td{min-width:140px;max-width:180px}th:first-child{position:sticky;left:0;z-index:1;background:var(--bg);min-width:135px}}
</style>
