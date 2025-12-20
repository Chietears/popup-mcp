<script setup lang="ts">
const props = defineProps<{
  variant?: "default" | "info" | "danger" | "success" | "warning" | "error";
}>();
</script>

<template>
  <section class="dialog-shell" :class="props.variant">
    <slot />
  </section>
</template>

<style scoped>
.dialog-shell {
  position: relative;
  z-index: 1;
  flex: 1;
  display: flex;
  flex-direction: column;
  padding: 18px 24px 22px;
  min-height: 0;
  max-height: 100%;
  background: transparent;
}

.dialog-shell.danger .header-icon {
  background: #ff3b30;
  box-shadow: 0 4px 12px rgba(255, 59, 48, 0.4);
}

.dialog-shell.success .header-icon {
  background: #34c759;
  box-shadow: 0 4px 12px rgba(52, 199, 89, 0.35);
}

.dialog-shell.warning .header-icon {
  background: #ff9500;
  box-shadow: 0 4px 12px rgba(255, 149, 0, 0.4);
}

.dialog-shell.error .header-icon {
  background: #ff3b30;
  box-shadow: 0 4px 12px rgba(255, 59, 48, 0.4);
}
</style>
