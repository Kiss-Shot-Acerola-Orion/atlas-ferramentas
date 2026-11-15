//! Simulação de produtos e parcelas. Sem acesso à rede ou dependências externas.
use crate::calendario::Data;
use crate::renda_fixa::{Campo, Entrada, Erro, PRAZO_MAXIMO_DIAS, Tipo, Unidade, erro};
use crate::{prazo_em_dias, tabelas};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Produto {
    Cdb,
    Lci,
    Lca,
    TesouroSelic,
    TesouroPrefixado,
    TesouroIpca,
    Debenture,
    Poupanca,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Indexador {
    Prefixado,
    Cdi,
    CdiMais,
    IpcaMais,
    SelicMais,
    Poupanca,
}

impl Produto {
    pub fn isento(self) -> bool {
        matches!(
            self,
            Self::Lci | Self::Lca | Self::Debenture | Self::Poupanca
        )
    }
    pub fn tesouro(self) -> bool {
        matches!(
            self,
            Self::TesouroSelic | Self::TesouroPrefixado | Self::TesouroIpca
        )
    }
    pub fn permite(self, indice: Indexador) -> bool {
        use Indexador::*;
        match self {
            Self::Cdb => matches!(indice, Prefixado | Cdi | CdiMais | IpcaMais),
            Self::Lci | Self::Lca => matches!(indice, Prefixado | Cdi | IpcaMais),
            Self::Debenture => matches!(indice, Prefixado | CdiMais | IpcaMais),
            Self::TesouroSelic => indice == SelicMais,
            Self::TesouroPrefixado => indice == Prefixado,
            Self::TesouroIpca => indice == IpcaMais,
            Self::Poupanca => indice == Poupanca,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Prazo {
    Numerico { numero: f64, unidade: Unidade },
    Datas { inicio: Data, fim: Data },
}
#[derive(Clone, Copy, Debug)]
pub struct Indicadores {
    pub cdi: f64,
    pub ipca: f64,
    pub selic: f64,
    pub tr: f64,
}
#[derive(Clone, Copy, Debug)]
pub struct Pedido {
    pub produto: Produto,
    pub indexador: Indexador,
    pub valor: f64,
    pub aporte: f64,
    pub prazo: Prazo,
    pub taxa: f64,
    pub indicadores: Indicadores,
    /// Só altera o aviso de prazo de LCI com IPCA; não muda a taxa contratada.
    pub ipca_mensal: bool,
}

#[derive(Clone, Debug)]
struct Parcela {
    dia: u32,
    valor: f64,
    aniversarios: Vec<u32>,
}
#[derive(Clone, Debug)]
struct Agenda {
    dias: u32,
    parcelas: Vec<Parcela>,
    marcos: Vec<u32>,
}
#[derive(Clone, Debug)]
pub struct Ponto {
    pub liquido: f64,
    pub poupanca: f64,
    pub tesouro_selic: f64,
    pub cdb: f64,
    pub dia: u32,
    pub aplicado: f64,
    pub bruto: f64,
    pub rendimento: f64,
}
#[derive(Clone, Debug)]
pub struct Comparacao {
    pub produto: Produto,
    pub liquido: f64,
    pub diferenca: f64,
}
#[derive(Clone, Debug)]
pub struct Resumo {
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
}
#[derive(Clone, Debug)]
pub struct Resultado {
    pub resumo: Resumo,
    pub pontos: Vec<Ponto>,
    pub comparacoes: Vec<Comparacao>,
    pub aviso: Option<String>,
    pub equivalente: Option<f64>,
    pub equivalente_cdi: bool,
    pub equivalente_indexador: Indexador,
    pub equivalente_isento: bool,
}

fn falha_numerica() -> Erro {
    erro(
        Campo::Geral,
        "Os números ficaram grandes demais para calcular. Confira os valores, as taxas e o prazo.",
    )
}

fn montar_agenda(p: &Pedido) -> Result<Agenda, Erro> {
    let dias = match p.prazo {
        Prazo::Numerico { numero, unidade } => {
            let dias = prazo_em_dias(numero, unidade);
            if !dias.is_finite() || dias < 1.0 || dias > f64::from(PRAZO_MAXIMO_DIAS) {
                return Err(erro(Campo::Prazo, "Use um prazo entre 1 dia e 100 anos."));
            }
            if p.aporte > 0.0 {
                let meses = match unidade {
                    Unidade::Meses => numero,
                    Unidade::Anos => numero * 12.0,
                    Unidade::Dias => {
                        return Err(erro(
                            Campo::Aporte,
                            "Para usar aportes, escolha meses inteiros, anos equivalentes a meses inteiros ou datas.",
                        ));
                    }
                };
                if (meses - meses.round()).abs() > 1e-8 {
                    return Err(erro(
                        Campo::Prazo,
                        "Com aportes, o prazo precisa equivaler a um número inteiro de meses.",
                    ));
                }
            }
            dias as u32
        }
        Prazo::Datas { inicio, fim } => {
            let dias = fim.ordinal() - inicio.ordinal();
            if dias < 1 || dias > i64::from(PRAZO_MAXIMO_DIAS) {
                return Err(erro(
                    Campo::DataFim,
                    "O vencimento deve ser posterior à aplicação, com prazo máximo de 100 anos.",
                ));
            }
            dias as u32
        }
    };
    let dia_mes = |mes: u32| -> u32 {
        match p.prazo {
            Prazo::Numerico { .. } => prazo_em_dias(f64::from(mes), Unidade::Meses) as u32,
            Prazo::Datas { inicio, .. } => {
                (inicio.mais_meses(mes).ordinal() - inicio.ordinal()) as u32
            }
        }
    };
    let mut marcos = vec![0];
    for mes in 1..=1201 {
        let dia = dia_mes(mes);
        if dia >= dias {
            break;
        }
        marcos.push(dia);
    }
    marcos.push(dias);
    let mut parcelas = Vec::new();
    for (mes, &dia) in marcos.iter().enumerate() {
        if dia == dias {
            break;
        }
        if mes > 0 && p.aporte == 0.0 {
            continue;
        }
        let mut aniversarios = Vec::new();
        for n in 1..=1201 {
            let credito = match p.prazo {
                Prazo::Numerico { .. } => dia_mes(mes as u32 + n),
                Prazo::Datas { inicio, .. } => {
                    let deposito = inicio.mais_meses(mes as u32);
                    (deposito.base_poupanca().mais_meses(n).ordinal() - inicio.ordinal()) as u32
                }
            };
            if credito > dias {
                break;
            }
            aniversarios.push(credito);
        }
        parcelas.push(Parcela {
            dia,
            valor: if mes == 0 { p.valor } else { p.aporte },
            aniversarios,
        });
    }
    Ok(Agenda {
        dias,
        parcelas,
        marcos,
    })
}

pub fn taxa_poupanca(selic: f64, tr: f64) -> f64 {
    let adicional = if selic > tabelas::POUPANCA_LIMITE_SELIC {
        tabelas::POUPANCA_FIXA_MES
    } else {
        ((selic / 100.0 * tabelas::POUPANCA_FRACAO_SELIC).ln_1p() / 12.0).exp_m1()
    };
    // Circular BCB 3.595/2012: quatro casas no percentual mensal (seis na fração), NBR 5891.
    let adicional = (adicional * 1_000_000.0).round_ties_even() / 1_000_000.0;
    (1.0 + adicional) * (1.0 + tr / 100.0) - 1.0
}

fn validar(p: &Pedido) -> Result<(), Erro> {
    if !p.produto.permite(p.indexador) {
        return Err(erro(
            Campo::Geral,
            "Este indexador não está disponível para o produto escolhido.",
        ));
    }
    if !p.valor.is_finite() || p.valor <= 0.0 {
        return Err(erro(
            Campo::Valor,
            "O valor inicial precisa ser maior que zero.",
        ));
    }
    if !p.aporte.is_finite() || p.aporte < 0.0 {
        return Err(erro(
            Campo::Aporte,
            "O aporte mensal precisa ser zero ou maior.",
        ));
    }
    for (numero, campo, mensagem) in [
        (
            p.indicadores.cdi,
            Campo::Cdi,
            "O CDI precisa ser maior que −100% ao ano.",
        ),
        (
            p.indicadores.ipca,
            Campo::Ipca,
            "O IPCA precisa ser maior que −100% ao ano.",
        ),
    ] {
        if !numero.is_finite() || numero <= -100.0 {
            return Err(erro(campo, mensagem));
        }
    }
    for (numero, campo, mensagem) in [
        (
            p.indicadores.selic,
            Campo::Selic,
            "A Selic precisa ser zero ou maior.",
        ),
        (
            p.indicadores.tr,
            Campo::Tr,
            "A TR precisa ser zero ou maior.",
        ),
    ] {
        if !numero.is_finite() || numero < 0.0 {
            return Err(erro(campo, mensagem));
        }
    }
    Ok(())
}

fn entrada_parcela(p: &Pedido, valor: f64, dias: u32) -> Entrada {
    let tipo = match p.indexador {
        Indexador::Prefixado | Indexador::Poupanca => Tipo::Prefixado,
        Indexador::Cdi => Tipo::PercentualCdi,
        Indexador::CdiMais | Indexador::SelicMais => Tipo::CdiMais,
        Indexador::IpcaMais => Tipo::IpcaMais,
    };
    Entrada {
        valor,
        dias,
        tipo,
        taxa: p.taxa,
        cdi: if p.indexador == Indexador::SelicMais {
            p.indicadores.selic
        } else {
            p.indicadores.cdi
        },
        ipca: p.indicadores.ipca,
        isento: p.produto.isento(),
    }
}

fn taxa_ano(p: &Pedido) -> Result<f64, Erro> {
    if p.produto == Produto::Poupanca {
        return Ok((1.0 + taxa_poupanca(p.indicadores.selic, p.indicadores.tr)).powi(12) - 1.0);
    }
    Ok(crate::simular(&entrada_parcela(p, p.valor, 1))?.taxa_efetiva)
}

fn bruto_parcela(p: &Pedido, parcela: &Parcela, dia: u32, taxa: f64) -> f64 {
    if dia < parcela.dia {
        return 0.0;
    }
    if p.produto == Produto::Poupanca {
        let meses = parcela
            .aniversarios
            .partition_point(|&aniversario| aniversario <= dia);
        parcela.valor
            * (1.0 + taxa_poupanca(p.indicadores.selic, p.indicadores.tr)).powi(meses as i32)
    } else {
        parcela.valor * (1.0 + taxa).powf(f64::from(dia - parcela.dia) / 365.0)
    }
}

fn impostos(rendimento: f64, dias: u32, isento: bool) -> (f64, f64) {
    if isento {
        return (0.0, 0.0);
    }
    let ganho = rendimento.max(0.0);
    let iof = ganho * tabelas::percentual_iof(dias);
    (iof, (ganho - iof) * tabelas::aliquota_ir(dias))
}

fn custodia(p: &Pedido, agenda: &Agenda, taxa: f64) -> f64 {
    *custodia_diaria(p, agenda, taxa).last().unwrap_or(&0.0)
}

fn custodia_diaria(p: &Pedido, agenda: &Agenda, taxa: f64) -> Vec<f64> {
    let mut custos = vec![0.0; agenda.dias as usize + 1];
    if !p.produto.tesouro() {
        return custos;
    }
    // Estimativa em dias corridos, com saldo pela curva; sem PU/feriados/marcação a mercado.
    let crescimento = (1.0 + taxa).powf(1.0 / 365.0);
    let isencao = if p.produto == Produto::TesouroSelic {
        tabelas::CUSTODIA_ISENCAO_SELIC
    } else {
        0.0
    };
    let mut saldo = p.valor;
    let mut custo = 0.0;
    let mut parcela = 1;
    for dia in 1..=agenda.dias {
        saldo *= crescimento;
        custo += (saldo - isencao).max(0.0) * tabelas::CUSTODIA_ANO / 365.0;
        custos[dia as usize] = custo;
        if parcela < agenda.parcelas.len() && agenda.parcelas[parcela].dia == dia {
            saldo += agenda.parcelas[parcela].valor;
            parcela += 1;
        }
    }
    custos
}

/// Valor de resgate em função do log do fator anual. Usado para equivalência e taxa do fluxo.
fn liquido_por_log(agenda: &Agenda, log: f64, isento: bool) -> f64 {
    agenda
        .parcelas
        .iter()
        .map(|p| {
            let dias = agenda.dias - p.dia;
            let bruto = p.valor * (log * f64::from(dias) / 365.0).exp();
            let (iof, ir) = impostos(bruto - p.valor, dias, isento);
            if bruto.is_infinite() {
                f64::INFINITY
            } else {
                bruto - iof - ir
            }
        })
        .sum()
}

fn log_equivalente(agenda: &Agenda, alvo: f64, isento: bool) -> Option<f64> {
    if !alvo.is_finite() || alvo <= 0.0 {
        return None;
    }
    let mut baixo = -745.0 * 365.0;
    let mut alto = 710.0 * 365.0;
    for _ in 0..150 {
        let meio = (baixo + alto) / 2.0;
        if liquido_por_log(agenda, meio, isento) < alvo {
            baixo = meio;
        } else {
            alto = meio;
        }
    }
    let log = (baixo + alto) / 2.0;
    ((liquido_por_log(agenda, log, isento) - alvo).abs() <= 0.005_f64.max(alvo.abs() * 1e-10))
        .then_some(log)
}

fn resumo(p: &Pedido, agenda: &Agenda, taxa: f64) -> Result<Resumo, Erro> {
    let mut aplicado = 0.0;
    let mut bruto = 0.0;
    let mut iof = 0.0;
    let mut ir = 0.0;
    let mut corrigido = 0.0;
    for parcela in &agenda.parcelas {
        let dias = agenda.dias - parcela.dia;
        let saldo = bruto_parcela(p, parcela, agenda.dias, taxa);
        let (iof_parcela, ir_parcela) = impostos(saldo - parcela.valor, dias, p.produto.isento());
        aplicado += parcela.valor;
        bruto += saldo;
        iof += iof_parcela;
        ir += ir_parcela;
        corrigido +=
            parcela.valor * (1.0 + p.indicadores.ipca / 100.0).powf(f64::from(dias) / 365.0);
    }
    let custodia = custodia(p, agenda, taxa);
    let liquido = bruto - iof - ir - custodia;
    let anos = f64::from(agenda.dias) / 365.0;
    let log = log_equivalente(agenda, liquido, true).ok_or_else(falha_numerica)?;
    let inflacao_periodo = (1.0 + p.indicadores.ipca / 100.0).powf(anos) - 1.0;
    let r = Resumo {
        dias: agenda.dias,
        aplicado,
        bruto,
        rendimento: bruto - aplicado,
        iof,
        ir,
        ir_efetivo: if bruto > aplicado {
            ir / (bruto - aplicado)
        } else {
            0.0
        },
        custodia,
        liquido,
        taxa_efetiva: taxa,
        rentabilidade_periodo: (log * anos).exp_m1(),
        rentabilidade_ano: log.exp_m1(),
        rentabilidade_mes: (log / 12.0).exp_m1(),
        inflacao_periodo,
        ganho_real: liquido / corrigido - 1.0,
        poder_de_compra: liquido / (1.0 + inflacao_periodo),
        cdi_acumulado: (1.0 + p.indicadores.cdi / 100.0).powf(anos) - 1.0,
    };
    let numeros = [
        r.aplicado,
        r.bruto,
        r.rendimento,
        r.iof,
        r.ir,
        r.ir_efetivo,
        r.custodia,
        r.liquido,
        r.taxa_efetiva,
        r.rentabilidade_periodo,
        r.rentabilidade_ano,
        r.rentabilidade_mes,
        r.inflacao_periodo,
        r.ganho_real,
        r.poder_de_compra,
        r.cdi_acumulado,
        corrigido,
    ];
    if numeros.iter().all(|n| n.is_finite()) && corrigido > 0.0 {
        Ok(r)
    } else {
        Err(falha_numerica())
    }
}

fn aviso(p: &Pedido, agenda: &Agenda) -> Option<String> {
    if !matches!(p.produto, Produto::Lci | Produto::Lca) {
        return None;
    }
    let meses = if p.indexador == Indexador::IpcaMais {
        if p.produto == Produto::Lci && p.ipca_mensal {
            tabelas::PRAZO_MINIMO_LCI_INFLACAO_MESES
        } else if p.produto == Produto::Lca {
            tabelas::PRAZO_MINIMO_LCA_INFLACAO_MESES
        } else {
            tabelas::PRAZO_MINIMO_MESES
        }
    } else {
        tabelas::PRAZO_MINIMO_MESES
    };
    if agenda.parcelas.iter().enumerate().any(|(indice, parcela)| {
        let limite = match p.prazo {
            Prazo::Numerico { .. } => prazo_em_dias(meses, Unidade::Meses) as u32,
            Prazo::Datas { inicio, .. } => {
                let data = inicio.mais_meses(indice as u32);
                (data.mais_meses(meses as u32).ordinal() - data.ordinal()) as u32
            }
        };
        agenda.dias - parcela.dia < limite
    }) {
        Some(format!(
            "Prazo mínimo deste produto: {meses} meses. Há parcela com prazo menor; a simulação é apenas ilustrativa."
        ))
    } else {
        None
    }
}

pub fn simular(p: &Pedido) -> Result<Resultado, Erro> {
    validar(p)?;
    let agenda = montar_agenda(p)?;
    let taxa = taxa_ano(p)?;
    let r = resumo(p, &agenda, taxa)?;
    let mut pontos = Vec::new();
    for &dia in &agenda.marcos {
        let aplicado: f64 = agenda
            .parcelas
            .iter()
            .filter(|a| a.dia <= dia)
            .map(|a| a.valor)
            .sum();
        let bruto: f64 = agenda
            .parcelas
            .iter()
            .map(|a| bruto_parcela(p, a, dia, taxa))
            .sum();
        if !aplicado.is_finite() || !bruto.is_finite() {
            return Err(falha_numerica());
        }
        pontos.push(Ponto {
            liquido: 0.0,
            poupanca: 0.0,
            tesouro_selic: 0.0,
            cdb: 0.0,
            dia,
            aplicado,
            bruto,
            rendimento: bruto - aplicado,
        });
    }
    let mut comparacoes = Vec::new();
    for (produto, indexador, taxa) in [
        (Produto::Poupanca, Indexador::Poupanca, 0.0),
        (Produto::TesouroSelic, Indexador::SelicMais, 0.0),
        (Produto::Cdb, Indexador::Cdi, 100.0),
    ] {
        let outro = Pedido {
            produto,
            indexador,
            taxa,
            ..*p
        };
        let liquido = resumo(&outro, &agenda, taxa_ano(&outro)?)?.liquido;
        comparacoes.push(Comparacao {
            produto,
            liquido,
            diferenca: liquido - r.liquido,
        });
    }
    let modelos = [
        *p,
        Pedido {
            produto: Produto::Poupanca,
            indexador: Indexador::Poupanca,
            taxa: 0.0,
            ..*p
        },
        Pedido {
            produto: Produto::TesouroSelic,
            indexador: Indexador::SelicMais,
            taxa: 0.0,
            ..*p
        },
        Pedido {
            produto: Produto::Cdb,
            indexador: Indexador::Cdi,
            taxa: 100.0,
            ..*p
        },
    ];
    for (indice, modelo) in modelos.iter().enumerate() {
        let taxa = taxa_ano(modelo)?;
        let custos = custodia_diaria(modelo, &agenda, taxa);
        for ponto in &mut pontos {
            // Inclui os depósitos realizados até este ponto do cronograma contratado.
            let liquido: f64 = agenda
                .parcelas
                .iter()
                .filter(|a| a.dia <= ponto.dia)
                .map(|a| {
                    let bruto = bruto_parcela(modelo, a, ponto.dia, taxa);
                    let (iof, ir) =
                        impostos(bruto - a.valor, ponto.dia - a.dia, modelo.produto.isento());
                    bruto - iof - ir
                })
                .sum::<f64>()
                - custos[ponto.dia as usize];
            if !liquido.is_finite() {
                return Err(falha_numerica());
            }
            match indice {
                0 => ponto.liquido = liquido,
                1 => ponto.poupanca = liquido,
                2 => ponto.tesouro_selic = liquido,
                _ => ponto.cdb = liquido,
            }
        }
    }
    let equivalente_isento = !p.produto.isento();
    let equivalente_indexador = match p.indexador {
        Indexador::SelicMais | Indexador::Poupanca => Indexador::Cdi,
        indice => indice,
    };
    let equivalente_cdi = equivalente_indexador == Indexador::Cdi;
    let equivalente = log_equivalente(&agenda, r.liquido, equivalente_isento).and_then(|log| {
        let numero = match equivalente_indexador {
            Indexador::Prefixado => log.exp_m1() * 100.0,
            Indexador::CdiMais => (log - (p.indicadores.cdi / 100.0).ln_1p()).exp_m1() * 100.0,
            Indexador::IpcaMais => (log - (p.indicadores.ipca / 100.0).ln_1p()).exp_m1() * 100.0,
            _ => {
                let cdi_dia = ((p.indicadores.cdi / 100.0).ln_1p() / 252.0).exp_m1();
                if cdi_dia == 0.0 {
                    return None;
                }
                (log / 252.0).exp_m1() / cdi_dia * 100.0
            }
        };
        (numero.is_finite()
            && if equivalente_cdi {
                numero > 0.0
            } else {
                numero > -100.0
            })
        .then_some(numero)
    });
    Ok(Resultado {
        resumo: r,
        pontos,
        comparacoes,
        aviso: aviso(p, &agenda),
        equivalente,
        equivalente_cdi,
        equivalente_indexador,
        equivalente_isento,
    })
}

#[cfg(test)]
mod testes {
    use super::*;
    fn pedido() -> Pedido {
        Pedido {
            produto: Produto::Cdb,
            indexador: Indexador::Prefixado,
            valor: 10000.0,
            aporte: 0.0,
            prazo: Prazo::Numerico {
                numero: 12.0,
                unidade: Unidade::Meses,
            },
            taxa: 12.0,
            indicadores: Indicadores {
                cdi: 13.65,
                ipca: 4.5,
                selic: 15.0,
                tr: 0.0,
            },
            ipca_mensal: true,
        }
    }
    fn centavo(a: f64, b: f64) {
        assert!((a - b).abs() < 0.01, "obtido {a}, esperado {b}");
    }
    #[test]
    fn casos_l_e_m_corrigidos_com_autorizacao() {
        for (meses, valor, aporte, aplicado, bruto, ir, liquido) in [
            (12.0, 1000.0, 100.0, 2100.0, 2284.63, 34.29, 2250.35),
            (24.0, 5000.0, 500.0, 16500.0, 19177.12, 446.58, 18730.55),
        ] {
            let p = Pedido {
                valor,
                aporte,
                prazo: Prazo::Numerico {
                    numero: meses,
                    unidade: Unidade::Meses,
                },
                ..pedido()
            };
            let r = simular(&p).unwrap().resumo;
            centavo(r.aplicado, aplicado);
            centavo(r.bruto, bruto);
            centavo(r.ir, ir);
            centavo(r.liquido, liquido);
            assert_eq!(r.iof, 0.0);
        }
    }
    #[test]
    fn casos_n_o_p_e_limiar_da_poupanca() {
        for (selic, tr, esperado) in [
            (15.0, 0.0, 10616.78),
            (15.0, 0.1, 10744.88),
            (8.0, 0.0, 10560.0),
            (8.5, 0.0, 10595.0),
        ] {
            let mut p = Pedido {
                produto: Produto::Poupanca,
                indexador: Indexador::Poupanca,
                ..pedido()
            };
            p.indicadores.selic = selic;
            p.indicadores.tr = tr;
            let r = simular(&p).unwrap().resumo;
            centavo(r.bruto, esperado);
            assert_eq!(r.ir, 0.0);
            assert_eq!(r.custodia, 0.0);
        }
    }
    #[test]
    fn cada_parcela_tem_seu_imposto() {
        let p = Pedido {
            valor: 1000.0,
            aporte: 100.0,
            ..pedido()
        };
        let agenda = montar_agenda(&p).unwrap();
        assert_eq!(
            agenda
                .parcelas
                .iter()
                .map(|a| agenda.dias - a.dia)
                .collect::<Vec<_>>(),
            [365, 335, 304, 274, 243, 213, 182, 152, 122, 91, 61, 30]
        );
        let esperado: f64 = agenda
            .parcelas
            .iter()
            .map(|a| {
                crate::simular(&entrada_parcela(&p, a.valor, agenda.dias - a.dia))
                    .unwrap()
                    .ir
            })
            .sum();
        centavo(simular(&p).unwrap().resumo.ir, esperado);
    }
    #[test]
    fn custodia_constante_e_isencao_agregada() {
        for (produto, valor, esperado) in [
            (Produto::TesouroSelic, 9000.0, 0.0),
            (Produto::TesouroSelic, 20000.0, 20.0),
            (Produto::TesouroPrefixado, 10000.0, 20.0),
        ] {
            let mut p = Pedido {
                produto,
                indexador: if produto == Produto::TesouroSelic {
                    Indexador::SelicMais
                } else {
                    Indexador::Prefixado
                },
                valor,
                taxa: 0.0,
                ..pedido()
            };
            p.indicadores.selic = 0.0;
            let r = simular(&p).unwrap().resumo;
            centavo(r.custodia, esperado);
            centavo(r.liquido, valor - esperado);
        }
        let p = Pedido {
            produto: Produto::TesouroSelic,
            indexador: Indexador::SelicMais,
            valor: 9000.0,
            aporte: 2000.0,
            taxa: 0.0,
            ..pedido()
        };
        assert!(simular(&p).unwrap().resumo.custodia > 0.0);
    }
    #[test]
    fn custodia_nao_reduz_base_de_ir() {
        let cdb = simular(&pedido()).unwrap().resumo;
        let tesouro = simular(&Pedido {
            produto: Produto::TesouroPrefixado,
            ..pedido()
        })
        .unwrap()
        .resumo;
        centavo(cdb.ir, tesouro.ir);
        centavo(cdb.liquido - tesouro.liquido, tesouro.custodia);
    }
    #[test]
    fn equivalencia_90_cdi_e_fluxo_de_aportes() {
        let p = Pedido {
            produto: Produto::Lci,
            indexador: Indexador::Cdi,
            taxa: 90.0,
            ..pedido()
        };
        let r = simular(&p).unwrap();
        assert!((r.equivalente.unwrap() - 107.83264).abs() < 0.0001);
        for aporte in [0.0, 100.0] {
            let p = Pedido { aporte, ..p };
            let r = simular(&p).unwrap();
            let cdb = simular(&Pedido {
                produto: Produto::Cdb,
                taxa: r.equivalente.unwrap(),
                ..p
            })
            .unwrap();
            centavo(cdb.resumo.liquido, r.resumo.liquido);
        }
    }
    #[test]
    fn equivalencia_preserva_indexador_e_iguala_liquido_com_aportes() {
        for (indexador, taxa) in [
            (Indexador::Prefixado, 12.0),
            (Indexador::Cdi, 110.0),
            (Indexador::CdiMais, 2.0),
            (Indexador::IpcaMais, 6.0),
        ] {
            for produto in [Produto::Cdb, Produto::Debenture] {
                if !produto.permite(indexador) {
                    continue;
                }
                for aporte in [0.0, 500.0] {
                    let p = Pedido {
                        produto,
                        indexador,
                        taxa,
                        aporte,
                        ..pedido()
                    };
                    let r = simular(&p).unwrap();
                    assert_eq!(r.equivalente_indexador, indexador);
                    // A debênture serve como fluxo isento matemático, inclusive para CDI + taxa.
                    let destino = if produto.isento() {
                        Produto::Cdb
                    } else if indexador == Indexador::CdiMais {
                        Produto::Debenture
                    } else {
                        Produto::Lci
                    };
                    let convertido = simular(&Pedido {
                        produto: destino,
                        taxa: r.equivalente.unwrap(),
                        ..p
                    })
                    .unwrap();
                    centavo(convertido.resumo.liquido, r.resumo.liquido);
                }
            }
        }
        let r = simular(&pedido()).unwrap();
        assert!((r.equivalente.unwrap() - 9.9).abs() < 1e-9);
    }
    #[test]
    fn equivalencia_selic_usa_cdi_e_considera_custodia() {
        let p = Pedido {
            produto: Produto::TesouroSelic,
            indexador: Indexador::SelicMais,
            taxa: 0.0,
            valor: 20000.0,
            aporte: 500.0,
            ..pedido()
        };
        let r = simular(&p).unwrap();
        assert_eq!(r.equivalente_indexador, Indexador::Cdi);
        let isento = simular(&Pedido {
            produto: Produto::Lci,
            indexador: Indexador::Cdi,
            taxa: r.equivalente.unwrap(),
            ..p
        })
        .unwrap();
        centavo(isento.resumo.liquido, r.resumo.liquido);
    }
    #[test]
    fn calendario_poupanca_nao_rende_fracao_de_mes() {
        let inicio = Data::ler("2026-01-29").unwrap();
        let mut p = Pedido {
            produto: Produto::Poupanca,
            indexador: Indexador::Poupanca,
            prazo: Prazo::Datas {
                inicio,
                fim: Data::ler("2026-02-28").unwrap(),
            },
            ..pedido()
        };
        centavo(simular(&p).unwrap().resumo.bruto, 10000.0);
        p.prazo = Prazo::Datas {
            inicio,
            fim: Data::ler("2026-03-01").unwrap(),
        };
        centavo(simular(&p).unwrap().resumo.bruto, 10050.0);
    }
    #[test]
    fn datas_e_prazo_minimo_de_cada_parcela() {
        let inicio = Data::ler("2026-01-31").unwrap();
        let p = Pedido {
            aporte: 100.0,
            prazo: Prazo::Datas {
                inicio,
                fim: Data::ler("2026-04-30").unwrap(),
            },
            ..pedido()
        };
        assert_eq!(
            montar_agenda(&p)
                .unwrap()
                .parcelas
                .iter()
                .map(|p| p.dia)
                .collect::<Vec<_>>(),
            [0, 28, 59]
        );
        for (produto, meses, aviso) in [
            (Produto::Lci, 24.0, true),
            (Produto::Lca, 24.0, false),
            (Produto::Lci, 36.0, false),
        ] {
            let p = Pedido {
                produto,
                indexador: Indexador::IpcaMais,
                taxa: 6.0,
                prazo: Prazo::Numerico {
                    numero: meses,
                    unidade: Unidade::Meses,
                },
                ..pedido()
            };
            assert_eq!(simular(&p).unwrap().aviso.is_some(), aviso);
        }
    }
    #[test]
    fn serie_termina_no_resultado_e_taxas_respeitam_os_fluxos() {
        let p = Pedido {
            aporte: 100.0,
            ..pedido()
        };
        let r = simular(&p).unwrap();
        let ultimo = r.pontos.last().unwrap();
        centavo(ultimo.bruto, r.resumo.bruto);
        centavo(ultimo.aplicado, r.resumo.aplicado);
        let agenda = montar_agenda(&p).unwrap();
        centavo(
            liquido_por_log(&agenda, (r.resumo.rentabilidade_ano).ln_1p(), true),
            r.resumo.liquido,
        );
        assert!(
            ((1.0 + r.resumo.rentabilidade_mes).powi(12) - 1.0 - r.resumo.rentabilidade_ano).abs()
                < 1e-10
        );
    }
    #[test]
    fn recusa_aporte_em_dias_e_meses_fracionados() {
        for (numero, unidade) in [(365.0, Unidade::Dias), (1.5, Unidade::Meses)] {
            assert!(
                simular(&Pedido {
                    aporte: 100.0,
                    prazo: Prazo::Numerico { numero, unidade },
                    ..pedido()
                })
                .is_err()
            );
        }
        assert!(
            simular(&Pedido {
                aporte: -1.0,
                ..pedido()
            })
            .is_err()
        );
        assert!(
            simular(&Pedido {
                produto: Produto::Lci,
                indexador: Indexador::CdiMais,
                ..pedido()
            })
            .is_err()
        );
    }

    #[test]
    fn atualizacao_anual_lci_e_aniversario_exato_no_calendario() {
        let inicio = Data::ler("2026-01-01").unwrap();
        let p = Pedido {
            produto: Produto::Lci,
            indexador: Indexador::IpcaMais,
            taxa: 6.0,
            ipca_mensal: false,
            prazo: Prazo::Datas {
                inicio,
                fim: Data::ler("2026-07-01").unwrap(),
            },
            ..pedido()
        };
        assert!(simular(&p).unwrap().aviso.is_none());
        let antes = Pedido {
            prazo: Prazo::Datas {
                inicio,
                fim: Data::ler("2026-06-30").unwrap(),
            },
            ..p
        };
        assert!(simular(&antes).unwrap().aviso.is_some());
    }

    #[test]
    fn arredonda_remuneracao_adicional_conforme_circular_bcb() {
        assert!((taxa_poupanca(8.0, 0.0) - 0.004551).abs() < 1e-12);
        assert!((taxa_poupanca(15.0, 0.1) - 0.006005).abs() < 1e-12);
    }

    #[test]
    fn aporte_recente_em_datas_tem_iof_e_inflacao_proprios() {
        let p = Pedido {
            valor: 1000.0,
            aporte: 100.0,
            prazo: Prazo::Datas {
                inicio: Data::ler("2026-01-01").unwrap(),
                fim: Data::ler("2026-02-02").unwrap(),
            },
            ..pedido()
        };
        let r = simular(&p).unwrap().resumo;
        let inicial = crate::simular(&entrada_parcela(&p, 1000.0, 32)).unwrap();
        let aporte = crate::simular(&entrada_parcela(&p, 100.0, 1)).unwrap();
        centavo(r.iof, aporte.iof);
        centavo(r.liquido, inicial.liquido + aporte.liquido);
        let aplicado_corrigido =
            1000.0 * 1.045_f64.powf(32.0 / 365.0) + 100.0 * 1.045_f64.powf(1.0 / 365.0);
        assert!((r.ganho_real - (r.liquido / aplicado_corrigido - 1.0)).abs() < 1e-12);
    }

    #[test]
    fn zero_cdi_nao_inventa_equivalencia_e_deflacao_e_perda_sao_finitas() {
        let mut p = pedido();
        p.indicadores.cdi = 0.0;
        assert!(simular(&p).unwrap().equivalente.is_some());
        assert!(
            simular(&Pedido {
                indexador: Indexador::Cdi,
                taxa: 100.0,
                ..p
            })
            .unwrap()
            .equivalente
            .is_none()
        );
        p.taxa = -5.0;
        p.indicadores.ipca = -2.0;
        let r = simular(&p).unwrap().resumo;
        assert!(r.rendimento < 0.0 && r.inflacao_periodo < 0.0);
        assert_eq!(r.ir, 0.0);
        assert_eq!(r.iof, 0.0);
        assert!(r.rentabilidade_ano.is_finite());
    }

    #[test]
    fn cada_indicador_invalido_identifica_seu_campo() {
        for (campo, n) in [
            (Campo::Cdi, -100.0),
            (Campo::Ipca, f64::NAN),
            (Campo::Selic, -1.0),
            (Campo::Tr, f64::INFINITY),
        ] {
            let mut p = pedido();
            match campo {
                Campo::Cdi => p.indicadores.cdi = n,
                Campo::Ipca => p.indicadores.ipca = n,
                Campo::Selic => p.indicadores.selic = n,
                _ => p.indicadores.tr = n,
            }
            assert_eq!(simular(&p).unwrap_err().campo, campo);
        }
        assert!(
            simular(&Pedido {
                valor: 0.0,
                ..pedido()
            })
            .is_err()
        );
        assert!(
            simular(&Pedido {
                aporte: f64::INFINITY,
                ..pedido()
            })
            .is_err()
        );
    }

    #[test]
    fn curvas_liquidas_conferem_com_os_resultados_finais() {
        for aporte in [0.0, 100.0] {
            let r = simular(&Pedido {
                aporte,
                produto: Produto::TesouroPrefixado,
                ..pedido()
            })
            .unwrap();
            let inicio = &r.pontos[0];
            for valor in [
                inicio.liquido,
                inicio.poupanca,
                inicio.tesouro_selic,
                inicio.cdb,
            ] {
                centavo(valor, 10000.0);
            }
            let fim = r.pontos.last().unwrap();
            centavo(fim.liquido, r.resumo.liquido);
            for (valor, comparacao) in [fim.poupanca, fim.tesouro_selic, fim.cdb]
                .into_iter()
                .zip(&r.comparacoes)
            {
                centavo(valor, comparacao.liquido);
            }
            assert!(fim.liquido < fim.bruto);
        }
    }

    #[test]
    fn ponto_intermediario_sem_aporte_equivale_ao_mesmo_prazo() {
        let p = pedido();
        let r = simular(&p).unwrap();
        let meio = &r.pontos[6];
        let curto = simular(&Pedido {
            prazo: Prazo::Numerico {
                numero: f64::from(meio.dia),
                unidade: Unidade::Dias,
            },
            ..p
        })
        .unwrap();
        centavo(meio.liquido, curto.resumo.liquido);
        centavo(meio.tesouro_selic, curto.comparacoes[1].liquido);
    }
}
