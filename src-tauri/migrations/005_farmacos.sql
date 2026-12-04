-- 005_farmacos.sql
-- Catálogo maestro de principios activos (fármacos) y composición de productos.
-- Un medicamento puede estar compuesto por uno o varios fármacos, cada uno con
-- su concentración propia en ese producto.

CREATE TABLE IF NOT EXISTS farmacos (
    id                      INTEGER PRIMARY KEY AUTOINCREMENT,
    nombre                  TEXT    NOT NULL COLLATE NOCASE UNIQUE,
    concentracion_referencia TEXT,
    descripcion             TEXT,
    activo                  INTEGER NOT NULL DEFAULT 1,
    sync_status             TEXT    NOT NULL DEFAULT 'pendiente',
    created_at              TEXT    NOT NULL DEFAULT (datetime('now')),
    updated_at              TEXT    NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_farmacos_nombre ON farmacos (nombre COLLATE NOCASE);
CREATE INDEX IF NOT EXISTS idx_farmacos_activo ON farmacos (activo);

CREATE TABLE IF NOT EXISTS medicamento_farmaco (
    id             INTEGER PRIMARY KEY AUTOINCREMENT,
    medicamento_id INTEGER NOT NULL REFERENCES medicamentos (id) ON DELETE CASCADE,
    farmaco_id     INTEGER NOT NULL REFERENCES farmacos (id) ON DELETE RESTRICT,
    concentracion  TEXT    NOT NULL DEFAULT '',
    orden          INTEGER NOT NULL DEFAULT 0,
    created_at     TEXT    NOT NULL DEFAULT (datetime('now')),
    UNIQUE (medicamento_id, farmaco_id)
);

CREATE INDEX IF NOT EXISTS idx_medicamento_farmaco_med
    ON medicamento_farmaco (medicamento_id);
CREATE INDEX IF NOT EXISTS idx_medicamento_farmaco_farmaco
    ON medicamento_farmaco (farmaco_id);

-- Importa los principios activos existentes como fármacos maestros.
INSERT OR IGNORE INTO farmacos (nombre, concentracion_referencia)
SELECT TRIM(principio_activo), MAX(NULLIF(TRIM(concentracion), ''))
FROM medicamentos
WHERE TRIM(COALESCE(principio_activo, '')) <> ''
GROUP BY TRIM(principio_activo);

-- Vincula cada medicamento con el fármaco importado y su concentración.
INSERT OR IGNORE INTO medicamento_farmaco (
    medicamento_id, farmaco_id, concentracion, orden
)
SELECT
    m.id,
    f.id,
    COALESCE(NULLIF(TRIM(m.concentracion), ''), f.concentracion_referencia, ''),
    0
FROM medicamentos m
JOIN farmacos f ON f.nombre = TRIM(m.principio_activo) COLLATE NOCASE
WHERE TRIM(COALESCE(m.principio_activo, '')) <> '';
