# Atlas Ferramentas — interface da Fase 1b

A identidade continua sendo a do site, copiada em `referencias/DESIGN.md`: marinho e ouro, Newsreader e Public Sans locais, tema claro padrão e cantos de 2 px. Não editar as cópias em `referencias/` ou os tokens copiados em `interface/src/tokens.css` para mudar o app.

## Organização aprovada em 14/11/2026

- Prévia: `interface/previa-fase1b.html`. É um estudo estático com comparações ilustrativas, não o aplicativo.
- Página usa toda a largura, com margens laterais responsivas. Formulário de 300 px à esquerda e resultado no espaço restante. Abaixo de 860 px, uma coluna; a partir de 1250 px, comparações e inflação ficam lado a lado. Campos pareados reservam a mesma altura de rótulo, inclusive com quebra de linha e ajuda.
- Valor líquido e barra de destino em superfície invertida (marinho no claro, gelo no escuro).
- Evolução compara os saldos líquidos da simulação, Poupança, Tesouro Selic e CDB 100% do CDI, sempre com o mesmo cronograma de depósitos. Ouro destaca a simulação; traçados diferentes e legenda com valores distinguem as referências. Um controle de prazo permite consultar os pontos por teclado ou toque. O eixo vertical ajusta o intervalo para tornar as diferenças visíveis, com aviso explícito. Os pontos estimam cada horizonte sem representar preço de venda antecipada.
- Comparação em barras horizontais: apenas a simulação escolhida recebe destaque; nenhuma é rotulada como melhor.
- Rendimento e inflação são barras com centro em zero, incluindo perdas e deflação. O ganho real é calculado pelo motor, não pela diferença das barras.
- Valores detalhados, tabela de comparação e tabela mensal começam recolhidos. Explicações ficam em botões “?” que abrem por mouse, Enter/Espaço ou toque, fecham ao perder foco ou com Escape.
- Aviso de prazo mínimo fica visível. Avisos gerais em uma linha, com “Saiba mais”.

## Tokens próprios de dados

`interface/src/estilos.css` define aliases, sem cores fixas novas: `--graf-aplicado` → `--ink`, `--graf-ganho` → `--accent`, `--graf-ir` → `--erro`, `--graf-iof` → `--muted` e `--graf-custodia` → `--line-2`. São cores categóricas identificadas por legendas, não notas de risco. Os aliases são reaplicados dentro de `.surface` para respeitar os dois temas.

Sem bibliotecas de gráficos, sombras adicionais, degradês ou animações obrigatórias. O CSS global desativa transições em movimento reduzido.
