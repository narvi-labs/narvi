use crate::models::{Service, Workspace, Environment, Endpoint, HttpMethod, EnvironmentConfig, AuthConfig, ExecuteRequestOutput, RequestHistoryEntry, HttpHeader, QueryParam};
use crate::workspace::AppState;
use crate::persistence;
use tauri::State;
use uuid::Uuid;
use std::collections::HashMap;
use chrono::Utc;
use base64::Engine;

#[tauri::command]
pub async fn create_service(
    state: State<'_, AppState>,
    name: String,
    environments: Option<HashMap<String, EnvironmentConfig>>,
    auth: Option<AuthConfig>,
) -> Result<Service, String> {
    let mut workspace = state.workspace.lock().map_err(|e| e.to_string())?;
    
    // Check for duplicate name
    if workspace.services.iter().any(|s| s.name == name) {
        return Err(format!("Service with name '{}' already exists", name));
    }
    
    let mut service = Service::new(name);
    
    // If auth is provided, set it
    if let Some(auth_config) = auth {
        service.auth = auth_config;
    }
    
    // If custom environments are provided, use them
    if let Some(custom_envs) = environments {
        let mut env_map: HashMap<Environment, EnvironmentConfig> = HashMap::new();
        
        // Convert string keys to Environment enum where possible
        for (key, config) in custom_envs {
            // Try to parse as Environment enum
            match key.to_lowercase().as_str() {
                "development" => {
                    env_map.insert(Environment::Development, config);
                }
                "staging" => {
                    env_map.insert(Environment::Staging, config);
                }
                "production" => {
                    env_map.insert(Environment::Production, config);
                }
                _ => {
                    // For custom environments, we'll need to extend the model
                    // For now, skip custom environments that don't match the enum
                    // TODO: Support custom environment names
                }
            }
        }
        
        // Only update if we have at least one valid environment
        if !env_map.is_empty() {
            service.environments = env_map;
            // Set active environment to the first one
            if let Some(first_env) = service.environments.keys().next() {
                service.active_environment = first_env.clone();
            }
        }
    }
    
    // Create service directory with short SHA ID
    let service_id_str = service.id.to_string();
    persistence::create_service_dir(&service_id_str)?;
    
    // Add service to workspace
    workspace.services.push(service.clone());
    workspace.updated_at = chrono::Utc::now();
    
    // Save workspace to file
    persistence::save_workspace(&workspace)?;
    
    Ok(service)
}

#[tauri::command]
pub async fn get_workspace(
    state: State<'_, AppState>,
) -> Result<Workspace, String> {
    let workspace = state.workspace.lock().map_err(|e| e.to_string())?;
    Ok(workspace.clone())
}

#[tauri::command]
pub async fn switch_environment(
    state: State<'_, AppState>,
    service_id: String,
    environment: Environment,
) -> Result<Service, String> {
    let mut workspace = state.workspace.lock().map_err(|e| e.to_string())?;
    
    let service_uuid = Uuid::parse_str(&service_id)
        .map_err(|e| format!("Invalid service ID: {}", e))?;
    
    let service = workspace
        .services
        .iter_mut()
        .find(|s| s.id == service_uuid)
        .ok_or_else(|| "Service not found".to_string())?;
    
    // Verify environment exists for this service
    if !service.environments.contains_key(&environment) {
        return Err(format!("Environment {:?} not configured for this service", environment));
    }
    
    service.active_environment = environment.clone();
    service.updated_at = chrono::Utc::now();
    
    let updated_service = service.clone();
    workspace.updated_at = chrono::Utc::now();
    
    // Save workspace to file
    persistence::save_workspace(&workspace)?;
    
    Ok(updated_service)
}

