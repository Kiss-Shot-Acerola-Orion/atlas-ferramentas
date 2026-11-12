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

> **Provisório:** `exemplo_soma` e o cartão "Somar dois números" são o exemplo da Fase 0 e serão substituídos.

## Pré-requisitos (Windows)

- Rust (via `rustup`) com o alvo `wasm32-unknown-unknown`
- Build Tools do Visual Studio com "Desenvolvimento para desktop com C++"
- WebView2 (já vem no Windows 11)
- Node.js e npm
- `wasm-pack` (`cargo install wasm-pack`)

## Comandos principais

| Comando | O que faz |
|---|---|
| `cargo test` | Roda os testes do motor. |
| `cargo fmt` | Formata o código Rust. |
| `cargo clippy` | Aponta jeitos melhores de escrever o Rust. |
| `cd interface && npm install` | Baixa as dependências da interface (uma vez). |
| `cd interface && npm run dev` | Compila o WASM e abre a interface no navegador (http://localhost:5173). |
| `cd interface && npm run build` | Compila o WASM e gera a interface final em `interface/dist`. |
| `cd app && npm install` | Baixa o Tauri CLI (uma vez). |
| `cd app && npm run tauri dev` | Abre o app de desktop em modo de desenvolvimento. |

## Identidade visual

Marinho e ouro, tema claro por padrão e escuro opcional. Os tokens vêm do site (`referencias/global.css` -> `interface/src/tokens.css`).

Veja `CLAUDE.md` para as regras de trabalho do projeto.
