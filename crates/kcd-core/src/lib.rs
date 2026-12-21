//! Pure-Rust cafe & hotel menu guide, order planner, and listing metadata for
//! KCD (Dada Bhai Hotel).
//! Listing details are from Google Maps; menu items are SAMPLE cafe/eatery categories.

pub const NAME: &str = "KCD (Dada Bhai Hotel)";
pub const CATEGORY: &str = "Cafe";
pub const ADDRESS: &str = "H8FM+R4J, B-Zone, Durgapur, West Bengal 713205";
pub const MAPS_URL: &str = "https://maps.app.goo.gl/c7StPG5t5AVcjE7x7";
pub const HERO_IMAGE: &str = "assets/storefront-960.jpg";

pub const CATEGORIES: &[&str] = &[
    "All",
    "Tea & Snacks",
    "Breakfast & Tiffin",
    "Rice & Thali",
    "Cold Drinks",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuItem {
    pub id: u32,
    pub name: &'static str,
    pub category: &'static str,
    pub note: &'static str,
}

pub const MENU: &[MenuItem] = &[
    MenuItem {
        id: 1,
        name: "Masala Chai & Kulhad Tea",
        category: "Tea & Snacks",
        note: "Freshly brewed milk tea, ginger chai, and quick roadside tea breaks.",
    },
    MenuItem {
        id: 2,
        name: "Singara, Chop & Evening Pakoras",
        category: "Tea & Snacks",
        note: "Crispy Bengali singara, vegetable chop, and hot evening snacks.",
    },
    MenuItem {
        id: 3,
        name: "Luchi-Alur Dom & Kochuri",
        category: "Breakfast & Tiffin",
        note: "Classic morning luchi-sabzi, hing kochuri, and comforting tiffin plates.",
    },
    MenuItem {
        id: 4,
        name: "Omelette, Toast & Ghugni",
        category: "Breakfast & Tiffin",
        note: "Quick egg omelette, butter toast, and spiced yellow-pea ghugni.",
    },
    MenuItem {
        id: 5,
        name: "Bengali Veg & Fish Rice Thali",
        category: "Rice & Thali",
        note: "Homestyle steamed rice, dal, bhaja, seasonal sabzi, and fish curry.",
    },
    MenuItem {
        id: 6,
        name: "Egg Curry & Chicken Meal Plate",
        category: "Rice & Thali",
        note: "Hearty lunch and dinner rice plates for commuters and students.",
    },
    MenuItem {
        id: 7,
        name: "Chilled Soft Drinks & Nimbu Pani",
        category: "Cold Drinks",
        note: "Cold bottled beverages, soda, and refreshing lemon shikanji.",
    },
    MenuItem {
        id: 8,
        name: "Packaged Water & Lassi",
        category: "Cold Drinks",
        note: "Chilled mineral water and sweet curd lassi for sunny afternoons.",
    },
];

/// Filters cafe/hotel menu items by category ("All" or empty returns all) and search query.
pub fn filter_menu(category: &str, query: &str) -> Vec<&'static MenuItem> {
    let q = query.trim().to_ascii_lowercase();
    MENU.iter()
        .filter(|m| {
            let cat_ok = category.is_empty()
                || category.eq_ignore_ascii_case("all")
                || m.category.eq_ignore_ascii_case(category);
            if !cat_ok {
                return false;
            }
            if q.is_empty() {
                return true;
            }
            m.name.to_ascii_lowercase().contains(&q)
                || m.category.to_ascii_lowercase().contains(&q)
                || m.note.to_ascii_lowercase().contains(&q)
        })
        .collect()
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Returns a JSON array of matching menu categories.
pub fn menu_json(category: &str, query: &str) -> String {
    let rows: Vec<String> = filter_menu(category, query)
        .iter()
        .map(|m| {
            format!(
                "{{\"id\":{},\"name\":\"{}\",\"category\":\"{}\",\"note\":\"{}\"}}",
                m.id,
                esc(m.name),
                esc(m.category),
                esc(m.note)
            )
        })
        .collect();
    format!("[{}]", rows.join(","))
}

/// Counts unique valid menu IDs in a comma-separated order-plan list.
pub fn checklist_count(ids_csv: &str) -> usize {
    let mut seen: Vec<u32> = Vec::new();
    for part in ids_csv.split(',') {
        if let Ok(id) = part.trim().parse::<u32>() {
            if MENU.iter().any(|m| m.id == id) && !seen.contains(&id) {
                seen.push(id);
            }
        }
    }
    seen.len()
}

/// Returns `{"count":N}` for the given comma-separated order-plan IDs.
pub fn checklist_summary_json(ids_csv: &str) -> String {
    format!("{{\"count\":{}}}", checklist_count(ids_csv))
}

/// Returns the category filter list as a JSON array.
pub fn categories_json() -> String {
    let rows: Vec<String> = CATEGORIES
        .iter()
        .map(|c| format!("\"{}\"", esc(c)))
        .collect();
    format!("[{}]", rows.join(","))
}

/// Maps viewport width in CSS pixels to a responsive screen tier.
pub fn viewport_tier(width: u32) -> &'static str {
    match width {
        0..=379 => "xs",
        380..=767 => "mobile",
        768..=1023 => "tablet",
        1024..=1599 => "desktop",
        _ => "ultrawide",
    }
}

