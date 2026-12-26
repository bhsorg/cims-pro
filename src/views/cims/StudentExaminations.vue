<script setup lang="ts">
import { ref, computed, onUnmounted, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { useAuthStore } from "../../stores/auth";
import { useSetupStore } from "../../stores/setup";

const props = withDefaults(
  defineProps<{
    modelValue: boolean;
    defaultTab?: string;
  }>(),
  {
    defaultTab: "exams",
  }
);

const emit = defineEmits<{
  (e: "update:modelValue", value: boolean): void;
}>();

const authStore = useAuthStore();
const setupStore = useSetupStore();

// Dialog state
const activeTab = ref("exams");
const loading = ref(false);
const exams = ref<any[]>([]);
const results = ref<any[]>([]);
const errorMsg = ref("");
const infoBanner = ref("");

// Active exam taking state
const isExamActive = ref(false);
const isMinimized = ref(false);
const currentExam = ref<any>(null);
const currentAttemptId = ref<number | null>(null);
const questions = ref<any[]>([]);
const currentQuestionIndex = ref(0);
const studentAnswers = ref<Record<number, number | null>>({});
const visitedQuestions = ref<Record<number, boolean>>({});
const reviewQuestions = ref<Record<number, boolean>>({});

// Timer state
const timerSecondsLeft = ref(0);
let timerInterval: ReturnType<typeof setInterval> | null = null;

// Submission & Graded state
const showSubmitConfirm = ref(false);
const submittingExam = ref(false);
const showGradeCard = ref(false);
const gradeDetails = ref<any>(null);
const gradedQuestions = ref<any[]>([]);
const showDetailedReview = ref(false);
const reviewFilter = ref<"all" | "correct" | "wrong" | "skipped">("all");

const dbPath = computed(() =>
  setupStore.dbType === "sqlite"
    ? setupStore.sqlitePath
    : `mysql://${setupStore.mysqlUser}:${setupStore.mysqlPass}@${setupStore.mysqlHost}:${setupStore.mysqlPort}/${setupStore.mysqlDb}`
);

const currentQuestion = computed(() => questions.value[currentQuestionIndex.value] || null);

const optionLetters = ["A", "B", "C", "D", "E", "F", "G", "H"];

// Summary stats for Exam Center
const pendingExamsCount = computed(() => exams.value.filter((e) => e.attempt_status !== 1).length);
const completedExamsCount = computed(() => exams.value.filter((e) => e.attempt_status === 1).length);
const passedResultsCount = computed(
  () => results.value.filter((r) => String(r.passing_status).toLowerCase() === "pass").length
);

// Palette counts
const answeredCount = computed(() =>
  Object.values(studentAnswers.value).filter((v) => v !== null && v !== undefined).length
);
const reviewCount = computed(() =>
  Object.values(reviewQuestions.value).filter((v) => v === true).length
);
const notAnsweredCount = computed(() =>
  questions.value.filter(
    (q) =>
      visitedQuestions.value[q.id] &&
      !reviewQuestions.value[q.id] &&
      (studentAnswers.value[q.id] === null || studentAnswers.value[q.id] === undefined)
  ).length
);
const notVisitedCount = computed(() =>
  questions.value.filter((q) => !visitedQuestions.value[q.id]).length
);
const progressPercent = computed(() =>
  questions.value.length > 0 ? Math.round((answeredCount.value / questions.value.length) * 100) : 0
);

// Timer display
const formattedTimer = computed(() => {
  const hrs = Math.floor(timerSecondsLeft.value / 3600);
  const mins = Math.floor((timerSecondsLeft.value % 3600) / 60);
  const secs = timerSecondsLeft.value % 60;
  if (hrs > 0) {
    return `${String(hrs).padStart(2, "0")}:${String(mins).padStart(2, "0")}:${String(secs).padStart(2, "0")}`;
  }
  return `${String(mins).padStart(2, "0")}:${String(secs).padStart(2, "0")}`;
});

const isTimerCritical = computed(() => timerSecondsLeft.value > 0 && timerSecondsLeft.value <= 180);

// Grade percentage
const gradePercentage = computed(() => {
  const total = Number(gradeDetails.value?.total_marks) || 0;
  const score = Number(gradeDetails.value?.score_obtained) || 0;
  if (total <= 0) return 0;
  return Math.max(0, Math.min(100, Math.round((score / total) * 100)));
});

const unattemptedCount = computed(() => {
  const total = Number(gradeDetails.value?.total_questions) || 0;
  const attempted = Number(gradeDetails.value?.attempted_questions) || 0;
  return Math.max(0, total - attempted);
});

const filteredGradedQuestions = computed(() => {
  return gradedQuestions.value.filter((q) => {
    if (reviewFilter.value === "correct") return q.is_correct === 1;
    if (reviewFilter.value === "wrong") return q.selected_option_id !== null && q.is_correct !== 1;
    if (reviewFilter.value === "skipped") return q.selected_option_id === null;
    return true;
  });
});

// Helpers
function formatDate(dateStr: string | null | undefined): string {
  if (!dateStr) return "N/A";
  try {
    const cleanStr = dateStr.replace(" ", "T");
    const d = new Date(cleanStr);
    if (isNaN(d.getTime())) {
      const parts = dateStr.split(" ")[0].split("-");
      if (parts.length === 3) return `${parts[2]}-${parts[1]}-${parts[0]}`;
      return dateStr;
    }
    const day = String(d.getDate()).padStart(2, "0");
    const month = String(d.getMonth() + 1).padStart(2, "0");
    return `${day}-${month}-${d.getFullYear()}`;
  } catch {
    return dateStr;
  }
}

function formatDuration(minutes: number): string {
  if (minutes >= 60) {
    const hrs = Math.floor(minutes / 60);
    const mins = minutes % 60;
    return mins > 0 ? `${hrs}h ${mins}m` : `${hrs}h`;
  }
  return `${minutes} min`;
}

function getScorePercent(score: number, total: number): number {
  if (!total || total <= 0) return 0;
  return Math.max(0, Math.min(100, Math.round((score / total) * 100)));
}

function getPaletteColor(q: any, idx: number): string {
  if (currentQuestionIndex.value === idx) return "primary";
  if (reviewQuestions.value[q.id]) return "warning";
  if (studentAnswers.value[q.id] !== null && studentAnswers.value[q.id] !== undefined) return "success";
  if (visitedQuestions.value[q.id]) return "error";
  return "surface-variant";
}

// Data loading
async function loadExamsData() {
  if (!authStore.user?.id) return;
  loading.value = true;
  errorMsg.value = "";
  try {
    const data: any = await invoke("get_student_exams", {
      dbType: setupStore.dbType,
      dbPath: dbPath.value,
      studentId: authStore.user.id,
    });
    exams.value = Array.isArray(data) ? data : [];
  } catch (err) {
    console.error("Failed to load student exams:", err);
    errorMsg.value = String(err);
  } finally {
    loading.value = false;
  }
}

async function loadResultsData() {
  if (!authStore.user?.id) return;
  loading.value = true;
  errorMsg.value = "";
  try {
    const data: any = await invoke("get_student_exam_attempts", {
      dbType: setupStore.dbType,
      dbPath: dbPath.value,
      studentId: authStore.user.id,
    });
    results.value = Array.isArray(data) ? data : [];
  } catch (err) {
    console.error("Failed to load student exam results:", err);
    errorMsg.value = String(err);
  } finally {
    loading.value = false;
  }
}

async function refreshAll() {
  infoBanner.value = "";
  await Promise.all([loadExamsData(), loadResultsData()]);
}

// Start / Resume exam
async function startExam(exam: any) {
  if (!authStore.user?.id) return;
  loading.value = true;
  errorMsg.value = "";
  infoBanner.value = "";
  try {
    const qList: any = await invoke("get_exam_questions_for_student", {
      dbType: setupStore.dbType,
      dbPath: dbPath.value,
      examId: exam.id,
    });

    if (!qList || qList.length === 0) {
      errorMsg.value = "This examination does not have any questions yet. Please contact your instructor.";
      return;
    }

    const attemptId: any = await invoke("start_exam_attempt", {
      dbType: setupStore.dbType,
      dbPath: dbPath.value,
      studentId: authStore.user.id,
      examId: exam.id,
    });

    currentExam.value = exam;
    currentAttemptId.value = attemptId;
    questions.value = qList;
    currentQuestionIndex.value = 0;

    studentAnswers.value = {};
    visitedQuestions.value = {};
    reviewQuestions.value = {};
    for (const q of qList) {
      studentAnswers.value[q.id] = null;
      visitedQuestions.value[q.id] = false;
      reviewQuestions.value[q.id] = false;
    }
    visitedQuestions.value[qList[0].id] = true;

    timerSecondsLeft.value = (Number(exam.duration_minutes) || 30) * 60;
    isExamActive.value = true;
    isMinimized.value = false;
    emit("update:modelValue", false);
    startTimer();
  } catch (err) {
    console.error("Failed to start exam:", err);
    errorMsg.value = `Error starting exam: ${err}`;
  } finally {
    loading.value = false;
  }
}

function startTimer() {
  if (timerInterval) clearInterval(timerInterval);
  timerInterval = setInterval(() => {
    if (timerSecondsLeft.value > 0) {
      timerSecondsLeft.value--;
      if (timerSecondsLeft.value === 0) {
        if (timerInterval) clearInterval(timerInterval);
        submitExam(true);
      }
    }
  }, 1000);
}

async function submitExam(isAuto = false) {
  if (timerInterval) clearInterval(timerInterval);
  showSubmitConfirm.value = false;
  submittingExam.value = true;
  errorMsg.value = "";
  try {
    const responsesPayload = Object.keys(studentAnswers.value).map((qIdStr) => {
      const qId = Number(qIdStr);
      return {
        question_id: qId,
        selected_option_id: studentAnswers.value[qId],
      };
    });

    const result: any = await invoke("submit_exam_attempt", {
      dbType: setupStore.dbType,
      dbPath: dbPath.value,
      attemptId: currentAttemptId.value,
      responses: responsesPayload,
    });

    gradeDetails.value = result;

    const reviewData: any = await invoke("get_graded_exam_results", {
      dbType: setupStore.dbType,
      dbPath: dbPath.value,
      attemptId: currentAttemptId.value,
    });
    gradedQuestions.value = Array.isArray(reviewData) ? reviewData : [];
    reviewFilter.value = "all";
    showDetailedReview.value = false;
    showGradeCard.value = true;
    if (isAuto) {
      infoBanner.value = "Time is up! Your examination was submitted automatically.";
    }
  } catch (err) {
    console.error("Failed to submit exam:", err);
    errorMsg.value = `Error submitting exam: ${err}`;
  } finally {
    submittingExam.value = false;
  }
}

async function reviewExamAttempt(attempt: any) {
  loading.value = true;
  errorMsg.value = "";
  infoBanner.value = "";
  try {
    const reviewData: any = await invoke("get_graded_exam_results", {
      dbType: setupStore.dbType,
      dbPath: dbPath.value,
      attemptId: attempt.id,
    });
    gradedQuestions.value = Array.isArray(reviewData) ? reviewData : [];
    gradeDetails.value = {
      exam_title: attempt.exam_title,
      total_questions: attempt.total_questions,
      attempted_questions: attempt.attempted_questions,
      correct_answers: attempt.correct_answers,
      wrong_answers: attempt.wrong_answers,
      score_obtained: attempt.score_obtained,
      total_marks: attempt.total_marks,
      passing_marks: attempt.passing_marks,
      passing_status: attempt.passing_status,
    };
    reviewFilter.value = "all";
    showDetailedReview.value = false;
    showGradeCard.value = true;
    emit("update:modelValue", false);
  } catch (err) {
    console.error("Failed to fetch graded review results:", err);
    errorMsg.value = `Error loading results: ${err}`;
  } finally {
    loading.value = false;
  }
}

async function exitExamMode() {
  if (timerInterval) clearInterval(timerInterval);
  showGradeCard.value = false;
  showDetailedReview.value = false;
  isExamActive.value = false;
  isMinimized.value = false;
  currentExam.value = null;
  currentAttemptId.value = null;
  questions.value = [];
  gradeDetails.value = null;
  gradedQuestions.value = [];
  infoBanner.value = "";

  emit("update:modelValue", true);
  await refreshAll();
}

function goToQuestion(idx: number) {
  if (idx < 0 || idx >= questions.value.length) return;
  currentQuestionIndex.value = idx;
  visitedQuestions.value[questions.value[idx].id] = true;
}

function selectOption(optionId: any) {
  if (!currentQuestion.value) return;
  studentAnswers.value[currentQuestion.value.id] = optionId;
}

function nextQuestion() {
  if (!currentQuestion.value) return;
  visitedQuestions.value[currentQuestion.value.id] = true;
  if (currentQuestionIndex.value < questions.value.length - 1) {
    goToQuestion(currentQuestionIndex.value + 1);
  }
}

function prevQuestion() {
  if (currentQuestionIndex.value > 0) {
    goToQuestion(currentQuestionIndex.value - 1);
  }
}

function markForReview() {
  if (!currentQuestion.value) return;
  reviewQuestions.value[currentQuestion.value.id] = !reviewQuestions.value[currentQuestion.value.id];
}

function clearResponse() {
  if (!currentQuestion.value) return;
  studentAnswers.value[currentQuestion.value.id] = null;
}

watch(
  () => props.modelValue,
  (newVal) => {
    if (newVal) {
      activeTab.value = props.defaultTab;
      refreshAll();
    }
  }
);

onUnmounted(() => {
  if (timerInterval) clearInterval(timerInterval);
});
</script>

<template>
  <div>
    <!-- Main Examination Center Dialog -->
    <v-dialog
      :model-value="props.modelValue"
      @update:model-value="emit('update:modelValue', $event)"
      max-width="920px"
      persistent
      transition="none"
    >
      <v-card class="rounded-0 exam-border" color="surface">
        <!-- Header -->
        <v-card-title class="bg-primary text-white d-flex align-center justify-space-between px-4 py-3">
          <div class="d-flex align-center">
            <v-icon icon="mdi-school-outline" class="mr-2" size="22" />
            <div>
              <div class="text-subtitle-1 font-weight-bold" style="line-height: 1.2;">Student Examination Center</div>
              <div class="text-caption" style="opacity: 0.85;">View assigned exams, attempt tests &amp; review results</div>
            </div>
          </div>
          <v-btn
            icon="mdi-close"
            variant="text"
            color="white"
            density="comfortable"
            @click="emit('update:modelValue', false)"
          />
        </v-card-title>

        <!-- Summary Strip -->
        <div class="exam-summary-strip px-4 py-3 exam-border-b">
          <v-row dense>
            <v-col cols="6" sm="3">
              <div class="stat-pill exam-border pa-2 text-center">
                <div class="text-caption text-medium-emphasis">Total Exams</div>
                <div class="text-subtitle-1 font-weight-bold">{{ exams.length }}</div>
              </div>
            </v-col>
            <v-col cols="6" sm="3">
              <div class="stat-pill exam-border pa-2 text-center">
                <div class="text-caption text-medium-emphasis">Pending</div>
                <div class="text-subtitle-1 font-weight-bold text-warning">{{ pendingExamsCount }}</div>
              </div>
            </v-col>
            <v-col cols="6" sm="3">
              <div class="stat-pill exam-border pa-2 text-center">
                <div class="text-caption text-medium-emphasis">Completed</div>
                <div class="text-subtitle-1 font-weight-bold text-primary">{{ completedExamsCount }}</div>
              </div>
            </v-col>
            <v-col cols="6" sm="3">
              <div class="stat-pill exam-border pa-2 text-center">
                <div class="text-caption text-medium-emphasis">Passed</div>
                <div class="text-subtitle-1 font-weight-bold text-success">{{ passedResultsCount }}</div>
              </div>
            </v-col>
          </v-row>
        </div>

        <v-tabs v-model="activeTab" color="primary" class="exam-border-b" density="comfortable">
          <v-tab value="exams" prepend-icon="mdi-file-document-edit-outline">
            Active Exams ({{ exams.length }})
          </v-tab>
          <v-tab value="results" prepend-icon="mdi-trophy-outline">
            My Results ({{ results.length }})
          </v-tab>
        </v-tabs>

        <v-card-text class="pa-4" style="min-height: 320px; max-height: 55vh; overflow-y: auto;">
          <v-alert
            v-if="errorMsg"
            type="error"
            variant="tonal"
            density="compact"
            closable
            class="mb-3 rounded-0"
            @click:close="errorMsg = ''"
          >
            {{ errorMsg }}
          </v-alert>

          <div v-if="loading" class="d-flex align-center justify-center flex-column py-12">
            <v-progress-circular indeterminate color="primary" size="32" width="3" class="mb-2" />
            <span class="text-caption text-medium-emphasis">Loading examinations...</span>
          </div>

          <v-window v-else v-model="activeTab" :touch="false">
            <!-- Tab 1: Active Exams -->
            <v-window-item value="exams">
              <div v-if="exams.length === 0" class="d-flex align-center justify-center flex-column py-10 text-center">
                <v-icon icon="mdi-file-document-outline" size="44" color="grey" class="mb-2" />
                <div class="text-subtitle-2 font-weight-bold">No Scheduled Exams</div>
                <div class="text-caption text-medium-emphasis">You do not have any active examinations assigned right now.</div>
              </div>

              <v-table v-else hover density="comfortable" class="exam-border">
                <thead>
                  <tr>
                    <th class="text-left font-weight-bold">Exam Title</th>
                    <th class="text-center font-weight-bold">Marks</th>
                    <th class="text-center font-weight-bold">Pass</th>
                    <th class="text-center font-weight-bold">Duration</th>
                    <th class="text-center font-weight-bold">Status</th>
                    <th class="text-right font-weight-bold">Action</th>
                  </tr>
                </thead>
                <tbody>
                  <tr v-for="exam in exams" :key="exam.id">
                    <td class="font-weight-medium py-2">
                      <div>{{ exam.exam_title }}</div>
                      <div v-if="exam.course_name" class="text-caption text-medium-emphasis">{{ exam.course_name }}</div>
                    </td>
                    <td class="text-center">{{ exam.total_marks }}</td>
                    <td class="text-center">{{ exam.passing_marks }}</td>
                    <td class="text-center">
                      <v-icon icon="mdi-clock-outline" size="14" class="mr-1" />{{ formatDuration(exam.duration_minutes) }}
                    </td>
                    <td class="text-center">
                      <v-chip v-if="exam.attempt_status === 1" color="success" size="x-small" label variant="flat">
                        Completed
                      </v-chip>
                      <v-chip v-else-if="exam.attempt_status === 0" color="warning" size="x-small" label variant="flat">
                        In Progress
                      </v-chip>
                      <v-chip v-else color="grey" size="x-small" label variant="tonal">
                        Not Attempted
                      </v-chip>
                    </td>
                    <td class="text-right">
                      <v-btn
                        v-if="exam.attempt_status === 1"
                        color="primary"
                        variant="outlined"
                        size="x-small"
                        class="rounded-0"
                        prepend-icon="mdi-eye-outline"
                        @click="reviewExamAttempt(exam)"
                      >
                        Result
                      </v-btn>
                      <v-btn
                        v-else-if="exam.attempt_status === 0"
                        color="warning"
                        variant="flat"
                        size="x-small"
                        class="rounded-0"
                        prepend-icon="mdi-play-outline"
                        @click="startExam(exam)"
                      >
                        Resume
                      </v-btn>
                      <v-btn
                        v-else
                        color="success"
                        variant="flat"
                        size="x-small"
                        class="rounded-0"
                        prepend-icon="mdi-pencil-outline"
                        @click="startExam(exam)"
                      >
                        Start Exam
                      </v-btn>
                    </td>
                  </tr>
                </tbody>
              </v-table>
            </v-window-item>

            <!-- Tab 2: My Results -->
            <v-window-item value="results">
              <div v-if="results.length === 0" class="d-flex align-center justify-center flex-column py-10 text-center">
                <v-icon icon="mdi-trophy-outline" size="44" color="grey" class="mb-2" />
                <div class="text-subtitle-2 font-weight-bold">No Results Yet</div>
                <div class="text-caption text-medium-emphasis">Complete an exam to view your scorecard and answer review here.</div>
              </div>

              <v-table v-else hover density="comfortable" class="exam-border">
                <thead>
                  <tr>
                    <th class="text-left font-weight-bold">Exam Title</th>
                    <th class="text-center font-weight-bold">Date</th>
                    <th class="text-center font-weight-bold">Score</th>
                    <th class="text-center font-weight-bold">%</th>
                    <th class="text-center font-weight-bold">Status</th>
                    <th class="text-right font-weight-bold">Action</th>
                  </tr>
                </thead>
                <tbody>
                  <tr v-for="res in results" :key="res.id">
                    <td class="font-weight-medium py-2">{{ res.exam_title }}</td>
                    <td class="text-center">{{ formatDate(res.start_time) }}</td>
                    <td class="text-center font-weight-bold">{{ res.score_obtained }} / {{ res.total_marks }}</td>
                    <td class="text-center">{{ getScorePercent(res.score_obtained, res.total_marks) }}%</td>
                    <td class="text-center">
                      <v-chip
                        :color="res.passing_status === 'pass' ? 'success' : 'error'"
                        size="x-small"
                        label
                        variant="flat"
                        class="text-uppercase"
                      >
                        {{ res.passing_status }}
                      </v-chip>
                    </td>
                    <td class="text-right">
                      <v-btn
                        color="primary"
                        variant="outlined"
                        size="x-small"
                        class="rounded-0"
                        prepend-icon="mdi-magnify"
                        @click="reviewExamAttempt(res)"
                      >
                        Review
                      </v-btn>
                    </td>
                  </tr>
                </tbody>
              </v-table>
            </v-window-item>
          </v-window>
        </v-card-text>

        <v-card-actions class="px-4 py-3 d-flex justify-space-between exam-border-t">
          <v-btn
            variant="outlined"
            color="primary"
            size="small"
            class="rounded-0"
            prepend-icon="mdi-refresh"
            :disabled="loading"
            @click="refreshAll"
          >
            Refresh
          </v-btn>
          <v-btn
            color="grey-darken-1"
            variant="flat"
            size="small"
            class="rounded-0"
            prepend-icon="mdi-close"
            @click="emit('update:modelValue', false)"
          >
            Close
          </v-btn>
        </v-card-actions>
      </v-card>
    </v-dialog>

    <!-- Minimized Exam Bar -->
    <div v-if="isExamActive && isMinimized" class="exam-minimized-bar">
      <v-btn
        color="success"
        variant="flat"
        size="small"
        class="rounded-0"
        prepend-icon="mdi-file-document-edit-outline"
        @click="isMinimized = false"
      >
        {{ currentExam?.exam_title }} ({{ formattedTimer }}) — Resume
      </v-btn>
    </div>

    <!-- Full-Screen Flat Exam Portal -->
    <div
      v-else-if="isExamActive && !isMinimized"
      class="exam-fullscreen-portal bg-surface"
    >
      <!-- Top Header -->
      <header class="exam-header px-5 bg-surface exam-border-b d-flex align-center justify-space-between">
        <div class="d-flex align-center" style="min-width: 0;">
          <v-icon icon="mdi-file-document-edit-outline" color="primary" class="mr-3" size="24" />
          <div style="min-width: 0;">
            <div class="text-subtitle-1 font-weight-bold text-truncate">{{ currentExam?.exam_title }}</div>
            <div class="text-caption text-medium-emphasis">
              Answered {{ answeredCount }} / {{ questions.length }} ({{ progressPercent }}%)
            </div>
          </div>
        </div>

        <div class="d-flex align-center ga-2">
          <!-- Flat Timer Box -->
          <div
            class="timer-box d-flex align-center px-3 py-1 exam-border"
            :class="isTimerCritical ? 'border-error text-error' : ''"
          >
            <v-icon :icon="isTimerCritical ? 'mdi-timer-alert-outline' : 'mdi-clock-outline'" class="mr-2" size="18" />
            <span class="text-subtitle-1 font-weight-bold font-mono">{{ formattedTimer }}</span>
          </div>

          <v-btn
            size="small"
            variant="outlined"
            color="grey-darken-1"
            class="rounded-0"
            icon="mdi-window-minimize"
            title="Minimize Exam"
            @click="isMinimized = true"
          />

          <v-btn
            color="success"
            variant="flat"
            size="small"
            prepend-icon="mdi-check-circle-outline"
            class="rounded-0 font-weight-bold"
            @click="showSubmitConfirm = true"
          >
            Submit Exam
          </v-btn>
        </div>
      </header>

      <!-- Flat Progress Line -->
      <v-progress-linear
        :model-value="progressPercent"
        color="primary"
        height="4"
      />

      <!-- Split Body -->
      <main class="exam-main-container d-flex">
        <!-- Left: Question Pane -->
        <section class="exam-question-pane pa-5 d-flex flex-column flex-grow-1">
          <v-alert
            v-if="errorMsg"
            type="error"
            variant="tonal"
            density="compact"
            closable
            class="mb-3 rounded-0"
            @click:close="errorMsg = ''"
          >
            {{ errorMsg }}
          </v-alert>

          <div v-if="currentQuestion" class="flex-grow-1">
            <!-- Meta Bar -->
            <div class="d-flex align-center justify-space-between pb-3 exam-border-b mb-4 flex-wrap ga-2">
              <div class="d-flex align-center ga-2">
                <v-chip color="primary" size="small" label variant="flat" class="font-weight-bold">
                  Q {{ currentQuestionIndex + 1 }} / {{ questions.length }}
                </v-chip>
                <v-chip
                  v-if="reviewQuestions[currentQuestion.id]"
                  color="warning"
                  size="small"
                  label
                  variant="flat"
                  prepend-icon="mdi-bookmark"
                >
                  Marked for Review
                </v-chip>
              </div>
              <div class="d-flex align-center ga-2">
                <v-chip color="success" label size="small" variant="tonal">
                  +{{ currentQuestion.marks_override || currentQuestion.default_marks }} Marks
                </v-chip>
                <v-chip
                  v-if="currentQuestion.negative_marks > 0"
                  color="error"
                  label
                  size="small"
                  variant="tonal"
                >
                  -{{ currentQuestion.negative_marks }} Negative
                </v-chip>
              </div>
            </div>

            <!-- Question Text -->
            <div class="question-text-content mb-5">
              <div class="text-h6 font-weight-bold mb-2" style="line-height: 1.45;">
                {{ currentQuestion.question_text }}
              </div>
              <div
                v-if="currentQuestion.question_text_secondary"
                class="text-body-1 text-medium-emphasis pt-2 mt-2 exam-border-t-dashed"
                style="line-height: 1.45;"
              >
                {{ currentQuestion.question_text_secondary }}
              </div>
            </div>

            <!-- Attachment -->
            <div v-if="currentQuestion.attachment_url" class="mb-5">
              <v-img
                :src="currentQuestion.attachment_url"
                max-height="240"
                contain
                class="exam-border"
              />
            </div>

            <!-- Options -->
            <v-radio-group
              :model-value="studentAnswers[currentQuestion.id]"
              @update:model-value="selectOption($event)"
              hide-details
              class="mt-0"
            >
              <div
                v-for="(opt, oIdx) in currentQuestion.options"
                :key="opt.id"
                class="option-card d-flex align-center px-3 py-3 mb-2 exam-border"
                :class="{ 'option-selected': studentAnswers[currentQuestion.id] === opt.id }"
                @click="selectOption(opt.id)"
              >
                <div
                  class="option-badge mr-3 font-weight-bold"
                  :class="studentAnswers[currentQuestion.id] === opt.id ? 'bg-primary text-white' : 'bg-surface-variant'"
                >
                  {{ optionLetters[oIdx] || oIdx + 1 }}
                </div>
                <v-radio :value="opt.id" color="primary" class="mr-1" hide-details density="compact" />
                <div class="flex-grow-1">
                  <div class="text-body-1 font-weight-medium">{{ opt.option_text }}</div>
                  <div
                    v-if="opt.option_text_secondary"
                    class="text-body-2 text-medium-emphasis pt-1 mt-1 exam-border-t-dashed"
                  >
                    {{ opt.option_text_secondary }}
                  </div>
                </div>
              </div>
            </v-radio-group>
          </div>

          <!-- Footer Controls -->
          <footer class="exam-question-footer exam-border-t pt-4 mt-4 d-flex align-center justify-space-between flex-wrap ga-2">
            <div class="d-flex ga-2 flex-wrap">
              <v-btn
                variant="outlined"
                color="grey-darken-1"
                size="small"
                class="rounded-0"
                prepend-icon="mdi-arrow-left"
                :disabled="currentQuestionIndex === 0"
                @click="prevQuestion"
              >
                Previous
              </v-btn>
              <v-btn
                :variant="currentQuestion && reviewQuestions[currentQuestion.id] ? 'flat' : 'outlined'"
                color="warning"
                size="small"
                class="rounded-0"
                prepend-icon="mdi-bookmark-outline"
                @click="markForReview"
              >
                {{ currentQuestion && reviewQuestions[currentQuestion.id] ? "Unmark Review" : "Mark Review" }}
              </v-btn>
              <v-btn
                variant="outlined"
                color="error"
                size="small"
                class="rounded-0"
                prepend-icon="mdi-close-circle-outline"
                :disabled="!currentQuestion || studentAnswers[currentQuestion.id] === null"
                @click="clearResponse"
              >
                Clear
              </v-btn>
            </div>

            <v-btn
              color="primary"
              variant="flat"
              size="small"
              class="rounded-0 font-weight-bold"
              :append-icon="currentQuestionIndex === questions.length - 1 ? 'mdi-content-save-outline' : 'mdi-arrow-right'"
              @click="nextQuestion"
            >
              {{ currentQuestionIndex === questions.length - 1 ? "Save" : "Save & Next" }}
            </v-btn>
          </footer>
        </section>

        <!-- Right: Question Palette Sidebar -->
        <aside class="exam-sidebar-pane pa-4 exam-border-l d-flex flex-column">
          <!-- Student Info -->
          <div class="d-flex align-center pb-3 exam-border-b mb-3">
            <v-avatar size="40" color="primary" class="mr-3">
              <v-icon icon="mdi-account" color="white" size="22" />
            </v-avatar>
            <div style="min-width: 0;">
              <div class="text-body-2 font-weight-bold text-truncate">
                {{ authStore.user?.first_name }} {{ authStore.user?.last_name }}
              </div>
              <div class="text-caption text-medium-emphasis">
                Roll: {{ authStore.user?.student_code || "N/A" }}
              </div>
            </div>
          </div>

          <!-- Palette Grid -->
          <div class="flex-grow-1 overflow-y-auto mb-3">
            <div class="text-caption font-weight-bold text-uppercase text-medium-emphasis mb-2">
              Question Palette
            </div>
            <div class="question-grid">
              <v-btn
                v-for="(q, idx) in questions"
                :key="q.id"
                :variant="currentQuestionIndex === idx ? 'flat' : getPaletteColor(q, idx) === 'surface-variant' ? 'outlined' : 'flat'"
                size="small"
                height="36"
                class="grid-btn font-weight-bold rounded-0"
                :color="getPaletteColor(q, idx)"
                @click="goToQuestion(idx)"
              >
                {{ idx + 1 }}
              </v-btn>
            </div>
          </div>

          <!-- Legend with Live Counts -->
          <div class="exam-border-t pt-3">
            <div class="text-caption font-weight-bold text-uppercase text-medium-emphasis mb-2">
              Legend
            </div>
            <div class="legend-grid text-caption">
              <div class="d-flex align-center">
                <span class="legend-color-box bg-success mr-2" />
                <span>Answered ({{ answeredCount }})</span>
              </div>
              <div class="d-flex align-center">
                <span class="legend-color-box bg-error mr-2" />
                <span>Not Answered ({{ notAnsweredCount }})</span>
              </div>
              <div class="d-flex align-center">
                <span class="legend-color-box bg-warning mr-2" />
                <span>Review ({{ reviewCount }})</span>
              </div>
              <div class="d-flex align-center">
                <span class="legend-color-box bg-surface-variant exam-border mr-2" />
                <span>Not Visited ({{ notVisitedCount }})</span>
              </div>
            </div>
          </div>
        </aside>
      </main>
    </div>

    <!-- Submit Confirmation Modal -->
    <v-dialog v-model="showSubmitConfirm" max-width="440px" persistent transition="none">
      <v-card class="rounded-0 exam-border">
        <v-card-title class="bg-warning text-white px-4 py-3 d-flex align-center">
          <v-icon icon="mdi-alert-circle-outline" class="mr-2" size="20" />
          <span class="text-subtitle-1 font-weight-bold">Submit Examination?</span>
        </v-card-title>

        <v-card-text class="pa-4">
          <div class="text-body-2 mb-3">Are you sure you want to finish and submit your examination?</div>
          <v-table density="compact" class="exam-border mb-3">
            <tbody>
              <tr>
                <td>Total Questions</td>
                <td class="font-weight-bold text-right">{{ questions.length }}</td>
              </tr>
              <tr>
                <td>Answered</td>
                <td class="font-weight-bold text-success text-right">{{ answeredCount }}</td>
              </tr>
              <tr>
                <td>Unanswered</td>
                <td class="font-weight-bold text-error text-right">{{ questions.length - answeredCount }}</td>
              </tr>
              <tr>
                <td>Marked for Review</td>
                <td class="font-weight-bold text-warning text-right">{{ reviewCount }}</td>
              </tr>
            </tbody>
          </v-table>
          <v-alert type="warning" variant="tonal" density="compact" class="rounded-0 text-caption">
            You cannot edit your answers after submitting.
          </v-alert>
        </v-card-text>

        <v-card-actions class="px-4 py-3 d-flex justify-space-between exam-border-t">
          <v-btn
            color="grey-darken-1"
            variant="outlined"
            size="small"
            class="rounded-0"
            prepend-icon="mdi-close"
            :disabled="submittingExam"
            @click="showSubmitConfirm = false"
          >
            Cancel
          </v-btn>
          <v-btn
            color="success"
            variant="flat"
            size="small"
            class="rounded-0 font-weight-bold"
            prepend-icon="mdi-check"
            :loading="submittingExam"
            @click="submitExam(false)"
          >
            Confirm Submit
          </v-btn>
        </v-card-actions>
      </v-card>
    </v-dialog>

    <!-- Result Summary / Review Modal -->
    <v-dialog v-model="showGradeCard" max-width="840px" persistent transition="none">
      <v-card class="rounded-0 exam-border">
        <v-card-title
          class="text-white px-4 py-3 d-flex align-center justify-space-between"
          :class="gradeDetails?.passing_status === 'pass' ? 'bg-success' : 'bg-error'"
        >
          <div class="d-flex align-center">
            <v-icon
              :icon="gradeDetails?.passing_status === 'pass' ? 'mdi-trophy-outline' : 'mdi-alert-circle-outline'"
              class="mr-2"
              size="22"
            />
            <div>
              <div class="text-subtitle-1 font-weight-bold" style="line-height: 1.2;">
                Examination Result — {{ gradeDetails?.passing_status === 'pass' ? 'PASSED' : 'FAILED' }}
              </div>
              <div class="text-caption" style="opacity: 0.9;">{{ gradeDetails?.exam_title }}</div>
            </div>
          </div>
          <div class="text-h6 font-weight-bold">{{ gradePercentage }}%</div>
        </v-card-title>

        <v-card-text class="pa-5" style="max-height: 65vh; overflow-y: auto;">
          <v-alert
            v-if="infoBanner"
            type="info"
            variant="tonal"
            density="compact"
            class="mb-4 rounded-0"
          >
            {{ infoBanner }}
          </v-alert>

          <!-- Score Header -->
          <div class="text-center pb-4 mb-4 exam-border-b">
            <div class="text-h3 font-weight-bold">
              {{ gradeDetails?.score_obtained }}
              <span class="text-h6 text-medium-emphasis font-weight-regular"> / {{ gradeDetails?.total_marks }} Marks</span>
            </div>
            <div class="text-caption text-medium-emphasis mt-1">
              Passing Marks: {{ gradeDetails?.passing_marks }} Marks • Percentage: {{ gradePercentage }}%
            </div>
          </div>

          <!-- Stats Row -->
          <v-row dense class="mb-4">
            <v-col cols="6" sm="3">
              <div class="exam-border pa-3 text-center">
                <div class="text-caption text-medium-emphasis">Total</div>
                <div class="text-h6 font-weight-bold">{{ gradeDetails?.total_questions }}</div>
              </div>
            </v-col>
            <v-col cols="6" sm="3">
              <div class="exam-border pa-3 text-center border-success">
                <div class="text-caption text-success">Correct</div>
                <div class="text-h6 font-weight-bold text-success">{{ gradeDetails?.correct_answers }}</div>
              </div>
            </v-col>
            <v-col cols="6" sm="3">
              <div class="exam-border pa-3 text-center border-error">
                <div class="text-caption text-error">Wrong</div>
                <div class="text-h6 font-weight-bold text-error">{{ gradeDetails?.wrong_answers }}</div>
              </div>
            </v-col>
            <v-col cols="6" sm="3">
              <div class="exam-border pa-3 text-center">
                <div class="text-caption text-medium-emphasis">Skipped</div>
                <div class="text-h6 font-weight-bold">{{ unattemptedCount }}</div>
              </div>
            </v-col>
          </v-row>

          <!-- Detailed Answer Review -->
          <div v-if="showDetailedReview" class="pt-3 exam-border-t">
            <div class="d-flex align-center justify-space-between mb-3 flex-wrap ga-2">
              <div class="text-subtitle-2 font-weight-bold d-flex align-center">
                <v-icon icon="mdi-format-list-bulleted" class="mr-2" size="18" />
                Answer Key Review
              </div>
              <div class="d-flex ga-1 flex-wrap">
                <v-btn
                  size="x-small"
                  class="rounded-0"
                  :variant="reviewFilter === 'all' ? 'flat' : 'outlined'"
                  color="primary"
                  @click="reviewFilter = 'all'"
                >
                  All ({{ gradedQuestions.length }})
                </v-btn>
                <v-btn
                  size="x-small"
                  class="rounded-0"
                  :variant="reviewFilter === 'correct' ? 'flat' : 'outlined'"
                  color="success"
                  @click="reviewFilter = 'correct'"
                >
                  Correct
                </v-btn>
                <v-btn
                  size="x-small"
                  class="rounded-0"
                  :variant="reviewFilter === 'wrong' ? 'flat' : 'outlined'"
                  color="error"
                  @click="reviewFilter = 'wrong'"
                >
                  Wrong
                </v-btn>
                <v-btn
                  size="x-small"
                  class="rounded-0"
                  :variant="reviewFilter === 'skipped' ? 'flat' : 'outlined'"
                  color="grey-darken-1"
                  @click="reviewFilter = 'skipped'"
                >
                  Skipped
                </v-btn>
              </div>
            </div>

            <div v-if="filteredGradedQuestions.length === 0" class="text-center text-caption text-medium-emphasis py-6">
              No questions match this filter.
            </div>

            <div
              v-for="(q, index) in filteredGradedQuestions"
              :key="q.question_id"
              class="mb-4 pb-4 exam-border-b"
            >
              <div class="d-flex align-center justify-space-between mb-2">
                <span class="font-weight-bold text-body-2">Question {{ index + 1 }}</span>
                <v-chip
                  v-if="q.is_correct === 1"
                  color="success"
                  size="x-small"
                  label
                  variant="flat"
                  prepend-icon="mdi-check-circle"
                >
                  Correct (+{{ q.marks_obtained }})
                </v-chip>
                <v-chip
                  v-else-if="q.selected_option_id === null"
                  color="grey-darken-1"
                  size="x-small"
                  label
                  variant="tonal"
                  prepend-icon="mdi-minus-circle"
                >
                  Skipped (0)
                </v-chip>
                <v-chip
                  v-else
                  color="error"
                  size="x-small"
                  label
                  variant="flat"
                  prepend-icon="mdi-close-circle"
                >
                  Wrong ({{ q.marks_obtained }})
                </v-chip>
              </div>

              <div class="text-body-2 font-weight-bold mb-1">{{ q.question_text }}</div>
              <div v-if="q.question_text_secondary" class="text-caption text-medium-emphasis mb-2">
                {{ q.question_text_secondary }}
              </div>

              <div v-for="(opt, oIdx) in q.options" :key="opt.id" class="mb-1">
                <div
                  class="d-flex align-center px-3 py-2 exam-border text-caption"
                  :class="{
                    'review-correct border-success': opt.is_correct === 1,
                    'review-wrong border-error': q.selected_option_id === opt.id && opt.is_correct !== 1,
                  }"
                >
                  <strong class="mr-2">{{ optionLetters[oIdx] || oIdx + 1 }}.</strong>
                  <div class="flex-grow-1">
                    <div>{{ opt.option_text }}</div>
                    <div v-if="opt.option_text_secondary" class="text-medium-emphasis">{{ opt.option_text_secondary }}</div>
                  </div>
                  <span v-if="opt.is_correct === 1" class="text-success font-weight-bold ml-2">CORRECT</span>
                  <span v-else-if="q.selected_option_id === opt.id" class="text-error font-weight-bold ml-2">YOURS</span>
                </div>
              </div>

              <v-alert
                v-if="q.explanation"
                type="info"
                variant="tonal"
                density="compact"
                class="mt-2 rounded-0 text-caption"
              >
                <strong>Explanation:</strong> {{ q.explanation }}
              </v-alert>
            </div>
          </div>
        </v-card-text>

        <v-card-actions class="px-4 py-3 d-flex justify-space-between exam-border-t">
          <v-btn
            color="primary"
            variant="outlined"
            size="small"
            class="rounded-0"
            :prepend-icon="showDetailedReview ? 'mdi-chevron-up' : 'mdi-format-list-bulleted'"
            @click="showDetailedReview = !showDetailedReview"
          >
            {{ showDetailedReview ? "Hide Answer Review" : "Review Answers" }}
          </v-btn>

          <v-btn
            color="error"
            variant="flat"
            size="small"
            class="rounded-0 font-weight-bold"
            prepend-icon="mdi-logout"
            @click="exitExamMode"
          >
            Exit Exam Center
          </v-btn>
        </v-card-actions>
      </v-card>
    </v-dialog>
  </div>
