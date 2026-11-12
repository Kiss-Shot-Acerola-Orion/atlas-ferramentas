//! Motor de cálculo do Atlas Ferramentas.
//!
//! Esta pasta (`motor/src`) é do Lima. Quem escreve aqui é ele.

/// PROVISÓRIO: exemplo da Fase 0 só para provar o caminho motor -> WASM -> tela.
/// Apague e substitua pelas funções reais a partir da Fase 1.
pub fn exemplo_soma(a: f64, b: f64) -> f64 {
    a + b
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn soma_dois_numeros() {
        assert_eq!(exemplo_soma(2.0, 3.0), 5.0);
    }
}
