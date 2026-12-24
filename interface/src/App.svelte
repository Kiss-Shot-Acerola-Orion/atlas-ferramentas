<script lang="ts">
  import { onMount, tick } from "svelte";
  import { reais } from "./formatar";
  import init from "./wasm/motor_wasm.js";
  import { calcular } from "./calculo";
  import { PRODUTOS, INDICES, type Indice } from "./produtos";
  import { buscarIndicadoresRemotos, carregarIndicadoresIniciais, mesReferencia, type IndicadorId, type PacoteIndicadores } from "./indicadores";
  import app from "../../app/package.json";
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
  const pacoteInicial = carregarIndicadoresIniciais();
  let pacote = $state<PacoteIndicadores>(pacoteInicial);
  const referencias = $derived(pacote.indicadores);
  let indicadores = $state<Record<IndicadorId, string>>({ cdi: pacoteInicial.indicadores.cdi.valor, ipca: pacoteInicial.indicadores.ipca.valor, selic: pacoteInicial.indicadores.selic.valor, tr: pacoteInicial.indicadores.tr.valor });
  let atualizando = $state(false);
  let avisoAtualizacao = $state("");
  let pronto = $state(false), falhaMotor = $state(false);
  init().then(() => pronto = true).catch(e => { falhaMotor = true; console.error(e); });
  const info = $derived(PRODUTOS[produto]!);
  const usaCdi = $derived(indice === "cdi" || indice === "cdi_mais");
  const usados = $derived<IndicadorId[]>([...(usaCdi ? ["cdi" as const] : []), ...(indice === "selic_mais" || produto === "poupanca" ? ["selic" as const] : []), ...(produto === "poupanca" ? ["tr" as const] : []), "ipca"]);
  const outros = $derived((["selic", "cdi", "ipca", "tr"] as IndicadorId[]).filter(chave => !usados.includes(chave)));
  async function atualizarIndicadores() {
    if (atualizando) return;
    atualizando = true;
    avisoAtualizacao = "";
    const anterior = pacote;
    try {
      const novo = await buscarIndicadoresRemotos();
      let mudouValor = false;
      let manteveEditado = false;
      for (const chave of ["selic", "cdi", "ipca", "tr"] as IndicadorId[]) {
        const valorNovo = novo.indicadores[chave].valor;
        const valorAnterior = anterior.indicadores[chave].valor;
        if (valorNovo !== valorAnterior) mudouValor = true;
        if (indicadores[chave] === valorAnterior) {
          indicadores[chave] = valorNovo;
        } else if (valorNovo !== valorAnterior) {
          manteveEditado = true;
        }
      }
      pacote = novo;
      if (mudouValor || novo.consultado_em !== anterior.consultado_em) {
        avisoAtualizacao = manteveEditado
          ? `Indicadores atualizados (${novo.consultado_em}); valores editados por você foram mantidos.`
          : `Indicadores atualizados (${novo.consultado_em}).`;
      } else {
        avisoAtualizacao = `Indicadores já estão na versão mais recente (${novo.consultado_em}).`;
      }
    } catch {
      avisoAtualizacao = `Não foi possível atualizar agora. Seguimos com os dados de ${anterior.consultado_em}.`;
    } finally {
      atualizando = false;
    }
  }
  const aporteAtivo = $derived(unidade !== "dias" ? aporte : "0");
  const campos = $derived({ produto, indice, valor, aporte: aporteAtivo, prazo, unidade, inicio, fim, taxa: taxas[indice], ...indicadores, ipcaMensal });
  const calculo = $derived(pronto ? calcular(campos) : null);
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

  let alvoResultado:HTMLDivElement;
  let formulario:HTMLFormElement;
  let cabeFormulario=$state(false);
  function medirFormulario(){if(formulario)cabeFormulario=window.innerWidth>860&&Math.ceil(formulario.getBoundingClientRect().height)<=window.innerHeight-32;}
  let abaixoDaTela=$state(false);
  const isento=$derived(["lci","lca","debenture","poupanca"].includes(produto));
  const unidades=[{id:"meses",nome:"Meses"},{id:"anos",nome:"Anos"},{id:"dias",nome:"Dias"},{id:"datas",nome:"Datas"}];
  const nomesIndicadores={cdi:"CDI esperado",ipca:"Inflação esperada",selic:"Selic esperada",tr:"TR esperada"};
  function atualizarAtalho(){abaixoDaTela=!!alvoResultado&&alvoResultado.getBoundingClientRect().top>=window.innerHeight;}
  onMount(()=>{
    atualizarAtalho();
    medirFormulario();
    const observador=new ResizeObserver(medirFormulario);
    observador.observe(formulario);
    window.addEventListener('resize',medirFormulario);
    window.addEventListener("scroll",atualizarAtalho,{passive:true});
    window.addEventListener("resize",atualizarAtalho);
    return ()=>{observador.disconnect();window.removeEventListener("resize",medirFormulario);window.removeEventListener("scroll",atualizarAtalho);window.removeEventListener("resize",atualizarAtalho);};
  });
  $effect(()=>{calculo;tick().then(atualizarAtalho);});
  function irAoResultado(){
    alvoResultado.scrollIntoView({behavior:matchMedia("(prefers-reduced-motion: reduce)").matches?"instant":"smooth",block:"start"});
    alvoResultado.focus({preventScroll:true});
  }
