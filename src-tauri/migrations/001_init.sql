-- 001_init.sql
-- Esquema base del POS de farmacia. Todo local (SQLite), offline-first.
-- Convenciones:
--   * Fechas en formato ISO-8601 (TEXT).
--   * Dinero en REAL (suficiente para mostrador; migrar a enteros si se requiere exactitud contable).
--   * sync_status: 'pendiente' | 'enviado' | 'error'

PRAGMA foreign_keys = ON;

-- ---------------------------------------------------------------------------
-- Proveedores
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS proveedores (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    nombre          TEXT    NOT NULL,
    identificacion  TEXT,
    contacto        TEXT,
    telefono        TEXT,
    email           TEXT,
    direccion       TEXT,
    activo          INTEGER NOT NULL DEFAULT 1,
    sync_status     TEXT    NOT NULL DEFAULT 'pendiente',
    created_at      TEXT    NOT NULL DEFAULT (datetime('now')),
    updated_at      TEXT    NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_proveedores_nombre ON proveedores (nombre);

-- ---------------------------------------------------------------------------
-- Medicamentos (catálogo)
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS medicamentos (
    id                INTEGER PRIMARY KEY AUTOINCREMENT,
    codigo_barras     TEXT    UNIQUE,
    nombre            TEXT    NOT NULL,
    principio_activo  TEXT,
    presentacion      TEXT,
    concentracion     TEXT,
    laboratorio       TEXT,
    proveedor_id      INTEGER REFERENCES proveedores (id) ON DELETE SET NULL,
    precio_compra     REAL    NOT NULL DEFAULT 0,
    precio_venta      REAL    NOT NULL DEFAULT 0,
    stock_minimo      INTEGER NOT NULL DEFAULT 0,
    requiere_receta   INTEGER NOT NULL DEFAULT 0,
    activo            INTEGER NOT NULL DEFAULT 1,
    sync_status       TEXT    NOT NULL DEFAULT 'pendiente',
    created_at        TEXT    NOT NULL DEFAULT (datetime('now')),
    updated_at        TEXT    NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_medicamentos_codigo ON medicamentos (codigo_barras);
CREATE INDEX IF NOT EXISTS idx_medicamentos_nombre ON medicamentos (nombre);
CREATE INDEX IF NOT EXISTS idx_medicamentos_activo ON medicamentos (activo);

-- ---------------------------------------------------------------------------
-- Compras (ingreso de facturas / recepción)
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS compras (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    proveedor_id    INTEGER REFERENCES proveedores (id) ON DELETE SET NULL,
    numero_factura  TEXT,
    fecha           TEXT    NOT NULL DEFAULT (date('now')),
    subtotal        REAL    NOT NULL DEFAULT 0,
    impuesto        REAL    NOT NULL DEFAULT 0,
    total           REAL    NOT NULL DEFAULT 0,
    estado          TEXT    NOT NULL DEFAULT 'recibida',
    usuario_id      INTEGER,
    notas           TEXT,
    sync_status     TEXT    NOT NULL DEFAULT 'pendiente',
    created_at      TEXT    NOT NULL DEFAULT (datetime('now')),
    updated_at      TEXT    NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_compras_fecha ON compras (fecha);
CREATE INDEX IF NOT EXISTS idx_compras_proveedor ON compras (proveedor_id);

CREATE TABLE IF NOT EXISTS compra_items (
    id                INTEGER PRIMARY KEY AUTOINCREMENT,
    compra_id         INTEGER NOT NULL REFERENCES compras (id) ON DELETE CASCADE,
    medicamento_id    INTEGER NOT NULL REFERENCES medicamentos (id),
    cantidad          INTEGER NOT NULL,
    costo_unitario    REAL    NOT NULL DEFAULT 0,
    subtotal          REAL    NOT NULL DEFAULT 0,
    lote_codigo       TEXT,
    fecha_vencimiento TEXT,
    created_at        TEXT    NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_compra_items_compra ON compra_items (compra_id);

-- ---------------------------------------------------------------------------
-- Lotes (inventario real, FEFO)
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS lotes (
    id                INTEGER PRIMARY KEY AUTOINCREMENT,
    medicamento_id    INTEGER NOT NULL REFERENCES medicamentos (id) ON DELETE CASCADE,
    compra_id         INTEGER REFERENCES compras (id) ON DELETE SET NULL,
    codigo_lote       TEXT,
    cantidad_inicial  INTEGER NOT NULL,
    cantidad_actual   INTEGER NOT NULL,
    costo_unitario    REAL    NOT NULL DEFAULT 0,
    fecha_vencimiento TEXT    NOT NULL,
    fecha_ingreso     TEXT    NOT NULL DEFAULT (date('now')),
    sync_status       TEXT    NOT NULL DEFAULT 'pendiente',
    created_at        TEXT    NOT NULL DEFAULT (datetime('now')),
    updated_at        TEXT    NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_lotes_medicamento ON lotes (medicamento_id);
CREATE INDEX IF NOT EXISTS idx_lotes_vencimiento ON lotes (fecha_vencimiento);
CREATE INDEX IF NOT EXISTS idx_lotes_disponibles ON lotes (medicamento_id, fecha_vencimiento, cantidad_actual);

-- ---------------------------------------------------------------------------
-- Ventas
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS ventas (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    numero_ticket   TEXT    NOT NULL UNIQUE,
    fecha           TEXT    NOT NULL DEFAULT (datetime('now')),
    subtotal        REAL    NOT NULL DEFAULT 0,
    impuesto        REAL    NOT NULL DEFAULT 0,
    descuento       REAL    NOT NULL DEFAULT 0,
    total           REAL    NOT NULL DEFAULT 0,
    metodo_pago     TEXT    NOT NULL DEFAULT 'efectivo',
    monto_recibido  REAL    NOT NULL DEFAULT 0,
    cambio          REAL    NOT NULL DEFAULT 0,
    usuario_id      INTEGER,
    caja_sesion_id  INTEGER REFERENCES caja_sesiones (id) ON DELETE SET NULL,
    estado          TEXT    NOT NULL DEFAULT 'completada',
    sync_status     TEXT    NOT NULL DEFAULT 'pendiente',
    created_at      TEXT    NOT NULL DEFAULT (datetime('now')),
    updated_at      TEXT    NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_ventas_fecha ON ventas (fecha);
CREATE INDEX IF NOT EXISTS idx_ventas_estado ON ventas (estado);
CREATE INDEX IF NOT EXISTS idx_ventas_sync ON ventas (sync_status);

CREATE TABLE IF NOT EXISTS venta_items (
    id                 INTEGER PRIMARY KEY AUTOINCREMENT,
    venta_id           INTEGER NOT NULL REFERENCES ventas (id) ON DELETE CASCADE,
    medicamento_id     INTEGER NOT NULL REFERENCES medicamentos (id),
    lote_id            INTEGER REFERENCES lotes (id) ON DELETE SET NULL,
    nombre_medicamento TEXT    NOT NULL,
    cantidad           INTEGER NOT NULL,
    precio_unitario    REAL    NOT NULL DEFAULT 0,
    descuento          REAL    NOT NULL DEFAULT 0,
    subtotal           REAL    NOT NULL DEFAULT 0,
    created_at         TEXT    NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_venta_items_venta ON venta_items (venta_id);

-- ---------------------------------------------------------------------------
-- Movimientos de inventario (kardex)
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS movimientos (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    tipo            TEXT    NOT NULL, -- entrada | salida | ajuste | venta | compra | devolucion
    medicamento_id  INTEGER NOT NULL REFERENCES medicamentos (id) ON DELETE CASCADE,
    lote_id         INTEGER REFERENCES lotes (id) ON DELETE SET NULL,
    cantidad        INTEGER NOT NULL,
    motivo          TEXT,
    referencia      TEXT,
    usuario_id      INTEGER,
    sync_status     TEXT    NOT NULL DEFAULT 'pendiente',
    created_at      TEXT    NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_movimientos_medicamento ON movimientos (medicamento_id);
CREATE INDEX IF NOT EXISTS idx_movimientos_fecha ON movimientos (created_at);

-- ---------------------------------------------------------------------------
-- Caja (apertura / cierre / arqueo)
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS caja_sesiones (
    id                    INTEGER PRIMARY KEY AUTOINCREMENT,
    fecha_apertura        TEXT    NOT NULL DEFAULT (datetime('now')),
    fecha_cierre          TEXT,
    monto_inicial         REAL    NOT NULL DEFAULT 0,
    monto_final_esperado  REAL,
    monto_final_real      REAL,
    diferencia            REAL,
    estado                TEXT    NOT NULL DEFAULT 'abierta', -- abierta | cerrada
    usuario_id            INTEGER,
    notas                 TEXT,
    sync_status           TEXT    NOT NULL DEFAULT 'pendiente',
    created_at            TEXT    NOT NULL DEFAULT (datetime('now')),
    updated_at            TEXT    NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_caja_sesiones_estado ON caja_sesiones (estado);

CREATE TABLE IF NOT EXISTS caja_movimientos (
    id             INTEGER PRIMARY KEY AUTOINCREMENT,
    caja_sesion_id INTEGER NOT NULL REFERENCES caja_sesiones (id) ON DELETE CASCADE,
    tipo           TEXT    NOT NULL, -- ingreso | egreso | venta
    monto          REAL    NOT NULL,
    descripcion    TEXT,
    referencia     TEXT,
    created_at     TEXT    NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_caja_movimientos_sesion ON caja_movimientos (caja_sesion_id);
