<template>
  <DropdownMenu>
    <template #default="{ open }">
      <DropdownMenuTrigger as-child>
        <Button variant="outline" size="icon">
          <Sun class="h-[1.2rem] w-[1.2rem] scale-100 rotate-0 transition-all dark:scale-0 dark:-rotate-90" />
          <Moon class="absolute h-[1.2rem] w-[1.2rem] scale-0 rotate-90 transition-all dark:scale-100 dark:rotate-0" />
          <span class="sr-only">{{ $t("titleBar.toggleTheme") }}</span>
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent>
        <DropdownMenuItem @click="themeStore.setTheme('light')">
          {{ $t("common.light") }}
        </DropdownMenuItem>
        <DropdownMenuItem @click="themeStore.setTheme('dark')">
          {{ $t("common.dark") }}
        </DropdownMenuItem>
        <DropdownMenuItem @click="themeStore.setTheme('system')">
          {{ $t("common.system") }}
        </DropdownMenuItem>
      </DropdownMenuContent>
    </template>
  </DropdownMenu>
</template>

<script setup lang="ts">
import { Sun, Moon } from "lucide-vue-next";
import { useThemeStore } from "@/store/theme";
import Button from "@/components/ui/button/Button.vue";
import DropdownMenu from "@/components/ui/dropdown-menu/DropdownMenu.vue";
import DropdownMenuTrigger from "@/components/ui/dropdown-menu/DropdownMenuTrigger.vue";
import DropdownMenuContent from "@/components/ui/dropdown-menu/DropdownMenuContent.vue";
import DropdownMenuItem from "@/components/ui/dropdown-menu/DropdownMenuItem.vue";

const themeStore = useThemeStore();
</script>

