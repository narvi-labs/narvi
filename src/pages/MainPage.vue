<template>
  <div v-if="workspaceStore.isLoading" class="flex items-center justify-center h-full">
    <p>Loading workspace...</p>
  </div>
  <div v-else-if="workspaceStore.error" class="flex items-center justify-center h-full">
    <p class="text-destructive">Error: {{ workspaceStore.error }}</p>
  </div>
  <div v-else-if="tabsStore.tabs.length > 0 && tabsStore.activeTabId" class="flex flex-col h-full overflow-hidden">
    <TabBar />
    <div v-if="activeTab" class="flex-1 overflow-hidden">
      <EnvironmentsView v-if="activeTab.type === 'environments'" :service-id="activeTab.serviceId" />
      <EndpointHistoryView
        v-else-if="activeTab.type === 'history'"
        :service-id="activeTab.serviceId"
        :endpoint-id="activeTab.endpointId!"
      />
      <ServiceSettingsView
        v-else-if="activeTab.type === 'service-settings'"
        :service-id="activeTab.serviceId"
      />
      <EndpointEditor
        v-else
        :service-id="activeTab.serviceId"
        :endpoint-id="activeTab.endpointId!"
      />
    </div>
  </div>
  <div v-else class="p-6">
    <h1 class="text-2xl font-bold mb-4">Workspace</h1>
    <p v-if="workspaceStore.workspace && workspaceStore.workspace.services.length === 0" class="text-muted-foreground">
      No services yet. Create your first service to get started.
    </p>
    <div v-else class="space-y-4">
      <div
        v-for="service in workspaceStore.workspace?.services"
        :key="service.id"
        class="border rounded-lg p-4"
      >
        <div class="flex items-center justify-between mb-2">
          <h2 class="text-lg font-semibold">{{ service.name }}</h2>
          <EnvironmentSelector :service="service" />
        </div>
        <div class="mt-4">
          <div class="flex items-center justify-between mb-2">
            <p class="text-sm text-muted-foreground">
              {{ service.endpoints.length }} endpoint{{ service.endpoints.length !== 1 ? "s" : "" }}
            </p>
            <CreateEndpointDialog :service-id="service.id">
              <Button variant="outline" size="sm">
                <Plus class="h-4 w-4 mr-2" />
                Add Endpoint
              </Button>
            </CreateEndpointDialog>
          </div>
          <div v-if="service.endpoints.length > 0" class="space-y-1 mt-2">
            <button
              v-for="endpoint in service.endpoints"
              :key="endpoint.id"
              @click="tabsStore.openTab(service, endpoint)"
              class="w-full text-left px-3 py-2 rounded hover:bg-accent text-sm flex items-center gap-2"
            >
              <span class="font-medium">{{ endpoint.name }}</span>
              <span class="text-muted-foreground text-xs">{{ endpoint.method }}</span>
              <span class="text-muted-foreground text-xs ml-auto">{{ endpoint.path }}</span>
            </button>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { onMounted, computed } from "vue";
import { useWorkspaceStore } from "@/store/workspace";
import { useTabsStore } from "@/store/tabs";
import EnvironmentSelector from "@/components/environment-selector.vue";
import CreateEndpointDialog from "@/components/create-endpoint-dialog.vue";
import TabBar from "@/components/tab-bar.vue";
import EndpointEditor from "@/components/endpoint-editor.vue";
import EnvironmentsView from "@/modules/environments/environments-view.vue";
import EndpointHistoryView from "@/modules/history/endpoint-history-view.vue";
import ServiceSettingsView from "@/components/service-settings-view.vue";
import { Plus } from "lucide-vue-next";
import Button from "@/components/ui/button/Button.vue";

const workspaceStore = useWorkspaceStore();
const tabsStore = useTabsStore();

const activeTab = computed(() => {
  if (!tabsStore.activeTabId) return null;
  return tabsStore.tabs.find(t => t.id === tabsStore.activeTabId) ?? null;
});

onMounted(() => {
  workspaceStore.loadWorkspace();
});
</script>

