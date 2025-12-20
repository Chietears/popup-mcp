<script setup lang="ts">
import { nextTick, ref, watch } from "vue";
import { useI18n } from "vue-i18n";

const props = defineProps<{
  visible: boolean;
  cancelReason: string;
  cancelling: boolean;
}>();

const emit = defineEmits<{
  (e: "update:cancelReason", value: string): void;
  (e: "confirm"): void;
  (e: "close"): void;
  (e: "keydown", event: KeyboardEvent): void;
}>();

const { t } = useI18n();
const textareaRef = ref<HTMLTextAreaElement | null>(null);

watch(
  () => props.visible,
  async (visible) => {
    if (visible) {
      await nextTick();
      textareaRef.value?.focus();
      textareaRef.value?.select();
    }
  },
);
</script>

<template>
  <div v-if="visible" class="cancel-overlay">
    <div class="cancel-dialog">
      <header class="cancel-header">
        <div class="icon-wrapper">
          <span class="icon">?</span>
        </div>
        <div class="title-group">
          <h2 class="cancel-title">
            {{ t("question.cancelDialogTitle") }}
          </h2>
          <p class="cancel-tip">
            {{ t("question.cancelDialogTip") }}
          </p>
        </div>
      </header>
      <textarea
        ref="textareaRef"
        :value="cancelReason"
        class="cancel-textarea"
        rows="4"
        :placeholder="t('question.cancelDialogPlaceholder')"
        @input="emit('update:cancelReason', ($event.target as HTMLTextAreaElement).value)"
        @keydown="emit('keydown', $event as KeyboardEvent)"
      />
      <div class="cancel-footer">
        <div class="cancel-shortcuts">
          <div class="cancel-shortcut-line">
            {{ t("question.cancelDialogShortcutEnter") }}
          </div>
          <div class="cancel-shortcut-line">
            {{ t("question.cancelDialogShortcutShiftEnter") }}
          </div>
          <div class="cancel-shortcut-line">
            {{ t("question.cancelDialogShortcutEsc") }}
          </div>
        </div>
        <div class="cancel-actions">
          <button
            type="button"
            class="cancel-confirm"
            :disabled="cancelling"
            @click="emit('confirm')"
          >
            {{ t("question.cancelConfirm") }}
          </button>
          <button
            type="button"
            class="cancel-back"
            :disabled="cancelling"
            @click="emit('close')"
          >
            {{ t("question.cancelBack") }}
          </button>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.cancel-overlay {
  position: fixed;
  inset: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  background-color: rgba(0, 0, 0, 0.75);
  backdrop-filter: blur(4px);
  z-index: 40;
}

.cancel-dialog {
  width: 420px;
  max-width: 90vw;
  padding: 20px 22px 18px;
  border-radius: 16px;
  background: var(--glass-bg);
  backdrop-filter: blur(30px) saturate(180%);
  -webkit-backdrop-filter: blur(30px) saturate(180%);
  border: 0.5px solid var(--glass-border);
  box-shadow:
    0 20px 60px rgba(0, 0, 0, 0.5),
    0 2px 4px rgba(0, 0, 0, 0.2);
}

.cancel-header {
  display: flex;
  align-items: center;
  gap: 12px;
  margin-bottom: 12px;
}

.cancel-header .icon-wrapper {
  width: 40px;
  height: 40px;
  border-radius: 12px;
  display: flex;
  align-items: center;
  justify-content: center;
  background: var(--system-blue);
  box-shadow: 0 4px 12px rgba(0, 122, 255, 0.35);
  flex-shrink: 0;
}

.cancel-header .icon {
  color: #fff;
  font-size: 1.2rem;
  font-weight: 700;
}

.cancel-header .title-group {
  display: flex;
  flex-direction: column;
  gap: 4px;
  flex: 1;
}

.cancel-title {
  margin: 0;
  font-size: 1.05rem;
  font-weight: 600;
  color: #e5e7eb;
}

.cancel-tip {
  margin: 0;
  font-size: 0.8rem;
  color: var(--text-secondary);
}

.cancel-textarea {
  width: 100%;
  min-height: 80px;
  resize: vertical;
  padding: 10px 12px;
  border-radius: 10px;
  border: 0.5px solid rgba(142, 142, 147, 0.5);
  background-color: var(--bg-tertiary);
  color: var(--text-primary);
  font-family: inherit;
  font-size: 13px;
  line-height: 1.5;
  outline: none;
  box-sizing: border-box;
  transition: all 0.2s ease;
}

.cancel-textarea::placeholder {
  color: var(--text-tertiary);
}

.cancel-textarea:focus {
  border-color: var(--system-blue);
  box-shadow: 0 0 0 2px rgba(0, 122, 255, 0.2);
  background-color: var(--bg-secondary);
}

.cancel-footer {
  margin-top: 12px;
  display: flex;
  justify-content: space-between;
  align-items: flex-end;
  gap: 12px;
}

.cancel-actions {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
}

.cancel-confirm,
.cancel-back {
  padding: 8px 16px;
  border-radius: 12px;
  border: 0.5px solid transparent;
  font-size: 13px;
  cursor: pointer;
  background-color: transparent;
  color: var(--text-primary);
  transition: all 0.2s cubic-bezier(0.4, 0, 0.2, 1);
}

.cancel-confirm {
  background: var(--system-blue);
  color: #fff;
  border: none;
  font-weight: 500;
}

.cancel-confirm:hover:enabled {
  background: var(--system-blue-hover);
  transform: translateY(-1px);
  box-shadow: 0 4px 12px rgba(0, 122, 255, 0.3);
}

.cancel-back {
  border-color: rgba(142, 142, 147, 0.3);
  background-color: var(--bg-tertiary);
}

.cancel-back:hover:enabled {
  background-color: var(--bg-secondary);
}

.cancel-confirm:disabled,
.cancel-back:disabled {
  opacity: 0.7;
  cursor: default;
}

.cancel-shortcuts {
  margin-top: 8px;
  font-size: 11px;
  color: #9ca3af;
  text-align: left;
}

.cancel-shortcut-line + .cancel-shortcut-line {
  margin-top: 2px;
}
</style>
