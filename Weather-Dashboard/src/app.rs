use egui::*;

use crate::api::air_pollution_api::{get_air_pollution, AirPollutionResponse};
use crate::api::geocoding_api::get_coordinates;
use crate::api::weather_api::{get_forecast_7_days, get_temperature};
use crate::models::current_weather::ForecastDay;
use crate::models::locations::Location;
use crate::storage::favorites;

use std::sync::mpsc::{self, Receiver};
use std::thread;

struct WeatherJobData {
    location: Location,
    temperature: f64,
    forecast: Vec<ForecastDay>,
    air_pollution: AirPollutionResponse,
}

type WeatherJobResult = Result<WeatherJobData, String>;

pub struct WeatherApp {
    pub city_input: String,

    pub temperature: Option<f64>,
    pub forecast: Option<Vec<ForecastDay>>,
    pub favorites: Vec<Location>,
    pub current_location: Option<Location>,
    pub air_pollution: Option<AirPollutionResponse>,
    pub error_message: Option<String>,

    is_loading: bool,
    weather_receiver: Option<Receiver<WeatherJobResult>>,
}

impl Default for WeatherApp {
    fn default() -> Self {
        Self {
            city_input: String::new(),
            temperature: None,
            forecast: None,
            favorites: favorites::load_favorites(),
            current_location: None,
            air_pollution: None,
            error_message: None,
            is_loading: false,
            weather_receiver: None,
        }
    }
}

impl WeatherApp {
    fn clear_weather_state(&mut self) {
        self.temperature = None;
        self.forecast = None;
        self.air_pollution = None;
        self.error_message = None;
        self.current_location = None;
        self.weather_receiver = None;
    }

    pub fn fetch_weather(&mut self) {
        let city = self.city_input.trim().to_string();

        if city.is_empty() {
            self.error_message = Some("Please enter a city.".into());
            return;
        }

        self.clear_weather_state();
        self.is_loading = true;

        let (tx, rx) = mpsc::channel();
        self.weather_receiver = Some(rx);

        thread::spawn(move || {
            let result: WeatherJobResult = (|| {
                let (lat, lon) = get_coordinates(&city)?;

                let location = Location {
                    city: city.clone(),
                    lat,
                    lon,
                };

                Ok(WeatherJobData {
                    location,
                    temperature: get_temperature(lat, lon)?,
                    forecast: get_forecast_7_days(lat, lon)?,
                    air_pollution: get_air_pollution(lat, lon)?,
                })
            })()
            .map_err(|e: anyhow::Error| e.to_string());

            if let Err(err) = tx.send(result) {
                println!("Failed to send weather result: {}", err);
            }
        });
    }

    pub fn fetch_weather_for_location(&mut self, location: Location) {
        self.clear_weather_state();
        self.is_loading = true;

        let (tx, rx) = mpsc::channel();
        self.weather_receiver = Some(rx);

        thread::spawn(move || {
            let result: WeatherJobResult = (|| {
                let lat = location.lat;
                let lon = location.lon;

                Ok(WeatherJobData {
                    location,
                    temperature: get_temperature(lat, lon)?,
                    forecast: get_forecast_7_days(lat, lon)?,
                    air_pollution: get_air_pollution(lat, lon)?,
                })
            })()
            .map_err(|e: anyhow::Error| e.to_string());

            if let Err(err) = tx.send(result) {
                println!("Failed to send weather result: {}", err);
            }
        });
    }

    pub fn add_favorite(&mut self) {
        let location = match &self.current_location {
            Some(loc) => loc.clone(),
            None => {
                self.error_message = Some("Please search the city first.".into());
                return;
            }
        };

        if location.city.trim().to_lowercase() != self.city_input.trim().to_lowercase() {
            self.error_message = Some("Please press Search before adding to favorites.".into());
            return;
        }

        if !favorites::add_favorite(&mut self.favorites, location) {
            self.error_message = Some("City already in favorites.".into());
        }
    }
}

