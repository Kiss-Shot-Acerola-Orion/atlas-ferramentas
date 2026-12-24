# Fase 5 — dados automáticos

Selic (série 432), CDI (4389), IPCA acumulado em 12 meses (13522) e TR (226) deixaram de ficar escritos à mão no código e passaram a viver em `dados/indicadores.json`.

## Como a atualização funciona

- **Robô diário no GitHub (`.github/workflows/atualizar-indicadores.yml`):** roda de segunda a sexta às 09h30 (horário de Brasília) e também pode ser disparado manualmente na aba Actions. Ele executa `scripts/atualizar-indicadores.mjs`, valida o resultado com os testes automáticos e só cria commit em `dados/indicadores.json` quando algum valor ou data de referência muda.
- **Proteção contra falhas (`scripts/lib/indicadores-bcb.mjs`):** datas futuras da série 432 (Selic) são descartadas, valores fora de faixas razoáveis são recusados e qualquer falha de rede ou HTTP mantém o arquivo anterior intacto.
- **No aplicativo instalado e na web (`interface/src/indicadores.ts` e `App.svelte`):**
  - O aplicativo continua abrindo 100% offline com a cópia de `dados/indicadores.json` embutida na compilação (ou com a última cópia salva no aparelho, a que for mais recente).
  - **Atualização manual:** o aplicativo nunca acessa a internet sozinho. Só consulta o arquivo publicado no GitHub (`raw.githubusercontent.com/.../dados/indicadores.json`) quando a pessoa clica em **Atualizar indicadores** no rodapé.
  - Se a atualização der certo, o resultado é validado, salvo localmente para os próximos usos offline e aplicado apenas aos campos que a pessoa ainda não editou. O mês do IPCA no rodapé passa a acompanhar a data do indicador.
  - A política de segurança do Tauri (`app/src-tauri/tauri.conf.json`) libera `connect-src` apenas para `https://raw.githubusercontent.com`, mantendo todo o restante bloqueado.

## O que ficou para depois

- Taxas de títulos individuais do Tesouro Direto ficaram para a **Fase 6** (junto com particularidades do Tesouro e marcação a mercado).
- A versão web da calculadora embutida no site (`Atlas-Edu/public/ferramentas/renda-fixa/`) receberá esse botão na próxima vez em que o pacote da interface for regerado para o site.
