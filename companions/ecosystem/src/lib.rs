use anyhow::Context as _;
use rayon::prelude::*;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;
use thiserror::Error;
use tracing::{info, instrument};

#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct Config {
    pub host: String,
    pub port: u16,
}

pub fn config_to_json(cfg: &Config) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(cfg)
}

pub fn parse_config(json: &str) -> Result<Config, serde_json::Error> {
    serde_json::from_str(json)
}

#[derive(Debug, Error)]
pub enum AppError {
    #[error("config missing: {0}")]
    Missing(String),
    #[error("io failure")]
    Io(#[from] std::io::Error),
}

pub fn load_text(path: &str) -> Result<String, AppError> {
    Ok(std::fs::read_to_string(path)?)
}

pub fn load_text_with_context(path: &str) -> anyhow::Result<String> {
    let text = std::fs::read_to_string(path).with_context(|| format!("reading config {path}"))?;
    Ok(text)
}

#[instrument]
pub fn traced_double(n: u32) -> u32 {
    info!(n = n, "working");
    n * 2
}

pub fn parse_email(input: &str) -> Option<(String, String)> {
    static EMAIL_RE: OnceLock<Regex> = OnceLock::new();
    let re = EMAIL_RE
        .get_or_init(|| Regex::new(r"(?P<user>\w+)@(?P<host>[\w.]+)").expect("valid lesson regex"));
    let caps = re.captures(input)?;
    Some((caps["user"].to_string(), caps["host"].to_string()))
}

pub fn parallel_square_sum_upto(n: u64) -> u64 {
    (0..n).into_par_iter().map(|i| i * i).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error as _;

    #[test]
    fn config_round_trip() {
        let cfg = Config {
            host: "localhost".into(),
            port: 8080,
        };
        let json = config_to_json(&cfg).expect("serialize config");
        let back: Config = parse_config(&json).expect("deserialize config");
        assert_eq!(back, cfg);
    }

    #[test]
    fn missing_file_becomes_typed_io_error() {
        let err = load_text("definitely-missing-lesson-file.txt")
            .expect_err("missing file must be an error");
        assert_eq!(err.to_string(), "io failure");
        assert!(err.source().is_some());
    }

    #[test]
    fn email_capture_and_parallel_sum_work() {
        assert_eq!(
            parse_email("ada@example.com"),
            Some(("ada".to_string(), "example.com".to_string()))
        );
        assert_eq!(parallel_square_sum_upto(8), 140);
        assert_eq!(traced_double(21), 42);
    }
}
