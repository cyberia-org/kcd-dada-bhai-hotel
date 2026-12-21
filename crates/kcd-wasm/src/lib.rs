use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn menu_json(category: &str, query: &str) -> String {
    kcd_core::menu_json(category, query)
}

#[wasm_bindgen]
pub fn checklist_summary_json(ids_csv: &str) -> String {
    kcd_core::checklist_summary_json(ids_csv)
}

#[wasm_bindgen]
pub fn categories_json() -> String {
    kcd_core::categories_json()
}

#[wasm_bindgen]
pub fn viewport_tier(width: u32) -> String {
    kcd_core::viewport_tier(width).to_string()
}

#[wasm_bindgen]
pub fn listing_meta_json() -> String {
    kcd_core::listing_meta_json()
}

#[wasm_bindgen]
pub fn maps_url() -> String {
    kcd_core::MAPS_URL.to_string()
}
