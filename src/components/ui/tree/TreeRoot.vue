<script setup lang="ts">
import type { TreeRootProps, TreeRootEmits } from "reka-ui";
import { TreeRoot as RekaTreeRoot, useForwardPropsEmits } from "reka-ui";

const props = defineProps<TreeRootProps>();
const emits = defineEmits<TreeRootEmits>();
const forwarded = useForwardPropsEmits(props, emits);
</script>

<template>
  <RekaTreeRoot
    v-slot="slotProps"
    data-slot="tree-root"
    v-bind="forwarded"
  >
    <slot v-bind="slotProps" />
  </RekaTreeRoot>
</template>

