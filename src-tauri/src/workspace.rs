use crate::models::Workspace;
use crate::persistence;
use std::sync::Mutex;

pub struct AppState {
    pub workspace: Mutex<Workspace>,
}

impl AppState {
    pub fn new() -> Result<Self, String> {
        // Initialize workspace directory
        persistence::init_workspace_dir()?;
        
        // Load workspace from file (or create empty one)
        let workspace = persistence::load_workspace()?;
        
        Ok(Self {
            workspace: Mutex::new(workspace),
        })
    }
}

impl Default for AppState {
    fn default() -> Self {
        // Fallback to empty workspace if initialization fails
        Self {
            workspace: Mutex::new(Workspace {
                services: Vec::new(),
                created_at: chrono::Utc::now(),
                updated_at: chrono::Utc::now(),
            }),
        }
    }
}

