//! Usuarios locales y verificación de credenciales (argon2).

use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng},
};
use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::db::DbPool;
use crate::error::{AppError, AppResult};
use crate::models::{CrearUsuarioInput, UsuarioPublico};

const USUARIO_COLUMNS: &str = "id, nombre, usuario, rol, activo, last_login, created_at";

/// Crea el usuario administrador inicial (`admin` / `admin`) si aún no hay
/// usuarios registrados.
pub fn seed_admin(pool: &DbPool) -> AppResult<()> {
    let conn = pool.get()?;
    let total: i64 = conn.query_row("SELECT COUNT(*) FROM usuarios", [], |row| row.get(0))?;

    if total == 0 {
        crear(
            pool,
            &CrearUsuarioInput {
                nombre: "Administrador".into(),
                usuario: "admin".into(),
                password: "admin".into(),
                rol: "admin".into(),
            },
        )?;
    }

    Ok(())
}

pub fn verificar(
    pool: &DbPool,
    usuario: &str,
    password: &str,
) -> AppResult<Option<UsuarioPublico>> {
    let mut conn = pool.get()?;

    let fila: Option<(i64, String, bool)> = conn
        .query_row(
            "SELECT id, password_hash, activo FROM usuarios WHERE usuario = ?1",
            [usuario],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;

    let Some((id, hash, activo)) = fila else {
        return Ok(None);
    };
    if !activo || !verificar_hash(password, &hash) {
        return Ok(None);
    }

    let tx = conn.transaction()?;
    tx.execute(
        "UPDATE usuarios SET last_login = datetime('now') WHERE id = ?1",
        [id],
    )?;

    let user = get_publico_conn(&tx, id)?
        .ok_or_else(|| AppError::Internal("no se pudo leer el usuario".into()))?;
    tx.commit()?;

    Ok(Some(user))
}

pub fn crear(pool: &DbPool, input: &CrearUsuarioInput) -> AppResult<UsuarioPublico> {
    if input.usuario.trim().is_empty() {
        return Err(AppError::Validation(
            "el usuario no puede estar vacío".into(),
        ));
    }
    if input.password.len() < 4 {
        return Err(AppError::Validation(
            "la contraseña debe tener al menos 4 caracteres".into(),
        ));
    }
    let rol = normalizar_rol(&input.rol)?;
    let (hash, salt) = hash_password(&input.password)?;

    let mut conn = pool.get()?;
    let tx = conn.transaction()?;

    tx.execute(
        "INSERT INTO usuarios (nombre, usuario, password_hash, salt, rol)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![input.nombre, input.usuario.trim(), hash, salt, rol],
    )?;
    let id = tx.last_insert_rowid();

    let user = get_publico_conn(&tx, id)?
        .ok_or_else(|| AppError::Internal("no se pudo leer el usuario creado".into()))?;
    tx.commit()?;

    Ok(user)
}

pub fn listar(pool: &DbPool) -> AppResult<Vec<UsuarioPublico>> {
    let conn = pool.get()?;
    let sql = format!("SELECT {USUARIO_COLUMNS} FROM usuarios ORDER BY nombre COLLATE NOCASE");
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map([], map_usuario)?;

    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }
    Ok(items)
}

pub fn obtener_por_id(pool: &DbPool, id: i64) -> AppResult<Option<UsuarioPublico>> {
    let conn = pool.get()?;
    get_publico_conn(&conn, id)
}

pub fn cambiar_password(pool: &DbPool, id: i64, nueva: &str) -> AppResult<()> {
    if nueva.len() < 4 {
        return Err(AppError::Validation(
            "la contraseña debe tener al menos 4 caracteres".into(),
        ));
    }
    let (hash, salt) = hash_password(nueva)?;

    let conn = pool.get()?;
    let affected = conn.execute(
        "UPDATE usuarios
         SET password_hash = ?2, salt = ?3, updated_at = datetime('now')
         WHERE id = ?1",
        params![id, hash, salt],
    )?;

    if affected == 0 {
        return Err(AppError::NotFound(format!("usuario {id}")));
    }
    Ok(())
}

fn get_publico_conn(conn: &Connection, id: i64) -> AppResult<Option<UsuarioPublico>> {
    let sql = format!("SELECT {USUARIO_COLUMNS} FROM usuarios WHERE id = ?1");
    Ok(conn.query_row(&sql, [id], map_usuario).optional()?)
}

fn map_usuario(row: &Row<'_>) -> rusqlite::Result<UsuarioPublico> {
    Ok(UsuarioPublico {
        id: row.get(0)?,
        nombre: row.get(1)?,
        usuario: row.get(2)?,
        rol: row.get(3)?,
        activo: row.get(4)?,
        last_login: row.get(5)?,
        created_at: row.get(6)?,
    })
}

fn normalizar_rol(rol: &str) -> AppResult<&'static str> {
    match rol {
        "admin" => Ok("admin"),
        "cajero" => Ok("cajero"),
        _ => Err(AppError::Validation(
            "el rol debe ser 'admin' o 'cajero'".into(),
        )),
    }
}

fn hash_password(password: &str) -> AppResult<(String, String)> {
    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map_err(|err| AppError::Internal(format!("no se pudo hashear la contraseña: {err}")))?
        .to_string();
    Ok((hash, salt.as_str().to_string()))
}

fn verificar_hash(password: &str, hash: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}
