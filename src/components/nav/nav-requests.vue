<template>
  <SidebarGroup class="group-data-[collapsible=icon]:hidden">
    <SidebarGroupLabel class="flex items-center justify-between">
      <span class="text-xs font-semibold text-sidebar-foreground/70 uppercase tracking-wider">
        Requests
      </span>
      <Button 
        variant="ghost" 
        size="icon" 
        class="h-6 w-6 hover:bg-sidebar-accent"
        title="Add Request"
      >
        <Plus class="h-4 w-4" />
      </Button>
    </SidebarGroupLabel>
    <SidebarMenu>
      <SidebarMenuItem v-for="item in requests" :key="item.id">
        <SidebarMenuButton>
          <component :is="item.icon" />
          <span>{{ item.name }}</span>
        </SidebarMenuButton>
      </SidebarMenuItem>
    </SidebarMenu>
  </SidebarGroup>
</template>

<script setup lang="ts">
import { Plus, type LucideIcon } from "lucide-vue-next";
import {
  SidebarGroup,
  SidebarGroupLabel,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
} from "@/components/ui/sidebar-parts";
import Button from "../ui/button.vue";

interface Props {
  requests: {
    id: string;
    name: string;
    icon: LucideIcon;
  }[];
}

defineProps<Props>();
</script>

