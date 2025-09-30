use crate::id_provider::IdProvider;

pub trait CreateShortUrlRepository {
    fn save(&self, full_url: String, id: String) -> Result<(), String>;
}

pub struct CreateShortUrl<I, R>
where
    I: IdProvider,
    R: CreateShortUrlRepository,
{
    id_provider: I,
    repository: R,
}

impl<I, R> CreateShortUrl<I, R>
where
    I: IdProvider,
    R: CreateShortUrlRepository,
{
    pub fn new(id_provider: I, repository: R) -> Self {
        Self {
            id_provider,
            repository,
        }
    }
    pub async fn execute(&self, full_url: String) -> Result<String, String> {
        let id = self.id_provider.generate_id();
        self.repository.save(full_url, id.clone())?;
        Ok(id)
    }
}
#[cfg(test)]
mod tests {
    use dashmap::DashMap;

    use crate::app::adapters::inmemory::InMemoryRepository;
    use std::sync::Arc;

    use super::*;
    #[tokio::test]
    async fn test_get_short_url() {
        let id_provider = crate::id_provider::FakeIdProvider::new("short".to_string());
        let store = Arc::new(DashMap::new());
        let repository = InMemoryRepository::new(store);
        let create_short_url = CreateShortUrl::new(id_provider, repository);

        let result = create_short_url
            .execute("https://www.google.com".to_string())
            .await;
        assert_ne!(result, Ok("".to_owned()))
    }
    #[tokio::test]
    async fn test_get_two_different_short_urls() {
        let id_provider = crate::id_provider::NanoIdProvider;
        let store = Arc::new(DashMap::new());
        let repository = InMemoryRepository::new(store);
        let create_short_url = CreateShortUrl::new(id_provider, repository);

        let result1 = create_short_url
            .execute("https://www.google.com".to_string())
            .await;
        let result2 = create_short_url
            .execute("https://www.google.com".to_string())
            .await;
        assert_ne!(result1, result2);
    }
    #[tokio::test]
    
}
