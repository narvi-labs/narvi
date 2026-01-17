<template>
  <div v-if="!service" class="flex items-center justify-center h-full">
    <p class="text-muted-foreground">Service not found</p>
  </div>
  <div v-else class="flex flex-col h-full overflow-auto p-6">
    <!-- Service Name -->
    <div class="mb-6">
      <Label class="text-sm font-semibold mb-2 block">Service Name</Label>
      <Input
        v-model="serviceName"
        class="max-w-md"
        placeholder="Enter service name"
        @blur="handleSaveName"
      />
    </div>

    <!-- Environments Table -->
    <div>
      <div class="flex items-center justify-between mb-4">
        <Label class="text-sm font-semibold">Environments</Label>
      </div>
      <div class="border rounded-lg overflow-hidden">
        <table class="w-full">
          <thead class="bg-muted/50">
            <tr>
              <th class="text-left p-3 text-sm font-semibold">Environment</th>
              <th class="text-left p-3 text-sm font-semibold">Base URL</th>
              <th class="text-left p-3 text-sm font-semibold">Variables</th>
              <th class="text-left p-3 text-sm font-semibold">Active</th>
            </tr>
          </thead>
          <tbody>
            <tr
              v-for="env in environmentList"
              :key="env.key"
              class="border-t hover:bg-muted/30"
            >
              <td class="p-3">
                <div class="flex items-center gap-2">
                  <span
                    :class="['h-2 w-2 rounded-full', getIndicatorColorClass(env.key)]"
                  />
                  <span class="text-sm font-medium">{{ env.label }}</span>
                </div>
              </td>
              <td class="p-3">
                <Input
                  v-model="environmentBaseUrls[env.key]"
                  class="font-mono text-sm"
                  placeholder="https://api.example.com"
                  @blur="handleSaveEnvironments"
                />
              </td>
              <td class="p-3">
                <div class="text-sm text-muted-foreground">
                  {{ service?.environments[env.key]?.variables ? Object.keys(service.environments[env.key].variables).length : 0 }} variable(s)
                </div>
              </td>
              <td class="p-3">
                <div class="flex items-center gap-2">
                  <input
                    type="radio"
                    :checked="service.activeEnvironment === env.key"
                    @change="handleSwitchEnvironment(env.key)"
                    class="w-4 h-4"
                  />
                  <span class="text-sm text-muted-foreground">
                    {{ service.activeEnvironment === env.key ? "Active" : "" }}
                  </span>
                </div>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, watch } from "vue";
import { useWorkspaceStore } from "@/store/workspace";
import { updateService, updateServiceEnvironments } from "@/api/tauri";
import Input from "@/components/ui/input/Input.vue";
import Label from "@/components/ui/label/Label.vue";
import { Environment, type Service, type EnvironmentConfig } from "@/types/models";

interface Props {
  serviceId: string;
}

const props = defineProps<Props>();
const workspaceStore = useWorkspaceStore();

const service = computed(() => 
  workspaceStore.workspace?.services.find(s => s.id === props.serviceId)
);

const serviceName = ref<string>("");

watch(() => service.value?.name, (newName) => {
  if (newName) {
    serviceName.value = newName;
  }
}, { immediate: true });

const environmentBaseUrls = ref<Record<Environment, string>>({
  [Environment.Development]: "",
  [Environment.Staging]: "",
  [Environment.Production]: "",
});

watch(() => service.value?.environments, (envs) => {
  if (envs) {
    environmentBaseUrls.value = {
      [Environment.Development]: envs[Environment.Development]?.baseUrl || "",
      [Environment.Staging]: envs[Environment.Staging]?.baseUrl || "",
      [Environment.Production]: envs[Environment.Production]?.baseUrl || "",
    };
  }
}, { immediate: true, deep: true });

const environmentList = computed(() => {
  return [
    {
      key: Environment.Development,
      label: "Development",
    },
    {
      key: Environment.Staging,
      label: "Staging",
    },
    {
      key: Environment.Production,
      label: "Production",
    },
  ];
});

const getIndicatorColorClass = (env: Environment): string => {
  switch (env) {
    case Environment.Development:
      return "bg-green-500";
    case Environment.Staging:
      return "bg-amber-500";
    case Environment.Production:
      return "bg-red-500";
  }
};

const handleSaveName = async () => {
  if (!service.value || serviceName.value === service.value.name) return;
  
  try {
    await updateService(props.serviceId, serviceName.value);
    await workspaceStore.loadWorkspace();
  } catch (error) {
    console.error("Failed to update service name:", error);
    // Revert on error
    serviceName.value = service.value.name;
  }
};

const handleSaveEnvironments = async () => {
  if (!service.value) return;
  
  try {
    const updatedEnvironments: Record<string, EnvironmentConfig> = {
      [Environment.Development]: {
        baseUrl: environmentBaseUrls.value[Environment.Development],
        variables: service.value.environments[Environment.Development]?.variables || {},
      },
      [Environment.Staging]: {
        baseUrl: environmentBaseUrls.value[Environment.Staging],
        variables: service.value.environments[Environment.Staging]?.variables || {},
      },
      [Environment.Production]: {
        baseUrl: environmentBaseUrls.value[Environment.Production],
        variables: service.value.environments[Environment.Production]?.variables || {},
      },
    };
    
    await updateServiceEnvironments(props.serviceId, updatedEnvironments);
    await workspaceStore.loadWorkspace();
  } catch (error) {
    console.error("Failed to update environments:", error);
  }
};

const handleSwitchEnvironment = async (environment: Environment) => {
  if (!service.value || environment === service.value.activeEnvironment) return;
  
  try {
    await workspaceStore.switchServiceEnvironment(props.serviceId, environment);
  } catch (error) {
    console.error("Failed to switch environment:", error);
  }
};
</script>
