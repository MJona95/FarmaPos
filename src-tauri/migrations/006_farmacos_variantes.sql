-- 006_farmacos_variantes.sql
-- Una sola tabla de fármacos con una fila por variante (fármaco + concentración).
-- Permite varias concentraciones individuales del mismo principio activo y
-- sinónimos para que "paracetamol" y "acetaminofén" apunten al mismo fármaco.

ALTER TABLE farmacos ADD COLUMN nombre_base TEXT;
ALTER TABLE farmacos ADD COLUMN sinonimos TEXT;

-- El nombre base se captura antes de modificar el nombre visible.
UPDATE farmacos
SET nombre_base = nombre
WHERE nombre_base IS NULL;

-- Las filas migradas desde 005 tenían el nombre sin la concentración: la
-- incorporamos al nombre visible para homologarlas con las variantes nuevas.
UPDATE OR IGNORE farmacos
SET nombre = TRIM(nombre) || ' ' || TRIM(concentracion_referencia)
WHERE TRIM(COALESCE(concentracion_referencia, '')) <> ''
  AND INSTR(
        REPLACE(LOWER(nombre), ' ', ''),
        REPLACE(LOWER(TRIM(concentracion_referencia)), ' ', '')
      ) = 0;

CREATE INDEX IF NOT EXISTS idx_farmacos_nombre_base
    ON farmacos (nombre_base COLLATE NOCASE);
CREATE INDEX IF NOT EXISTS idx_farmacos_sinonimos
    ON farmacos (sinonimos);

-- Sinónimo estándar: paracetamol = acetaminofén.
UPDATE farmacos
SET sinonimos = 'Acetaminofén'
WHERE LOWER(TRIM(COALESCE(nombre_base, nombre))) = 'paracetamol'
  AND TRIM(COALESCE(sinonimos, '')) = '';

UPDATE farmacos
SET sinonimos = 'Paracetamol'
WHERE LOWER(TRIM(COALESCE(nombre_base, nombre))) LIKE '%acetamin%'
  AND TRIM(COALESCE(sinonimos, '')) = '';
