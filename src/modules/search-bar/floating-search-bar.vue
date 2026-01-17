<template>
    <!-- Floating search icon button -->
    <button
        class="fixed top-4 right-4 z-40 h-10 w-10 rounded-full bg-background border border-border shadow-lg hover:shadow-xl transition-all duration-200 flex items-center justify-center hover:scale-105 active:scale-95"
        @click="openSearch" aria-label="Search">
        <Search class="h-4 w-4 text-muted-foreground" />
    </button>

    <!-- Backdrop -->
    <Transition name="backdrop">
        <div v-if="isOpen" class="fixed inset-0 z-40 bg-black/40 backdrop-blur-sm" @click="closeSearch" />
    </Transition>

    <!-- Spotlight-style overlay -->
    <Transition name="spotlight">
        <div v-if="isOpen"
            class="fixed inset-0 z-50 flex items-start justify-center pt-[20vh] px-4 pointer-events-none">
            <!-- Search container -->
            <div class="w-full max-w-2xl pointer-events-auto" @click.stop>
                <!-- Search bar -->
                <div class="bg-background rounded-2xl shadow-2xl overflow-hidden transition-all duration-300"
                    :class="isFocused ? 'ring-2 ring-ring ring-offset-2' : ''">
                    <div class="flex items-center px-4 py-4 gap-3">
                        <Search class="h-5 w-5 shrink-0 text-muted-foreground" />
                        <Input ref="inputRef" v-model="searchQuery" :placeholder="$t('common.search')"
                            class="flex-1 border-0 bg-transparent text-lg outline-none placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-0"
                            @focus="isFocused = true" @blur="isFocused = false" @keydown.escape="closeSearch"
                            @keydown.down.prevent="navigateDown" @keydown.up.prevent="navigateUp"
                            @keydown.enter.prevent="handleSelect" />
                        <kbd
                            class="pointer-events-none hidden h-6 select-none items-center gap-1 rounded border bg-muted px-2 font-mono text-xs font-medium opacity-100 sm:flex">
                            <span class="text-xs">⌘</span>K
                        </kbd>
                    </div>

                    <!-- Results -->
                    <div v-if="showResults && filteredResults.length > 0"
                        class="border-t max-h-[400px] overflow-y-auto">
                        <div class="p-2 space-y-1">
                            <button v-for="(result, index) in filteredResults" :key="result.id" :class="[
                                'flex w-full items-center gap-3 rounded-lg px-3 py-3 text-sm outline-none transition-colors',
                                selectedIndex === index
                                    ? 'bg-accent text-accent-foreground'
                                    : 'hover:bg-accent hover:text-accent-foreground'
                            ]" @click="handleResultClick(result)" @mouseenter="selectedIndex = index">
                                <component :is="result.icon" class="h-5 w-5 shrink-0" />
                                <span class="flex-1 text-left">{{ result.label }}</span>
                                <kbd v-if="result.shortcut" class="ml-auto text-xs opacity-60">
                                    {{ result.shortcut }}
                                </kbd>
                            </button>
                        </div>
                    </div>
                </div>
            </div>
        </div>
    </Transition>
</template>

<script setup lang="ts">
import { ref, computed, watch, nextTick } from "vue";
import { useEventListener } from "@vueuse/core";
import { useRouter } from "vue-router";
import { Search, Home, FolderTree, Globe, Settings } from "lucide-vue-next";
import Input from "@/components/ui/input/Input.vue";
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
const isFocused = ref(false);
const inputRef = ref<InstanceType<typeof Input> | null>(null);

const results: CommandResult[] = [
    {
        id: "home",
        label: "Go to Home",
        icon: Home,
        action: () => {
            router.push({ name: HOME_PAGE });
            closeSearch();
        },
    },
    {
        id: "services",
        label: "Go to Services",
        icon: FolderTree,
        action: () => {
            router.push({ name: SERVICES_PAGE });
            closeSearch();
        },
    },
    {
        id: "requests",
        label: "Go to Requests",
        icon: Globe,
        action: () => {
            router.push({ name: REQUESTS_PAGE });
            closeSearch();
        },
    },
    {
        id: "settings",
        label: "Go to Settings",
        icon: Settings,
        action: () => {
            router.push({ name: SETTINGS_PAGE });
            closeSearch();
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

const showResults = computed(() => {
    return isOpen.value && filteredResults.value.length > 0;
});

const openSearch = () => {
    isOpen.value = true;
    searchQuery.value = "";
    selectedIndex.value = 0;
    nextTick(() => {
        const inputElement = inputRef.value?.$el;
        if (inputElement) {
            inputElement.focus();
        }
    });
};

const closeSearch = () => {
    isOpen.value = false;
    searchQuery.value = "";
    selectedIndex.value = 0;
    isFocused.value = false;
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

// Keyboard shortcut handler - Ctrl/Cmd+K to open
useEventListener("keydown", (event: KeyboardEvent) => {
    if ((event.metaKey || event.ctrlKey) && event.key === "k") {
        event.preventDefault();
        if (isOpen.value) {
            closeSearch();
        } else {
            openSearch();
        }
    }
    // Close on Escape
    if (event.key === "Escape" && isOpen.value) {
        event.preventDefault();
        closeSearch();
    }
});

// Reset selected index when search query changes
watch(searchQuery, () => {
    selectedIndex.value = 0;
});
</script>

<style scoped>
/* Backdrop animation */
.backdrop-enter-active,
.backdrop-leave-active {
    transition: opacity 0.2s ease;
}

.backdrop-enter-from,
.backdrop-leave-to {
    opacity: 0;
}

/* Spotlight animation */
.spotlight-enter-active,
.spotlight-leave-active {
    transition: opacity 0.2s ease;
}

.spotlight-enter-active>div,
.spotlight-leave-active>div {
    transition: transform 0.3s cubic-bezier(0.16, 1, 0.3, 1), opacity 0.2s ease;
}

.spotlight-enter-from {
    opacity: 0;
}

.spotlight-enter-from>div {
    transform: scale(0.95) translateY(-10px);
    opacity: 0;
}

.spotlight-enter-to {
    opacity: 1;
}

.spotlight-enter-to>div {
    transform: scale(1) translateY(0);
    opacity: 1;
}

.spotlight-leave-from {
    opacity: 1;
}

.spotlight-leave-from>div {
    transform: scale(1) translateY(0);
    opacity: 1;
}

.spotlight-leave-to {
    opacity: 0;
}

.spotlight-leave-to>div {
    transform: scale(0.95) translateY(-10px);
    opacity: 0;
}
</style>
