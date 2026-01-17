<template>
  <div class="flex flex-col h-full overflow-hidden">
    <div class="p-4 border-b">
      <div class="flex items-center justify-between">
        <h2 class="text-lg font-semibold">{{ $t("dashboard.title") }}</h2>
        <Button variant="outline" size="sm" @click="handleCreateService">
          <Plus class="h-4 w-4 mr-2" />
          Add Service
        </Button>
      </div>
    </div>

    <div class="flex-1 overflow-y-auto p-2">
      <div v-if="!workspaceStore.workspace || workspaceStore.workspace.services.length === 0"
        class="text-center text-muted-foreground py-8 px-4">
        <p>{{ $t("common.noServicesYet") }}</p>
        <p class="text-sm mt-2">{{ $t("common.createFirstService") }}</p>
      </div>

      <TreeRoot
        v-slot="{ flattenItems }"
        :items="treeItems"
        :get-key="(item) => item.id"
        :get-children="(item) => item.children"
        :default-expanded="[]"
        class="space-y-1"
      >
        <TreeItem
          v-for="item in flattenItems"
          v-slot="{ isExpanded }"
          :key="item._id"
          :style="{ 'padding-left': `${(item.level - 0.5) * 1.5}rem` }"
          v-bind="item.bind"
          :class="cn(
            'flex items-center py-1.5 px-2 my-0.5 rounded-md outline-none focus:ring-2 focus:ring-ring cursor-pointer',
            item.level === 0 ? 'font-medium hover:bg-accent' : 'hover:bg-accent',
            item.level > 0 && isActiveEndpoint(item.value.id) && 'bg-accent'
          )"
        >
          <template v-if="item.hasChildren">
            <!-- Service level -->
            <div class="flex items-center gap-2 flex-1 min-w-0">
              <ChevronRight :class="['h-4 w-4 shrink-0 transition-transform duration-200', isExpanded && 'rotate-90']" />
              <Folder :class="['h-4 w-4 shrink-0 text-muted-foreground', isExpanded && 'text-primary']" />
              <span class="truncate">{{ item.value.name }}</span>
            </div>
            <div class="flex items-center gap-2 shrink-0" @click.stop>
              <CreateEndpointDialog :service-id="item.value.service.id">
                <Button
                  variant="ghost"
                  size="icon"
                  class="h-6 w-6"
                  title="Add endpoint"
                >
                  <Plus class="h-3 w-3" />
                </Button>
              </CreateEndpointDialog>
              <Button
                variant="ghost"
                size="icon"
                class="h-6 w-6"
                @click="handleEditService(item.value.service)"
                title="Edit service"
              >
                <Pencil class="h-3 w-3" />
              </Button>
              <EnvironmentSelector :service="item.value.service" />
            </div>
          </template>
          <template v-else>
            <!-- Endpoint level -->
            <button
              class="w-full flex items-center gap-2 text-left"
              @click="tabsStore.openTab(item.value.service, item.value.endpoint)"
            >
              <File class="h-4 w-4 shrink-0 text-muted-foreground" />
              <span class="font-medium truncate flex-1">{{ item.value.endpoint.name }}</span>
              <span class="text-xs text-muted-foreground shrink-0">{{ item.value.endpoint.method }}</span>
              <span class="text-xs text-muted-foreground truncate max-w-[120px]">{{ item.value.endpoint.path }}</span>
            </button>
          </template>
        </TreeItem>
      </TreeRoot>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from "vue";
import { useWorkspaceStore } from "@/store/workspace";
import { useTabsStore } from "@/store/tabs";
import EnvironmentSelector from "@/modules/environments/environment-selector.vue";
import CreateEndpointDialog from "@/components/create-endpoint-dialog.vue";
import { TreeRoot, TreeItem } from "@/components/ui/tree";
import { Plus, ChevronRight, Folder, File, Pencil } from "lucide-vue-next";
import Button from "@/components/ui/button/Button.vue";
import { cn } from "@/lib/utils";
import type { Service, Endpoint } from "@/types/models";

const workspaceStore = useWorkspaceStore();
const tabsStore = useTabsStore();

interface TreeItem {
  id: string;
  name: string;
  service: Service;
  children?: TreeItem[];
  endpoint?: Endpoint;
}


const treeItems = computed<TreeItem[]>(() => {
  if (!workspaceStore.workspace) return [];
  const data = workspaceStore.workspace.services.map((service) => ({
    id: service.id,
    name: service.name,
    service,
    children: service.endpoints.map((endpoint) => ({
      id: endpoint.id,
      name: endpoint.name,
      service,
      endpoint,
    })),
  }));
  console.log(data);
  return data;
});

const isActiveEndpoint = (endpointId: string): boolean => {
  if (tabsStore.activeTabId === endpointId) return true;
  const activeTab = tabsStore.tabs.find(t => t.id === tabsStore.activeTabId);
  return activeTab?.endpointId === endpointId;
};

const handleCreateService = async () => {
  // TODO: Implement service creation dialog
  const name = prompt("Enter service name:");
  if (name) {
    try {
      await workspaceStore.addService(name);
    } catch (error) {
      console.error("Failed to create service:", error);
    }
  }
};

const handleEditService = (service: Service) => {
  tabsStore.openServiceSettingsTab(service);
};
</script>
