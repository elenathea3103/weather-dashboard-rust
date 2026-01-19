use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct CurrentWeather {
    #[serde(rename = "currentConditions")]
    pub current_conditions: Option<CurrentConditions>,

    pub days: Option<Vec<ForecastDay>>,
}

#[derive(Debug, Deserialize)]
pub struct CurrentConditions {
    pub temp: f64,
}

#[derive(Debug, Deserialize)]
pub struct ForecastDay {
    pub datetime: String,
    pub tempmax: f64,
    pub tempmin: f64,

    #[serde(default)]
    pub conditions: Option<String>,
}
