<script setup lang="ts">
import { useI18n } from "vue-i18n";

const { t } = useI18n();
</script>

<template>
  <footer class="shortcuts-bar">
    <span class="shortcut-item">
      {{ t("question.shortcutsUpDown") }}
    </span>
    <span class="separator">|</span>
    <span class="shortcut-item">
      {{ t("question.shortcutsLeftRight") }}
    </span>
    <span class="separator">|</span>
    <span class="shortcut-item">
      {{ t("question.shortcutsSpace") }}
    </span>
    <span class="separator">|</span>
    <span class="shortcut-item">
      {{ t("question.shortcutsEnter") }}
    </span>
    <span class="separator">|</span>
    <span class="shortcut-item">
      {{ t("question.shortcutsEsc") }}
    </span>
  </footer>
</template>

<style scoped>
.shortcuts-bar {
  flex-shrink: 0;
  margin-top: 18px;
  padding-top: 10px;
  border-top: 1px solid rgba(31, 41, 55, 0.9);
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  font-size: 0.78rem;
  color: var(--text-secondary);
}

.shortcut-item {
  padding: 2px 6px;
  border-radius: 999px;
  background: rgba(15, 23, 42, 0.9);
}

.separator {
  opacity: 0.6;
}
</style>
