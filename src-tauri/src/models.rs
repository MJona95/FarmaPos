//! Contratos de datos compartidos entre la capa de persistencia, los comandos
//! expuestos al frontend y (en el futuro) la API remota.

use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------
// Proveedores
// ---------------------------------------------------------------------------
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Proveedor {
    pub id: i64,
    pub nombre: String,
    pub identificacion: Option<String>,
    pub contacto: Option<String>,
    pub telefono: Option<String>,
    pub email: Option<String>,
    pub direccion: Option<String>,
    pub activo: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProveedorInput {
    pub nombre: String,
    pub identificacion: Option<String>,
    pub contacto: Option<String>,
    pub telefono: Option<String>,
    pub email: Option<String>,
    pub direccion: Option<String>,
    pub activo: Option<bool>,
}

// ---------------------------------------------------------------------------
// Medicamentos
// ---------------------------------------------------------------------------
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Medicamento {
    pub id: i64,
    pub codigo_barras: Option<String>,
    pub nombre: String,
    pub principio_activo: Option<String>,
    pub presentacion: Option<String>,
    pub concentracion: Option<String>,
    pub laboratorio: Option<String>,
    pub proveedor_id: Option<i64>,
    pub precio_compra: f64,
    pub precio_venta: f64,
    pub stock_minimo: i64,
    pub requiere_receta: bool,
    pub activo: bool,
    /// Suma de `cantidad_actual` de todos los lotes (calculado en consulta).
    pub stock_actual: i64,
    /// Composición del producto (fármacos y concentración en este producto).
    pub componentes: Vec<MedicamentoFarmaco>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MedicamentoInput {
    pub codigo_barras: Option<String>,
    pub nombre: String,
    pub principio_activo: Option<String>,
    pub presentacion: Option<String>,
    pub concentracion: Option<String>,
    pub laboratorio: Option<String>,
    pub proveedor_id: Option<i64>,
    pub precio_compra: Option<f64>,
    pub precio_venta: Option<f64>,
    pub stock_minimo: Option<i64>,
    pub requiere_receta: Option<bool>,
    pub activo: Option<bool>,
    #[serde(default)]
    pub componentes: Vec<ComponenteInput>,
}

// ---------------------------------------------------------------------------
// Fármacos (principios activos) y composición de productos
// ---------------------------------------------------------------------------
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Farmaco {
    pub id: i64,
    pub nombre: String,
    pub nombre_base: Option<String>,
    pub concentracion_referencia: Option<String>,
    pub descripcion: Option<String>,
    pub sinonimos: Option<String>,
    pub activo: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FarmacoInput {
    pub nombre: String,
    pub nombre_base: Option<String>,
    pub concentracion_referencia: Option<String>,
    pub descripcion: Option<String>,
    pub sinonimos: Option<String>,
    pub activo: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MedicamentoFarmaco {
    pub id: i64,
    pub medicamento_id: i64,
    pub farmaco_id: i64,
    pub nombre_farmaco: String,
    pub concentracion: String,
    pub orden: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ComponenteInput {
    pub farmaco_id: i64,
    #[serde(default)]
    pub concentracion: String,
}

// ---------------------------------------------------------------------------
// Lotes
// ---------------------------------------------------------------------------
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Lote {
    pub id: i64,
    pub medicamento_id: i64,
    pub compra_id: Option<i64>,
    pub codigo_lote: Option<String>,
    pub cantidad_inicial: i64,
    pub cantidad_actual: i64,
    pub costo_unitario: f64,
    pub fecha_vencimiento: String,
    pub fecha_ingreso: String,
    pub created_at: String,
    pub updated_at: String,
}

/// Lote enriquecido con datos del medicamento, usado en alertas de vencimiento.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoteDetalle {
    pub id: i64,
    pub medicamento_id: i64,
    pub medicamento_nombre: String,
    pub codigo_lote: Option<String>,
    pub cantidad_actual: i64,
    pub fecha_vencimiento: String,
    pub dias_para_vencer: i64,
}

// ---------------------------------------------------------------------------
// Compras
// ---------------------------------------------------------------------------
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompraItem {
    pub id: i64,
    pub compra_id: i64,
    pub medicamento_id: i64,
    pub cantidad: i64,
    pub costo_unitario: f64,
    pub subtotal: f64,
    pub lote_codigo: Option<String>,
    pub fecha_vencimiento: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Compra {
    pub id: i64,
    pub proveedor_id: Option<i64>,
    pub numero_factura: Option<String>,
    pub fecha: String,
    pub subtotal: f64,
    pub impuesto: f64,
    pub total: f64,
    pub estado: String,
    pub notas: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompraDetalle {
    #[serde(flatten)]
    pub compra: Compra,
    pub items: Vec<CompraItem>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompraItemInput {
    pub medicamento_id: i64,
    pub cantidad: i64,
    pub costo_unitario: f64,
    pub lote_codigo: Option<String>,
    pub fecha_vencimiento: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompraInput {
    pub proveedor_id: Option<i64>,
    pub numero_factura: Option<String>,
    pub fecha: Option<String>,
    #[serde(default)]
    pub impuesto: f64,
    pub notas: Option<String>,
    pub items: Vec<CompraItemInput>,
}

// ---------------------------------------------------------------------------
// Ventas
// ---------------------------------------------------------------------------
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VentaItem {
    pub id: i64,
    pub venta_id: i64,
    pub medicamento_id: i64,
    pub lote_id: Option<i64>,
    pub nombre_medicamento: String,
    pub cantidad: i64,
    pub precio_unitario: f64,
    pub descuento: f64,
    pub subtotal: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Venta {
    pub id: i64,
    pub numero_ticket: String,
    pub fecha: String,
    pub subtotal: f64,
    pub impuesto: f64,
    pub descuento: f64,
    pub total: f64,
    pub metodo_pago: String,
    pub monto_recibido: f64,
    pub cambio: f64,
    pub estado: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VentaDetalle {
    #[serde(flatten)]
    pub venta: Venta,
    pub items: Vec<VentaItem>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VentaItemInput {
    pub medicamento_id: i64,
    pub cantidad: i64,
    #[serde(default)]
    pub descuento: f64,
    /// Si se omite se usa el precio de venta del catálogo.
    pub precio_unitario: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VentaInput {
    pub metodo_pago: String,
    pub monto_recibido: f64,
    #[serde(default)]
    pub descuento: f64,
    #[serde(default)]
    pub impuesto: f64,
    pub caja_sesion_id: Option<i64>,
    pub items: Vec<VentaItemInput>,
}

// ---------------------------------------------------------------------------
// Movimientos de inventario
// ---------------------------------------------------------------------------
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Movimiento {
    pub id: i64,
    pub tipo: String,
    pub medicamento_id: i64,
    pub lote_id: Option<i64>,
    pub cantidad: i64,
    pub motivo: Option<String>,
    pub referencia: Option<String>,
    pub created_at: String,
}

// ---------------------------------------------------------------------------
// Caja
// ---------------------------------------------------------------------------
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CajaSesion {
    pub id: i64,
    pub fecha_apertura: String,
    pub fecha_cierre: Option<String>,
    pub monto_inicial: f64,
    pub monto_final_esperado: Option<f64>,
    pub monto_final_real: Option<f64>,
    pub diferencia: Option<f64>,
    pub estado: String,
    pub notas: Option<String>,
}

// ---------------------------------------------------------------------------
// Sincronización
// ---------------------------------------------------------------------------
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncQueueItem {
    pub id: i64,
    pub entity_type: String,
    pub entity_id: i64,
    pub operation: String,
    pub payload: Option<String>,
    pub status: String,
    pub attempts: i64,
    pub last_error: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub synced_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncStatus {
    pub pending: i64,
    pub sent: i64,
    pub error: i64,
    pub last_sync: Option<String>,
}

// ---------------------------------------------------------------------------
// Configuración de la empresa
// ---------------------------------------------------------------------------
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigEmpresa {
    pub nombre: String,
    pub direccion: String,
    pub telefono: String,
    pub identificacion: String,
    pub moneda: String,
    pub pie_ticket: String,
}

impl Default for ConfigEmpresa {
    fn default() -> Self {
        Self {
            nombre: "Farmacia".into(),
            direccion: String::new(),
            telefono: String::new(),
            identificacion: String::new(),
            moneda: "$".into(),
            pie_ticket: "¡Gracias por su compra!".into(),
        }
    }
}

// ---------------------------------------------------------------------------
// Archivos generados (PDF)
// ---------------------------------------------------------------------------
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchivoGenerado {
    pub path: String,
    pub nombre: String,
}

// ---------------------------------------------------------------------------
// Reporte de ventas
// ---------------------------------------------------------------------------
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResumenMetodoPago {
    pub metodo_pago: String,
    pub cantidad: i64,
    pub total: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductoVendido {
    pub medicamento_id: i64,
    pub nombre: String,
    pub cantidad: i64,
    pub total: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReporteVentas {
    pub desde: String,
    pub hasta: String,
    pub total_ventas: f64,
    pub subtotal: f64,
    pub impuesto: f64,
    pub descuento: f64,
    pub cantidad_tickets: i64,
    pub ticket_promedio: f64,
    pub cantidad_anuladas: i64,
    pub total_anuladas: f64,
    pub por_metodo_pago: Vec<ResumenMetodoPago>,
    pub top_productos: Vec<ProductoVendido>,
}

// ---------------------------------------------------------------------------
// Reporte de inventario
// ---------------------------------------------------------------------------
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemInventario {
    pub medicamento_id: i64,
    pub nombre: String,
    pub codigo_barras: Option<String>,
    pub stock_actual: i64,
    pub stock_minimo: i64,
    pub precio_compra: f64,
    pub precio_venta: f64,
    pub valor_costo: f64,
    pub valor_venta: f64,
    pub bajo_minimo: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResumenInventario {
    pub total_items: i64,
    pub total_unidades: i64,
    pub valor_costo: f64,
    pub valor_venta: f64,
    pub items_bajo_minimo: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReporteInventario {
    pub items: Vec<ItemInventario>,
    pub resumen: ResumenInventario,
}

// ---------------------------------------------------------------------------
// Reporte de vencimientos (por lote, FEFO)
// ---------------------------------------------------------------------------
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoteVencimiento {
    pub medicamento_id: i64,
    pub medicamento_nombre: String,
    pub lote_id: i64,
    pub codigo_lote: Option<String>,
    pub cantidad_actual: i64,
    pub fecha_vencimiento: String,
    pub dias_para_vencer: i64,
    pub costo_unitario: f64,
    pub valor: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResumenVencimientos {
    pub total_lotes: i64,
    pub lotes_vencidos: i64,
    pub lotes_por_vencer: i64,
    pub unidades_en_riesgo: i64,
    pub valor_en_riesgo: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReporteVencimientos {
    pub dias: i64,
    pub items: Vec<LoteVencimiento>,
    pub resumen: ResumenVencimientos,
}

// ---------------------------------------------------------------------------
// Reporte de caja / arqueo
// ---------------------------------------------------------------------------
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CajaMovimiento {
    pub id: i64,
    pub tipo: String,
    pub monto: f64,
    pub descripcion: Option<String>,
    pub referencia: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CajaSesionDetalle {
    pub id: i64,
    pub fecha_apertura: String,
    pub fecha_cierre: Option<String>,
    pub monto_inicial: f64,
    pub ventas_efectivo: f64,
    pub ingresos: f64,
    pub egresos: f64,
    pub monto_esperado: f64,
    pub monto_real: Option<f64>,
    pub diferencia: Option<f64>,
    pub estado: String,
    pub notas: Option<String>,
    pub movimientos: Vec<CajaMovimiento>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReporteCaja {
    pub desde: String,
    pub hasta: String,
    pub sesiones: Vec<CajaSesionDetalle>,
    pub total_ventas_efectivo: f64,
    pub total_ingresos: f64,
    pub total_egresos: f64,
    pub total_diferencia: f64,
}

// ---------------------------------------------------------------------------
// Entradas de caja
// ---------------------------------------------------------------------------
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AbrirCajaInput {
    pub monto_inicial: f64,
    pub notas: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MovimientoCajaInput {
    pub caja_sesion_id: i64,
    /// ingreso | egreso
    pub tipo: String,
    pub monto: f64,
    pub descripcion: Option<String>,
    pub referencia: Option<String>,
}

// ---------------------------------------------------------------------------
// Usuarios
// ---------------------------------------------------------------------------
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsuarioPublico {
    pub id: i64,
    pub nombre: String,
    pub usuario: String,
    /// admin | cajero
    pub rol: String,
    pub activo: bool,
    pub last_login: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CrearUsuarioInput {
    pub nombre: String,
    pub usuario: String,
    pub password: String,
    /// admin | cajero
    pub rol: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CambiarPasswordInput {
    pub usuario_id: i64,
    /// Requerida cuando un usuario cambia su propia contraseña.
    pub password_actual: Option<String>,
    pub password_nueva: String,
}
