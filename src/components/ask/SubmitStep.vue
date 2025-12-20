<script setup lang="ts">
import { useI18n } from "vue-i18n";
import type { Question } from "@/dialogs/types";

const props = defineProps<{
  extraFeedback: string;
  currentOptionIndex: number;
  answeredCount: number;
  unansweredCount: number;
  totalQuestions: number;
  areAllQuestionsAnswered: boolean;
  answeredSummaryItems: Array<{ question: Question; index: number }>;
  isSummaryExpanded: (index: number) => boolean;
  toggleSummaryExpanded: (index: number) => void;
  getQuestionAnswer: (questionText: string) => string;
}>();

const emit = defineEmits<{
  (e: "update:extraFeedback", value: string): void;
  (e: "setAndSelect", index: number): void;
  (e: "navigateToQuestion", index: number): void;
  (e: "extraEnter", event: KeyboardEvent): void;
}>();

const { t } = useI18n();
</script>

<template>
  <div class="question-block current submit-confirmation">
    <header class="question-header submit-header">
      <div class="submit-header-main">
        <p class="question-text">
          <span class="question-icon">◈</span>
          {{ t("question.submitTitle") }}
        </p>
        <p class="submit-summary">
          {{
            t("question.submitSummary", {
              total: totalQuestions,
              answered: answeredCount,
              unanswered: unansweredCount,
            })
          }}
        </p>
      </div>
      <div class="submit-header-side">
        <span
          class="submit-status-chip"
          :class="{ danger: !areAllQuestionsAnswered }"
        >
          <span class="status-dot-small" />
          <span v-if="areAllQuestionsAnswered">
            {{ t("question.submitStatusAllDone") }}
          </span>
          <span v-else>
            {{
              t("question.submitStatusUnanswered", {
                unanswered: unansweredCount,
              })
            }}
          </span>
        </span>
      </div>
    </header>

    <section
      class="extra-feedback"
      :class="{ focused: currentOptionIndex === 0 }"
      data-submit-index="0"
    >
      <label class="extra-feedback-label">
        {{ t("question.extraInfoLabel") }}
      </label>
      <textarea
        :value="extraFeedback"
        class="extra-feedback-input"
        rows="3"
        :placeholder="t('question.extraInfoPlaceholder')"
        @input="
          emit(
            'update:extraFeedback',
            ($event.target as HTMLTextAreaElement).value
          )
        "
        @click.stop
        @keydown.enter="emit('extraEnter', $event)"
      />
    </section>

    <div class="submit-actions">
      <button
        class="submit-primary"
        :class="{
          focused: currentOptionIndex === 1,
          disabled: !areAllQuestionsAnswered,
        }"
        type="button"
        data-submit-index="1"
        :disabled="!areAllQuestionsAnswered"
        @click="emit('setAndSelect', 1)"
      >
        <span class="submit-primary-label">
          {{ t("question.submitPrimaryLabel") }}
        </span>
        <span class="submit-primary-desc">
          {{
            areAllQuestionsAnswered
              ? t("question.submitPrimaryDescDone")
              : t("question.submitPrimaryDescNotDone")
          }}
        </span>
      </button>

      <button
        class="submit-secondary"
        :class="{ focused: currentOptionIndex === 2 }"
        type="button"
        data-submit-index="2"
        @click="emit('setAndSelect', 2)"
      >
        <span class="submit-secondary-label">
          {{ t("question.submitSecondaryLabel") }}
        </span>
        <span class="submit-secondary-desc">
          {{ t("question.submitSecondaryDesc") }}
        </span>
      </button>
    </div>

    <section class="summary">
      <header class="summary-list-header">
        <div class="summary-title">
          <span class="summary-title-chip">
            {{ t("question.summaryTitleChip") }}
          </span>
          <span class="summary-title-count">
            {{
              t("question.summaryTitleCount", {
                answered: answeredCount,
              })
            }}
          </span>
        </div>
        <p v-if="!areAllQuestionsAnswered" class="summary-unanswered-hint">
          {{
            t("question.summaryUnansweredHint", {
              unanswered: unansweredCount,
            })
          }}
        </p>
      </header>

      <div v-if="answeredSummaryItems.length > 0" class="summary-list">
        <article
          v-for="item in answeredSummaryItems"
          :key="item.index"
          class="summary-item summary-item-clickable"
          @click="emit('navigateToQuestion', item.index)"
        >
          <header class="summary-header">
            <div class="summary-header-main">
              <span class="question-number">{{ item.index + 1 }}</span>
              <span class="question-title">{{ item.question.header }}</span>
              <span class="question-kind-badge">
                {{
                  item.question.multiSelect
                    ? t("question.questionKindMulti")
                    : t("question.questionKindSingle")
                }}
              </span>
            </div>
            <button
              type="button"
              class="summary-toggle"
              @click.stop="toggleSummaryExpanded(item.index)"
            >
              <span class="summary-toggle-text">
                {{
                  isSummaryExpanded(item.index)
                    ? t("question.summaryToggleHideQuestion")
                    : t("question.summaryToggleShowQuestion")
                }}
              </span>
              <span class="summary-toggle-icon">
                {{ isSummaryExpanded(item.index) ? "▴" : "▾" }}
              </span>
            </button>
          </header>

          <div class="summary-answer-row">
            <span class="summary-answer">
              {{ getQuestionAnswer(item.question.question) }}
            </span>
          </div>

          <p v-if="isSummaryExpanded(item.index)" class="summary-question-text">
            {{ item.question.question }}
          </p>
        </article>
      </div>

      <p v-else class="summary-empty-hint">
        {{ t("question.summaryEmptyHint") }}
      </p>
    </section>
  </div>
