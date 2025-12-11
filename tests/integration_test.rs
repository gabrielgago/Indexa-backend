// Integration tests for the Indexa daemon
// Note: These tests require the daemon to be running

#[cfg(test)]
mod tests {
    use std::time::Duration;
    
    #[tokio::test]
    #[ignore] // Run with: cargo test -- --ignored
    async fn test_health_endpoint() {
        let client = reqwest::Client::new();
        let response = client
            .get("http://localhost:8080/health")
            .timeout(Duration::from_secs(5))
            .send()
            .await;
        
        assert!(response.is_ok(), "Health endpoint should respond");
        let response = response.unwrap();
        assert_eq!(response.status(), 200);
    }
    
    #[tokio::test]
    #[ignore] // Run with: cargo test -- --ignored
    async fn test_search_endpoint() {
        let client = reqwest::Client::new();
        let response = client
            .get("http://localhost:8080/search?q=test&limit=10")
            .timeout(Duration::from_secs(5))
            .send()
            .await;
        
        assert!(response.is_ok(), "Search endpoint should respond");
        let response = response.unwrap();
        assert_eq!(response.status(), 200);
    }
}
