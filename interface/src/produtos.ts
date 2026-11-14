export const INDICES = {
  prefixado: { nome: "Prefixado", taxa: "Taxa do título (% ao ano)", inicial: "12" },
  cdi: { nome: "% do CDI", taxa: "Porcentagem do CDI (%)", inicial: "100" },
  cdi_mais: { nome: "CDI + taxa", taxa: "Taxa além do CDI (% ao ano)", inicial: "1" },
  ipca_mais: { nome: "IPCA + taxa", taxa: "Taxa além do IPCA (% ao ano)", inicial: "6" },
  selic_mais: { nome: "Selic + taxa", taxa: "Taxa além da Selic (% ao ano)", inicial: "0" },
  poupanca: { nome: "Regra da poupança", taxa: "", inicial: "0" },
} as const;
export type Indice = keyof typeof INDICES;
const fgc = "FGC: até R$ 250 mil por CPF e instituição ou conglomerado. Teto de R$ 1 milhão em quatro anos; principal e rendimentos compartilham o limite.";
type Produto = { nome: string; indices: Indice[]; emissor: string; garantia: string; imposto: string; liquidez: string; custodia?: boolean };
export const PRODUTOS: Record<string, Produto> = {
  cdb: { nome: "CDB / LC / RDB", indices: ["prefixado", "cdi", "cdi_mais", "ipca_mais"], emissor: "Instituições financeiras", garantia: fgc, imposto: "IR regressivo e IOF antes de 30 dias.", liquidez: "Depende do contrato; pode haver liquidez diária ou somente no vencimento." },
  lci: { nome: "LCI", indices: ["prefixado", "cdi", "ipca_mais"], emissor: "Instituições financeiras — crédito imobiliário", garantia: fgc, imposto: "Isenta de IR para pessoa física.", liquidez: "Depende do contrato e do prazo mínimo legal de cada aplicação." },
  lca: { nome: "LCA", indices: ["prefixado", "cdi", "ipca_mais"], emissor: "Instituições financeiras — agronegócio", garantia: fgc, imposto: "Isenta de IR para pessoa física.", liquidez: "Depende do contrato e do prazo mínimo legal de cada aplicação." },
  tesouro_selic: { nome: "Tesouro Selic", indices: ["selic_mais"], emissor: "Tesouro Nacional", garantia: "Garantia do Tesouro Nacional; sem FGC.", imposto: "IR regressivo, IOF antes de 30 dias e custódia B3.", liquidez: "Há recompra nas condições do Tesouro. Aqui simulamos até o vencimento, sem marcação a mercado.", custodia: true },
  tesouro_pre: { nome: "Tesouro Prefixado", indices: ["prefixado"], emissor: "Tesouro Nacional", garantia: "Garantia do Tesouro Nacional; sem FGC.", imposto: "IR regressivo, IOF antes de 30 dias e custódia B3.", liquidez: "Há recompra nas condições do Tesouro. Venda antecipada pode mudar o resultado; não é simulada aqui.", custodia: true },
  tesouro_ipca: { nome: "Tesouro IPCA+", indices: ["ipca_mais"], emissor: "Tesouro Nacional", garantia: "Garantia do Tesouro Nacional; sem FGC.", imposto: "IR regressivo, IOF antes de 30 dias e custódia B3.", liquidez: "Simulação até o vencimento, sem juros semestrais nem venda antecipada.", custodia: true },
  debenture: { nome: "Debênture incentivada", indices: ["prefixado", "cdi_mais", "ipca_mais"], emissor: "Empresas", garantia: "Sem FGC. O pagamento depende da empresa emissora.", imposto: "Isenta de IR para pessoa física, nas condições da legislação.", liquidez: "Depende de encontrar comprador. A simulação mantém a aplicação até o vencimento." },
  poupanca: { nome: "Poupança", indices: ["poupanca"], emissor: "Instituições financeiras", garantia: fgc, imposto: "Isenta de IR para pessoa física.", liquidez: "Saque disponível; cada depósito só recebe rendimento nos aniversários completos." },
};
