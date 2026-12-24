// Funções puras para buscar, filtrar e validar os indicadores do SGS/BCB.
// Sem dependências externas: usa apenas Node padrão.

export const SERIES_BCB = {
  selic: {
    serie: 432,
    rotulo: "Selic esperada (% ao ano)",
    min: 0,
    max: 100,
    casasMinimas: 2,
    casasMaximas: 2,
    janelaDias: 30,
  },
  cdi: {
    serie: 4389,
    rotulo: "CDI esperado (% ao ano)",
    min: 0,
    max: 100,
    casasMinimas: 2,
    casasMaximas: 2,
  },
  ipca: {
    serie: 13522,
    rotulo: "IPCA esperado (% ao ano)",
    min: -20,
    max: 100,
    casasMinimas: 2,
    casasMaximas: 2,
    nota: "IPCA acumulado em 12 meses; a data identifica o mês da série, não o dia de divulgação.",
  },
  tr: {
    serie: 226,
    rotulo: "TR esperada (% ao mês)",
    min: 0,
    max: 20,
    casasMinimas: 4,
    casasMaximas: 4,
    nota: "TR mensal do período iniciado nesta data; suposta constante para a simulação.",
  },
};

export const CHAVES_INDICADORES = Object.keys(SERIES_BCB);

/** Converte "DD/MM/AAAA" em chave ordenável "AAAA-MM-DD" ou null se a data for inválida. */
export function dataBrParaIso(texto) {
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

/** Formata um Date como "DD/MM/AAAA" no fuso de Brasília. */
export function formatarDataBr(data = new Date()) {
  const partes = new Intl.DateTimeFormat("pt-BR", {
    timeZone: "America/Sao_Paulo",
    day: "2-digit",
    month: "2-digit",
    year: "numeric",
  }).formatToParts(data);
  const dia = partes.find((p) => p.type === "day")?.value;
  const mes = partes.find((p) => p.type === "month")?.value;
  const ano = partes.find((p) => p.type === "year")?.value;
  return `${dia}/${mes}/${ano}`;
}

/** Subtrai dias de uma data "DD/MM/AAAA" e devolve outra "DD/MM/AAAA". */
export function subtrairDiasBr(dataBr, dias) {
  const iso = dataBrParaIso(dataBr);
  if (!iso) throw new Error(`Data inválida: ${dataBr}`);
  const [ano, mes, dia] = iso.split("-").map(Number);
  const d = new Date(Date.UTC(ano, mes - 1, dia - dias));
  const dd = String(d.getUTCDate()).padStart(2, "0");
  const mm = String(d.getUTCMonth() + 1).padStart(2, "0");
  const aaaa = String(d.getUTCFullYear());
  return `${dd}/${mm}/${aaaa}`;
}

/** Monta a URL oficial da API SGS/BCB para uma série. */
export function urlSerieBcb(chave, hojeBr) {
  const cfg = SERIES_BCB[chave];
  if (!cfg) throw new Error(`Indicador desconhecido: ${chave}`);
  if (cfg.janelaDias) {
    const inicio = subtrairDiasBr(hojeBr, cfg.janelaDias);
    return `https://api.bcb.gov.br/dados/serie/bcdata.sgs.${cfg.serie}/dados?formato=json&dataInicial=${inicio}&dataFinal=${hojeBr}`;
  }
  return `https://api.bcb.gov.br/dados/serie/bcdata.sgs.${cfg.serie}/dados/ultimos/5?formato=json`;
}

/** Converte número recebido da API do BCB (com ponto) para texto brasileiro (com vírgula). */
export function formatarValorBr(numero, casasMinimas, casasMaximas) {
  if (!Number.isFinite(numero)) throw new Error("Valor não finito.");
  const fixo = numero.toFixed(casasMaximas);
  let [inteira, decimal = ""] = fixo.split(".");
  while (decimal.length > casasMinimas && decimal.endsWith("0")) {
    decimal = decimal.slice(0, -1);
  }
  if (inteira === "-0" && /^0*$/.test(decimal)) inteira = "0";
  return decimal ? `${inteira},${decimal}` : inteira;
}

/** Lê uma lista de registros da API SGS/BCB, descarta datas futuras e devolve o mais recente válido. */
export function escolherRegistroRecente(chave, registros, hojeBr) {
  const cfg = SERIES_BCB[chave];
  if (!cfg) throw new Error(`Indicador desconhecido: ${chave}`);
  const hojeIso = dataBrParaIso(hojeBr);
  if (!hojeIso) throw new Error(`Data de consulta inválida: ${hojeBr}`);
  if (!Array.isArray(registros) || registros.length === 0) {
    throw new Error(`Resposta vazia do BCB para ${chave} (série ${cfg.serie}).`);
  }

  let melhor = null;
  for (const item of registros) {
    if (!item || typeof item !== "object") continue;
    const iso = dataBrParaIso(item.data);
    if (!iso || iso > hojeIso) continue;
    const numero = Number(String(item.valor ?? "").trim().replace(",", "."));
    if (!Number.isFinite(numero) || numero < cfg.min || numero > cfg.max) continue;
    if (!melhor || iso >= melhor.iso) {
      melhor = {
        iso,
        data: item.data.trim(),
        valor: formatarValorBr(numero, cfg.casasMinimas, cfg.casasMaximas),
      };
    }
  }

  if (!melhor) {
    throw new Error(`Nenhum registro válido até ${hojeBr} para ${chave} (série ${cfg.serie}).`);
  }
  return { data: melhor.data, valor: melhor.valor };
}

/** Valida a estrutura completa de um arquivo indicadores.json. */
export function validarPacoteIndicadores(dados) {
  if (!dados || typeof dados !== "object") return false;
  if (dados.versao !== 1) return false;
  if (!dataBrParaIso(dados.consultado_em)) return false;
  if (!dados.indicadores || typeof dados.indicadores !== "object") return false;

  for (const chave of CHAVES_INDICADORES) {
    const cfg = SERIES_BCB[chave];
    const item = dados.indicadores[chave];
    if (!item || typeof item !== "object") return false;
    if (!dataBrParaIso(item.data)) return false;
    if (typeof item.valor !== "string" || !/^-?\d+(,\d{1,6})?$/.test(item.valor)) return false;
    const numero = Number(item.valor.replace(",", "."));
    if (!Number.isFinite(numero) || numero < cfg.min || numero > cfg.max) return false;
  }
  return true;
}

/** Compara se os valores e datas dos 4 indicadores são idênticos aos do pacote anterior. */
export function indicadoresIguais(anterior, novo) {
  if (!validarPacoteIndicadores(anterior) || !validarPacoteIndicadores(novo)) return false;
  return CHAVES_INDICADORES.every(
    (chave) =>
      anterior.indicadores[chave].valor === novo.indicadores[chave].valor &&
      anterior.indicadores[chave].data === novo.indicadores[chave].data,
  );
}

/** Consulta as 4 séries do BCB e devolve o pacote completo validado. */
export async function coletarIndicadoresBcb({ fetchFn = fetch, hojeBr = formatarDataBr(), timeoutMs = 15000 } = {}) {
  const indicadores = {};
  for (const chave of CHAVES_INDICADORES) {
    const cfg = SERIES_BCB[chave];
    const url = urlSerieBcb(chave, hojeBr);
    const controlador = new AbortController();
    const timer = setTimeout(() => controlador.abort(), timeoutMs);
    let resposta;
    try {
      resposta = await fetchFn(url, {
        signal: controlador.signal,
        headers: { Accept: "application/json", "User-Agent": "Atlas-Ferramentas/0.1" },
      });
    } catch (erro) {
      throw new Error(`Falha ao consultar ${chave} no BCB: ${erro instanceof Error ? erro.message : String(erro)}`);
    } finally {
      clearTimeout(timer);
    }
    if (!resposta.ok) {
      throw new Error(`BCB respondeu HTTP ${resposta.status} para ${chave} (série ${cfg.serie}).`);
    }
    const registros = await resposta.json();
    const escolhido = escolherRegistroRecente(chave, registros, hojeBr);
    indicadores[chave] = {
      valor: escolhido.valor,
      data: escolhido.data,
      rotulo: cfg.rotulo,
      serie: cfg.serie,
      fonte: url,
      ...(cfg.nota ? { nota: cfg.nota } : {}),
    };
  }

  const pacote = { versao: 1, consultado_em: hojeBr, indicadores };
  if (!validarPacoteIndicadores(pacote)) {
    throw new Error("Pacote gerado falhou na validação interna.");
  }
  return pacote;
}
