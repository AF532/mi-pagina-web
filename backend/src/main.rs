use tower_http::cors::{Any, CorsLayer};
use axum::http::{header, Method};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use sqlx::{postgres::{PgPoolOptions, PgRow}, PgPool, Row};

#[derive(Serialize)]
struct Registro {
    id: i32,
    nombre: String,
    descripcion: Option<String>,
    estado: String,
}

#[derive(Deserialize)]
struct NuevoRegistro {
    nombre: String,
    descripcion: Option<String>,
}

#[derive(Deserialize)]
struct ActualizarRegistro {
    nombre: String,
    descripcion: Option<String>,
    estado: String,
}

fn convertir_registro(row: PgRow) -> Result<Registro, sqlx::Error> {
    Ok(Registro {
        id: row.try_get("id")?,
        nombre: row.try_get("nombre")?,
        descripcion: row.try_get("descripcion")?,
        estado: row.try_get("estado")?,
    })
}

// Página principal
async fn home() -> &'static str {
    "NEXORA API funcionando"
}

// Consultar todos los registros
async fn listar_registros(
    State(pool): State<PgPool>,
) -> Result<Json<Vec<Registro>>, (StatusCode, String)> {
    let rows = sqlx::query(
        "SELECT id, nombre, descripcion, estado FROM registros ORDER BY id"
    )
    .fetch_all(&pool)
    .await
    .map_err(error_db)?;

    let registros = rows
        .into_iter()
        .map(convertir_registro)
        .collect::<Result<Vec<_>, _>>()
        .map_err(error_db)?;

    Ok(Json(registros))
}

// Consultar un registro
async fn obtener_registro(
    State(pool): State<PgPool>,
    Path(id): Path<i32>,
) -> Result<Json<Registro>, (StatusCode, String)> {
    let row = sqlx::query(
        "SELECT id, nombre, descripcion, estado FROM registros WHERE id = $1"
    )
    .bind(id)
    .fetch_optional(&pool)
    .await
    .map_err(error_db)?
    .ok_or((StatusCode::NOT_FOUND, "Registro no encontrado".to_string()))?;

    Ok(Json(convertir_registro(row).map_err(error_db)?))
}

// Crear un registro
async fn crear_registro(
    State(pool): State<PgPool>,
    Json(datos): Json<NuevoRegistro>,
) -> Result<(StatusCode, Json<Registro>), (StatusCode, String)> {
    let row = sqlx::query(
        "INSERT INTO registros (nombre, descripcion)
         VALUES ($1, $2)
         RETURNING id, nombre, descripcion, estado"
    )
    .bind(datos.nombre)
    .bind(datos.descripcion)
    .fetch_one(&pool)
    .await
    .map_err(error_db)?;

    let registro = convertir_registro(row).map_err(error_db)?;

    Ok((StatusCode::CREATED, Json(registro)))
}

// Actualizar un registro
async fn actualizar_registro(
    State(pool): State<PgPool>,
    Path(id): Path<i32>,
    Json(datos): Json<ActualizarRegistro>,
) -> Result<Json<Registro>, (StatusCode, String)> {
    let row = sqlx::query(
        "UPDATE registros
         SET nombre = $1, descripcion = $2, estado = $3
         WHERE id = $4
         RETURNING id, nombre, descripcion, estado"
    )
    .bind(datos.nombre)
    .bind(datos.descripcion)
    .bind(datos.estado)
    .bind(id)
    .fetch_optional(&pool)
    .await
    .map_err(error_db)?
    .ok_or((StatusCode::NOT_FOUND, "Registro no encontrado".to_string()))?;

    Ok(Json(convertir_registro(row).map_err(error_db)?))
}

// Eliminar un registro
async fn eliminar_registro(
    State(pool): State<PgPool>,
    Path(id): Path<i32>,
) -> Result<StatusCode, (StatusCode, String)> {
    let resultado = sqlx::query(
        "DELETE FROM registros WHERE id = $1"
    )
    .bind(id)
    .execute(&pool)
    .await
    .map_err(error_db)?;

    if resultado.rows_affected() == 0 {
        return Err((
            StatusCode::NOT_FOUND,
            "Registro no encontrado".to_string(),
        ));
    }

    Ok(StatusCode::NO_CONTENT)
}

// Manejo de errores de PostgreSQL
fn error_db(error: sqlx::Error) -> (StatusCode, String) {
    eprintln!("Error SQLx: {error}");

    (
        StatusCode::INTERNAL_SERVER_ERROR,
        "Error al consultar la base de datos".to_string(),
    )
}


#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL")
        .expect("No se encontró DATABASE_URL");

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("No se pudo conectar con PostgreSQL");

    println!("NEXORA: PostgreSQL conectado");

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::DELETE,
        ])
        .allow_headers([header::CONTENT_TYPE]);

    let app: Router = Router::new()
        .route("/", get(home))
        .route("/registros", get(listar_registros).post(crear_registro))
        .route(
            "/registros/{id}",
            get(obtener_registro)
                .put(actualizar_registro)
                .delete(eliminar_registro),
        )
        .with_state(pool)
        .layer(cors);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("No se pudo iniciar el servidor");

    println!("NEXORA API disponible en http://127.0.0.1:3000");

    axum::serve(listener, app)
        .await
        .expect("Error ejecutando el servidor");
}
