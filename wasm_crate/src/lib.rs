use wasm_bindgen::prelude::*;

// #[wasm_bindgen]
// extern "C" {
//     // import 'window.alert'，if you need to use it in browser
//     fn alert(s: &str);
// }

#[wasm_bindgen]
pub fn greet(name: &str) -> String {
    return format!("Hello, {name} from Rust 🦀!");
}
