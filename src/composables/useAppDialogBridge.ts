import { computed, onMounted, onUnmounted } from "vue";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useI18n } from "vue-i18n";
import { decodeInteraction } from "@/dialogs/registry";
import type { InteractionPayload } from "@/dialogs/types";
import { useUiDialog } from "./useUiDialog";

/**
 * 应用层对话框桥接逻辑：
 * - 负责监听 Tauri 后端事件；
 * - 将事件转交给 useUiDialog 维护的队列；
 * - 在所有对话框关闭时隐藏窗口。
 */
export function useAppDialogBridge() {
  const { t } = useI18n();

  const appWindow = getCurrentWindow();
  const windowLabel = appWindow.label;

  const {
    activeDialog,
    queueSize,
    queueStatsByKind,
    isIdle,
    enqueue,
    advance,
    clearQueue,
  } = useUiDialog(windowLabel);

  let unlistenInteraction: (() => void) | null = null;

  const queueText = computed(() => {
    const size = queueSize.value;

    if (!size) {
      return t("app.queue.empty");
    }

    const stats = queueStatsByKind.value;
    const parts: string[] = [];

    if (stats.question > 0) {
      parts.push(t("app.queue.kindQuestion", { count: stats.question }));
    }
    if (stats.confirm > 0) {
      parts.push(t("app.queue.kindConfirm", { count: stats.confirm }));
    }

    const detail =
      parts.length > 0
        ? `${t("app.queue.tailDetailPrefix")}${parts.join(t("app.queue.tailSeparator"))}`
        : "";

    return `${t("app.queue.tailPrefix", { size })}${detail}`;
  });

  async function handleDialogFinished() {
    // 先切换到队列中的下一个请求（如果有）
    advance();

    // 若当前已无激活对话框，则隐藏窗口
    if (isIdle.value) {
      try {
        await appWindow.hide();
      } catch (err) {
        console.error("隐藏窗口失败", err);
      }
    }
  }

  onMounted(async () => {
    unlistenInteraction = await listen<InteractionPayload>("ui:request", (event) => {
      const dialog = decodeInteraction(event.payload);

      if (!dialog) {
        console.warn("[ui:request] 未知 kind，忽略：", event.payload.kind);
        return;
      }

      enqueue(dialog);
    });
  });

  onUnmounted(() => {
    if (unlistenInteraction) {
      unlistenInteraction();
      unlistenInteraction = null;
    }
    clearQueue();
  });

  return {
    activeDialog,
    queueText,
    handleDialogFinished,
  };
}