</template>

<style scoped>
.exam-fullscreen-portal {
  position: fixed;
  top: 0;
  left: 0;
  width: 100vw;
  height: 100vh;
  z-index: 99999;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.exam-header {
  height: 60px;
  flex-shrink: 0;
}

.exam-main-container {
  height: calc(100vh - 64px);
  width: 100%;
  overflow: hidden;
}

.exam-question-pane {
  height: 100%;
  overflow-y: auto;
  min-width: 0;
}

.exam-sidebar-pane {
  width: 280px;
  flex-shrink: 0;
  height: 100%;
  box-sizing: border-box;
  background-color: rgba(var(--v-theme-on-surface), 0.02);
}

.exam-summary-strip {
  background-color: rgba(var(--v-theme-on-surface), 0.02);
}

.exam-border {
  border: 1px solid rgba(var(--v-border-color), var(--v-border-opacity));
}

.exam-border-b {
  border-bottom: 1px solid rgba(var(--v-border-color), var(--v-border-opacity));
}

.exam-border-t {
  border-top: 1px solid rgba(var(--v-border-color), var(--v-border-opacity));
}

.exam-border-l {
  border-left: 1px solid rgba(var(--v-border-color), var(--v-border-opacity));
}

.exam-border-t-dashed {
  border-top: 1px dashed rgba(var(--v-border-color), var(--v-border-opacity));
}

.question-text-content {
  user-select: none;
}

.font-mono {
  font-family: Consolas, "Courier New", monospace;
}

.option-card {
  cursor: pointer;
  background-color: rgb(var(--v-theme-surface));
}

.option-card:hover {
  background-color: rgba(var(--v-theme-primary), 0.04);
}

.option-selected {
  border-color: rgb(var(--v-theme-primary)) !important;
  background-color: rgba(var(--v-theme-primary), 0.08) !important;
}

.option-badge {
  width: 28px;
  height: 28px;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 13px;
  flex-shrink: 0;
}

.question-grid {
  display: grid;
  grid-template-columns: repeat(5, 1fr);
  gap: 6px;
}

.grid-btn {
  padding: 0 !important;
  min-width: unset !important;
}

.legend-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 6px;
}

.legend-color-box {
  width: 12px;
  height: 12px;
  display: inline-block;
  flex-shrink: 0;
}

.review-correct {
  background-color: rgba(var(--v-theme-success), 0.12);
}

.review-wrong {
  background-color: rgba(var(--v-theme-error), 0.12);
}

.border-success {
  border-color: rgb(var(--v-theme-success)) !important;
}

.border-error {
  border-color: rgb(var(--v-theme-error)) !important;
}

.exam-minimized-bar {
  position: fixed;
  bottom: 58px;
  left: 50%;
  transform: translateX(-50%);
  z-index: 99998;
}
</style>
