<script setup lang="ts">
const props = defineProps<{ progress: number }>();
</script>

<template>
  <div class="top-progress-bar">
    <div class="progress-fill" :style="{ width: `${Math.min(1, Math.max(0, props.progress)) * 100}%` }" />
  </div>
</template>

<style scoped>
.top-progress-bar {
  position: relative;
  height: 3px;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.06);
  overflow: visible;
  margin-bottom: 18px;
}

.progress-fill {
  height: 100%;
  border-radius: inherit;
  background-image: var(--gradient-primary);
  box-shadow: 0 0 6px rgba(0, 122, 255, 0.4);
  transition: width 0.35s cubic-bezier(0.4, 0, 0.2, 1);
}
</style>
