<template>
  <div class="flex flex-col h-full overflow-hidden">
    <div class="p-4 border-b">
      <h3 class="text-sm font-semibold">Response</h3>
    </div>
    <div class="flex-1 overflow-auto p-4">
      <div v-if="!response" class="text-center text-muted-foreground py-8">
        <p class="text-sm">No response yet. Execute a request to see the response here.</p>
      </div>
      <div v-else class="space-y-4">
        <div>
          <div class="flex items-center gap-2 mb-2">
            <span class="text-xs font-medium text-muted-foreground">Status:</span>
            <span :class="cn('text-xs font-semibold', getStatusColorClass(response.statusCode))">
              {{ response.statusCode }}
            </span>
            <span class="text-xs text-muted-foreground">•</span>
            <span class="text-xs text-muted-foreground">{{ response.durationMs }}ms</span>
          </div>
        </div>
        <div v-if="response.error" class="p-3 bg-destructive/10 border border-destructive/20 rounded">
          <p class="text-sm text-destructive font-medium">Error</p>
          <p class="text-sm text-destructive/80 mt-1">{{ response.error }}</p>
        </div>
        <div v-if="response.responseBody" class="space-y-2">
          <div class="flex items-center justify-between">
            <span class="text-xs font-medium text-muted-foreground">Body</span>
          </div>
          <pre class="p-3 bg-muted rounded text-xs overflow-x-auto">{{ formatResponseBody(response.responseBody) }}</pre>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from "vue";
import type { RequestHistoryEntry } from "@/types/models";
import { cn } from "@/lib/utils";

interface Props {
  response?: RequestHistoryEntry | null;
}

const props = defineProps<Props>();

const getStatusColorClass = (statusCode: number): string => {
  if (statusCode >= 200 && statusCode < 300) return "text-green-600";
  if (statusCode >= 300 && statusCode < 400) return "text-amber-600";
  if (statusCode >= 400) return "text-red-600";
  return "text-muted-foreground";
};

const formatResponseBody = (body: string): string => {
  try {
    const parsed = JSON.parse(body);
    return JSON.stringify(parsed, null, 2);
  } catch {
    return body;
  }
};
</script>

