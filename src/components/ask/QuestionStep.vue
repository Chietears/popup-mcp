<script setup lang="ts">
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import type { Question } from "@/dialogs/types";
import type { QuestionState } from "@/composables/ask/useSelectionState";

const props = defineProps<{
  question: Question;
  questionState: QuestionState | undefined;
  currentOptionIndex: number;
}>();

const emit = defineEmits<{
  (e: "select", index: number): void;
  (e: "otherEnter"): void;
}>();

const { t } = useI18n();

const optionCount = computed(() => props.question.options.length);

function isSelected(label: string) {
  return props.questionState?.selectedOptions.has(label) ?? false;
}

function showOther() {
  return props.questionState?.showOther ?? false;
}
</script>

<template>
  <div class="question-block current">
    <header class="question-header">
      <span class="header-chip">{{ question.header }}</span>
      <h3 class="question-text">
        <span class="question-icon">
          {{ question.multiSelect ? "☑" : "◉" }}
        </span>
        {{ question.question }}
        <span class="question-type">
          {{
            question.multiSelect
              ? t("question.questionTypeMulti")
              : t("question.questionTypeSingle")
          }}
        </span>
      </h3>
    </header>

    <div class="options">
      <label
        v-for="(opt, optIdx) in question.options"
        :key="opt.label"
        class="option-item"
        :class="{
          selected: isSelected(opt.label),
          focused: optIdx === currentOptionIndex,
        }"
        :data-option-index="optIdx"
        @click.prevent="emit('select', optIdx)"
      >
        <span class="option-number">{{ optIdx + 1 }}</span>
        <span class="option-control">
          <input
            class="option-control-input"
            :type="question.multiSelect ? 'checkbox' : 'radio'"
            :name="`question-${question.question}`"
            :value="opt.label"
            :checked="isSelected(opt.label)"
            @click.prevent
          />
        </span>
        <div class="option-content">
          <div class="option-label">{{ opt.label }}</div>
          <div class="option-description">{{ opt.description }}</div>
        </div>
      </label>

      <div
        class="option-other"
        :class="{ focused: currentOptionIndex === optionCount }"
        :data-option-index="optionCount"
      >
        <label
          class="other-trigger"
          :class="{ active: showOther() }"
          @click.prevent="emit('select', optionCount)"
        >
          <span class="option-number">
            {{ optionCount + 1 }}
          </span>
          <span class="option-control">
            <input
              class="option-control-input"
              :type="question.multiSelect ? 'checkbox' : 'radio'"
              :name="`question-${question.question}`"
              value="__other__"
              :checked="showOther()"
              @click.prevent
            />
          </span>
          <span class="other-label">
            {{ t("question.optionOtherLabel") }}
          </span>
        </label>
        <input
          v-if="showOther()"
          v-model="questionState!.otherText"
          type="text"
          class="other-input"
          placeholder="请输入..."
          @click.stop
          @keydown.enter.prevent="emit('otherEnter')"
        />
      </div>
    </div>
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
}

.question-header {
  display: flex;
  flex-direction: column;
  gap: 14px;
  margin-bottom: 16px;
}

.header-chip {
  display: inline-flex;
  align-items: center;
  padding: 3px 10px;
  border-radius: 8px;
  background: rgba(0, 122, 255, 0.15);
  color: var(--system-blue-hover);
  font-size: 0.75rem;
  font-weight: 500;
}

.question-text {
  margin: 0;
  font-size: 1.02rem;
}

.question-icon {
  margin-right: 6px;
}

.question-type {
  margin-left: 6px;
  font-size: 0.8rem;
  color: var(--text-secondary);
}

.options {
  display: flex;
  flex-direction: column;
  gap: 10px;
  flex: 1 1 auto;
  min-height: 0;
  overflow-y: auto;
  padding: 6px 4px 10px 4px;
}

.option-item {
  position: relative;
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 12px 14px;
  border-radius: 12px;
  border: 0.5px solid rgba(255, 255, 255, 0.1);
  background: var(--bg-secondary);
  cursor: pointer;
  transition: all 0.2s cubic-bezier(0.4, 0, 0.2, 1);
}

.option-item:hover:not(.focused) {
  border-color: rgba(0, 122, 255, 0.25);
  background: linear-gradient(
      180deg,
      rgba(255, 255, 255, 0.03),
      rgba(255, 255, 255, 0.01)
    ),
    var(--bg-secondary);
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.14);
  transform: translateY(-0.5px);
}

