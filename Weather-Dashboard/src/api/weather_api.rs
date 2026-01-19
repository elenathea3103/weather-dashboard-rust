use crate::models::current_weather::{CurrentWeather, ForecastDay};
use anyhow::Result;
use reqwest::blocking::Client;

pub fn get_temperature(lat: f64, lon: f64) -> Result<f64> {
    dotenvy::dotenv().ok();
    let api_key = std::env::var("VISUAL_CROSSING_API_KEY")?;

    let link = format!(
        "https://weather.visualcrossing.com/VisualCrossingWebServices/rest/services/timeline/{},{}?unitGroup=metric&include=current&key={}",
        lat,
        lon,
        api_key
    );

    let response = Client::new().get(&link).send()?;
    let weather = response.json::<CurrentWeather>()?;

    let temp = weather
        .current_conditions
        .ok_or(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "current_conditions",
        ))?
        .temp;

    Ok(temp)
}

pub fn get_forecast_7_days(lat: f64, lon: f64) -> Result<Vec<ForecastDay>> {
    dotenvy::dotenv().ok();
    let api_key = std::env::var("VISUAL_CROSSING_API_KEY")?;

    let link = format!(
        "https://weather.visualcrossing.com/VisualCrossingWebServices/rest/services/timeline/{},{}?unitGroup=metric&include=current&key={}",
        lat,
        lon,
        api_key
    );

    let response = Client::new().get(&link).send()?;
    let weather = response.json::<CurrentWeather>()?;

    let mut days = weather.days.ok_or(std::io::Error::new(
        std::io::ErrorKind::NotFound,
        "forecast_days",
    ))?;

    if !days.is_empty() {
        days.remove(0);
    }

    if days.len() > 7 {
        days.truncate(7);
    }

    Ok(days)
}
