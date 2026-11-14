//! Datas civis, sem horário/fuso e sem calendário de dias úteis.

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Data {
    pub ano: i32,
    pub mes: u32,
    pub dia: u32,
}

impl Data {
    pub fn ler(texto: &str) -> Option<Self> {
        let partes: Vec<_> = texto.split('-').collect();
        if partes.len() != 3 || partes[0].len() != 4 || partes[1].len() != 2 || partes[2].len() != 2
        {
            return None;
        }
        if !partes.iter().all(|p| p.bytes().all(|b| b.is_ascii_digit())) {
            return None;
        }
        let data = Self {
            ano: partes[0].parse().ok()?,
            mes: partes[1].parse().ok()?,
            dia: partes[2].parse().ok()?,
        };
        ((1900..=2400).contains(&data.ano)
            && (1..=12).contains(&data.mes)
            && data.dia >= 1
            && data.dia <= dias_no_mes(data.ano, data.mes))
        .then_some(data)
    }

    pub fn ordinal(self) -> i64 {
        let ano = i64::from(self.ano - 1);
        let anteriores: u32 = (1..self.mes).map(|mes| dias_no_mes(self.ano, mes)).sum();
        ano * 365 + ano / 4 - ano / 100 + ano / 400 + i64::from(anteriores + self.dia)
    }

    /// Sempre parte da data original: 31/jan + 2 meses = 31/mar.
    pub fn mais_meses(self, meses: u32) -> Self {
        let indice = self.ano * 12 + self.mes as i32 - 1 + meses as i32;
        let ano = indice / 12;
        let mes = (indice % 12 + 1) as u32;
        Self {
            ano,
            mes,
            dia: self.dia.min(dias_no_mes(ano, mes)),
        }
    }

    pub fn base_poupanca(self) -> Self {
        if self.dia >= 29 {
            Self {
                dia: 1,
                ..self.mais_meses(1)
            }
        } else {
            self
        }
    }
}

fn dias_no_mes(ano: i32, mes: u32) -> u32 {
    match mes {
        2 if ano % 4 == 0 && (ano % 100 != 0 || ano % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn datas_invalidas_e_anos_bissextos() {
        for texto in [
            "",
            "2026-02-29",
            "1900-02-29",
            "2026-04-31",
            "2026-00-10",
            "2026-1-01",
            "2026-01-01-extra",
        ] {
            assert!(Data::ler(texto).is_none());
        }
        assert!(Data::ler("2000-02-29").is_some());
        let a = Data::ler("2024-02-28").unwrap();
        assert_eq!(Data::ler("2024-03-01").unwrap().ordinal() - a.ordinal(), 2);
    }
    #[test]
    fn mes_curto_nao_desloca_os_proximos_aportes() {
        let a = Data::ler("2026-01-31").unwrap();
        assert_eq!(a.mais_meses(1), Data::ler("2026-02-28").unwrap());
        assert_eq!(a.mais_meses(2), Data::ler("2026-03-31").unwrap());
        assert_eq!(a.base_poupanca(), Data::ler("2026-02-01").unwrap());
    }
}
