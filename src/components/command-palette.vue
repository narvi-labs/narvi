<template>
  <Dialog :open="isOpen" @update:open="setIsOpen">
    <DialogOverlay class="bg-black/80 backdrop-blur-sm" />
    <DialogContent
      :show-close-button="false"
      class="max-w-2xl w-full p-0 gap-0 overflow-hidden"
      @pointer-down-outside="handleClose"
      @escape-key-down="handleClose"
    >
      <div class="flex items-center border-b px-3">
        <Search class="mr-2 h-4 w-4 shrink-0 opacity-50" />
        <Input
          ref="inputRef"
          v-model="searchQuery"
          :placeholder="$t('common.search')"
          class="flex h-14 w-full rounded-md border-0 bg-transparent py-3 text-sm outline-none placeholder:text-muted-foreground focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-50"
          @keydown.escape="handleClose"
          @keydown.down.prevent="navigateDown"
          @keydown.up.prevent="navigateUp"
          @keydown.enter.prevent="handleSelect"
        />
        <kbd
          class="pointer-events-none hidden h-5 select-none items-center gap-1 rounded border bg-muted px-1.5 font-mono text-[10px] font-medium opacity-100 sm:flex"
        >
          <span class="text-xs">⌘</span>K
        </kbd>
      </div>
      <div class="max-h-[300px] overflow-y-auto p-2">
        <div v-if="filteredResults.length === 0" class="py-6 text-center text-sm text-muted-foreground">
          No results found.
        </div>
        <div v-else class="space-y-1">
          <button
            v-for="(result, index) in filteredResults"
            :key="result.id"
            :class="[
              'flex w-full items-center gap-2 rounded-sm px-2 py-1.5 text-sm outline-none transition-colors',
              selectedIndex === index
                ? 'bg-accent text-accent-foreground'
                : 'hover:bg-accent hover:text-accent-foreground'
            ]"
            @click="handleResultClick(result)"
            @mouseenter="selectedIndex = index"
          >
            <component :is="result.icon" class="h-4 w-4" />
            <span>{{ result.label }}</span>
            <kbd v-if="result.shortcut" class="ml-auto text-xs opacity-60">
              {{ result.shortcut }}
            </kbd>
          </button>
        </div>
      </div>
    </DialogContent>
  </Dialog>
</template>

<script setup lang="ts">
import { ref, computed, watch, nextTick } from "vue";
import { useEventListener } from "@vueuse/core";
import { useRouter } from "vue-router";
import { Search, Home, FolderTree, Globe, Settings } from "lucide-vue-next";
import Dialog from "./ui/dialog/Dialog.vue";
import DialogContent from "./ui/dialog/DialogContent.vue";
import DialogOverlay from "./ui/dialog/DialogOverlay.vue";
import Input from "./ui/input/Input.vue";
import { HOME_PAGE, SERVICES_PAGE, REQUESTS_PAGE, SETTINGS_PAGE } from "@/router";

interface CommandResult {
  id: string;
  label: string;
  icon: any;
  action: () => void;
  shortcut?: string;
}

const router = useRouter();
const isOpen = ref(false);
const searchQuery = ref("");
const selectedIndex = ref(0);
const inputRef = ref<InstanceType<typeof Input> | null>(null);

const results: CommandResult[] = [
  {
    id: "home",
    label: "Go to Home",
    icon: Home,
    action: () => {
      router.push({ name: HOME_PAGE });
      handleClose();
    },
  },
  {
    id: "services",
    label: "Go to Services",
    icon: FolderTree,
    action: () => {
      router.push({ name: SERVICES_PAGE });
      handleClose();
    },
  },
  {
    id: "requests",
    label: "Go to Requests",
    icon: Globe,
    action: () => {
      router.push({ name: REQUESTS_PAGE });
      handleClose();
    },
  },
  {
    id: "settings",
    label: "Go to Settings",
    icon: Settings,
    action: () => {
      router.push({ name: SETTINGS_PAGE });
      handleClose();
    },
  },
];

const filteredResults = computed(() => {
  if (!searchQuery.value.trim()) {
    return results;
  }
  const query = searchQuery.value.toLowerCase();
  return results.filter((result) =>
    result.label.toLowerCase().includes(query)
  );
});

const setIsOpen = (value: boolean) => {
  isOpen.value = value;
  if (value) {
    searchQuery.value = "";
    selectedIndex.value = 0;
    nextTick(() => {
      const inputElement = inputRef.value?.$el;
      if (inputElement) {
        inputElement.focus();
      }
    });
  }
};

const handleClose = () => {
  setIsOpen(false);
};

const handleSelect = () => {
  if (filteredResults.value[selectedIndex.value]) {
    filteredResults.value[selectedIndex.value].action();
  }
};

const handleResultClick = (result: CommandResult) => {
  result.action();
};

const navigateDown = () => {
  selectedIndex.value = Math.min(selectedIndex.value + 1, filteredResults.value.length - 1);
};

const navigateUp = () => {
  selectedIndex.value = Math.max(selectedIndex.value - 1, 0);
};

// Keyboard shortcut handler
useEventListener("keydown", (event: KeyboardEvent) => {
  if ((event.metaKey || event.ctrlKey) && event.key === "k") {
    event.preventDefault();
    setIsOpen(!isOpen.value);
  }
});

// Reset selected index when search query changes
watch(searchQuery, () => {
  selectedIndex.value = 0;
});
</script>