.option-item.selected {
  border-color: var(--system-blue);
  background: rgba(0, 122, 255, 0.1);
  box-shadow: 0 0 0 1px rgba(0, 122, 255, 0.2);
}

.option-item.focused {
  border-color: rgba(56, 189, 248, 0.9);
  background: linear-gradient(
      180deg,
      rgba(255, 255, 255, 0.04),
      rgba(255, 255, 255, 0.02)
    ),
    var(--bg-tertiary);
  box-shadow: 0 0 0 2px rgba(56, 189, 248, 0.45);
  transform: translateY(-1px);
}

.option-item.selected.focused {
  border-color: var(--system-blue);
  box-shadow: 0 0 0 2px rgba(56, 189, 248, 0.45),
    0 0 0 1px rgba(0, 122, 255, 0.3);
}

.option-control {
  flex-shrink: 0;
  width: 18px;
  height: 18px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
}

.option-control-input {
  appearance: none;
  -webkit-appearance: none;
  width: 18px;
  height: 18px;
  margin: 0;
  border-radius: 999px;
  border: 1.5px solid rgba(142, 142, 147, 0.6);
  background: var(--bg-tertiary);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  position: relative;
  transition: all 0.15s cubic-bezier(0.4, 0, 0.2, 1);
}

.option-control-input[type="checkbox"] {
  border-radius: 6px;
}

.option-control-input::before {
  content: "";
  display: block;
  width: 10px;
  height: 10px;
  border-radius: inherit;
  opacity: 0;
  transform: scale(0.4);
  transition: opacity 0.18s ease, transform 0.18s ease;
}

.option-control-input[type="radio"]::before {
  background: #f9fafb;
}

.option-control-input[type="checkbox"]::before {
  content: "✓";
  width: auto;
  height: auto;
  color: #fff;
  font-size: 0.75rem;
  line-height: 1;
  font-weight: 600;
}

.option-item:hover .option-control-input:not(:checked),
.option-other:hover .option-control-input:not(:checked),
.other-trigger:hover .option-control-input:not(:checked) {
  border-color: rgba(0, 122, 255, 0.35);
}

.option-item.selected .option-control-input,
.option-other .other-trigger.active .option-control-input,
.option-control-input:checked {
  border-color: transparent;
  background: var(--system-blue);
  box-shadow: 0 0 0 1px rgba(0, 122, 255, 0.3);
  transform: scale(1.05);
}

.option-control-input:checked::before {
  opacity: 1;
  transform: scale(1);
}

.option-item.focused .option-control-input,
.option-other.focused .option-control-input {
  border-color: rgba(56, 189, 248, 0.95);
  box-shadow: 0 0 0 2px rgba(56, 189, 248, 0.4);
}

.option-number {
  width: 20px;
  text-align: center;
  font-size: 0.8rem;
  color: var(--text-secondary);
}

.option-content {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.option-label {
  font-size: 0.92rem;
  color: #e5e7eb;
}

.option-description {
  font-size: 0.78rem;
  color: var(--text-secondary);
}

.option-other {
  margin-top: 0;
  padding: 8px 10px;
  border-radius: 12px;
  border: 1px dashed rgba(148, 163, 184, 0.6);
  background: rgba(15, 23, 42, 0.9);
  transition: border-color 0.2s ease, box-shadow 0.2s ease;
}

.option-other:hover:not(.focused) {
  border-color: rgba(0, 122, 255, 0.25);
  background: linear-gradient(
      180deg,
      rgba(255, 255, 255, 0.03),
      rgba(255, 255, 255, 0.01)
    ),
    rgba(15, 23, 42, 0.9);
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.16);
}

.option-other.focused {
  border-color: rgba(56, 189, 248, 0.9);
  background: linear-gradient(
      180deg,
      rgba(255, 255, 255, 0.04),
      rgba(255, 255, 255, 0.02)
    ),
    rgba(15, 23, 42, 0.9);
  box-shadow: 0 0 0 2px rgba(56, 189, 248, 0.45);
}

.other-trigger {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  cursor: pointer;
}

.other-input {
  margin-top: 8px;
  width: 100%;
  padding: 8px 12px;
  border-radius: 10px;
  border: 0.5px solid rgba(142, 142, 147, 0.5);
  background: var(--bg-tertiary);
  color: var(--text-primary);
  font-family: inherit;
  font-size: 0.9rem;
  outline: none;
  transition: all 0.2s ease;
}

.other-input:focus {
  border-color: rgba(56, 189, 248, 0.9);
  box-shadow: 0 0 0 2px rgba(56, 189, 248, 0.45);
  background: var(--bg-secondary);
}
</style>
