# Atlas Ferramentas — Fase 1c: polimento da interface

A Fase 1b ficou muito boa: 61 testes passando, a parte de fórmulas e datas bem documentada em `docs/fase1b.md`, e a tela sem erros de console nem rolagem lateral. Eu aceito a divergência de L e M: o erro foi meu (arredondei 182,5 para baixo).

Antes de seguir para a Fase 2, quero **polir a interface**. Revisei a tela em 1440 px, 420 px e no tema escuro, simulando CDB prefixado e Tesouro Selic com aportes. Os pontos estão abaixo, em ordem de prioridade.

Antes de mexer:
- Monte uma **prévia visual** (pode ser estática, como na 1b) da nova versão em 1440 px e 420 px, nos dois temas, e espere o meu OK.
- Se discordar de algum ponto, diga antes de fazer.
- **Não mexa nos cálculos**, a não ser nos itens marcados com (motor).
- Regras de sempre: CLAUDE.md, sem dependências novas, gráficos em SVG puro, sem push.

## A. Resultado: contexto para o número principal

1. **O valor líquido sozinho não diz muito.** Logo abaixo dele, coloque 3 "chips" curtos:
   - "R$ 990 de ganho líquido sobre R$ 10.000 aplicados";
   - "9,90% no prazo";
   - "5,04% acima da inflação".

   Com aportes, use o total aplicado.
2. **"Para onde vai o seu dinheiro".** Hoje o "Aplicado" ocupa uns 90% da barra e esconde o que interessa. Troque para uma barra que divide só o **rendimento bruto** em ganho líquido, IR, IOF e custódia, com o valor e o % ao passar o mouse ou tocar. O aplicado vira texto ao lado ("sobre R$ 10.000 aplicados"). No tema claro, o segmento branco sobre o azul parece uma barra vazia; isso some com a mudança.

## B. Gráfico de evolução

3. **Cores parecidas demais.** Tesouro Selic (verde tracejado) e CDB 100% do CDI (azul tracejado) quase não se distinguem, ainda mais quando as linhas se sobrepõem. Use 4 cores bem diferentes dos tokens, com a sua simulação mais grossa e na cor de destaque. As comparações podem ser mais finas, mas cada uma precisa de cor e marcador próprios. Confira também em daltonismo (diferencie por traço ou marcador, não só pela cor).
4. **Falta a referência do que foi aplicado.** A 1b pedia "total aplicado × saldo". Acrescente o total aplicado como **área sombreada em degraus**, atrás das linhas. Assim dá para ver o que é depósito e o que é rendimento. Isso também explica a "dobra" da linha no último mês (que nada mais é que o mês sem aporte).
5. **Eixo X só tem "Início" e "Dia 365".** Coloque marcações em meses (até 24 meses) ou em anos (acima disso), em linguagem simples: "6 meses", "1 ano"...
6. **O controle "Comparar no dia X" pesa demais.** É uma barra dourada grossa que parece uma barra de progresso. Troque por interação direta no gráfico: ao passar o mouse, ou tocar e arrastar no celular, aparece uma linha vertical com um balão com os valores das 4 séries naquele mês. Pelo teclado, as setas mudam o mês. Sem interação, o balão mostra o vencimento.
7. **Tire a repetição.** A legenda do gráfico repete os mesmos 4 valores da seção "No mesmo prazo". Na legenda ficam só os nomes; os valores ficam no balão e na seção de comparação.

## C. Comparação e ganho real

8. **As barras da comparação começam em zero,** então R$ 10.834 e R$ 11.133 parecem iguais. Troque por barras de **diferença em relação à sua simulação**:
   - centro em zero, verde-neutro para mais e cinza para menos;
   - rótulo "+R$ 143,03" ou "−R$ 155,77";
   - a sua simulação aparece como a linha de referência.

   A tabela "Valores da comparação" continua recolhida.
9. **Produto repetido.** Ao simular Tesouro Selic, ele aparece duas vezes ("sua simulação" e "Tesouro Selic", com o mesmo valor). Quando o produto simulado for igual a uma referência, mostre a referência só uma vez, com a marcação "é a sua simulação". Vale para o gráfico e para a comparação.
10. **"Além dos números".** As duas barras começam no meio da faixa e parecem quebradas. Troque por uma barra única: o rendimento líquido inteiro, com a parte "comida pela inflação" em cinza e o restante, o ganho real, em dourado, mais o rótulo de cada parte. Se o ganho real for negativo, mostre isso claramente (a inflação passa do fim da barra, em outra cor).

