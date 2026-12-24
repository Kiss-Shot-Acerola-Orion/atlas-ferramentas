# Atlas Ferramentas — Fase 2: comparador livre

Revisei os dois últimos commits ("Ajusta formulário, cores e leitura…" e "Permite escolher comparações nos gráficos") na `interface/dist` em 1366 × 768, 1440 × 800 e 420 px, nos dois temas. Os 6 ajustes da 1c ficaram certos. O formulário cabe sem rolagem interna, as cores são neutras, os mini-painéis 2 × 2 funcionam no celular, os textos ficaram simples e o console está limpo.

Os espaços de comparação nos gráficos já são o começo da Fase 2. Esta fase completa esse **comparador livre**: corrige o que achei nele e junta as duas formas de comparar numa só.

Mostre o plano em poucas linhas e espere o meu OK. Regras de sempre: CLAUDE.md, sem dependências novas, sem push. Mexa no motor ou na ponte WASM só se faltar algum dado. Nesse caso, adicione testes e me avise.

## Parte A — correções do que já existe

### 1. Os gráficos começam vazios
Ao abrir, os três espaços mostram "+ Escolher gráfico" e só aparece um painel, com metade da área sobrando. Antes, a pessoa via as referências sem precisar fazer nada.
- Comece com Poupança, Tesouro Selic e CDB 100% do CDI já escolhidos.
- Se uma dessas referências tiver as mesmas condições da simulação, pule para a próxima ou deixe o espaço livre. Use a mesma regra que as barras já usam.
- A pessoa continua podendo trocar ou esvaziar qualquer espaço.

### 2. O mesmo título aparece repetido
Dá para escolher Poupança nos espaços 1 e 2, e aí aparecem dois painéis iguais. Esse erro já foi corrigido nas barras.
- Desative no menu as opções que já foram escolhidas em outro espaço.
- Se um "Outro título…" ficar idêntico à simulação ou a outro espaço, mostre um aviso curto ("Igual à sua simulação"), sem repetir o painel.

### 3. "O que sobrou" sem valor
Em "Rendimento e inflação", embaixo de "Inflação" aparece "4,63%", mas embaixo de "O que sobrou" fica só um quadradinho dourado solto.
- Transforme os dois em legenda igual: amostra de cor antes do nome, nos dois.
- Não volte a mostrar a diferença em p.p. A frase "cresceu 5,04% de verdade" já resolve.

### 4. "Outro título…" com cara de rascunho
- **Nome:** o painel aparece como "CDB / LC / RDB · personalizado". Use um nome que descreva o título, por exemplo "CDB prefixado 12% a.a." ou "LCI 95% do CDI".
- **Campos:** use os mesmos componentes do formulário principal. "Como rende?" vira botões em vez de lista, e a taxa usa `CampoNumero` com a unidade dentro do campo.
- **Layout:** quando um espaço abre os campos extras, ele fica muito mais alto que os outros dois. Deixe os três espaços compactos e abra a edição logo abaixo da linha de espaços, ou em outra solução que mantenha tudo alinhado. Isso vale também no celular.

## Parte B — Fase 2: um comparador só

### 5. Barras e gráficos usam as mesmas escolhas
Hoje são dois sistemas: os gráficos usam as escolhas da pessoa e as barras de "Em relação à sua simulação" usam referências fixas. Para quem é leigo, isso confunde.
- As barras mostram exatamente os títulos escolhidos nos gráficos, na mesma ordem, cor e marcador.
- Remova a frase "As barras abaixo mantêm as referências automáticas".
- Espaço vazio não gera barra.

### 6. Tabela lado a lado
Abaixo das barras, crie uma tabela recolhida ("Comparar lado a lado"), com uma coluna para a simulação e uma para cada título escolhido. As linhas são:
- valor líquido no vencimento, ganho líquido e rentabilidade no prazo;
- IR, IOF e custódia (com "—" quando não se aplica) e ganho acima da inflação;
- proteção (FGC, Tesouro ou nenhuma), liquidez ou prazo mínimo, e se é isento de IR.

Regras da tabela:
- Nenhum título ganha selo de "melhor".
- Destaque só o maior valor líquido, com um marcador discreto, e não com cor de ganho.
- No celular, a tabela rola na horizontal dentro da própria caixa, com a primeira coluna fixa. A página não pode ganhar rolagem lateral.

### 7. Avisos por título
Os avisos que o motor já gera devem aparecer no painel do título correspondente, em uma linha curta, por exemplo:
- LCI/LCA com prazo menor que o mínimo;
- valor acima do limite do FGC;
- isenção de custódia do Tesouro Selic.

Os textos completos ficam no "?".

### 8. Ajuda da seção
Atualize o "?" de "Quanto cada opção rende". Explique que todas as opções usam o mesmo valor, aportes, prazo e indicadores, e que as escolhas não são salvas ao fechar o app.

## Verificação

Rode o Playwright sobre a `dist` nova:
- **Telas e temas:** 1366 × 768, 1440 × 800, 1920 × 1080 e 420 × 900, nos dois temas.
- **Cenários:** os 5 da Fase 1c e mais estes:
  - comparações padrão;
  - um espaço vazio;
  - tentativa de repetir um título;
  - "Outro título…" com LCI IPCA+;
  - "Outro título…" com entrada inválida;
  - "Outro título…" idêntico à simulação.

Confira em todos:
- barras, painéis e tabela mostram os mesmos títulos com os mesmos valores;
- não há painel repetido;
- o console está limpo e não há rolagem lateral;
- o formulário continua sem rolagem interna.

Rode também `cargo test`, `clippy`, `fmt` e os testes do WASM, mesmo que o motor não mude.

Ao terminar:
- gere o build de novo e confira o app Tauri;
- faça commit sem push;
- escreva uma nota curta em `docs/fase2.md` e atualize o `DESIGN.md`;
- salve capturas em 1440 × 800 e 420 px, com as comparações padrão e com um "Outro título…" aberto.
