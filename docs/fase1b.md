# Fase 1b — regras, referências e conferência

Implementação autorizada em 14/11/2026; prévia visual aprovada antes da ligação aos cálculos. As alterações preservam o motor sem dependências e as simplificações de remuneração da Fase 1.

## Regras do modelo

- Aportes no modo numérico entram no dia `arredondar(k × 365 / 12)`, sem aporte no vencimento. Anos com aportes devem equivaler a meses inteiros. Dias desativam o aporte na tela; a API recusa aporte não zero nesse modo.
- Datas civis são calculadas no Rust, sem horário/fuso. Aportes mantêm o dia original e são limitados ao último dia de meses curtos, sem deslocar os meses seguintes: 31/jan → 28/fev → 31/mar. Só entram antes do resgate.
- Cada parcela tem seu próprio IR e IOF no resgate final. O IR efetivo é a soma do IR dividida pelo rendimento bruto; sem ganho, é zero.
- Rentabilidades líquidas anual/mensal são taxas equivalentes dos fluxos de depósitos e do resgate (busca numérica monotônica), não ganho dividido pelo total aplicado. A taxa no prazo é a taxa anual equivalente acumulada pelo prazo inteiro.
- Com aportes, ganho real compara o líquido com a soma dos depósitos corrigidos desde suas próprias datas. “Em dinheiro de hoje” expressa o líquido em moeda da data inicial.
- Poupança usa a regra de novos depósitos de pessoa física. Combina fatores de TR e remuneração adicional; não soma percentuais. A mensalização da parcela adicional abaixo do limite é `(1 + 0,7 × Selic)^(1/12) − 1`, com taxa em fração. A Circular 3.595 determina arredondar o percentual adicional mensal a quatro casas, usando NBR 5891; o motor usa empate para o par. Não há rendimento proporcional fora dos aniversários.
- Por datas, depósito de poupança nos dias 29–31 adota o dia 1º do mês seguinte como base: depósito em 29/jan começa a contar em 1/fev e recebe o primeiro crédito em 1/mar. No modo numérico, os aniversários seguem os marcos de meses aproximados.
- Custódia: estimativa de 0,20% a.a. provisionada diariamente em dias corridos sobre a curva bruta; no Tesouro Selic, só no excedente agregado de R$ 10 mil. O dia de aplicação é tratado como saldo inicial liquidado. O custo é descontado no resgate; não há cupons nem débitos intermediários no modelo. Não reduz a base do IR. Outros investimentos do CPF, preço unitário do mercado, liquidação em dias úteis e calendário real de B3 não são conhecidos: os valores são estimativas, não conciliação com extrato.
- LCI e LCA são produtos distintos. LCI IPCA exige escolher atualização mensal ou anual/não mensal para o aviso. O prazo mínimo é conferido para cada parcela. No modo por datas, o mínimo usa meses de calendário; no modo numérico, a conversão aproximada da Fase 1. O aviso não impede simulações ilustrativas.
- Equivalência iguala o líquido do mesmo fluxo, incluindo a custódia da simulação original. Isento é comparado a CDB; tributado, a LCI/LCA. Para prefixado isento, a saída é taxa ao ano; os demais usam percentual do CDI. Se CDI zero ou outra hipótese não permitir solução válida, a tela informa que não há equivalência. Não garante título existente, liquidez ou prazo mínimo.
- A comparação usa exatamente o mesmo cronograma; não indica um investimento vencedor. O gráfico compara saldos líquidos da simulação, Poupança, Tesouro Selic e CDB 100% do CDI. Cada ponto inclui depósitos realizados até aquele dia e desconta IR/IOF por idade de parcela e custódia acumulada até ali. O depósito feito no próprio ponto entra no saldo com rendimento zero. É uma estimativa de encerramento em cada horizonte com as mesmas hipóteses constantes, sem marcação a mercado ou promessa de liquidez.
- Regras e isenções vigentes hoje são aplicadas mesmo em datas históricas. Não é uma simulação de regimes tributários passados nem venda antecipada.

## Referências oficiais consultadas em 14/11/2026

