use serde::Deserialize;
use rust_decimal::Decimal;
use crate::errors::AppError;

#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    pub app: AppSettings,
    pub database: DatabaseSettings,
    pub cache: CacheSettings,
    pub meta: MetaSettings,
    pub pricing: PricingSettings,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AppSettings {
    pub name: String,
    pub env: String,
    pub port: u16,
    pub api_key: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DatabaseSettings {
    pub postgres_url: String,
    pub mongo_uri: String,
    pub mongo_db_name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CacheSettings {
    pub redis_url: String,
    /// Rate limit: max requests per window
    pub rate_limit_max: u32,
    /// Rate limit window in seconds
    pub rate_limit_window_secs: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MetaSettings {
    pub access_token: String,
    pub phone_number_id: String,
    pub webhook_verify_token: String,
    pub api_version: String,
    pub api_base_url: String,
}

impl MetaSettings {
    pub fn messages_url(&self) -> String {
        format!(
            "{}/{}/{}/messages",
            self.api_base_url, self.api_version, self.phone_number_id
        )
    }
}

/// Cost per conversation category in USD.
/// Configurable via env; defaults reflect approximate Meta pricing.
#[derive(Debug, Clone, Deserialize)]
pub struct PricingSettings {
    /// Marketing conversation cost (USD)
    pub marketing: Decimal,
    /// Utility conversation cost (USD)
    pub utility: Decimal,
    /// Authentication conversation cost (USD)
    pub authentication: Decimal,
    /// Service / free-tier conversation cost (USD)
    pub service: Decimal,
}

impl Default for PricingSettings {
    fn default() -> Self {
        Self {
            marketing: Decimal::new(55, 3),      // 0.055
            utility: Decimal::new(14, 3),        // 0.014
            authentication: Decimal::new(35, 3), // 0.035
            service: Decimal::new(0, 0),         // 0.000 (free)
        }
    }
}

impl AppConfig {
    pub fn from_env() -> Result<Self, AppError> {
        let config = config::Config::builder()
            .add_source(
                config::Environment::default()
                    .separator("__")
                    .try_parsing(true),
            )
            .set_default("app__name", "api-integrasi-meta")?
            .set_default("app__env", "development")?
            .set_default("app__port", 8080)?
            .set_default("cache__rate_limit_max", 100)?
            .set_default("cache__rate_limit_window_secs", 60)?
            .set_default("meta__api_version", "v19.0")?
            .set_default("meta__api_base_url", "https://graph.facebook.com")?
            .set_default("pricing__marketing", "0.055")?
            .set_default("pricing__utility", "0.014")?
            .set_default("pricing__authentication", "0.035")?
            .set_default("pricing__service", "0.000")?
            .build()
            .map_err(|e| AppError::ConfigError(e.to_string()))?;

        config
            .try_deserialize::<AppConfig>()
            .map_err(|e| AppError::ConfigError(e.to_string()))
    }

    /// Resolve cost for a given message category string.
    pub fn cost_for_category(&self, category: &str) -> Decimal {
        match category.to_lowercase().as_str() {
            "marketing" => self.pricing.marketing,
            "utility" => self.pricing.utility,
            "authentication" => self.pricing.authentication,
            _ => self.pricing.service,
        }
    }
}
