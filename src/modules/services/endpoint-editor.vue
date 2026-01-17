<template>
  <div v-if="!endpoint || !service" class="flex items-center justify-center h-full">
    <p class="text-muted-foreground">Endpoint not found</p>
  </div>
  <div v-else class="flex flex-col h-full bg-background">
    <!-- Address Bar -->
    <div class="border-b p-4 bg-muted/50">
      <div class="flex items-center gap-2">
        <DropdownMenu>
          <template #trigger>
            <Button
              variant="outline"
              :class="cn(
                'px-3 py-1.5 rounded text-sm font-semibold text-white shrink-0 border-0 hover:opacity-90',
                methodColors[method]
              )"
            >
              {{ method }}
              <ChevronDown class="ml-1 h-3 w-3" />
            </Button>
          </template>
          <DropdownMenuContent align="start">
            <DropdownMenuItem
              v-for="httpMethod in httpMethods"
              :key="httpMethod"
              @click="method = httpMethod"
              class="cursor-pointer"
            >
              {{ httpMethod }}
            </DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
        <Input
          :model-value="hostname"
          readonly
          class="font-mono text-sm bg-background w-[250px]"
          placeholder="Hostname from environment"
        />
        <div class="text-muted-foreground px-2">/</div>
        <Input
          v-model="editablePath"
          class="flex-1 font-mono text-sm"
          placeholder="/path/to/resource"
        />
        <Button @click="handleSend" :disabled="isSending" class="shrink-0">
          <Send class="h-4 w-4 mr-2" />
          {{ isSending ? "Sending..." : "Send" }}
        </Button>
        <Button @click="handleSave" variant="outline" :disabled="isSaving" class="shrink-0">
          <Save class="h-4 w-4 mr-2" />
          {{ isSaving ? "Saving..." : "Save" }}
        </Button>
        <div class="shrink-0">
          <EnvironmentSelector :service="service" />
        </div>
      </div>
    </div>

    <div class="flex-1 overflow-auto">
      <div class="p-4 space-y-6">
        <!-- Path Parameters -->
        <div v-if="pathParamKeys.length > 0">
          <Label class="text-sm font-semibold mb-2 block">Path Parameters</Label>
          <div class="space-y-2">
            <div v-for="key in pathParamKeys" :key="key" class="flex items-center gap-2">
              <Label class="w-24 text-sm text-muted-foreground">{{ key }}</Label>
              <Input
                :model-value="pathParams[key] || ''"
                @update:model-value="(val) => handlePathParamChange(key, val as string)"
                :placeholder="`Enter ${key}`"
                class="flex-1"
              />
            </div>
          </div>
        </div>

        <!-- Query Parameters -->
        <div>
          <div class="flex items-center justify-between mb-2">
            <Label class="text-sm font-semibold">Query Parameters</Label>
            <Button
              variant="ghost"
              size="sm"
              @click="handleAddQueryParam"
              class="h-7"
            >
              <Plus class="h-3 w-3 mr-1" />
              Add
            </Button>
          </div>
          <div class="space-y-2">
            <p v-if="queryParams.length === 0" class="text-sm text-muted-foreground">No query parameters</p>
            <div v-else v-for="(param, index) in queryParams" :key="index" class="flex items-center gap-2">
              <input
                type="checkbox"
                :checked="param.enabled"
                @change="(e) => handleQueryParamChange(index, 'enabled', (e.target as HTMLInputElement).checked)"
                class="w-4 h-4"
              />
              <Input
                v-model="param.key"
                @update:model-value="(val) => handleQueryParamChange(index, 'key', val as string)"
                placeholder="Key"
                class="flex-1"
              />
              <Input
                v-model="param.value"
                @update:model-value="(val) => handleQueryParamChange(index, 'value', val as string)"
                placeholder="Value"
                class="flex-1"
              />
              <Button
                variant="ghost"
                size="icon"
                @click="handleRemoveQueryParam(index)"
                class="h-8 w-8"
              >
                <X class="h-4 w-4" />
              </Button>
            </div>
          </div>
        </div>

        <!-- Headers -->
        <div>
          <div class="flex items-center justify-between mb-2">
            <Label class="text-sm font-semibold">Headers</Label>
            <Button
              variant="ghost"
              size="sm"
              @click="handleAddHeader"
              class="h-7"
            >
              <Plus class="h-3 w-3 mr-1" />
              Add
            </Button>
          </div>
          <div class="space-y-2">
            <p v-if="headers.length === 0" class="text-sm text-muted-foreground">No headers</p>
            <div v-else v-for="(header, index) in headers" :key="index" class="flex items-center gap-2">
              <input
                type="checkbox"
                :checked="header.enabled"
                @change="(e) => handleHeaderChange(index, 'enabled', (e.target as HTMLInputElement).checked)"
                class="w-4 h-4"
              />
              <Input
                v-model="header.key"
                @update:model-value="(val) => handleHeaderChange(index, 'key', val as string)"
                placeholder="Header name"
                class="flex-1"
              />
              <Input
                v-model="header.value"
                @update:model-value="(val) => handleHeaderChange(index, 'value', val as string)"
                placeholder="Header value"
                class="flex-1"
              />
              <Button
                variant="ghost"
                size="icon"
                @click="handleRemoveHeader(index)"
                class="h-8 w-8"
              >
                <X class="h-4 w-4" />
              </Button>
            </div>
          </div>
        </div>

        <!-- Body -->
        <div v-if="hasBody">
          <Label class="text-sm font-semibold mb-2 block">Body</Label>
          <div class="border rounded">
            <!-- Body Type Tabs -->
            <div class="flex border-b">
              <button
                v-for="type in bodyTypes"
                :key="type"
                @click="bodyType = type"
                :class="cn(
                  'px-4 py-2 text-sm font-medium border-b-2 transition-colors',
                  bodyType === type
                    ? 'border-primary text-primary'
                    : 'border-transparent text-muted-foreground hover:text-foreground'
                )"
              >
                {{ type === 'json' ? 'JSON' : type === 'form-data' ? 'Form Data' : type === 'raw' ? 'Raw' : 'None' }}
              </button>
            </div>

            <!-- Body Content -->
            <div class="p-4">
              <p v-if="bodyType === 'none'" class="text-sm text-muted-foreground">No body</p>
              <textarea
                v-else-if="bodyType === 'json' || bodyType === 'raw'"
                v-model="bodyContent"
                :placeholder="bodyPlaceholder"
                class="w-full h-64 font-mono text-sm p-3 border rounded bg-background resize-none focus:outline-none focus:ring-2 focus:ring-ring"
              ></textarea>
              <div v-else class="space-y-2">
                <p class="text-sm text-muted-foreground">Form data editor coming soon</p>
              </div>
            </div>
          </div>
        </div>

        <!-- Response Area -->
        <div>
          <Label class="text-sm font-semibold mb-2 block">Response</Label>
          <div class="border rounded">
            <div v-if="!response" class="p-4 bg-muted/50">
              <p class="text-sm text-muted-foreground">Response will appear here after sending the request</p>
            </div>
            <div v-else class="flex flex-col h-full">
              <!-- Status and Metadata Bar -->
              <div class="flex items-center gap-4 px-4 py-2 border-b bg-muted/30 text-sm">
                <div class="flex items-center gap-2">
                  <span class="font-semibold">Status:</span>
                  <span :class="cn(
                    'px-2 py-1 rounded text-xs font-semibold',
                    response.statusCode >= 200 && response.statusCode < 300
                      ? 'bg-green-500/20 text-green-700 dark:text-green-400'
                      : response.statusCode >= 400
                      ? 'bg-red-500/20 text-red-700 dark:text-red-400'
                      : 'bg-gray-500/20 text-gray-700 dark:text-gray-400'
                  )">
                    {{ response.statusCode || "Error" }}
                  </span>
                </div>
                <div class="flex items-center gap-2">
                  <span class="font-semibold">Time:</span>
                  <span class="text-muted-foreground">{{ response.durationMs }}ms</span>
                </div>
                <div class="flex items-center gap-2">
                  <span class="font-semibold">Size:</span>
                  <span class="text-muted-foreground">
                    {{ response.responseBody ? `${(response.responseBody.length / 1024).toFixed(2)} KB` : "0 KB" }}
                  </span>
                </div>
                <div v-if="response.error" class="flex items-center gap-2 text-red-600 dark:text-red-400 ml-auto">
                  <span class="font-semibold">Error:</span>
                  <span>{{ response.error }}</span>
                </div>
              </div>

              <!-- First Level Tabs: Body and Headers -->
              <div class="flex border-b">
                <button
                  @click="responseTab = 'body'"
                  :class="cn(
                    'px-4 py-2 text-sm font-medium border-b-2 transition-colors',
                    responseTab === 'body'
                      ? 'border-primary text-primary'
                      : 'border-transparent text-muted-foreground hover:text-foreground'
                  )"
                >
                  Body
                </button>
                <button
                  @click="responseTab = 'headers'"
                  :class="cn(
                    'px-4 py-2 text-sm font-medium border-b-2 transition-colors',
                    responseTab === 'headers'
                      ? 'border-primary text-primary'
                      : 'border-transparent text-muted-foreground hover:text-foreground'
                  )"
                >
                  Headers
                </button>
              </div>

              <!-- Tab Content -->
              <div class="flex-1 overflow-auto">
                <div v-if="responseTab === 'body'" class="flex flex-col h-full">
                  <!-- Second Level Tabs: JSON, Raw, Preview -->
                  <div class="flex border-b bg-muted/20">
                    <button
                      v-for="view in bodyViews"
                      :key="view"
                      @click="bodyView = view"
                      :class="cn(
                        'px-4 py-2 text-xs font-medium border-b-2 transition-colors',
                        bodyView === view
                          ? 'border-primary text-primary'
                          : 'border-transparent text-muted-foreground hover:text-foreground'
                      )"
                    >
                      {{ view === 'json' ? 'JSON' : view === 'raw' ? 'Raw' : 'Preview' }}
                    </button>
                  </div>

                  <!-- Body Content -->
                  <div class="flex-1 p-4 overflow-auto">
                    <div v-if="response.error" class="text-sm text-red-600 dark:text-red-400">
                      {{ response.error }}
                    </div>
                    <div v-else-if="!response.responseBody" class="text-sm text-muted-foreground">No response body</div>
                    <pre v-else-if="bodyView === 'json'" class="text-xs font-mono whitespace-pre-wrap break-words">
                      {{ formatJsonBody(response.responseBody) }}
                    </pre>
                    <pre v-else-if="bodyView === 'raw'" class="text-xs font-mono whitespace-pre-wrap break-words">
                      {{ response.responseBody }}
                    </pre>
                    <div v-else class="text-xs">
                      <pre class="whitespace-pre-wrap wrap-break-words">{{ formatJsonBody(response.responseBody) }}</pre>
                    </div>
                  </div>
                </div>
                <div v-else class="p-4">
                  <div v-if="Object.keys(response.responseHeaders).length === 0" class="text-sm text-muted-foreground">No headers</div>
                  <div v-else class="space-y-1">
                    <div v-for="[key, value] in Object.entries(response.responseHeaders)" :key="key" class="flex items-start gap-2 text-xs font-mono py-1 border-b last:border-0">
                      <span class="font-semibold text-foreground min-w-[200px]">{{ key }}:</span>
                      <span class="text-muted-foreground wrap-break-words flex-1">{{ value }}</span>
                    </div>
                  </div>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, watch } from "vue";
