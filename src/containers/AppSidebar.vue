<script setup lang="ts">
import { computed, onMounted } from "vue";
import { useRouter, useRoute } from "vue-router";
import { useWorkspaceStore } from "@/store/workspace";
import type { SidebarProps } from "@/components/ui/sidebar";
import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
} from "@/components/ui/sidebar";
import { Drone, Settings, Globe, FolderTree, Home } from "lucide-vue-next";
import Tooltip from "@/components/ui/tooltip/Tooltip.vue";
import TooltipTrigger from "@/components/ui/tooltip/TooltipTrigger.vue";
import TooltipContent from "@/components/ui/tooltip/TooltipContent.vue";
import { HOME_PAGE, REQUESTS_PAGE, SERVICES_PAGE, SETTINGS_PAGE } from "@/router";

const props = withDefaults(defineProps<SidebarProps>(), {
  side: "left",
  collapsible: "icon",
});

const router = useRouter();
const route = useRoute();
const workspaceStore = useWorkspaceStore();

const isServicesPage = computed(() => route.name === SERVICES_PAGE);
const isSettingsPage = computed(() => route.name === SETTINGS_PAGE);
const isRequestsPage = computed(() => route.name === REQUESTS_PAGE);
const isHomePage = computed(() => route.name === HOME_PAGE);

onMounted(() => {
  if (!workspaceStore.workspace) {
    workspaceStore.loadWorkspace();
  }
});

const routeToPage = (routeName: string) => {
  router.push({ name: routeName });
}

</script>

<template>
  <Sidebar v-bind="props">
    <SidebarHeader>
      <Tooltip :delay-duration="2000">
        <TooltipTrigger as-child>
          <div class="flex items-center justify-center p-2">
            <div :tooltip="$t('common.title')"
              class="bg-sidebar-primary text-sidebar-primary-foreground flex aspect-square size-8 items-center justify-center rounded-lg">
              <Drone class="h-5 w-5" />
            </div>
          </div>
        </TooltipTrigger>
        <TooltipContent>
          <p>Quori</p>
        </TooltipContent>
      </Tooltip>
    </SidebarHeader>

    <!-- Menu items -->
    <SidebarContent>
      <SidebarMenu class="space-y-2 px-2">
        <SidebarMenuItem>
          <SidebarMenuButton :tooltip="$t('sidebar.home')" @click="routeToPage(HOME_PAGE)" :is-active="isHomePage">
            <Home class="size-5" />
            <span class="group-data-[collapsible=icon]:hidden">{{ $t("sidebar.home") }}</span>
          </SidebarMenuButton>
        </SidebarMenuItem>
        <SidebarMenuItem>
          <SidebarMenuButton :tooltip="$t('sidebar.services')" @click="routeToPage(SERVICES_PAGE)"
            :is-active="isServicesPage">
            <FolderTree class="size-5" />
            <span class="group-data-[collapsible=icon]:hidden">{{ $t("sidebar.services") }}</span>
          </SidebarMenuButton>
        </SidebarMenuItem>
        <SidebarMenuItem>
          <SidebarMenuButton :tooltip="$t('sidebar.requests')" :is-active="isRequestsPage"
            @click="routeToPage(REQUESTS_PAGE)">
            <Globe class="size-5" />
            <span class="group-data-[collapsible=icon]:hidden">{{ $t("sidebar.requests") }}</span>
          </SidebarMenuButton>
        </SidebarMenuItem>
      </SidebarMenu>
    </SidebarContent>

    <SidebarFooter>
      <SidebarMenu>
        <SidebarMenuItem>
          <SidebarMenuButton :tooltip="$t('sidebar.settings')" :is-active="isSettingsPage"
            @click="routeToPage(SETTINGS_PAGE)">
            <Settings class="size-5" />
            <span class="group-data-[collapsible=icon]:hidden">{{ $t("sidebar.settings") }}</span>
          </SidebarMenuButton>
        </SidebarMenuItem>
      </SidebarMenu>
    </SidebarFooter>
  </Sidebar>
</template>