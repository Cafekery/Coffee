#![cfg_attr(target_arch = "wasm32", no_main)]

#[cfg(target_arch = "wasm32")]
pub use showcase::coffee_start;

#[cfg(not(target_arch = "wasm32"))]
coffee::app!(showcase::setup);