import { useWorkspaceStore } from "@/store/workspace";
import { executeRequest } from "@/api/tauri";
import { cn } from "@/lib/utils";
import Button from "@/components/ui/button/Button.vue";
import Input from "@/components/ui/input/Input.vue";
import Label from "@/components/ui/label/Label.vue";
import EnvironmentSelector from "@/modules/environments/environment-selector.vue";
import DropdownMenu from "@/components/ui/dropdown-menu/DropdownMenu.vue";
import DropdownMenuContent from "@/components/ui/dropdown-menu/DropdownMenuContent.vue";
import DropdownMenuItem from "@/components/ui/dropdown-menu/DropdownMenuItem.vue";
import { Send, Save, Plus, X, ChevronDown } from "lucide-vue-next";
import type { HttpMethod, HttpHeader, QueryParam, RequestHistoryEntry } from "@/types/models";
import { HttpMethod as HttpMethodEnum } from "@/types/models";

interface Props {
  serviceId: string;
  endpointId: string;
}

const props = defineProps<Props>();
const emit = defineEmits<{
  response: [response: RequestHistoryEntry];
}>();

const workspaceStore = useWorkspaceStore();

const service = computed(() => 
  workspaceStore.workspace?.services.find(s => s.id === props.serviceId)
);

const endpoint = computed(() => 
  service.value?.endpoints.find(e => e.id === props.endpointId)
);

