<script lang="ts">
  import init from "./wasm/motor_wasm.js";
  import { calcular } from "./calculo";
  import { PRODUTOS, INDICES, type Indice } from "./produtos";
  import { INDICADORES, type IndicadorId } from "./indicadores";
  import CampoNumero from "./CampoNumero.svelte";
  import Ajuda from "./Ajuda.svelte";
  import Resultados from "./Resultados.svelte";
  let produto = $state("cdb"), indice = $state<Indice>("prefixado");
  let valor = $state("10.000,00"), aporte = $state("");
  let prazo = $state("12"), unidade = $state("meses");
  const hoje = new Date();
  const iso = (data: Date) => `${data.getFullYear()}-${String(data.getMonth()+1).padStart(2,"0")}-${String(data.getDate()).padStart(2,"0")}`;
  let inicio = $state(iso(hoje)), fim = $state(iso(new Date(hoje.getFullYear()+1,hoje.getMonth(),hoje.getDate())));
  let ipcaMensal = $state(true);
  let taxas = $state<Record<Indice, string>>({ prefixado: "12", cdi: "100", cdi_mais: "1", ipca_mais: "6", selic_mais: "0", poupanca: "0" });
  let indicadores = $state<Record<IndicadorId, string>>({ cdi: INDICADORES.cdi.valor, ipca: INDICADORES.ipca.valor, selic: INDICADORES.selic.valor, tr: INDICADORES.tr.valor });
  let pronto = $state(false), falhaMotor = $state(false);
  init().then(() => pronto = true).catch(e => { falhaMotor = true; console.error(e); });
  const info = $derived(PRODUTOS[produto]!);
  const usaCdi = $derived(indice === "cdi" || indice === "cdi_mais");
  const usados = $derived<IndicadorId[]>([...(usaCdi ? ["cdi" as const] : []), ...(indice === "selic_mais" || produto === "poupanca" ? ["selic" as const] : []), ...(produto === "poupanca" ? ["tr" as const] : []), "ipca"]);
  const outros = $derived((Object.keys(INDICADORES) as IndicadorId[]).filter(chave => !usados.includes(chave)));
  const aporteAtivo = $derived(unidade !== "dias" ? aporte : "0");
  const calculo = $derived(pronto ? calcular({ produto, indice, valor, aporte: aporteAtivo, prazo, unidade, inicio, fim, taxa: taxas[indice], ...indicadores, ipcaMensal }) : null);
  const erroDe = (campo: string) => calculo?.erro?.campo === campo ? calculo.erro.mensagem : undefined;
  function mudarProduto(e: Event) {
    produto = (e.currentTarget as HTMLSelectElement).value;
    if (!PRODUTOS[produto]!.indices.includes(indice)) indice = PRODUTOS[produto]!.indices[0]!;
  }
  let escuro = $state(document.documentElement.dataset.theme === "dark");
  function alternarTema() {
    escuro = !escuro; document.documentElement.dataset.theme = escuro ? "dark" : "light";
    try { localStorage.setItem("atlas-tema", escuro ? "dark" : "light"); } catch { /* tema nesta sessão */ }
  }
  const ajudaIndicador = (chave: IndicadorId) => ({ cdi: "CDI anualizado, suposto constante. É uma hipótese editável, não uma previsão.", selic: "Meta Selic anual, suposta constante. A taxa além da Selic é combinada pelos fatores de rendimento.", ipca: "IPCA acumulado em 12 meses, usado como hipótese anual de inflação futura.", tr: "Taxa Referencial mensal do período iniciado na data de referência. Suposta igual nos próximos meses." })[chave];
</script>

