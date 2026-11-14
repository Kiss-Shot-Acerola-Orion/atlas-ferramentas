//! Leitura do que a pessoa digita na tela: números no padrão brasileiro e campos vazios.
//! Fica no motor para ter teste automático, como as contas.

use crate::renda_fixa::{
    Campo, Entrada, Erro, MSG_PRAZO_CURTO, MSG_PRAZO_LONGO, PRAZO_MAXIMO_DIAS, Tipo, Unidade, erro,
    prazo_em_dias,
};

/// Os campos da tela, como texto.
#[derive(Clone, Copy)]
pub struct Formulario<'a> {
    pub valor: &'a str,
    pub prazo: &'a str,
    pub unidade: Unidade,
    pub tipo: Tipo,
    pub taxa: &'a str,
    pub cdi: &'a str,
    pub ipca: &'a str,
    pub isento: bool,
}

/// Lê os campos e monta a entrada da simulação. Os limites de cada número
/// (valor maior que zero, taxa maior que −100% etc.) são conferidos em `simular`.
pub fn ler_formulario(f: &Formulario) -> Result<Entrada, Erro> {
    let valor = ler_campo(
        f.valor,
        Campo::Valor,
        "Digite o valor investido, por exemplo 1.000,00.",
    )?;
    let dias = ler_prazo(f.prazo, f.unidade)?;
    let taxa = ler_campo(
        f.taxa,
        Campo::Taxa,
        "Digite a taxa do título, por exemplo 12,5.",
    )?;
    let cdi = if f.tipo.usa_cdi() {
        ler_campo(
            f.cdi,
            Campo::Cdi,
            "Digite o CDI esperado, por exemplo 13,65.",
        )?
    } else {
        0.0
    };
    let ipca = ler_campo(
        f.ipca,
        Campo::Ipca,
        "Digite o IPCA esperado, por exemplo 4,5.",
    )?;
    Ok(Entrada {
        valor,
        dias,
        tipo: f.tipo,
        taxa,
        cdi,
        ipca,
        isento: f.isento,
    })
}

/// Lê o prazo digitado e devolve os dias corridos.
pub fn ler_prazo(texto: &str, unidade: Unidade) -> Result<u32, Erro> {
    let numero = ler_campo(texto, Campo::Prazo, "Digite o prazo, por exemplo 12.")?;
    let dias = prazo_em_dias(numero, unidade);
    if dias < 1.0 {
        Err(erro(Campo::Prazo, MSG_PRAZO_CURTO))
    } else if dias > f64::from(PRAZO_MAXIMO_DIAS) {
        Err(erro(Campo::Prazo, MSG_PRAZO_LONGO))
    } else {
        Ok(dias as u32)
    }
}

fn ler_campo(texto: &str, campo: Campo, mensagem: &'static str) -> Result<f64, Erro> {
    ler_numero(texto).ok_or(erro(campo, mensagem))
}

/// Lê um número digitado no padrão brasileiro. Devolve `None` se o texto não for um número.
///
/// - A vírgula é sempre a casa decimal: "12,5" → 12,5 e "1.234,56" → 1234,56.
/// - Sem vírgula, ponto seguido de grupos de 3 dígitos é separador de milhar
///   ("10.000" → 10000); nos outros casos o ponto é decimal ("12.5" → 12,5; "0.125" → 0,125).
/// - Aceita espaços, sinal de menos, "R$" no começo e "%" no fim.
pub fn ler_numero(texto: &str) -> Option<f64> {
    let limpo: String = texto.chars().filter(|c| !c.is_whitespace()).collect();
    let limpo = limpo.strip_prefix("R$").unwrap_or(&limpo);
    let limpo = limpo.strip_suffix('%').unwrap_or(limpo);
    let (sinal, corpo) = match limpo.strip_prefix('-').or(limpo.strip_prefix('−')) {
        Some(resto) => (-1.0, resto),
        None => (1.0, limpo.strip_prefix('+').unwrap_or(limpo)),
    };
    // Só dígitos, ponto e vírgula (isso também barra "inf", "NaN" e "1e5").
    if corpo.is_empty()
        || !corpo
            .chars()
            .all(|c| c.is_ascii_digit() || c == '.' || c == ',')
    {
        return None;
    }

    let normal = if let Some((inteira, decimal)) = corpo.split_once(',') {
        if decimal.contains(['.', ',']) || (inteira.contains('.') && !e_milhar(inteira)) {
            return None;
        }
        format!("{}.{decimal}", inteira.replace('.', ""))
    } else if e_milhar(corpo) {
        corpo.replace('.', "")
    } else if corpo.matches('.').count() <= 1 {
        corpo.to_string()
    } else {
        return None;
    };

    let numero: f64 = normal.parse().ok()?;
    numero.is_finite().then_some(sinal * numero)
}