</script>

<header class="topo surface"><div class="container topo-linha"><span class="marca"><img src="/favicon.svg" alt="" width="30" height="30"/><span>Atlas Ferramentas</span></span><button type="button" class="tema" onclick={alternarTema} aria-label={escuro?"Mudar para o tema claro":"Mudar para o tema escuro"}>{escuro?"☀":"☾"}</button></div></header>
<main class="container">
  <p class="etiqueta">Calculadora de renda fixa</p><h1>Veja seu dinheiro crescer.</h1>
  <div class="layout">
    <form bind:this={formulario} class="formulario" class:fixa={cabeFormulario} onsubmit={e=>e.preventDefault()} novalidate>
      <fieldset class="passo"><legend><span class="numero">1</span>Produto</legend>
        <div class="campo-grupo"><label for="produto">O que você quer simular?</label><select id="produto" class="campo" value={produto} onchange={mudarProduto}>{#each Object.entries(PRODUTOS) as [id,p]}<option value={id}>{p.nome}</option>{/each}</select></div>
        <div class="selos" aria-label="Características do produto">
          <Ajuda rotulo="garantia" texto={info.garantia} selo={produto.startsWith("tesouro")?"Tesouro":produto==="debenture"?"Sem FGC":"FGC"}/>
          <Ajuda rotulo="impostos" texto={info.imposto} selo={isento?"Isento de IR":"IR regressivo"}/>
          <Ajuda rotulo="liquidez" texto={info.liquidez} selo={produto==="poupanca"?"Saque disponível":produto.startsWith("tesouro")?"Recompra":produto==="debenture"?"Mercado secundário":"Liquidez: contrato"}/>
        </div>
      </fieldset>
      <fieldset class="passo"><legend><span class="numero">2</span>Quanto</legend>
        <div class="dupla"><CampoNumero id="valor" rotulo="Valor inicial" prefixo="R$" bind:valor erro={erroDe("valor")}/><CampoNumero id="aporte" rotulo="Aporte por mês" prefixo="R$" placeholder="opcional" bind:valor={aporte} erro={erroDe("aporte")} desativado={unidade==="dias"}/></div>
        <p class="nota">{unidade==="dias"?"Aportes desativados em dias. Use meses ou datas.":"Sem aporte no vencimento."}</p>
      </fieldset>
      <fieldset class="passo"><legend><span class="numero">3</span>Por quanto tempo</legend>
        <div class="segmentos" role="radiogroup" aria-label="Como informar o prazo?">{#each unidades as u}<label><input type="radio" name="unidade" value={u.id} bind:group={unidade}/>{u.nome}</label>{/each}</div>
        {#if unidade==="datas"}
          <div class="datas">
            <div class="campo-grupo"><label for="data_inicio">Data de aplicação</label><input type="date" id="data_inicio" class="campo" min="1900-01-01" max="2400-12-31" bind:value={inicio} aria-invalid={!!erroDe("data_inicio")} aria-describedby={erroDe("data_inicio")?"data_inicio-erro":undefined}/>{#if erroDe("data_inicio")}<p class="msg-erro" id="data_inicio-erro">{erroDe("data_inicio")}</p>{/if}</div>
            <div class="campo-grupo"><label for="data_fim">Data de vencimento</label><input type="date" id="data_fim" class="campo" min="1900-01-01" max="2400-12-31" bind:value={fim} aria-invalid={!!erroDe("data_fim")} aria-describedby={erroDe("data_fim")?"data_fim-erro":undefined}/>{#if erroDe("data_fim")}<p class="msg-erro" id="data_fim-erro">{erroDe("data_fim")}</p>{/if}</div>
          </div>
        {:else}
          <div class="prazo-unido"><CampoNumero id="prazo" rotulo="Prazo" sufixo={unidade} bind:valor={prazo} erro={erroDe("prazo")} explicacao="Meses equivalem a 365/12 dias arredondados. Com aportes, use meses inteiros. Por datas, usamos o calendário."/></div>
        {/if}
        {#if calculo?.resultado}<p class="nota">Equivale a {calculo.resultado.dias.toLocaleString("pt-BR")} dias corridos.</p>{/if}
      </fieldset>
      <fieldset class="passo"><legend><span class="numero">4</span>Quanto rende</legend>
        {#if info.indices.length>1}<div class="segmentos indices" style:grid-template-columns={"repeat("+Math.min(info.indices.length,2)+",1fr)"} role="radiogroup" aria-label="Como rende?">{#each info.indices as id}<label><input type="radio" name="indice" value={id} bind:group={indice}/>{INDICES[id].nome}</label>{/each}</div>{/if}
        {#if indice!=="poupanca"}<CampoNumero id="taxa" rotulo={indice==="cdi"?"Percentual do CDI":indice.endsWith("mais")?"Adicional":"Taxa"} sufixo={indice==="cdi"?"% do CDI":"% a.a."} bind:valor={taxas[indice]} erro={erroDe("taxa")} explicacao={indice==="cdi"?"100 significa 100% do CDI. Cada indexador mantém sua própria taxa.":indice.endsWith("mais")?"Combina indicador e adicional pela multiplicação dos fatores. O adicional pode ser negativo, acima de −100%.":"Taxa fixa ao ano. Cada indexador mantém sua própria taxa ao alternar."}/>{/if}
        {#if produto==="lci"&&indice==="ipca_mais"}<div class="campo-grupo atualizacao"><div class="rotulo-linha"><label for="atualizacao">Atualização do IPCA</label><Ajuda rotulo="atualização do IPCA" texto="O prazo mínimo da LCI depende da periodicidade de atualização. Confira o contrato."/></div><select id="atualizacao" class="campo" bind:value={ipcaMensal}><option value={true}>Mensal</option><option value={false}>Anual / não mensal</option></select></div>{/if}
        <div class="indicadores">{#each usados as chave}<CampoNumero id={chave} rotulo={nomesIndicadores[chave]} sufixo={chave==="tr"?"% a.m.":"% a.a."} bind:valor={indicadores[chave]} erro={erroDe(chave)} explicacao={ajudaIndicador(chave)} referencia={"Referência de "+referencias[chave].data+"; edite à vontade."}/>{/each}</div>
        {#if outros.length}<details class="hipoteses"><summary>Hipóteses para as comparações</summary>{#each outros as chave}<CampoNumero id={chave} rotulo={nomesIndicadores[chave]} sufixo={chave==="tr"?"% a.m.":"% a.a."} bind:valor={indicadores[chave]} erro={erroDe(chave)} explicacao={ajudaIndicador(chave)} referencia={"Referência de "+referencias[chave].data+"; edite à vontade."}/>{/each}</details>{/if}
        {#if calculo?.erro&&outros.some(chave=>chave===calculo.erro?.campo)}<p class="msg-erro" role="alert">Abra “Hipóteses para as comparações”: {calculo.erro.mensagem}</p>{/if}
      </fieldset>
    </form>
    <div class="coluna-resultado" id="resultado" bind:this={alvoResultado} tabindex="-1">
      {#if falhaMotor}<p class="msg-erro" role="alert">Não foi possível carregar o motor de cálculo. Feche e abra o aplicativo.</p>
      {:else if !pronto}<p role="status">Carregando o motor…</p>
      {:else if calculo?.erro}<section class="resumo-vazio surface" aria-live="polite"><h2>Resultado da simulação</h2><p>{calculo.erro.campo==="geral"?calculo.erro.mensagem:"Corrija o campo indicado para ver o resultado."}</p></section>
      {:else if calculo?.resultado}<Resultados {campos} r={calculo.resultado} inicio={unidade==="datas"?inicio:undefined} nome={info.nome} {usaCdi} tesouro={!!info.custodia} selic={indice==="selic_mais"} temAportes={aporteAtivo!==""&&aporteAtivo!=="0"}/>{/if}
    </div>
  </div>
  <footer class="avisos"><span>Simulação educativa, sem recomendação de investimento.</span><span>Atlas Ferramentas {app.version} · Indicadores consultados em {pacote.consultado_em}</span><button type="button" class="atualizar-indicadores" onclick={atualizarIndicadores} disabled={atualizando}>{atualizando?"Atualizando…":"Atualizar indicadores"}</button>{#if avisoAtualizacao}<span class="aviso-atualizacao" role="status" aria-live="polite">{avisoAtualizacao}</span>{/if}<details><summary>Saiba mais</summary><p>Indicadores são hipóteses constantes, não previsões. Referências consultadas em {pacote.consultado_em}: Selic {referencias.selic.data}, CDI {referencias.cdi.data}, TR {referencias.tr.data}, IPCA referente a {mesReferencia(referencias.ipca.data)}. Os valores são editáveis.</p><p>Usamos 365 dias por ano e dias úteis aproximados. Por datas, aportes e aniversários usam o calendário, mas a remuneração dos títulos continua aproximada. Regras atuais, sem reconstrução de regimes históricos.</p><p>Custódia estimada sobre a curva, sem preço de mercado ou taxa da instituição. A isenção considera só esta carteira; outros investimentos podem consumir o limite. Sem resgate antecipado, juros semestrais ou marcação a mercado.</p><p>Poupança: somente aniversários completos. Depósitos nos dias 29–31 têm aniversário no dia 1º do mês seguinte. O modo numérico usa meses aproximados.</p><p>Fontes: <a href="https://www.bcb.gov.br/estatisticas/remuneradepositospoupanca" target="_blank" rel="noreferrer">Banco Central</a>, <a href="https://www.tesourodireto.com.br/b/impostos-e-taxas-no-tesouro-direto" target="_blank" rel="noreferrer">Tesouro Direto</a> e <a href="https://www.fgc.org.br/sobre-garantia-fgc" target="_blank" rel="noreferrer">FGC</a>.</p></details></footer>
</main>
{#if abaixoDaTela&&calculo?.resultado}<button type="button" class="atalho-mobile" onclick={irAoResultado}>Você recebe {reais(calculo.resultado.liquido)} <span aria-hidden="true">↓</span></button>{/if}
<style>
  .formulario :global(.campo-grupo>.rotulo-linha),.formulario :global(.campo-grupo>label){min-height:24px}.formulario :global(.campo-grupo label){font-size:13px}.formulario :global(.entrada-com-unidade>.campo){padding-block:8px}.formulario :global(select.campo),.formulario :global(input[type=date]){padding-block:8px}.formulario :global(.referencia){line-height:1.35}
  @media(pointer:coarse){.formulario :global(.campo-grupo>.rotulo-linha),.formulario :global(.campo-grupo>label){min-height:38px}.segmentos label{min-height:44px}.formulario :global(.entrada-com-unidade>.campo){padding-block:11px}}

  .topo{border-bottom:1px solid var(--line-2)}.topo-linha{display:flex;align-items:center;justify-content:space-between;height:64px}.marca{display:flex;align-items:center;gap:12px;font:400 25px var(--serif)}.tema{width:40px;height:40px;border:1px solid var(--line-2);border-radius:var(--r);background:transparent;color:var(--ink);font-size:20px;cursor:pointer}
  main{padding-top:32px;padding-bottom:40px}h1{font-size:clamp(34px,5vw,46px);line-height:1.1;margin:8px 0 32px}.layout{display:grid;grid-template-columns:300px minmax(0,1fr);gap:32px;align-items:start}.formulario{position:static;min-width:0;align-self:start}.formulario.fixa{position:sticky;top:16px}
  .passo{min-width:0;border:0;border-bottom:1px solid var(--line);margin:0 0 8px;padding:0 0 8px}.passo:last-child{border-bottom:0}.passo legend{display:flex;align-items:center;gap:9px;width:100%;margin:0 0 6px;padding:0;font:600 12px var(--sans);text-transform:uppercase;letter-spacing:.06em}.numero{display:grid;place-items:center;width:20px;height:20px;border:1px solid var(--line-2);border-radius:2px;color:var(--accent-text);letter-spacing:0}
  .selos{display:flex;gap:6px;flex-wrap:wrap;margin-top:7px}.dupla{display:grid;grid-template-columns:1fr 1fr;gap:12px;align-items:start}.nota{font-size:12px;color:var(--muted);margin-top:4px;line-height:1.5}.segmentos{display:grid;grid-template-columns:repeat(4,1fr);border:1px solid var(--line-2);border-radius:2px;overflow:hidden}.segmentos label{position:relative;text-align:center;padding:7px 2px;cursor:pointer;font-size:12px;font-weight:500;border-right:1px solid var(--line)}.segmentos label:last-child{border:0}.segmentos input{position:absolute;opacity:0;width:1px;height:1px}.segmentos label:has(input:checked){background:var(--bg-2);box-shadow:inset 0 -2px var(--accent-text);color:var(--accent-text)}.segmentos label:focus-within{outline:2px solid var(--accent-text);outline-offset:-3px}.indices{margin-bottom:8px}.indices label{border-bottom:1px solid var(--line)}.indices label:nth-child(2){border-right:0}.indices label:nth-last-child(-n+2){border-bottom:0}.prazo-unido{margin-top:6px}.datas{display:grid;gap:8px;margin-top:8px}.indicadores{display:grid;gap:8px;margin-top:8px}.hipoteses{margin-top:6px;padding:5px 0}.hipoteses :global(.campo-grupo){margin-top:14px}.atualizacao{margin-top:14px}
  .coluna-resultado{min-width:0;scroll-margin-top:20px}.resumo-vazio{padding:28px;border:1px solid var(--line-2)}.resumo-vazio h2{font-size:24px;margin-bottom:16px}.avisos{display:flex;gap:8px 18px;flex-wrap:wrap;align-items:baseline;border-top:1px solid var(--line);margin-top:32px;padding-top:18px;font-size:12px;color:var(--muted)}.avisos details{border:0;padding:0;flex:1 1 130px}.avisos p{margin-top:12px;max-width:90ch}.avisos summary{text-decoration:underline}.atualizar-indicadores{padding:5px 10px;border:1px solid var(--line-2);border-radius:var(--r);background:transparent;color:var(--ink);font:500 12px var(--sans);cursor:pointer}.atualizar-indicadores:hover:not(:disabled){border-color:var(--ink)}.atualizar-indicadores:disabled{opacity:.6;cursor:wait}.aviso-atualizacao{color:var(--ink)}.etiqueta{font:600 11px var(--sans);text-transform:uppercase;letter-spacing:.1em;color:var(--accent-text)}.atalho-mobile{display:none}
  @media(max-width:860px){.layout{grid-template-columns:1fr;gap:24px}.formulario{position:static;max-height:none;overflow:visible;padding:0}.marca{font-size:22px}main{padding-top:28px;padding-bottom:85px}h1{margin-bottom:26px}.atalho-mobile{display:flex;position:fixed;z-index:10;bottom:0;left:0;right:0;align-items:center;justify-content:space-between;gap:10px;width:100%;background:var(--btn-bg);color:var(--btn-text);padding:14px 18px calc(14px + env(safe-area-inset-bottom));border:0;border-top:1px solid var(--line-2);font:600 13px var(--sans);min-height:53px}.atalho-mobile span{font-size:18px}}
</style>
