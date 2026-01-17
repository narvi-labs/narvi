<template>
  <Dialog :model-value="open" @update:model-value="setOpen">
    <template v-if="!open" #trigger>
      <slot />
    </template>
    <DialogContent>
      <DialogHeader>
        <DialogTitle>Create New Endpoint</DialogTitle>
        <DialogDescription>
          Add a new endpoint to this service.
        </DialogDescription>
      </DialogHeader>
      <form @submit.prevent="handleSubmit">
        <div class="space-y-4 py-4">
          <div class="space-y-2">
            <Label for="name">Endpoint Name</Label>
            <Input
              id="name"
              v-model="name"
              placeholder="e.g., Get User"
              :disabled="isLoading"
              :aria-invalid="error ? 'true' : 'false'"
            />
          </div>
          <div class="space-y-2">
            <Label for="method">HTTP Method</Label>
            <DropdownMenu>
              <template #trigger>
                <Button
                  id="method"
                  variant="outline"
                  class="w-full justify-between"
                  :disabled="isLoading"
                >
                  {{ METHOD_LABELS[method] }}
                  <ChevronDown class="h-4 w-4 opacity-50" />
                </Button>
              </template>
              <DropdownMenuContent>
                <DropdownMenuItem
                  v-for="m in HTTP_METHODS"
                  :key="m"
                  @click="method = m"
                >
                  {{ METHOD_LABELS[m] }}
                </DropdownMenuItem>
              </DropdownMenuContent>
            </DropdownMenu>
          </div>
          <div class="space-y-2">
            <Label for="path">Path</Label>
            <Input
              id="path"
              v-model="path"
              placeholder="e.g., /users/:id"
              :disabled="isLoading"
            />
          </div>
          <p v-if="error" class="text-sm text-destructive" role="alert">
            {{ error }}
          </p>
        </div>
        <DialogFooter>
          <Button
            type="button"
            variant="outline"
            @click="setOpen(false)"
            :disabled="isLoading"
          >
            Cancel
          </Button>
          <Button type="submit" :disabled="isLoading || !name.trim() || !path.trim()">
            Create
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>

<script setup lang="ts">
import { ref, watch, computed } from "vue";
import { ChevronDown } from "lucide-vue-next";

import { useWorkspaceStore } from "@/store/workspace";
import { HttpMethod } from "@/types/models";
import Dialog from "./ui/dialog/Dialog.vue";
import DialogContent from "./ui/dialog/DialogContent.vue";
import DialogHeader from "./ui/dialog/DialogHeader.vue";
import DialogTitle from "./ui/dialog/DialogTitle.vue";
import DialogDescription from "./ui/dialog/DialogDescription.vue";
import Label from "./ui/label/Label.vue";
import Input from "./ui/input/Input.vue";
import DialogFooter from "./ui/dialog/DialogFooter.vue";

interface Props {
  serviceId: string;
  open?: boolean;
}

const props = defineProps<Props>();

const emit = defineEmits<{
  "update:open": [value: boolean];
}>();

const internalOpen = ref(false);
const open = computed({
  get: () => props.open ?? internalOpen.value,
  set: (value) => {
    if (props.open === undefined) {
      internalOpen.value = value;
    }
    emit("update:open", value);
  },
});

const setOpen = (value: boolean) => {
  open.value = value;
};

const HTTP_METHODS: HttpMethod[] = [
  HttpMethod.GET,
  HttpMethod.POST,
  HttpMethod.PUT,
  HttpMethod.PATCH,
  HttpMethod.DELETE,
  HttpMethod.HEAD,
  HttpMethod.OPTIONS,
];

const METHOD_LABELS: Record<HttpMethod, string> = {
  [HttpMethod.GET]: "GET",
  [HttpMethod.POST]: "POST",
  [HttpMethod.PUT]: "PUT",
  [HttpMethod.PATCH]: "PATCH",
  [HttpMethod.DELETE]: "DELETE",
  [HttpMethod.HEAD]: "HEAD",
  [HttpMethod.OPTIONS]: "OPTIONS",
};

const name = ref("");
const method = ref<HttpMethod>(HttpMethod.GET);
const path = ref("");
const isLoading = ref(false);
const error = ref<string | null>(null);

const workspaceStore = useWorkspaceStore();

const handleSubmit = async () => {
  if (!name.value.trim()) {
    error.value = "Endpoint name is required";
    return;
  }

  if (!path.value.trim()) {
    error.value = "Path is required";
    return;
  }

  isLoading.value = true;
  error.value = null;

  try {
    await workspaceStore.addEndpoint(props.serviceId, name.value.trim(), method.value, path.value.trim());
    name.value = "";
    method.value = HttpMethod.GET;
    path.value = "";
    setOpen(false);
    await workspaceStore.loadWorkspace();
  } catch (err) {
    error.value = err instanceof Error ? err.message : "Failed to create endpoint";
  } finally {
    isLoading.value = false;
  }
};

watch(() => props.open, (newVal) => {
  if (!newVal) {
    name.value = "";
    method.value = HttpMethod.GET;
    path.value = "";
    error.value = null;
  }
});
</script>


