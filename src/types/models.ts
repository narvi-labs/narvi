// ============================================================================
// ENVIRONMENT & CONFIGURATION
// ============================================================================

export enum Environment {
    Development = "development",
    Staging = "staging",
    Production = "production",
  }
  
  export interface EnvironmentConfig {
    baseUrl: string;
    variables: Record<string, string>;
  }
  
  // ============================================================================
  // AUTHENTICATION
  // ============================================================================
  
  export type AuthConfig =
    | { type: "none" }
    | { type: "bearer"; tokenVariable: string }
    | { type: "basic"; username: string; passwordVariable: string }
    | { type: "apiKey"; headerName: string; keyVariable: string }
    | {
        type: "oauth2";
        clientId: string;
        clientSecretVariable: string;
        tokenUrl: string;
        scopes: string[];
        cachedToken?: string;
      };
  
  // ============================================================================
  // HTTP MODELS
  // ============================================================================
  
  export enum HttpMethod {
    GET = "GET",
    POST = "POST",
    PUT = "PUT",
    PATCH = "PATCH",
    DELETE = "DELETE",
    HEAD = "HEAD",
    OPTIONS = "OPTIONS",
  }
  
  export interface HttpHeader {
    key: string;
    value: string;
    enabled: boolean;
  }
  
  export interface QueryParam {
    key: string;
    value: string;
    enabled: boolean;
  }
  
  // ============================================================================
  // VERSIONED BODIES
  // ============================================================================
  
  export interface BodyVersion {
    version: string; // "v1", "v2", etc.
    description?: string;
    requestBody?: string; // JSON string
    expectedResponse?: string; // JSON string
    createdAt: string; // ISO 8601 datetime
    createdBy?: string; // Git user
  }
  
  // ============================================================================
  // REQUEST HISTORY
  // ============================================================================
  
  export interface RequestHistoryEntry {
    id: string; // UUID
    timestamp: string; // ISO 8601 datetime
    environment: Environment;
    statusCode: number;
    durationMs: number;
    requestHeaders: HttpHeader[];
    requestBody?: string;
    responseHeaders: Record<string, string>;
    responseBody?: string;
    error?: string;
  }
  
  // ============================================================================
  // ENDPOINT
  // ============================================================================
  
  export interface Endpoint {
    id: string; // UUID
    name: string;
    method: HttpMethod;
    path: string; // e.g., "/users/:id"
    description?: string;
  
    // Request configuration
    headers: HttpHeader[];
    queryParams: QueryParam[];
    pathParams: Record<string, string>; // e.g., {"id": "123"}
  
    // Versioning
    versions: BodyVersion[];
    activeVersion: string; // Current version being used
  
    // History
    history: RequestHistoryEntry[];
  
    // Metadata
    createdAt: string; // ISO 8601 datetime
    updatedAt: string; // ISO 8601 datetime
  }
  
  // ============================================================================
  // SERVICE
  // ============================================================================
  
  export interface Service {
    id: string; // UUID
    name: string; // Unique identifier
    description?: string;
  
    // Environment configuration
    environments: Record<Environment, EnvironmentConfig>;
    activeEnvironment: Environment;
  
    // Authentication
    auth: AuthConfig;
  
    // Endpoints
    endpoints: Endpoint[];
  
    // Metadata
    createdAt: string; // ISO 8601 datetime
    updatedAt: string; // ISO 8601 datetime
  
    // Git sync
    gitRemote?: string;
    lastSynced?: string; // ISO 8601 datetime
  }
  
  // ============================================================================
  // WORKSPACE (Root container)
  // ============================================================================
  
  export interface Workspace {
    services: Service[];
    createdAt: string; // ISO 8601 datetime
    updatedAt: string; // ISO 8601 datetime
  }
  
  // ============================================================================
  // REQUEST EXECUTION MODELS
  // ============================================================================
  
  export interface ExecuteRequestInput {
    serviceId: string; // UUID
    endpointId: string; // UUID
    environment: Environment;
    bodyOverride?: string; // Override version body
    variableOverrides?: Record<string, string>;
    headerOverrides?: HttpHeader[]; // Override endpoint headers with current editor state
    queryParamOverrides?: QueryParam[]; // Override endpoint query params with current editor state
    methodOverride?: HttpMethod; // Override endpoint method with current editor state
  }
  
  export interface ExecuteRequestOutput {
    historyEntry: RequestHistoryEntry;
    success: boolean;
  }
  
  // ============================================================================
  // UTILITY TYPES
  // ============================================================================
  
  // For creating new entities (without generated fields)
  export type CreateServiceInput = Pick<Service, "name" | "description"> & {
    environments?: Partial<Record<Environment, EnvironmentConfig>>;
    auth?: AuthConfig;
  };
  
  export type CreateEndpointInput = Pick<
    Endpoint,
    "name" | "method" | "path" | "description"
  >;
  
  // For updates (all fields optional except id)
  export type UpdateServiceInput = Partial<Omit<Service, "id" | "createdAt">> & {
    id: string;
  };
  
  export type UpdateEndpointInput = Partial<Omit<Endpoint, "id" | "createdAt">> & {
    id: string;
  };
  
  // ============================================================================
  // TYPE GUARDS
  // ============================================================================
  
  export function isProductionEnvironment(env: Environment): boolean {
    return env === Environment.Production;
  }
  
  export function requiresAuth(auth: AuthConfig): boolean {
    return auth.type !== "none";
  }
  
  export function getActiveBodyVersion(endpoint: Endpoint): BodyVersion | undefined {
    return endpoint.versions.find((v) => v.version === endpoint.activeVersion);
  }
  
  // ============================================================================
  // FACTORY FUNCTIONS
  // ============================================================================
  
  export function createDefaultService(name: string): Service {
    const now = new Date().toISOString();
    return {
      id: crypto.randomUUID(),
      name,
      description: undefined,
      environments: {
        [Environment.Development]: {
          baseUrl: "http://localhost:8080",
          variables: {},
        },
        [Environment.Staging]: {
          baseUrl: "https://staging.example.com",
          variables: {},
        },
        [Environment.Production]: {
          baseUrl: "https://api.example.com",
          variables: {},
        },
      },
      activeEnvironment: Environment.Development,
      auth: { type: "none" },
      endpoints: [],
      createdAt: now,
      updatedAt: now,
    };
  }
  
  export function createDefaultEndpoint(
    name: string,
    method: HttpMethod,
    path: string
  ): Endpoint {
    const now = new Date().toISOString();
    return {
      id: crypto.randomUUID(),
      name,
      method,
      path,
      description: undefined,
      headers: [],
      queryParams: [],
      pathParams: {},
      versions: [
        {
          version: "v1",
          description: "Initial version",
          createdAt: now,
        },
      ],
      activeVersion: "v1",
      history: [],
      createdAt: now,
      updatedAt: now,
    };
  }
  
  // ============================================================================
  // CONSTANTS
  // ============================================================================
  
  export const ENVIRONMENT_COLORS: Record<Environment, string> = {
    [Environment.Development]: "#10b981", // green
    [Environment.Staging]: "#f59e0b", // amber
    [Environment.Production]: "#ef4444", // red
  };
  
  export const METHOD_COLORS: Record<HttpMethod, string> = {
    [HttpMethod.GET]: "#3b82f6", // blue
    [HttpMethod.POST]: "#10b981", // green
    [HttpMethod.PUT]: "#f59e0b", // amber
    [HttpMethod.PATCH]: "#8b5cf6", // purple
    [HttpMethod.DELETE]: "#ef4444", // red
    [HttpMethod.HEAD]: "#6b7280", // gray
    [HttpMethod.OPTIONS]: "#6b7280", // gray
  };