//! Motor de cálculo do Atlas Ferramentas.
//!
//! Quem escreve aqui é o Claude; o Lima confere os números.
//! Todo cálculo deste motor tem teste automático.

pub mod calendario;
pub mod carteira;
mod formulario;
mod renda_fixa;
pub mod tabelas;

pub use formulario::{Formulario, ler_formulario, ler_numero, ler_prazo};
pub use renda_fixa::{
    Campo, Entrada, Erro, PRAZO_MAXIMO_DIAS, Resultado, Tipo, Unidade, prazo_em_dias, simular,
};
