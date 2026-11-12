# Atlas Ferramentas — regras para o Claude

Calculadoras financeiras educativas (começando por renda fixa). Motor em Rust -> WASM -> interface Svelte -> app Tauri (Windows, depois Mac) e, mais tarde, aba do site eduatlas.com.br (Astro, outro repositório).

## Quem é o Lima
Iniciante em programação, aprendendo Rust. Escreve o motor de cálculo. Eu cuido do resto (estrutura, interface, app, automações).

## Regras

1. **`motor/src` é do Lima.** Não escrever nem editar código ali, a não ser que ele peça explicitamente naquela mensagem. Posso: ler, revisar, explicar erros do compilador em português, sugerir caminhos (explicando o porquê) e propor casos de teste com valores. Prefira dar pistas à resposta pronta, a não ser que ele peça.
2. **Explicar em português todo comando de terminal** que eu rodar ou pedir para rodar: o que faz e por que agora. Curto.
3. **Nomes no código em português, sem acento** (ex.: `calcular_ir`). Comentários e documentação em português.
4. **Nada de dependências novas sem perguntar.** O `motor` não tem nenhuma dependência externa.
5. **Um commit por fase ou etapa**, com mensagem clara. **Não fazer push**; o Lima faz.
6. **Regras financeiras que mudam com o tempo** (alíquotas de IR, IOF, isenções) ficam em **tabelas com data de vigência**, nunca soltas no meio do código.
7. **O app é educativo:** mostra resultados de simulações, nunca recomenda investimentos. **Todo resultado traz um aviso curto de que é simulação.**
8. **Mudanças visuais terminam com um resumo do que mudou na identidade**, para o Lima sincronizar com o design system do Atlas.

## Estrutura
- `motor/` — Rust puro, sem tela e sem dependências. Recebe números, devolve números.
- `motor-wasm/` — camada fina (wasm-bindgen) que só repassa chamadas ao motor.
- `interface/` — Vite + Svelte 5 + TypeScript. Sempre chama o motor via WASM.
- `app/` — Tauri 2; só empacota a interface. Fica fora do workspace do Cargo.
- `referencias/` — cópias do site (tokens, DESIGN.md, fontes, favicon). **Só consulta: não editar.** `interface/src/tokens.css` é cópia de `referencias/global.css`; ressincronizar em vez de editar.

## Provisório
`exemplo_soma` (motor, motor-wasm) e o cartão "Somar dois números" em `interface/src/App.svelte` são o exemplo da Fase 0. O Lima vai substituí-los.
