<template>
  <div v-if="workspaceStore.isLoading" class="flex items-center justify-center h-full">
    <p>{{ $t("common.loadingWorkspace") }}</p>
  </div>
  <div v-else-if="workspaceStore.error" class="flex items-center justify-center h-full">
    <p class="text-destructive">{{ $t("common.error") }}: {{ workspaceStore.error }}</p>
  </div>
  <div class="h-full overflow-hidden text-xs">
    <SplitterGroup direction="horizontal" class="h-full">
      <!-- Left Panel: Services Explorer -->
      <SplitterPanel :default-size="15" :min-size="15" class="overflow-hidden border-r border-border">
        <ServicesExplorer />
      </SplitterPanel>

      <SplitterResizeHandle />

      <!-- Middle Panel: Endpoint Editor and Response -->
      <SplitterPanel class="overflow-hidden">
        <SplitterGroup direction="vertical" class="h-full">
          <!-- Top Section: Endpoint Editor -->
          <SplitterPanel :default-size="60" :min-size="30" class="overflow-hidden border-b border-border">
            <div class="flex flex-col h-full">
              <TabBar v-if="tabsStore.tabs.length > 0" />
              <div v-if="activeTab" class="flex-1 overflow-hidden">
                <EnvironmentsView v-if="activeTab.type === 'environments'" :service-id="activeTab.serviceId" />
                <EndpointHistoryView v-else-if="activeTab.type === 'history'" :service-id="activeTab.serviceId"
                  :endpoint-id="activeTab.endpointId!" />
                <ServiceSettingsView v-else-if="activeTab.type === 'service-settings'"
                  :service-id="activeTab.serviceId" />
                <EndpointEditor v-else :service-id="activeTab.serviceId" :endpoint-id="activeTab.endpointId!"
                  @response="handleResponse" />
              </div>
              <div v-else class="flex items-center justify-center h-full text-muted-foreground">
                <p>{{ $t("dashboard.welcome") }}</p>
              </div>
            </div>
          </SplitterPanel>
        </SplitterGroup>
      </SplitterPanel>
    </SplitterGroup>
  </div>
</template>

<script setup lang="ts">
import ServiceSettingsView from "@/components/service-settings-view.vue";
import TabBar from "@/components/tab-bar.vue";
import EnvironmentsView from "@/modules/environments/environments-view.vue";
import EndpointHistoryView from "@/modules/history/endpoint-history-view.vue";
import EndpointEditor from "@/modules/services/endpoint-editor.vue";
import ServicesExplorer from "@/modules/services/services-explorer.vue";
import { useTabsStore } from "@/store/tabs";
import { useWorkspaceStore } from "@/store/workspace";
import type { RequestHistoryEntry } from "@/types/models";
import { SplitterGroup, SplitterPanel, SplitterResizeHandle } from "reka-ui";
import { computed, onMounted, ref } from "vue";

const workspaceStore = useWorkspaceStore();
const tabsStore = useTabsStore();
const currentResponse = ref<RequestHistoryEntry | null>(null);

const activeTab = computed(() => {
  if (!tabsStore.activeTabId) return null;
  return tabsStore.tabs.find((tab) => tab.id === tabsStore.activeTabId) ?? null;
});

const handleResponse = (response: RequestHistoryEntry) => {
  currentResponse.value = response;
};

onMounted(() => {
  if (!workspaceStore.workspace) {
    workspaceStore.loadWorkspace();
  }
});
</script>
