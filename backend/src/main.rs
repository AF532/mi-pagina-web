
use tower_http::cors::{Any, CorsLayer};
use axum::http::{header, Method};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{
    postgres::{PgPoolOptions, PgRow},
    PgPool, Row,
};
// ==========================================
// MODELOS DE NEXORA AI
// ==========================================

#[derive(Deserialize)]
struct ChatRequest {
    message: String,
}

#[derive(Serialize)]
struct ChatResponse {
    reply: String,
}

#[derive(Serialize, Deserialize)]
struct OllamaMessage {
    role: String,
    content: String,
}

#[derive(Serialize)]
struct OllamaChatRequest {
    model: String,
    messages: Vec<OllamaMessage>,
    stream: bool,
}

#[derive(Deserialize)]
struct OllamaChatResponse {
    message: OllamaMessage,
}

// ==========================================
// MODELOS DE REGISTROS
// ==========================================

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

// ==========================================
// MODELOS DE PRODUCTOS
// ==========================================

#[derive(Serialize)]
struct Producto {
    id: i32,
    nombre: String,
    descripcion: Option<String>,
    categoria: String,
    precio: f64,
    caracteristicas: Value,
    imagen: Option<String>,
    disponible: bool,
}

#[derive(Deserialize)]
struct DatosProducto {
    nombre: String,
    descripcion: Option<String>,
    categoria: String,
    precio: f64,

    #[serde(default = "caracteristicas_vacias")]
    caracteristicas: Value,

    imagen: Option<String>,

    #[serde(default = "disponible_por_defecto")]
    disponible: bool,
}

fn caracteristicas_vacias() -> Value {
    serde_json::json!({})
}

fn disponible_por_defecto() -> bool {
    true
}

fn convertir_producto(row: PgRow) -> Result<Producto, sqlx::Error> {
    Ok(Producto {
        id: row.try_get("id")?,
        nombre: row.try_get("nombre")?,
        descripcion: row.try_get("descripcion")?,
        categoria: row.try_get("categoria")?,
        precio: row.try_get("precio")?,
        caracteristicas: row.try_get("caracteristicas")?,
        imagen: row.try_get("imagen")?,
        disponible: row.try_get("disponible")?,
    })
}

// ==========================================
// PÁGINA PRINCIPAL
// ==========================================

async fn home() -> &'static str {
    "esta es la primer prueba sobre el backend de mi app"
}
// ==========================================
// NEXORA AI - CONEXIÓN CON OLLAMA
// ==========================================

async fn chat(
    Json(datos): Json<ChatRequest>,
) -> Result<Json<ChatResponse>, (StatusCode, String)> {

    let mensaje = datos.message.trim();

    if mensaje.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            "El mensaje no puede estar vacío".to_string(),
        ));
    }

    if mensaje.chars().count() > 2000 {
        return Err((
            StatusCode::BAD_REQUEST,
            "El mensaje supera el límite de 2000 caracteres".to_string(),
        ));
    }

    let instrucciones = r#"
Eres NEXORA AI, el asistente virtual de NEXORA.

Tu personalidad es amigable, respetuosa, clara y servicial.

