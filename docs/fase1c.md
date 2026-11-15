# Fase 1c — polimento da interface

Implementação após aprovação da prévia revisada, em 14/11/2026. A prévia está em interface/previa-fase1c.html, com seu módulo e CSS próprios. Os campos desse estudo continuam ilustrativos; os gráficos usam um cenário fixo do motor existente.

## O que mudou

| Área | Resultado |
|---|---|
| Resumo | Líquido acompanhado de ganho/perda sobre o total aplicado, taxa no prazo e ganho/perda real. Barra reparte o rendimento bruto; cada parte permite consultar dinheiro e percentual por mouse, teclado ou toque. |
| Evolução | Painéis individuais, todos na mesma escala, com valores maiores e marcadores distintos. Ganho líquido inicial; opção de saldo total com área dos depósitos em degraus. Consulta sincronizada por mouse, toque/arraste, setas e Home/End. |
| Comparação | Barras de diferença em torno de zero e tabela recolhida. Referência idêntica é unificada com a simulação. |
| Inflação | Barra de inflação e diferença nominal, com ganho real exato separado. Inflação excedente aparece em vermelho e a perda real é explícita. |
| Formulário | Quatro passos, selos compactos com explicação, rádios segmentados, unidades internas e marcador de aporte opcional. Coluna fixa no computador; atalho para o resultado no celular. |
| Detalhes | Ajuda só em IR efetivo, IOF, custódia e taxa bruta equivalente. Valores alinhados pela vírgula, com números tabulares. |
| Tabela mensal | Acima de 24 linhas, agrupamento por ano. Por datas, abre o ano civil atual se estiver no intervalo; caso contrário, o primeiro. Em prazo numérico, abre o Ano 1, que representa o período inicial da simulação. |
| Acabamento | Animação do líquido em 240 ms, desativada com movimento reduzido; valor final estável para leitores de tela. Foco visível e balões acompanhando a rolagem do campo. |

## Apresentação financeira

A barra de inflação não rotula a diferença nominal como ganho real. No caso de CDB 12% por 12 meses, 9,90% líquidos menos inflação de 4,63% são **5,27 pontos percentuais**, enquanto o ganho real do motor é **5,04%**. Com aportes, a nota distingue a taxa equivalente do fluxo do ganho real que corrige cada depósito desde sua própria data.

Com inflação superior ao rendimento, a extensão é vermelha. Quando há deflação ou rentabilidade nominal negativa, a composição vira uma comparação divergente com zero explícito. Quando não há ganho líquido positivo, o resumo mostra a perda em texto, em vez de produzir segmentos negativos ou uma barra que ultrapasse 100%.

Os painéis separados foram aprovados em substituição ao gráfico sobreposto do pedido inicial. Ganho líquido mostra a evolução sem que os depósitos escondam os rendimentos; saldo total conserva a área em degraus. Os eixos são comuns aos painéis e ajustados ao intervalo. No modo de saldo, a área parte do limite inferior visível, conforme o aviso, e não representa o zero monetário.

Referências são unificadas apenas para Poupança, Tesouro Selic com adicional zero, ou CDB a exatamente 100% do CDI. O produto e a taxa já interpretada pelo WASM determinam isso; igualdade acidental do saldo não é usada. Tesouro Selic com adicional diferente de zero continua acompanhado da referência sem adicional.

## Única alteração de cálculo: taxa equivalente

As regras de rendimento, impostos, custódia, parcelas, datas, aniversários e inflação da Fase 1b permanecem inalteradas. A equivalência continua encontrando o fator anual que iguala o líquido do mesmo fluxo, mas agora o converte para o indexador da simulação:

- Prefixado: taxa efetiva anual.
- Percentual do CDI: percentual da taxa diária equivalente do CDI, como antes.
- CDI + taxa: fator anual equivalente dividido pelo fator anual do CDI, menos um.
- IPCA + taxa: fator anual equivalente dividido pelo fator anual do IPCA, menos um.
- Selic e Poupança: percentual do CDI. Para Selic, a tela explica que o modelo não oferece a referência isenta atrelada à Selic.

O adicional pode ser negativo, desde que maior que −100%. CDI zero impede somente uma equivalência em percentual do CDI; não elimina a equivalência prefixada. Custódia da simulação original continua compondo o líquido a igualar. A equivalência é matemática e não garante produto ofertado, liquidez ou prazo mínimo; vale também para a apresentação de CDI + taxa em um fluxo isento.

Os campos antigos da ponte foram preservados; foram acrescentados o indexador explícito da equivalência, identificadores das referências e a identificação da referência idêntica.

## Conferência