// Local state for editing
const method = ref<HttpMethod>(HttpMethodEnum.GET);
const headers = ref<HttpHeader[]>([]);
const queryParams = ref<QueryParam[]>([]);
const pathParams = ref<Record<string, string>>({});
const bodyType = ref<"json" | "form-data" | "raw" | "none">("json");
const bodyContent = ref<string>("");
const isSending = ref(false);
const isSaving = ref(false);
const response = ref<RequestHistoryEntry | null>(null);
const responseTab = ref<"body" | "headers">("body");
const bodyView = ref<"json" | "raw" | "preview">("json");
const editablePath = ref<string>("");
const isPathManuallyEdited = ref(false);

const methodColors: Record<HttpMethod, string> = {
  [HttpMethodEnum.GET]: "bg-blue-500",
  [HttpMethodEnum.POST]: "bg-green-500",
  [HttpMethodEnum.PUT]: "bg-amber-500",
  [HttpMethodEnum.PATCH]: "bg-purple-500",
  [HttpMethodEnum.DELETE]: "bg-red-500",
  [HttpMethodEnum.HEAD]: "bg-gray-500",
  [HttpMethodEnum.OPTIONS]: "bg-gray-500",
};

const httpMethods: HttpMethod[] = [
  HttpMethodEnum.GET,
  HttpMethodEnum.POST,
  HttpMethodEnum.PUT,
  HttpMethodEnum.PATCH,
  HttpMethodEnum.DELETE,
  HttpMethodEnum.HEAD,
  HttpMethodEnum.OPTIONS,
];

