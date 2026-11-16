# Atlas Ferramentas — interface da Fase 2

A identidade permanece a do site: marinho e ouro, Newsreader e Public Sans locais, tema claro padrão e cantos de 2 px. As referências em referencias/ e a cópia interface/src/tokens.css continuam somente para consulta.

## Organização aprovada

- Página ocupa a largura disponível, com margens responsivas. Formulário de 300 px e resultado no restante; abaixo de 860 px, uma coluna.
- Formulário em quatro passos: Produto, Quanto, Por quanto tempo e Quanto rende. Espaçamento compacto e sem rolagem interna: fica fixo no computador somente quando sua altura real cabe na janela; caso contrário, acompanha a página.
- Produto usa três selos explicativos. Prazo e indexador usam rádios segmentados; dinheiro e percentuais têm unidades dentro do campo.
- No celular, o atalho fixo mostra o líquido e leva ao resultado com foco de teclado. Desaparece assim que o resultado deixa de estar abaixo da tela.
- Resumo em superfície invertida: líquido, três chips de contexto e uma barra que reparte apenas o rendimento bruto em ganho líquido, IR, IOF e custódia. Perdas não são apresentadas como uma composição positiva.
- Gráficos em painéis separados, na mesma escala, com nomes, valores e marcadores próprios. Dois painéis por linha; no celular, mini-painéis em 2 × 2, com valor acima da curva e apenas início/vencimento no eixo. Essa composição substitui as curvas sobrepostas e foi aprovada na segunda prévia da Fase 1c.
- A simulação principal começa visível e os três espaços iniciam com referências distintas. Cada espaço pode ser esvaziado, trocado ou receber outro produto. A edição aparece alinhada abaixo dos espaços, com os mesmos campos e botões do formulário. Valor inicial, aportes, prazo e indicadores são comuns.
- Ganho líquido é a visualização inicial. Saldo total mostra os depósitos como área em degraus. O eixo ajustado tem aviso explícito; os pontos estimam cada horizonte, sem preço de venda antecipada.
- Mouse, toque/arraste e setas consultam o mesmo período nos painéis. Home/End levam ao início/vencimento. O controle de progresso e a legenda numérica repetida foram removidos.
- Comparações mostram diferenças em torno do zero da simulação: verde para mais, vermelho para menos. Os rótulos dizem “a mais” ou “a menos”, sem limites numéricos do eixo. Nenhum produto é classificado como melhor. Referências com condições idênticas aparecem apenas uma vez.
- Barras e tabela lado a lado usam as escolhas, cores e marcadores dos gráficos. A tabela começa recolhida, ocupa toda a largura abaixo dos dois cartões, destaca discretamente o maior valor líquido e rola dentro da caixa no celular, com a primeira coluna fixa. Avisos curtos ficam abaixo da curva de cada título, com explicações na ajuda.
- A barra mostra inflação e o que sobrou; uma frase explica quanto o dinheiro cresceu de verdade. Pontos percentuais e a explicação por fatores ficam apenas na ajuda. Inflação acima do rendimento usa vermelho na extensão. Taxas negativas/deflação usam representação divergente para evitar composição enganosa.
- Detalhes e tabelas começam recolhidos. Mais de 24 linhas são agrupadas por ano. Só termos técnicos dos detalhes mantêm “?”.
- Números tabulares; nos detalhes, parte inteira, centavos e unidade têm colunas próprias para alinhar a vírgula.

## Cores e acessibilidade

A paleta própria dos títulos fica no CSS do app: simulação em ouro e os três espaços em cinza, azul e violeta, independentemente do título escolhido. As cores têm versões com contraste para cada tema. Verde e vermelho são reservados aos sentidos de ganho/mais e perda/menos. Nomes, painéis e marcadores círculo/quadrado/triângulo/losango mantêm a distinção sem depender da cor.

SVG puro, sem biblioteca de gráficos. A animação opcional do líquido dura 240 ms e respeita prefers-reduced-motion; o leitor de tela recebe o valor final. Ajuda funciona por mouse, Enter/Espaço e toque, acompanha a rolagem de foco e fecha com Escape ou perda de foco.

Os aliases de dados da Fase 1b continuam no CSS próprio. Os tokens copiados do site, fontes, referências, sombras e dependências permanecem inalterados. Verificações e escolhas matemáticas de apresentação: [docs/fase1c.md](docs/fase1c.md).
