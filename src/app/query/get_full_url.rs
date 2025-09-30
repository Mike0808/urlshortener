pub struct GetFullUrl;

impl GetFullUrl {
    pub async fn execute(&self, short_url: String) -> Result<String, String> {
        Ok("".to_owned())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn test_get_full_url() {
        let get_full_url = GetFullUrl;
        let result = get_full_url.execute("short".to_string()).await;
        assert_ne!(result, Ok("123".to_owned()))
    }
}
