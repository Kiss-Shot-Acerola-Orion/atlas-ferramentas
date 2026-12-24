// Indicadores do SGS/BCB: vem uma cópia embutida para uso offline (dados/indicadores.json)
// e a pessoa pode atualizar manualmente a partir do arquivo publicado no GitHub.
import pacoteEmbutido from "../../dados/indicadores.json";

export type IndicadorId = "selic" | "cdi" | "ipca" | "tr";

export interface ItemIndicador {
  valor: string;
  data: string;
  rotulo: string;
  serie: number;
  fonte: string;
  nota?: string;
}

export interface PacoteIndicadores {
  versao: 1;
  consultado_em: string;
  indicadores: Record<IndicadorId, ItemIndicador>;
}

export const URL_INDICADORES =
  "https://raw.githubusercontent.com/Kiss-Shot-Acerola-Orion/atlas-ferramentas/main/dados/indicadores.json";

const CHAVE_CACHE = "atlas-indicadores-v1";
const CHAVES: IndicadorId[] = ["selic", "cdi", "ipca", "tr"];
const FAIXAS: Record<IndicadorId, [number, number]> = {
  selic: [0, 100],
  cdi: [0, 100],
  ipca: [-20, 100],
  tr: [0, 20],
};

const MESES = [
  "janeiro",
  "fevereiro",
  "março",
  "abril",
  "maio",
  "junho",
  "julho",
  "agosto",
  "setembro",
  "outubro",
  "novembro",
  "dezembro",
];

function dataBrParaIso(texto: unknown): string | null {
  if (typeof texto !== "string") return null;
  const m = /^(\d{2})\/(\d{2})\/(\d{4})$/.exec(texto.trim());
  if (!m) return null;
  const dia = Number(m[1]);
  const mes = Number(m[2]);
  const ano = Number(m[3]);
  if (ano < 1990 || ano > 2100 || mes < 1 || mes > 12 || dia < 1 || dia > 31) return null;
  const d = new Date(Date.UTC(ano, mes - 1, dia));
  if (d.getUTCFullYear() !== ano || d.getUTCMonth() !== mes - 1 || d.getUTCDate() !== dia) return null;
  return `${m[3]}-${m[2]}-${m[1]}`;
}

export function validarPacoteIndicadores(dados: unknown): dados is PacoteIndicadores {
  if (!dados || typeof dados !== "object") return false;
  const d = dados as Record<string, unknown>;
  if (d.versao !== 1) return false;
  if (!dataBrParaIso(d.consultado_em)) return false;
  if (!d.indicadores || typeof d.indicadores !== "object") return false;
  const mapa = d.indicadores as Record<string, unknown>;
  for (const chave of CHAVES) {
    const item = mapa[chave];
    if (!item || typeof item !== "object") return false;
    const obj = item as Record<string, unknown>;
    if (!dataBrParaIso(obj.data)) return false;
    if (typeof obj.valor !== "string" || !/^-?\d+(,\d{1,6})?$/.test(obj.valor)) return false;
    const numero = Number(obj.valor.replace(",", "."));
    const [min, max] = FAIXAS[chave];
    if (!Number.isFinite(numero) || numero < min || numero > max) return false;
  }
  return true;
}

export const PACOTE_EMBUTIDO = pacoteEmbutido as PacoteIndicadores;
export const DATA_CONSULTA = PACOTE_EMBUTIDO.consultado_em;
export const INDICADORES = PACOTE_EMBUTIDO.indicadores;

/** Carrega os indicadores salvos no aparelho (se válidos e mais recentes que os embutidos) ou os embutidos. */
export function carregarIndicadoresIniciais(): PacoteIndicadores {
  try {
    const salvo = localStorage.getItem(CHAVE_CACHE);
    if (!salvo) return PACOTE_EMBUTIDO;
    const dados = JSON.parse(salvo);
    if (!validarPacoteIndicadores(dados)) return PACOTE_EMBUTIDO;
    const isoCache = dataBrParaIso(dados.consultado_em);
    const isoEmbutido = dataBrParaIso(PACOTE_EMBUTIDO.consultado_em);
    if (isoCache && isoEmbutido && isoCache >= isoEmbutido) return dados;
  } catch {
    /* sem acesso ao armazenamento local: usa a cópia embutida */
  }
  return PACOTE_EMBUTIDO;
}

/** Busca o arquivo de indicadores publicado no GitHub (somente quando a pessoa pede) e guarda cópia local. */
export async function buscarIndicadoresRemotos(url = URL_INDICADORES): Promise<PacoteIndicadores> {
  const controlador = new AbortController();
  const timer = setTimeout(() => controlador.abort(), 10000);
  let resposta: Response;
  try {
    resposta = await fetch(url, { cache: "no-store", signal: controlador.signal });
  } finally {
    clearTimeout(timer);
  }
  if (!resposta.ok) throw new Error(`HTTP ${resposta.status}`);
  const dados: unknown = await resposta.json();
  if (!validarPacoteIndicadores(dados)) throw new Error("Formato de indicadores inválido.");
  try {
    localStorage.setItem(CHAVE_CACHE, JSON.stringify(dados));
  } catch {
    /* segue usando os dados novos nesta sessão */
  }
  return dados;
}

/** Formata a data "01/10/2026" do IPCA como "outubro/2026". */
export function mesReferencia(dataBr: string): string {
  const m = /^(\d{2})\/(\d{2})\/(\d{4})$/.exec(dataBr.trim());
  if (!m) return dataBr;
  const nome = MESES[Number(m[2]) - 1];
  return nome ? `${nome}/${m[3]}` : dataBr;
}
