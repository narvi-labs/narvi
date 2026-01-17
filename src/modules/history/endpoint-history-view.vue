<template>
  <div class="p-6">
    <h2 class="text-xl font-bold mb-4">Endpoint History</h2>
    <p class="text-muted-foreground">Service ID: {{ serviceId }}, Endpoint ID: {{ endpointId }}</p>
  </div>
</template>

<script setup lang="ts">
interface Props {
  serviceId: string;
  endpointId: string;
}

defineProps<Props>();
</script>

