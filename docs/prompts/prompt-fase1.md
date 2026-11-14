# Atlas Ferramentas — Fase 1: calculadora de renda fixa

A Fase 0 está pronta (motor → WASM → interface → app Tauri, com o exemplo provisório `exemplo_soma`). Agora vamos construir a primeira ferramenta de verdade: uma **calculadora de rentabilidade de renda fixa**.

Antes de escrever código, mostre o plano (tipos e funções do motor, como os dados cruzam o WASM, desenho da tela) e espere o meu OK.

## Mudança de regra: quem escreve o motor

Desisti de aprender Rust por enquanto. **A partir de agora você escreve o motor também.** Primeira tarefa, antes de tudo:

- No `CLAUDE.md`, troque a regra 1 ("`motor/src` é do Lima") por: "O Claude escreve o motor. O Lima não programa: ele testa o app, decide e confere os números. Todo cálculo do motor tem teste automático." Ajuste também o parágrafo "Quem é o Lima" e o comentário no topo de `motor/src/lib.rs`. Se isso já estiver feito, só confira.
- As outras regras continuam valendo (explicar comandos, nomes em português sem acento, nada de dependência nova sem perguntar, tabelas com vigência, aviso de simulação, sem push).

Como eu não leio código, **os testes são a minha garantia**. Capriche neles.

## O que a calculadora faz

A pessoa informa um investimento de renda fixa e vê quanto ele rende, quanto vai de imposto e quanto sobra de verdade.

### Entradas

| Campo | Detalhe |
|---|---|
| Valor investido | Em R$, maior que zero |
| Prazo | Número + unidade (dias, meses ou anos). O motor recebe sempre **dias corridos**: meses → `arredondar(meses × 365 / 12)`, anos → `anos × 365`. Mostre "equivale a N dias" |
| Tipo de título | Prefixado · % do CDI · CDI + taxa · IPCA + taxa |
| Taxa do título | % ao ano (ou % do CDI, conforme o tipo) |
| CDI esperado | % ao ano. Só aparece quando o tipo usa CDI |
| IPCA esperado | % ao ano. Sempre aparece (é usado no ganho real) |
| Isento de IR | Caixa de seleção, para LCI/LCA |

CDI e IPCA são **suposições digitadas pela pessoa** nesta fase (dados automáticos ficam para a Fase 5). Deixe isso claro na tela.

### Contas (convenção simplificada da Fase 1)

Dias úteis e calendário de feriados ficam para a Fase 6. Por enquanto, considere 252 dias úteis por ano distribuídos igualmente: `dias_uteis = dias × 252 / 365` (pode ser fracionário).

1. **Taxa efetiva ao ano (`i`)**
   - Prefixado: `i = taxa`
   - % do CDI: a porcentagem incide sobre a taxa **diária** do CDI:
     `fator_dia = 1 + ((1 + cdi)^(1/252) − 1) × percentual` e `i = fator_dia^252 − 1`
   - CDI + taxa: `i = (1 + cdi) × (1 + taxa) − 1`
   - IPCA + taxa: `i = (1 + ipca) × (1 + taxa) − 1`
2. **Valor bruto:** `bruto = valor × (1 + i)^(dias / 365)` e `rendimento = bruto − valor`
3. **IOF** (só se `dias < 30` e o título não for isento): `iof = rendimento × percentual_da_tabela[dias]`
4. **IR** (zero se isento): `ir = (rendimento − iof) × aliquota(dias)`
5. **Valor líquido:** `liquido = bruto − iof − ir`
6. **Rentabilidade líquida:** no período `liquido / valor − 1`; ao ano `(liquido / valor)^(365 / dias) − 1`
7. **Ganho real:** `inflacao_periodo = (1 + ipca)^(dias / 365) − 1`;
   `ganho_real = (liquido / valor) / (1 + inflacao_periodo) − 1`;
   poder de compra de hoje `= liquido / (1 + inflacao_periodo)`

Calcule com precisão total e arredonde para centavos só na hora de mostrar.

### Tabelas (com data de vigência, fora do meio do código)

**IR, tabela regressiva** (por dias corridos): até 180 → 22,5% · 181 a 360 → 20% · 361 a 720 → 17,5% · acima de 720 → 15%.

**IOF regressivo** (% do rendimento, do dia 1 ao dia 30):
96, 93, 90, 86, 83, 80, 76, 73, 70, 66, 63, 60, 56, 53, 50, 46, 43, 40, 36, 33, 30, 26, 23, 20, 16, 13, 10, 6, 3, 0.

Antes de usar, **confira as duas tabelas em fonte oficial** (Receita Federal / Decreto 6.306/2007) e registre no código a fonte e a data de início de vigência. Se encontrar qualquer diferença, pare e me avise.

**LCI/LCA (isento):** IR zero e sem IOF. Pesquise em fonte oficial (CMN/Banco Central) o prazo mínimo atual desses títulos, guarde numa tabela com vigência e mostre um aviso quando o prazo digitado for menor que ele (o cálculo continua, só com o aviso). Me diga a fonte que usou.