- **cargo test --workspace**: 69 testes, incluindo equivalências por indexador, com e sem aportes, e Tesouro Selic com custódia.
- **cargo clippy --workspace --all-targets -- -D warnings**: passou.
- **npm run test:wasm**: 7 testes, incluindo transporte dos novos campos, unificação somente nas condições corretas e preservação dos casos A a P.
- **npm run check**: passou. O comando cobre os arquivos TypeScript; os componentes Svelte são compilados pelo build.
- Build da interface e do WASM: passou sem avisos.
- Playwright/Edge: 30 combinações — 1920, 1440 e 420 px, dois temas, nos cinco cenários solicitados: CDB prefixado sem aporte; Tesouro Selic com R$ 500 de aporte por 24 meses; LCI a 90% CDI; Poupança por datas; e Poupança com IPCA 8% e TR zero para obter ganho real negativo.
- Todos os cenários sem rolagem horizontal, erros/avisos de console, referências ARIA ausentes ou coordenadas SVG não finitas. Setas e Home/End sincronizam os painéis e os valores finais coincidem com o resumo.
- Contraste por cores computadas: 273–275 trechos avaliados por configuração, em 1440 e 420 px, nos dois temas; mínimo de 5,00:1 no claro e 5,39:1 no escuro. Sem falhas nos limites de texto aplicáveis.
- Tab percorreu 35 controles na configuração CDB, incluindo campos, rádios, gráfico e detalhes, com foco visível. Ajuda por Enter/Escape, coluna fixa, atalho móvel com transferência de foco e toque/arraste no gráfico passaram.
- Painéis conferidos também em monocromia: nomes, separação e marcadores preservam sua identificação.
- Conferência adicional passou para animação/cancelamento, alinhamento efetivo dos centavos, taxas zero, perda nominal/deflação e agrupamentos de 36 meses e de anos civis com o ano atual aberto.

A conferência nativa foi concluída em 15/11/2026, após a restauração da janela pelo usuário. O executável compilado, carregado em tauri.localhost, apresentou formulário, resumo e painéis coerentes com a interface do navegador. No cenário CDB prefixado de R$ 10.000 a 12% por 12 meses, confirmou R$ 10.990,00 líquidos e R$ 990,00 de ganho. Foram conferidos os temas claro e escuro, a troca entre ganho líquido e saldo total e a consulta sincronizada dos painéis com Home/End. O app foi deixado aberto no tema claro, em ganho líquido e no vencimento. A pendência de inspeção nativa está encerrada; a matriz de 30 cenários acima corresponde à verificação mais ampla no navegador.

As capturas antes/depois em 1440 e 420 px, nos dois temas, foram salvas como artefatos locais da sessão. O Playwright foi usado como ferramenta temporária de verificação; não foi acrescentado às dependências do aplicativo.

## Escopo e limites

Sem novas dependências, alterações nas referências do site ou nos tokens copiados, acesso à rede no app, mudanças nas regras financeiras ou funcionalidades da Fase 2. Venda antecipada, marcação a mercado e taxas futuras continuam fora do modelo, conforme [fase1b.md](fase1b.md).

A representação divergente em taxas negativas e a abertura do primeiro ano em prazos numéricos são escolhas explícitas de apresentação, não novos cálculos financeiros. A composição aprovada foi implementada; nenhum item funcional desta fase foi adiado.

## Ajustes finais — 15/11/2026

Rodada restrita à interface, sem alterar motor, ponte WASM, seus testes ou dependências. O formulário foi compactado e perdeu a rolagem interna; fica fixo somente quando sua altura real cabe na janela. No CDB, mede cerca de 762 px: cabe em 1440 × 800 e acompanha a página em 1366 × 768. Formulários maiores e hipóteses expandidas também acompanham a página.

Títulos usam ouro, cinza, azul e violeta, com marcadores preservados; verde/vermelho indicam mais/menos. No celular, os mini-painéis ficam em 2 × 2, com eixo simplificado e toque/arraste sincronizado. O bloco mede cerca de 765 px e a página CDB cerca de 3.490 px em 420 px. Textos de inflação e comparação foram simplificados; pontos percentuais e fatores ficaram na ajuda.

Passaram 40 combinações Playwright sobre a dist nova: 1366 × 768, 1440 × 800, 1920 × 1080 e 420 × 900, dois temas e cinco cenários. Sem rolagem interna/lateral, avisos de console, cores semânticas nos títulos ou falhas de contraste. Build e checagem TypeScript passaram; o executável foi recompilado, seus recursos JS/CSS conferem com a dist testada e o visual novo foi conferido no Tauri. Capturas em 1440 × 800 e 420 px foram salvas como artefatos locais.

## Comparações escolhidas nos gráficos

A simulação principal permanece no primeiro painel. Três espaços permitem escolher Poupança, Tesouro Selic ou CDB 100% do CDI entre as referências disponíveis, ou configurar outro produto com seu indexador e taxa. Para LCI IPCA+, a periodicidade também pode ser escolhida. O mesmo valor inicial, cronograma de aportes, prazo e indicadores da simulação principal são usados em todas as curvas; as escolhas não são salvas após fechar o app.

Os títulos personalizados chamam novamente o motor existente e exibem seus erros e avisos. A seção de barras abaixo mantém as referências automáticas, independentemente dos gráficos escolhidos. A prévia foi conferida em desktop e a navegação e largura verificadas em 420 px; LCI a 90% do CDI, entrada inválida e saldo total foram testados com WASM real. Cores e marcadores continuam distintos por espaço.
