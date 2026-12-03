
use dioxus::prelude::*;

mod data;

use data::products::{Product, PRODUCTS, HERO_ORDER};

fn main() {
    dioxus::launch(App);
}

fn App() -> Element {
    // NAVEGACIÓN
    let mut show_catalog = use_signal(|| false);

    // BÚSQUEDA Y FILTROS
    let mut search = use_signal(String::new);
    let mut category = use_signal(|| "Todos".to_string());
    let mut sort = use_signal(|| "default".to_string());

    // CARRITO Y CONFIRMACIÓN
    let mut cart = use_signal(|| Vec::<(usize, u32)>::new());
    let mut show_cart = use_signal(|| false);
    let mut purchase_completed = use_signal(|| false);

    let query = search.read().to_lowercase();
    let selected = category.read().clone();

    // FILTRAR PRODUCTOS
    let mut filtered: Vec<(usize, Product)> = PRODUCTS
        .iter()
        .copied()
        .enumerate()
        .filter(|(_, product)| {
            (selected == "Todos" || product.category == selected)
                && product.name.to_lowercase().contains(&query)
        })
        .collect();

    // ORDENAR PRODUCTOS
    match sort.read().as_str() {
        "price-low" => {
            filtered.sort_by_key(|(_, product)| product.price_value);
        }
        "price-high" => {
            filtered.sort_by_key(|(_, product)| {
                std::cmp::Reverse(product.price_value)
            });
        }
        "name" => {
            filtered.sort_by_key(|(_, product)| product.name);
        }
        _ => {}
    }

    // PRODUCTOS DEL CARRITO
    let cart_items: Vec<(usize, Product, u32)> = cart
        .read()
        .iter()
        .filter_map(|(index, quantity)| {
            PRODUCTS
                .get(*index)
                .map(|product| (*index, *product, *quantity))
        })
        .collect();

    let cart_count: u32 = cart_items
        .iter()
        .map(|(_, _, quantity)| quantity)
        .sum();

    let total: u32 = cart_items
        .iter()
        .map(|(_, product, quantity)| {
            product.price_value * quantity
        })
        .sum();

    rsx! {
        document::Stylesheet { href: asset!("/assets/main.css") }

        // ENCABEZADO
        header {
            div { class: "logo", "NEXORA" }

            nav {
                button {
                    class: "nav-button",
                    onclick: move |_| {
                        show_catalog.set(false);
                        purchase_completed.set(false);
                    },
                    "Inicio"
                }

                button {
                    class: "nav-button",
                    onclick: move |_| {
                        show_catalog.set(true);
                        purchase_completed.set(false);
                    },
                    "Productos"
                }
            }

            button { class: "cart-button", onclick: move |_| show_cart.set(true),

                "Mi carrito "

                span { class: "cart-count", "{cart_count}" }
            }
        }

        main {
            // PORTADA
            section {
                id: "inicio",
                class: if show_catalog() { "hero hidden-page" } else { "hero page-enter" },

                div { class: "hero-layout",

                    div { class: "hero-content",

                        p { class: "eyebrow", "TECNOLOGÍA · ESTILO · INNOVACIÓN" }

                        h1 { "Descubre algo extraordinario." }

                        p { class: "hero-description",
                            "Encuentra tecnología, accesorios y productos seleccionados para mejorar tu día a día."
                        }

                        button {
                            class: "hero-button",
                            onclick: move |_| show_catalog.set(true),
                            "Explorar productos →"
                        }

                        div { class: "hero-benefits",

                            span { "✦ Variedad de productos" }

                            span { "✦ Tecnología y calidad" }
                        }
                    }

                    // ESCAPARATE ANIMADO
                    div { class: "hero-showcase",

                        div { class: "showcase-label", "PRODUCTOS DESTACADOS" }

                        div { class: "hero-marquee",

                            div { class: "hero-marquee-track",

                                // PRIMER GRUPO
                                div { class: "hero-group",

                                    for index in HERO_ORDER.iter().copied() {
                                        article {
                                            key: "first-{index}",
                                            class: "hero-card",

                                            img {
                                                src: "{PRODUCTS[index].image}",
                                                alt: "{PRODUCTS[index].name}",
                                            }

                                            div { class: "hero-card-info",

                                                small { "{PRODUCTS[index].category}" }

                                                h3 { "{PRODUCTS[index].name}" }

                                                strong { "{PRODUCTS[index].price} MXN" }
                                            }
                                        }
                                    }
                                }

                                // SEGUNDO GRUPO
                                div { class: "hero-group",

                                    for index in HERO_ORDER.iter().copied() {
                                        article {
                                            key: "second-{index}",
                                            class: "hero-card",

                                            img {
                                                src: "{PRODUCTS[index].image}",
                                                alt: "{PRODUCTS[index].name}",
                                            }

                                            div { class: "hero-card-info",

                                                small { "{PRODUCTS[index].category}" }

                                                h3 { "{PRODUCTS[index].name}" }

                                                strong { "{PRODUCTS[index].price} MXN" }
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        p { class: "showcase-caption", "Descubre nuestra selección de productos" }
                    }
                }
            }

            // CATÁLOGO
            section {
                id: "productos",

                class: if show_catalog() { "catalog page-enter" } else { "catalog hidden-page" },

                button {
                    class: "back-button",
                    onclick: move |_| show_catalog.set(false),
                    "← Volver al inicio"
                }

                // TÍTULO Y BUSCADOR
                div { class: "catalog-heading",

                    div {
                        p { class: "eyebrow", "NUESTRO CATÁLOGO" }

                        h2 { "Descubre nuestros productos" }

                        p { class: "subtitle", "Encuentra algo que te guste." }
                    }

                    input {
                        class: "search-input",
                        placeholder: "⌕ Buscar productos...",
                        value: "{search}",

                        oninput: move |event| {
                            search.set(event.value());
                        },
                    }
                }

                // CATEGORÍAS
                div { class: "categories",

                    for cat in ["Todos", "Audio", "Accesorios", "Electrónica", "Ropa", "Hogar"] {
                        button {
                            class: if selected == cat { "category-button active" } else { "category-button" },

                            onclick: move |_| {
                                category.set(cat.to_string());
                            },

                            "{cat}"
                        }
                    }
                }

                // ORDENAMIENTO
                div { class: "sort-container",

                    label { "Ordenar por:" }

                    select {
                        class: "sort-select",
                        value: "{sort}",

                        onchange: move |event| {
                            sort.set(event.value());
                        },

                        option { value: "default", "Recomendados" }

                        option { value: "price-low", "Menor precio" }

                        option { value: "price-high", "Mayor precio" }

                        option { value: "name", "Nombre A-Z" }
                    }
                }

                // PRODUCTOS
                div { class: "products",

                    for (index , product) in filtered.iter().copied() {
                        article { key: "{index}", class: "product",

                            div { class: "product-image",

                                img {
                                    src: "{product.image}",
                                    alt: "{product.name}",
                                }
                            }

                            div { class: "product-info",

                                small { "{product.category}" }

                                h3 { "{product.name}" }

                                div { class: "product-bottom",

                                    strong { "{product.price} MXN" }

                                    button {
                                        class: "add-button",

                                        onclick: move |_| {
                                            cart.with_mut(|items| {
                                                if let Some((_, quantity)) =
                                                    items.iter_mut()
                                                        .find(|(id, _)| *id == index)
                                                {
                                                    *quantity += 1;
                                                } else {
                                                    items.push((index, 1));
                                                }
                                            });
                                        },

                                        "Agregar +"
                                    }
                                }
                            }
                        }
                    }
                }

                if filtered.is_empty() {
                    p { class: "empty", "No encontramos productos. Intenta otra búsqueda." }
                }
            }
        }

        // PIE DE PÁGINA
        footer { class: if show_catalog() { "site-footer" } else { "site-footer hidden-page" },

            div { class: "footer-logo", "NEXORA." }

            p { "Tecnología, variedad y estilo en un solo lugar." }

            p { "© 2026 NEXORA. Todos los derechos reservados." }
        }

        // CARRITO LATERAL
        if show_cart() {
            div { class: "cart-overlay", onclick: move |_| show_cart.set(false),

                aside {
                    class: "cart-panel",

                    onclick: move |event| event.stop_propagation(),

                    div { class: "cart-header",

                        h2 { "Tu carrito " }

                        button {
                            class: "close-cart",
                            onclick: move |_| show_cart.set(false),
                            "✕"
                        }
                    }

                    if cart_items.is_empty() {
                        div { class: "empty-cart",

                            p { "🛍️" }

                            h3 { "Tu carrito está vacío" }

                            span { "Agrega productos para comenzar." }

                            button {
                                class: "add-button",

                                onclick: move |_| {
                                    show_cart.set(false);
                                    show_catalog.set(true);
                                },

                                "Explorar productos"
                            }
                        }
                    } else {
                        div { class: "cart-products",

                            for (index , product , quantity) in cart_items.iter().copied() {
                                div { key: "{index}", class: "cart-item",

                                    img {
                                        src: "{product.image}",
                                        alt: "{product.name}",
                                    }

                                    div { class: "cart-item-info",

                                        h3 { "{product.name}" }

                                        strong { "{product.price} MXN" }

                                        div { class: "quantity-controls",

                                            // DISMINUIR
                                            button {
                                                onclick: move |_| {
                                                    cart.with_mut(|items| {
                                                        if let Some((_, qty)) =
                                                            items.iter_mut()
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
                                                        if let Some((_, qty)) =
                                                            items.iter_mut()
                                                                .find(|(id, _)| *id == index)
                                                        {
                                                            *qty += 1;
                                                        }
                                                    });
                                                },

                                                "+"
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

                        // TOTAL Y FINALIZAR
                        div { class: "cart-total",

                            div {
                                span { "Total" }

                                strong { "${total} MXN" }
                            }

                            button {
                                class: "checkout-button",

                                onclick: move |_| {
                                    cart.set(Vec::new());
                                    show_cart.set(false);
                                    show_catalog.set(true);
                                    purchase_completed.set(true);
                                },

                                "Finalizar compra"
                            }

                            p { "Catálogo de demostración. No se realizan cobros." }
                        }
                    }
                }
            }
        }

        // CONFIRMACIÓN DE COMPRA
        if purchase_completed() {
            div { class: "cart-overlay",

                div { class: "cart-panel",

                    div { class: "cart-header",

                        h2 { "¡Gracias por tu preferencia!" }

                        button {
                            class: "close-cart",

                            onclick: move |_| {
                                purchase_completed.set(false);
                            },

                            "✕"
                        }
                    }

                    div { class: "empty-cart",

                        p { "✓" }

                        h3 { "¡Compra de demostración completada!" }

                        span {
                            "Gracias por visitar NEXORA. Esperamos que hayas encontrado lo que buscabas."
                        }

                        button {
                            class: "checkout-button",

                            onclick: move |_| {
                                purchase_completed.set(false);
                                show_catalog.set(true);
                            },

                            "Volver a los productos"
                        }
                    }
                }
            }
        }
    }
}
