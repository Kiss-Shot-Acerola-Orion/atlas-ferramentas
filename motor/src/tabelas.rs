//! Regras que mudam com o tempo (regra 6 do CLAUDE.md): cada tabela traz a fonte
//! oficial e a data de início de vigência. Conferidas na fonte em 14/11/2026.

/// De onde vem uma tabela e desde quando ela vale.
pub struct Vigencia {
    /// Data de início de vigência (AAAA-MM-DD).
    pub inicio: &'static str,
    pub fonte: &'static str,
}

pub const CUSTODIA_VIGENCIA: Vigencia = Vigencia {
    inicio: "2022-01-01",
    fonte: "B3, Tarifas de Tesouro Direto: https://www.b3.com.br/pt_br/produtos-e-servicos/tarifas/tarifas-de-tesouro-direto/",
};
pub const CUSTODIA_ANO: f64 = 0.002;
pub const CUSTODIA_ISENCAO_SELIC: f64 = 10_000.0;
pub const CUSTODIA_ISENCAO_VIGENCIA: Vigencia = Vigencia {
    inicio: "2020-08-01",
    fonte: "B3: https://www.b3.com.br/pt_br/noticias/titulos-publicos.htm",
};
pub const POUPANCA_VIGENCIA: Vigencia = Vigencia {
    inicio: "2012-05-04",
    fonte: "Lei 8.177/1991, alterada pela Lei 12.703/2012: https://www.bcb.gov.br/estatisticas/remuneradepositospoupanca",
};
pub const POUPANCA_MENSALIZACAO_VIGENCIA: Vigencia = Vigencia {
    inicio: "2012-05-31",
    fonte: "Circular BCB 3.595/2012: https://normativos.bcb.gov.br/Lists/Normativos/Attachments/49173/Circ_3595_v1_O.pdf",
};
pub const POUPANCA_LIMITE_SELIC: f64 = 8.5;
pub const POUPANCA_FIXA_MES: f64 = 0.005;
pub const POUPANCA_FRACAO_SELIC: f64 = 0.7;
pub const FGC_VIGENCIA: Vigencia = Vigencia {
    inicio: "2017-12-22",
    fonte: "FGC: https://www.fgc.org.br/sobre-garantia-fgc",
};
pub const FGC_POR_CONGLOMERADO: f64 = 250_000.0;
pub const FGC_GLOBAL: f64 = 1_000_000.0;
pub const FGC_JANELA_ANOS: u32 = 4;

/// Imposto de renda regressivo sobre renda fixa.
pub const IR_VIGENCIA: Vigencia = Vigencia {
    inicio: "2005-01-01",
    fonte: "Lei nº 11.033/2004, art. 1º, incisos I a IV",
};

/// Faixas do IR: (prazo máximo da faixa em dias corridos, alíquota).
/// A última faixa vale para qualquer prazo acima de 720 dias.
pub const IR_FAIXAS: [(u32, f64); 4] = [(180, 0.225), (360, 0.20), (720, 0.175), (u32::MAX, 0.15)];

/// IOF regressivo sobre o rendimento de resgates antes de 30 dias.
pub const IOF_VIGENCIA: Vigencia = Vigencia {
    inicio: "2007-12-17",
    fonte: "Decreto nº 6.306/2007, art. 32 e Anexo",
};

/// Percentual do rendimento cobrado de IOF, do dia 1 (primeira posição) ao dia 30.
pub const IOF_PERCENTUAIS: [u8; 30] = [
    96, 93, 90, 86, 83, 80, 76, 73, 70, 66, 63, 60, 56, 53, 50, 46, 43, 40, 36, 33, 30, 26, 23, 20,
    16, 13, 10, 6, 3, 0,
];

/// Prazo mínimo de vencimento de LCI e LCA.
pub const PRAZO_MINIMO_VIGENCIA: Vigencia = Vigencia {
    inicio: "2025-05-26",
    fonte: "Resolução CMN nº 5.215/2025, que alterou a Resolução nº 4.410/2015 (LCI, art. 4º) \
            e a Resolução CMN nº 5.006/2022 (LCA, art. 2º)",
};

/// LCI e LCA sem correção por índice de preços: 6 meses.
pub const PRAZO_MINIMO_MESES: f64 = 6.0;
/// LCA corrigida por índice de preços: 12 meses.
pub const PRAZO_MINIMO_LCA_INFLACAO_MESES: f64 = 12.0;
/// LCI corrigida mensalmente por índice de preços: 36 meses.
pub const PRAZO_MINIMO_LCI_INFLACAO_MESES: f64 = 36.0;

/// Alíquota de IR para um prazo em dias corridos.
pub fn aliquota_ir(dias: u32) -> f64 {
    for &(ate, aliquota) in &IR_FAIXAS {
        if dias <= ate {
            return aliquota;
        }
    }
    IR_FAIXAS[IR_FAIXAS.len() - 1].1
}

/// Fração do rendimento que vai para o IOF (0,33 = 33%). Zero a partir do dia 30.
pub fn percentual_iof(dias: u32) -> f64 {
    match dias {
        1..=29 => f64::from(IOF_PERCENTUAIS[dias as usize - 1]) / 100.0,
        _ => 0.0,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ir_nas_bordas_das_faixas() {
        assert_eq!(aliquota_ir(1), 0.225);
        assert_eq!(aliquota_ir(180), 0.225);
        assert_eq!(aliquota_ir(181), 0.20);
        assert_eq!(aliquota_ir(360), 0.20);
        assert_eq!(aliquota_ir(361), 0.175);
        assert_eq!(aliquota_ir(720), 0.175);
        assert_eq!(aliquota_ir(721), 0.15);
        assert_eq!(aliquota_ir(36_500), 0.15);
    }

    #[test]
    fn iof_nas_bordas_da_tabela() {
        assert_eq!(percentual_iof(1), 0.96);
        assert_eq!(percentual_iof(20), 0.33);
        assert_eq!(percentual_iof(29), 0.03);
        assert_eq!(percentual_iof(30), 0.0);
        assert_eq!(percentual_iof(31), 0.0);
        assert_eq!(percentual_iof(0), 0.0);
    }

    #[test]
    fn tabela_de_iof_so_diminui_e_termina_em_zero() {
        assert!(IOF_PERCENTUAIS.windows(2).all(|par| par[0] > par[1]));
        assert_eq!(IOF_PERCENTUAIS[29], 0);
    }
}
