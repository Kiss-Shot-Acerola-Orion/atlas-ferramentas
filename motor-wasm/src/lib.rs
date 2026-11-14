//! Camada fina entre o motor e a interface. Aqui NÃO há conta nenhuma:
//! cada função só converte os tipos e repassa a chamada ao `motor`.

use motor::{Campo, Formulario, Tipo, Unidade};
use wasm_bindgen::prelude::*;
mod carteira;
pub use carteira::*;

/// Resultado da simulação, com os mesmos campos de `motor::Resultado`.
#[wasm_bindgen(getter_with_clone)]
pub struct Resultado {
    pub dias: u32,
    pub taxa_efetiva: f64,
    pub bruto: f64,
    pub rendimento: f64,
    pub percentual_iof: f64,
    pub iof: f64,
    pub aliquota_ir: f64,
    pub ir: f64,
    pub liquido: f64,
    pub rentabilidade_periodo: f64,
    pub rentabilidade_ano: f64,
    pub inflacao_periodo: f64,
    pub ganho_real: f64,
    pub poder_de_compra: f64,
    pub aviso: Option<String>,
}

/// Erro de entrada. `campo`: "valor", "prazo", "taxa", "cdi", "ipca" ou "geral".
#[wasm_bindgen(getter_with_clone)]
#[derive(Debug)]
pub struct ErroCampo {
    pub campo: String,
    pub mensagem: String,
}

fn erro(campo: &str, mensagem: &str) -> ErroCampo {
    ErroCampo {
        campo: campo.into(),
        mensagem: mensagem.into(),
    }
}

impl From<motor::Erro> for ErroCampo {
    fn from(e: motor::Erro) -> Self {
        let campo = match e.campo {
            Campo::Aporte => "aporte",
            Campo::Selic => "selic",
            Campo::Tr => "tr",
            Campo::DataInicio => "data_inicio",
            Campo::DataFim => "data_fim",
            Campo::Valor => "valor",
            Campo::Prazo => "prazo",
            Campo::Taxa => "taxa",
            Campo::Cdi => "cdi",
            Campo::Ipca => "ipca",
            Campo::Geral => "geral",
        };
        erro(campo, e.mensagem)
    }
}

fn unidade(texto: &str) -> Result<Unidade, ErroCampo> {
    match texto {
        "dias" => Ok(Unidade::Dias),
        "meses" => Ok(Unidade::Meses),
        "anos" => Ok(Unidade::Anos),
        _ => Err(erro("prazo", "Unidade de prazo desconhecida.")),
    }
}

/// Simula um título a partir do texto dos campos da tela.
/// `unidade`: "dias", "meses" ou "anos". `tipo`: "prefixado", "cdi", "cdi_mais" ou "ipca_mais".
/// Em caso de entrada inválida, lança um `ErroCampo`.
#[allow(clippy::too_many_arguments)]
#[wasm_bindgen]
pub fn simular(
    valor: &str,
    prazo: &str,
    unidade_prazo: &str,
    tipo: &str,
    taxa: &str,
    cdi: &str,
    ipca: &str,
    isento: bool,
) -> Result<Resultado, ErroCampo> {
    let tipo = match tipo {
        "prefixado" => Tipo::Prefixado,
        "cdi" => Tipo::PercentualCdi,
        "cdi_mais" => Tipo::CdiMais,
        "ipca_mais" => Tipo::IpcaMais,
        _ => return Err(erro("geral", "Tipo de título desconhecido.")),
    };
    let formulario = Formulario {
        valor,
        prazo,
        unidade: unidade(unidade_prazo)?,
        tipo,
        taxa,
        cdi,
        ipca,
        isento,
    };
    let r = motor::simular(&motor::ler_formulario(&formulario)?)?;
    Ok(Resultado {
        dias: r.dias,
        taxa_efetiva: r.taxa_efetiva,
        bruto: r.bruto,
        rendimento: r.rendimento,
        percentual_iof: r.percentual_iof,
        iof: r.iof,
        aliquota_ir: r.aliquota_ir,
        ir: r.ir,
        liquido: r.liquido,
        rentabilidade_periodo: r.rentabilidade_periodo,
        rentabilidade_ano: r.rentabilidade_ano,
        inflacao_periodo: r.inflacao_periodo,
        ganho_real: r.ganho_real,
        poder_de_compra: r.poder_de_compra,
        aviso: r.aviso,
    })
}

/// Dias corridos do prazo digitado (para mostrar "equivale a N dias"), ou nada se o prazo for inválido.
#[wasm_bindgen]
pub fn prazo_em_dias(prazo: &str, unidade_prazo: &str) -> Option<u32> {
    motor::ler_prazo(prazo, unidade(unidade_prazo).ok()?).ok()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn repassa_o_caso_a_da_tela_ao_motor() {
        let r = simular(
            "10.000,00",
            "1",
            "anos",
            "prefixado",
            "12",
            "",
            "4,5",
            false,
        )
        .unwrap();
        assert_eq!(r.dias, 365);
        assert!((r.liquido - 10_990.0).abs() < 0.01);
    }

    #[test]
    fn cada_tipo_de_titulo_chega_ao_motor() {
        // Caso F (LCI 90% do CDI) e caso D (CDI + 2%) da tabela de referência.
        let f = simular("10000", "365", "dias", "cdi", "90", "13,65", "4,5", true).unwrap();
        assert!((f.liquido - 11_220.54).abs() < 0.01);
        let d = simular(
            "8000", "721", "dias", "cdi_mais", "2", "13,65", "4,5", false,
        )
        .unwrap();
        assert!((d.liquido - 10_304.70).abs() < 0.01);
        let e = simular("15000", "3", "anos", "ipca_mais", "6", "", "4,5", false).unwrap();
        assert!((e.liquido - 19_579.13).abs() < 0.01);
    }

    #[test]
    fn erro_do_motor_diz_o_campo() {
        let e = simular("0", "1", "anos", "prefixado", "12", "", "4,5", false)
            .err()
            .unwrap();
        assert_eq!(e.campo, "valor");
        let e = simular("100", "", "meses", "prefixado", "12", "", "4,5", false)
            .err()
            .unwrap();
        assert_eq!(e.campo, "prazo");
    }

    #[test]
    fn prazo_em_dias_converte_meses() {
        assert_eq!(prazo_em_dias("6", "meses"), Some(183));
        assert_eq!(prazo_em_dias("0", "dias"), None);
        assert_eq!(prazo_em_dias("1", "semanas"), None);
    }
}
