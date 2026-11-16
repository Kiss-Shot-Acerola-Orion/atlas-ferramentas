# Fase 2 — comparador livre

Os três espaços começam com Poupança, Tesouro Selic e CDB 100% do CDI, exceto quando uma referência tem as mesmas condições da simulação. Podem ser esvaziados, trocados ou preenchidos com um título personalizado; a edição fica abaixo dos espaços e usa os componentes do formulário principal. Condições duplicadas não geram um segundo painel.

Gráficos, barras e tabela recolhida compartilham as escolhas e os resultados do motor. A tabela inclui valores, custos, inflação e características de proteção e liquidez; o maior líquido recebe apenas um marcador discreto. Os painéis exibem avisos por título, com explicações no botão de ajuda. As escolhas duram apenas a sessão.

O motor de cálculo não mudou. A ponte WASM expõe os limites de FGC e isenção de custódia já presentes nas tabelas do motor, para os avisos da interface; há teste do repasse. O alerta de FGC compara o saldo bruto estimado com o limite por instituição e não considera outras aplicações. A isenção de custódia considera apenas a carteira simulada.

## Ajustes posteriores

A tabela lado a lado ocupa a largura inteira abaixo dos dois cartões, com rolagem horizontal apenas no celular. Os avisos ficam abaixo das curvas; o texto do Tesouro esclarece que a custódia incide sobre o excedente do limite. Os detalhes preservam os centavos na mesma linha, mensagens de duplicidade usam cor neutra e o eixo usa marcas redondas com zero quando há ganhos negativos.

A interface foi verificada em 1366 × 768, 1440 × 800, 1920 × 1080 e 420 × 900, nos dois temas, incluindo tabela aberta, formulário, centavos, avisos e taxa negativa. Sem erros no console ou rolagem lateral.