</template>

<style scoped>
.question-block {
  margin-top: 18px;
  padding: 18px 18px 16px;
  border-radius: 16px;
  background: var(--glass-bg);
  backdrop-filter: blur(25px) saturate(180%);
  -webkit-backdrop-filter: blur(25px) saturate(180%);
  border: 0.5px solid var(--glass-border);
  box-shadow: 0 10px 30px rgba(0, 0, 0, 0.3), 0 1px 2px rgba(0, 0, 0, 0.15);
  display: flex;
  flex-direction: column;
  flex: 1 1 auto;
  min-height: 0;
  overflow-y: auto;
}

.submit-header {
  flex-direction: row;
  justify-content: space-between;
  align-items: center;
  gap: 12px;
  margin-bottom: 16px;
}

.submit-summary {
  margin: 0 0 16px;
  font-size: 0.84rem;
  color: var(--text-secondary);
}

.submit-header-side {
  flex-shrink: 0;
}

.submit-status-chip {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 6px 10px;
  border-radius: 999px;
  font-size: 0.78rem;
  border: 1px solid rgba(52, 211, 153, 0.6);
  background: rgba(6, 95, 70, 0.4);
  color: #bbf7d0;
}

.submit-status-chip.danger {
  border-color: rgba(248, 113, 113, 0.7);
  background: rgba(127, 29, 29, 0.7);
  color: #fecaca;
}

.status-dot-small {
  width: 6px;
  height: 6px;
  border-radius: 999px;
  background-image: var(--gradient-primary);
}

.extra-feedback {
  margin-top: 0;
  padding: 12px 14px;
  border-radius: 12px;
  background-color: rgba(15, 23, 42, 0.6);
  border: 1px solid rgba(148, 163, 184, 0.4);
  box-shadow: 0 14px 30px rgba(15, 23, 42, 0.6);
  backdrop-filter: blur(12px);
  transition: border-color 0.2s ease, box-shadow 0.2s ease,
    background-color 0.2s ease;
}

.extra-feedback-label {
  display: block;
  margin-bottom: 6px;
  font-size: 12px;
  letter-spacing: 0.06em;
  text-transform: uppercase;
  color: #9ca3af;
}

.extra-feedback-input {
  width: 100%;
  min-height: 72px;
  resize: vertical;
  padding: 8px 10px;
  border-radius: 8px;
  border: 1px solid rgba(148, 163, 184, 0.5);
  background-color: rgba(15, 23, 42, 0.9);
  color: #e5e7eb;
  font-family: inherit;
  font-size: 13px;
  line-height: 1.5;
  outline: none;
  transition: border-color 0.2s ease, box-shadow 0.2s ease,
    background-color 0.2s ease;
}

.extra-feedback-input::placeholder {
  color: #6b7280;
}

.extra-feedback-input:focus {
  border-color: rgba(56, 189, 248, 0.9);
  box-shadow: 0 0 0 2px rgba(56, 189, 248, 0.45);
  background-color: rgba(15, 23, 42, 1);
}

.extra-feedback.focused {
  border-color: rgba(56, 189, 248, 0.9);
  box-shadow: 0 0 0 2px rgba(56, 189, 248, 0.45);
}

.submit-actions {
  margin-top: 10px;
  display: flex;
  flex-direction: column;
  gap: 10px;
  position: relative;
  z-index: 1;
  isolation: isolate;
}

.submit-primary,
.submit-secondary {
  width: 100%;
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 3px;
  padding: 12px 14px;
  border-radius: 12px;
  border: 0.5px solid rgba(255, 255, 255, 0.1);
  background: var(--bg-secondary);
  cursor: pointer;
  font-size: 0.86rem;
  transition: all 0.2s cubic-bezier(0.4, 0, 0.2, 1);
}

.submit-primary.focused,
.submit-secondary.focused {
  border-color: rgba(56, 189, 248, 0.9);
  box-shadow: 0 0 0 2px rgba(56, 189, 248, 0.45);
}

