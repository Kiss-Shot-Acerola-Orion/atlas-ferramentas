<script lang="ts">
  import init, { simular, prazo_em_dias, ErroCampo, type Resultado } from "./wasm/motor_wasm.js";

  type Tipo = "prefixado" | "cdi" | "cdi_mais" | "ipca_mais";
  const TIPOS: { valor: Tipo; nome: string; explicacao: string; rotuloTaxa: string }[] = [
    {
      valor: "prefixado",
      nome: "Prefixado",
      explicacao: "A taxa é combinada na compra e não muda até o vencimento.",
      rotuloTaxa: "Taxa do título (% ao ano)",
    },
    {
      valor: "cdi",
      nome: "% do CDI",
      explicacao: "Rende uma porcentagem do CDI, a taxa de juros que os bancos usam entre si. Ex.: 110% do CDI.",
      rotuloTaxa: "Porcentagem do CDI (%)",
    },
    {
      valor: "cdi_mais",
      nome: "CDI + taxa",
      explicacao: "Rende o CDI mais uma taxa fixa por ano.",
      rotuloTaxa: "Taxa somada ao CDI (% ao ano)",
    },
    {
      valor: "ipca_mais",
      nome: "IPCA + taxa",
      explicacao: "Rende a inflação (IPCA) mais uma taxa fixa por ano.",
      rotuloTaxa: "Taxa somada à inflação (% ao ano)",
    },
  ];

  // Valores iniciais: caso A da tabela de referência (prefixado de 12% por 1 ano).
  let valor = $state("10.000,00");
  let prazo = $state("1");
  let unidade = $state("anos");
  let tipo = $state<Tipo>("prefixado");
  let taxa = $state("12");
  let cdi = $state("13,65");
  let ipca = $state("4,5");
  let isento = $state(false);

  let pronto = $state(false);
  let falhaMotor = $state(false);
  init()
    .then(() => (pronto = true))
    .catch((e) => {
      falhaMotor = true;
      console.error(e);
    });

  const infoTipo = $derived(TIPOS.find((t) => t.valor === tipo)!);
  const usaCdi = $derived(tipo === "cdi" || tipo === "cdi_mais");

  type Calculo = { resultado: Resultado; erro?: never } | { resultado?: never; erro: { campo: string; mensagem: string } };

  // Recalcula sempre que um campo muda (o motor em Rust faz todas as contas e validações).
  const calculo = $derived.by((): Calculo | null => {
    if (!pronto) return null;
    try {
      return { resultado: simular(valor, prazo, unidade, tipo, taxa, cdi, ipca, isento) };
    } catch (e) {
      if (e instanceof ErroCampo) {
        try {
          return { erro: { campo: e.campo, mensagem: e.mensagem } };
        } finally {
          e.free();
        }
      }
      console.error(e);
      return { erro: { campo: "geral", mensagem: "Algo deu errado no cálculo. Confira os campos." } };
    }
  });
  // Libera o resultado anterior no WASM após a tela deixar de usá-lo.
  $effect(() => {
    const resultado = calculo?.resultado;
    return () => resultado?.free();
  });
  const dias = $derived(pronto ? prazo_em_dias(prazo, unidade) : undefined);
  const erroDe = (campo: string) => (calculo?.erro?.campo === campo ? calculo.erro.mensagem : "");

  const brl = new Intl.NumberFormat("pt-BR", { style: "currency", currency: "BRL" });
  const duasCasas = new Intl.NumberFormat("pt-BR", { minimumFractionDigits: 2, maximumFractionDigits: 2 });
  const ateUmaCasa = new Intl.NumberFormat("pt-BR", { maximumFractionDigits: 1 });
  const inteiro = new Intl.NumberFormat("pt-BR");
  const reais = (x: number) => brl.format(x);
  const pct = (fracao: number) => `${duasCasas.format(fracao * 100)}%`;
  const aliquota = (fracao: number) => `${ateUmaCasa.format(fracao * 100)}%`;

  let escuro = $state(document.documentElement.dataset.theme === "dark");
  function alternarTema() {
    escuro = !escuro;
    const tema = escuro ? "dark" : "light";
    document.documentElement.dataset.theme = tema;
    try {
      localStorage.setItem("atlas-tema", tema);
    } catch {
      // sem localStorage: o tema vale só nesta sessão
    }
  }
