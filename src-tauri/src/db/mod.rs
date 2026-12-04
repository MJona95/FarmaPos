//! Capa de persistencia local en SQLite.
//!
//! Provee un pool de conexiones (`r2d2`) configurado para un POS de mostrador
//! (WAL, foreign keys, busy timeout) y aplica automáticamente las migraciones
//! embebidas en `migrations/`.

pub mod caja_repo;
pub mod compras_repo;
pub mod config_repo;
pub mod farmacos_repo;
pub mod inventario_repo;
pub mod reportes_repo;
pub mod sync_repo;
pub mod usuarios_repo;
pub mod ventas_repo;

use std::path::Path;

use r2d2::Pool;
use r2d2_sqlite::SqliteConnectionManager;

use crate::error::AppResult;

pub type DbPool = Pool<SqliteConnectionManager>;

/// Migraciones embebidas en el binario. El orden importa.
const MIGRATIONS: &[(&str, &str)] = &[
    ("001_init", include_str!("../../migrations/001_init.sql")),
    (
        "002_sync_queue",
        include_str!("../../migrations/002_sync_queue.sql"),
    ),
    (
        "003_config",
        include_str!("../../migrations/003_config.sql"),
    ),
    (
        "004_usuarios",
        include_str!("../../migrations/004_usuarios.sql"),
    ),
    (
        "005_farmacos",
        include_str!("../../migrations/005_farmacos.sql"),
    ),
];

/// Abre (o crea) la base de datos en `db_path`, configura el pool y aplica las
/// migraciones pendientes.
pub fn init(db_path: &Path) -> AppResult<DbPool> {
    if let Some(parent) = db_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let manager = SqliteConnectionManager::file(db_path).with_init(|conn| {
        conn.execute_batch(
            "PRAGMA foreign_keys = ON;\n\
             PRAGMA journal_mode = WAL;\n\
             PRAGMA synchronous = NORMAL;\n\
             PRAGMA busy_timeout = 5000;",
        )
    });

    let pool = Pool::builder().max_size(8).build(manager)?;
    run_migrations(&pool)?;
    Ok(pool)
}

