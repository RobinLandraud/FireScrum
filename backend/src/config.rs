//! Settings read from the environment once, at startup (template: `.env.template`).

/// Every environment variable the backend needs, checked before anything starts.
pub struct Config {
    /// Postgres connection string.
    pub database_url: String,
}

impl Config {
    /// Reads every variable; the first missing or empty one stops the startup, named but never printed.
    pub fn from_env() -> Result<Self, String> {
        Ok(Self {
            database_url: required("DATABASE_URL")?,
        })
    }
}

/// Value of a variable that must be set and non-empty.
fn required(name: &str) -> Result<String, String> {
    non_empty(name, std::env::var(name).ok())
}

/// Keeps `value` if it holds something other than spaces; the error names the variable, never its value.
fn non_empty(name: &str, value: Option<String>) -> Result<String, String> {
    value
        .filter(|v| !v.trim().is_empty())
        .ok_or_else(|| format!("{name} is missing"))
}

#[cfg(test)]
mod tests {
    use super::non_empty;

    /// A set variable is kept as is.
    #[test]
    fn set_value_is_kept() {
        assert_eq!(non_empty("X", Some("postgres://db".into())), Ok("postgres://db".into()));
    }

    /// An unset variable stops the startup and is named.
    #[test]
    fn missing_value_is_refused() {
        assert_eq!(non_empty("X", None), Err("X is missing".into()));
    }

    /// `X=` or `X=  ` counts as missing.
    #[test]
    fn empty_value_is_refused() {
        assert_eq!(non_empty("X", Some("  ".into())), Err("X is missing".into()));
    }
}
