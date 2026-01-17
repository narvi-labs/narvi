use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AppConfig {
    Theme(Theme),
    Proxy(ProxyConfig),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {    
    Light,
    Dark,
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub struct ProxyConfig {
    pub url: String,
    pub port: u16,
}

// ============================================================================
// ENVIRONMENT & CONFIGURATION
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum Environment {
    Development,
    Staging,
    Production,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnvironmentConfig {
    pub base_url: String,
    pub variables: HashMap<String, String>,
}

// ============================================================================
// AUTHENTICATION
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum AuthConfig {
    #[serde(rename_all = "camelCase")]
    None,
    
    #[serde(rename_all = "camelCase")]
    Bearer { 
        token_variable: String, // References env variable name
    },
    
    #[serde(rename_all = "camelCase")]
    Basic { 
        username: String,
        password_variable: String,
    },
    
    #[serde(rename_all = "camelCase")]
    ApiKey {
        header_name: String,
        key_variable: String,
    },
    
    #[serde(rename_all = "camelCase")]
    OAuth2 {
        client_id: String,
        client_secret_variable: String,
        token_url: String,
        scopes: Vec<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        cached_token: Option<String>, // Runtime only, not persisted
    },
}

// ============================================================================
// HTTP MODELS
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "UPPERCASE")]
pub enum HttpMethod {
    Get,
    Post,
    Put,
    Patch,
    Delete,
    Head,
    Options,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HttpHeader {
    pub key: String,
    pub value: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueryParam {
    pub key: String,
    pub value: String,
    pub enabled: bool,
}

// ============================================================================
// VERSIONED BODIES
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BodyVersion {
    pub version: String, // "v1", "v2", etc.
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_body: Option<String>, // JSON string
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_response: Option<String>, // JSON string
    pub created_at: DateTime<Utc>,
    pub created_by: Option<String>, // Git user
}

// ============================================================================
// REQUEST HISTORY
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RequestHistoryEntry {
    pub id: Uuid,
    pub timestamp: DateTime<Utc>,
    pub environment: Environment,
    pub status_code: u16,
    pub duration_ms: u64,
    pub request_headers: Vec<HttpHeader>,
    pub request_body: Option<String>,
    pub response_headers: HashMap<String, String>,
    pub response_body: Option<String>,
    pub error: Option<String>,
}

// ============================================================================
// ENDPOINT
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Endpoint {
    pub id: Uuid,
    pub name: String,
    pub method: HttpMethod,
    pub path: String, // e.g., "/users/:id"
    pub description: Option<String>,
    
    // Request configuration
    pub headers: Vec<HttpHeader>,
    pub query_params: Vec<QueryParam>,
    pub path_params: HashMap<String, String>, // e.g., {"id": "123"}
    
    // Versioning
    pub versions: Vec<BodyVersion>,
    pub active_version: String, // Current version being used
    
    // History
    #[serde(default)]
    pub history: Vec<RequestHistoryEntry>,
    
    // Metadata
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

// ============================================================================
// SERVICE
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Service {
    pub id: Uuid,
    pub name: String, // Unique identifier
    pub description: Option<String>,
    
    // Environment configuration
    pub environments: HashMap<Environment, EnvironmentConfig>,
    pub active_environment: Environment,
    
    // Authentication
    pub auth: AuthConfig,
    
    // Endpoints
    pub endpoints: Vec<Endpoint>,
    
    // Metadata
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    
    // Git sync
    #[serde(skip_serializing_if = "Option::is_none")]
    pub git_remote: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_synced: Option<DateTime<Utc>>,
}

// ============================================================================
// WORKSPACE (Root container)
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Workspace {
    pub services: Vec<Service>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

// ============================================================================
// REQUEST EXECUTION MODELS
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExecuteRequestInput {
    pub service_id: Uuid,
    pub endpoint_id: Uuid,
    pub environment: Environment,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body_override: Option<String>, // Override version body
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variable_overrides: Option<HashMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub header_overrides: Option<Vec<HttpHeader>>, // Override endpoint headers with current editor state
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query_param_overrides: Option<Vec<QueryParam>>, // Override endpoint query params with current editor state
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method_override: Option<HttpMethod>, // Override endpoint method with current editor state
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExecuteRequestOutput {
    pub history_entry: RequestHistoryEntry,
    pub success: bool,
}

// ============================================================================
// HELPER IMPLEMENTATIONS
// ============================================================================

impl Default for AuthConfig {
    fn default() -> Self {
        AuthConfig::None
    }
}

impl Service {
    pub fn new(name: String) -> Self {
        let now = Utc::now();
        let mut environments = HashMap::new();
        
        // Create default environments
        environments.insert(
            Environment::Development,
            EnvironmentConfig {
                base_url: "http://localhost:8080".to_string(),
                variables: HashMap::new(),
            },
        );
        environments.insert(
            Environment::Staging,
            EnvironmentConfig {
                base_url: "https://staging.example.com".to_string(),
                variables: HashMap::new(),
            },
        );
        environments.insert(
            Environment::Production,
            EnvironmentConfig {
                base_url: "https://api.example.com".to_string(),
                variables: HashMap::new(),
            },
        );
        
        Self {
            id: Uuid::new_v4(),
            name,
            description: None,
            environments,
            active_environment: Environment::Development,
            auth: AuthConfig::None,
            endpoints: Vec::new(),
            created_at: now,
            updated_at: now,
            git_remote: None,
            last_synced: None,
        }
    }
}

impl Endpoint {
    pub fn new(name: String, method: HttpMethod, path: String) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            name,
            method,
            path,
            description: None,
            headers: Vec::new(),
            query_params: Vec::new(),
            path_params: HashMap::new(),
            versions: vec![BodyVersion {
                version: "v1".to_string(),
                description: Some("Initial version".to_string()),
                request_body: None,
                expected_response: None,
                created_at: now,
                created_by: None,
            }],
            active_version: "v1".to_string(),
            history: Vec::new(),
            created_at: now,
            updated_at: now,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_service_creation_with_default_environments() {
        let service = Service::new("User Service".to_string());
        
        // Verify service name
        assert_eq!(service.name, "User Service");
        
        // Verify it has 3 default environments
        assert_eq!(service.environments.len(), 3);
        assert!(service.environments.contains_key(&Environment::Development));
        assert!(service.environments.contains_key(&Environment::Staging));
        assert!(service.environments.contains_key(&Environment::Production));
        
        // Verify active environment is Development
        assert_eq!(service.active_environment, Environment::Development);
        
        // Verify no authentication configured
        matches!(service.auth, AuthConfig::None);
        
        // Verify 0 endpoints
        assert_eq!(service.endpoints.len(), 0);
        
        // Verify default environment base URLs
        let dev_env = service.environments.get(&Environment::Development).unwrap();
        assert_eq!(dev_env.base_url, "http://localhost:8080");
        
        let staging_env = service.environments.get(&Environment::Staging).unwrap();
        assert_eq!(staging_env.base_url, "https://staging.example.com");
        
        let prod_env = service.environments.get(&Environment::Production).unwrap();
        assert_eq!(prod_env.base_url, "https://api.example.com");
    }
}