const bodyTypes = ["json", "form-data", "raw", "none"] as const;
const bodyViews = ["json", "raw", "preview"] as const;

// Get hostname from environment
const hostname = computed(() => {
  if (!service.value) return "";
  const env = service.value.environments[service.value.activeEnvironment];
  return env?.baseUrl || "";
});

// Extract path parameters from endpoint path
const pathParamKeys = computed(() => {
  if (!endpoint.value) return [];
  const matches = endpoint.value.path.matchAll(/:(\w+)/g);
  return Array.from(matches, m => m[1]);
});

const hasBody = computed(() => 
  [HttpMethodEnum.POST, HttpMethodEnum.PUT, HttpMethodEnum.PATCH].includes(method.value)
);

const bodyPlaceholder = computed(() => 
  bodyType.value === 'json' ? '{\n  "key": "value"\n}' : 'Enter raw body content'
);

// Construct path with parameters and query string
const constructPath = (): string => {
  if (!endpoint.value) return "";
  
  let path = endpoint.value.path;
  Object.entries(pathParams.value).forEach(([key, value]) => {
    path = path.replace(`:${key}`, value || `:${key}`);
  });
  
  const enabledParams = queryParams.value.filter(p => p.enabled && p.key && p.value);
  if (enabledParams.length > 0) {
    const queryString = enabledParams
      .map(p => `${encodeURIComponent(p.key)}=${encodeURIComponent(p.value)}`)
      .join("&");
    path += `?${queryString}`;
  }

  return path;
};

// Initialize local state when endpoint changes
watch(() => endpoint.value?.id, (newId) => {
  if (!endpoint.value || !newId) return;
  
  method.value = endpoint.value.method;
  headers.value = [...endpoint.value.headers];
  queryParams.value = [...endpoint.value.queryParams];
  pathParams.value = { ...endpoint.value.pathParams };
  const activeVersionBody = endpoint.value?.versions.find(v => v.version === endpoint.value?.activeVersion)?.requestBody;
  bodyContent.value = activeVersionBody || "";
  isPathManuallyEdited.value = false;
  editablePath.value = constructPath();
}, { immediate: true });

// Update editable path when path params or query params change
watch([() => endpoint.value?.path, pathParams, queryParams], () => {
  if (!isPathManuallyEdited.value) {
    editablePath.value = constructPath();
  }
});

// Reset manual edit flag when endpoint ID changes
watch(() => endpoint.value?.id, () => {
  isPathManuallyEdited.value = false;
  editablePath.value = constructPath();
});

