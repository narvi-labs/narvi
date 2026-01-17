<template>
  <div class="h-screen w-screen rounded-[10px] overflow-hidden bg-background">
    <SidebarProvider :open="false">
      <AppSidebar  />
      <SidebarInset class="overflow-hidden">
        <div class="flex flex-1 flex-col overflow-hidden">
          <router-view />
        </div>
      </SidebarInset>
      <FloatingSearchBar />
      <Sheet v-model="mobileMenuOpen" side="left" class="md:hidden">
        <div class="p-4">
          <AppSidebar />
        </div>
      </Sheet>
    </SidebarProvider>
  </div>
</template>

<script setup lang="ts">
import { useIsMobile } from "@/hooks/use-mobile";
import { ref, watch } from "vue";
import { useRouter } from "vue-router";
import Sheet from "./components/ui/sheet/Sheet.vue";
import SidebarInset from "./components/ui/sidebar/SidebarInset.vue";
import SidebarProvider from "./components/ui/sidebar/SidebarProvider.vue";
import AppSidebar from "./containers/AppSidebar.vue";
import FloatingSearchBar from "@/modules/search-bar/floating-search-bar.vue";

const router = useRouter();
const isMobile = useIsMobile();
const mobileMenuOpen = ref(false);

// Close mobile menu when navigating
watch(() => router.currentRoute.value.path, () => {
  mobileMenuOpen.value = false;
});
</script>

