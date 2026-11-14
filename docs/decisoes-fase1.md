# Fase 1 — decisões para rever

Escolhas feitas na calculadora de renda fixa que o Lima pode querer mudar depois. Cada uma vale até alguém decidir o contrário.

| Ponto | Como ficou | Alternativa |
|---|---|---|
| Prazo mínimo de LCI/LCA com IPCA | Resolvido na Fase 1b: produto separado e periodicidade de atualização para LCI IPCA. O aviso usa a regra do produto e confere cada parcela. Por datas, usa meses de calendário; no modo numérico, meses aproximados. | — |
| Leitura dos números | A vírgula é sempre decimal. Sem vírgula, ponto seguido de grupos de 3 dígitos é milhar ("10.000" = dez mil); nos outros casos o ponto é decimal ("12.5" = 12,5). | Aceitar só vírgula como decimal. |
| Percentual do CDI | Precisa ser maior que 0. | Valer só a regra geral (maior que −100%). |
| Prazo máximo | 100 anos (36.500 dias), para os números não estourarem. | Outro limite. |
| Imposto em título que perde valor | Taxa negativa: IOF e IR são zero (imposto só incide sobre ganho). | — |
| LCI/LCA e IOF | "Isento" = sem IR e sem IOF. O Decreto 6.306/2007 zera o IOF da LCA por escrito; a LCI não é citada, mas nenhuma das duas pode ser resgatada antes de 6 meses, então na prática não há IOF. | — |
| Tela | Atualizada na Fase 1b, com prévia aprovada: líquido, barra de destino, evolução, comparação em barras, ganho real e equivalência. Detalhes e tabelas recolhidos. Taxa preservada por indexador. | Novos ajustes mediante prévia visual. |
| Fontes das tabelas | Vigências no motor; fontes e limites em `docs/fase1b.md`, referências datadas em `interface/src/indicadores.ts`, links em “Saiba mais”. Só a versão atual de cada regra. | Reconstrução de regras históricas em fase futura. |

## Fase 1b — decisões de implementação

- Produtos definem isenção e indexadores; saiu a caixa genérica “isento”. LCI, LCA, debênture e poupança seguem a isenção pedida para pessoa física.
- Custódia estimada em dias corridos, sem dedução da base do IR; isenção só considera a carteira simulada. Calendário de liquidação, PU e dias úteis reais continuam fora desta fase.
- Aportes têm impostos separados. Taxas líquidas equivalentes respeitam o tempo de cada depósito; o ganho real corrige cada depósito desde sua própria data.
- O dono autorizou os resultados recalculados de L e M. A divergência original e o prazo de 182 dias do aporte do mês 6 estão registrados em `docs/fase1b.md`.
- Os indicadores são uma fotografia do BCB até 14/11/2026. Dados futuros retornados pela série 432 foram descartados. Nada é atualizado pela internet dentro do app.
- Poupança respeita aniversários; a mensalização segue a Circular 3.595/2012, inclusive o arredondamento da taxa adicional.
- Fontes completas, convenções e roteiro de conferência: `docs/fase1b.md`.

## Fontes oficiais (conferidas em 14/11/2026)

- **IR regressivo:** Lei nº 11.033/2004, art. 1º, em vigor desde 01/01/2005 (planalto.gov.br). A página "Tributação de 2026" da Receita Federal mostra a mesma tabela. A MP nº 1.303/2025, que mudaria as alíquotas, perdeu a vigência.
- **IOF regressivo:** Decreto nº 6.306/2007, art. 32 e Anexo, em vigor desde 17/12/2007 (planalto.gov.br).
- **Prazo mínimo de LCI/LCA:** Resolução CMN nº 5.215, de 22/05/2025, que alterou a Resolução nº 4.410/2015, art. 4º (LCI), e a Resolução CMN nº 5.006/2022, art. 2º (LCA). Textos vigentes no site do Banco Central (bcb.gov.br).
