//! Cálculo y validación de arqueo / cierre de caja.

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum CajaError {
    #[error("el monto inicial no puede ser negativo")]
    MontoInicialInvalido,
    #[error("el monto real no puede ser negativo")]
    MontoRealInvalido,
}

/// Monto que debería haber en caja al cierre.
pub fn calcular_monto_esperado(
    monto_inicial: f64,
    ventas_efectivo: f64,
    ingresos: f64,
    egresos: f64,
) -> f64 {
    monto_inicial + ventas_efectivo + ingresos - egresos
}

/// Diferencia entre lo contado y lo esperado (positiva = sobrante).
pub fn calcular_diferencia(monto_esperado: f64, monto_real: f64) -> f64 {
    monto_real - monto_esperado
}

pub fn validar_cierre(monto_inicial: f64, monto_real: f64) -> Result<(), CajaError> {
    if monto_inicial < 0.0 {
        return Err(CajaError::MontoInicialInvalido);
    }
    if monto_real < 0.0 {
        return Err(CajaError::MontoRealInvalido);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calcula_esperado_y_diferencia() {
        let esperado = calcular_monto_esperado(100.0, 250.0, 20.0, 30.0);
        assert!((esperado - 340.0).abs() < f64::EPSILON);
        assert!((calcular_diferencia(esperado, 335.0) + 5.0).abs() < f64::EPSILON);
    }

    #[test]
    fn rechaza_montos_negativos() {
        assert_eq!(
            validar_cierre(-1.0, 0.0),
            Err(CajaError::MontoInicialInvalido)
        );
        assert_eq!(validar_cierre(0.0, -1.0), Err(CajaError::MontoRealInvalido));
    }
}
