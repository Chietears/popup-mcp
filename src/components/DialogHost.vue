<script setup lang="ts">
import type { DialogInstance } from "@/dialogs/types";

defineProps<{ dialog: DialogInstance | null }>();
const emit = defineEmits<{ (event: "finished"): void }>();

function handleFinished() {
  emit("finished");
}
</script>

<template>
  <component
    v-if="dialog"
    :is="dialog.component"
    :key="dialog.payload.id"
    :payload="dialog.payload"
    @finished="handleFinished"
  />
</template>