const handlePathChange = (newPath: string) => {
  editablePath.value = newPath;
  isPathManuallyEdited.value = true;
  
  const [, queryPart] = newPath.split("?");
  
  if (queryPart) {
    const params = new URLSearchParams(queryPart);
    const newQueryParams: QueryParam[] = [];
    params.forEach((value, key) => {
      newQueryParams.push({ key, value, enabled: true });
    });
    const existingKeys = new Set(newQueryParams.map(p => p.key));
    const existingParams = queryParams.value.filter(p => !existingKeys.has(p.key));
    queryParams.value = [...existingParams, ...newQueryParams];
  }
};

const handleAddHeader = () => {
  headers.value.push({ key: "", value: "", enabled: true });
};

const handleRemoveHeader = (index: number) => {
  headers.value = headers.value.filter((_, i) => i !== index);
};

const handleHeaderChange = (index: number, field: "key" | "value" | "enabled", value: string | boolean) => {
  headers.value[index] = { ...headers.value[index], [field]: value };
};

const handleAddQueryParam = () => {
  queryParams.value.push({ key: "", value: "", enabled: true });
};

const handleRemoveQueryParam = (index: number) => {
  queryParams.value = queryParams.value.filter((_, i) => i !== index);
};

const handleQueryParamChange = (index: number, field: "key" | "value" | "enabled", value: string | boolean) => {
  queryParams.value[index] = { ...queryParams.value[index], [field]: value };
};

const handlePathParamChange = (key: string, value: string) => {
  pathParams.value = { ...pathParams.value, [key]: value };
};

const formatJsonBody = (body: string): string => {
  try {
    const parsed = JSON.parse(body);
    return JSON.stringify(parsed, null, 2);
  } catch {
    return body;
  }
};

const handleSend = async () => {
  if (!endpoint.value || !service.value || !workspaceStore.workspace) return;

  isSending.value = true;
  response.value = null;

  try {
    const result = await executeRequest({
      serviceId: props.serviceId,
      endpointId: props.endpointId,
      environment: service.value.activeEnvironment,
      bodyOverride: bodyType.value !== "none" ? bodyContent.value : undefined,
      variableOverrides: pathParams.value,
      headerOverrides: headers.value,
      queryParamOverrides: queryParams.value,
      methodOverride: method.value,
    });

    response.value = result.historyEntry;
    emit("response", result.historyEntry);
  } catch (error) {
    console.error("Failed to execute request:", error);
    const errorResponse: RequestHistoryEntry = {
      id: crypto.randomUUID(),
      timestamp: new Date().toISOString(),
      environment: service.value.activeEnvironment,
      statusCode: 0,
      durationMs: 0,
      requestHeaders: headers.value.filter(h => h.enabled),
      requestBody: bodyType.value !== "none" ? bodyContent.value : undefined,
      responseHeaders: {},
      responseBody: undefined,
      error: error instanceof Error ? error.message : "Failed to execute request",
    };
    response.value = errorResponse;
    emit("response", errorResponse);
  } finally {
    isSending.value = false;
  }
};

const handleSave = async () => {
  if (!endpoint.value || !service.value || !workspaceStore.workspace) return;

  isSaving.value = true;
  try {
    const currentEndpoint = endpoint.value;
    const updatedVersions = currentEndpoint.versions.map(v => 
      v.version === currentEndpoint.activeVersion
        ? { ...v, requestBody: bodyType.value !== "none" ? bodyContent.value : undefined }
        : v
    );

    const updatedEndpoint = {
      ...currentEndpoint,
      method: method.value,
      headers: headers.value,
      queryParams: queryParams.value,
      pathParams: pathParams.value,
      versions: updatedVersions,
      updatedAt: new Date().toISOString(),
    };

    const updatedServices = workspaceStore.workspace.services.map(s =>
      s.id === props.serviceId
        ? {
            ...s,
            endpoints: s.endpoints.map(e =>
              e.id === props.endpointId ? updatedEndpoint : e
            ),
            updatedAt: new Date().toISOString(),
          }
        : s
    );

    workspaceStore.setWorkspace({
      ...workspaceStore.workspace,
      services: updatedServices,
      updatedAt: new Date().toISOString(),
    });

    await workspaceStore.loadWorkspace();
  } catch (error) {
    console.error("Failed to save endpoint:", error);
  } finally {
    isSaving.value = false;
  }
};

// Watch editablePath for manual changes
watch(editablePath, (newPath) => {
  if (isPathManuallyEdited.value) {
    handlePathChange(newPath);
  }
});
</script>
