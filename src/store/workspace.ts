import { defineStore } from "pinia";
import type { Service, Workspace, Environment, Endpoint, HttpMethod, EnvironmentConfig, AuthConfig } from "../types/models";
import { createService, getWorkspace, switchEnvironment, createEndpoint } from "../api/tauri";

export const useWorkspaceStore = defineStore("workspace", {
  state: (): { 
    workspace: Workspace | null; 
    isLoading: boolean; 
    error: string | null;
  } => ({
    workspace: null,
    isLoading: false,
    error: null,
  }),
  
  actions: {
    async loadWorkspace() {
      this.isLoading = true;
      this.error = null;
      try {
        this.workspace = await getWorkspace();
        this.isLoading = false;
      } catch (error) {
        this.error = error instanceof Error ? error.message : "Failed to load workspace";
        this.isLoading = false;
      }
    },
    
    async addService(name: string, environments?: Record<string, EnvironmentConfig>, auth?: AuthConfig): Promise<Service> {
      this.isLoading = true;
      this.error = null;
      try {
        const service = await createService(name, environments, auth);
        
        if (this.workspace) {
          this.workspace = {
            ...this.workspace,
            services: [...this.workspace.services, service],
            updatedAt: new Date().toISOString(),
          };
          this.isLoading = false;
        } else {
          // If workspace is null, reload it
          await this.loadWorkspace();
        }
        
        return service;
      } catch (error) {
        const errorMessage = error instanceof Error ? error.message : "Failed to create service";
        this.error = errorMessage;
        this.isLoading = false;
        throw error;
      }
    },
    
    async switchServiceEnvironment(serviceId: string, environment: Environment): Promise<Service> {
      this.isLoading = true;
      this.error = null;
      try {
        const updatedService = await switchEnvironment(serviceId, environment);
        
        if (this.workspace) {
          this.workspace = {
            ...this.workspace,
            services: this.workspace.services.map(s => 
              s.id === serviceId ? updatedService : s
            ),
            updatedAt: new Date().toISOString(),
          };
          this.isLoading = false;
        } else {
          // If workspace is null, reload it
          await this.loadWorkspace();
        }
        
        return updatedService;
      } catch (error) {
        const errorMessage = error instanceof Error ? error.message : "Failed to switch environment";
        this.error = errorMessage;
        this.isLoading = false;
        throw error;
      }
    },
    
    async addEndpoint(serviceId: string, name: string, method: HttpMethod, path: string): Promise<Endpoint> {
      this.isLoading = true;
      this.error = null;
      try {
        const endpoint = await createEndpoint(serviceId, name, method, path);
        
        if (this.workspace) {
          this.workspace = {
            ...this.workspace,
            services: this.workspace.services.map(s => 
              s.id === serviceId 
                ? { ...s, endpoints: [...s.endpoints, endpoint], updatedAt: new Date().toISOString() }
                : s
            ),
            updatedAt: new Date().toISOString(),
          };
          this.isLoading = false;
        } else {
          // If workspace is null, reload it
          await this.loadWorkspace();
        }
        
        return endpoint;
      } catch (error) {
        const errorMessage = error instanceof Error ? error.message : "Failed to create endpoint";
        this.error = errorMessage;
        this.isLoading = false;
        throw error;
      }
    },
    
    setWorkspace(workspace: Workspace) {
      this.workspace = workspace;
    },
    
    clearError() {
      this.error = null;
    },
  },
});
