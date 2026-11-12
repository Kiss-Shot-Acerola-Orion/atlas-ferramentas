//! Camada fina entre o motor e a interface. Aqui NÃO há conta nenhuma:
//! cada função só repassa a chamada ao `motor`.

use wasm_bindgen::prelude::*;

/// PROVISÓRIO (Fase 0): repassa a soma do motor para o JavaScript.
#[wasm_bindgen]
pub fn exemplo_soma(a: f64, b: f64) -> f64 {
    motor::exemplo_soma(a, b)
}
