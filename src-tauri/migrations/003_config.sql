-- 003_config.sql
-- Configuración editable de la empresa para encabezados de ticket/reportes.

CREATE TABLE IF NOT EXISTS app_config (
    clave      TEXT PRIMARY KEY,
    valor      TEXT NOT NULL,
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

INSERT OR IGNORE INTO app_config (clave, valor) VALUES
    ('empresa_nombre', 'Farmacia'),
    ('empresa_direccion', ''),
    ('empresa_telefono', ''),
    ('empresa_identificacion', ''),
    ('moneda', '$'),
    ('ticket_pie', '¡Gracias por su compra!');
