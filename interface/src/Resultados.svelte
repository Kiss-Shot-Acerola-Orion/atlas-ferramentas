<script lang="ts">
  import type { Dados } from "./calculo";
  import { reais, percentual, taxa } from "./formatar";
  import Ajuda from "./Ajuda.svelte";
  import Evolucao from "./Evolucao.svelte";
  let { r, nome, usaCdi, tesouro, temAportes }: { r: Dados; nome: string; usaCdi: boolean; tesouro: boolean; temAportes: boolean } = $props();
  const ganho = $derived(r.liquido - r.aplicado);
  const segmentos = $derived([
    { nome: "Aplicado", valor: r.aplicado, cor: "var(--graf-aplicado)" },
    { nome: "Ganho líquido", valor: Math.max(0, ganho), cor: "var(--graf-ganho)" },
    { nome: "IR", valor: r.ir, cor: "var(--graf-ir)" },
    { nome: "IOF", valor: r.iof, cor: "var(--graf-iof)" },
    { nome: "Custódia", valor: r.custodia, cor: "var(--graf-custodia)" },
  ].filter(s => s.valor > 0));
  const comparacoes = $derived([{ nome: "Sua simulação", liquido: r.liquido, diferenca: 0 }, ...r.comparacoes]);
  const maior = $derived(Math.max(...comparacoes.map(c => c.liquido), 1));
  const escalaTaxas = $derived(Math.max(Math.abs(r.rentabilidade_periodo), Math.abs(r.inflacao_periodo), 0.001));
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
  <div class="resumo surface">
    <p class="etiqueta">Você recebe no vencimento</p><output class="valor-final" aria-label="Valor líquido">{reais(r.liquido)}</output>
    <div class="rotulo-linha"><h2 class="titulo-destino">Para onde vai o seu dinheiro</h2><Ajuda rotulo="destino do dinheiro" texto="A barra reparte o valor bruto entre o aplicado, o ganho líquido e os custos. Passe sobre cada parte para ver o valor. Os números exatos também estão em Ver detalhes." /></div>
    {#if ganho >= 0}
      <svg class="destino" viewBox="0 0 100 10" preserveAspectRatio="none" role="img" aria-label={segmentos.map(s => `${s.nome}: ${reais(s.valor)}`).join("; ")}>{#each segmentos as s, i}<rect x={segmentos.slice(0,i).reduce((soma,parte)=>soma+parte.valor/r.bruto*100,0)} y="0" width={s.valor/r.bruto*100} height="10" fill={s.cor}><title>{s.nome}: {reais(s.valor)}</title></rect>{/each}</svg>
      <div class="legenda-destino">{#each segmentos as s}<span><i style:background={s.cor}></i>{s.nome}</span>{/each}</div>
    {:else}
      <p class="perda">Perda líquida de {reais(-ganho)} sobre {reais(r.aplicado)} aplicados.</p><svg class="destino" viewBox="0 0 100 10" preserveAspectRatio="none" role="img" aria-label={`Restam ${reais(r.liquido)} de ${reais(r.aplicado)} aplicados.`}><rect width="100" height="10" fill="var(--graf-ir)"/><rect width={Math.max(0,r.liquido/r.aplicado*100)} height="10" fill="var(--graf-aplicado)"/></svg>
    {/if}
  </div>
  {#if r.aviso}<p class="alerta" role="note">{r.aviso}</p>{/if}
  <section class="bloco evolucao-bloco" aria-label="Evolução comparada dos títulos"><h2>Como cada título evolui</h2><Evolucao pontos={r.pontos}/></section>
  <section class="bloco" aria-label="Comparação automática">
    <div class="rotulo-linha"><h2>No mesmo prazo e com os mesmos aportes</h2><Ajuda rotulo="comparação automática" texto="Compara valores líquidos com os mesmos depósitos e prazo, usando as hipóteses editáveis. Não compara liquidez nem riscos e não indica qual produto escolher."/></div>
    <div class="barras-comparacao">{#each comparacoes as c,i}<div class="comparacao"><div class="linha-valor"><span>{i===0 ? `${nome} · sua simulação` : c.nome}</span><strong>{reais(c.liquido)}</strong></div><svg viewBox="0 0 100 12" preserveAspectRatio="none" role="img" aria-label={`${c.nome}: ${reais(c.liquido)}`}><rect width="100" height="12" fill="var(--bg-2)"/><rect width={Math.max(0,c.liquido/maior*100)} height="12" fill={i===0 ? "var(--accent-text)" : "var(--muted)"}/></svg></div>{/each}</div>
    <details><summary>Valores da comparação</summary><div class="tabela-scroll"><table><caption class="sr-only">Valores líquidos e diferença para sua simulação</caption><thead><tr><th>Produto</th><th>Líquido</th><th>Diferença</th></tr></thead><tbody>{#each comparacoes as c}<tr><th scope="row">{c.nome}</th><td>{reais(c.liquido)}</td><td>{c.diferenca>0 ? "+" : ""}{reais(c.diferenca)}</td></tr>{/each}</tbody></table></div></details>
  </section>
  <section class="bloco" aria-label="Rendimento e inflação">
    <div class="rotulo-linha"><h2>Além dos números</h2><Ajuda rotulo="ganho real" texto={temAportes ? "O ganho real compara o líquido com cada depósito corrigido desde sua própria data. As barras mostram a taxa equivalente do fluxo e a inflação no prazo inteiro; não são uma subtração simples." : "O ganho real desconta a inflação pela divisão dos fatores, não pela subtração dos percentuais."}/></div>
    {#each [{nome:"Rendimento líquido",valor:r.rentabilidade_periodo,cor:"var(--accent-text)"},{nome:r.inflacao_periodo<0 ? "Deflação" : "Inflação no prazo",valor:r.inflacao_periodo,cor:"var(--muted)"}] as b}<div class="linha-valor"><span>{b.nome}</span><strong>{percentual(b.valor)}</strong></div><svg class="barra-taxa" viewBox="0 0 100 10" preserveAspectRatio="none" role="img" aria-label={`${b.nome}: ${percentual(b.valor)}`}><rect width="100" height="10" fill="var(--bg-2)"/><rect x={b.valor<0 ? 50-Math.abs(b.valor)/escalaTaxas*50 : 50} width={Math.abs(b.valor)/escalaTaxas*50} height="10" fill={b.cor}/><line x1="50" x2="50" y1="0" y2="10" stroke="var(--line-2)" stroke-width=".3"/></svg>{/each}
    <p class="ganho-real">Ganho real <strong>{percentual(r.ganho_real)}</strong></p>
  </section>
  <section class="bloco equivalencia" aria-label="Taxa equivalente"><div class="rotulo-linha"><h2>Taxa equivalente</h2><Ajuda rotulo="taxa equivalente" texto="Encontra a taxa que iguala o líquido com o mesmo prazo e depósitos. Considera impostos por parcela e a custódia original. É uma equivalência matemática, sem garantir oferta, liquidez ou prazo mínimo de LCI/LCA."/></div>
    {#if r.equivalente!==undefined}<p>Para render o mesmo, {r.equivalente_isento ? "uma LCI/LCA precisaria pagar" : "um CDB precisaria pagar"} <strong>{taxa(r.equivalente)} {r.equivalente_cdi ? "do CDI" : "ao ano"}</strong>.</p><p class="muted pequeno">O isento costuma precisar de uma taxa menor porque não paga IR.</p>{:else}<p class="muted">Não há taxa equivalente válida com estas hipóteses. Confira o CDI e os valores.</p>{/if}
  </section>
  <details class="detalhes"><summary>Ver detalhes</summary><dl>{#each detalhes as [rotulo,valor,ajuda]}<div><dt class="rotulo-linha">{rotulo}<Ajuda texto={ajuda} {rotulo}/></dt><dd>{valor}</dd></div>{/each}</dl></details>
  <details><summary>Tabela mês a mês</summary><div class="tabela-scroll"><table><caption>A última linha inclui o vencimento, mesmo em mês incompleto.</caption><thead><tr><th>Mês / prazo</th><th>Aplicado</th><th>Bruto</th><th>Rendimento</th></tr></thead><tbody>{#each r.pontos as p,i}<tr><th scope="row">{i===0 ? "Início" : i===r.pontos.length-1 ? `Vencimento (dia ${p.dia})` : `Mês ${i} (dia ${p.dia})`}</th><td>{reais(p.aplicado)}</td><td>{reais(p.bruto)}</td><td>{reais(p.rendimento)}</td></tr>{/each}</tbody></table></div></details>
</section>
<style>
  @media(min-width:1250px){.resultado{display:grid;grid-template-columns:minmax(0,1fr) minmax(0,1fr);column-gap:28px;align-items:start}.resumo,.alerta,.evolucao-bloco,.equivalencia{grid-column:1/-1}.bloco{min-width:0}}
  .etiqueta{font:600 11px/1.5 var(--sans);text-transform:uppercase;letter-spacing:.1em;color:var(--accent-text)}
  .resumo{padding:28px;border:1px solid var(--line-2);border-radius:var(--r);box-shadow:var(--card-shadow)}.valor-final{display:block;font:400 clamp(38px,5vw,54px)/1.1 var(--serif);color:var(--accent-text);margin:12px 0 24px;overflow-wrap:anywhere;font-variant-numeric:tabular-nums}.titulo-destino{font:500 14px var(--sans);margin:0}.destino{display:block;width:100%;height:22px;margin:16px 0 12px}.legenda-destino{display:flex;gap:8px 15px;flex-wrap:wrap;font-size:12px}.legenda-destino span{display:flex;align-items:center;gap:5px}.legenda-destino i{width:9px;height:9px}.perda{color:var(--erro);font-size:14px}.bloco{padding:26px 0;border-bottom:1px solid var(--line)}h2{font-size:23px;line-height:1.2;margin:0 0 16px}.rotulo-linha h2{margin:0;flex:1}.rotulo-linha{margin-bottom:14px}.barras-comparacao{display:grid;gap:15px;margin:20px 0}.linha-valor{display:flex;align-items:baseline;justify-content:space-between;gap:8px 16px;flex-wrap:wrap;font-size:14px;margin-bottom:6px}.linha-valor strong{font-weight:500;font-variant-numeric:tabular-nums}.comparacao svg{display:block;width:100%;height:12px}.barra-taxa{display:block;width:100%;height:10px;margin-bottom:16px}.ganho-real{display:flex;justify-content:space-between;margin-top:22px}.ganho-real strong{font-weight:500;color:var(--accent-text)}.equivalencia strong{font-weight:600}.equivalencia p+p{margin-top:8px}.pequeno{font-size:13px}.alerta{padding:14px 16px;border-left:3px solid var(--accent-text);background:var(--bg-2);font-size:14px;margin-top:16px}dl{margin:10px 0 0}dl>div{display:flex;align-items:baseline;justify-content:space-between;gap:8px 16px;flex-wrap:wrap;padding:12px 0;border-bottom:1px solid var(--line)}dt{font-size:14px;flex:1 1 180px}dt.rotulo-linha{margin:0}dd{margin:0 0 0 auto;font-variant-numeric:tabular-nums;text-align:right;font-size:14px;overflow-wrap:anywhere;max-width:100%}.tabela-scroll{overflow-x:auto;margin-top:12px}table{width:100%;border-collapse:collapse;font-size:13px}th,td{padding:10px 8px;border-bottom:1px solid var(--line);text-align:right;font-variant-numeric:tabular-nums}th:first-child{text-align:left;font-weight:500}thead th{font-weight:600}caption{text-align:left;color:var(--muted);font-size:12px;padding:8px}td{white-space:nowrap}@media(max-width:500px){.resumo{padding:22px}.bloco{padding:22px 0}h2{font-size:21px}.linha-valor span{flex:1 1 140px}}
</style>
