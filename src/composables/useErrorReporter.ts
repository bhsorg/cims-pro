import { ref } from "vue";

export interface ErrorReportPayload {
  reportType: "crash" | "error" | "manual";
  errorMessage: string;
  stackTrace: string;
  screen: string;
  occurredAt: string;
}

const isOpen = ref(false);
const activeReport = ref<ErrorReportPayload | null>(null);

function normalizeError(err: unknown): { message: string; stack: string } {
  if (err instanceof Error) {
    return {
      message: err.message || err.name || "Unknown error",
      stack: err.stack || "",
    };
  }
  if (typeof err === "string") {
    return { message: err, stack: "" };
  }
  try {
    return { message: JSON.stringify(err), stack: "" };
  } catch {
    return { message: String(err), stack: "" };
  }
}

export function reportRuntimeError(
  err: unknown,
  screen = "unknown",
  reportType: "crash" | "error" | "manual" = "error"
) {
  const { message, stack } = normalizeError(err);
  if (!message.trim()) return;

  // Avoid popping up multiple stacked dialogs for duplicate errors while already open
  if (isOpen.value && activeReport.value?.errorMessage === message) {
    return;
  }

  activeReport.value = {
    reportType,
    errorMessage: message.slice(0, 2000),
    stackTrace: stack.slice(0, 8000),
    screen,
    occurredAt: new Date().toISOString(),
  };
  isOpen.value = true;
}

export function openPendingCrashDialog(payload: {
  errorMessage: string;
  stackTrace: string;
  occurredAt: string;
}) {
  activeReport.value = {
    reportType: "crash",
    errorMessage: payload.errorMessage,
    stackTrace: payload.stackTrace,
    screen: "previous-session-crash",
    occurredAt: payload.occurredAt,
  };
  isOpen.value = true;
}

export function openManualReportDialog(screen = "manual") {
  activeReport.value = {
    reportType: "manual",
    errorMessage: "Manual issue report submitted by user",
    stackTrace: "",
    screen,
    occurredAt: new Date().toISOString(),
  };
  isOpen.value = true;
}

export function useErrorReporter() {
  return {
    isOpen,
    activeReport,
    reportRuntimeError,
    openPendingCrashDialog,
    openManualReportDialog,
  };
}
