# Atlas Ferramentas — interface da Fase 1c

A identidade permanece a do site: marinho e ouro, Newsreader e Public Sans locais, tema claro padrão e cantos de 2 px. As referências em referencias/ e a cópia interface/src/tokens.css continuam somente para consulta.

## Organização aprovada

- Página ocupa a largura disponível, com margens responsivas. Formulário de 300 px e resultado no restante; abaixo de 860 px, uma coluna.
- Formulário em quatro passos: Produto, Quanto, Por quanto tempo e Quanto rende. Fica fixo durante a rolagem no computador, com rolagem interna quando necessário.
- Produto usa três selos explicativos. Prazo e indexador usam rádios segmentados; dinheiro e percentuais têm unidades dentro do campo.
- No celular, o atalho fixo mostra o líquido e leva ao resultado com foco de teclado. Desaparece assim que o resultado deixa de estar abaixo da tela.
- Resumo em superfície invertida: líquido, três chips de contexto e uma barra que reparte apenas o rendimento bruto em ganho líquido, IR, IOF e custódia. Perdas não são apresentadas como uma composição positiva.
- Gráficos em painéis separados, na mesma escala, com nomes, valores e marcadores próprios. Dois painéis por linha no computador e um no celular. Essa composição substitui as curvas sobrepostas e foi aprovada na segunda prévia da Fase 1c.
- Ganho líquido é a visualização inicial. Saldo total mostra os depósitos como área em degraus. O eixo ajustado tem aviso explícito; os pontos estimam cada horizonte, sem preço de venda antecipada.
- Mouse, toque/arraste e setas consultam o mesmo período nos painéis. Home/End levam ao início/vencimento. O controle de progresso e a legenda numérica repetida foram removidos.
- Comparações mostram diferenças em torno do zero da simulação: verde neutro para mais, cinza para menos. Nenhum produto é classificado como melhor. Referências com condições idênticas aparecem apenas uma vez.
- Inflação e diferença nominal compartilham uma barra; o ganho real exato permanece separado. Inflação acima do rendimento usa vermelho na extensão. Taxas negativas/deflação usam representação divergente para evitar composição enganosa.
- Detalhes e tabelas começam recolhidos. Mais de 24 linhas são agrupadas por ano. Só termos técnicos dos detalhes mantêm “?”.
- Números tabulares; nos detalhes, parte inteira, centavos e unidade têm colunas próprias para alinhar a vírgula.

## Cores e acessibilidade

As séries usam tokens existentes, sem criar cores fixas: simulação --accent-text, Poupança --muted, Tesouro Selic --ok, CDB de referência --erro. Esses tons são categorias, não notas de risco. Nomes, painéis e marcadores círculo/quadrado/triângulo/losango mantêm a distinção sem depender da cor.

SVG puro, sem biblioteca de gráficos. A animação opcional do líquido dura 240 ms e respeita prefers-reduced-motion; o leitor de tela recebe o valor final. Ajuda funciona por mouse, Enter/Espaço e toque, acompanha a rolagem de foco e fecha com Escape ou perda de foco.

Os aliases de dados da Fase 1b continuam no CSS próprio. Não houve alteração de tokens, fontes, referências do site, sombras ou dependências. Verificações e escolhas matemáticas de apresentação: [docs/fase1c.md](docs/fase1c.md).
