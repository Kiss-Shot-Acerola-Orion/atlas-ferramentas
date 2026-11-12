# Atlas Ferramentas — Fase 0: Fundação

Você vai montar a base de um projeto novo, o **Atlas Ferramentas**: calculadoras financeiras educativas (começando por uma calculadora de renda fixa) que rodam como app de Windows (depois Mac) e, mais tarde, numa aba do site do Atlas (eduatlas.com.br, feito em Astro, que está em outro repositório).

Antes de criar qualquer arquivo, mostre o plano (estrutura de pastas, ferramentas e versões escolhidas) e espere o meu OK.

## Quem sou eu e como trabalhar comigo

- Sou iniciante em programação e estou aprendendo Rust. **O motor de cálculo será escrito por mim**, com ajuda. Você cuida do resto (estrutura, interface, app, automações).
- Explique em português, de forma curta, **todo comando de terminal** que você rodar ou me pedir para rodar: o que ele faz e por que agora. Pode aprofundar aos poucos ao longo das fases.
- Uso Windows neste computador. O Mac (Intel) entra numa fase futura.

## Arquitetura

- **motor/**: biblioteca Rust pura, sem tela e sem dependências externas. Recebe números, devolve números. É aqui que vão as contas (juros, IR, IOF, comparações).
- **Ligação com WebAssembly**: uma camada fina que expõe as funções do motor para a interface via WebAssembly (wasm-bindgen). Verifique qual é hoje a ferramenta recomendada e mantida para compilar Rust para WASM antes de escolher (por exemplo, confirme a situação do wasm-pack).
- **interface/**: interface web (Vite + Svelte + TypeScript). Ela chama o motor **sempre pelo WASM**, tanto no app quanto no site, para que exista um único caminho de cálculo.
- **app/**: Tauri 2, que só empacota a interface como programa de Windows/Mac.
- Use um workspace do Cargo para o motor e a camada WASM.
- Se você achar que algo dessa arquitetura é uma má ideia, diga antes de seguir.

## O que a Fase 0 entrega

1. Estrutura de pastas acima, com `.gitignore` e um `README.md` em português (o repositório já tem um README.md quase vazio e um `.gitattributes` do GitHub Desktop; pode substituir o README) explicando o projeto, as pastas e os comandos principais.
2. **Exemplo de ponta a ponta**: no motor, uma função simples `exemplo_soma(a, b)` com um teste. A interface tem dois campos, um botão e mostra o resultado vindo do motor via WASM. O app Tauri abre essa tela no Windows. Marque claramente que esse exemplo é provisório e que eu vou substituí-lo.
3. Interface com a identidade visual do Atlas: paleta marinho e ouro, tema claro padrão e escuro. Em `referencias/` estão, copiados do site: `global.css` (tokens de cor, tipografia e espaçamento), `DESIGN.md` (regras da identidade) `favicon.svg` (o selo com A, que pode virar o ícone do app) e `fonts/` (Newsreader e Public Sans, as fontes do site; copie as que usar para a interface, porque o app precisa funcionar offline). Use os tokens do `global.css` e siga o `DESIGN.md` no que fizer sentido para um app. Por enquanto basta uma tela simples e bonita, sem caprichar demais. Os arquivos de `referencias/` são só consulta: não os edite.
4. **CLAUDE.md** com as regras abaixo.
5. **GitHub Actions** que, a cada push, roda: `cargo fmt --check`, `cargo clippy`, `cargo test` e a compilação da interface com o WASM. Ainda **não** gere instaladores (isso é da Fase 3).
6. Verifique: `cargo test` passa, o app abre no Windows em modo de desenvolvimento e a soma aparece na tela. Me mostre como rodar cada um.

## Regras para o CLAUDE.md

- **A pasta `motor/src` é do Lima.** Não escreva nem edite código ali, a não ser que eu peça explicitamente naquela mensagem. Você pode: ler, revisar, explicar erros do compilador em português, sugerir caminhos (explicando o porquê) e propor casos de teste com valores. Prefira me dar pistas a me dar a resposta pronta, a não ser que eu peça.
- Explique em português todo comando de terminal.
- Nomes no código em português, sem acento (ex.: `calcular_ir`). Comentários e documentação em português.
- Nada de dependências novas sem me perguntar.
- Um commit por fase ou etapa, com mensagem clara. **Não faça push**; eu faço.
- Regras financeiras que mudam com o tempo (alíquotas de IR, IOF, isenções) ficam em tabelas com data de vigência, nunca soltas no meio do código.
- O app é uma calculadora educativa: mostra resultados de simulações, nunca recomenda investimentos. Todo resultado traz um aviso curto de que é simulação.
- Mudanças visuais terminam com um resumo do que mudou na identidade, para eu sincronizar com o design system do Atlas.

## Não fazer nesta fase

- Nada de cálculo financeiro real (isso sou eu que escrevo, a partir da Fase 1).
- Nada de dados da internet, instaladores, assinatura de código ou versão para o site.

Ao terminar: commit, resumo curto do que foi feito e a lista de comandos que eu vou usar no dia a dia, cada um com uma linha de explicação.
