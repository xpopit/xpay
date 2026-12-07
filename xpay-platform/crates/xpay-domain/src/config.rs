use crate::DomainError;

/// Default demo database URL: a SQLite file under `data/` created on demand.
pub const DEFAULT_DB_URL: &str = "sqlite://data/xpay.db?mode=rwc";
/// Default API listen port.
pub const DEFAULT_API_PORT: u16 = 8080;
/// Default tracing filter when `RUST_LOG` is unset.
pub const DEFAULT_RUST_LOG: &str = "info";
/// Default log output format when `LOG_FORMAT` is unset.
pub const DEFAULT_LOG_FORMAT: LogFormat = LogFormat::Pretty;
/// Real money is OFF by default; demo/test data only.
pub const DEFAULT_REAL_MONEY: bool = false;

/// Log output format selected by `LOG_FORMAT`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogFormat {
    Pretty,
    Json,
}

impl LogFormat {
    pub fn as_str(self) -> &'static str {
        match self {
            LogFormat::Pretty => "pretty",
            LogFormat::Json => "json",
        }
    }
}

/// Process configuration loaded from the environment with safe defaults.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub db_url: String,
    pub api_port: u16,
    pub rust_log: String,
    pub log_format: LogFormat,
    pub real_money: bool,
}

impl Config {
    /// Read configuration from `std::env`. Missing variables fall back to the
    /// documented defaults; present-but-invalid values are an error (fail fast).
    pub fn from_env() -> Result<Config, DomainError> {
        Self::from_lookup(|key| std::env::var(key).ok())
    }

    /// Build configuration from an arbitrary lookup function. Split out from
    /// [`Config::from_env`] so tests are deterministic regardless of the
    /// ambient environment.
    pub fn from_lookup<F>(lookup: F) -> Result<Config, DomainError>
    where
        F: Fn(&str) -> Option<String>,
    {
        let db_url = lookup("DB_URL").unwrap_or_else(|| DEFAULT_DB_URL.to_string());

        let api_port = match lookup("API_PORT") {
            None => DEFAULT_API_PORT,
            Some(raw) => raw.parse::<u16>().map_err(|_| DomainError::InvalidConfig {
                field: "API_PORT",
                reason: format!("expected an integer between 0 and 65535, got {raw:?}"),
            })?,
        };

        let rust_log = lookup("RUST_LOG").unwrap_or_else(|| DEFAULT_RUST_LOG.to_string());

        let log_format = match lookup("LOG_FORMAT") {
            None => DEFAULT_LOG_FORMAT,
            Some(raw) => match raw.to_ascii_lowercase().as_str() {
                "pretty" => LogFormat::Pretty,
                "json" => LogFormat::Json,
                other => {
                    return Err(DomainError::InvalidConfig {
                        field: "LOG_FORMAT",
                        reason: format!("expected \"pretty\" or \"json\", got {other:?}"),
                    })
                }
            },
        };

        let real_money = match lookup("REAL_MONEY") {
            None => DEFAULT_REAL_MONEY,
            Some(raw) => match raw.to_ascii_lowercase().as_str() {
                "true" | "1" | "yes" => true,
                "false" | "0" | "no" => false,
                other => {
                    return Err(DomainError::InvalidConfig {
                        field: "REAL_MONEY",
                        reason: format!("expected a boolean, got {other:?}"),
                    })
                }
            },
        };

        Ok(Config {
            db_url,
            api_port,
            rust_log,
            log_format,
            real_money,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_defaults_when_no_variables_are_set() {
        let config = Config::from_lookup(|_key| None).expect("defaults must be valid");

        assert_eq!(config.db_url, "sqlite://data/xpay.db?mode=rwc");
        assert_eq!(config.api_port, 8080);
        assert_eq!(config.rust_log, "info");
        assert_eq!(config.log_format, LogFormat::Pretty);
        assert!(!config.real_money, "real money must be OFF by default");
    }

    #[test]
    fn config_reads_overrides_from_lookup() {
        let config = Config::from_lookup(|key| match key {
            "DB_URL" => Some("postgres://user:pass@localhost:5432/xpay".to_string()),
            "API_PORT" => Some("18080".to_string()),
            "RUST_LOG" => Some("debug".to_string()),
            "LOG_FORMAT" => Some("json".to_string()),
            "REAL_MONEY" => Some("false".to_string()),
            _ => None,
        })
        .expect("valid overrides");

        assert_eq!(config.db_url, "postgres://user:pass@localhost:5432/xpay");
        assert_eq!(config.api_port, 18080);
        assert_eq!(config.rust_log, "debug");
        assert_eq!(config.log_format, LogFormat::Json);
        assert!(!config.real_money);
    }

    #[test]
    fn config_rejects_invalid_values() {
        let err = Config::from_lookup(|key| (key == "API_PORT").then(|| "not-a-port".to_string()))
            .expect_err("invalid port must fail");
        assert!(matches!(
            err,
            DomainError::InvalidConfig {
                field: "API_PORT",
                ..
            }
        ));

        let err = Config::from_lookup(|key| (key == "LOG_FORMAT").then(|| "yaml".to_string()))
            .expect_err("invalid log format must fail");
        assert!(matches!(
            err,
            DomainError::InvalidConfig {
                field: "LOG_FORMAT",
                ..
            }
        ));
    }
}
