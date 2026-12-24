# Atlas Ferramentas — ajustes finais da Fase 1c

A Fase 1c ficou muito boa. Revisei a interface pronta (`interface/dist`) em 1440 × 800, 1440 × 900 e 420 px, nos dois temas. Sobraram 6 ajustes pequenos antes da Fase 2. Esta rodada mexe **só na interface**: não altere cálculos nem testes do motor.

Mostre o plano em poucas linhas e espere o meu OK. Regras de sempre: CLAUDE.md, sem dependências novas, sem push.

## 1. Formulário cortado em telas de notebook (prioridade)

A coluna do formulário é `sticky` com `max-height` e rolagem interna. Em 1440 × 800 (um notebook comum), o formulário tem uns 990 px e só 760 px aparecem: **Taxa, Inflação esperada e Hipóteses ficam escondidos**, sem nenhum sinal de que existe mais conteúdo embaixo. Rolagem dentro de rolagem confunde.

- Reduza o espaçamento vertical do formulário, para ele caber inteiro em telas a partir de cerca de 800 px de altura.
- Se mesmo assim não couber, desligue o `sticky` e deixe a coluna rolar com a página. Nada de rolagem interna escondida.
- Confira em 1366 × 768, 1440 × 800 e 1920 × 1080.

## 2. Cores com significado trocado

- **O CDB 100% do CDI está em vermelho,** mas no resto da tela vermelho quer dizer perda: IR, inflação que passou do rendimento. Um produto não deve ter a cor de "prejuízo".
- **O Tesouro Selic está em verde,** e na comparação o verde quer dizer "+R$". A mesma cor tem dois sentidos.

Dê aos 4 títulos cores neutras e bem distintas, que não sejam vermelho nem verde. Guarde verde e vermelho só para "mais" e "menos". Mantenha os marcadores diferentes (círculo, quadrado, triângulo, losango) e confira o contraste nos dois temas.

## 3. Gráficos longos demais no celular

Em 420 px, os 4 painéis empilhados ocupam quase 2.000 px de altura, e a página passa de 4.400 px. No celular:
- os painéis viram mini-painéis 2 × 2, com altura menor, o valor em cima e o eixo simplificado (só "Início" e o vencimento);
- ou existe outra solução que você ache melhor, desde que mantenha a consulta sincronizada pelo toque.

No computador, nada muda.

## 4. "Rendimento e inflação": tirar o jargão

"Diferença nominal 5,27 p.p." e "calculado pela relação entre os fatores" são termos de economista. Para quem é leigo:
- **Na tela:** a barra (inflação × o que sobrou) e uma frase do tipo "Descontando a inflação, seu dinheiro cresceu **5,04%** de verdade."
- **A diferença em p.p. e a explicação técnica** vão para o "?" da seção.
- **Se o ganho real for negativo:** "A inflação foi maior que o rendimento: seu dinheiro perdeu **X%** de poder de compra."

## 5. "Em relação à sua simulação": rótulos mais simples

- **Faixa de referência:** a faixa cinza do topo ("CDB / LC / RDB · sua referência R$ 10.990,00") e a linha "−R$ 160,00 · Sua simulação · zero · +R$ 160,00" são técnicas demais. Troque por uma frase: "Comparado com a sua simulação (R$ 10.990,00):".
- **Barras:** cada barra mostra "R$ 155,77 a menos" ou "R$ 143,03 a mais", com a cor de "menos" ou de "mais" do item 2.
- **Limites do eixo:** os valores de −160 e +160 podem sumir.

## 6. Conferir a versão final

A pasta `interface/dist` que eu revisei é de uns 8 minutos antes das últimas edições em `App.svelte` e `Resultados.svelte`. Gere o build de novo no fim e confira que o app Tauri usa a versão nova.

## Verificação

Playwright em 1366 × 768, 1440 × 800, 1920 × 1080 e 420 px, nos dois temas, nos 5 cenários da Fase 1c. Confira em todos:
- o formulário aparece inteiro, sem rolagem interna;
- as cores seguem a regra do item 2;
- o console está limpo e não há rolagem lateral.

Ao terminar: commit sem push, nota curta no fim de `docs/fase1c.md` e capturas em 1440 × 800 e 420 px.
