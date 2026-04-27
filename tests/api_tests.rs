use reqwest::Client;
use serde_json::{json, Value};

const BASE_URL: &str = "http://localhost:8000";

#[tokio::test]
async fn test_health_check() {
    let client = Client::new();
    let res = client
        .get(format!("{}/api/v1/health", BASE_URL))
        .send()
        .await
        .expect("Failed to execute request.");
        
    assert!(res.status().is_success());
    
    let body: Value = res.json().await.expect("Failed to parse JSON");
    assert_eq!(body["status"], "ok");
}

#[tokio::test]
async fn test_create_and_get_user() {
    let client = Client::new();
    
    // 1. Create a User
    let create_payload = json!({
        "username": "testuser",
        "email": "test@example.com"
    });
    
    let res = client
        .post(format!("{}/api/v1/users", BASE_URL))
        .json(&create_payload)
        .send()
        .await
        .expect("Failed to execute request.");
        
    assert!(res.status().is_success());
    let created_user: Value = res.json().await.expect("Failed to parse JSON");
    
    assert_eq!(created_user["username"], "testuser");
    assert_eq!(created_user["email"], "test@example.com");
    
    let user_id = created_user["id"].as_str().expect("ID should be a string");
    
    // 2. Get the User
    let get_res = client
        .get(format!("{}/api/v1/users/{}", BASE_URL, user_id))
        .send()
        .await
        .expect("Failed to execute request.");
        
    assert!(get_res.status().is_success());
    let fetched_user: Value = get_res.json().await.expect("Failed to parse JSON");
    
    assert_eq!(fetched_user["id"], user_id);
    assert_eq!(fetched_user["username"], "testuser");
}
