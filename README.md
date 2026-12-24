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

## Calculadora de renda fixa (Fases 1, 1b e 1c)

A pessoa escolhe CDB/LC/RDB, LCI, LCA, Tesouro Selic, Tesouro Prefixado, Tesouro IPCA+, debênture incentivada ou poupança. O produto determina indexadores, impostos e custódia. Aceita valor inicial, aportes mensais opcionais e prazo em dias, meses, anos ou datas. Os indicadores datados ficam preenchidos e podem ser editados. O resultado muda enquanto a pessoa digita.

O formulário tem quatro passos, unidades nos campos e selos de produto. O líquido traz contexto de ganho e inflação. Gráficos em painéis separados com a mesma escala permitem consultar ganho líquido ou saldo por mouse, toque e teclado; referências idênticas aparecem uma vez. Comparações mostram diferenças em relação à simulação. Detalhes e tabelas começam recolhidos; tabelas longas são agrupadas por ano. A equivalência segue o indexador simulado. Cada indexador preserva sua própria taxa ao alternar. No celular, um atalho leva ao resultado. Decisões de apresentação e verificações estão em [docs/fase1c.md](docs/fase1c.md).

| Arquivo do motor | O que tem |
|---|---|
| `motor/src/renda_fixa.rs` | As contas (`simular`), a validação e a conversão de prazo em dias. |
| `motor/src/tabelas.rs` | IR, IOF e prazo mínimo de LCI/LCA, cada tabela com fonte oficial e data de vigência. |
| `motor/src/formulario.rs` | Leitura dos campos digitados (números no padrão brasileiro, campos vazios). |
| `motor/src/carteira.rs` | Produtos, parcelas, custódia, poupança, fluxo de aportes, equivalência e evolução. |
| `motor/src/calendario.rs` | Datas civis, meses curtos e base de aniversários. |

**Convenção simplificada:** dias corridos, ano de 365 dias e 252 dias úteis por ano distribuídos igualmente. O modo por datas usa calendário real para aportes e aniversários, mas não para dias úteis da remuneração. A custódia é estimada diariamente sobre o saldo pela curva, com isenção agregada no Tesouro Selic. Não há acesso à rede, preços de mercado ou dados automáticos. Fórmulas, limites e fontes oficiais estão em [docs/fase1b.md](docs/fase1b.md).

**Testes:** `cargo test` preserva A a K e confere L a P, custódia, equivalência, impostos por parcela, datas, aniversários, limites e leitura de números. `npm run test:wasm` na interface testa o WASM real. L e M usam os resultados recalculados e autorizados, com as diferenças originais documentadas.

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
| `cd interface && npm run test:indicadores` | Testa a coleta, o descarte de datas futuras e a validação dos indicadores do BCB. |
| `node scripts/atualizar-indicadores.mjs` | Consulta as 4 séries no Banco Central e atualiza `dados/indicadores.json` se houver novidade. |
| `cd interface && npm run check` | Confere os tipos dos arquivos TypeScript. |
| `cd app && npm install` | Baixa o Tauri CLI (uma vez). |
| `cd app && npm run tauri dev` | Abre o app de desktop em modo de desenvolvimento. |
| `cd app && npm run tauri build -- --debug --no-bundle` | Atualiza o executável local com a interface embutida, sem gerar instalador. |
| `npm --prefix app run instalador` | Gera a interface, o WASM e o instalador Windows; o caminho do .exe aparece ao fim em `app/src-tauri/target/release/bundle/nsis/`. |

Neste PC, o atalho **Abrir Atlas Ferramentas** na pasta principal abre o executável compilado sem terminal ou servidor de desenvolvimento. Ele só recebe alterações depois de recompilar o app; o executável e o atalho não são distribuídos pelo Git.

O instalador não exige Node ou Rust no computador de destino. Se o WebView2 estiver ausente, é necessária internet uma vez para instalá-lo; depois, o app funciona offline. A primeira geração pode baixar ferramentas de empacotamento. Para quem receber o arquivo, consulte [instruções de instalação e remoção](docs/instalar.md). O fluxo manual de instalador no GitHub Actions gera um artefato; ele não publica arquivos.

## Identidade visual

Marinho e ouro, tema claro por padrão e escuro opcional. Os tokens vêm do site (`referencias/global.css` -> `interface/src/tokens.css`). A organização aprovada e os aliases de cores dos gráficos estão em `DESIGN.md`.

Veja `CLAUDE.md` para as regras de trabalho do projeto.

## Revisão da Fase 1 — 14/11/2026

- Resultados não finitos, inclusive inflação que estoura no período, geram erro em vez de aparecerem na tela.
- Percentual do CDI com fator diário zero ou negativo é recusado.
- O aviso de títulos isentos com IPCA permanece até 36 meses e explica que LCA e LCI com atualização mensal têm regras diferentes.
- A interface libera resultados e erros WASM depois do uso; as mensagens de acessibilidade só são referenciadas quando existem.
- O CI também executa testes sobre o WASM compilado. As simplificações de calendário e as taxas digitadas da Fase 1 continuam valendo.