/// Returns verified Google Maps listing metadata as JSON.
pub fn listing_meta_json() -> String {
    format!(
        "{{\"name\":\"{}\",\"category\":\"{}\",\"address\":\"{}\",\"maps_url\":\"{}\",\"hero_image\":\"{}\"}}",
        esc(NAME),
        esc(CATEGORY),
        esc(ADDRESS),
        esc(MAPS_URL),
        esc(HERO_IMAGE)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_returns_full_list() {
        assert_eq!(filter_menu("All", "").len(), MENU.len());
        assert_eq!(filter_menu("", "").len(), MENU.len());
    }

    #[test]
    fn category_and_search_filter_case_insensitive() {
        assert_eq!(filter_menu("tea & snacks", "").len(), 2);
        assert_eq!(filter_menu("BREAKFAST & TIFFIN", "").len(), 2);
        assert_eq!(filter_menu("Rice & Thali", "").len(), 2);
        assert_eq!(filter_menu("Cold Drinks", "").len(), 2);
        assert_eq!(filter_menu("All", "singara").len(), 1);
        assert!(filter_menu("Cold Drinks", "singara").is_empty());
    }

    #[test]
    fn ids_are_unique() {
        for m in MENU {
            assert_eq!(MENU.iter().filter(|x| x.id == m.id).count(), 1);
        }
    }

    #[test]
    fn checklist_counts_valid_unique_ids() {
        assert_eq!(checklist_count("1,5,5,8"), 3);
        assert_eq!(checklist_count("99,bad,,2"), 1);
        assert_eq!(checklist_count(""), 0);
        assert_eq!(checklist_summary_json("3,6"), "{\"count\":2}");
    }

    #[test]
    fn categories_and_viewport_tiers_work() {
        let cats = categories_json();
        assert!(cats.starts_with('[') && cats.contains("Rice & Thali"));
        assert_eq!(viewport_tier(320), "xs");
        assert_eq!(viewport_tier(390), "mobile");
        assert_eq!(viewport_tier(768), "tablet");
        assert_eq!(viewport_tier(1440), "desktop");
        assert_eq!(viewport_tier(2560), "ultrawide");
    }

    #[test]
    fn listing_details_from_maps() {
        let meta = listing_meta_json();
        assert!(meta.contains("KCD (Dada Bhai Hotel)"));
        assert!(meta.contains("assets/storefront-960.jpg"));
        assert!(ADDRESS.contains("H8FM+R4J") && ADDRESS.contains("713205"));
        assert!(MAPS_URL.starts_with("https://maps.app.goo.gl/"));
    }
}
