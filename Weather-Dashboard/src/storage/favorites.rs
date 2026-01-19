use crate::models::locations::Location;
use std::fs;

const FAVORITES_PATH: &str = "favorites.json";

pub fn load_favorites() -> Vec<Location> {
    let data_result = fs::read_to_string(FAVORITES_PATH);

    if data_result.is_err() {
        return Vec::new();
    }

    let data = data_result.unwrap();
    let list_result = serde_json::from_str::<Vec<Location>>(&data);

    if list_result.is_err() {
        return Vec::new();
    }

    list_result.unwrap()
}

pub fn save_favorites(favorites: &Vec<Location>) {
    let json_result = serde_json::to_string_pretty(favorites);

    if json_result.is_err() {
        println!("Could not serialize favorites");
        return;
    }

    let json = json_result.unwrap();
    let write_result = fs::write(FAVORITES_PATH, json);

    if write_result.is_err() {
        println!("Could not write favorites file");
    }
}

pub fn add_favorite(favorites: &mut Vec<Location>, loc: Location) -> bool {
    let city_norm = loc.city.trim().to_lowercase();

    let already_exists = favorites
        .iter()
        .any(|f| f.city.trim().to_lowercase() == city_norm);

    if already_exists {
        return false;
    }

    favorites.push(loc);
    save_favorites(favorites);
    true
}

pub fn remove_favorite(favorites: &mut Vec<Location>, city: &str) {
    favorites.retain(|loc| loc.city != city);
    save_favorites(favorites);
}
