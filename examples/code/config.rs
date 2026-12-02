use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
enum ConfigError {
    MissingEq(String),
    BadNumber { key: String, source: ParseIntError },
    Unknown(String),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::MissingEq(l) => write!(f, "в строке {l:?} нет знака '='"),
            ConfigError::BadNumber { key, source } => write!(f, "ключ {key}: {source}"),
            ConfigError::Unknown(k) => write!(f, "неизвестный ключ {k}"),
        }
    }
}

impl std::error::Error for ConfigError {}

#[derive(Debug, Default)]
struct Config {
    baud: u32,
    retries: u8,
}

fn parse(text: &str) -> Result<Config, ConfigError> {
    let mut cfg = Config::default();
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| ConfigError::MissingEq(line.to_string()))?;
        let (key, value) = (key.trim(), value.trim());
        match key {
            "baud" => {
                cfg.baud = value
                    .parse()
                    .map_err(|e| ConfigError::BadNumber { key: key.into(), source: e })?
            }
            "retries" => {
                cfg.retries = value
                    .parse()
                    .map_err(|e| ConfigError::BadNumber { key: key.into(), source: e })?
            }
            other => return Err(ConfigError::Unknown(other.to_string())),
        }
    }
    Ok(cfg)
}

fn main() {
    let inputs = ["baud = 115200\nretries = 3", "baud = fast", "speed = 1", "baud 9600"];
    for text in inputs {
        match parse(text) {
            Ok(cfg) => println!("ok: {cfg:?}"),
            Err(e) => println!("ошибка: {e}"),
        }
    }
}