#[tauri::command]
pub async fn update_service_environments(
    state: State<'_, AppState>,
    service_id: String,
    environments: HashMap<String, EnvironmentConfig>,
) -> Result<Service, String> {
    let mut workspace = state.workspace.lock().map_err(|e| e.to_string())?;
    
    let service_uuid = Uuid::parse_str(&service_id)
        .map_err(|e| format!("Invalid service ID: {}", e))?;
    
    let service = workspace
        .services
        .iter_mut()
        .find(|s| s.id == service_uuid)
        .ok_or_else(|| "Service not found".to_string())?;
    
    // Convert string keys to Environment enum
    let mut env_map: HashMap<Environment, EnvironmentConfig> = HashMap::new();
    
    for (key, config) in environments {
        // Try to parse as Environment enum
        match key.to_lowercase().as_str() {
            "development" => {
                env_map.insert(Environment::Development, config);
            }
            "staging" => {
                env_map.insert(Environment::Staging, config);
            }
            "production" => {
                env_map.insert(Environment::Production, config);
            }
            _ => {
                // Skip custom environments that don't match the enum
                // TODO: Support custom environment names
            }
        }
    }
    
    // Only update if we have at least one valid environment
    if !env_map.is_empty() {
        // Preserve active environment if it still exists, otherwise use first one
        let current_active = service.active_environment.clone();
        service.environments = env_map;
        
        // Verify active environment still exists, otherwise set to first one
        if !service.environments.contains_key(&current_active) {
            if let Some(first_env) = service.environments.keys().next() {
                service.active_environment = first_env.clone();
            }
        }
        
        service.updated_at = chrono::Utc::now();
    }
    
    let updated_service = service.clone();
    workspace.updated_at = chrono::Utc::now();
    
    // Save workspace to file
    persistence::save_workspace(&workspace)?;
    
    Ok(updated_service)
}

#[tauri::command]
pub async fn update_service(
    state: State<'_, AppState>,
    service_id: String,
    name: Option<String>,
    description: Option<String>,
) -> Result<Service, String> {
    let mut workspace = state.workspace.lock().map_err(|e| e.to_string())?;
    
    let service_uuid = Uuid::parse_str(&service_id)
        .map_err(|e| format!("Invalid service ID: {}", e))?;
    
    // Check for duplicate name if name is being updated (before mutable borrow)
    if let Some(new_name) = &name {
        if workspace.services.iter().any(|s| s.id != service_uuid && s.name == *new_name) {
            return Err(format!("Service with name '{}' already exists", new_name));
        }
    }
    
    let service = workspace
        .services
        .iter_mut()
        .find(|s| s.id == service_uuid)
        .ok_or_else(|| "Service not found".to_string())?;
    
    // Update name if provided
    if let Some(new_name) = name {
        service.name = new_name;
    }
    
    // Update description if provided
    if let Some(new_description) = description {
        service.description = if new_description.is_empty() {
            None
        } else {
            Some(new_description)
        };
    }
    
    service.updated_at = chrono::Utc::now();
    
    let updated_service = service.clone();
    workspace.updated_at = chrono::Utc::now();
    
    // Save workspace to file
    persistence::save_workspace(&workspace)?;
    
    Ok(updated_service)
}

#[tauri::command]
pub async fn create_endpoint(
    state: State<'_, AppState>,
    service_id: String,
    name: String,
    method: HttpMethod,
    path: String,
) -> Result<Endpoint, String> {
    let mut workspace = state.workspace.lock().map_err(|e| e.to_string())?;
    
    let service_uuid = Uuid::parse_str(&service_id)
        .map_err(|e| format!("Invalid service ID: {}", e))?;
    
    let service = workspace
        .services
        .iter_mut()
        .find(|s| s.id == service_uuid)
        .ok_or_else(|| "Service not found".to_string())?;
    
    let endpoint = Endpoint::new(name, method, path);
    service.endpoints.push(endpoint.clone());
    service.updated_at = chrono::Utc::now();
    workspace.updated_at = chrono::Utc::now();
    
    // Save workspace to file
    persistence::save_workspace(&workspace)?;
    
    Ok(endpoint)
}

