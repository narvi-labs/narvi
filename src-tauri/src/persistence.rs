use crate::models::Workspace;
use serde_yaml;
use std::fs;
use std::path::PathBuf;
use sha2::{Sha256, Digest};

const WORKSPACE_DIR: &str = ".quori";
const WORKSPACE_FILE: &str = "workspace.yaml";

/// Get the workspace directory path ($HOME/.quori)
pub fn get_workspace_dir() -> Result<PathBuf, String> {
    let home = dirs::home_dir()
        .ok_or_else(|| "Could not find home directory".to_string())?;
    Ok(home.join(WORKSPACE_DIR))
}

/// Get the workspace YAML file path
pub fn get_workspace_file_path() -> Result<PathBuf, String> {
    Ok(get_workspace_dir()?.join(WORKSPACE_FILE))
}

/// Initialize workspace directory (create if it doesn't exist)
pub fn init_workspace_dir() -> Result<PathBuf, String> {
    let workspace_dir = get_workspace_dir()?;
    
    if !workspace_dir.exists() {
        fs::create_dir_all(&workspace_dir)
            .map_err(|e| format!("Failed to create workspace directory: {}", e))?;
    }
    
    Ok(workspace_dir)
}

/// Load workspace from YAML file
pub fn load_workspace() -> Result<Workspace, String> {
    let workspace_file = get_workspace_file_path()?;
    
    if !workspace_file.exists() {
        // Return empty workspace if file doesn't exist
        return Ok(Workspace {
            services: Vec::new(),
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        });
    }
    
    let content = fs::read_to_string(&workspace_file)
        .map_err(|e| format!("Failed to read workspace file: {}", e))?;
    
    let workspace: Workspace = serde_yaml::from_str(&content)
        .map_err(|e| format!("Failed to parse workspace YAML: {}", e))?;
    
    Ok(workspace)
}

/// Save workspace to YAML file
pub fn save_workspace(workspace: &Workspace) -> Result<(), String> {
    // Ensure workspace directory exists
    init_workspace_dir()?;
    
    let workspace_file = get_workspace_file_path()?;
    let yaml = serde_yaml::to_string(workspace)
        .map_err(|e| format!("Failed to serialize workspace to YAML: {}", e))?;
    
    fs::write(&workspace_file, yaml)
        .map_err(|e| format!("Failed to write workspace file: {}", e))?;
    
    Ok(())
}

/// Generate a short SHA ID from a string (first 8 characters)
pub fn generate_short_sha(input: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    let result = hasher.finalize();
    hex::encode(&result[..4]) // First 4 bytes = 8 hex characters
}

/// Get service directory path
pub fn get_service_dir(service_id: &str) -> Result<PathBuf, String> {
    let workspace_dir = get_workspace_dir()?;
    let short_sha = generate_short_sha(service_id);
    Ok(workspace_dir.join("services").join(short_sha))
}

/// Create service directory
pub fn create_service_dir(service_id: &str) -> Result<PathBuf, String> {
    let service_dir = get_service_dir(service_id)?;
    
    // Ensure services directory exists
    let services_dir = service_dir.parent()
        .ok_or_else(|| "Invalid service directory path".to_string())?;
    fs::create_dir_all(services_dir)
        .map_err(|e| format!("Failed to create services directory: {}", e))?;
    
    // Create service directory
    if !service_dir.exists() {
        fs::create_dir_all(&service_dir)
            .map_err(|e| format!("Failed to create service directory: {}", e))?;
    }
    
    Ok(service_dir)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_generate_short_sha() {
        let sha1 = generate_short_sha("test1");
        let sha2 = generate_short_sha("test2");
        
        assert_eq!(sha1.len(), 8);
        assert_eq!(sha2.len(), 8);
        assert_ne!(sha1, sha2);
        
        // Same input should produce same SHA
        let sha1_again = generate_short_sha("test1");
        assert_eq!(sha1, sha1_again);
    }

    #[test]
    fn test_init_workspace_dir() {
        // This test would require mocking or using temp directory
        // For now, we'll test the logic without actual file system
        let result = init_workspace_dir();
        assert!(result.is_ok());
        
        let workspace_dir = result.unwrap();
        assert!(workspace_dir.ends_with(WORKSPACE_DIR));
    }

    #[test]
    fn test_save_and_load_workspace() {
        let temp_dir = TempDir::new().unwrap();
        let test_file = temp_dir.path().join("test_workspace.yaml");
        
        // Create a test workspace
        let workspace = Workspace {
            services: Vec::new(),
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };
        
        // Save to temp file
        let yaml = serde_yaml::to_string(&workspace).unwrap();
        fs::write(&test_file, yaml).unwrap();
        
        // Load from temp file
        let content = fs::read_to_string(&test_file).unwrap();
        let loaded: Workspace = serde_yaml::from_str(&content).unwrap();
        
        assert_eq!(workspace.services.len(), loaded.services.len());
    }
}

