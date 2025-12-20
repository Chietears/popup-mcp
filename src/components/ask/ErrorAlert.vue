<script setup lang="ts">
const props = defineProps<{ message: string }>();
</script>

<template>
  <p v-if="props.message" class="error">
    <span class="error-icon">⚠</span>
    {{ props.message }}
  </p>
</template>

<style scoped>
.error {
  margin-top: 10px;
  font-size: 0.82rem;
  color: #fecaca;
  display: flex;
  align-items: center;
  gap: 6px;
}

.error-icon {
  color: #f97316;
}
</style>
