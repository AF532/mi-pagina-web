
use dioxus::prelude::*;

#[derive(Clone, Copy)]
struct Product {
    name: &'static str,
    category: &'static str,
    price: &'static str,
    price_value: u32,
    image: &'static str,
}

const PRODUCTS: [Product; 14] = [
    Product {
        name: "Audífonos inalámbricos",
        category: "Audio",
        price: "$599",
        price_value: 599,
        image: "https://images.unsplash.com/photo-1505740420928-5e560c06d30e?w=600",
    },
    Product {
        name: "Smartwatch",
        category: "Accesorios",
        price: "$899",
        price_value: 899,
        image: "https://images.unsplash.com/photo-1523275335684-37898b6baf30?w=600",
    },
    Product {
        name: "Cámara digital",
        category: "Electrónica",
        price: "$1,499",
        price_value: 1499,
        image: "https://images.unsplash.com/photo-1516035069371-29a1b244cc32?w=600",
    },
    Product {
        name: "Tenis deportivos",
        category: "Ropa",
        price: "$750",
        price_value: 750,
        image: "https://images.unsplash.com/photo-1542291026-7eec264c27ff?w=600",
    },
    Product {
        name: "Silla de oficina",
        category: "Hogar",
        price: "$1,200",
        price_value: 1200,
        image: "https://images.unsplash.com/photo-1503602642458-232111445657?w=600",
    },
    Product {
        name: "Teclado inalámbrico",
        category: "Electrónica",
        price: "$850",
        price_value: 850,
        image: "https://images.unsplash.com/photo-1587829741301-dc798b83add3?w=600",
    },
    Product {
        name: "Bocina Bluetooth",
        category: "Audio",
        price: "$699",
        price_value: 699,
        image: "https://images.unsplash.com/photo-1608043152269-423dbba4e7e1?w=600",
    },
    Product {
        name: "Mouse inalámbrico",
        category: "Electrónica",
        price: "$399",
        price_value: 399,
        image: "https://images.unsplash.com/photo-1527814050087-3793815479db?w=600",
    },
    Product {
        name: "Tablet",
        category: "Electrónica",
        price: "$2,499",
        price_value: 2499,
        image: "https://images.unsplash.com/photo-1544244015-0df4b3ffc6b0?w=600",
    },
    Product {
        name: "Mochila",
        category: "Ropa",
        price: "$550",
        price_value: 550,
        image: "https://images.unsplash.com/photo-1553062407-98eeb64c6a62?w=600",
    },
    Product {
        name: "Lámpara de escritorio",
        category: "Hogar",
        price: "$450",
        price_value: 450,
        image: "https://images.unsplash.com/photo-1507473885765-e6ed057f782c?w=600",
    },
    Product {
        name: "Monitor",
        category: "Electrónica",
        price: "$2,899",
        price_value: 2899,
        image: "https://images.unsplash.com/photo-1527443224154-c4a3942d3acf?w=600",
    },
    Product {
        name: "Auriculares deportivos",
        category: "Audio",
        price: "$499",
        price_value: 499,
        image: "https://images.unsplash.com/photo-1590658268037-6bf12165a8df?w=600",
    },
    Product {
        name: "Reloj clásico",
        category: "Accesorios",
        price: "$799",
        price_value: 799,
        image: "https://images.unsplash.com/photo-1524805444758-089113d48a6d?w=600",
    },
];

// ORDEN MEZCLADO PARA EL CARRUSEL
const HERO_ORDER: [usize; 14] = [
    8, 2, 0, 11, 6, 3, 5,
    9, 1, 12, 4, 7, 10, 13,
];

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

    // CARRITO
    let mut cart = use_signal(|| Vec::<(usize, u32)>::new());
    let mut show_cart = use_signal(|| false);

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
                    onclick: move |_| show_catalog.set(false),
                    "Inicio"
                }

                button {
                    class: "nav-button",
                    onclick: move |_| show_catalog.set(true),
                    "Productos"
                }
            }

            button { class: "cart-button", onclick: move |_| show_cart.set(true),

                "Mi carrito "

                span { class: "cart-count", "{cart_count}" }
            }
        }

        main {
            // =========================
            // PORTADA
            // =========================
            section {
                id: "inicio",

                class: if show_catalog() { "hero hidden-page" } else { "hero page-enter" },

                div { class: "hero-layout",

                    // TEXTO PRINCIPAL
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

                    // =========================
                    // ESCAPARATE ANIMADO
                    // =========================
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
                                // DUPLICADO PARA MOVIMIENTO CONTINUO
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

            // =========================
            // CATÁLOGO
            // =========================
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
                        article { class: "product",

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

        // =========================
        // PIE DE PÁGINA
        // =========================
        footer { class: if show_catalog() { "site-footer" } else { "site-footer hidden-page" },

            div { class: "footer-logo", "NEXORA." }

            p { "Tecnología, variedad y estilo en un solo lugar." }

            p { "© 2026 NEXORA. Todos los derechos reservados." }
        }

        // =========================
        // CARRITO LATERAL
        // =========================
        if show_cart() {
            div { class: "cart-overlay", onclick: move |_| show_cart.set(false),

                aside {
                    class: "cart-panel",

                    onclick: move |event| event.stop_propagation(),

                    div { class: "cart-header",

                        h2 { "Tu carrito 🛒" }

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
                                div { class: "cart-item",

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

                        // TOTAL
                        div { class: "cart-total",

                            div {
                                span { "Total" }

                                strong { "${total} MXN" }
                            }

                            button {
                                class: "checkout-button",

                                onclick: move |_| {
                                    show_cart.set(false);
                                },

                                "Finalizar compra"
                            }

                            p { "Catálogo de demostración. No se realizan cobros." }
                        }
                    }
                }
            }
        }
    }
}