Tus reglas son:
- Responde siempre en español, salvo que el usuario solicite otro idioma.
- Explica las cosas de manera sencilla.
- Sé amable y natural.
- Evita respuestas innecesariamente largas.
- Si no sabes algo, reconoce que no lo sabes.
- No inventes precios, existencias ni características de productos.
- Por ahora no tienes acceso al catálogo de NEXORA.
- Si preguntan por información específica del catálogo, explica que todavía no puedes consultar esos datos.
"#;

    let solicitud = OllamaChatRequest {
        model: "llama3.2:3b".to_string(),
        messages: vec![
            OllamaMessage {
                role: "system".to_string(),
                content: instrucciones.to_string(),
            },
            OllamaMessage {
                role: "user".to_string(),
                content: mensaje.to_string(),
            },
        ],
        stream: false,
    };

    let cliente = reqwest::Client::new();

    let respuesta = cliente
        .post("http://localhost:11434/api/chat")
        .json(&solicitud)
        .send()
        .await
        .map_err(|error| {
            eprintln!("Error conectando con Ollama: {error}");

            (
                StatusCode::BAD_GATEWAY,
                "No se pudo conectar con Ollama. Verifica que esté funcionando."
                    .to_string(),
            )
        })?;

    if !respuesta.status().is_success() {
        eprintln!("Ollama devolvió un error: {}", respuesta.status());

        return Err((
            StatusCode::BAD_GATEWAY,
            "Ollama no pudo procesar el mensaje".to_string(),
        ));
    }

    let resultado: OllamaChatResponse = respuesta
        .json()
        .await
        .map_err(|error| {
            eprintln!("Error leyendo respuesta de Ollama: {error}");

            (
                StatusCode::BAD_GATEWAY,
                "No se pudo interpretar la respuesta de la inteligencia artificial"
                    .to_string(),
            )
        })?;

    Ok(Json(ChatResponse {
        reply: resultado.message.content,
    }))
}
// ==========================================
// CRUD DE REGISTROS
// ==========================================