## D. Formulário

11. **Agrupe em passos curtos,** com um título pequeno em cada: 1 Produto · 2 Quanto · 3 Por quanto tempo · 4 Quanto rende. Hoje é uma coluna longa de campos iguais.
12. **Troque selects pequenos por botões segmentados.** "Como informar o prazo?" (meses | anos | dias | datas) e "Como rende?" (quando houver até 4 opções) viram grupos de botões, acessíveis como grupo de rádio. O seletor de unidade fica colado ao campo de prazo.
13. **"Sobre este produto" ocupa muito espaço antes dos campos.** Troque o quadro de texto por 3 selos compactos embaixo do produto: garantia (FGC / Tesouro / sem garantia), imposto (IR regressivo / isento) e liquidez. Cada selo tem uma explicação curta ao passar o mouse ou tocar.
14. **Unidades dentro do campo.** Use "R$" como prefixo e "% a.a." / "% do CDI" / "% a.m." como sufixo dentro do próprio campo. Assim os rótulos ficam curtos ("Valor inicial", "Aporte por mês", "Taxa") e não quebram em duas linhas, como acontece hoje com "Aporte mensal (R$)".
15. **Aporte vazio** mostra o marcador "opcional".
16. **No computador,** a coluna do formulário fica fixa (`position: sticky`) enquanto o resultado rola. Hoje sobra um vazio grande embaixo dela.
17. **No celular,** o resultado só aparece depois de todo o formulário. Coloque uma barra fixa no rodapé com o valor líquido ("Você recebe R$ 10.990,00 ↓") que leva ao resultado ao tocar. Ela some quando o resultado já está visível.

## E. Ajuda e textos

18. **Excesso de "?".** Em "Ver detalhes", todas as 13 linhas têm um botão "?", e isso polui. Mantenha o "?" só nos termos técnicos (IR efetivo, custódia, taxa bruta equivalente, IOF). Nos termos óbvios (valor bruto, total aplicado), tire.
19. **Taxa equivalente com o mesmo indexador do produto (motor).** Hoje um CDB **prefixado** de 12% vira "uma LCI/LCA precisaria pagar 73,77% **do CDI**", o que mistura indexadores e confunde. Siga o indexador simulado:
    - prefixado → "uma LCI/LCA prefixada de X% ao ano";
    - % do CDI → "X% do CDI";
    - CDI + taxa → "CDI + X%";
    - IPCA + taxa → "IPCA + X%";
    - Selic → "X% do CDI", explicando que não existe LCI atrelada à Selic.

    Atualize os testes.
20. **Tabela mês a mês com mais de 24 linhas:** agrupe por ano, com os anos recolhidos e o ano atual aberto.

## F. Acabamento

21. **Números grandes:** ao mudar um campo, o valor líquido pode animar rapidamente (até 300 ms) do valor antigo para o novo. Desligue com `prefers-reduced-motion`.
22. **Alinhamento:** confira o alinhamento vertical entre os títulos de seção, os "?" e os valores à direita. Em "Valores da comparação" e "Ver detalhes", os valores ficam alinhados pela vírgula (fonte com números tabulares).
23. **Revise o contraste** dos textos pequenos (legendas e notas) nos dois temas.

## Verificação

- Playwright em 1920, 1440 e 420 px, nos dois temas, nestes cenários:
  - CDB prefixado sem aporte;
  - Tesouro Selic com aporte de 500 por 24 meses;
  - LCI a 90% do CDI;
  - poupança com prazo por datas;
  - um caso com ganho real negativo (por exemplo, poupança com IPCA de 8%).
- Sem rolagem lateral, console limpo, navegação completa pelo teclado (inclusive no gráfico) e foco visível.
- `cargo test` e build da interface sem erros. Abra o app Tauri e confira que a tela é a mesma.

## Ao terminar

Commit sem push. Registre em `docs/fase1c.md` o que mudou e o que ficou de fora. Me mande capturas antes/depois em 1440 e 420 px.
