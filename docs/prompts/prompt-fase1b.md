# Atlas Ferramentas — Fase 1b: completar a calculadora de renda fixa

A Fase 1 ficou boa (40 testes passando, casos A a K corretos, tela limpa nos dois tamanhos). Comparei com as calculadoras do Investidor10, do Yubb e do Valor e faltam algumas coisas que essas ferramentas mostram. Esta fase completa a calculadora antes de passarmos para o comparador (Fase 2).

Antes de escrever código, mostre o plano (o que muda no motor, na ponte WASM e na tela) e espere o meu OK. Se algo abaixo ficar complicado demais ou confuso para quem é leigo, diga antes de fazer.

Regras de sempre: CLAUDE.md, motor sem dependências, testes para todo cálculo, tabelas com fonte e vigência, sem push.

## 1. Escolher o produto, não só o indexador

Hoje a pessoa escolhe "tipo de título" e marca "isento". Troque por um primeiro campo **"O que você quer simular?"**, e o produto define o resto:

| Produto | Indexadores permitidos | IR | Custódia | Garantia (texto informativo) |
|---|---|---|---|---|
| CDB / LC / RDB | Pré, % do CDI, CDI + taxa, IPCA + taxa | Tabela regressiva | Não | FGC |
| LCI | Pré, % do CDI, IPCA + taxa | Isento | Não | FGC |
| LCA | Pré, % do CDI, IPCA + taxa | Isento | Não | FGC |
| Tesouro Selic | Selic + taxa (a taxa pode ser 0 ou negativa) | Tabela regressiva | Sim, com isenção (abaixo) | Tesouro Nacional |
| Tesouro Prefixado | Pré | Tabela regressiva | Sim | Tesouro Nacional |
| Tesouro IPCA+ | IPCA + taxa | Tabela regressiva | Sim | Tesouro Nacional |
| Debênture incentivada | Pré, CDI + taxa, IPCA + taxa | Isento | Não | Sem FGC (risco da empresa) |
| Poupança | Regra própria (abaixo) | Isento | Não | FGC |

- O aviso de prazo mínimo de LCI/LCA passa a ser exato, porque agora se sabe qual dos dois é (resolve a pendência de `docs/decisoes-fase1.md`).
- Mostre um quadrinho fixo "Sobre este produto" com: quem emite, garantia, se tem IR e uma linha sobre liquidez. Só texto, sem nota de risco e sem recomendação.
- **Confirme em fonte oficial e registre com vigência:**
  - **Custódia do Tesouro:** 0,20% ao ano (B3), com o Tesouro Selic isento até R$ 10.000 por CPF (a cobrança só incide sobre o que passa disso). Descubra também, na fonte oficial do Tesouro Direto, se a taxa de custódia é descontada da base do IR, e me diga o que encontrou.
  - **FGC:** limite por CPF e por instituição, e o teto global. Para mim é R$ 250 mil e R$ 1 milhão a cada 4 anos, mas confira.
  - **Poupança:** 0,5% ao mês + TR quando a meta da Selic está acima de 8,5% ao ano; senão, 70% da meta da Selic, mensalizada, + TR. Confirme no Banco Central como é feita a "mensalização".

## 2. Indicadores com valor inicial e data

A pessoa precisa digitar menos. Os campos de **Selic, CDI, IPCA e TR** vêm preenchidos com o valor mais recente de fonte oficial (Banco Central). Ao lado de cada um, o texto "referência de DD/MM/AAAA, edite à vontade". Os valores ficam num arquivo próprio com a data, para a Fase 5 trocar por dados automáticos. Só aparecem os campos que o produto escolhido usa, mais o IPCA, que é sempre usado no ganho real.

## 3. Aportes mensais

Todas as calculadoras de referência têm. Adicione "Valor inicial" e "Aporte mensal (opcional)".

- O aporte do mês k entra no dia `arredondar(k × 365 / 12)`, para k = 1 até meses − 1. Cada aporte é uma "parcela" com o seu próprio prazo até o resgate.
- **IR e IOF são calculados por parcela, cada uma com a sua alíquota**, porque é assim que acontece de verdade. Mostre o "IR efetivo" total (IR ÷ rendimento).
- Com aportes, o prazo precisa ser um número inteiro de meses (ou datas, veja abaixo). Se a pessoa escolher dias, desligue o aporte e explique por quê numa linha.
- Na poupança, aporte e rendimento seguem a regra do "aniversário" mensal.

## 4. Prazo por data

Além de dias, meses e anos, aceite **data de aplicação + data de vencimento** (as ofertas dos bancos mostram a data de vencimento). O motor continua recebendo dias corridos.

## 5. Comparação automática no próprio resultado

Abaixo do resultado principal, uma tabela pequena **"No mesmo prazo e com os mesmos aportes"**:

- **Poupança**, com a regra oficial;
- **Tesouro Selic**, a Selic + 0, com custódia;
- **CDB a 100% do CDI**.

Uma linha para cada, com o valor líquido e a diferença para o produto simulado. Não destaque nenhum como "melhor": a tabela só compara números. (O comparador completo, com títulos lado a lado escolhidos pela pessoa, continua sendo a Fase 2.)

