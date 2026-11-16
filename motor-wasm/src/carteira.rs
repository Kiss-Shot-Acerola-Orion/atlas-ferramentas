//! Transporte da Fase 1b. Os cálculos e calendários ficam no motor.
use crate::{ErroCampo, erro, unidade};
use motor::calendario::Data;
use motor::carteira::{self, Indexador, Indicadores, Pedido, Prazo, Produto};
use wasm_bindgen::prelude::*;

/// Limites das tabelas vigentes, disponibilizados para os avisos da interface.
#[wasm_bindgen]
pub fn limite_fgc() -> f64 {
    motor::tabelas::FGC_POR_CONGLOMERADO
}

#[wasm_bindgen]
pub fn limite_isencao_custodia_selic() -> f64 {
    motor::tabelas::CUSTODIA_ISENCAO_SELIC
}

#[wasm_bindgen(getter_with_clone)]
pub struct ResultadoCarteira {
    pub dias: u32,
    pub aplicado: f64,
    pub bruto: f64,
    pub rendimento: f64,
    pub iof: f64,
    pub ir: f64,
    pub ir_efetivo: f64,
    pub custodia: f64,
    pub liquido: f64,
    pub taxa_efetiva: f64,
    pub rentabilidade_periodo: f64,
    pub rentabilidade_ano: f64,
    pub rentabilidade_mes: f64,
    pub inflacao_periodo: f64,
    pub ganho_real: f64,
    pub poder_de_compra: f64,
    pub cdi_acumulado: f64,
    pub aviso: Option<String>,
    pub equivalente: Option<f64>,
    pub equivalente_cdi: bool,
    pub equivalente_indexador: String,
    pub equivalente_isento: bool,
    pub referencia_igual: Option<String>,
    pontos: Vec<carteira::Ponto>,
    comparacoes: Vec<carteira::Comparacao>,
}
#[wasm_bindgen(getter_with_clone)]
pub struct PontoCarteira {
    pub liquido: f64,
    pub poupanca: f64,
    pub tesouro_selic: f64,
    pub cdb: f64,
    pub dia: u32,
    pub aplicado: f64,
    pub bruto: f64,
    pub rendimento: f64,
}
#[wasm_bindgen(getter_with_clone)]
pub struct ComparacaoCarteira {
    pub id: String,
    pub nome: String,
    pub liquido: f64,
    pub diferenca: f64,
}

#[wasm_bindgen]
impl ResultadoCarteira {
    pub fn pontos_len(&self) -> usize {
        self.pontos.len()
    }
    pub fn ponto(&self, indice: usize) -> Option<PontoCarteira> {
        self.pontos.get(indice).map(|p| PontoCarteira {
            liquido: p.liquido,
            poupanca: p.poupanca,
            tesouro_selic: p.tesouro_selic,
            cdb: p.cdb,
            dia: p.dia,
            aplicado: p.aplicado,
            bruto: p.bruto,
            rendimento: p.rendimento,
        })
    }
    pub fn comparacoes_len(&self) -> usize {
        self.comparacoes.len()
    }
    pub fn comparacao(&self, indice: usize) -> Option<ComparacaoCarteira> {
        self.comparacoes.get(indice).map(|c| ComparacaoCarteira {
            id: match c.produto {
                Produto::Poupanca => "poupanca",
                Produto::TesouroSelic => "tesouro_selic",
                _ => "cdb",
            }
            .into(),
            nome: match c.produto {
                Produto::Poupanca => "Poupança",
                Produto::TesouroSelic => "Tesouro Selic",
                _ => "CDB · 100% do CDI",
            }
            .into(),
            liquido: c.liquido,
            diferenca: c.diferenca,
        })
    }
}

fn numero(texto: &str, campo: &str) -> Result<f64, ErroCampo> {
    motor::ler_numero(texto)
        .ok_or_else(|| erro(campo, "Digite um número válido. Use vírgula para decimais."))
}

