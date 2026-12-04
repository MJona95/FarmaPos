//! FEFO (First Expired, First Out): descuenta del lote más próximo a vencer.

#[derive(Debug, Clone)]
pub struct LoteDisponible {
    pub lote_id: i64,
    pub cantidad_actual: i64,
    /// Fecha ISO-8601 (`YYYY-MM-DD`), ordenable lexicográficamente.
    pub fecha_vencimiento: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asignacion {
    pub lote_id: i64,
    pub cantidad: i64,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum FefoError {
    #[error("la cantidad solicitada debe ser mayor que cero")]
    CantidadInvalida,
    #[error("stock insuficiente: solicitado {solicitado}, disponible {disponible}")]
    StockInsuficiente { solicitado: i64, disponible: i64 },
}

/// Reparte `cantidad_requerida` entre los lotes disponibles, consumiendo primero
/// los que vencen antes. Devuelve una asignación por lote usado.
pub fn asignar_fefo(
    lotes: &[LoteDisponible],
    cantidad_requerida: i64,
) -> Result<Vec<Asignacion>, FefoError> {
    if cantidad_requerida <= 0 {
        return Err(FefoError::CantidadInvalida);
    }

    let disponible: i64 = lotes
        .iter()
        .filter(|l| l.cantidad_actual > 0)
        .map(|l| l.cantidad_actual)
        .sum();

    if disponible < cantidad_requerida {
        return Err(FefoError::StockInsuficiente {
            solicitado: cantidad_requerida,
            disponible,
        });
    }

    let mut ordenados: Vec<&LoteDisponible> =
        lotes.iter().filter(|l| l.cantidad_actual > 0).collect();
    ordenados.sort_by(|a, b| a.fecha_vencimiento.cmp(&b.fecha_vencimiento));

    let mut restante = cantidad_requerida;
    let mut asignaciones = Vec::new();

    for lote in ordenados {
        if restante == 0 {
            break;
        }
        let tomar = lote.cantidad_actual.min(restante);
        asignaciones.push(Asignacion {
            lote_id: lote.lote_id,
            cantidad: tomar,
        });
        restante -= tomar;
    }

    Ok(asignaciones)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lote(id: i64, cantidad: i64, vence: &str) -> LoteDisponible {
        LoteDisponible {
            lote_id: id,
            cantidad_actual: cantidad,
            fecha_vencimiento: vence.to_string(),
        }
    }

    #[test]
    fn consume_primero_el_que_vence_antes() {
        let lotes = vec![
            lote(1, 5, "2027-12-31"),
            lote(2, 3, "2026-01-31"),
            lote(3, 10, "2026-06-30"),
        ];

        let asignaciones = asignar_fefo(&lotes, 10).unwrap();

        assert_eq!(
            asignaciones,
            vec![
                Asignacion {
                    lote_id: 2,
                    cantidad: 3
                },
                Asignacion {
                    lote_id: 3,
                    cantidad: 7
                },
            ]
        );
    }

    #[test]
    fn falla_si_no_hay_stock_suficiente() {
        let lotes = vec![lote(1, 2, "2026-01-31")];
        let err = asignar_fefo(&lotes, 5).unwrap_err();
        assert_eq!(
            err,
            FefoError::StockInsuficiente {
                solicitado: 5,
                disponible: 2
            }
        );
    }

    #[test]
    fn ignora_lotes_vacios() {
        let lotes = vec![lote(1, 0, "2026-01-31"), lote(2, 4, "2027-01-31")];
        let asignaciones = asignar_fefo(&lotes, 4).unwrap();
        assert_eq!(
            asignaciones,
            vec![Asignacion {
                lote_id: 2,
                cantidad: 4
            }]
        );
    }
}