/// Aplica las migraciones no registradas en `schema_migrations` dentro de una
/// única transacción.
fn run_migrations(pool: &DbPool) -> AppResult<()> {
    let mut conn = pool.get()?;

    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version    TEXT PRIMARY KEY,
            applied_at TEXT NOT NULL DEFAULT (datetime('now'))
        );",
    )?;

    let tx = conn.transaction()?;
    for (version, sql) in MIGRATIONS {
        let applied: i64 = tx.query_row(
            "SELECT COUNT(*) FROM schema_migrations WHERE version = ?1",
            [version],
            |row| row.get(0),
        )?;

        if applied == 0 {
            tx.execute_batch(sql)?;
            tx.execute(
                "INSERT INTO schema_migrations (version) VALUES (?1)",
                [version],
            )?;
        }
    }
    tx.commit()?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{
        AbrirCajaInput, ComponenteInput, CompraInput, CompraItemInput, FarmacoInput,
        MedicamentoInput, MovimientoCajaInput, VentaInput, VentaItemInput,
    };
    use chrono::Local;

    fn medicamento_input() -> MedicamentoInput {
        MedicamentoInput {
            codigo_barras: Some("7501234567890".into()),
            nombre: "Paracetamol 500mg".into(),
            principio_activo: Some("Paracetamol".into()),
            presentacion: Some("Caja x 20".into()),
            concentracion: Some("500mg".into()),
            laboratorio: Some("Genérico".into()),
            proveedor_id: None,
            precio_compra: Some(2.0),
            precio_venta: Some(5.0),
            stock_minimo: Some(5),
            requiere_receta: Some(false),
            activo: Some(true),
            componentes: Vec::new(),
        }
    }

    #[test]
    fn flujo_compra_venta_fefo_y_sync() {
        let dir = std::env::temp_dir().join(format!("farmacia_pos_test_{}", uuid::Uuid::new_v4()));
        let db_path = dir.join("test.db");

        let pool = init(&db_path).expect("inicializar db");

        // Catálogo
        let med = inventario_repo::crear_medicamento(&pool, &medicamento_input()).unwrap();
        assert_eq!(med.stock_actual, 0);

        // Recepción de compra con dos lotes (uno vence antes)
        let compra = compras_repo::registrar_compra(
            &pool,
            &CompraInput {
                proveedor_id: None,
                numero_factura: Some("F-001".into()),
                fecha: Some("2026-01-01".into()),
                impuesto: 0.0,
                notas: None,
                items: vec![
                    CompraItemInput {
                        medicamento_id: med.id,
                        cantidad: 10,
                        costo_unitario: 2.0,
                        lote_codigo: Some("L-VIEJO".into()),
                        fecha_vencimiento: "2026-06-30".into(),
                    },
                    CompraItemInput {
                        medicamento_id: med.id,
                        cantidad: 10,
                        costo_unitario: 2.0,
                        lote_codigo: Some("L-NUEVO".into()),
                        fecha_vencimiento: "2027-06-30".into(),
                    },
                ],
            },
            None,
        )
        .unwrap();
        assert_eq!(compra.items.len(), 2);
        assert!((compra.compra.total - 40.0).abs() < 1e-9);

        // Venta de 12 unidades: debe agotar el lote que vence antes (10) y
        // tomar 2 del siguiente.
        let venta = ventas_repo::registrar_venta(
            &pool,
            &VentaInput {
                metodo_pago: "efectivo".into(),
                monto_recibido: 100.0,
                descuento: 0.0,
                impuesto: 0.0,
                caja_sesion_id: None,
                items: vec![VentaItemInput {
                    medicamento_id: med.id,
                    cantidad: 12,
                    descuento: 0.0,
                    precio_unitario: None,
                }],
            },
            None,
        )
        .unwrap();

        assert!((venta.venta.total - 60.0).abs() < 1e-9);
        assert!((venta.venta.cambio - 40.0).abs() < 1e-9);

        let lotes = inventario_repo::listar_lotes(&pool, med.id).unwrap();
        assert_eq!(lotes.len(), 2);
        assert_eq!(lotes[0].codigo_lote.as_deref(), Some("L-VIEJO"));
        assert_eq!(lotes[0].cantidad_actual, 0);
        assert_eq!(lotes[1].cantidad_actual, 8);

        let actualizado = inventario_repo::obtener_medicamento(&pool, med.id).unwrap();
        assert_eq!(actualizado.stock_actual, 8);

        // Se encolaron: medicamento, compra y venta.
        let estado = sync_repo::status(&pool).unwrap();
        assert_eq!(estado.pending, 3);
        assert_eq!(estado.error, 0);

        // Reportes
        let hoy = Local::now().format("%Y-%m-%d").to_string();

        let reporte_ventas = reportes_repo::reporte_ventas(&pool, &hoy, &hoy).unwrap();
        assert_eq!(reporte_ventas.cantidad_tickets, 1);
        assert!((reporte_ventas.total_ventas - 60.0).abs() < 1e-9);
        assert_eq!(reporte_ventas.top_productos.len(), 1);
        assert_eq!(reporte_ventas.top_productos[0].cantidad, 12);

        let reporte_inventario = reportes_repo::reporte_inventario(&pool).unwrap();
        assert_eq!(reporte_inventario.resumen.total_items, 1);
        assert_eq!(reporte_inventario.resumen.total_unidades, 8);
        assert!((reporte_inventario.resumen.valor_costo - 16.0).abs() < 1e-9);

        let reporte_vencimientos = reportes_repo::reporte_vencimientos(&pool, 400).unwrap();
        assert_eq!(reporte_vencimientos.items.len(), 1);
        assert_eq!(reporte_vencimientos.items[0].cantidad_actual, 8);

        drop(pool);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn flujo_farmacos_y_composicion() {
        let dir =
            std::env::temp_dir().join(format!("farmacia_farmacos_test_{}", uuid::Uuid::new_v4()));
        let db_path = dir.join("test.db");
        let pool = init(&db_path).expect("inicializar db");

        let paracetamol = farmacos_repo::crear(
            &pool,
            &FarmacoInput {
                nombre: "Paracetamol".into(),
                concentracion_referencia: Some("500 mg".into()),
                descripcion: None,
                activo: Some(true),
            },
        )
        .expect("crear paracetamol");

        let cafeina = farmacos_repo::crear(
            &pool,
            &FarmacoInput {
                nombre: "Cafeína".into(),
                concentracion_referencia: Some("65 mg".into()),
                descripcion: None,
                activo: Some(true),
            },
        )
        .expect("crear cafeína");

        let mut input = medicamento_input();
        input.nombre = "Analgésico compuesto".into();
        input.principio_activo = None;
        input.concentracion = None;
        input.componentes = vec![
            ComponenteInput {
                farmaco_id: paracetamol.id,
                concentracion: "500 mg".into(),
            },
            ComponenteInput {
                farmaco_id: cafeina.id,
                concentracion: "65 mg".into(),
            },
        ];

        let med = inventario_repo::crear_medicamento(&pool, &input).expect("crear medicamento");
        assert_eq!(med.componentes.len(), 2);
        assert_eq!(
            med.principio_activo.as_deref(),
            Some("Paracetamol + Cafeína")
        );
        assert_eq!(med.concentracion.as_deref(), Some("500 mg + 65 mg"));

        let encontrados =
            inventario_repo::listar_medicamentos(&pool, Some("Cafeína"), true).expect("buscar");
        assert_eq!(encontrados.len(), 1);
        assert_eq!(encontrados[0].id, med.id);
        assert_eq!(encontrados[0].componentes.len(), 2);

        farmacos_repo::actualizar(
            &pool,
            cafeina.id,
            &FarmacoInput {
                nombre: "Cafeína".into(),
                concentracion_referencia: Some("65 mg".into()),
                descripcion: None,
                activo: Some(false),
            },
        )
        .expect("desactivar cafeína");

        let con_inactivo = inventario_repo::actualizar_medicamento(&pool, med.id, &input)
            .expect("mantener inactivo");
        assert_eq!(con_inactivo.componentes.len(), 2);

        input.componentes = vec![ComponenteInput {
            farmaco_id: paracetamol.id,
            concentracion: "1 g".into(),
        }];
        let actualizado =
            inventario_repo::actualizar_medicamento(&pool, med.id, &input).expect("actualizar");
        assert_eq!(actualizado.componentes.len(), 1);
        assert_eq!(actualizado.concentracion.as_deref(), Some("1 g"));

        input.nombre = "Nuevo con inactivo".into();
        input.codigo_barras = None;
        input.componentes = vec![
            ComponenteInput {
                farmaco_id: paracetamol.id,
                concentracion: "500 mg".into(),
            },
            ComponenteInput {
                farmaco_id: cafeina.id,
                concentracion: "65 mg".into(),
            },
        ];
        assert!(inventario_repo::crear_medicamento(&pool, &input).is_err());

        let farmacos = farmacos_repo::listar(&pool, Some("para"), true).expect("listar");
        assert_eq!(farmacos.len(), 1);
        assert_eq!(farmacos[0].nombre, "Paracetamol");

        let mut legado = medicamento_input();
        legado.nombre = "Solo legado".into();
        legado.codigo_barras = Some("LEGADO-1".into());
        let legado = inventario_repo::crear_medicamento(&pool, &legado).expect("crear legado");
        assert_eq!(legado.componentes.len(), 0);
        assert_eq!(legado.principio_activo.as_deref(), Some("Paracetamol"));
        assert_eq!(legado.concentracion.as_deref(), Some("500mg"));

        drop(pool);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn flujo_caja_arqueo() {
        let dir = std::env::temp_dir().join(format!("farmacia_caja_test_{}", uuid::Uuid::new_v4()));
        let db_path = dir.join("test.db");
        let pool = init(&db_path).expect("inicializar db");

        let caja = caja_repo::abrir(
            &pool,
            &AbrirCajaInput {
                monto_inicial: 100.0,
                notas: Some("turno mañana".into()),
            },
            None,
        )
        .unwrap();
        assert_eq!(caja.estado, "abierta");

        // No se permite abrir dos cajas a la vez.
        assert!(
            caja_repo::abrir(
                &pool,
                &AbrirCajaInput {
                    monto_inicial: 50.0,
                    notas: None,
                },
                None,
            )
            .is_err()
        );

        caja_repo::registrar_movimiento(
            &pool,
            &MovimientoCajaInput {
                caja_sesion_id: caja.id,
                tipo: "ingreso".into(),
                monto: 20.0,
                descripcion: Some("fondo adicional".into()),
                referencia: None,
            },
        )
        .unwrap();
        caja_repo::registrar_movimiento(
            &pool,
            &MovimientoCajaInput {
                caja_sesion_id: caja.id,
                tipo: "egreso".into(),
                monto: 5.0,
                descripcion: Some("gasto".into()),
                referencia: None,
            },
        )
        .unwrap();

        let cerrada = caja_repo::cerrar(&pool, caja.id, 115.0).unwrap();
        assert_eq!(cerrada.estado, "cerrada");
        assert!((cerrada.monto_esperado - 115.0).abs() < 1e-9);
        assert!(cerrada.diferencia.unwrap().abs() < 1e-9);

        let hoy = Local::now().format("%Y-%m-%d").to_string();
        let reporte = caja_repo::reporte(&pool, &hoy, &hoy).unwrap();
        assert_eq!(reporte.sesiones.len(), 1);
        assert!((reporte.total_ingresos - 20.0).abs() < 1e-9);
        assert!((reporte.total_egresos - 5.0).abs() < 1e-9);

        drop(pool);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn autentica_admin_inicial() {
        let dir = std::env::temp_dir().join(format!("farmacia_auth_test_{}", uuid::Uuid::new_v4()));
        let db_path = dir.join("test.db");
        let pool = init(&db_path).expect("inicializar db");

        usuarios_repo::seed_admin(&pool).expect("crear admin");

        let admin = usuarios_repo::verificar(&pool, "admin", "admin")
            .expect("verificar admin")
            .expect("admin existe");
        assert_eq!(admin.rol, "admin");
        assert_eq!(admin.usuario, "admin");

        assert!(
            usuarios_repo::verificar(&pool, "admin", "incorrecta")
                .expect("verificar incorrecta")
                .is_none()
        );
        assert!(
            usuarios_repo::verificar(&pool, "nadie", "admin")
                .expect("verificar inexistente")
                .is_none()
        );

        let usuarios = usuarios_repo::listar(&pool).expect("listar");
        assert_eq!(usuarios.len(), 1);

        drop(pool);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
