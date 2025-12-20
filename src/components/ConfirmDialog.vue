<script setup lang="ts">
import { onMounted, onUnmounted, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import {
  getCurrentWindow,
  type CloseRequestedEvent,
} from "@tauri-apps/api/window";
import { useI18n } from "vue-i18n";
import DialogShell from "@/components/common/DialogShell.vue";
import { useWindowGeometry } from "@/composables/useWindowGeometry";
import type { ResolvedConfirmDialogPayload } from "@/dialogs/types";

const props = defineProps<{
  payload: ResolvedConfirmDialogPayload;
}>();

const emit = defineEmits<{
  (e: "finished"): void;
}>();

const appWindow = getCurrentWindow();
const { t } = useI18n();

const layoutProfile = props.payload.layout;

const { apply: applyGeometry, persist: persistGeometry } = useWindowGeometry(
  layoutProfile,
  { width: 520, height: 360 },
);

const focusedIndex = ref(0); // 0 = 确认, 1 = 取消

let unlistenClose: (() => void) | null = null;

async function sendResult(confirmed: boolean) {
  try {
    await invoke("answer_interaction", {
      requestId: props.payload.id,
      status: "ok",
      answers: JSON.stringify({ confirmed }),
      detailMessage: null,
    });

    await persistGeometry();

    // 开发模式下输出调试日志
    if (import.meta.env.DEV) {
      console.group("[开发模式] 确认对话框返回数据");
      console.log("请求 ID:", props.payload.id);
      console.log("对话框标题:", props.payload.title);
      console.log("用户选择:", confirmed ? "确认" : "取消");
      console.log("提交时间:", new Date().toISOString());
      console.groupEnd();
    }

    emit("finished");
  } catch (err) {
    // 这里只记录到控制台即可，错误信息由后端处理。
    console.error("发送确认结果失败", err);
  }
}

function handleConfirm() {
  sendResult(true);
}

function handleCancel() {
  sendResult(false);
}

function handleKeyDown(event: KeyboardEvent) {
  switch (event.key) {
    case "ArrowLeft":
    case "ArrowRight":
      focusedIndex.value = 1 - focusedIndex.value;
      event.preventDefault();
      break;
    case "Enter":
      if (focusedIndex.value === 0) {
        handleConfirm();
      } else {
        handleCancel();
      }
      event.preventDefault();
      break;
    case "Escape":
      handleCancel();
      event.preventDefault();
      break;
    default:
      break;
  }
}

onMounted(async () => {
  focusedIndex.value = props.payload.defaultConfirm ? 0 : 1;
  await applyGeometry();

  unlistenClose = await appWindow.onCloseRequested(
    async (event: CloseRequestedEvent) => {
      event.preventDefault();
      handleCancel();
    }
  );

  window.addEventListener("keydown", handleKeyDown);
});

onUnmounted(() => {
  if (unlistenClose) {
    unlistenClose();
    unlistenClose = null;
  }

  window.removeEventListener("keydown", handleKeyDown);
});
</script>

<template>
  <DialogShell
    class="confirm-dialog"
    :variant="props.payload.danger ? 'danger' : 'default'"
  >
    <header class="confirm-header">
      <div class="icon-wrapper" :class="{ danger: props.payload.danger }">
        <span v-if="props.payload.danger" class="icon">!</span>
        <span v-else class="icon">?</span>
      </div>
      <div class="title-group">
        <h2 class="title">{{ props.payload.title }}</h2>
        <p class="subtitle">{{ t("confirm.subtitle") }}</p>
      </div>
    </header>

    <main class="confirm-body">
      <p class="message">
        {{ props.payload.message }}
      </p>
    </main>

    <footer class="confirm-footer">
      <button
        class="btn cancel-btn"
        :class="{ focused: focusedIndex === 1 }"
        @click="
          focusedIndex = 1;
          handleCancel();
        "
      >
        {{ props.payload.cancelLabel }}
      </button>
      <button
        class="btn confirm-btn"
        :class="{ focused: focusedIndex === 0 }"
        @click="
          focusedIndex = 0;
          handleConfirm();
        "
      >
        {{ props.payload.confirmLabel }}
      </button>
    </footer>
  </DialogShell>
</template>

<style scoped>
.confirm-header {
  display: flex;
  align-items: center;
  gap: 12px;
}

.icon-wrapper {
  width: 40px;
  height: 40px;
  border-radius: 12px;
  display: flex;
  align-items: center;
  justify-content: center;
  background: var(--system-blue);
  box-shadow: 0 4px 12px rgba(0, 122, 255, 0.35);
}

.icon-wrapper.danger {
  background: #FF3B30;
  box-shadow: 0 4px 12px rgba(255, 59, 48, 0.4);
}

.icon {
  color: #fff;
  font-weight: 700;
}

.title-group {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.title {
  margin: 0;
  font-size: 1.05rem;
}

.subtitle {
  margin: 0;
  font-size: 0.8rem;
  color: var(--text-secondary);
}

.confirm-body {
  margin-top: 10px;
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  padding-right: 4px;
}

.message {
  margin: 0;
  font-size: 0.9rem;
  color: var(--text-primary);
  white-space: pre-wrap;
}

.confirm-footer {
  /* 将按钮区域吸附到内容区域底部 */
  margin-top: auto;
  padding-top: 12px;
  display: flex;
  justify-content: flex-end;
  gap: 10px;
}

.btn {
  min-width: 96px;
  padding: 9px 16px;
  border-radius: 12px;
  border: 0.5px solid rgba(142, 142, 147, 0.3);
  background: var(--bg-tertiary);
  color: var(--text-primary);
  font-size: 0.85rem;
  cursor: pointer;
  transition: all 0.2s cubic-bezier(0.4, 0, 0.2, 1);
}

.btn:hover {
  background: var(--bg-secondary);
  transform: translateY(-1px);
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.2);
}

.btn.focused {
  box-shadow: 0 0 0 2px rgba(0, 122, 255, 0.3);
  border-color: var(--system-blue);
}

.confirm-btn {
  background: var(--system-blue);
  color: #fff;
  border: none;
  font-weight: 500;
}

.confirm-dialog.danger .confirm-btn {
  background: #FF3B30;
}

.confirm-btn:hover {
  background: var(--system-blue-hover);
  transform: translateY(-1px);
  box-shadow: 0 4px 12px rgba(0, 122, 255, 0.3);
}

.confirm-dialog.danger .confirm-btn:hover {
  background: #FF453A;
  box-shadow: 0 4px 12px rgba(255, 59, 48, 0.3);
}

.cancel-btn {
  background: var(--bg-tertiary);
}

.cancel-btn:hover {
  background: var(--bg-secondary);
}
</style>
