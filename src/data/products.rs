#[derive(Clone, Copy)]
pub struct Product {
    pub name: &'static str,
    pub category: &'static str,
    pub price: &'static str,
    pub price_value: u32,
    pub image: &'static str,
}

pub const PRODUCTS: [Product; 14] = [
    Product { name: "Audífonos inalámbricos", category: "Audio", price: "$599", price_value: 599, image: "https://images.unsplash.com/photo-1505740420928-5e560c06d30e?w=600" },
    Product { name: "Smartwatch", category: "Accesorios", price: "$899", price_value: 899, image: "https://images.unsplash.com/photo-1523275335684-37898b6baf30?w=600" },
    Product { name: "Cámara digital", category: "Electrónica", price: "$1,499", price_value: 1499, image: "https://images.unsplash.com/photo-1516035069371-29a1b244cc32?w=600" },
    Product { name: "Tenis deportivos", category: "Ropa", price: "$750", price_value: 750, image: "https://images.unsplash.com/photo-1542291026-7eec264c27ff?w=600" },
    Product { name: "Silla de oficina", category: "Hogar", price: "$1,200", price_value: 1200, image: "https://images.unsplash.com/photo-1503602642458-232111445657?w=600" },
    Product { name: "Teclado inalámbrico", category: "Electrónica", price: "$850", price_value: 850, image: "https://images.unsplash.com/photo-1587829741301-dc798b83add3?w=600" },
    Product { name: "Bocina Bluetooth", category: "Audio", price: "$699", price_value: 699, image: "https://images.unsplash.com/photo-1608043152269-423dbba4e7e1?w=600" },
    Product { name: "Mouse inalámbrico", category: "Electrónica", price: "$399", price_value: 399, image: "https://images.unsplash.com/photo-1527814050087-3793815479db?w=600" },
    Product { name: "Tablet", category: "Electrónica", price: "$2,499", price_value: 2499, image: "https://images.unsplash.com/photo-1544244015-0df4b3ffc6b0?w=600" },
    Product { name: "Mochila", category: "Ropa", price: "$550", price_value: 550, image: "https://images.unsplash.com/photo-1553062407-98eeb64c6a62?w=600" },
    Product { name: "Lámpara de escritorio", category: "Hogar", price: "$450", price_value: 450, image: "https://images.unsplash.com/photo-1507473885765-e6ed057f782c?w=600" },
    Product { name: "Monitor", category: "Electrónica", price: "$2,899", price_value: 2899, image: "https://images.unsplash.com/photo-1527443224154-c4a3942d3acf?w=600" },
    Product { name: "Auriculares deportivos", category: "Audio", price: "$499", price_value: 499, image: "https://images.unsplash.com/photo-1590658268037-6bf12165a8df?w=600" },
    Product { name: "Reloj clásico", category: "Accesorios", price: "$799", price_value: 799, image: "https://images.unsplash.com/photo-1524805444758-089113d48a6d?w=600" },
];

pub const HERO_ORDER: [usize; 14] = [
    8, 2, 0, 11, 6, 3, 5, 9, 1, 12, 4, 7, 10, 13,
];