impl eframe::App for WeatherApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(receiver) = &self.weather_receiver {
            if let Ok(message) = receiver.try_recv() {
                self.weather_receiver = None;
                self.is_loading = false;

                match message {
                    Ok(data) => {
                        self.current_location = Some(data.location);
                        self.temperature = Some(data.temperature);
                        self.forecast = Some(data.forecast);
                        self.air_pollution = Some(data.air_pollution);
                        self.error_message = None;
                    }
                    Err(error_text) => {
                        self.error_message = Some(error_text);
                        self.current_location = None;
                        self.temperature = None;
                        self.forecast = None;
                        self.air_pollution = None;
                    }
                }
            }
        }

        CentralPanel::default().show(ctx, |ui| {
            ScrollArea::vertical().show(ui, |ui| {
                ui.heading("Weather Dashboard");
                ui.add_space(10.0);

                ui.horizontal(|ui| {
                    ui.label("City:");
                    let response = ui.text_edit_singleline(&mut self.city_input);

                    if !self.is_loading {
                        if response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                            self.fetch_weather();
                        }

                        if ui.button("Search").clicked() {
                            self.fetch_weather();
                        }

                        if ui.button("Add to favorites ⭐").clicked() {
                            self.add_favorite();
                        }
                    }
                });

                if self.is_loading {
                    ui.horizontal(|ui| {
                        ui.add(Spinner::new());
                        ui.label("Loading weather data...");
                    });
                }

                if let Some(error_text) = &self.error_message {
                    ui.colored_label(Color32::RED, error_text);
                }

                if let Some(temp) = self.temperature {
                    ui.separator();
                    Frame::group(ui.style())
                        .rounding(8.0)
                        .inner_margin(egui::Margin::same(10.0))
                        .show(ui, |ui| {
                            ui.heading("Current weather");
                            ui.label(format!("Temperature: {:.1} °C", temp));
                        });
                }

                if let Some(forecast) = &self.forecast {
                    ui.separator();
                    ui.heading("7-Day Forecast");

                    Grid::new("forecast_grid")
                        .spacing([40.0, 8.0])
                        .show(ui, |ui| {
                            ui.label("Date");
                            ui.label("Max");
                            ui.label("Min");
                            ui.label("Conditions");
                            ui.end_row();

                            for day in forecast {
                                let conditions =
                                    day.conditions.clone().unwrap_or("unknown".to_string());

                                ui.label(&day.datetime);
                                ui.label(format!("{} °C", day.tempmax));
                                ui.label(format!("{} °C", day.tempmin));
                                ui.label(conditions);
                                ui.end_row();
                            }
                        });
                }

                if let Some(air) = &self.air_pollution {
                    if let Some(first) = air.list.first() {
                        let aqi = first.main.aqi;

                        let (color, text) = match aqi {
                            1 => (Color32::GREEN, "Good"),
                            2 => (Color32::from_rgb(180, 220, 0), "Fair"),
                            3 => (Color32::YELLOW, "Moderate"),
                            4 => (Color32::from_rgb(255, 140, 0), "Poor"),
                            5 => (Color32::RED, "Very Poor"),
                            _ => (Color32::GRAY, "Unknown"),
                        };

                        ui.separator();
                        ui.heading("Air Quality");
                        ui.colored_label(color, format!("AQI: {} ({})", aqi, text));
                    }
                }

                ui.separator();
                ui.heading("Favorite locations");

                let mut location_to_fetch = None;
                let mut city_to_remove = None;

                for loc in &self.favorites {
                    ui.horizontal(|ui| {
                        if ui.button(&loc.city).clicked() {
                            location_to_fetch = Some(loc.clone());
                        }
                        if ui.button("❌").clicked() {
                            city_to_remove = Some(loc.city.clone());
                        }
                    });
                }

                if let Some(loc) = location_to_fetch {
                    self.city_input = loc.city.clone();
                    self.fetch_weather_for_location(loc);
                }

                if let Some(city) = city_to_remove {
                    favorites::remove_favorite(&mut self.favorites, &city);
                }
            });
        });
    }
}