### Entradas inválidas

Valor ≤ 0, prazo menor que 1 dia, taxa ≤ −100% ou campos vazios não podem quebrar o app: o motor devolve um erro e a tela mostra uma mensagem clara em português ao lado do campo.

## Casos de referência (viram testes automáticos)

Calculei estes casos por fora, com as fórmulas acima. Os testes do motor precisam bater com eles **com tolerância de R$ 0,01**. Em todos: IPCA esperado 4,5% a.a.; quando há CDI, 13,65% a.a.

| # | Título | Valor | Dias | Bruto | IOF | IR | Líquido | Ganho real |
|---|---|---|---|---|---|---|---|---|
| A | Prefixado 12% | 10.000 | 365 | 11.200,00 | 0 | 210,00 (17,5%) | 10.990,00 | 5,17% |
| B | 100% do CDI | 5.000 | 180 | 5.325,67 | 0 | 73,28 (22,5%) | 5.252,39 | 2,79% |
| C | 110% do CDI | 20.000 | 720 | 26.400,07 | 0 | 1.120,01 (17,5%) | 25.280,05 | 15,89% |
| D | CDI + 2% | 8.000 | 721 | 10.711,42 | 0 | 406,71 (15%) | 10.304,70 | 18,08% |
| E | IPCA + 6% | 15.000 | 1095 | 20.387,21 | 0 | 808,08 (15%) | 19.579,13 | 14,38% |
| F | LCI 90% do CDI, isento | 10.000 | 365 | 11.220,54 | 0 | 0 | 11.220,54 | 7,37% |
| G | Prefixado 12% | 10.000 | 20 | 10.062,29 | 20,56 (33%) | 9,39 (22,5%) | 10.032,34 | 0,08% |
| H | Prefixado 12% | 10.000 | 181 | 10.578,08 | 0 | 115,62 (20%) | 10.462,46 | 2,37% |
| I | Prefixado 12% | 10.000 | 360 | 11.182,63 | 0 | 236,53 (20%) | 10.946,10 | 4,81% |
| J | Prefixado 12% | 10.000 | 361 | 11.186,10 | 0 | 207,57 (17,5%) | 10.978,53 | 5,11% |
| K | Prefixado 12% | 10.000 | 30 | 10.093,58 | 0 | 21,06 (22,5%) | 10.072,53 | 0,36% |

Outras taxas de conferência: no caso C a taxa efetiva é 15,1131% a.a.; no F, 12,2054% a.a.

Se algum caso não bater, **não ajuste o teste**: me mostre a diferença e a sua conta, porque o erro pode ser meu.

Além desses, teste as bordas das tabelas (180/181, 360/361, 720/721, 29/30 dias), cada erro de validação e a conversão de meses/anos para dias.

## Motor e ponte WASM

- Motor continua Rust puro, **sem dependências**. Sugestão: um tipo para o título (enum), uma struct de entrada, uma de resultado e uma função principal `simular`. Tabelas num módulo próprio.
- `motor-wasm` continua fino: só converte e repassa. Se precisar de dependência para passar structs (ex.: serde), proponha no plano e espere meu OK. Ela só pode entrar no `motor-wasm`, nunca no `motor`.
- Apague o `exemplo_soma` do motor, da ponte e da tela.

## Tela

- Uma tela só: formulário de um lado, resultado do outro (um embaixo do outro em janela estreita). Siga `referencias/DESIGN.md` e os tokens já usados. Tema claro e escuro.
- O resultado atualiza ao mudar os campos (sem botão "calcular", a não ser que você veja um bom motivo).
- Mostre: valor bruto, rendimento, IOF (só quando existir), IR com a alíquota, **valor líquido em destaque**, rentabilidade líquida no período e ao ano, inflação no período, ganho real e o valor em poder de compra de hoje.
- Números no padrão brasileiro (R$ 1.234,56; vírgula decimal). Os campos aceitam vírgula.
- Rótulos em linguagem simples, para quem é curioso e não é do mercado. Uma linha curta de explicação onde o termo for difícil (ex.: "ganho real: quanto sobra depois de descontar a inflação").
- Avisos fixos e discretos: é uma simulação educativa, não recomendação; CDI e IPCA são suposições de quem preenche; os dias úteis são aproximados nesta versão.
- Valores iniciais de exemplo já preenchidos, para a tela não abrir vazia.

## Verificação antes de terminar

- `cargo fmt`, `cargo clippy` e `cargo test` sem erro; build da interface sem erro.
- Abra a interface (use o Playwright se estiver disponível) e confira, nos dois temas e em janela estreita: digite os casos A, F e G e compare com a tabela.
- Abra o app Tauri e confirme que a calculadora funciona nele.

## Não fazer nesta fase

Comparador de títulos, gráficos, dados da internet, dias úteis reais, taxa de custódia, instalador, versão para o site.

## Ao terminar

Commit (sem push), atualize o README, e me entregue: um resumo curto, as fontes oficiais que você usou para as tabelas, e um roteiro de 3 simulações para eu digitar no app e conferir os números.
