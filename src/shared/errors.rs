/// Application-boundary result type for fallible infrastructure and use-case code.
pub type AppResult<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;