</script>

{#snippet mensagemErro(campo: string)}
  {#if erroDe(campo)}
    <p id="{campo}-erro" class="msg-erro">{erroDe(campo)}</p>
  {/if}
{/snippet}

<header class="topo surface">
  <div class="container topo-linha">
    <span class="marca">
      <img src="/favicon.svg" alt="" width="28" height="28" />
      <span class="marca-nome">Atlas Ferramentas</span>
    </span>
    <button
      class="tema"
      onclick={alternarTema}
      aria-label={escuro ? "Mudar para o tema claro" : "Mudar para o tema escuro"}
      title={escuro ? "Tema claro" : "Tema escuro"}
    >
      {escuro ? "☀" : "☾"}
    </button>
  </div>
</header>

<main class="container">
  <p class="rotulo etiqueta">Calculadora de renda fixa</p>
  <h1>Quanto rende o seu investimento</h1>
  <p class="lead muted">
    Informe um título de renda fixa e veja quanto ele rende, quanto vai de imposto e quanto sobra de verdade.
  </p>

  <div class="grade">
    <form class="formulario" onsubmit={(e) => e.preventDefault()} novalidate>
      <div class="campo-grupo">
        <label for="valor">Valor investido (R$)</label>
        <input
          id="valor"
          class="campo"
          inputmode="decimal"
          autocomplete="off"
          bind:value={valor}
          aria-invalid={!!erroDe("valor")}
          aria-describedby={erroDe("valor") ? "valor-erro" : undefined}
        />
        {@render mensagemErro("valor")}
      </div>

      <div class="campo-grupo">
        <label for="prazo">Prazo</label>
        <div class="prazo-linha">
          <input
            id="prazo"
            class="campo"
            inputmode="decimal"
            autocomplete="off"
            bind:value={prazo}
            aria-invalid={!!erroDe("prazo")}
            aria-describedby={erroDe("prazo") ? "prazo-dica prazo-erro" : "prazo-dica"}
          />
          <select class="campo" bind:value={unidade} aria-label="Unidade do prazo">
            <option value="dias">dias</option>
            <option value="meses">meses</option>
            <option value="anos">anos</option>
          </select>
        </div>
        <p id="prazo-dica" class="dica">
          {#if dias !== undefined}Equivale a {inteiro.format(dias)} {dias === 1 ? "dia corrido" : "dias corridos"}.{/if}
        </p>
        {@render mensagemErro("prazo")}
      </div>

      <div class="campo-grupo">
        <label for="tipo">Tipo de título</label>
        <select id="tipo" class="campo" bind:value={tipo} aria-describedby="tipo-dica">
          {#each TIPOS as t (t.valor)}
            <option value={t.valor}>{t.nome}</option>
          {/each}
        </select>
        <p id="tipo-dica" class="dica">{infoTipo.explicacao}</p>
      </div>

      <div class="campo-grupo">
        <label for="taxa">{infoTipo.rotuloTaxa}</label>
        <input
          id="taxa"
          class="campo"
          inputmode="decimal"
          autocomplete="off"
          bind:value={taxa}
          aria-invalid={!!erroDe("taxa")}
          aria-describedby={erroDe("taxa") ? "taxa-erro" : undefined}
        />
        {@render mensagemErro("taxa")}
      </div>

      {#if usaCdi}
        <div class="campo-grupo">
          <label for="cdi">CDI esperado (% ao ano)</label>
          <input
            id="cdi"
            class="campo"
            inputmode="decimal"
            autocomplete="off"
            bind:value={cdi}
            aria-invalid={!!erroDe("cdi")}
            aria-describedby={erroDe("cdi") ? "cdi-dica cdi-erro" : "cdi-dica"}
          />
          <p id="cdi-dica" class="dica">Suposição sua: quanto o CDI vai render, em média, no período.</p>
          {@render mensagemErro("cdi")}
        </div>
      {/if}

      <div class="campo-grupo">
        <label for="ipca">IPCA esperado, a inflação (% ao ano)</label>
        <input
          id="ipca"
          class="campo"
          inputmode="decimal"
          autocomplete="off"
          bind:value={ipca}
          aria-invalid={!!erroDe("ipca")}
          aria-describedby={erroDe("ipca") ? "ipca-dica ipca-erro" : "ipca-dica"}
        />
        <p id="ipca-dica" class="dica">Suposição sua. Serve para calcular o ganho real.</p>
        {@render mensagemErro("ipca")}
      </div>

      <label class="caixa">
        <input type="checkbox" bind:checked={isento} />
        <span>
          Isento de imposto de renda (LCI ou LCA)
          <span class="dica">Sem IR e sem IOF.</span>
        </span>
      </label>
    </form>

    <section class="painel surface" aria-labelledby="titulo-resultado" aria-live="polite">
      <h2 id="titulo-resultado" class="rotulo">Resultado da simulação</h2>

      {#if falhaMotor}
        <p class="msg-erro">Não foi possível carregar o motor de cálculo.</p>
      {:else if !calculo}
        <p class="muted">Carregando…</p>
      {:else if calculo.erro}
        <p class="muted vazio">
          {calculo.erro.campo === "geral" ? calculo.erro.mensagem : "Corrija o campo indicado para ver o resultado."}
        </p>
      {:else}
        {@const r = calculo.resultado}
        <p class="destaque-rotulo">Você recebe no vencimento</p>
        <p class="destaque">{reais(r.liquido)}</p>
        <p class="muted pequeno">
          {isento ? "Valor líquido: título isento, sem imposto." : "Valor líquido: o que sobra depois dos impostos."}
        </p>

        <dl class="linhas">
          <div>
            <dt>Taxa do título <span class="dica">antes dos impostos</span></dt>
            <dd>{pct(r.taxa_efetiva)} ao ano</dd>
          </div>
          <div>
            <dt>Valor bruto <span class="dica">quanto o título vale no fim, antes dos impostos</span></dt>
            <dd>{reais(r.bruto)}</dd>
          </div>
          <div>
            <dt>Rendimento <span class="dica">o que o dinheiro rendeu</span></dt>
            <dd>{reais(r.rendimento)}</dd>
          </div>
          {#if r.iof > 0}
            <div>
              <dt>
                IOF ({aliquota(r.percentual_iof)} do rendimento)
                <span class="dica">imposto cobrado quando se resgata antes de 30 dias</span>
              </dt>
              <dd>−&nbsp;{reais(r.iof)}</dd>
            </div>
          {/if}
          <div>
            {#if isento}
              <dt>Imposto de renda</dt>
              <dd>isento</dd>
            {:else}
              <dt>
                Imposto de renda ({aliquota(r.aliquota_ir)})
                <span class="dica">a alíquota cai quanto mais tempo o dinheiro fica aplicado</span>
              </dt>
              <dd>−&nbsp;{reais(r.ir)}</dd>
            {/if}
          </div>
        </dl>

        <dl class="linhas">
          <div>
            <dt>Rentabilidade líquida <span class="dica">depois dos impostos</span></dt>
            <dd>{pct(r.rentabilidade_periodo)} no período<br />{pct(r.rentabilidade_ano)} ao ano</dd>
          </div>
          <div>
            <dt>Inflação no período <span class="dica">pelo IPCA que você supôs</span></dt>
            <dd>{pct(r.inflacao_periodo)}</dd>
          </div>
          <div>
            <dt>Ganho real <span class="dica">quanto sobra depois de descontar a inflação</span></dt>
            <dd>{pct(r.ganho_real)}</dd>
          </div>
          <div>
            <dt>Em dinheiro de hoje <span class="dica">o que o valor líquido compraria hoje</span></dt>
            <dd>{reais(r.poder_de_compra)}</dd>
          </div>
        </dl>

        {#if r.aviso}
          <p class="alerta" role="note">{r.aviso}</p>
        {/if}
      {/if}
    </section>
  </div>

  <ul class="avisos muted">
    <li>Simulação educativa: não é recomendação de investimento.</li>
    <li>CDI e IPCA são suposições de quem preenche; os valores reais vão ser diferentes.</li>
    <li>Nesta versão, os dias úteis são aproximados (252 por ano) e não há taxa de custódia.</li>
  </ul>
</main>

<style>
  .topo {
    border-bottom: 1px solid var(--line-2);
  }
  .topo-linha {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 64px;
  }
  .marca {
    display: inline-flex;
    align-items: center;
    gap: 12px;
  }
  .marca-nome {
    font: 400 24px/1 var(--serif);
  }
  .tema {
    width: 38px;
    height: 38px;
    border: 1px solid var(--line);
    border-radius: var(--r);
    background: transparent;
    color: var(--ink);
    font-size: 18px;
    cursor: pointer;
  }
  main {
    padding-top: 56px;
    padding-bottom: 64px;
  }
  .etiqueta {
    color: var(--accent-text);
    margin-bottom: 14px;
  }
  h1 {
    font-size: clamp(34px, 5vw, 52px);
    line-height: 1.1;
  }
  .lead {
    max-width: 56ch;
    margin-top: 16px;
    font-size: 19px;
  }
  .grade {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    align-items: start;
    gap: 40px;
    margin-top: 40px;
  }
  .formulario {
    display: grid;
    gap: 22px;
  }
  .prazo-linha {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 130px;
    gap: 10px;
  }
  .dica {
    display: block;
    color: var(--muted);
    font-size: 14px;
    font-weight: 400;
    line-height: 1.45;
  }
  .dica:empty {
    display: none;
  }
  .msg-erro {
    color: var(--erro);
    font-size: 14px;
    font-weight: 600;
  }
  .campo[aria-invalid="true"] {
    border-color: var(--erro);
  }
  .caixa {
    display: flex;
    align-items: flex-start;
    gap: 10px;
    font-size: 15px;
    font-weight: 600;
    cursor: pointer;
  }
  .caixa input {
    width: 18px;
    height: 18px;
    margin: 3px 0 0;
    accent-color: var(--accent);
  }
  .painel {
    padding: 28px;
    border: 1px solid var(--line-2);
    border-radius: var(--r);
    box-shadow: var(--card-shadow);
  }
  .painel h2 {
    color: var(--accent-text);
  }
  .destaque-rotulo {
    margin-top: 22px;
    font-size: 15px;
    font-weight: 600;
  }
  .destaque {
    margin-top: 4px;
    font: 400 clamp(38px, 5vw, 50px) / 1.05 var(--serif);
    color: var(--accent-text);
    font-variant-numeric: tabular-nums;
  }
  .pequeno {
    margin-top: 6px;
    font-size: 14px;
  }
  .vazio {
    margin-top: 22px;
  }
  .linhas {
    margin: 22px 0 0;
    border-top: 1px solid var(--line-2);
  }
  .linhas div {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    flex-wrap: wrap; /* sem espaço, o número desce para baixo do rótulo */
    gap: 4px 16px;
    padding: 11px 0;
    border-bottom: 1px solid var(--line);
  }
  .linhas dt {
    flex: 1 1 11em;
    font-size: 15px;
    font-weight: 600;
  }
  .linhas dd {
    margin: 0 0 0 auto;
    text-align: right;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
  .alerta {
    margin-top: 20px;
    padding: 12px 14px;
    border: 1px solid var(--line-2);
    border-left: 3px solid var(--accent-text);
    border-radius: var(--r);
    font-size: 14px;
  }
  .avisos {
    margin: 40px 0 0;
    padding: 18px 0 0 18px;
    border-top: 1px solid var(--line-2);
    font-size: 14px;
  }
  @media (max-width: 860px) {
    .grade {
      grid-template-columns: minmax(0, 1fr);
    }
  }
  @media (max-width: 420px) {
    .painel {
      padding: 20px;
    }
  }
</style>
