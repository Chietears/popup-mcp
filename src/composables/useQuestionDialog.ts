import {
  computed,
  onMounted,
  onUnmounted,
  ref,
  watch,
} from "vue";
import { invoke } from "@tauri-apps/api/core";
import {
  getCurrentWindow,
  type CloseRequestedEvent,
} from "@tauri-apps/api/window";
import { useI18n } from "vue-i18n";

import {
  useSelectionState,
  type QuestionState,
} from "@/composables/ask/useSelectionState";
import { useNavigation } from "@/composables/ask/useNavigation";
import { useKeyboardShortcuts } from "@/composables/ask/useKeyboardShortcuts";
import { useWindowGeometry } from "@/composables/useWindowGeometry";
import type {
  ResolvedAskUserQuestionPayload,
  Question,
} from "@/dialogs/types";

interface UseQuestionDialogProps {
  payload: ResolvedAskUserQuestionPayload;
}

type FinishedEmitter = (event: "finished") => void;

/**
 * 问卷对话框的业务状态与交互逻辑。
 * 将状态管理、导航、键盘事件、提交/取消流程拆分为多个组合式函数，便于维护与复用。
 */
export function useQuestionDialog(
  props: UseQuestionDialogProps,
  emit: FinishedEmitter,
) {
  const { t } = useI18n();
  const appWindow = getCurrentWindow();

  const dialogRootRef = ref<HTMLElement | null>(null);

  const currentRequest = ref<ResolvedAskUserQuestionPayload | null>(null);
  const expandedSummaryIndexes = ref<Set<number>>(new Set());
  const extraFeedback = ref("");
  const showCancelReasonDialog = ref(false);
  const cancelReason = ref("");
  const submitting = ref(false);
  const cancelling = ref(false);
  const errorMessage = ref("");

  const QUESTION_WINDOW_WIDTH = 900;
  const QUESTION_WINDOW_HEIGHT = 1000;
  const SUBMIT_OPTION_COUNT = 3;
  const layoutProfile = props.payload.layout;

  const { apply: applyGeometry, persist: persistGeometry } =
    useWindowGeometry(layoutProfile, {
      width: QUESTION_WINDOW_WIDTH,
      height: QUESTION_WINDOW_HEIGHT,
    });

  const {
    questionStates,
    hasInvalidOptionCount,
    initialize,
    toggleOption,
    showOtherInput,
    isOptionSelected,
    isQuestionAnswered,
    getQuestionAnswer,
    getAnsweredCount,
  } = useSelectionState();

  const {
    currentQuestionIndex,
    currentOptionIndex,
    previousQuestionIndex,
    questionTransition,
    isOnSubmitStep,
    navigateToQuestion,
    navigateQuestions,
    navigateOptions,
    setOptionIndex,
  } = useNavigation({
    totalQuestions: () => currentRequest.value?.questions.length ?? 0,
  });

  let unlistenClose: (() => void) | null = null;

  function initFromPayload(payload: ResolvedAskUserQuestionPayload) {
    currentRequest.value = payload;

    initialize(payload.questions);
    expandedSummaryIndexes.value = new Set();
    extraFeedback.value = "";
    errorMessage.value = "";
    showCancelReasonDialog.value = false;
    cancelReason.value = "";
    submitting.value = false;
    cancelling.value = false;
    navigateToQuestion(0);
  }

  function getCurrentQuestion(): Question | null {
    if (!currentRequest.value) return null;
    return currentRequest.value.questions[currentQuestionIndex.value] || null;
  }

  function getCurrentQuestionOptions() {
    const question = getCurrentQuestion();
    if (!question) return [];
    return [
      ...question.options,
      { label: "__other__", description: t("question.optionOtherLabel") },
    ];
  }

  function openCancelDialog() {
    if (!currentRequest.value) return;
    if (submitting.value || cancelling.value) return;
    showCancelReasonDialog.value = true;
  }

  function closeCancelDialog() {
    showCancelReasonDialog.value = false;
  }

  function scrollCurrentOptionIntoView() {
    const root = dialogRootRef.value;
    if (!root) return;

    let target: HTMLElement | null = null;

    if (isOnSubmitStep.value) {
      target = root.querySelector<HTMLElement>(
        `[data-submit-index="${currentOptionIndex.value}"]`,
      );
    } else {
      target = root.querySelector<HTMLElement>(
        `[data-option-index="${currentOptionIndex.value}"]`,
      );
    }

    if (!target) return;

    try {
      target.scrollIntoView({ block: "nearest", behavior: "smooth" });
    } catch {
      target.scrollIntoView({ block: "nearest" });
    }
  }

  function handleNavigateOptions(direction: "up" | "down") {
    const optionCount = isOnSubmitStep.value
      ? SUBMIT_OPTION_COUNT
      : getCurrentQuestionOptions().length;

    navigateOptions(direction, optionCount);
    void scrollCurrentOptionIntoView();
  }

  function toggleCurrentOptionBySpace() {
    if (isOnSubmitStep.value) return;

    const question = getCurrentQuestion();
    if (!question) return;

    const options = getCurrentQuestionOptions();
    const option = options[currentOptionIndex.value] as
      | { label: string; description?: string }
      | undefined;
    if (!option) return;

    if (option.label === "__other__") {
      showOtherInput(question.question, question.multiSelect);
      setTimeout(() => {
        const inputs = document.querySelectorAll(".other-input");
        if (inputs.length > 0) {
          (inputs[inputs.length - 1] as HTMLInputElement).focus();
        }
      }, 50);
    } else {
      toggleOption(question.question, option.label, question.multiSelect);
    }
  }

  function selectCurrentOption() {
    if (isOnSubmitStep.value) {
      if (currentOptionIndex.value === 0) {
        const el = document.querySelector<HTMLTextAreaElement>(
          ".extra-feedback-input",
        );
        el?.focus();
      } else if (currentOptionIndex.value === 1) {
        void submitAnswers();
      } else if (currentOptionIndex.value === 2 && currentRequest.value) {
        navigateToQuestion(currentRequest.value.questions.length - 1);
      }
      return;
    }

    const question = getCurrentQuestion();
    if (!question) return;

    const options = getCurrentQuestionOptions();
    const option = options[currentOptionIndex.value] as
      | { label: string; description?: string }
      | undefined;
    if (!option) return;

    if (option.label === "__other__") {
      showOtherInput(question.question, question.multiSelect);
      setTimeout(() => {
        const inputs = document.querySelectorAll(".other-input");
        if (inputs.length > 0) {
          (inputs[inputs.length - 1] as HTMLInputElement).focus();
        }
      }, 50);
    } else {
      toggleOption(question.question, option.label, question.multiSelect);

      if (!question.multiSelect) {
        setTimeout(() => {
          if (
            currentRequest.value &&
            currentQuestionIndex.value < currentRequest.value.questions.length
          ) {
            navigateQuestions("next");
          }
        }, 50);
      }
    }
  }

  function isQuestionAnsweredCountAware(questionText: string): boolean {
    return isQuestionAnswered(questionText);
  }

  async function submitAnswers() {
    if (!currentRequest.value || submitting.value) return;
    if (hasInvalidOptionCount.value) {
      errorMessage.value = String(t("question.errorInvalidOptionCount"));
      return;
    }

    for (const q of currentRequest.value.questions) {
      const hasSelectedOption = isQuestionAnswered(q.question);

      if (!hasSelectedOption) {
        errorMessage.value = t("question.errorPleaseAnswer", {
          question: q.question,
        });
        return;
      }
    }

    submitting.value = true;
    errorMessage.value = "";

    const answers: string[] = [];
    for (const q of currentRequest.value.questions) {
      const state = questionStates.value.get(q.question);
      if (!state) continue;

      const selectedLabels = new Set(state.selectedOptions);
      const parts: string[] = [];

      for (const option of q.options) {
        if (!selectedLabels.has(option.label)) continue;
        const segment = option.label;
        parts.push(segment);
      }

      const hasOtherText = state.showOther && state.otherText.trim();
      if (hasOtherText) {
        parts.push(state.otherText.trim());
      }

      if (parts.length > 0) {
        answers.push(`${q.question} → ${parts.join(", ")}`);
      }
    }

    try {
      const payload = {
        answers,
        extraInfo: extraFeedback.value.trim() || null,
      };
      await invoke("answer_interaction", {
        requestId: currentRequest.value.id,
        status: "ok",
        answers: JSON.stringify(payload),
        detailMessage: null,
      });

      await persistGeometry();

      // 开发模式下输出调试日志
      if (import.meta.env.DEV) {
        console.group("[开发模式] 工具返回数据");
        console.log("请求 ID:", currentRequest.value.id);
        console.log("提交状态:", "ok");
        console.log("答案数据:", payload.answers);
        console.log("额外说明:", payload.extraInfo || "(无)");
        console.log("提交时间:", new Date().toISOString());
        console.groupEnd();
      }

      currentRequest.value = null;
      questionStates.value.clear();
      emit("finished");
    } catch (err: unknown) {
      errorMessage.value = err
        ? String(err)
        : String(t("question.errorSubmitFailed"));
    } finally {
      submitting.value = false;
    }
  }

  async function cancelQuestions() {
    if (!currentRequest.value) return;

    try {
      await invoke("answer_interaction", {
        requestId: currentRequest.value.id,
        status: "cancelled",
        answers: null,
        detailMessage: cancelReason.value.trim() || null,
      });

      // 开发模式下输出调试日志
      if (import.meta.env.DEV) {
        console.group("[开发模式] 问卷取消数据");
        console.log("请求 ID:", currentRequest.value.id);
        console.log("提交状态:", "cancelled");
        console.log("取消原因:", cancelReason.value.trim() || "(无)");
        console.log("提交时间:", new Date().toISOString());
        console.groupEnd();
      }

      currentRequest.value = null;
      questionStates.value.clear();
      expandedSummaryIndexes.value = new Set();
      showCancelReasonDialog.value = false;
      cancelReason.value = "";
      await persistGeometry();
      emit("finished");
    } catch (err: unknown) {
      errorMessage.value = err
        ? String(err)
        : String(t("question.errorCancelFailed"));
    } finally {
      cancelling.value = false;
    }
  }

  function submitCancelFromDialog() {
    if (cancelling.value || !currentRequest.value) return;
    cancelling.value = true;
    void cancelQuestions();
  }

  function handleOtherInputEnter() {
    navigateQuestions("next");
  }

  function handleExtraFeedbackEnter(event: KeyboardEvent) {
    if (event.shiftKey) {
      return;
    }
    event.preventDefault();
    (event.target as HTMLTextAreaElement).blur();
  }

  function handleCancelReasonKeydown(event: KeyboardEvent) {
    if (event.key === "Enter" && !event.shiftKey) {
      event.preventDefault();
      event.stopPropagation();
      submitCancelFromDialog();
    }
  }

  function isTextLikeElement(target: EventTarget | null): boolean {
    if (!(target instanceof HTMLElement)) return false;

    if (target.isContentEditable) return true;

    if (target instanceof HTMLTextAreaElement) return true;

    if (target instanceof HTMLInputElement) {
      const textLikeTypes = [
        "text",
        "search",
        "email",
        "url",
        "tel",
        "password",
        "number",
      ];

      return textLikeTypes.includes(target.type || "text");
    }

    return false;
  }

  useKeyboardShortcuts({
    isOnSubmitStep: () => isOnSubmitStep.value,
    showCancelReason: () => showCancelReasonDialog.value,
    isTextLikeElement,
    navigateOptions: handleNavigateOptions,
    navigateQuestions,
    toggleCurrentOptionBySpace,
    selectCurrentOption,
    openCancelDialog,
    closeCancelDialog,
  });

  const answeredProgress = computed(() => {
    if (!currentRequest.value) return 0;
    const total = currentRequest.value.questions.length;
    if (total === 0) return 0;

    return getAnsweredCount(currentRequest.value.questions) / total;
  });

  const totalQuestions = computed(() => currentRequest.value?.questions.length ?? 0);

  const answeredCount = computed(() => {
    if (!currentRequest.value) return 0;
    return getAnsweredCount(currentRequest.value.questions);
  });

  const unansweredCount = computed(() => {
    return Math.max(0, totalQuestions.value - answeredCount.value);
  });

  const answeredSummaryItems = computed(() => {
    if (!currentRequest.value) return [] as Array<{ question: Question; index: number }>;

    return currentRequest.value.questions
      .map((q: Question, idx: number) => ({ question: q, index: idx }))
      .filter((item: { question: Question; index: number }) =>
        isQuestionAnswered(item.question.question),
      );
  });

  function toggleSummaryExpanded(index: number) {
    const next = new Set(expandedSummaryIndexes.value);

    if (next.has(index)) {
      next.delete(index);
    } else {
      next.add(index);
    }

    expandedSummaryIndexes.value = next;
  }

  function isSummaryExpanded(index: number): boolean {
    return expandedSummaryIndexes.value.has(index);
  }

  function areAllQuestionsAnswered(): boolean {
    if (!currentRequest.value) return false;
    return currentRequest.value.questions.every((q: Question) =>
      isQuestionAnswered(q.question),
    );
  }

  watch(
    () => props.payload.id,
    async () => {
      initFromPayload(props.payload);
      await applyGeometry();
    },
    { immediate: true },
  );

  onMounted(async () => {
    unlistenClose = await appWindow.onCloseRequested(
      async (event: CloseRequestedEvent) => {
        if (!currentRequest.value) {
          return;
        }

        event.preventDefault();
        openCancelDialog();
      },
    );
  });

  onUnmounted(() => {
    if (unlistenClose) {
      unlistenClose();
      unlistenClose = null;
    }
  });

  return {
    dialogRootRef,
    currentRequest,
    questionStates,
    expandedSummaryIndexes,
    extraFeedback,
    showCancelReasonDialog,
    cancelReason,
    submitting,
    cancelling,
    errorMessage,
    currentQuestionIndex,
    currentOptionIndex,
    previousQuestionIndex,
    questionTransition,
    answeredProgress,
    totalQuestions,
    answeredCount,
    unansweredCount,
    answeredSummaryItems,
    getCurrentQuestion,
    getCurrentQuestionOptions,
    isQuestionAnswered: isQuestionAnsweredCountAware,
    getQuestionAnswer,
    isOnSubmitStep,
    navigateToQuestion,
    navigateQuestions,
    navigateOptions: handleNavigateOptions,
    selectCurrentOption,
    toggleSummaryExpanded,
    isSummaryExpanded,
    handleOtherInputEnter,
    handleExtraFeedbackEnter,
    handleCancelReasonKeydown,
    submitCancelFromDialog,
    openCancelDialog,
    closeCancelDialog,
    areAllQuestionsAnswered,
    setOptionIndex,
    SUBMIT_OPTION_COUNT,
  };
}

export type { QuestionState };
