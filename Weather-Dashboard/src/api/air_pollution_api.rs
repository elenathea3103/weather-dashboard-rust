use anyhow::Result;
use reqwest::blocking::Client;
use serde::Deserialize;

#[derive(Deserialize, Clone)]
pub struct AirPollutionResponse {
    pub list: Vec<AirPollutionData>,
}

#[derive(Deserialize, Clone)]
pub struct AirPollutionData {
    pub main: AirQuality,
}

#[derive(Deserialize, Clone)]
pub struct AirQuality {
    pub aqi: i32,
}

pub fn get_air_pollution(lat: f64, lon: f64) -> Result<AirPollutionResponse> {
    dotenvy::dotenv().ok();
    let api_key = std::env::var("OPENWEATHER_API_KEY")?;

    let url = format!(
        "https://api.openweathermap.org/data/2.5/air_pollution?lat={}&lon={}&appid={}",
        lat, lon, api_key
    );

    let response = Client::new().get(&url).send()?;
    Ok(response.json::<AirPollutionResponse>()?)
}
