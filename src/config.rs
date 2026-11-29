use std::env;

#[derive(Clone)]
pub struct Config {
    pub port: u16,
    pub api_key: String,
    pub database_url: String,
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        let port = env::var("PORT")
            .map_err(|_| "PORT env var not set".to_string())?
            .parse::<u16>()
            .map_err(|_| "PORT must be a valid port number".to_string())?;

        let api_key = env::var("API_KEY")
            .map_err(|_| "API_KEY env var not set".to_string())?;

        let database_url = env::var("DATABASE_URL")
            .map_err(|_| "DATABASE_URL env var not set".to_string())?;

        Ok(Self { port, api_key, database_url })
    }
}