## 6. Taxa equivalente (isento × tributado)

- **Produto isento:** mostre "para render o mesmo, um CDB precisaria pagar X% do CDI" (ou "X% ao ano", conforme o indexador).
- **Produto tributado:** mostre o inverso, "uma LCI/LCA equivalente precisaria pagar X% do CDI".
- Considere o mesmo prazo. Explique numa linha por que o isento costuma pagar menos.

## 7. Evolução no tempo

- **Gráfico de linha:** total aplicado × valor bruto acumulado, mês a mês. Faça em SVG puro, sem biblioteca, nos dois temas e acessível (com um texto que resume o gráfico).
- **Tabela "mês a mês"**, recolhida por padrão: mês, total aplicado, saldo bruto e rendimento acumulado.

## 8. Ajustes pequenos

- Mostre o **CDI acumulado no período** quando o produto usa CDI.
- Mostre a **custódia** como linha própria no resultado, quando houver.
- Mostre a **rentabilidade líquida também ao mês**.
- Em `docs/decisoes-fase1.md`, marque o que esta fase resolveu.

## 9. Correção encontrada na revisão

- **Taxa ao trocar o tipo.** Hoje existe um campo de taxa só, compartilhado por todos os tipos. Quem troca "Prefixado" (12) por "% do CDI" fica com **12% do CDI**, que rende cerca de 1,5% ao ano, e não percebe o engano.
  - Guarde a taxa de cada tipo separadamente.
  - Comece cada tipo com um valor típico: Prefixado 12, % do CDI 100, CDI + taxa 1, IPCA + taxa 6, Selic + taxa 0. Ajuste aos valores de referência atuais, se fizer sentido.
  - Escreva um teste da interface para isso, ou descreva como conferiu.

## Casos de referência novos (tolerância de R$ 0,01)

Foram calculados por fora com as regras acima. Se algum não bater, não ajuste o teste: me mostre a diferença.

| # | Caso | Aplicado | Bruto | IOF | IR | Líquido |
|---|---|---|---|---|---|---|
| L | CDB pré 12% a.a., inicial 1.000 + 100/mês, 12 meses | 2.100,00 | 2.284,67 | 0 | 34,29 | 2.250,37 |
| M | CDB pré 12% a.a., inicial 5.000 + 500/mês, 24 meses | 16.500,00 | 19.177,31 | 0 | 446,61 | 18.730,70 |
| N | Poupança, 10.000, 12 meses, Selic 15%, TR 0 | 10.000,00 | 10.616,78 | 0 | 0 | 10.616,78 |
| O | Poupança, 10.000, 12 meses, Selic 15%, TR 0,1% a.m. | 10.000,00 | 10.744,88 | 0 | 0 | 10.744,88 |
| P | Poupança, 10.000, 12 meses, Selic 8%, TR 0 | 10.000,00 | 10.560,00 | 0 | 0 | 10.560,00 |

- **L e M:** os prazos das parcelas são 365, 335, 304, 274, 243, 213, 183, 152, 122, 91, 61, 30 dias (em L). Por isso, parcelas diferentes pagam alíquotas diferentes.
- **P:** usei `(1 + 0,7 × Selic)^(1/12) − 1` como mensalização. Se o Banco Central disser outra coisa, siga o Banco Central e me avise, porque o caso P muda.
- **Equivalência:** uma LCI a 90% do CDI, com CDI de 13,65% e prazo de 365 dias, equivale a um CDB de cerca de **107,83% do CDI**. Confira com a sua fórmula e, se der diferente, explique.
- **Custódia:** crie você os casos depois de confirmar a regra oficial, incluindo um Tesouro Selic abaixo e outro acima de R$ 10 mil.
- Os casos A a K da Fase 1 continuam valendo (sem aportes).

## Tela

- Continua uma tela só. Ordem do formulário: produto → valores (inicial e aporte) → prazo → taxa e indicadores.
- Resultado: valor líquido em destaque → detalhamento → comparação automática → taxa equivalente → gráfico → tabela mês a mês (recolhida).
- Linguagem para leigos, uma linha de explicação nos termos difíceis (custódia, TR, FGC, IR efetivo).
- Os mesmos avisos fixos de simulação. Acrescente "Valores de referência dos indicadores em DD/MM/AAAA".
- Confira com o Playwright: 1280px e 420px, nos dois temas, sem rolagem lateral e com o console limpo. Digite os casos A, L e N e compare com as tabelas.

## Não fazer nesta fase

- Comparador livre de vários títulos (Fase 2).
- Busca de ofertas reais de bancos.
- Dados automáticos (Fase 5).
- Venda antes do vencimento e marcação a mercado (Fase 6).
- Juros semestrais.
- Instalador.

## Ao terminar

Commit sem push, README e `docs/decisoes-fase1.md` atualizados. Me entregue:
- um resumo curto;
- as fontes oficiais usadas, com as datas;
- a resposta sobre custódia × base do IR;
- um roteiro de 4 simulações para eu conferir no app.
