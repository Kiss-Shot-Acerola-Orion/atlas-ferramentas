const moeda = new Intl.NumberFormat("pt-BR", { style: "currency", currency: "BRL" });
const numero = new Intl.NumberFormat("pt-BR", { maximumFractionDigits: 2, minimumFractionDigits: 2 });
export const reais = (valor: number) => moeda.format(Math.abs(valor) < 0.005 ? 0 : valor);
export const percentual = (fracao: number) => `${numero.format(Math.abs(fracao) < 0.00005 ? 0 : fracao * 100)}%`;
export const taxa = (valor: number) => `${numero.format(valor)}%`;
export const compacto = (valor: number) => new Intl.NumberFormat("pt-BR", { notation: "compact", maximumFractionDigits: 1 }).format(valor);