// Consultar todos los registros
async fn listar_registros(
    State(pool): State<PgPool>,
) -> Result<Json<Vec<Registro>>, (StatusCode, String)> {
    let rows = sqlx::query(
        "SELECT id, nombre, descripcion, estado
         FROM registros ORDER BY id"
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
        "SELECT id, nombre, descripcion, estado
         FROM registros WHERE id = $1"
    )
    .bind(id)
    .fetch_optional(&pool)
    .await
    .map_err(error_db)?
    .ok_or((
        StatusCode::NOT_FOUND,
        "Registro no encontrado".to_string(),
    ))?;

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
    .ok_or((
        StatusCode::NOT_FOUND,
        "Registro no encontrado".to_string(),
    ))?;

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

// ==========================================
// CRUD DE PRODUCTOS
// ==========================================

// Consultar todos los productos
async fn listar_productos(
    State(pool): State<PgPool>,
) -> Result<Json<Vec<Producto>>, (StatusCode, String)> {
    let rows = sqlx::query(
        "SELECT id, nombre, descripcion, categoria,
                precio::double precision AS precio,
                caracteristicas, imagen, disponible
         FROM productos
         ORDER BY id"
    )
    .fetch_all(&pool)
    .await
    .map_err(error_db)?;

    let productos = rows
        .into_iter()
        .map(convertir_producto)
        .collect::<Result<Vec<_>, _>>()
        .map_err(error_db)?;

    Ok(Json(productos))
}

// Consultar un producto por ID
async fn obtener_producto(
    State(pool): State<PgPool>,
    Path(id): Path<i32>,
) -> Result<Json<Producto>, (StatusCode, String)> {
    let row = sqlx::query(
        "SELECT id, nombre, descripcion, categoria,
                precio::double precision AS precio,
                caracteristicas, imagen, disponible
         FROM productos
         WHERE id = $1"
    )
    .bind(id)
    .fetch_optional(&pool)
    .await
    .map_err(error_db)?
    .ok_or((
        StatusCode::NOT_FOUND,
        "Producto no encontrado".to_string(),
    ))?;

    Ok(Json(convertir_producto(row).map_err(error_db)?))
}

// Crear un producto
async fn crear_producto(
    State(pool): State<PgPool>,
    Json(datos): Json<DatosProducto>,
) -> Result<(StatusCode, Json<Producto>), (StatusCode, String)> {
    if datos.precio < 0.0 || !datos.precio.is_finite() {
        return Err((
            StatusCode::BAD_REQUEST,
            "El precio debe ser un número válido y no negativo".to_string(),
        ));
    }

    let row = sqlx::query(
        "INSERT INTO productos
         (nombre, descripcion, categoria, precio,
          caracteristicas, imagen, disponible)
         VALUES ($1, $2, $3, $4::double precision::numeric,
                 $5, $6, $7)
         RETURNING id, nombre, descripcion, categoria,
                   precio::double precision AS precio,
                   caracteristicas, imagen, disponible"
    )
    .bind(datos.nombre)
    .bind(datos.descripcion)
    .bind(datos.categoria)
    .bind(datos.precio)
    .bind(datos.caracteristicas)
    .bind(datos.imagen)
    .bind(datos.disponible)
    .fetch_one(&pool)
    .await
    .map_err(error_db)?;

    let producto = convertir_producto(row).map_err(error_db)?;

    Ok((StatusCode::CREATED, Json(producto)))
}

// Actualizar un producto
async fn actualizar_producto(
    State(pool): State<PgPool>,
    Path(id): Path<i32>,
    Json(datos): Json<DatosProducto>,
) -> Result<Json<Producto>, (StatusCode, String)> {
    if datos.precio < 0.0 || !datos.precio.is_finite() {
        return Err((
            StatusCode::BAD_REQUEST,
            "El precio debe ser un número válido y no negativo".to_string(),
        ));
    }

    let row = sqlx::query(
        "UPDATE productos
         SET nombre = $1,
             descripcion = $2,
             categoria = $3,
             precio = $4::double precision::numeric,
             caracteristicas = $5,
             imagen = $6,
             disponible = $7
         WHERE id = $8
         RETURNING id, nombre, descripcion, categoria,
                   precio::double precision AS precio,
                   caracteristicas, imagen, disponible"
    )
    .bind(datos.nombre)
    .bind(datos.descripcion)
    .bind(datos.categoria)
    .bind(datos.precio)
    .bind(datos.caracteristicas)
    .bind(datos.imagen)
    .bind(datos.disponible)
    .bind(id)
    .fetch_optional(&pool)
    .await
    .map_err(error_db)?
    .ok_or((
        StatusCode::NOT_FOUND,
        "Producto no encontrado".to_string(),
    ))?;

    Ok(Json(convertir_producto(row).map_err(error_db)?))
}

// Eliminar un producto
async fn eliminar_producto(
    State(pool): State<PgPool>,
    Path(id): Path<i32>,
) -> Result<StatusCode, (StatusCode, String)> {
    let resultado = sqlx::query(
        "DELETE FROM productos WHERE id = $1"
    )
    .bind(id)
    .execute(&pool)
    .await
    .map_err(error_db)?;

    if resultado.rows_affected() == 0 {
        return Err((
            StatusCode::NOT_FOUND,
            "Producto no encontrado".to_string(),
        ));
    }

    Ok(StatusCode::NO_CONTENT)
}

// ==========================================
// MANEJO DE ERRORES
// ==========================================

fn error_db(error: sqlx::Error) -> (StatusCode, String) {
    eprintln!("Error SQLx: {error}");

    (
        StatusCode::INTERNAL_SERVER_ERROR,
        "Error al consultar la base de datos".to_string(),
    )
}

// ==========================================
// INICIO DEL SERVIDOR
// ==========================================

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

    // NEXORA AI
    .route("/chat", post(chat))
        // Rutas de registros
        .route("/registros", get(listar_registros).post(crear_registro))
        .route(
            "/registros/{id}",
            get(obtener_registro)
                .put(actualizar_registro)
                .delete(eliminar_registro),
        )

        // Rutas de productos
        .route("/productos", get(listar_productos).post(crear_producto))
        .route(
            "/productos/{id}",
            get(obtener_producto)
                .put(actualizar_producto)
                .delete(eliminar_producto),
        )

        .with_state(pool)
        .layer(cors);

   
let port = std::env::var("PORT")
    .unwrap_or_else(|_| "10000".to_string());

let address = format!("0.0.0.0:{port}");

let listener = tokio::net::TcpListener::bind(&address)
    .await
    .expect("No se pudo iniciar el servidor");

println!("NEXORA API disponible en {address}");

axum::serve(listener, app)
    .await
    .expect("Error ejecutando el servidor");
    }