| Assunto | Fonte e vigência usada |
|---|---|
| Custódia 0,20% | [B3 — tarifas](https://www.b3.com.br/pt_br/produtos-e-servicos/tarifas/tarifas-de-tesouro-direto/), [anúncio de redução](https://www.b3.com.br/pt_br/noticias/titulos-publicos.htm): 01/01/2022 |
| Isenção Tesouro Selic | Mesmas fontes: R$ 10 mil de estoque por CPF, desde 01/08/2020; excedente sujeito à taxa |
| Base do IR e custódia | [Tesouro Direto — impostos e taxas](https://www.tesourodireto.com.br/en/b/impostos-e-taxas-no-tesouro-direto): custódia/administração não deduzem a base tributável |
| Poupança e aniversários | [Banco Central — remuneração](https://www.bcb.gov.br/estatisticas/remuneradepositospoupanca); novos depósitos desde 04/05/2012 |
| Mensalização | [Circular BCB 3.595/2012](https://normativos.bcb.gov.br/Lists/Normativos/Attachments/49173/Circ_3595_v1_O.pdf), publicada em 31/05/2012 |
| FGC | [FGC — garantia](https://www.fgc.org.br/sobre-garantia-fgc): R$ 250 mil por CPF/CNPJ e instituição/conglomerado, com principal e rendimentos dentro do limite; teto de R$ 1 milhão em quatro anos, para aplicações desde 22/12/2017 |
| Prazos LCI/LCA | [Resolução CMN 5.215/2025](https://www.bcb.gov.br/estabilidadefinanceira/exibenormativo?numero=5215&tipo=RESOLU%C3%87%C3%83O+CMN), alterando 4.410/2015 e 5.006/2022: seis meses nos casos definidos pela norma, desde a publicação em 26/05/2025. Corrige o registro anterior de 22/05, que era a data de assinatura. LCI com atualização mensal por preços: 36 meses; LCA por preços: 12 meses |

## Indicadores — fotografia manual do SGS

Valores e URLs em `interface/src/indicadores.ts`. Selic: 13,75% a.a., 14/11/2026 (série 432, consulta limitada a essa data). CDI: 13,65% a.a., 12/11/2026 (4389). IPCA acumulado em 12 meses: 4,63%, mês 10/2026 (13522; a data 01/10 identifica o mês, não a publicação). TR: 0,1691% a.m., período iniciado em 12/11/2026 (226, divulgado diariamente em unidade mensal). Todos são hipóteses constantes editáveis. Não há rede no aplicativo.

## Casos L e M — divergência aceita

O dono autorizou usar os resultados das fórmulas, mantendo aqui a diferença para o pedido original.

| Caso | Bruto original | Bruto calculado | IR calculado | Líquido original | Líquido calculado |
|---|---:|---:|---:|---:|---:|
| L | 2.284,67 | 2.284,63 | 34,29 | 2.250,37 | 2.250,35 |
| M | 19.177,31 | 19.177,12 | 446,58 | 18.730,70 | 18.730,55 |

Há também uma divergência na lista de dias: `365 − arredondar(6 × 365/12) = 182`, não 183. O cronograma de L é 365, 335, 304, 274, 243, 213, **182**, 152, 122, 91, 61 e 30 dias. As alíquotas são calculadas por parcela. Valores internos não são arredondados para centavos antes da exibição.

N = R$ 10.616,78, O = R$ 10.744,88 e P = R$ 10.560,00 continuam passando com tolerância de um centavo. A equivalência de LCI 90% do CDI por 365 dias, CDI 13,65%, resulta em aproximadamente 107,83264% do CDI para um CDB.

## Conferência da interface

Conferidos no navegador: produtos disponíveis, casos A/L/N, alternância Prefixado 12 → CDI 100 → CDI 110 → Prefixado 12 → CDI 110, desativação de aportes em dias, aniversário de 29/jan, ajuda com Enter/Escape e detalhes recolhidos. Em 1280 e 420 px nos dois temas: sem rolagem horizontal, sem erros de console, sem referências ARIA inexistentes e sem falhas na verificação de contraste de texto. A prévia foi apresentada e aprovada antes da tela funcional.

A revisão dos registros do Vite identificou avisos de `ResizeObserver` ao alternar larguras, que não tinham aparecido na consulta ao console. A medição do gráfico foi alterada para montagem e evento de redimensionamento da janela, sem observar o próprio SVG. Seis alternâncias entre 1280 e 420 px passaram sem novos avisos nos registros do servidor.

Após o pedido de ampliar a página e comparar títulos, a largura máxima central foi removida e os campos pareados foram alinhados mesmo com rótulos em duas linhas. A revisão em 1920 e 420 px confirmou quatro curvas, ausência de rolagem horizontal, consulta por teclado nos dias 0/30/365 e valores coerentes com as barras finais. O tema escuro também foi conferido em 420 px, sem avisos ou erros no console. Testes Rust verificam que todas as curvas terminam nos líquidos finais, com e sem aportes, e que o ponto intermediário sem aportes equivale à simulação daquele prazo. A ponte WASM confere as quatro séries no último ponto.

## Quatro simulações para conferir no app

Nos quatro casos: prazo de 12 meses, sem modo de datas; IPCA 4,5% a.a. para comparar ganho real. Deixe aporte vazio onde não for mencionado.

| Caso | Preenchimento | Resultado esperado |
|---|---|---|
| A | CDB/LC/RDB, prefixado, R$ 10.000, taxa 12% a.a. | Bruto R$ 11.200, IR R$ 210 e líquido **R$ 10.990,00** |
| L corrigido | CDB prefixado, R$ 1.000 iniciais e R$ 100 por mês, 12% a.a. | Aplicado R$ 2.100, bruto R$ 2.284,63, IR R$ 34,29 e líquido **R$ 2.250,35** |
| N | Poupança, R$ 10.000, Selic 15% a.a. e TR 0% a.m. | Bruto e líquido **R$ 10.616,78**, sem impostos |
| Custódia | Tesouro Selic, R$ 20.000, adicional 0%, Selic 15% a.a. | Bruto R$ 23.000, IR R$ 525, custódia estimada R$ 22,94 e líquido **R$ 22.452,06** |

No último caso, R$ 8.000 em vez de R$ 20.000 termina em R$ 9.200 brutos: custódia zero, IR R$ 210 e líquido R$ 8.990. Já uma carteira que começa abaixo de R$ 10 mil e ultrapassa o limite durante o prazo pode passar a ter cobrança. O limite incide sobre o estoque diário, não só o valor inicial.

O executável foi recompilado e iniciado pelo atalho local. A autorização da ferramenta de controle da janela nativa expirou antes da inspeção; a conferência interativa dos cálculos foi feita no navegador, e a conferência do motor compilado em WASM também roda automaticamente.
