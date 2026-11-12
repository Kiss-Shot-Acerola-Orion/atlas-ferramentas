<script lang="ts">
  import init, { exemplo_soma } from "./wasm/motor_wasm.js";

  let a = $state(2);
  let b = $state(3);
  let resultado = $state<number | null>(null);
  let erro = $state("");
  let escuro = $state(document.documentElement.dataset.theme === "dark");

  // Carrega o WASM uma vez; o botão só funciona depois disso.
  const pronto = init().catch((e) => {
    erro = "Não foi possível carregar o motor de cálculo.";
    console.error(e);
  });

  async function somar() {
    await pronto;
    if (!erro) resultado = exemplo_soma(a, b);
  }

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
  <p class="rotulo etiqueta">Calculadoras financeiras educativas</p>
  <h1>Exemplo de ponta a ponta</h1>
  <p class="lead muted">
    Os dois números abaixo viajam da tela até o motor em Rust (via WebAssembly) e voltam como resultado.
  </p>

  <!-- PROVISÓRIO: este cartão inteiro é o exemplo da Fase 0 e será substituído. -->
  <section class="cartao surface" aria-labelledby="titulo-exemplo">
    <p class="selo-provisorio rotulo">Provisório · será substituído</p>
    <h2 id="titulo-exemplo">Somar dois números</h2>

    <form
      class="formulario"
      onsubmit={(e) => {
        e.preventDefault();
        somar();
      }}
    >
      <div class="campo-grupo">
        <label for="a">Primeiro número</label>
        <input id="a" class="campo" type="number" step="any" bind:value={a} />
      </div>
      <div class="campo-grupo">
        <label for="b">Segundo número</label>
        <input id="b" class="campo" type="number" step="any" bind:value={b} />
      </div>
      <button class="botao" type="submit">Somar</button>
    </form>

    <p class="resultado" aria-live="polite">
      {#if erro}
        <span class="erro">{erro}</span>
      {:else if resultado !== null}
        Resultado: <strong>{resultado}</strong>
      {:else}
        <span class="muted">O resultado aparece aqui.</span>
      {/if}
    </p>
  </section>

  <p class="aviso muted">
    Aviso: isto é uma simulação educativa. Os resultados não são recomendação de investimento.
  </p>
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
    max-width: 960px;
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
    padding-top: 64px;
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
    max-width: 52ch;
    margin-top: 16px;
    font-size: 19px;
  }
  .cartao {
    margin-top: 40px;
    padding: 32px;
    border: 1px solid var(--line-2);
    border-radius: var(--r);
    box-shadow: var(--card-shadow);
  }
  .selo-provisorio {
    display: inline-block;
    margin-bottom: 14px;
    padding: 4px 8px;
    border: 1px solid var(--line-2);
    border-radius: var(--r);
    color: var(--accent-text);
  }
  h2 {
    font-size: 30px;
    line-height: 1.15;
  }
  .formulario {
    display: grid;
    grid-template-columns: 1fr 1fr auto;
    align-items: end;
    gap: 16px;
    margin-top: 24px;
  }
  .resultado {
    margin-top: 24px;
    min-height: 1.6em;
    font-size: 20px;
  }
  .resultado strong {
    font: 400 32px/1 var(--serif);
    color: var(--accent-text);
  }
  .erro {
    color: var(--erro);
  }
  .aviso {
    margin-top: 24px;
    font-size: 14px;
  }
  @media (max-width: 640px) {
    .formulario {
      grid-template-columns: 1fr;
    }
  }
</style>
