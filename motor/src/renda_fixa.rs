//! Simulação de um título de renda fixa: rendimento, IOF, IR, valor líquido e ganho real.
//!
//! Convenção simplificada da Fase 1: prazo em dias corridos, ano de 365 dias e
//! 252 dias úteis por ano distribuídos igualmente (dias úteis reais ficam para a Fase 6).
//! Tudo é calculado com precisão total; o arredondamento para centavos é só na tela.

use crate::tabelas;

const DIAS_NO_ANO: f64 = 365.0;
const DIAS_UTEIS_NO_ANO: f64 = 252.0;
/// Limite de prazo, para os números não estourarem: 100 anos.
pub const PRAZO_MAXIMO_DIAS: u32 = 100 * 365;

pub const MSG_PRAZO_CURTO: &str = "O prazo precisa ser de pelo menos 1 dia.";
pub const MSG_PRAZO_LONGO: &str = "O prazo pode ser de no máximo 100 anos.";

/// Como o título rende.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tipo {
    /// Taxa fixa ao ano, combinada na compra.
    Prefixado,
    /// Uma porcentagem do CDI (ex.: 110% do CDI).
    PercentualCdi,
    /// CDI mais uma taxa fixa ao ano.
    CdiMais,
    /// Inflação (IPCA) mais uma taxa fixa ao ano.
    IpcaMais,
}

impl Tipo {
    pub fn usa_cdi(self) -> bool {
        matches!(self, Tipo::PercentualCdi | Tipo::CdiMais)
    }
}

/// Unidade em que a pessoa digita o prazo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unidade {
    Dias,
    Meses,
    Anos,
}

/// Dias corridos de um prazo: meses viram `meses × 365 / 12` e anos `anos × 365`, arredondados.
pub fn prazo_em_dias(numero: f64, unidade: Unidade) -> f64 {
    let dias = match unidade {
        Unidade::Dias => numero,
        Unidade::Meses => numero * DIAS_NO_ANO / 12.0,
        Unidade::Anos => numero * DIAS_NO_ANO,
    };
    dias.round()
}

/// O que a pessoa informa. Taxas em porcentagem, como na tela: 12 quer dizer 12%.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Entrada {
    /// Valor investido, em reais.
    pub valor: f64,
    /// Prazo em dias corridos.
    pub dias: u32,
    pub tipo: Tipo,
    /// % ao ano; no tipo `PercentualCdi`, é a porcentagem do CDI (110 = 110% do CDI).
    pub taxa: f64,
    /// CDI esperado, % ao ano. Só é usado nos tipos com CDI.
    pub cdi: f64,
    /// IPCA esperado, % ao ano. Usado no ganho real e no tipo `IpcaMais`.
    pub ipca: f64,
    /// Isento de IR (LCI/LCA): sem IR e sem IOF.
    pub isento: bool,
}

/// O resultado da simulação. Valores em reais; taxas em fração (0,12 = 12%).
#[derive(Clone, Debug, PartialEq)]
pub struct Resultado {
    pub dias: u32,
    /// Taxa que o título rende ao ano, antes de impostos.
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
    /// O valor líquido em dinheiro de hoje (descontada a inflação do período).
    pub poder_de_compra: f64,
    /// Aviso quando um título isento tem prazo menor que o mínimo permitido.
    pub aviso: Option<String>,
}

/// Campo da tela a que um erro se refere.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Campo {
    Aporte,
    Selic,
    Tr,
    DataInicio,
    DataFim,
    Valor,
    Prazo,
    Taxa,
    Cdi,
    Ipca,
    /// Erro que não é de um campo só.
    Geral,
}

/// Entrada inválida: qual campo e a mensagem para mostrar ao lado dele.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Erro {
    pub campo: Campo,
    pub mensagem: &'static str,
}

pub(crate) fn erro(campo: Campo, mensagem: &'static str) -> Erro {
    Erro { campo, mensagem }
}