.submit-primary {
  background: var(--system-blue);
  border-color: transparent;
}

.submit-primary.focused {
  background: var(--system-blue-hover);
  transform: translateY(-1px);
  box-shadow: 0 0 0 2px rgba(56, 189, 248, 0.45);
}

.submit-primary:hover:not(.disabled):not(.focused) {
  background: var(--system-blue);
  transform: translateY(-0.5px);
  box-shadow: 0 2px 8px rgba(0, 122, 255, 0.2);
}

.submit-primary.disabled {
  opacity: 0.5;
  cursor: not-allowed;
  outline-color: rgba(255, 255, 255, 0.3);
}

.submit-secondary {
  border-style: solid;
  background: var(--bg-tertiary);
}

.submit-secondary.focused {
  background: var(--bg-secondary);
  transform: translateY(-1px);
  box-shadow: 0 0 0 2px rgba(56, 189, 248, 0.45);
}

.submit-secondary:hover:not(.focused) {
  background: var(--bg-tertiary);
  transform: translateY(-0.5px);
  box-shadow: 0 2px 6px rgba(0, 0, 0, 0.14);
}

.submit-primary-label {
  font-weight: 600;
  color: #fff;
}

.submit-secondary-label {
  font-weight: 600;
  color: var(--text-primary);
}

.submit-primary-desc,
.submit-secondary-desc {
  font-size: 0.76rem;
  color: var(--text-secondary);
}

.summary {
  margin-top: 16px;
  flex: 1 1 auto;
  min-height: 0;
}

.summary-list-header {
  display: flex;
  flex-direction: column;
  gap: 4px;
  margin-bottom: 8px;
}

.summary-title {
  display: flex;
  align-items: baseline;
  gap: 8px;
  font-size: 13px;
  color: #e5e7eb;
}

.summary-title-chip {
  padding: 2px 8px;
  border-radius: 999px;
  font-size: 11px;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: #a5b4fc;
  background: linear-gradient(
    90deg,
    rgba(37, 99, 235, 0.18),
    rgba(129, 140, 248, 0.24)
  );
  border: 1px solid rgba(129, 140, 248, 0.6);
}

.summary-title-count {
  font-size: 12px;
  color: #9ca3af;
}

.summary-unanswered-hint {
  margin: 0;
  font-size: 12px;
  color: #fbbf24;
}

.summary-list {
  display: flex;
  flex-direction: column;
  gap: 6px;
  margin-top: 8px;
}

.summary-item {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 8px 10px;
  border-radius: 10px;
  background-color: rgba(15, 23, 42, 0.7);
  border: 1px solid rgba(148, 163, 184, 0.5);
  transition: border-color 0.18s ease, background-color 0.18s ease,
    box-shadow 0.18s ease, transform 0.18s ease;
}

.summary-item-clickable {
  cursor: pointer;
}

.summary-item-clickable:hover {
  border-color: rgba(56, 189, 248, 0.9);
  background-color: rgba(15, 23, 42, 0.95);
  box-shadow: 0 10px 28px rgba(15, 23, 42, 0.9);
  transform: translateY(-1px);
}

.summary-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.summary-header-main {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
}

.question-number {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 18px;
  height: 18px;
  border-radius: 999px;
  font-size: 11px;
  color: #e5e7eb;
  background: rgba(15, 23, 42, 0.8);
  border: 1px solid rgba(148, 163, 184, 0.7);
}

.question-text {
  margin-top: 0;
}

.question-title {
  font-size: 13px;
  color: #e5e7eb;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.question-kind-badge {
  padding: 1px 6px;
  border-radius: 999px;
  font-size: 10px;
  color: #a5b4fc;
  background-color: rgba(30, 64, 175, 0.35);
  border: 1px solid rgba(129, 140, 248, 0.6);
}

.summary-toggle {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  padding: 2px 6px;
  border-radius: 999px;
  border: none;
  background-color: transparent;
  font-size: 11px;
  color: #9ca3af;
  cursor: pointer;
  transition: color 0.15s ease, background-color 0.15s ease;
}

.summary-toggle:hover {
  color: #e5e7eb;
  background-color: rgba(15, 23, 42, 0.9);
}

.summary-toggle-icon {
  font-size: 9px;
}

.summary-answer-row {
  display: flex;
  align-items: baseline;
  gap: 6px;
  font-size: 12px;
  color: #9ca3af;
}

.summary-answer {
  flex: 1;
  color: #e5e7eb;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.summary-question-text {
  margin: 0;
  font-size: 12px;
  color: #9ca3af;
  line-height: 1.5;
}

.summary-empty-hint {
  margin-top: 8px;
  font-size: 12px;
  color: #9ca3af;
}
</style>