#[allow(clippy::too_many_arguments)]
#[wasm_bindgen]
pub fn simular_produto(
    produto: &str,
    indexador: &str,
    valor: &str,
    aporte: &str,
    prazo: &str,
    unidade_prazo: &str,
    data_inicio: &str,
    data_fim: &str,
    taxa: &str,
    cdi: &str,
    ipca: &str,
    selic: &str,
    tr: &str,
    ipca_mensal: bool,
) -> Result<ResultadoCarteira, ErroCampo> {
    let produto = match produto {
        "cdb" => Produto::Cdb,
        "lci" => Produto::Lci,
        "lca" => Produto::Lca,
        "tesouro_selic" => Produto::TesouroSelic,
        "tesouro_pre" => Produto::TesouroPrefixado,
        "tesouro_ipca" => Produto::TesouroIpca,
        "debenture" => Produto::Debenture,
        "poupanca" => Produto::Poupanca,
        _ => return Err(erro("geral", "Produto desconhecido.")),
    };
    let indexador = match indexador {
        "prefixado" => Indexador::Prefixado,
        "cdi" => Indexador::Cdi,
        "cdi_mais" => Indexador::CdiMais,
        "ipca_mais" => Indexador::IpcaMais,
        "selic_mais" => Indexador::SelicMais,
        "poupanca" => Indexador::Poupanca,
        _ => return Err(erro("geral", "Indexador desconhecido.")),
    };
    let prazo = if unidade_prazo == "datas" {
        Prazo::Datas {
            inicio: Data::ler(data_inicio)
                .ok_or_else(|| erro("data_inicio", "Informe uma data de aplicação válida."))?,
            fim: Data::ler(data_fim)
                .ok_or_else(|| erro("data_fim", "Informe uma data de vencimento válida."))?,
        }
    } else {
        Prazo::Numerico {
            numero: numero(prazo, "prazo")?,
            unidade: unidade(unidade_prazo)?,
        }
    };
    let pedido = Pedido {
        produto,
        indexador,
        prazo,
        valor: numero(valor, "valor")?,
        aporte: if aporte.trim().is_empty() {
            0.0
        } else {
            numero(aporte, "aporte")?
        },
        taxa: if produto == Produto::Poupanca {
            0.0
        } else {
            numero(taxa, "taxa")?
        },
        indicadores: Indicadores {
            cdi: numero(cdi, "cdi")?,
            ipca: numero(ipca, "ipca")?,
            selic: numero(selic, "selic")?,
            tr: numero(tr, "tr")?,
        },
        ipca_mensal,
    };
    let r = carteira::simular(&pedido)?;
    let s = r.resumo;
    Ok(ResultadoCarteira {
        dias: s.dias,
        aplicado: s.aplicado,
        bruto: s.bruto,
        rendimento: s.rendimento,
        iof: s.iof,
        ir: s.ir,
        ir_efetivo: s.ir_efetivo,
        custodia: s.custodia,
        liquido: s.liquido,
        taxa_efetiva: s.taxa_efetiva,
        rentabilidade_periodo: s.rentabilidade_periodo,
        rentabilidade_ano: s.rentabilidade_ano,
        rentabilidade_mes: s.rentabilidade_mes,
        inflacao_periodo: s.inflacao_periodo,
        ganho_real: s.ganho_real,
        poder_de_compra: s.poder_de_compra,
        cdi_acumulado: s.cdi_acumulado,
        aviso: r.aviso,
        equivalente: r.equivalente,
        equivalente_cdi: r.equivalente_cdi,
        equivalente_indexador: match r.equivalente_indexador {
            Indexador::Prefixado => "prefixado",
            Indexador::CdiMais => "cdi_mais",
            Indexador::IpcaMais => "ipca_mais",
            _ => "cdi",
        }
        .into(),
        equivalente_isento: r.equivalente_isento,
        referencia_igual: match pedido.produto {
            Produto::Poupanca => Some("poupanca".into()),
            Produto::TesouroSelic if pedido.taxa == 0.0 => Some("tesouro_selic".into()),
            Produto::Cdb if pedido.indexador == Indexador::Cdi && pedido.taxa == 100.0 => {
                Some("cdb".into())
            }
            _ => None,
        },
        pontos: r.pontos,
        comparacoes: r.comparacoes,
    })
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn caso_l_e_dados_da_serie_chegam_a_interface() {
        let r = simular_produto(
            "cdb",
            "prefixado",
            "1000",
            "100",
            "12",
            "meses",
            "",
            "",
            "12",
            "13,65",
            "4,5",
            "15",
            "0",
            true,
        )
        .unwrap();
        assert!((r.liquido - 2250.35).abs() < 0.01);
        assert_eq!(r.pontos_len(), 13);
        assert_eq!(r.comparacoes_len(), 3);
        assert_eq!(r.ponto(12).unwrap().bruto, r.bruto);
        assert!(r.ponto(13).is_none());
    }
    #[test]
    fn campos_vazios_produto_incompativel_e_datas_invalidas() {
        let r = simular_produto(
            "poupanca", "poupanca", "10000", "", "12", "meses", "", "", "", "13,65", "4,5", "15",
            "0", true,
        )
        .unwrap();
        assert!((r.liquido - 10616.78).abs() < 0.01);
        assert!(
            simular_produto(
                "lci", "cdi_mais", "1000", "", "12", "meses", "", "", "1", "13,65", "4,5", "15",
                "0", true
            )
            .is_err()
        );
        let e = simular_produto(
            "cdb",
            "prefixado",
            "1000",
            "",
            "",
            "datas",
            "2026-02-30",
            "2027-01-01",
            "12",
            "13,65",
            "4,5",
            "15",
            "0",
            true,
        )
        .err()
        .unwrap();
        assert_eq!(e.campo, "data_inicio");
    }
}
