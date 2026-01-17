<template>
  <SidebarMenu>
    <SidebarMenuItem>
      <DropdownMenu>
        <template #trigger>
          <SidebarMenuButton
            size="lg"
            class="data-[state=open]:bg-sidebar-accent data-[state=open]:text-sidebar-accent-foreground"
          >
            <Avatar class="h-8 w-8 rounded-lg">
              <img :src="user.avatar" :alt="user.name" />
            </Avatar>
            <div class="grid flex-1 text-left text-sm leading-tight">
              <span class="truncate font-medium">{{ user.name }}</span>
              <span class="truncate text-xs">{{ user.email }}</span>
            </div>
            <ChevronsUpDown class="ml-auto size-4" />
          </SidebarMenuButton>
        </template>
        <DropdownMenuContent>
          <slot />
        </DropdownMenuContent>
      </DropdownMenu>
    </SidebarMenuItem>
  </SidebarMenu>
</template>

<script setup lang="ts">
import { ChevronsUpDown } from "lucide-vue-next";
import {
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
} from "@/components/ui/sidebar-parts";
import DropdownMenu, { DropdownMenuContent } from "@/components/ui/dropdown-menu.vue";
import Avatar from "@/components/ui/avatar.vue";

interface Props {
  user: {
    name: string;
    email: string;
    avatar: string;
  };
}

defineProps<Props>();
</script>