/// Simula o título até o vencimento.
pub fn simular(e: &Entrada) -> Result<Resultado, Erro> {
    validar(e)?;

    let i = taxa_efetiva(e)?;
    let anos = f64::from(e.dias) / DIAS_NO_ANO;
    let bruto = e.valor * (1.0 + i).powf(anos);
    let rendimento = bruto - e.valor;
    // Imposto só incide sobre ganho: se o título perdeu valor, IOF e IR são zero.
    let ganho = rendimento.max(0.0);

    let percentual_iof = if e.isento {
        0.0
    } else {
        tabelas::percentual_iof(e.dias)
    };
    let iof = ganho * percentual_iof;
    let aliquota_ir = if e.isento {
        0.0
    } else {
        tabelas::aliquota_ir(e.dias)
    };
    let ir = (ganho - iof) * aliquota_ir;
    let liquido = bruto - iof - ir;

    let fator = liquido / e.valor;
    let inflacao_periodo = (1.0 + e.ipca / 100.0).powf(anos) - 1.0;
    let r = Resultado {
        dias: e.dias,
        taxa_efetiva: i,
        bruto,
        rendimento,
        percentual_iof,
        iof,
        aliquota_ir,
        ir,
        liquido,
        rentabilidade_periodo: fator - 1.0,
        rentabilidade_ano: fator.powf(DIAS_NO_ANO / f64::from(e.dias)) - 1.0,
        inflacao_periodo,
        ganho_real: fator / (1.0 + inflacao_periodo) - 1.0,
        poder_de_compra: liquido / (1.0 + inflacao_periodo),
        aviso: aviso_prazo_minimo(e),
    };

    let numeros = [
        r.taxa_efetiva,
        r.bruto,
        r.rendimento,
        r.percentual_iof,
        r.iof,
        r.aliquota_ir,
        r.ir,
        r.liquido,
        r.rentabilidade_periodo,
        r.rentabilidade_ano,
        r.inflacao_periodo,
        r.ganho_real,
        r.poder_de_compra,
    ];
    if numeros.iter().all(|x| x.is_finite()) {
        Ok(r)
    } else {
        Err(erro(
            Campo::Geral,
            "Os números ficaram grandes demais para calcular. Confira o valor e as taxas.",
        ))
    }
}

/// Taxa efetiva ao ano (fração), antes de impostos.
fn taxa_efetiva(e: &Entrada) -> Result<f64, Erro> {
    let taxa = e.taxa / 100.0;
    let cdi = e.cdi / 100.0;
    Ok(match e.tipo {
        Tipo::Prefixado => taxa,
        Tipo::PercentualCdi => {
            // A porcentagem incide sobre a taxa diária do CDI.
            let cdi_dia = (1.0 + cdi).powf(1.0 / DIAS_UTEIS_NO_ANO) - 1.0;
            let fator_dia = 1.0 + cdi_dia * taxa;
            if fator_dia <= 0.0 {
                return Err(erro(
                    Campo::Taxa,
                    "Este percentual com o CDI informado gera um fator diário inválido. Confira as taxas.",
                ));
            }
            fator_dia.powf(DIAS_UTEIS_NO_ANO) - 1.0
        }
        Tipo::CdiMais => (1.0 + cdi) * (1.0 + taxa) - 1.0,
        Tipo::IpcaMais => (1.0 + e.ipca / 100.0) * (1.0 + taxa) - 1.0,
    })
}

fn maior_que_menos_100(x: f64) -> bool {
    x.is_finite() && x > -100.0
}

fn validar(e: &Entrada) -> Result<(), Erro> {
    if !(e.valor.is_finite() && e.valor > 0.0) {
        return Err(erro(
            Campo::Valor,
            "O valor investido precisa ser maior que zero.",
        ));
    }
    if e.dias < 1 {
        return Err(erro(Campo::Prazo, MSG_PRAZO_CURTO));
    }
    if e.dias > PRAZO_MAXIMO_DIAS {
        return Err(erro(Campo::Prazo, MSG_PRAZO_LONGO));
    }
    if e.tipo == Tipo::PercentualCdi {
        if !(e.taxa.is_finite() && e.taxa > 0.0) {
            return Err(erro(
                Campo::Taxa,
                "O percentual do CDI precisa ser maior que zero.",
            ));
        }
    } else if !maior_que_menos_100(e.taxa) {
        return Err(erro(
            Campo::Taxa,
            "A taxa precisa ser maior que −100% ao ano.",
        ));
    }
    if e.tipo.usa_cdi() && !maior_que_menos_100(e.cdi) {
        return Err(erro(
            Campo::Cdi,
            "O CDI esperado precisa ser maior que −100% ao ano.",
        ));
    }
    if !maior_que_menos_100(e.ipca) {
        return Err(erro(
            Campo::Ipca,
            "O IPCA esperado precisa ser maior que −100% ao ano.",
        ));
    }
    Ok(())
}

