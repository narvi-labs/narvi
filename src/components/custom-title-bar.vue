<template>
  <div
    class="flex h-8 items-center justify-end bg-sidebar border-b border-sidebar-border px-2 select-none w-full"
    data-tauri-drag-region
    @dblclick="handleDoubleClick"
  >
    <div class="flex items-center gap-1">
      <Button
        variant="ghost"
        size="icon"
        class="h-6 w-6 hover:bg-sidebar-accent"
        @click="handleMinimize"
      >
        <Minimize class="h-3 w-3" />
      </Button>
      <Button
        variant="ghost"
        size="icon"
        class="h-6 w-6 hover:bg-sidebar-accent"
        @click="handleMaximize"
      >
        <Maximize class="h-3 w-3" />
      </Button>
      <Button
        variant="ghost"
        size="icon"
        class="h-6 w-6 hover:bg-destructive hover:text-destructive-foreground"
        @click="handleClose"
      >
        <X class="h-3 w-3" />
      </Button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { onMounted } from "vue";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Minimize, Maximize, X } from "lucide-vue-next";
import Button from "./ui/button/Button.vue";

let appWindow: any = null;

onMounted(async () => {
  try {
    appWindow = await getCurrentWindow();
  } catch (error) {
    console.warn("Tauri window API not available:", error);
  }
});

const handleMinimize = async () => {
  if (appWindow) {
    await appWindow.minimize();
  }
};

const handleMaximize = async () => {
  if (appWindow) {
    const isMaximized = await appWindow.isMaximized();
    if (isMaximized) {
      await appWindow.unmaximize();
    } else {
      await appWindow.maximize();
    }
  }
};

const handleClose = async () => {
  if (appWindow) {
    await appWindow.close();
  }
};

const handleDoubleClick = async () => {
  await handleMaximize();
};
</script>

