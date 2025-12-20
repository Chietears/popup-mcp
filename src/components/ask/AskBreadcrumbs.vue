<script setup lang="ts">
import { useI18n } from "vue-i18n";
import type { Question } from "@/dialogs/types";

const props = defineProps<{
  questions: Question[];
  currentIndex: number;
  isQuestionAnswered: (questionText: string) => boolean;
  isSubmitStep: boolean;
}>();

const emit = defineEmits<{
  (e: "navigate", index: number): void;
}>();

const { t } = useI18n();
</script>

<template>
  <nav class="breadcrumb">
    <div class="breadcrumb-items">
      <button
        v-for="(q, idx) in props.questions"
        :key="idx"
        class="breadcrumb-item"
        :class="{
          active: idx === currentIndex,
          completed: isQuestionAnswered(q.question) && idx !== currentIndex,
        }"
        type="button"
        @click="emit('navigate', idx)"
      >
        <span class="item-icon" :class="{ active: idx === currentIndex }">
          <span v-if="isQuestionAnswered(q.question)">✓</span>
          <span v-else>○</span>
        </span>
        <span class="item-text">{{ q.header }}</span>
      </button>

      <button
        class="breadcrumb-item submit-step"
        :class="{ active: isSubmitStep }"
        type="button"
        @click="emit('navigate', props.questions.length)"
      >
        <span class="item-icon" :class="{ active: isSubmitStep }">
          <span>○</span>
        </span>
        <span class="item-text">{{ t("question.submitStepLabel") }}</span>
      </button>
    </div>
  </nav>
</template>

<style scoped>
.breadcrumb {
  display: flex;
  justify-content: flex-start;
  align-items: center;
  gap: 12px;
  margin-bottom: 0;
}

.breadcrumb-items {
  display: flex;
  gap: 6px;
  flex-wrap: wrap;
}

.breadcrumb-item {
  display: inline-flex;
  align-items: center;
  justify-content: flex-start;
  gap: 4px;
  padding: 5px 10px 5px 7px;
  border-radius: 12px;
  border: 0.5px solid rgba(255, 255, 255, 0.1);
  background: var(--glass-bg);
  backdrop-filter: blur(20px) saturate(180%);
  -webkit-backdrop-filter: blur(20px) saturate(180%);
  color: var(--text-secondary);
  font-size: 0.82rem;
  font-weight: 600;
  cursor: pointer;
  position: relative;
  overflow: visible;
  transition: all 0.2s cubic-bezier(0.4, 0, 0.2, 1);
}

.breadcrumb-item.active {
  background: var(--system-blue);
  border-color: transparent;
  color: #fff;
  box-shadow: 0 4px 12px rgba(0, 122, 255, 0.35);
}

.breadcrumb-item.completed {
  border-color: rgba(0, 122, 255, 0.4);
  color: var(--system-blue-hover);
}

.breadcrumb-item.submit-step {
  border-color: rgba(52, 199, 89, 0.4);
}

.breadcrumb-item.submit-step.active {
  background: #34c759;
  box-shadow: 0 4px 12px rgba(52, 199, 89, 0.35);
}

.item-icon {
  font-size: 0.85rem;
  width: 1em;
  text-align: center;
  flex-shrink: 0;
}

.breadcrumb-item.active .item-icon,
.breadcrumb-item.active .item-text {
  font-weight: 600;
}

.item-text {
  display: inline-block;
  white-space: nowrap;
  max-width: 140px;
  overflow: hidden;
  text-overflow: ellipsis;
}
</style>
