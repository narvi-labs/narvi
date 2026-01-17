<template>
  <SidebarGroup>
    <SidebarGroupLabel>
      Services
      <Button variant="ghost" size="icon" class="size-4 px-8">
        <Plus />
      </Button>
    </SidebarGroupLabel>
    <SidebarMenu>
      <SidebarMenuItem v-for="item in services" :key="item.title">
        <Collapsible :default-open="item.isActive" class="group/collapsible">
          <template #trigger="{ open }">
            <SidebarMenuButton>
              <component v-if="item.icon" :is="item.icon" />
              <span>{{ item.title }}</span>
              <ChevronRight :class="['ml-auto transition-transform duration-200', open && 'rotate-90']" />
            </SidebarMenuButton>
          </template>
          <template #content>
            <SidebarMenuSub>
              <SidebarMenuSubItem v-for="subItem in item.items" :key="subItem.title">
                <SidebarMenuSubButton>
                  <a :href="subItem.url">
                    <span>{{ subItem.title }}</span>
                  </a>
                </SidebarMenuSubButton>
              </SidebarMenuSubItem>
            </SidebarMenuSub>
          </template>
        </Collapsible>
      </SidebarMenuItem>
    </SidebarMenu>
  </SidebarGroup>
</template>

<script setup lang="ts">
import { ChevronRight, Plus, type LucideIcon } from "lucide-vue-next";
import Collapsible from "@/components/ui/collapsible.vue";
import {
  SidebarGroup,
  SidebarGroupLabel,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarMenuSub,
  SidebarMenuSubButton,
  SidebarMenuSubItem,
} from "@/components/ui/sidebar-parts";
import Button from "../ui/button.vue";

interface Props {
  services?: {
    title: string;
    url: string;
    icon?: LucideIcon;
    isActive?: boolean;
    items?: {
      title: string;
      url: string;
    }[];
  }[];
}

withDefaults(defineProps<Props>(), {
  services: () => [],
});
</script>

