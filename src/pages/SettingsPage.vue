<template>
  <div class="p-6 space-y-6">
    <div class="flex items-center justify-between">
      <h1 class="text-2xl font-bold">{{ $t("common.settings") }}</h1>
      <Button variant="outline" @click="handleBack">{{ $t("common.back") }}</Button>
    </div>
    
    <div class="space-y-4">
      <div class="flex items-center justify-between">
        <div>
          <h2 class="text-lg font-semibold">{{ $t("common.theme") }}</h2>
          <p class="text-sm text-muted-foreground">{{ $t("common.chooseTheme") }}</p>
        </div>
        <ModeToggle />
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { useRouter } from "vue-router";
import ModeToggle from "@/modules/theme/mode-toggle.vue";
import Button from "@/components/ui/button/Button.vue";

const router = useRouter();

const handleBack = () => {
  router.push({ name: "dashboard" });
};
</script>

