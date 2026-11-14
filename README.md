# Atlas Ferramentas

Calculadoras financeiras **educativas** do Atlas (começando por renda fixa). Os resultados são simulações, nunca recomendação de investimento.

Roda como app de desktop (Windows; Mac numa fase futura) e, depois, numa aba do site eduatlas.com.br.

## Como funciona

```
motor (Rust puro)  ->  motor-wasm (WebAssembly)  ->  interface (Svelte)  ->  app (Tauri)
```

| Pasta | O que é |
|---|---|
| `motor/` | Biblioteca Rust pura, sem tela e sem dependências. Aqui ficam as contas. |
| `motor-wasm/` | Camada fina que expõe o motor ao JavaScript via `wasm-bindgen`. |
| `interface/` | Tela em Vite + Svelte + TypeScript. Chama o motor sempre pelo WASM. |
| `app/` | Tauri 2: empacota a interface como programa de desktop. |
| `referencias/` | Cópias do site (tokens de cor, DESIGN.md, fontes, favicon). Só consulta. |

## Calculadora de renda fixa (Fase 1)

A pessoa informa um título (prefixado, % do CDI, CDI + taxa ou IPCA + taxa), o valor, o prazo e as suposições de CDI e IPCA. A tela mostra o valor bruto, o IOF (antes de 30 dias), o IR com a alíquota, o **valor líquido**, a rentabilidade líquida, a inflação no período, o ganho real e o valor em dinheiro de hoje. O resultado muda enquanto a pessoa digita.

| Arquivo do motor | O que tem |
|---|---|
| `motor/src/renda_fixa.rs` | As contas (`simular`), a validação e a conversão de prazo em dias. |
| `motor/src/tabelas.rs` | IR, IOF e prazo mínimo de LCI/LCA, cada tabela com fonte oficial e data de vigência. |
| `motor/src/formulario.rs` | Leitura dos campos digitados (números no padrão brasileiro, campos vazios). |

**Convenção simplificada desta fase:** dias corridos, ano de 365 dias e 252 dias úteis por ano distribuídos igualmente. Dias úteis reais, dados automáticos de CDI/IPCA e taxa de custódia ficam para fases futuras.

**Testes:** `cargo test` roda os 11 casos de referência (A a K) com tolerância de R$ 0,01, as bordas das tabelas, cada erro de validação, a leitura de números e a conversão de prazo.

Decisões que podem ser revistas e as fontes oficiais das tabelas: `docs/decisoes-fase1.md`.

## Pré-requisitos (Windows)

- Rust (via `rustup`) com o alvo `wasm32-unknown-unknown`
- Build Tools do Visual Studio com "Desenvolvimento para desktop com C++"
- WebView2 (já vem no Windows 11)
- Node.js e npm
- `wasm-pack` (`cargo install wasm-pack`)

## Comandos principais

| Comando | O que faz |
|---|---|
| `cargo test` | Roda os testes do motor e da ponte WASM. |
| `cargo fmt` | Formata o código Rust. |
| `cargo clippy` | Aponta jeitos melhores de escrever o Rust. |
| `cd interface && npm install` | Baixa as dependências da interface (uma vez). |
| `cd interface && npm run dev` | Compila o WASM e abre a interface no navegador (http://localhost:5173). |
| `cd interface && npm run build` | Compila o WASM e gera a interface final em `interface/dist`. |
| `cd interface && npm run test:wasm` | Após o build, testa o WASM real no Node, incluindo valores de referência e entradas inválidas. |
| `cd app && npm install` | Baixa o Tauri CLI (uma vez). |
| `cd app && npm run tauri dev` | Abre o app de desktop em modo de desenvolvimento. |

## Identidade visual

Marinho e ouro, tema claro por padrão e escuro opcional. Os tokens vêm do site (`referencias/global.css` -> `interface/src/tokens.css`).

Veja `CLAUDE.md` para as regras de trabalho do projeto.

## Revisão da Fase 1 — 14/11/2026

- Resultados não finitos, inclusive inflação que estoura no período, geram erro em vez de aparecerem na tela.
- Percentual do CDI com fator diário zero ou negativo é recusado.
- O aviso de títulos isentos com IPCA permanece até 36 meses e explica que LCA e LCI com atualização mensal têm regras diferentes.
- A interface libera resultados e erros WASM depois do uso; as mensagens de acessibilidade só são referenciadas quando existem.
- O CI também executa testes sobre o WASM compilado. As simplificações de calendário e as taxas digitadas da Fase 1 continuam valendo.