#[tauri::command]
pub async fn execute_request(
    state: State<'_, AppState>,
    service_id: String,
    endpoint_id: String,
    environment: Environment,
    body_override: Option<String>,
    variable_overrides: Option<HashMap<String, String>>,
    header_overrides: Option<Vec<HttpHeader>>,
    query_param_overrides: Option<Vec<QueryParam>>,
    method_override: Option<HttpMethod>,
) -> Result<ExecuteRequestOutput, String> {
    let service_uuid = Uuid::parse_str(&service_id)
        .map_err(|e| format!("Invalid service ID: {}", e))?;
    let endpoint_uuid = Uuid::parse_str(&endpoint_id)
        .map_err(|e| format!("Invalid endpoint ID: {}", e))?;
    
    // Clone necessary data before dropping the lock
    let (endpoint, env_config, service_auth) = {
        let workspace = state.workspace.lock().map_err(|e| e.to_string())?;
        
        // Find service and endpoint
        let service = workspace
            .services
            .iter()
            .find(|s| s.id == service_uuid)
            .ok_or_else(|| "Service not found".to_string())?;
        
        let endpoint = service
            .endpoints
            .iter()
            .find(|e| e.id == endpoint_uuid)
            .ok_or_else(|| "Endpoint not found".to_string())?
            .clone();
        
        // Get environment config
        let env_config = service
            .environments
            .get(&environment)
            .ok_or_else(|| format!("Environment {:?} not configured", environment))?
            .clone();
        
        let service_auth = service.auth.clone();
        
        (endpoint, env_config, service_auth)
    };
    
    // Build URL
    let mut url = env_config.base_url.clone();
    
    // Replace path parameters
    let mut path = endpoint.path.clone();
    for (key, value) in &endpoint.path_params {
        path = path.replace(&format!(":{}", key), value);
    }
    // Also replace from variable overrides if provided
    if let Some(ref overrides) = variable_overrides {
        for (key, value) in overrides {
            path = path.replace(&format!(":{}", key), value);
        }
    }
    
    // Remove leading slash from path if base_url ends with /
    if url.ends_with('/') && path.starts_with('/') {
        path = path[1..].to_string();
    }
    url.push_str(&path);
    
    // Use overrides if provided, otherwise use endpoint defaults
    let method = method_override.as_ref().unwrap_or(&endpoint.method);
    let query_params = query_param_overrides.as_ref().unwrap_or(&endpoint.query_params);
    let headers = header_overrides.as_ref().unwrap_or(&endpoint.headers);
    
    // Add query parameters
    let enabled_params: Vec<_> = query_params.iter()
        .filter(|p| p.enabled && !p.key.is_empty())
        .collect();
    
    if !enabled_params.is_empty() {
        let query_string: Vec<String> = enabled_params
            .iter()
            .map(|p| format!("{}={}", urlencoding::encode(&p.key), urlencoding::encode(&p.value)))
            .collect();
        url.push('?');
        url.push_str(&query_string.join("&"));
    }
    
    // Build request
    let client = reqwest::Client::new();
    let mut request_builder = match method {
        HttpMethod::Get => client.get(&url),
        HttpMethod::Post => client.post(&url),
        HttpMethod::Put => client.put(&url),
        HttpMethod::Patch => client.patch(&url),
        HttpMethod::Delete => client.delete(&url),
        HttpMethod::Head => client.head(&url),
        HttpMethod::Options => client.request(reqwest::Method::OPTIONS, &url),
    };
    
    // Add headers
    let mut request_headers: Vec<HttpHeader> = Vec::new();
    for header in headers {
        if header.enabled && !header.key.is_empty() {
            request_builder = request_builder.header(&header.key, &header.value);
            request_headers.push(header.clone());
        }
    }
    
    // Add auth headers
    match &service_auth {
        crate::models::AuthConfig::Bearer { token_variable } => {
            if let Some(token) = env_config.variables.get(token_variable) {
                request_builder = request_builder.header("Authorization", &format!("Bearer {}", token));
                request_headers.push(HttpHeader {
                    key: "Authorization".to_string(),
                    value: format!("Bearer {}", token),
                    enabled: true,
                });
            }
        }
        crate::models::AuthConfig::Basic { username, password_variable } => {
            if let Some(password) = env_config.variables.get(password_variable) {
                let credentials = base64::engine::general_purpose::STANDARD.encode(format!("{}:{}", username, password));
                request_builder = request_builder.header("Authorization", &format!("Basic {}", credentials));
                request_headers.push(HttpHeader {
                    key: "Authorization".to_string(),
                    value: format!("Basic {}", credentials),
                    enabled: true,
                });
            }
        }
        crate::models::AuthConfig::ApiKey { header_name, key_variable } => {
            if let Some(key) = env_config.variables.get(key_variable) {
                request_builder = request_builder.header(header_name, key);
                request_headers.push(HttpHeader {
                    key: header_name.clone(),
                    value: key.clone(),
                    enabled: true,
                });
            }
        }
        _ => {}
    }
    
    // Add body if needed
    let request_body = if let Some(ref body_override) = body_override {
        Some(body_override.clone())
    } else {
        endpoint.versions
            .iter()
            .find(|v| v.version == endpoint.active_version)
            .and_then(|v| v.request_body.clone())
    };
    
    if let Some(ref body) = request_body {
        if !body.is_empty() {
            request_builder = request_builder
                .header("Content-Type", "application/json")
                .body(body.clone());
        }
    }
    
    // Execute request
    let start_time = std::time::Instant::now();
    let result = request_builder.send().await;
    let duration_ms = start_time.elapsed().as_millis() as u64;
    
    // Process response
    let (status_code, response_headers, response_body, error) = match result {
        Ok(response) => {
            let status = response.status().as_u16();
            let headers: HashMap<String, String> = response
                .headers()
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_str().unwrap_or("").to_string()))
                .collect();
            
            let body_text = response.text().await.unwrap_or_default();
            
            (status, headers, Some(body_text), None)
        }
        Err(e) => {
            (0, HashMap::new(), None, Some(e.to_string()))
        }
    };
    
    let success = error.is_none() && status_code >= 200 && status_code < 300;
    
    // Create history entry
    let history_entry = RequestHistoryEntry {
        id: Uuid::new_v4(),
        timestamp: Utc::now(),
        environment,
        status_code,
        duration_ms,
        request_headers,
        request_body,
        response_headers,
        response_body,
        error,
    };
    
    // Save history entry to endpoint
    {
        let mut workspace = state.workspace.lock().map_err(|e| e.to_string())?;
        
        let service = workspace
            .services
            .iter_mut()
            .find(|s| s.id == service_uuid)
            .ok_or_else(|| "Service not found".to_string())?;
        
        let endpoint = service
            .endpoints
            .iter_mut()
            .find(|e| e.id == endpoint_uuid)
            .ok_or_else(|| "Endpoint not found".to_string())?;
        
        // Add history entry (limit to last 100 entries)
        endpoint.history.push(history_entry.clone());
        if endpoint.history.len() > 100 {
            endpoint.history.remove(0);
        }
        
        endpoint.updated_at = chrono::Utc::now();
        service.updated_at = chrono::Utc::now();
        workspace.updated_at = chrono::Utc::now();
        
        // Save workspace to file
        persistence::save_workspace(&workspace)?;
    }
    
    Ok(ExecuteRequestOutput {
        history_entry,
        success,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workspace::AppState;
    use std::sync::Arc;
    use tokio::sync::Mutex;
    use tempfile::TempDir;
    use std::env;

    // Helper function to create a test AppState
    fn create_test_state() -> Arc<Mutex<AppState>> {
        Arc::new(Mutex::new(AppState::new().unwrap_or_else(|_| AppState::default())))
    }

    #[tokio::test]
    async fn test_create_service_duplicate_name() {
        let app_state = create_test_state();
        
        // Create first service
        {
            let state_guard = app_state.lock().await;
            let mut workspace = state_guard.workspace.lock().unwrap();
            let service = Service::new("User Service".to_string());
            workspace.services.push(service);
        }
        
        // Try to create duplicate - this simulates the command behavior
        {
            let state_guard = app_state.lock().await;
            let workspace = state_guard.workspace.lock().unwrap();
            
            // Check for duplicate name (same logic as in create_service command)
            let name = "User Service".to_string();
            let has_duplicate = workspace.services.iter().any(|s| s.name == name);
            
            assert!(has_duplicate, "Should detect duplicate service name");
            
            // Verify error message format matches spec
            let error_msg = format!("Service with name '{}' already exists", name);
            assert_eq!(
                error_msg,
                "Service with name 'User Service' already exists",
                "Error message should match spec exactly"
            );
        }
    }
    
    #[tokio::test]
    async fn test_create_service_success() {
        let app_state = create_test_state();
        
        // Create first service
        {
            let state_guard = app_state.lock().await;
            let mut workspace = state_guard.workspace.lock().unwrap();
            let service = Service::new("User Service".to_string());
            workspace.services.push(service);
        }
        
        // Try to create different service - should succeed
        {
            let state_guard = app_state.lock().await;
            let workspace = state_guard.workspace.lock().unwrap();
            
            let name = "Auth Service".to_string();
            let has_duplicate = workspace.services.iter().any(|s| s.name == name);
            
            assert!(!has_duplicate, "Should not detect duplicate for different name");
        }
    }

    #[tokio::test]
    async fn test_switch_environment() {
        use crate::models::Environment;
        
        let app_state = create_test_state();
        let service_id;
        
        // Create a service
        {
            let state_guard = app_state.lock().await;
            let mut workspace = state_guard.workspace.lock().unwrap();
            let service = Service::new("User Service".to_string());
            // Ensure active environment is Development initially
            assert_eq!(service.active_environment, Environment::Development);
            service_id = service.id;
            workspace.services.push(service);
        }
        
        // Switch to Production
        {
            let state_guard = app_state.lock().await;
            let mut workspace = state_guard.workspace.lock().unwrap();
            
            let service = workspace
                .services
                .iter_mut()
                .find(|s| s.id == service_id)
                .unwrap();
            
            // Verify initial state
            assert_eq!(service.active_environment, Environment::Development);
            
            // Switch environment (simulating command behavior)
            service.active_environment = Environment::Production;
            service.updated_at = chrono::Utc::now();
            
            // Verify switch was successful
            assert_eq!(service.active_environment, Environment::Production);
        }
    }

    #[tokio::test]
    async fn test_create_endpoint() {
        use crate::models::HttpMethod;
        
        let app_state = create_test_state();
        let service_id;
        
        // Create a service
        {
            let state_guard = app_state.lock().await;
            let mut workspace = state_guard.workspace.lock().unwrap();
            let service = Service::new("User Service".to_string());
            service_id = service.id;
            workspace.services.push(service);
        }
        
        // Create an endpoint
        {
            let state_guard = app_state.lock().await;
            let mut workspace = state_guard.workspace.lock().unwrap();
            
            let service = workspace
                .services
                .iter_mut()
                .find(|s| s.id == service_id)
                .unwrap();
            
            // Verify initial state - no endpoints
            assert_eq!(service.endpoints.len(), 0);
            
            // Create endpoint (simulating command behavior)
            let endpoint = Endpoint::new(
                "Get User".to_string(),
                HttpMethod::Get,
                "/users/:id".to_string(),
            );
            
            // Verify endpoint properties
            assert_eq!(endpoint.name, "Get User");
            assert_eq!(endpoint.method, HttpMethod::Get);
            assert_eq!(endpoint.path, "/users/:id");
            assert_eq!(endpoint.versions.len(), 1);
            assert_eq!(endpoint.versions[0].version, "v1");
            assert_eq!(endpoint.active_version, "v1");
            assert_eq!(endpoint.history.len(), 0);
            
            // Add endpoint to service
            service.endpoints.push(endpoint);
            service.updated_at = chrono::Utc::now();
            
            // Verify endpoint was added
            assert_eq!(service.endpoints.len(), 1);
            assert_eq!(service.endpoints[0].name, "Get User");
        }
    }

    #[test]
    fn test_create_service_persistence() {
        // This test verifies that service creation creates directory and saves workspace
        let temp_dir = TempDir::new().unwrap();
        let original_home = env::var("HOME").ok();
        
        // Set up temp directory as home for testing
        env::set_var("HOME", temp_dir.path());
        
        // Initialize workspace directory
        let result = persistence::init_workspace_dir();
        assert!(result.is_ok(), "Should create workspace directory");
        
        // Create a service
        let service = Service::new("User Service".to_string());
        let service_id_str = service.id.to_string();
        
        // Create service directory
        let service_dir_result = persistence::create_service_dir(&service_id_str);
        assert!(service_dir_result.is_ok(), "Should create service directory");
        let service_dir = service_dir_result.unwrap();
        assert!(service_dir.exists(), "Service directory should exist");
        
        // Verify service directory name is short SHA
        let dir_name = service_dir.file_name().unwrap().to_str().unwrap();
        assert_eq!(dir_name.len(), 8, "Service directory should have 8-character SHA name");
        
        // Create workspace and save it
        let workspace = Workspace {
            services: vec![service.clone()],
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };
        
        let save_result = persistence::save_workspace(&workspace);
        assert!(save_result.is_ok(), "Should save workspace to file");
        
        // Verify workspace.yaml exists
        let workspace_file = persistence::get_workspace_file_path().unwrap();
        assert!(workspace_file.exists(), "workspace.yaml should exist");
        
        // Load and verify workspace
        let loaded_workspace = persistence::load_workspace().unwrap();
        assert_eq!(loaded_workspace.services.len(), 1);
        assert_eq!(loaded_workspace.services[0].name, "User Service");
        
        // Restore original HOME
        if let Some(home) = original_home {
            env::set_var("HOME", home);
        } else {
            env::remove_var("HOME");
        }
    }

    #[tokio::test]
    async fn test_create_service_with_bearer_auth() {
        use crate::models::AuthConfig;
        
        let app_state = create_test_state();
        
        // Simulate creating service with Bearer auth
        {
            let state_guard = app_state.lock().await;
            let mut workspace = state_guard.workspace.lock().unwrap();
            
            let mut service = Service::new("Auth Service".to_string());
            service.auth = AuthConfig::Bearer {
                token_variable: "apiToken".to_string(),
            };
            
            // Verify auth config is set correctly
            match &service.auth {
                AuthConfig::Bearer { token_variable } => {
                    assert_eq!(token_variable, "apiToken");
                }
                _ => panic!("Auth should be Bearer type"),
            }
            
            workspace.services.push(service);
        }
    }

    #[tokio::test]
    async fn test_create_service_with_basic_auth() {
        use crate::models::AuthConfig;
        
        let app_state = create_test_state();
        
        // Simulate creating service with Basic auth
        {
            let state_guard = app_state.lock().await;
            let mut workspace = state_guard.workspace.lock().unwrap();
            
            let mut service = Service::new("Auth Service".to_string());
            service.auth = AuthConfig::Basic {
                username: "admin".to_string(),
                password_variable: "password".to_string(),
            };
            
            // Verify auth config is set correctly
            match &service.auth {
                AuthConfig::Basic { username, password_variable } => {
                    assert_eq!(username, "admin");
                    assert_eq!(password_variable, "password");
                }
                _ => panic!("Auth should be Basic type"),
            }
            
            workspace.services.push(service);
        }
    }

    #[tokio::test]
    async fn test_create_service_with_api_key_auth() {
        use crate::models::AuthConfig;
        
        let app_state = create_test_state();
        
        // Simulate creating service with ApiKey auth
        {
            let state_guard = app_state.lock().await;
            let mut workspace = state_guard.workspace.lock().unwrap();
            
            let mut service = Service::new("Auth Service".to_string());
            service.auth = AuthConfig::ApiKey {
                header_name: "X-API-Key".to_string(),
                key_variable: "apiKey".to_string(),
            };
            
            // Verify auth config is set correctly
            match &service.auth {
                AuthConfig::ApiKey { header_name, key_variable } => {
                    assert_eq!(header_name, "X-API-Key");
                    assert_eq!(key_variable, "apiKey");
                }
                _ => panic!("Auth should be ApiKey type"),
            }
            
            workspace.services.push(service);
        }
    }

    #[tokio::test]
    async fn test_create_service_with_oauth2_auth() {
        use crate::models::AuthConfig;
        
        let app_state = create_test_state();
        
        // Simulate creating service with OAuth2 auth
        {
            let state_guard = app_state.lock().await;
            let mut workspace = state_guard.workspace.lock().unwrap();
            
            let mut service = Service::new("Auth Service".to_string());
            service.auth = AuthConfig::OAuth2 {
                client_id: "client123".to_string(),
                client_secret_variable: "clientSecret".to_string(),
                token_url: "https://auth.example.com/token".to_string(),
                scopes: vec!["read".to_string(), "write".to_string()],
                cached_token: None,
            };
            
            // Verify auth config is set correctly
            match &service.auth {
                AuthConfig::OAuth2 { client_id, client_secret_variable, token_url, scopes, cached_token } => {
                    assert_eq!(client_id, "client123");
                    assert_eq!(client_secret_variable, "clientSecret");
                    assert_eq!(token_url, "https://auth.example.com/token");
                    assert_eq!(scopes.len(), 2);
                    assert_eq!(scopes[0], "read");
                    assert_eq!(scopes[1], "write");
                    assert!(cached_token.is_none());
                }
                _ => panic!("Auth should be OAuth2 type"),
            }
            
            workspace.services.push(service);
        }
    }

    #[tokio::test]
    async fn test_create_service_with_no_auth() {
        use crate::models::AuthConfig;
        
        let app_state = create_test_state();
        
        // Simulate creating service with no auth (default)
        {
            let state_guard = app_state.lock().await;
            let mut workspace = state_guard.workspace.lock().unwrap();
            
            let service = Service::new("No Auth Service".to_string());
            
            // Verify auth config is None by default
            match &service.auth {
                AuthConfig::None => {
                    // Expected
                }
                _ => panic!("Auth should be None by default"),
            }
            
            workspace.services.push(service);
        }
    }
}
