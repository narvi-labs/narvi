<template>
  <div v-if="tabsStore.tabs.length > 0" class="flex items-center gap-1 border-b bg-background overflow-x-auto" style="padding-top: 12px; padding-bottom: 12px;">
    <div class="flex items-center gap-1 flex-1 min-w-0">
      <div
        v-for="tab in tabsStore.tabs"
        :key="tab.id"
        :class="cn(
          'flex items-center gap-2 px-3 cursor-pointer min-w-0 relative'
        )"
        @click="tabsStore.setActiveTab(tab.id)"
      >
        <div class="flex items-center gap-2">
          <span
            v-if="getTabMethod(tab)"
            :class="cn(
              'text-xs font-semibold px-1.5 py-0.5 rounded',
              getMethodColorClass(getTabMethod(tab)!)
            )"
          >
            {{ getTabMethod(tab) }}
          </span>
          <span class="text-sm font-medium truncate max-w-[200px]">
            {{ tab.label }}
          </span>
        </div>
        <div
          v-if="tabsStore.activeTabId === tab.id"
          class="absolute bottom-0 left-0 right-0 h-0.5 bg-purple-500"
        />
        <Button
          variant="ghost"
          size="icon"
          class="h-5 w-5 rounded-sm hover:bg-accent shrink-0"
          @click.stop="tabsStore.closeTab(tab.id)"
        >
          <X class="h-3 w-3" />
        </Button>
      </div>
    </div>
    <div class="flex items-center gap-2 shrink-0 px-4">
      <EnvironmentSelector v-if="activeService" :service="activeService" />
      <Button variant="ghost" size="icon" class="h-6 w-6">
        <Eye class="h-4 w-4" />
      </Button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from "vue";
import { X, Eye } from "lucide-vue-next";
import { useTabsStore } from "@/store/tabs";
import { useWorkspaceStore } from "@/store/workspace";
import { cn } from "@/lib/utils";
import Button from "./ui/button/Button.vue";
import EnvironmentSelector from "@/modules/environments/environment-selector.vue";
import type { HttpMethod } from "@/types/models";
import { HttpMethod as HttpMethodEnum } from "@/types/models";

const tabsStore = useTabsStore();
const workspaceStore = useWorkspaceStore();

const activeTab = computed(() => {
  if (!tabsStore.activeTabId) return null;
  return tabsStore.tabs.find(t => t.id === tabsStore.activeTabId);
});

const activeService = computed(() => {
  if (!activeTab.value || !workspaceStore.workspace) return null;
  return workspaceStore.workspace.services.find(s => s.id === activeTab.value?.serviceId) || null;
});

const getTabMethod = (tab: { type: string; endpointId?: string }): HttpMethod | null => {
  if (tab.type !== "endpoint" || !tab.endpointId || !workspaceStore.workspace) return null;
  
  for (const service of workspaceStore.workspace.services) {
    const endpoint = service.endpoints.find(e => e.id === tab.endpointId);
    if (endpoint) return endpoint.method;
  }
  return null;
};

const getMethodColorClass = (method: HttpMethod): string => {
  const colorMap: Record<HttpMethod, string> = {
    [HttpMethodEnum.GET]: "bg-blue-500 text-white",
    [HttpMethodEnum.POST]: "bg-green-500 text-white",
    [HttpMethodEnum.PUT]: "bg-amber-500 text-white",
    [HttpMethodEnum.PATCH]: "bg-purple-500 text-white",
    [HttpMethodEnum.DELETE]: "bg-red-500 text-white",
    [HttpMethodEnum.HEAD]: "bg-gray-500 text-white",
    [HttpMethodEnum.OPTIONS]: "bg-gray-500 text-white",
  };
  return colorMap[method] || "bg-gray-500 text-white";
};

</script>

