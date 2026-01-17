import { invoke } from "@tauri-apps/api/core";
import type { Service, Workspace, Environment, Endpoint, HttpMethod, EnvironmentConfig, AuthConfig, ExecuteRequestInput, ExecuteRequestOutput } from "../types/models";

/**
 * Create a new service with the given name and optional environments and auth
 * @param name The name of the service to create
 * @param environments Optional custom environments configuration
 * @param auth Optional authentication configuration
 * @returns The created service
 * @throws Error if service with the same name already exists
 */
export async function createService(
  name: string,
  environments?: Record<string, EnvironmentConfig>,
  auth?: AuthConfig
): Promise<Service> {
  return invoke<Service>("create_service", { name, environments, auth });
}

/**
 * Get the current workspace
 * @returns The workspace containing all services
 */
export async function getWorkspace(): Promise<Workspace> {
  return invoke<Workspace>("get_workspace");
}

/**
 * Switch the active environment for a service
 * @param serviceId The ID of the service
 * @param environment The environment to switch to
 * @returns The updated service
 * @throws Error if service not found or environment not configured
 */
export async function switchEnvironment(
  serviceId: string,
  environment: Environment
): Promise<Service> {
  return invoke<Service>("switch_environment", { serviceId, environment });
}

/**
 * Update the environments configuration for a service
 * @param serviceId The ID of the service
 * @param environments The updated environments configuration
 * @returns The updated service
 * @throws Error if service not found
 */
export async function updateServiceEnvironments(
  serviceId: string,
  environments: Record<string, EnvironmentConfig>
): Promise<Service> {
  return invoke<Service>("update_service_environments", { serviceId, environments });
}

/**
 * Update a service's name and/or description
 * @param serviceId The ID of the service
 * @param name Optional new name for the service
 * @param description Optional new description for the service
 * @returns The updated service
 * @throws Error if service not found or name already exists
 */
export async function updateService(
  serviceId: string,
  name?: string,
  description?: string
): Promise<Service> {
  return invoke<Service>("update_service", { serviceId, name, description });
}

/**
 * Create a new endpoint in a service
 * @param serviceId The ID of the service
 * @param name The name of the endpoint
 * @param method The HTTP method
 * @param path The path of the endpoint (e.g., "/users/:id")
 * @returns The created endpoint
 * @throws Error if service not found
 */
export async function createEndpoint(
  serviceId: string,
  name: string,
  method: HttpMethod,
  path: string
): Promise<Endpoint> {
  return invoke<Endpoint>("create_endpoint", { serviceId, name, method, path });
}

/**
 * Execute an HTTP request for an endpoint
 * @param input The request execution input
 * @returns The execution output with response and history entry
 * @throws Error if service/endpoint not found or request fails
 */
export async function executeRequest(
  input: ExecuteRequestInput
): Promise<ExecuteRequestOutput> {
  const args: Record<string, unknown> = {
    serviceId: input.serviceId,
    endpointId: input.endpointId,
    environment: input.environment,
  };
  
  if (input.bodyOverride !== undefined) {
    args.bodyOverride = input.bodyOverride;
  }
  if (input.variableOverrides !== undefined) {
    args.variableOverrides = input.variableOverrides;
  }
  if (input.headerOverrides !== undefined) {
    args.headerOverrides = input.headerOverrides;
  }
  if (input.queryParamOverrides !== undefined) {
    args.queryParamOverrides = input.queryParamOverrides;
  }
  if (input.methodOverride !== undefined) {
    args.methodOverride = input.methodOverride;
  }
  
  return invoke<ExecuteRequestOutput>("execute_request", args);
}

