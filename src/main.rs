
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

const API_URL: &str = "https://mi-pagina-web-k05k.onrender.com/productos";
const CHAT_API_URL: &str = "https://mi-pagina-web-k05k.onrender.com/chat";

// =====================================
// MODELOS DE LA API
// =====================================

#[derive(Serialize)]
struct ChatRequest {
    message: String,
}

#[derive(Deserialize)]
struct ChatResponse {
    reply: String,
}

#[derive(Clone, Debug, Deserialize)]
struct Producto {
    id: i32,
    nombre: String,
    categoria: String,
    precio: f64,
    imagen: Option<String>,
    disponible: bool,
}

// =====================================
// MODELO DE MENSAJES
// =====================================

#[derive(Clone, Debug)]
struct MensajeChat {
    es_usuario: bool,
    texto: String,
}

// =====================================
// APLICACION PRINCIPAL
// =====================================

fn main() {
    dioxus::launch(App);
}

#[allow(non_snake_case)]
fn App() -> Element {
    // PRODUCTOS
    let mut products = use_signal(|| Vec::<Producto>::new());
    let mut loading = use_signal(|| true);
    let mut api_error = use_signal(|| None::<String>);

    // NAVEGACION
    let mut show_catalog = use_signal(|| false);

    // BUSQUEDA Y FILTROS
    let mut search = use_signal(String::new);
    let mut selected_category = use_signal(|| "Todos".to_string());
    let mut sort_order = use_signal(|| "default".to_string());

    // CARRITO
    let mut cart = use_signal(|| Vec::<(usize, usize)>::new());
    let mut show_cart = use_signal(|| false);

    // COMPRA
    let mut purchase_completed = use_signal(|| false);

    // PRODUCTO AGREGADO
    let mut recently_added = use_signal(|| None::<usize>);

    // NEXORA AI
    let mut show_ai = use_signal(|| false);
    let mut ai_input = use_signal(String::new);
    let mut ai_messages = use_signal(|| Vec::<MensajeChat>::new());
    let mut ai_loading = use_signal(|| false);

    // =====================================
    // CONSULTAR PRODUCTOS AL INICIAR
    // =====================================

    use_effect(move || {
        spawn(async move {
            loading.set(true);
            api_error.set(None);

            let resultado = async {
                let response = reqwest::get(API_URL)
                    .await
                    .map_err(|error| {
                        format!("No se pudo conectar con la API: {error}")
                    })?;

                let response = response
                    .error_for_status()
                    .map_err(|error| {
                        format!("La API respondió con un error: {error}")
                    })?;

                let data = response
                    .json::<Vec<Producto>>()
                    .await
                    .map_err(|error| {
                        format!("No se pudieron interpretar los productos: {error}")
                    })?;

                Ok::<Vec<Producto>, String>(data)
            }
            .await;

            match resultado {
                Ok(data) => {
                    products.set(data);
                    api_error.set(None);
                }
                Err(error) => {
                    api_error.set(Some(error));
                }
            }

            loading.set(false);
        });
    });

    // =====================================
    // DATOS DEL CATALOGO
    // =====================================

    let product_list = products();

    // CATEGORIAS DINAMICAS
    let mut categories = vec!["Todos".to_string()];

    for product in product_list.iter().filter(|p| p.disponible) {
        if !categories.contains(&product.categoria) {
            categories.push(product.categoria.clone());
        }
    }

    // FILTRAR PRODUCTOS
    let search_text = search().to_lowercase();
    let current_category = selected_category();

    let mut filtered: Vec<(usize, Producto)> = product_list
        .iter()
        .cloned()
        .enumerate()
        .filter(|(_, product)| {
            if !product.disponible {
                return false;
            }

            let matches_search = search_text.is_empty()
                || product.nombre.to_lowercase().contains(&search_text)
                || product.categoria.to_lowercase().contains(&search_text);

            let matches_category = current_category == "Todos"
                || product.categoria == current_category;

            matches_search && matches_category
        })
        .collect();

    // ORDENAMIENTO
    match sort_order().as_str() {
        "low" => {
            filtered.sort_by(|(_, a), (_, b)| {
                a.precio.total_cmp(&b.precio)
            });
        }
        "high" => {
            filtered.sort_by(|(_, a), (_, b)| {
                b.precio.total_cmp(&a.precio)
            });
        }
        "name" => {
            filtered.sort_by(|(_, a), (_, b)| {
                a.nombre.cmp(&b.nombre)
            });
        }
        _ => {}
    }

    // =====================================
    // TOTALES DEL CARRITO
    // =====================================

    let cart_items = cart();

    let cart_count: usize = cart_items
        .iter()
        .map(|(_, quantity)| *quantity)
        .sum();

    let cart_total: f64 = cart_items
        .iter()
        .filter_map(|(index, quantity)| {
            product_list
                .get(*index)
                .map(|product| product.precio * *quantity as f64)
        })
        .sum();

    // =====================================
    // INTERFAZ
    // =====================================

    rsx! {
        document::Stylesheet { href: asset!("/assets/main.css") }

        div { class: "app",

            // =====================================
            // NAVEGACION
            // =====================================
            header {
                div { class: "nav-container",

                    div {
                        class: "logo",

                        onclick: move |_| {
                            show_catalog.set(false);
                            show_cart.set(false);
                        },

                        "NEXORA"
                    }

                    nav {
                        a {
                            class: "nav-button",
                            href: "#",

                            onclick: move |event| {
                                event.prevent_default();
                                show_catalog.set(false);
                                show_cart.set(false);
                            },

                            "Inicio"
                        }

                        a {
                            class: "nav-button",
                            href: "#catalogo",

                            onclick: move |event| {
                                event.prevent_default();
                                show_catalog.set(true);
                                show_cart.set(false);
                            },

                            "Catálogo"
                        }
                    }

                    button {
                        class: "cart-button",

                        onclick: move |_| {
                            show_cart.set(true);
                        },

                        "Carrito"

                        span { class: "cart-count", "{cart_count}" }
                    }
                }
            }

            // =====================================
            // PORTADA PRINCIPAL
            // =====================================
            if !show_catalog() {
                section { class: "hero",

                    div { class: "hero-layout",

                        div { class: "hero-content",

                            small { class: "eyebrow", "BIENVENIDO A NEXORA" }

                            h1 { "Descubre una nueva forma de comprar." }

                            p { class: "hero-description",
                                "Tecnología, accesorios y productos seleccionados para acompañarte en cada momento."
                            }
                        }

                        // CARRUSEL DE IMAGENES
                        div { class: "hero-showcase",

                            div { class: "hero-marquee",

                                div { class: "hero-marquee-track",

                                    // PRIMER GRUPO
                                    div { class: "hero-group",

                                        for product in product_list.iter().filter(|p| p.disponible) {
                                            if let Some(image) = &product.imagen {
                                                div {
                                                    class: "hero-card",
                                                    key: "hero-a-{product.id}",

                                                    img {
                                                        src: "{image}",
                                                        alt: "{product.nombre}",
                                                    }
                                                }
                                            }
                                        }
                                    }

                                    // SEGUNDO GRUPO
                                    div { class: "hero-group",

                                        for product in product_list.iter().filter(|p| p.disponible) {
                                            if let Some(image) = &product.imagen {
                                                div {
                                                    class: "hero-card",
                                                    key: "hero-b-{product.id}",

                                                    img {
                                                        src: "{image}",
                                                        alt: "{product.nombre}",
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            } else {

                // =====================================
                // CATALOGO
                // =====================================
                section { id: "catalogo", class: "catalog",

                    // ENCABEZADO
                    div { class: "catalog-heading",

                        div {
                            small { class: "eyebrow", "NEXORA STORE" }

                            h2 { "Nuestro catálogo" }

                            p { class: "subtitle",
                                "Explora nuestros productos y encuentra tu favorito."
                            }
                        }

                        // BUSCADOR
                        input {
                            class: "search-input",
                            r#type: "text",
                            placeholder: "Buscar productos...",
                            value: "{search}",

                            oninput: move |event| {
                                search.set(event.value());
                            },
                        }
                    }

                    // ESTADOS DE LA API
                    if loading() {
                        p { class: "empty", "Cargando productos desde la base de datos..." }
                    } else if let Some(error) = api_error() {
                        div { class: "empty",

                            p { "No fue posible cargar el catálogo." }

                            p { "{error}" }

                            p { "Verifica que el backend esté ejecutándose en el puerto 3000." }
                        }
                    } else {

                        // ORDENAMIENTO
                        div { class: "sort-container",

                            span { "Ordenar por:" }

                            select {
                                class: "sort-select",
                                value: "{sort_order}",

                                onchange: move |event| {
                                    sort_order.set(event.value());
                                },

                                option { value: "default", "Orden predeterminado" }

                                option { value: "low", "Menor precio" }

                                option { value: "high", "Mayor precio" }

                                option { value: "name", "Nombre" }
                            }
                        }

                        // CATEGORIAS
                        div { class: "categories",

                            for category in categories.iter() {
                                button {
                                    class: if selected_category() == *category { "category-button active" } else { "category-button" },

                                    onclick: {
                                        let category = category.clone();

                                        move |_| {
                                            selected_category.set(category.clone());
                                        }
                                    },

                                    "{category}"
                                }
                            }
                        }

                        // PRODUCTOS
                        div { class: "products",

                            for (index , product) in filtered.iter() {
                                article { key: "{product.id}", class: "product",

                                    // IMAGEN
                                    div { class: "product-image",

                                        if let Some(image) = &product.imagen {
                                            img {
                                                src: "{image}",
                                                alt: "{product.nombre}",
                                            }
                                        } else {
                                            div { class: "image-placeholder", "Imagen no disponible" }
                                        }
                                    }

                                    // INFORMACION
                                    div { class: "product-info",

                                        small { "{product.categoria}" }

                                        h3 { "{product.nombre}" }

                                        div { class: "product-bottom",

                                            strong { "${product.precio:.0} MXN" }

                                            // AGREGAR AL CARRITO
                                            button {
                                                class: if recently_added() == Some(*index) { "add-button added" } else { "add-button" },

                                                onclick: {
                                                    let product_index = *index;

                                                    move |_| {
                                                        cart.with_mut(|items| {
                                                            if let Some((_, quantity)) = items
                                                                .iter_mut()
                                                                .find(|(id, _)| *id == product_index)
                                                            {
                                                                *quantity += 1;
                                                            } else {
                                                                items.push((product_index, 1));
                                                            }
                                                        });

                                                        recently_added.set(Some(product_index));
                                                    }
                                                },

                                                if recently_added() == Some(*index) {
                                                    "¡Agregado! ✓"
                                                } else {
                                                    "Agregar +"
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            // SIN RESULTADOS
                            if filtered.is_empty() {
                                p { class: "empty",
                                    "No encontramos productos. Intenta otra búsqueda."
                                }
                            }
                        }
                    }
                }
            }

            // =====================================
            // CARRITO LATERAL
            // =====================================
            if show_cart() {
                div {
                    class: "cart-overlay",

                    onclick: move |_| {
                        show_cart.set(false);
                    },

                    aside {
                        class: "cart-panel",

                        onclick: move |event| {
                            event.stop_propagation();
                        },

                        // ENCABEZADO
                        div { class: "cart-header",

                            h2 { "Tu carrito" }

                            button {
                                class: "close-cart",

                                onclick: move |_| {
                                    show_cart.set(false);
                                },

                                "×"
                            }
                        }

                        // PRODUCTOS DEL CARRITO
                        if cart().is_empty() {
                            div { class: "empty-cart",

                                p { "🛒" }

                                h3 { "Tu carrito está vacío" }

                                span { "Agrega algunos productos para comenzar tu compra." }
                            }
                        } else {
                            div { class: "cart-products",

                                for (index , quantity) in cart().into_iter() {
                                    if let Some(product) = product_list.get(index) {
                                        div {
                                            class: "cart-item",
                                            key: "{product.id}",

                                            if let Some(image) = &product.imagen {
                                                img {
                                                    src: "{image}",
                                                    alt: "{product.nombre}",
                                                }
                                            }

                                            div { class: "cart-item-info",

                                                h3 { "{product.nombre}" }

                                                strong { "${product.precio:.0} MXN" }

                                                // CANTIDADES
                                                div { class: "quantity-controls",

                                                    // DISMINUIR
                                                    button {
                                                        onclick: move |_| {
                                                            cart.with_mut(|items| {
                                                                if let Some((_, qty)) = items
                                                                    .iter_mut()
                                                                    .find(|(id, _)| *id == index)
                                                                {
                                                                    *qty = qty.saturating_sub(1);
                                                                }

                                                                items.retain(|(_, qty)| *qty > 0);
                                                            });
                                                        },

                                                        "−"
                                                    }

                                                    span { "{quantity}" }

                                                    // AUMENTAR
                                                    button {
                                                        onclick: move |_| {
                                                            cart.with_mut(|items| {
                                                                if let Some((_, qty)) = items
                                                                    .iter_mut()
                                                                    .find(|(id, _)| *id == index)
                                                                {
                                                                    *qty += 1;
                                                                }
                                                            });
                                                        },

                                                        "+"
                                                    }
                                                }
                                            }

                                            // ELIMINAR
                                            button {
                                                class: "remove-button",

                                                onclick: move |_| {
                                                    cart.with_mut(|items| {
                                                        items.retain(|(id, _)| *id != index);
                                                    });
                                                },

                                                "Eliminar"
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        // TOTAL Y COMPRA
                        div { class: "cart-total",

                            div {
                                span { "Total" }

                                strong { "${cart_total:.0} MXN" }
                            }

                            button {
                                class: "checkout-button",
                                disabled: cart().is_empty(),

                                onclick: move |_| {
                                    if !cart().is_empty() {
                                        cart.set(Vec::new());
                                        show_cart.set(false);
                                        purchase_completed.set(true);
                                    }
                                },

                                "Finalizar compra"
                            }

                            p { "Gracias por elegir NEXORA." }
                        }
                    }
                }
            }

            // =====================================
            // CONFIRMACION DE COMPRA
            // =====================================
            if purchase_completed() {
                div { class: "success-overlay",

                    div { class: "success-modal",

                        h2 { "¡Gracias por su preferencia!" }

                        p { "Tu compra ha sido registrada correctamente." }

                        button {
                            class: "hero-button",

                            onclick: move |_| {
                                purchase_completed.set(false);
                                show_catalog.set(true);
                            },

                            "Volver al catálogo"
                        }
                    }
                }
            }

            // =====================================
            // PIE DE PAGINA
            // =====================================
            footer {
                div { class: "footer-content",

                    h2 { "NEXORA" }

                    p { "Tecnología, innovación y estilo en un solo lugar." }

                    small { "© 2026 NEXORA. Todos los derechos reservados." }
                }
            }

            // =====================================
            // NEXORA AI
            // =====================================
            if show_ai() {
                div { class: "ai-chat-window",

                    // ENCABEZADO
                    div { class: "ai-chat-header",

                        div { class: "ai-chat-brand",

                            div { class: "ai-avatar", "N" }

                            div {
                                strong { "NEXORA AI" }

                                span { "Asistente virtual" }
                            }
                        }

                        button {
                            class: "ai-close-button",
                            title: "Cerrar chat",

                            onclick: move |_| {
                                show_ai.set(false);
                            },

                            "×"
                        }
                    }

                    // ESTADO
                    div { class: "ai-chat-status",

                        span { class: "ai-status-dot" }

                        if ai_loading() {
                            "NEXORA AI está pensando..."
                        } else {
                            "Conectado · Llama 3.2"
                        }
                    }

                    // MENSAJES
                    div { class: "ai-chat-messages",

                        if ai_messages().is_empty() {
                            div { class: "ai-welcome",

                                div { class: "ai-welcome-icon", "✦" }

                                h3 { "¡Hola! Soy NEXORA AI" }

                                p { "Pregúntame lo que quieras. Estoy aquí para ayudarte." }

                                small { "Tu asistente virtual está listo para conversar." }
                            }
                        }

                        for (index , message) in ai_messages().iter().enumerate() {
                            div {
                                key: "{index}",

                                class: if message.es_usuario { "ai-message user" } else { "ai-message bot" },

                                "{message.texto}"
                            }
                        }

                        if ai_loading() {
                            div { class: "ai-message bot", "Escribiendo..." }
                        }
                    }

                    // AREA DE ESCRITURA
                    div { class: "ai-chat-compose",

                        textarea {
                            class: "ai-chat-input",
                            placeholder: "Escribe tu mensaje...",
                            rows: 2,
                            value: "{ai_input}",
                            disabled: ai_loading(),

                            oninput: move |event| {
                                ai_input.set(event.value());
                            },
                        }

                        // BOTON PARA ENVIAR
                        button {
                            class: "ai-send-button",
                            disabled: ai_loading(),

                            onclick: move |_| {
                                let texto = ai_input().trim().to_string();

                                if !texto.is_empty() && !ai_loading() {
                                    // MENSAJE DEL USUARIO
                                    ai_messages
                                        .with_mut(|messages| {
                                            messages
                                                .push(MensajeChat {
                                                    es_usuario: true,
                                                    texto: texto.clone(),
                                                });
                                        });
                                    ai_input.set(String::new());
                                    ai_loading.set(true);
                                    spawn(async move {
                                        let resultado = async {
                                            let cliente = reqwest::Client::new();
                                            let respuesta = cliente
                                                .post(CHAT_API_URL)
                                                .json(&ChatRequest { message: texto })
                                                .send()
                                                .await
                                                .map_err(|error| {
                                                    format!("No se pudo conectar con NEXORA: {error}")
                                                })?;
                                            let respuesta = respuesta
                                                .error_for_status()
                                                .map_err(|error| {
                                                    format!("El servidor respondió con un error: {error}")
                                                })?;
                                            let datos = respuesta
                                                .json::<ChatResponse>()
                                                .await
                                                .map_err(|error| {
                                                    format!("No se pudo interpretar la respuesta: {error}")
                                                })?;

                                            Ok::<String, String>(datos.reply)
                                        }
                                            .await;
                                        let mensaje = match resultado {
                                            Ok(respuesta) => respuesta,
                                            Err(error) => format!("No pude responder en este momento. {error}"),
                                        };
                                        ai_messages
                                            .with_mut(|messages| {
                                                messages
                                                    .push(MensajeChat {
                                                        es_usuario: false,
                                                        texto: mensaje,
                                                    });
                                            });
                                        ai_loading.set(false);
                                    });
                                }
                            },

                            "Enviar"
                        }
                    }
                }
            }

            // =====================================
            // BOTON FLOTANTE DE NEXORA AI
            // =====================================
            button {
                class: "ai-launcher",
                title: "Hablar con NEXORA AI",

                onclick: move |_| {
                    show_ai.set(!show_ai());
                },

                if show_ai() {
                    "×"
                } else {
                    "✦"
                }
            }
        }
    }
}
