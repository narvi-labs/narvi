<template>
  <DropdownMenu>
    <template #trigger>
      <Button variant="outline" class="gap-2 w-auto min-w-[140px]">
        <span
          data-testid="environment-indicator"
          :class="['h-2 w-2 rounded-full', getIndicatorColorClass(service.activeEnvironment)]"
        />
        <span>{{ ENVIRONMENT_LABELS[service.activeEnvironment] }}</span>
      </Button>
    </template>
    <DropdownMenuContent>
      <DropdownMenuItem
        v-for="env in [Environment.Development, Environment.Staging, Environment.Production]"
        :key="env"
        @click="handleEnvironmentChange(env)"
        :class="env === service.activeEnvironment ? 'bg-accent' : ''"
      >
        <span
          :class="['h-2 w-2 rounded-full mr-2', getIndicatorColorClass(env)]"
        />
        {{ ENVIRONMENT_LABELS[env] }}
      </DropdownMenuItem>
    </DropdownMenuContent>
  </DropdownMenu>
</template>

<script setup lang="ts">
import type { Service } from "@/types/models";
import { Environment } from "@/types/models";
import { useWorkspaceStore } from "@/store/workspace";
import DropdownMenu from "@/components/ui/dropdown-menu/DropdownMenu.vue";
import Button from "@/components/ui/button/Button.vue";
import DropdownMenuContent from "@/components/ui/dropdown-menu/DropdownMenuContent.vue";
import DropdownMenuItem from "@/components/ui/dropdown-menu/DropdownMenuItem.vue";

interface Props {
  service: Service;
}

const props = defineProps<Props>();

const workspaceStore = useWorkspaceStore();

const ENVIRONMENT_LABELS: Record<Environment, string> = {
  [Environment.Development]: "Development",
  [Environment.Staging]: "Staging",
  [Environment.Production]: "Production",
};

const getIndicatorColorClass = (env: Environment): string => {
  switch (env) {
    case Environment.Development:
      return "bg-green-500";
    case Environment.Staging:
      return "bg-amber-500";
    case Environment.Production:
      return "bg-red-500";
  }
};

const handleEnvironmentChange = async (environment: Environment) => {
  if (environment === props.service.activeEnvironment) return;
  
  try {
    await workspaceStore.switchServiceEnvironment(props.service.id, environment);
  } catch (error) {
    console.error("Failed to switch environment:", error);
  }
};
</script>

