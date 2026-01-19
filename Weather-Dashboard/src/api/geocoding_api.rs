use anyhow::Result;
use reqwest::blocking::Client;
use serde::Deserialize;

#[derive(Deserialize)]
struct GeoResponse {
    lat: f64,
    lon: f64,
}

pub fn get_coordinates(city: &str) -> Result<(f64, f64)> {
    dotenvy::dotenv().ok();
    let api_key = std::env::var("OPENWEATHER_API_KEY")?;

    let url = format!(
        "https://api.openweathermap.org/geo/1.0/direct?q={}&limit=1&appid={}",
        city, api_key
    );

    let response = Client::new().get(&url).send()?;
    let list = response.json::<Vec<GeoResponse>>()?;

    let first = list.first().ok_or(std::io::Error::new(
        std::io::ErrorKind::NotFound,
        "location",
    ))?;

    Ok((first.lat, first.lon))
}
