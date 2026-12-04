-- 002_sync_queue.sql
-- Cola de sincronización offline-first y bitácora de errores.
-- Cuando exista una API remota, el worker tomará los registros 'pendiente',
-- los enviará y marcará 'enviado' o 'error'.

CREATE TABLE IF NOT EXISTS sync_queue (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    entity_type  TEXT    NOT NULL, -- medicamento | lote | venta | compra | movimiento | caja
    entity_id    INTEGER NOT NULL,
    operation    TEXT    NOT NULL, -- create | update | delete
    payload      TEXT,             -- JSON serializado del registro
    status       TEXT    NOT NULL DEFAULT 'pendiente', -- pendiente | enviado | error
    attempts     INTEGER NOT NULL DEFAULT 0,
    last_error   TEXT,
    created_at   TEXT    NOT NULL DEFAULT (datetime('now')),
    updated_at   TEXT    NOT NULL DEFAULT (datetime('now')),
    synced_at    TEXT
);

CREATE INDEX IF NOT EXISTS idx_sync_queue_status ON sync_queue (status, created_at);
CREATE INDEX IF NOT EXISTS idx_sync_queue_entity ON sync_queue (entity_type, entity_id);

CREATE TABLE IF NOT EXISTS sync_log (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    queue_id   INTEGER REFERENCES sync_queue (id) ON DELETE CASCADE,
    level      TEXT    NOT NULL DEFAULT 'error', -- info | warn | error
    message    TEXT    NOT NULL,
    created_at TEXT    NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_sync_log_queue ON sync_log (queue_id);

-- Registro de migraciones aplicadas (lo usa db/mod.rs).
CREATE TABLE IF NOT EXISTS schema_migrations (
    version    TEXT PRIMARY KEY,
    applied_at TEXT NOT NULL DEFAULT (datetime('now'))
);
