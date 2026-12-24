# Atlas Ferramentas — ajustes da Fase 2 e Fase 3 (instalador do Windows)

Revisei a Fase 2 na `interface/dist` de 15/11, 19:45, em 1366 × 768, 1440 × 800 e 420 px, nos dois temas.

**O que está certo:**
- Os testes passam: `cargo test` com 63 + 6, e `clippy` e `fmt` limpos.
- Os espaços já começam preenchidos e não dá para repetir um título.
- Aparece o aviso "Igual à sua simulação".
- A edição fica alinhada abaixo dos espaços.
- Barras, gráficos e tabela usam as mesmas escolhas.
- O console está limpo e não há rolagem lateral.

**Atenção:** a Fase 2 ainda não tem commit. O último é "Permite escolher comparações nos gráficos".

Mostre o plano em poucas linhas e espere o meu OK. Regras de sempre: CLAUDE.md, sem dependências novas sem perguntar, sem push.

## Parte A — ajustes da Fase 2 (só interface)

1. **Centavos quebrando em "Ver detalhes".** Os valores aparecem em duas linhas: "R$ 10.000, 0" e um "0" embaixo. O mesmo acontece em "17, 5 / 0 %" e "0, 7 / 9 %". A coluna de centavos tem `2ch` e o `dd` tem `overflow-wrap:anywhere`.
   - Garanta que número, vírgula, centavos e unidade nunca quebrem (`white-space:nowrap` e largura suficiente).
   - Mantenha a vírgula alinhada.
   - Confira em 1440 px e 420 px.
2. **Tabela lado a lado presa em meia largura.** No computador, ela fica dentro do cartão "Em relação à sua simulação". Por isso:
   - mesmo em 1440 px, só cabem 2,5 colunas e é preciso rolar para o lado;
   - o cartão "Rendimento e inflação", ao lado, fica com um grande espaço vazio.

   Leve "Comparar lado a lado" para a largura inteira, logo abaixo dos dois cartões. A rolagem interna só deve existir no celular.
3. **Aviso desalinhando os painéis.** No Tesouro Selic, "Isenção de custódia no Tesouro Selic" empurra o valor para baixo, e os quatro painéis deixam de ficar alinhados.
   - Coloque o aviso numa linha fixa abaixo do gráfico, ou reserve o mesmo espaço em todos os painéis. Vale também no celular.
   - Mude o texto, porque a tabela cobra R$ 1,35 de custódia nesse mesmo caso. Algo como "Custódia só sobre o que passar de R$ 10 mil", com o detalhe no "?".
4. **"Igual à sua simulação" em vermelho.** Vermelho quer dizer "a menos". Use a cor neutra (`--muted`).
5. **Eixo com marcas quebradas.** Com um ganho negativo (por exemplo, um título prefixado de −5%), o eixo mostra "1,8 mil / 450 / −900". Use marcas redondas que incluam o zero.

## Parte B — Fase 3: instalador do Windows

**Objetivo:** gerar um instalador `.exe` que eu possa mandar para algumas pessoas. Elas instalam com dois cliques, sem Node, Rust ou internet. O instalador não vai para download no site.

1. **Empacotamento.** Ative o `bundle` no `tauri.conf.json`:
   - instalador NSIS (`.exe`), instalação só para o usuário, sem pedir administrador;
   - atalho no Menu Iniciar e desinstalador funcionando;
   - textos do instalador em português.

   Se precisar baixar algo novo (por exemplo, o próprio NSIS na primeira vez), avise antes.
2. **Identidade.** Confira se os ícones em `app/src-tauri/icons` são o "A" do Atlas (do `referencias/favicon.svg`) em todos os tamanhos, e regenere se for preciso. O nome é "Atlas Ferramentas", versão 0.1.0, editor "Atlas".
3. **Janela.**
   - Tamanho inicial de 1280 × 800, centralizada. Se a tela for menor, abre maximizada ou no tamanho que couber.
   - Mantenha o tamanho mínimo atual.
   - Sem menu de ferramentas de desenvolvedor na versão final.
4. **Funciona offline.** O WASM, as fontes e os indicadores vão dentro do app. Nada é buscado na internet. Mantenha a CSP atual.
5. **"Sobre" e aviso.** No rodapé, mostre a versão do app e a data dos indicadores, a mesma que o app já usa. Repita o aviso de simulação educativa, sem recomendação de investimento.
6. **Aviso do Windows.** O app não terá assinatura digital (certificado pago). Escreva em `docs/instalar.md`, em linguagem simples:
   - que o SmartScreen vai mostrar "O Windows protegeu o computador";
   - como seguir em "Mais informações → Executar assim mesmo";
   - como desinstalar.

   Esse texto é para eu mandar junto com o instalador.
7. **Gerar de novo depois.**
   - Crie um único comando documentado no README (por exemplo, `npm --prefix app run instalador`). Ele gera a interface, o WASM e o instalador, e diz em que pasta o `.exe` ficou.
   - Explique o comando em uma linha, porque sou eu que vou rodar.
8. **GitHub Actions (opcional — pergunte antes).** Um workflow manual (`workflow_dispatch`) em `windows-latest` que gera o instalador e o anexa como artefato. Ele não roda em todo push.
   - Se for simples, deixe preparado um segundo job em `macos-latest` para o `.dmg` da futura versão Mac.
   - Esse job fica desligado ou é só manual.

## Verificação

- **Parte A:** Playwright em 1366 × 768, 1440 × 800, 1920 × 1080 e 420 × 900, nos dois temas.
  - Confira os centavos em uma linha, a tabela na largura toda no computador e os painéis alinhados com e sem aviso.
  - Console limpo e sem rolagem lateral.
- **Parte B:**
  - Instale o `.exe` gerado nesta máquina e abra pelo Menu Iniciar.
  - Faça uma simulação com a internet desligada.
  - Desinstale e confirme que o atalho sumiu.
  - Informe o tamanho final do instalador.
- **Testes:** rode `cargo test`, `clippy`, `fmt` e os testes do WASM.

Ao terminar:
- Faça dois commits sem push: um para "Fase 2 + ajustes" e outro para "Fase 3".
- Escreva uma nota curta em `docs/fase3.md`.
- Diga onde está o `.exe` para eu testar em outro computador.
