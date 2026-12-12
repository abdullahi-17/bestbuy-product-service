use crate::configuration::Settings;
use crate::model::Product;

pub fn fetch_products(_settings: &Settings) -> Vec<Product> {
    vec![
        // Computers
        Product {
            id: 1,
            name: "Apple MacBook Air M4".to_string(),
            price: 1399.99,
            description: "13-inch laptop with an Apple M4 chip, 16GB RAM and 256GB SSD.".to_string(),
            image: "/products/macbook-air.jpg".to_string(),
        },
        Product {
            id: 2,
            name: "Dell XPS 13".to_string(),
            price: 1599.99,
            description: "Lightweight laptop with an Intel Core Ultra processor and 512GB SSD.".to_string(),
            image: "/products/dell-xps.jpg".to_string(),
        },
        Product {
            id: 3,
            name: "Lenovo ThinkPad E14".to_string(),
            price: 999.99,
            description: "14-inch business laptop designed for everyday productivity.".to_string(),
            image: "/products/thinkpad.jpg".to_string(),
        },

        // Gaming
        Product {
            id: 4,
            name: "PlayStation 5".to_string(),
            price: 649.99,
            description: "Gaming console with fast SSD storage, 4K gaming and a DualSense controller.".to_string(),
            image: "/products/ps5.jpg".to_string(),
        },
        Product {
            id: 5,
            name: "Xbox Series X".to_string(),
            price: 699.99,
            description: "Microsoft gaming console with 1TB storage and 4K gaming support.".to_string(),
            image: "/products/xbox.jpg".to_string(),
        },
        Product {
            id: 6,
            name: "Nintendo Switch 2".to_string(),
            price: 629.99,
            description: "Hybrid gaming console supporting handheld and television gameplay.".to_string(),
            image: "/products/switch.jpg".to_string(),
        },

        // Audio
        Product {
            id: 7,
            name: "Apple AirPods Pro".to_string(),
            price: 329.99,
            description: "Wireless earbuds with active noise cancellation and spatial audio.".to_string(),
            image: "/products/airpods.jpg".to_string(),
        },
        Product {
            id: 8,
            name: "Sony WH-1000XM5".to_string(),
            price: 449.99,
            description: "Wireless over-ear headphones with active noise cancellation.".to_string(),
            image: "/products/sony-headphones.jpg".to_string(),
        },
        Product {
            id: 9,
            name: "JBL Flip 6".to_string(),
            price: 169.99,
            description: "Portable waterproof Bluetooth speaker with rechargeable battery.".to_string(),
            image: "/products/jbl.jpg".to_string(),
        },

        // Televisions
        Product {
            id: 10,
            name: "Samsung 55-inch QLED TV".to_string(),
            price: 899.99,
            description: "55-inch 4K smart television with Quantum Dot display technology.".to_string(),
            image: "/products/samsung-tv.jpg".to_string(),
        },
        Product {
            id: 11,
            name: "LG 65-inch OLED TV".to_string(),
            price: 1999.99,
            description: "65-inch OLED smart television with Dolby Vision support.".to_string(),
            image: "/products/lg-tv.jpg".to_string(),
        },
        Product {
            id: 12,
            name: "TCL 50-inch 4K TV".to_string(),
            price: 449.99,
            description: "50-inch 4K smart television with built-in streaming applications.".to_string(),
            image: "/products/tcl-tv.jpg".to_string(),
        },
    ]
}