<header class="topo surface"><div class="container topo-linha"><span class="marca"><img src="/favicon.svg" alt="" width="30" height="30"/><span>Atlas Ferramentas</span></span><button type="button" class="tema" onclick={alternarTema} aria-label={escuro ? "Mudar para o tema claro" : "Mudar para o tema escuro"}>{escuro ? "☀" : "☾"}</button></div></header>
<main class="container">
  <p class="etiqueta">Calculadora de renda fixa</p><h1>Veja seu dinheiro crescer.</h1>
  <div class="layout">
    <form class="formulario" onsubmit={e => e.preventDefault()} novalidate>
      <div class="campo-grupo"><label for="produto">O que você quer simular?</label><select id="produto" class="campo" value={produto} onchange={mudarProduto}>{#each Object.entries(PRODUTOS) as [id,p]}<option value={id}>{p.nome}</option>{/each}</select></div>
      <aside class="sobre" aria-label="Sobre este produto"><h2>Sobre este produto</h2><p>{info.emissor}</p><div class="rotulo-linha"><span>{produto.startsWith("tesouro") ? "Garantia do Tesouro Nacional" : produto === "debenture" ? "Sem FGC" : "Cobertura do FGC"}</span><Ajuda rotulo="garantia" texto={info.garantia}/></div><p>{info.imposto}</p><p class="liquidez">{info.liquidez}</p></aside>
      <div class="dupla"><CampoNumero id="valor" rotulo="Valor inicial (R$)" bind:valor erro={erroDe("valor")}/><CampoNumero id="aporte" rotulo="Aporte mensal (R$)" bind:valor={aporte} erro={erroDe("aporte")} desativado={unidade === "dias"} explicacao="Opcional. Primeiro aporte após um mês; não há aporte no vencimento. Cada parcela tem seu próprio prazo e impostos."/></div>
      {#if unidade === "dias"}<p class="nota">Aportes desativados em dias. Use meses inteiros ou datas.</p>{/if}
      <div class="campo-grupo"><label for="unidade">Como informar o prazo?</label><select id="unidade" class="campo" bind:value={unidade}><option value="meses">Em meses</option><option value="anos">Em anos</option><option value="dias">Em dias</option><option value="datas">Por datas</option></select></div>
      {#if unidade === "datas"}
        <div class="campo-grupo"><label for="data_inicio">Data de aplicação</label><input type="date" id="data_inicio" class="campo" min="1900-01-01" max="2400-12-31" bind:value={inicio} aria-invalid={!!erroDe("data_inicio")} aria-describedby={erroDe("data_inicio") ? "data_inicio-erro" : undefined}/>{#if erroDe("data_inicio")}<p class="msg-erro" id="data_inicio-erro">{erroDe("data_inicio")}</p>{/if}</div>
        <div class="campo-grupo"><label for="data_fim">Data de vencimento</label><input type="date" id="data_fim" class="campo" min="1900-01-01" max="2400-12-31" bind:value={fim} aria-invalid={!!erroDe("data_fim")} aria-describedby={erroDe("data_fim") ? "data_fim-erro" : undefined}/>{#if erroDe("data_fim")}<p class="msg-erro" id="data_fim-erro">{erroDe("data_fim")}</p>{/if}</div>
      {:else}<CampoNumero id="prazo" rotulo={`Prazo (${unidade})`} bind:valor={prazo} erro={erroDe("prazo")} explicacao="Meses equivalem a 365/12 dias, arredondados. Com aportes, use meses inteiros. Por datas, os dias são contados no calendário."/>{/if}
      {#if calculo?.resultado}<p class="nota">Equivale a {calculo.resultado.dias.toLocaleString("pt-BR")} dias corridos.</p>{/if}
      {#if info.indices.length > 1}<div class="campo-grupo"><label for="indice">Como rende?</label><select id="indice" class="campo" bind:value={indice}>{#each info.indices as id}<option value={id}>{INDICES[id].nome}</option>{/each}</select></div>{/if}
      {#if indice !== "poupanca"}<CampoNumero id="taxa" rotulo={INDICES[indice].taxa} bind:valor={taxas[indice]} erro={erroDe("taxa")} explicacao={indice === "cdi" ? "100 significa 100% do CDI. Cada indexador mantém sua própria taxa." : indice.endsWith("mais") ? "Combina indicador e adicional por multiplicação de fatores. O adicional pode ser zero ou negativo, acima de −100%." : "Taxa fixa ao ano. Cada indexador mantém sua própria taxa ao alternar."}/>{/if}
      {#if produto === "lci" && indice === "ipca_mais"}<div class="campo-grupo"><div class="rotulo-linha"><label for="atualizacao">Atualização do IPCA</label><Ajuda rotulo="atualização do IPCA" texto="O prazo mínimo da LCI depende da periodicidade de atualização. Confira o contrato; não é a frequência de pagamento de juros."/></div><select id="atualizacao" class="campo" bind:value={ipcaMensal}><option value={true}>Mensal</option><option value={false}>Anual / não mensal</option></select></div>{/if}
      <div class="indicadores"><p class="etiqueta">Hipóteses editáveis</p>{#each usados as chave}<CampoNumero id={chave} rotulo={INDICADORES[chave].rotulo} bind:valor={indicadores[chave]} erro={erroDe(chave)} explicacao={ajudaIndicador(chave)} referencia={`Referência de ${INDICADORES[chave].data}, edite à vontade.`}/>{/each}</div>
      {#if outros.length}<details class="hipoteses"><summary>Hipóteses para as comparações</summary>{#each outros as chave}<CampoNumero id={chave} rotulo={INDICADORES[chave].rotulo} bind:valor={indicadores[chave]} erro={erroDe(chave)} explicacao={ajudaIndicador(chave)} referencia={`Referência de ${INDICADORES[chave].data}, edite à vontade.`}/>{/each}</details>{/if}
      {#if calculo?.erro && outros.some(chave => chave === calculo.erro?.campo)}<p class="msg-erro" role="alert">Abra “Hipóteses para as comparações”: {calculo.erro.mensagem}</p>{/if}
    </form>
    <div class="coluna-resultado">
      {#if falhaMotor}<p class="msg-erro" role="alert">Não foi possível carregar o motor de cálculo. Feche e abra o aplicativo.</p>
      {:else if !pronto}<p role="status">Carregando o motor…</p>
      {:else if calculo?.erro}<section class="resumo-vazio surface" aria-live="polite"><h2>Resultado da simulação</h2><p>{calculo.erro.campo === "geral" ? calculo.erro.mensagem : "Corrija o campo indicado para ver o resultado."}</p></section>
      {:else if calculo?.resultado}<Resultados r={calculo.resultado} nome={info.nome} {usaCdi} tesouro={!!info.custodia} temAportes={aporteAtivo !== "" && aporteAtivo !== "0"}/>{/if}
    </div>
  </div>
  <footer class="avisos"><span>Simulação educativa, sem recomendação de investimento.</span><details><summary>Saiba mais</summary><p>Indicadores são hipóteses constantes, não previsões. Referências consultadas em 14/11/2026: Selic 14/11, CDI e TR 12/11, IPCA referente a outubro. Os valores são editáveis.</p><p>Usamos 365 dias por ano e dias úteis aproximados. Por datas, aportes e aniversários usam o calendário, mas a remuneração dos títulos continua aproximada. Regras atuais, sem reconstrução de regimes históricos.</p><p>Custódia estimada sobre a curva, sem preço de mercado ou taxa da instituição. A isenção considera só esta carteira; outros investimentos podem consumir o limite. Sem resgate antecipado, juros semestrais ou marcação a mercado.</p><p>Poupança: somente aniversários completos. Depósitos nos dias 29–31 têm aniversário no dia 1º do mês seguinte. O modo numérico usa meses aproximados.</p><p>Fontes: <a href="https://www.bcb.gov.br/estatisticas/remuneradepositospoupanca" target="_blank" rel="noreferrer">Banco Central</a>, <a href="https://www.tesourodireto.com.br/b/impostos-e-taxas-no-tesouro-direto" target="_blank" rel="noreferrer">Tesouro Direto</a> e <a href="https://www.fgc.org.br/sobre-garantia-fgc" target="_blank" rel="noreferrer">FGC</a>.</p></details></footer>
</main>

<style>
  .topo{border-bottom:1px solid var(--line-2)}.topo-linha{display:flex;align-items:center;justify-content:space-between;height:68px}.marca{display:flex;align-items:center;gap:12px;font:400 25px var(--serif)}.tema{width:40px;height:40px;border:1px solid var(--line-2);border-radius:var(--r);background:transparent;color:var(--ink);font-size:20px;cursor:pointer}main{padding-top:40px;padding-bottom:40px}h1{font-size:clamp(34px,5vw,46px);line-height:1.1;margin:8px 0 36px}.layout{display:grid;grid-template-columns:300px minmax(0,1fr);gap:32px;align-items:start}.formulario{display:grid;gap:20px;min-width:0}.dupla{display:grid;grid-template-columns:1fr 1fr;gap:12px;align-items:start}.dupla :global(.rotulo-linha){min-height:48px}.sobre{padding:16px;background:var(--bg-2);border-left:2px solid var(--accent-text);font-size:13px;line-height:1.5}.sobre h2{font:600 13px var(--sans);margin-bottom:10px}.sobre p+p{margin-top:7px}.sobre .rotulo-linha{margin:8px 0;justify-content:space-between}.liquidez{color:var(--muted)}.nota{font-size:12px;color:var(--muted);margin-top:-12px}.indicadores{display:grid;gap:18px}.indicadores .etiqueta{margin-bottom:-6px}.hipoteses :global(.campo-grupo){margin-top:18px}.coluna-resultado{min-width:0}.resumo-vazio{padding:28px;border:1px solid var(--line-2)}.resumo-vazio h2{font-size:24px;margin-bottom:16px}.avisos{display:flex;gap:8px 18px;flex-wrap:wrap;align-items:baseline;border-top:1px solid var(--line);margin-top:36px;padding-top:18px;font-size:13px;color:var(--muted)}.avisos details{border:0;padding:0;flex:1 1 130px}.avisos p{margin-top:12px;max-width:90ch}.avisos summary{text-decoration:underline}.etiqueta{font:600 11px var(--sans);text-transform:uppercase;letter-spacing:.1em;color:var(--accent-text)}@media(max-width:860px){.layout{grid-template-columns:1fr;gap:30px}.formulario{max-width:none}.indicadores{grid-template-columns:1fr 1fr}.indicadores .etiqueta{grid-column:1/-1}}@media(max-width:500px){main{padding-top:28px}.layout{gap:26px}.indicadores{grid-template-columns:1fr}.marca{font-size:22px}h1{margin-bottom:28px}}
</style>