/// Título isento com prazo abaixo do mínimo do CMN: o cálculo segue, só com o aviso.
fn aviso_prazo_minimo(e: &Entrada) -> Option<String> {
    if !e.isento {
        return None;
    }
    if e.tipo == Tipo::IpcaMais {
        let minimo = prazo_em_dias(tabelas::PRAZO_MINIMO_LCI_INFLACAO_MESES, Unidade::Meses);
        return (f64::from(e.dias) < minimo).then(|| format!(
            "Confira o tipo e a atualização do título: o prazo mínimo é de {} meses (LCA) e {} meses (LCI com atualização mensal pela inflação). A opção de isenção não distingue esses títulos. Abaixo do prazo aplicável, o cálculo é apenas ilustrativo.",
            tabelas::PRAZO_MINIMO_LCA_INFLACAO_MESES,
            tabelas::PRAZO_MINIMO_LCI_INFLACAO_MESES
        ));
    }
    let minimo = prazo_em_dias(tabelas::PRAZO_MINIMO_MESES, Unidade::Meses);
    (f64::from(e.dias) < minimo).then(|| {
        format!(
            "LCI e LCA têm prazo mínimo de {} meses, pelas regras do Conselho Monetário Nacional. Com um prazo menor, \
             este título não existe no mercado: o cálculo serve só como ilustração.",
            tabelas::PRAZO_MINIMO_MESES
        )
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    const CDI: f64 = 13.65;
    const IPCA: f64 = 4.5;

    fn caso(tipo: Tipo, taxa: f64, valor: f64, dias: u32, isento: bool) -> Resultado {
        let e = Entrada {
            valor,
            dias,
            tipo,
            taxa,
            cdi: CDI,
            ipca: IPCA,
            isento,
        };
        simular(&e).expect("entrada válida")
    }

    fn entrada_valida() -> Entrada {
        Entrada {
            valor: 10_000.0,
            dias: 365,
            tipo: Tipo::Prefixado,
            taxa: 12.0,
            cdi: CDI,
            ipca: IPCA,
            isento: false,
        }
    }

    /// Confere um valor em reais com tolerância de 1 centavo.
    fn centavo(nome: &str, obtido: f64, esperado: f64) {
        assert!(
            (obtido - esperado).abs() <= 0.01,
            "{nome}: obtido {obtido:.4}, esperado {esperado:.2}"
        );
    }

    /// Confere uma taxa (fração) contra o valor em % com `casas` casas decimais.
    fn taxa(nome: &str, obtido: f64, esperado_pct: f64, casas: i32) {
        let tolerancia = 0.5 * 10f64.powi(-casas);
        assert!(
            (obtido * 100.0 - esperado_pct).abs() <= tolerancia,
            "{nome}: obtido {:.6}%, esperado {esperado_pct}%",
            obtido * 100.0
        );
    }

    /// Bruto, IOF, IR (com alíquota), líquido e ganho real de um caso da tabela de referência.
    #[allow(clippy::too_many_arguments)]
    fn confere(
        r: &Resultado,
        bruto: f64,
        iof: f64,
        ir: f64,
        aliquota_pct: f64,
        liquido: f64,
        ganho_real_pct: f64,
    ) {
        centavo("bruto", r.bruto, bruto);
        centavo("IOF", r.iof, iof);
        centavo("IR", r.ir, ir);
        taxa("alíquota do IR", r.aliquota_ir, aliquota_pct, 4);
        centavo("líquido", r.liquido, liquido);
        taxa("ganho real", r.ganho_real, ganho_real_pct, 2);
    }

    // ---------- Casos de referência do Lima (A a K) ----------

    #[test]
    fn caso_a_prefixado_12_por_cento_365_dias() {
        let r = caso(Tipo::Prefixado, 12.0, 10_000.0, 365, false);
        confere(&r, 11_200.00, 0.0, 210.00, 17.5, 10_990.00, 5.17);
    }

    #[test]
    fn caso_b_100_por_cento_do_cdi_180_dias() {
        let r = caso(Tipo::PercentualCdi, 100.0, 5_000.0, 180, false);
        confere(&r, 5_325.67, 0.0, 73.28, 22.5, 5_252.39, 2.79);
    }

    #[test]
    fn caso_c_110_por_cento_do_cdi_720_dias() {
        let r = caso(Tipo::PercentualCdi, 110.0, 20_000.0, 720, false);
        confere(&r, 26_400.07, 0.0, 1_120.01, 17.5, 25_280.05, 15.89);
        taxa("taxa efetiva", r.taxa_efetiva, 15.1131, 4);
    }

    #[test]
    fn caso_d_cdi_mais_2_por_cento_721_dias() {
        let r = caso(Tipo::CdiMais, 2.0, 8_000.0, 721, false);
        confere(&r, 10_711.42, 0.0, 406.71, 15.0, 10_304.70, 18.08);
    }

    #[test]
    fn caso_e_ipca_mais_6_por_cento_1095_dias() {
        let r = caso(Tipo::IpcaMais, 6.0, 15_000.0, 1095, false);
        confere(&r, 20_387.21, 0.0, 808.08, 15.0, 19_579.13, 14.38);
    }

    #[test]
    fn caso_f_lci_90_por_cento_do_cdi_isenta_365_dias() {
        let r = caso(Tipo::PercentualCdi, 90.0, 10_000.0, 365, true);
        confere(&r, 11_220.54, 0.0, 0.0, 0.0, 11_220.54, 7.37);
        taxa("taxa efetiva", r.taxa_efetiva, 12.2054, 4);
        assert_eq!(r.aviso, None);
    }

    #[test]
    fn caso_g_prefixado_20_dias_com_iof() {
        let r = caso(Tipo::Prefixado, 12.0, 10_000.0, 20, false);
        confere(&r, 10_062.29, 20.56, 9.39, 22.5, 10_032.34, 0.08);
        taxa("percentual do IOF", r.percentual_iof, 33.0, 4);
    }

    #[test]
    fn caso_h_prefixado_181_dias() {
        let r = caso(Tipo::Prefixado, 12.0, 10_000.0, 181, false);
        confere(&r, 10_578.08, 0.0, 115.62, 20.0, 10_462.46, 2.37);
    }

    #[test]
    fn caso_i_prefixado_360_dias() {
        let r = caso(Tipo::Prefixado, 12.0, 10_000.0, 360, false);
        confere(&r, 11_182.63, 0.0, 236.53, 20.0, 10_946.10, 4.81);
    }

    #[test]
    fn caso_j_prefixado_361_dias() {
        let r = caso(Tipo::Prefixado, 12.0, 10_000.0, 361, false);
        confere(&r, 11_186.10, 0.0, 207.57, 17.5, 10_978.53, 5.11);
    }

    #[test]
    fn caso_k_prefixado_30_dias_sem_iof() {
        let r = caso(Tipo::Prefixado, 12.0, 10_000.0, 30, false);
        confere(&r, 10_093.58, 0.0, 21.06, 22.5, 10_072.53, 0.36);
    }

    // ---------- Outras contas ----------

    #[test]
    fn caso_a_rentabilidades_inflacao_e_poder_de_compra() {
        let r = caso(Tipo::Prefixado, 12.0, 10_000.0, 365, false);
        centavo("rendimento", r.rendimento, 1_200.00);
        taxa("rentabilidade no período", r.rentabilidade_periodo, 9.90, 4);
        taxa("rentabilidade ao ano", r.rentabilidade_ano, 9.90, 4);
        taxa("inflação no período", r.inflacao_periodo, 4.5, 4);
        centavo("poder de compra", r.poder_de_compra, 10_990.0 / 1.045);
    }

    #[test]
    fn rentabilidade_ao_ano_anualiza_o_periodo() {
        // 2 anos: (líquido/valor)^(1/2) − 1
        let r = caso(Tipo::Prefixado, 10.0, 1_000.0, 730, false);
        let esperado = (r.liquido / 1_000.0).powf(0.5) - 1.0;
        assert!((r.rentabilidade_ano - esperado).abs() < 1e-12);
    }

    #[test]
    fn iof_no_dia_29_e_zero_no_dia_30() {
        let r29 = caso(Tipo::Prefixado, 12.0, 10_000.0, 29, false);
        taxa("IOF dia 29", r29.percentual_iof, 3.0, 4);
        centavo("IOF dia 29", r29.iof, r29.rendimento * 0.03);
        let r30 = caso(Tipo::Prefixado, 12.0, 10_000.0, 30, false);
        assert_eq!(r30.iof, 0.0);
    }

    #[test]
    fn ir_incide_sobre_o_rendimento_menos_o_iof() {
        let r = caso(Tipo::Prefixado, 12.0, 10_000.0, 10, false);
        centavo("IR", r.ir, (r.rendimento - r.iof) * 0.225);
        centavo("líquido", r.liquido, r.bruto - r.iof - r.ir);
    }

    #[test]
    fn aliquota_muda_nas_bordas_180_181_360_361_720_721() {
        let aliquota = |dias| caso(Tipo::Prefixado, 12.0, 10_000.0, dias, false).aliquota_ir;
        assert_eq!(aliquota(180), 0.225);
        assert_eq!(aliquota(181), 0.20);
        assert_eq!(aliquota(360), 0.20);
        assert_eq!(aliquota(361), 0.175);
        assert_eq!(aliquota(720), 0.175);
        assert_eq!(aliquota(721), 0.15);
    }

    #[test]
    fn isento_nao_paga_iof_nem_ir_mesmo_antes_de_30_dias() {
        let r = caso(Tipo::PercentualCdi, 90.0, 10_000.0, 20, true);
        assert_eq!(r.iof, 0.0);
        assert_eq!(r.ir, 0.0);
        assert_eq!(r.liquido, r.bruto);
    }

    #[test]
    fn taxa_negativa_nao_gera_imposto() {
        let r = caso(Tipo::Prefixado, -5.0, 10_000.0, 20, false);
        assert!(r.rendimento < 0.0);
        assert_eq!(r.iof, 0.0);
        assert_eq!(r.ir, 0.0);
        assert_eq!(r.liquido, r.bruto);
    }

    #[test]
    fn cdi_e_ignorado_no_prefixado() {
        let mut e = entrada_valida();
        e.cdi = -500.0;
        assert!(simular(&e).is_ok());
    }

    // ---------- Aviso de prazo mínimo (LCI/LCA) ----------

    #[test]
    fn aviso_de_prazo_minimo_para_isento_abaixo_de_6_meses() {
        // 6 meses = arredondar(6 × 365 / 12) = 183 dias
        let aviso = |dias| caso(Tipo::PercentualCdi, 90.0, 10_000.0, dias, true).aviso;
        assert!(aviso(182).unwrap().contains("6 meses"));
        assert_eq!(aviso(183), None);
    }

    #[test]
    fn aviso_de_prazo_minimo_para_isento_com_inflacao_abaixo_de_12_meses() {
        let aviso = |dias| caso(Tipo::IpcaMais, 5.0, 10_000.0, dias, true).aviso;
        let texto = aviso(364).unwrap();
        assert!(
            texto.contains("12 meses (LCA)")
                && texto.contains("36 meses (LCI com atualização mensal")
        );
        assert!(aviso(365).unwrap().contains("atualização mensal"));
        assert!(aviso(1094).is_some());
        assert_eq!(aviso(1095), None);
    }

    #[test]
    fn sem_aviso_de_prazo_minimo_quando_nao_e_isento() {
        assert_eq!(caso(Tipo::Prefixado, 12.0, 10_000.0, 20, false).aviso, None);
    }

    // ---------- Validação ----------

    fn campo_do_erro(e: Entrada) -> Campo {
        simular(&e).expect_err("deveria dar erro").campo
    }

    #[test]
    fn valor_zero_negativo_ou_invalido_da_erro() {
        for valor in [0.0, -100.0, f64::NAN, f64::INFINITY] {
            let e = Entrada {
                valor,
                ..entrada_valida()
            };
            assert_eq!(campo_do_erro(e), Campo::Valor, "valor {valor}");
        }
    }

    #[test]
    fn prazo_zero_ou_acima_de_100_anos_da_erro() {
        let curto = Entrada {
            dias: 0,
            ..entrada_valida()
        };
        assert_eq!(simular(&curto).unwrap_err().mensagem, MSG_PRAZO_CURTO);
        let longo = Entrada {
            dias: PRAZO_MAXIMO_DIAS + 1,
            ..entrada_valida()
        };
        assert_eq!(simular(&longo).unwrap_err().mensagem, MSG_PRAZO_LONGO);
        let limite = Entrada {
            dias: PRAZO_MAXIMO_DIAS,
            ..entrada_valida()
        };
        assert!(simular(&limite).is_ok());
    }

    #[test]
    fn taxa_de_menos_100_ou_menor_da_erro() {
        for tipo in [Tipo::Prefixado, Tipo::CdiMais, Tipo::IpcaMais] {
            for taxa in [-100.0, -150.0, f64::NAN] {
                let e = Entrada {
                    tipo,
                    taxa,
                    ..entrada_valida()
                };
                assert_eq!(campo_do_erro(e), Campo::Taxa, "{tipo:?} {taxa}");
            }
        }
        let quase = Entrada {
            taxa: -99.9,
            ..entrada_valida()
        };
        assert!(simular(&quase).is_ok());
    }

    #[test]
    fn percentual_do_cdi_zero_ou_negativo_da_erro() {
        for taxa in [0.0, -10.0] {
            let e = Entrada {
                tipo: Tipo::PercentualCdi,
                taxa,
                ..entrada_valida()
            };
            assert_eq!(campo_do_erro(e), Campo::Taxa);
        }
    }

    #[test]
    fn cdi_de_menos_100_da_erro_nos_tipos_com_cdi() {
        for tipo in [Tipo::PercentualCdi, Tipo::CdiMais] {
            let e = Entrada {
                tipo,
                taxa: 100.0,
                cdi: -100.0,
                ..entrada_valida()
            };
            assert_eq!(campo_do_erro(e), Campo::Cdi);
        }
    }

    #[test]
    fn ipca_de_menos_100_da_erro() {
        let e = Entrada {
            ipca: -100.0,
            ..entrada_valida()
        };
        assert_eq!(campo_do_erro(e), Campo::Ipca);
    }

    #[test]
    fn numeros_grandes_demais_dao_erro_em_vez_de_quebrar() {
        let e = Entrada {
            taxa: 1e6,
            dias: PRAZO_MAXIMO_DIAS,
            ..entrada_valida()
        };
        assert_eq!(campo_do_erro(e), Campo::Geral);
    }

    #[test]
    fn inflacao_que_estoura_o_periodo_nao_devolve_infinito() {
        let e = Entrada {
            ipca: 1e308,
            dias: PRAZO_MAXIMO_DIAS,
            ..entrada_valida()
        };
        assert_eq!(campo_do_erro(e), Campo::Geral);
    }

    #[test]
    fn percentual_do_cdi_nao_pode_zerar_ou_negativar_o_fator_diario() {
        let e = Entrada {
            tipo: Tipo::PercentualCdi,
            taxa: 10_000.0,
            cdi: -99.0,
            ..entrada_valida()
        };
        assert_eq!(campo_do_erro(e), Campo::Taxa);
    }

    // ---------- Conversão de prazo ----------

    #[test]
    fn meses_e_anos_viram_dias_corridos() {
        assert_eq!(prazo_em_dias(20.0, Unidade::Dias), 20.0);
        assert_eq!(prazo_em_dias(1.0, Unidade::Meses), 30.0); // 30,42
        assert_eq!(prazo_em_dias(6.0, Unidade::Meses), 183.0); // 182,5 arredonda para cima
        assert_eq!(prazo_em_dias(12.0, Unidade::Meses), 365.0);
        assert_eq!(prazo_em_dias(18.0, Unidade::Meses), 548.0); // 547,5
        assert_eq!(prazo_em_dias(24.0, Unidade::Meses), 730.0);
        assert_eq!(prazo_em_dias(1.0, Unidade::Anos), 365.0);
        assert_eq!(prazo_em_dias(3.0, Unidade::Anos), 1095.0);
        assert_eq!(prazo_em_dias(1.5, Unidade::Anos), 548.0); // 547,5
    }
}
