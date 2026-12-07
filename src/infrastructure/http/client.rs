/// Small endpoint builder used as a placeholder for a real HTTP transport.
/// Add `reqwest` (or another HTTP client) when the application needs network calls.
#[derive(Debug, Clone)]
pub struct ApiClient {
    base_url: String,
}

impl ApiClient {
    pub fn new(base_url: impl Into<String>) -> Self {
        let base_url = base_url.into().trim_end_matches('/').to_owned();
        Self { base_url }
    }

    pub fn endpoint(&self, path: &str) -> String {
        format!("{}/{}", self.base_url, path.trim_start_matches('/'))
    }

}

#[cfg(test)]
mod tests {
    use super::ApiClient;

    #[test]
    fn joins_base_url_and_path_without_duplicate_slashes() {
        let client = ApiClient::new("https://api.example.test/");
        assert_eq!(client.endpoint("/v1/health"), "https://api.example.test/v1/health");
    }
}