/// "1.234.567": primeiro grupo de 1 a 3 dígitos (sem zero à esquerda) e os outros de 3.
fn e_milhar(texto: &str) -> bool {
    let mut grupos = texto.split('.');
    let primeiro = grupos.next().unwrap_or("");
    texto.contains('.')
        && (1..=3).contains(&primeiro.len())
        && !primeiro.starts_with('0')
        && grupos.all(|g| g.len() == 3 && !g.contains(','))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_numeros_no_padrao_brasileiro() {
        let casos = [
            ("10000", 10_000.0),
            ("10.000", 10_000.0),
            ("10.000,00", 10_000.0),
            ("1.234.567,89", 1_234_567.89),
            ("12,5", 12.5),
            ("13,65", 13.65),
            ("0,5", 0.5),
            (",5", 0.5),
            ("5,", 5.0),
            ("12.5", 12.5),
            ("0.125", 0.125),
            ("  4,5  ", 4.5),
            ("R$ 1.000,00", 1_000.0),
            ("12%", 12.0),
            ("-5", -5.0),
            ("−5,5", -5.5),
            ("+3", 3.0),
            ("0", 0.0),
        ];
        for (texto, esperado) in casos {
            assert_eq!(ler_numero(texto), Some(esperado), "texto {texto:?}");
        }
    }

    #[test]
    fn recusa_textos_que_nao_sao_numeros() {
        for texto in [
            "", "   ", "-", ",", ".", "abc", "12a", "1,2,3", "1.2.3", "12.34,5", "1,234.5", "inf",
            "NaN", "1e5", "--5", "R$",
        ] {
            assert_eq!(ler_numero(texto), None, "texto {texto:?}");
        }
    }

    fn formulario<'a>(tipo: Tipo) -> Formulario<'a> {
        Formulario {
            valor: "10.000,00",
            prazo: "1",
            unidade: Unidade::Anos,
            tipo,
            taxa: "12",
            cdi: "13,65",
            ipca: "4,5",
            isento: false,
        }
    }

    #[test]
    fn le_o_formulario_do_caso_a() {
        let e = ler_formulario(&formulario(Tipo::Prefixado)).unwrap();
        assert_eq!(
            e,
            Entrada {
                valor: 10_000.0,
                dias: 365,
                tipo: Tipo::Prefixado,
                taxa: 12.0,
                cdi: 0.0,
                ipca: 4.5,
                isento: false,
            }
        );
    }

    #[test]
    fn cdi_vazio_so_e_erro_quando_o_tipo_usa_cdi() {
        let prefixado = Formulario {
            cdi: "",
            ..formulario(Tipo::Prefixado)
        };
        assert!(ler_formulario(&prefixado).is_ok());
        let cdi = Formulario {
            cdi: "",
            ..formulario(Tipo::PercentualCdi)
        };
        assert_eq!(ler_formulario(&cdi).unwrap_err().campo, Campo::Cdi);
    }

    #[test]
    fn cada_campo_vazio_aponta_o_proprio_campo() {
        let f = formulario(Tipo::CdiMais);
        let vazio = [
            (Formulario { valor: "", ..f }, Campo::Valor),
            (Formulario { prazo: "", ..f }, Campo::Prazo),
            (Formulario { taxa: "", ..f }, Campo::Taxa),
            (Formulario { cdi: "", ..f }, Campo::Cdi),
            (Formulario { ipca: "", ..f }, Campo::Ipca),
        ];
        for (f, campo) in vazio {
            let erro = ler_formulario(&f).unwrap_err();
            assert_eq!(erro.campo, campo);
            assert!(erro.mensagem.starts_with("Digite"));
        }
    }

    #[test]
    fn prazo_em_meses_e_anos_vira_dias() {
        assert_eq!(ler_prazo("20", Unidade::Dias), Ok(20));
        assert_eq!(ler_prazo("6", Unidade::Meses), Ok(183));
        assert_eq!(ler_prazo("12", Unidade::Meses), Ok(365));
        assert_eq!(ler_prazo("3", Unidade::Anos), Ok(1095));
        assert_eq!(ler_prazo("1,5", Unidade::Anos), Ok(548));
    }

    #[test]
    fn prazo_menor_que_1_dia_ou_maior_que_100_anos_da_erro() {
        for (texto, unidade) in [
            ("0", Unidade::Dias),
            ("0,4", Unidade::Dias),
            ("-3", Unidade::Meses),
        ] {
            let erro = ler_prazo(texto, unidade).unwrap_err();
            assert_eq!(erro.mensagem, MSG_PRAZO_CURTO, "{texto}");
        }
        assert_eq!(ler_prazo("100", Unidade::Anos), Ok(36_500));
        assert_eq!(
            ler_prazo("101", Unidade::Anos).unwrap_err().mensagem,
            MSG_PRAZO_LONGO
        );
    }
}
