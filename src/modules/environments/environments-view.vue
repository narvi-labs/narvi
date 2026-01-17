<template>
  <div class="p-6">
    <h2 class="text-xl font-bold mb-4">Environments View</h2>
    <p class="text-muted-foreground">Service ID: {{ serviceId }}</p>
  </div>
</template>

<script setup lang="ts">
interface Props {
  serviceId: string;
}

defineProps<Props>();
</script>

