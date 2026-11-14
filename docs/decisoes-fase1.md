# Fase 1 — decisões para rever

Escolhas feitas na calculadora de renda fixa que o Lima pode querer mudar depois. Cada uma vale até alguém decidir o contrário.

| Ponto | Como ficou | Alternativa |
|---|---|---|
| Prazo mínimo de LCI/LCA com IPCA | A caixa "isento" não diz se é LCI ou LCA. Sem IPCA, avisa abaixo de 6 meses (183 dias). Com IPCA + taxa, avisa abaixo de 36 meses e explica os prazos distintos (LCA 12 meses, LCI com atualização mensal 36 meses), pedindo para conferir o título. O aviso não impede a simulação. | Perguntar "LCI ou LCA" e a periodicidade de atualização quando a caixa estiver marcada. |
| Leitura dos números | A vírgula é sempre decimal. Sem vírgula, ponto seguido de grupos de 3 dígitos é milhar ("10.000" = dez mil); nos outros casos o ponto é decimal ("12.5" = 12,5). | Aceitar só vírgula como decimal. |
| Percentual do CDI | Precisa ser maior que 0. | Valer só a regra geral (maior que −100%). |
| Prazo máximo | 100 anos (36.500 dias), para os números não estourarem. | Outro limite. |
| Imposto em título que perde valor | Taxa negativa: IOF e IR são zero (imposto só incide sobre ganho). | — |
| LCI/LCA e IOF | "Isento" = sem IR e sem IOF. O Decreto 6.306/2007 zera o IOF da LCA por escrito; a LCI não é citada, mas nenhuma das duas pode ser resgatada antes de 6 meses, então na prática não há IOF. | — |
| Tela | Ordem do resultado: valor líquido em destaque; taxa, bruto, rendimento, IOF, IR; rentabilidade, inflação, ganho real, dinheiro de hoje. Abre com o caso A preenchido. | Outra ordem, outros rótulos ou outro exemplo inicial. |
| Fontes das tabelas | Ficam só no código (`motor/src/tabelas.rs`), não aparecem na tela. Só a versão atual de cada tabela, com a data de início. | Mostrar as fontes e as datas de vigência na tela. |

## Fontes oficiais (conferidas em 14/11/2026)

- **IR regressivo:** Lei nº 11.033/2004, art. 1º, em vigor desde 01/01/2005 (planalto.gov.br). A página "Tributação de 2026" da Receita Federal mostra a mesma tabela. A MP nº 1.303/2025, que mudaria as alíquotas, perdeu a vigência.
- **IOF regressivo:** Decreto nº 6.306/2007, art. 32 e Anexo, em vigor desde 17/12/2007 (planalto.gov.br).
- **Prazo mínimo de LCI/LCA:** Resolução CMN nº 5.215, de 22/05/2025, que alterou a Resolução nº 4.410/2015, art. 4º (LCI), e a Resolução CMN nº 5.006/2022, art. 2º (LCA). Textos vigentes no site do Banco Central (bcb.gov.br).
