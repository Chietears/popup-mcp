<script setup lang="ts">
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import TopProgressBar from "@/components/ask/TopProgressBar.vue";
import AskBreadcrumbs from "@/components/ask/AskBreadcrumbs.vue";
import QuestionStep from "@/components/ask/QuestionStep.vue";
import SubmitStep from "@/components/ask/SubmitStep.vue";
import ErrorAlert from "@/components/ask/ErrorAlert.vue";
import ShortcutsBar from "@/components/ask/ShortcutsBar.vue";
import CancelOverlay from "@/components/ask/CancelOverlay.vue";
import type { ResolvedAskUserQuestionPayload } from "@/dialogs/types";
import { useQuestionDialog } from "@/composables/useQuestionDialog";

const props = defineProps<{
  payload: ResolvedAskUserQuestionPayload;
}>();

const emit = defineEmits<{
  (e: "finished"): void;
}>();

const { t } = useI18n();

const {
  dialogRootRef,
  currentRequest,
  questionStates,
  extraFeedback,
  showCancelReasonDialog,
  cancelReason,
  submitting,
  cancelling,
  errorMessage,
  currentQuestionIndex,
  currentOptionIndex,
  questionTransition,
  answeredProgress,
  totalQuestions,
  answeredCount,
  unansweredCount,
  answeredSummaryItems,
  getCurrentQuestion,
  getCurrentQuestionOptions,
  isQuestionAnswered,
  getQuestionAnswer,
  isOnSubmitStep,
  navigateToQuestion,
  navigateQuestions,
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
} = useQuestionDialog(props, emit);

const getQuestionAnswerDisplay = (questionText: string) =>
  getQuestionAnswer(questionText, t("question.unanswered"));

const currentQuestionState = computed(() => {
  const question = getCurrentQuestion();
  if (!question) return undefined;
  return questionStates.value.get(question.question);
});

function handleQuestionSelect(index: number) {
  setOptionIndex(index);
  selectCurrentOption();
}

function handleSubmitSelect(index: number) {
  setOptionIndex(index);
  selectCurrentOption();
}
</script>

<template>
  <section v-if="currentRequest" ref="dialogRootRef" class="question-dialog">
    <TopProgressBar :progress="answeredProgress" />

    <div class="question-scroll">
      <AskBreadcrumbs
        :questions="currentRequest!.questions"
        :current-index="currentQuestionIndex"
        :is-question-answered="isQuestionAnswered"
        :is-submit-step="isOnSubmitStep"
        @navigate="navigateToQuestion"
      />

      <Transition :name="questionTransition" mode="out-in">
        <SubmitStep
          v-if="isOnSubmitStep"
          :key="'submit'"
          :extra-feedback="extraFeedback"
          :current-option-index="currentOptionIndex"
          :answered-count="answeredCount"
          :unanswered-count="unansweredCount"
          :total-questions="totalQuestions"
          :are-all-questions-answered="areAllQuestionsAnswered()"
          :answered-summary-items="answeredSummaryItems"
          :is-summary-expanded="isSummaryExpanded"
          :toggle-summary-expanded="toggleSummaryExpanded"
          :get-question-answer="getQuestionAnswerDisplay"
          @update:extraFeedback="(val: string) => (extraFeedback = val)"
          @setAndSelect="handleSubmitSelect"
          @navigateToQuestion="navigateToQuestion"
          @extraEnter="handleExtraFeedbackEnter"
        />

        <QuestionStep
          v-else-if="getCurrentQuestion()"
          :key="currentQuestionIndex"
          :question="getCurrentQuestion()!"
          :question-state="currentQuestionState"
          :current-option-index="currentOptionIndex"
          @select="handleQuestionSelect"
          @otherEnter="handleOtherInputEnter"
        />
      </Transition>

      <Transition name="fade">
        <ErrorAlert v-if="errorMessage" :message="errorMessage" />
      </Transition>
    </div>

    <ShortcutsBar />

    <CancelOverlay
      :visible="showCancelReasonDialog"
      :cancel-reason="cancelReason"
      :cancelling="cancelling"
      @update:cancelReason="(val: string) => (cancelReason = val)"
      @confirm="submitCancelFromDialog"
      @close="closeCancelDialog"
      @keydown="handleCancelReasonKeydown"
    />
  </section>
</template>

<style scoped>
.question-dialog {
  position: relative;
  z-index: 1;
  flex: 1;
  display: flex;
  flex-direction: column;
  padding: 14px 24px 22px;
  min-height: 0;
  max-height: 100%;
}

.question-scroll {
  flex: 1 1 auto;
  min-height: 0;
  display: flex;
  flex-direction: column;
  overflow: visible;
}

.fade-enter-active,
.fade-leave-active {
  transition: opacity 0.2s ease;
}

.fade-enter-from,
.fade-leave-to {
  opacity: 0;
}

.slide-left-enter-active,
.slide-left-leave-active,
.slide-right-enter-active,
.slide-right-leave-active {
  transition: all 0.25s ease;
}

.slide-left-enter-from,
.slide-right-leave-to {
  opacity: 0;
  transform: translateX(12px);
}

.slide-left-leave-to,
.slide-right-enter-from {
  opacity: 0;
  transform: translateX(-12px);
}
</style>
