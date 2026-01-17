<script setup lang="ts">
import type { TreeItemProps } from "reka-ui";
import { TreeItem as RekaTreeItem, useForwardProps } from "reka-ui";

const props = defineProps<TreeItemProps>();
const forwarded = useForwardProps(props);
</script>

<template>
  <RekaTreeItem
    data-slot="tree-item"
    v-bind="forwarded"
  >
    <slot />
  </RekaTreeItem>
</template>

