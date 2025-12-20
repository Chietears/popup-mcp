import type { Component } from "vue";

/**
 * 与后端交互的统一 UI hints。
 * window 对应窗口模板/label，layout 用于尺寸持久化 profile。
 */
export interface InteractionUiHints {
  window?: string;
  layout?: string;
}

/**
 * 后端发往前端的统一交互载荷。
 */
export interface InteractionPayload {
  id: string;
  kind: DialogKind;
  request: unknown;
  uiHints?: InteractionUiHints;
}

/**
 * 问卷对话框负载定义，对应后端 AskUserQuestionUiPayload。
 */
export interface QuestionOption {
  label: string;
  description: string;
}

export interface Question {
  question: string;
  header: string;
  multiSelect: boolean;
  options: QuestionOption[];
}

export interface AskUserQuestionPayload {
  questions: Question[];
  topic: string;
}

/**
 * 确认对话框负载定义，对应后端 ConfirmDialogUiPayload。
 */
export interface ConfirmDialogPayload {
  title: string;
  message: string;
  confirmLabel: string;
  cancelLabel: string;
  danger: boolean;
  defaultConfirm: boolean;
  topic: string;
}

export type DialogKind = "ask-user-question" | "confirm-action";

export type QueueKind = "question" | "confirm";

/**
 * 注册式对话框实例，component 用于动态渲染。
 */
export interface DialogInstance<TPayload = unknown> {
  kind: DialogKind;
  queueKind: QueueKind;
  component: Component;
  payload: TPayload & { id: string; layout: string };
}

export type ResolvedAskUserQuestionPayload = AskUserQuestionPayload & {
  id: string;
  layout: string;
};

export type ResolvedConfirmDialogPayload = ConfirmDialogPayload & {
  id: string;
  layout: string;
};
