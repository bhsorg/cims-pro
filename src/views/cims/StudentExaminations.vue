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

// Active exam taking state
const isExamActive = ref(false);
const isMinimized = ref(false);
const currentExam = ref<any>(null);
const currentAttemptId = ref<number | null>(null);
const questions = ref<any[]>([]);
const currentQuestionIndex = ref(0);
const studentAnswers = ref<Record<number, number | null>>({}); // question_id -> option_id
const visitedQuestions = ref<Record<number, boolean>>({}); // question_id -> boolean
const reviewQuestions = ref<Record<number, boolean>>({}); // question_id -> boolean

// Timer state
const timerSecondsLeft = ref(0);
let timerInterval: any = null;

// Submission & Graded state
const showSubmitConfirm = ref(false);
const submittingExam = ref(false);
const showGradeCard = ref(false);
const gradeDetails = ref<any>(null);
const gradedQuestions = ref<any[]>([]);
const showDetailedReview = ref(false);

// Database path config
const dbPath = computed(() => {
  if (setupStore.dbType === "sqlite") {
    return setupStore.sqlitePath;
  } else {
    return `mysql://${setupStore.mysqlUser}:${setupStore.mysqlPass}@${setupStore.mysqlHost}:${setupStore.mysqlPort}/${setupStore.mysqlDb}`;
  }
});

// Load examinations list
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
    exams.value = data;
  } catch (err) {
    console.error("Failed to load student exams:", err);
    errorMsg.value = String(err);
  } finally {
    loading.value = false;
  }
}

// Load attempts/results list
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
    results.value = data;
  } catch (err) {
    console.error("Failed to load student exam results:", err);
    errorMsg.value = String(err);
  } finally {
    loading.value = false;
  }
}

// Date formatter helper (dd-mm-yyyy format only)
function formatDate(dateStr: string | null | undefined): string {
  if (!dateStr) return "N/A";
  try {
    const cleanStr = dateStr.replace(" ", "T");
    const d = new Date(cleanStr);
    if (isNaN(d.getTime())) {
      const parts = dateStr.split(" ")[0].split("-");
      if (parts.length === 3) {
        return `${parts[2]}-${parts[1]}-${parts[0]}`;
      }
      return dateStr;
    }
    const day = String(d.getDate()).padStart(2, "0");
    const month = String(d.getMonth() + 1).padStart(2, "0");
    const year = d.getFullYear();
    return `${day}-${month}-${year}`;
  } catch (e) {
    return dateStr;
  }
}

// Format duration
function formatDuration(minutes: number): string {
  if (minutes >= 60) {
    const hrs = Math.floor(minutes / 60);
    const mins = minutes % 60;
    return mins > 0 ? `${hrs}h ${mins}m` : `${hrs}h`;
  }
  return `${minutes} mins`;
}

// Format timer countdown helper
const formattedTimer = computed(() => {
  const mins = Math.floor(timerSecondsLeft.value / 60);
  const secs = timerSecondsLeft.value % 60;
  return `${String(mins).padStart(2, "0")}:${String(secs).padStart(2, "0")}`;
});

// Start taking exam
async function startExam(exam: any) {
  if (!authStore.user?.id) return;
  loading.value = true;
  errorMsg.value = "";
  try {
    // 1. Fetch questions and options
    const qList: any = await invoke("get_exam_questions_for_student", {
      dbType: setupStore.dbType,
      dbPath: dbPath.value,
      examId: exam.id,
    });
    
    if (!qList || qList.length === 0) {
      alert("This examination does not have any questions. Please contact administrator.");
      return;
    }

    // 2. Insert record in attempts table
    const attemptId: any = await invoke("start_exam_attempt", {
      dbType: setupStore.dbType,
      dbPath: dbPath.value,
      studentId: authStore.user.id,
      examId: exam.id,
    });

    // 3. Setup taking state
    currentExam.value = exam;
    currentAttemptId.value = attemptId;
    questions.value = qList;
    currentQuestionIndex.value = 0;
    
    // Initialize answers dictionary and helper state
    studentAnswers.value = {};
    visitedQuestions.value = {};
    reviewQuestions.value = {};
    for (const q of qList) {
      studentAnswers.value[q.id] = null;
      visitedQuestions.value[q.id] = false;
      reviewQuestions.value[q.id] = false;
    }
    visitedQuestions.value[qList[0].id] = true;

    // Timer setup
    timerSecondsLeft.value = exam.duration_minutes * 60;
    
    // Open active exam overlay
    isExamActive.value = true;
    emit("update:modelValue", false); // Close base dialog list view

    // Start timer interval
    startTimer();
  } catch (err) {
    console.error("Failed to start exam:", err);
    alert(`Error starting exam: ${err}`);
  } finally {
    loading.value = false;
  }
}

// Timer controls
function startTimer() {
  if (timerInterval) clearInterval(timerInterval);
  timerInterval = setInterval(() => {
    if (timerSecondsLeft.value > 0) {
      timerSecondsLeft.value--;
      // Auto-submit at 0
      if (timerSecondsLeft.value === 0) {
        clearInterval(timerInterval);
        submitExam(true);
      }
    }
  }, 1000);
}

// Save & Submit exam
async function submitExam(isAuto = false) {
  if (timerInterval) clearInterval(timerInterval);
  showSubmitConfirm.value = false;
  submittingExam.value = true;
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
    
    // Fetch graded review details
    const reviewData: any = await invoke("get_graded_exam_results", {
      dbType: setupStore.dbType,
      dbPath: dbPath.value,
      attemptId: currentAttemptId.value,
    });
    gradedQuestions.value = reviewData;

    showGradeCard.value = true;
    if (isAuto) {
      alert("Time is up! Your examination has been automatically submitted.");
    }
  } catch (err) {
    console.error("Failed to submit exam:", err);
    alert(`Error submitting exam: ${err}`);
  } finally {
    submittingExam.value = false;
  }
}

// Review completed results
async function reviewExamAttempt(attempt: any) {
  loading.value = true;
  try {
    const reviewData: any = await invoke("get_graded_exam_results", {
      dbType: setupStore.dbType,
      dbPath: dbPath.value,
      attemptId: attempt.id,
    });
    gradedQuestions.value = reviewData;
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
    showGradeCard.value = true;
    emit("update:modelValue", false); // Hide the exam list dialog
  } catch (err) {
    console.error("Failed to fetch graded review results:", err);
    alert(`Error loading results: ${err}`);
  } finally {
    loading.value = false;
  }
}

// Exit exam portal mode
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
  
  // Re-open active list
  emit("update:modelValue", true);
  await loadExamsData();
  await loadResultsData();
}

async function handleMinimize() {
  isMinimized.value = true;
}

async function handleRestore() {
  isMinimized.value = false;
}

// Navigation helper buttons in exam portal
function selectOption(optionId: any) {
  if (!currentExam.value) return;
  const q = questions.value[currentQuestionIndex.value];
  studentAnswers.value[q.id] = optionId;
}

function nextQuestion() {
  const q = questions.value[currentQuestionIndex.value];
  visitedQuestions.value[q.id] = true;
  if (currentQuestionIndex.value < questions.value.length - 1) {
    currentQuestionIndex.value++;
    const nextQ = questions.value[currentQuestionIndex.value];
    visitedQuestions.value[nextQ.id] = true;
  }
}

function prevQuestion() {
  if (currentQuestionIndex.value > 0) {
    currentQuestionIndex.value--;
  }
}

function markForReview() {
  const q = questions.value[currentQuestionIndex.value];
  reviewQuestions.value[q.id] = !reviewQuestions.value[q.id];
}

function clearResponse() {
  const q = questions.value[currentQuestionIndex.value];
  studentAnswers.value[q.id] = null;
}

// Calculate progress values
const answeredCount = computed(() => {
  return Object.values(studentAnswers.value).filter((v) => v !== null).length;
});

const reviewCount = computed(() => {
  return Object.values(reviewQuestions.value).filter((v) => v === true).length;
});

// Watch modelValue to load data when opened
watch(() => props.modelValue, (newVal) => {
  if (newVal) {
    activeTab.value = props.defaultTab;
    loadExamsData();
    loadResultsData();
  }
});

onUnmounted(() => {
  if (timerInterval) clearInterval(timerInterval);
});
</script>

<template>
  <div>
    <!-- Main base dialog showing list of exams & results -->
    <v-dialog
      :model-value="props.modelValue"
      @update:model-value="emit('update:modelValue', $event)"
      max-width="850px"
      persistent
    >
      <v-card class="rounded-0 border-thin">
        <v-card-title class="bg-primary text-white d-flex align-center justify-space-between px-4 py-3">
          <div class="d-flex align-center">
            <v-icon icon="mdi-file-document-multiple-outline" class="mr-2"></v-icon>
            <span class="font-weight-medium">Student Examination Center</span>
          </div>
          <v-btn icon="mdi-close" variant="text" color="white" density="comfortable" @click="emit('update:modelValue', false)"></v-btn>
        </v-card-title>

        <v-tabs v-model="activeTab" color="primary" class="border-bottom">
          <v-tab value="exams" prepend-icon="mdi-file-document-edit-outline">Active Exams</v-tab>
          <v-tab value="results" prepend-icon="mdi-trophy-outline">My Results</v-tab>
        </v-tabs>

        <v-card-text class="pa-4" style="min-height: 350px;">
          <!-- Error feedback -->
          <v-alert v-if="errorMsg" type="error" variant="flat" class="mb-4 rounded-0" density="comfortable">
            {{ errorMsg }}
          </v-alert>

          <!-- Loading state -->
          <div v-if="loading" class="d-flex align-center justify-center flex-column py-10">
            <v-progress-circular indeterminate color="primary" class="mb-2"></v-progress-circular>
            <span class="text-caption text-medium-emphasis">Fetching examination schedules...</span>
          </div>

          <div v-else>
            <!-- Tab 1: Active Exams -->
            <v-window v-model="activeTab">
              <v-window-item value="exams">
                <div v-if="exams.length === 0" class="d-flex align-center justify-center flex-column py-10 text-center">
                  <v-icon icon="mdi-file-document-outline" size="48" color="grey-lighten-1" class="mb-2"></v-icon>
                  <div class="text-subtitle-1 font-weight-bold text-medium-emphasis">No Scheduled Exams</div>
                  <div class="text-caption text-medium-emphasis">You do not have any active examinations assigned at this moment.</div>
                </div>

                <v-table v-else hover class="border-thin">
                  <thead>
                    <tr>
                      <th class="text-left font-weight-bold">Exam Title</th>
                      <th class="text-center font-weight-bold">Total Marks</th>
                      <th class="text-center font-weight-bold">Passing Marks</th>
                      <th class="text-center font-weight-bold">Duration</th>
                      <th class="text-center font-weight-bold">Status</th>
                      <th class="text-right font-weight-bold">Action</th>
                    </tr>
                  </thead>
                  <tbody>
                    <tr v-for="exam in exams" :key="exam.id">
                      <td class="font-weight-medium">{{ exam.exam_title }}</td>
                      <td class="text-center">{{ exam.total_marks }} Marks</td>
                      <td class="text-center">{{ exam.passing_marks }} Marks</td>
                      <td class="text-center">{{ formatDuration(exam.duration_minutes) }}</td>
                      <td class="text-center">
                        <v-chip
                          v-if="exam.attempt_status === 1"
                          color="success"
                          size="small"
                          label
                          variant="flat"
                        >
                          Completed
                        </v-chip>
                        <v-chip
                          v-else-if="exam.attempt_status === 0"
                          color="warning"
                          size="small"
                          label
                          variant="flat"
                        >
                          In Progress
                        </v-chip>
                        <v-chip
                          v-else
                          color="grey"
                          size="small"
                          label
                          variant="flat"
                        >
                          Not Attempted
                        </v-chip>
                      </td>
                      <td class="text-right">
                        <v-btn
                          v-if="exam.attempt_status === 1"
                          color="primary"
                          variant="outlined"
                          size="small"
                          prepend-icon="mdi-eye-outline"
                          @click="reviewExamAttempt(exam)"
                        >
                          Result
                        </v-btn>
                        <v-btn
                          v-else-if="exam.attempt_status === 0"
                          color="warning"
                          size="small"
                          prepend-icon="mdi-play-outline"
                          @click="startExam(exam)"
                        >
                          Resume
                        </v-btn>
                        <v-btn
                          v-else
                          color="success"
                          size="small"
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
                  <v-icon icon="mdi-trophy-outline" size="48" color="grey-lighten-1" class="mb-2"></v-icon>
                  <div class="text-subtitle-1 font-weight-bold text-medium-emphasis">No Results Found</div>
                  <div class="text-caption text-medium-emphasis">Your graded exam attempts list is empty. Complete an exam to see your scorecard here.</div>
                </div>

                <v-table v-else hover class="border-thin">
                  <thead>
                    <tr>
                      <th class="text-left font-weight-bold">Exam Title</th>
                      <th class="text-center font-weight-bold">Attempt Date</th>
                      <th class="text-center font-weight-bold">Marks Scored</th>
                      <th class="text-center font-weight-bold">Passing Status</th>
                      <th class="text-right font-weight-bold">Action</th>
                    </tr>
                  </thead>
                  <tbody>
                    <tr v-for="res in results" :key="res.id">
                      <td class="font-weight-medium">{{ res.exam_title }}</td>
                      <td class="text-center">{{ formatDate(res.start_time) }}</td>
                      <td class="text-center font-weight-bold">
                        {{ res.score_obtained }} / {{ res.total_marks }}
                      </td>
                      <td class="text-center">
                        <v-chip
                          :color="res.passing_status === 'pass' ? 'success' : 'error'"
                          size="small"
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
                          size="small"
                          prepend-icon="mdi-magnify"
                          @click="reviewExamAttempt(res)"
                        >
                          Review Answers
                        </v-btn>
                      </td>
                    </tr>
                  </tbody>
                </v-table>
              </v-window-item>
            </v-window>
          </div>
        </v-card-text>

        <v-card-actions class="bg-grey-lighten-4 px-4 py-3 justify-end border-top">
          <v-btn
            color="grey-darken-1"
            variant="flat"
            prepend-icon="mdi-close"
            class="rounded-0"
            @click="emit('update:modelValue', false)"
          >
            Close
          </v-btn>
        </v-card-actions>
      </v-card>
    </v-dialog>

    <!-- Minimized bar -->
    <div v-if="isExamActive && isMinimized" class="exam-minimized-bar">
      <v-btn
        color="success"
        variant="flat"
        size="small"
        prepend-icon="mdi-file-document-edit-outline"
        @click="handleRestore"
      >
        Exam in Progress: {{ currentExam?.exam_title }} — Resume
      </v-btn>
    </div>

    <!-- PREMIUM FULL-SCREEN EXAMINATION PORTAL COVER -->
    <div
      v-else-if="isExamActive && !isMinimized"
      class="exam-fullscreen-portal bg-grey-darken-4 text-white"
    >
      <!-- Top header bar -->
      <header class="exam-header px-6 py-3 bg-grey-darken-3 border-bottom d-flex align-center justify-space-between">
        <div class="d-flex align-center">
          <v-icon icon="mdi-file-document-edit" color="success" class="mr-3" size="28"></v-icon>
          <div>
            <h1 class="text-h6 font-weight-bold mb-0">{{ currentExam?.exam_title }}</h1>
            <span class="text-caption text-grey-lighten-1">Student Exam Portal — Running in Protected Mode</span>
          </div>
        </div>

        <div class="d-flex align-center">
          <!-- Countdown Timer -->
          <div class="d-flex align-center mr-6 px-4 py-2 bg-grey-darken-4 rounded border-thin" :class="{'text-error border-error animate-pulse': timerSecondsLeft < 180}">
            <v-icon icon="mdi-clock-outline" class="mr-2" size="20"></v-icon>
            <span class="text-h6 font-weight-bold font-mono">{{ formattedTimer }}</span>
          </div>

          <!-- Minimize button -->
          <v-btn
            size="small"
            variant="flat"
            color="grey-darken-4"
            icon="mdi-window-minimize"
            class="mr-3"
            @click="handleMinimize"
          />

          <v-btn
            color="success"
            variant="flat"
            prepend-icon="mdi-checkbox-marked-circle-outline"
            class="rounded-0 font-weight-bold"
            @click="showSubmitConfirm = true"
          >
            Submit Examination
          </v-btn>
        </div>
      </header>

      <!-- Main portal content split -->
      <main class="exam-main-container d-flex">
        <!-- Left Side: Question Pane -->
        <section class="exam-question-pane pa-6 d-flex flex-column justify-space-between flex-grow-1">
          <div v-if="questions.length > 0">
            <!-- Question Meta Header -->
            <div class="d-flex align-center justify-space-between pb-3 border-bottom mb-5">
              <span class="text-subtitle-1 font-weight-bold text-grey-lighten-2">
                Question <span class="text-white">{{ currentQuestionIndex + 1 }}</span> of {{ questions.length }}
              </span>
              <div class="d-flex align-center">
                <v-chip color="info" label size="small" variant="outlined" class="mr-2">
                  Marks: +{{ questions[currentQuestionIndex].marks_override || questions[currentQuestionIndex].default_marks }}
                </v-chip>
                <v-chip color="error" label size="small" variant="outlined" v-if="questions[currentQuestionIndex].negative_marks > 0">
                  Negative: -{{ questions[currentQuestionIndex].negative_marks }}
                </v-chip>
              </div>
            </div>

            <!-- Question Text -->
            <div class="question-text-content mb-6">
              <div class="text-h5 font-weight-medium text-white mb-3" style="line-height: 1.4;">
                {{ questions[currentQuestionIndex].question_text }}
              </div>
              <div
                v-if="questions[currentQuestionIndex].question_text_secondary"
                class="text-h6 font-weight-regular text-grey-lighten-1 border-top-dashed pt-3 mt-3"
                style="line-height: 1.4;"
              >
                {{ questions[currentQuestionIndex].question_text_secondary }}
              </div>
            </div>

            <!-- Question Attachment Image if exists -->
            <div v-if="questions[currentQuestionIndex].attachment_url" class="mb-6">
              <v-img
                :src="questions[currentQuestionIndex].attachment_url"
                max-height="250"
                contain
                class="border-thin bg-black rounded"
              ></v-img>
            </div>

            <!-- Options List (MCQ Single Choice) -->
            <div class="question-options-list">
              <v-radio-group
                :model-value="studentAnswers[questions[currentQuestionIndex].id]"
                @update:model-value="selectOption($event)"
                hide-details
                class="mt-0"
              >
                <div v-for="opt in questions[currentQuestionIndex].options" :key="opt.id" class="mb-3">
                  <v-card
                    variant="flat"
                    class="rounded-0 border-thin text-white"
                    :color="studentAnswers[questions[currentQuestionIndex].id] === opt.id ? 'grey-darken-2' : 'grey-darken-3'"
                    ripple
                    @click="selectOption(opt.id)"
                    style="cursor: pointer;"
                  >
                    <div class="d-flex align-center px-4 py-3">
                      <v-radio :value="opt.id" color="success" class="mr-2" hide-details></v-radio>
                      <div class="flex-grow-1">
                        <div class="text-subtitle-1">{{ opt.option_text }}</div>
                        <div v-if="opt.option_text_secondary" class="text-body-2 text-grey-lighten-1 border-top-dashed pt-1 mt-1">
                          {{ opt.option_text_secondary }}
                        </div>
                      </div>
                    </div>
                  </v-card>
                </div>
              </v-radio-group>
            </div>
          </div>

          <!-- Bottom Navigation Controls -->
          <footer class="exam-question-footer border-top pt-5 d-flex align-center justify-space-between mt-auto">
            <div class="d-flex">
              <v-btn
                variant="outlined"
                color="grey-lighten-1"
                class="rounded-0 mr-3"
                prepend-icon="mdi-arrow-left"
                :disabled="currentQuestionIndex === 0"
                @click="prevQuestion"
              >
                Previous
              </v-btn>
              <v-btn
                variant="outlined"
                color="warning"
                class="rounded-0 mr-3"
                prepend-icon="mdi-bookmark-outline"
                @click="markForReview"
              >
                {{ reviewQuestions[questions[currentQuestionIndex].id] ? 'Unmark Review' : 'Mark for Review' }}
              </v-btn>
              <v-btn
                variant="text"
                color="grey-lighten-2"
                class="rounded-0"
                prepend-icon="mdi-trash-can-outline"
                @click="clearResponse"
              >
                Clear Response
              </v-btn>
            </div>

            <v-btn
              color="success"
              variant="flat"
              class="rounded-0"
              append-icon="mdi-arrow-right"
              @click="nextQuestion"
            >
              {{ currentQuestionIndex === questions.length - 1 ? 'Save Response' : 'Save & Next' }}
            </v-btn>
          </footer>
        </section>

        <!-- Right Side: Sidebar Navigation Palette -->
        <aside class="exam-sidebar-pane pa-6 bg-grey-darken-3 border-left d-flex flex-column">
          <!-- Student Info Card -->
          <div class="student-info-section d-flex align-center pb-4 border-bottom mb-5">
            <v-avatar size="48" class="mr-3 bg-grey-darken-4">
              <v-icon icon="mdi-account" color="grey"></v-icon>
            </v-avatar>
            <div>
              <div class="text-subtitle-1 font-weight-bold text-white">{{ authStore.user?.first_name }} {{ authStore.user?.last_name }}</div>
              <div class="text-caption text-grey-lighten-1">Roll No: {{ authStore.user?.student_code }}</div>
            </div>
          </div>

          <!-- Question Grid Palette -->
          <div class="flex-grow-1 overflow-y-auto mb-5">
            <h3 class="text-subtitle-2 font-weight-bold text-grey-lighten-2 mb-3">Question Navigation Palette</h3>
            
            <div class="question-grid">
              <v-btn
                v-for="(q, idx) in questions"
                :key="q.id"
                variant="flat"
                size="small"
                min-width="40"
                height="40"
                class="grid-btn font-weight-bold"
                :color="
                  currentQuestionIndex === idx
                    ? 'white'
                    : reviewQuestions[q.id]
                    ? 'warning'
                    : studentAnswers[q.id] !== null
                    ? 'success'
                    : visitedQuestions[q.id]
                    ? 'error'
                    : 'grey-darken-2'
                "
                :class="currentQuestionIndex === idx ? 'text-black border-thin-glow' : 'text-white'"
                @click="currentQuestionIndex = idx; visitedQuestions[q.id] = true;"
              >
                {{ idx + 1 }}
              </v-btn>
            </div>
          </div>

          <!-- Legends -->
          <div class="legend-section border-top pt-4">
            <h4 class="text-caption font-weight-bold text-grey-lighten-2 mb-2">Navigation Legends</h4>
            <div class="d-flex flex-column gap-2 text-caption">
              <div class="d-flex align-center">
                <span class="legend-color-box bg-success mr-2"></span>
                <span>Answered ({{ answeredCount }})</span>
              </div>
              <div class="d-flex align-center">
                <span class="legend-color-box bg-error mr-2"></span>
                <span>Not Answered</span>
              </div>
              <div class="d-flex align-center">
                <span class="legend-color-box bg-warning mr-2"></span>
                <span>Marked for Review ({{ reviewCount }})</span>
              </div>
              <div class="d-flex align-center">
                <span class="legend-color-box bg-grey-darken-2 mr-2"></span>
                <span>Not Visited</span>
              </div>
            </div>
          </div>
        </aside>
      </main>
    </div>

    <!-- SUBMIT CONFIRMATION MODAL -->
    <v-dialog v-model="showSubmitConfirm" max-width="450px" persistent>
      <v-card class="rounded-0 border-thin">
        <v-card-title class="bg-warning text-white px-4 py-3 d-flex align-center">
          <v-icon icon="mdi-alert-circle-outline" class="mr-2"></v-icon>
          <span class="font-weight-medium">Submit Examination?</span>
        </v-card-title>
        
        <v-card-text class="pa-4">
          <div class="text-body-1 mb-3 font-weight-medium">Are you sure you want to end and submit your examination?</div>
          <v-table class="border-thin text-body-2 mb-2">
            <tbody>
              <tr>
                <td>Total Questions:</td>
                <td class="font-weight-bold text-right">{{ questions.length }}</td>
              </tr>
              <tr>
                <td>Answered Questions:</td>
                <td class="font-weight-bold text-success text-right">{{ answeredCount }}</td>
              </tr>
              <tr>
                <td>Unanswered Questions:</td>
                <td class="font-weight-bold text-error text-right">{{ questions.length - answeredCount }}</td>
              </tr>
              <tr>
                <td>Marked for Review:</td>
                <td class="font-weight-bold text-warning text-right">{{ reviewCount }}</td>
              </tr>
            </tbody>
          </v-table>
          <div class="text-caption text-error">Warning: You cannot edit your answers or re-enter the exam after submitting.</div>
        </v-card-text>

        <v-card-actions class="bg-grey-lighten-4 px-4 py-3 justify-end border-top">
          <v-btn
            color="grey-darken-1"
            variant="flat"
            class="rounded-0 mr-2"
            prepend-icon="mdi-close"
            @click="showSubmitConfirm = false"
          >
            Cancel
          </v-btn>
          <v-btn
            color="success"
            variant="flat"
            class="rounded-0"
            prepend-icon="mdi-check"
            :loading="submittingExam"
            @click="submitExam()"
          >
            Submit Exam
          </v-btn>
        </v-card-actions>
      </v-card>
    </v-dialog>

    <!-- PREMIUM GRADE SCORE CARD / POST-EXAM REVIEW MODAL -->
    <v-dialog v-model="showGradeCard" max-width="800px" persistent>
      <v-card class="rounded-0 border-thin">
        <v-card-title class="bg-grey-darken-3 text-white px-4 py-3 d-flex align-center justify-space-between">
          <div class="d-flex align-center">
            <v-icon icon="mdi-trophy-outline" color="amber" class="mr-2"></v-icon>
            <span class="font-weight-bold">Examination Result Summary</span>
          </div>
          <span class="text-caption text-grey-lighten-1">{{ gradeDetails?.exam_title }}</span>
        </v-card-title>

        <v-card-text class="pa-6" style="max-height: 65vh; overflow-y: auto;">
          <div class="d-flex flex-column align-center justify-center mb-6 py-4 border-bottom">
            <!-- Pass/Fail Badge -->
            <v-chip
              :color="gradeDetails?.passing_status === 'pass' ? 'success' : 'error'"
              size="large"
              label
              variant="flat"
              class="text-uppercase text-h5 font-weight-bold px-6 py-4 mb-4 rounded-0"
            >
              {{ gradeDetails?.passing_status === 'pass' ? 'PASSED' : 'FAILED' }}
            </v-chip>

            <!-- Score Display -->
            <div class="score-display text-center">
              <span class="text-h3 font-weight-bold">{{ gradeDetails?.score_obtained }}</span>
              <span class="text-h5 text-grey-darken-1"> / {{ gradeDetails?.total_marks }} Marks</span>
              <div class="text-caption text-grey-darken-2 mt-1">Passing Marks: {{ gradeDetails?.passing_marks }} Marks</div>
            </div>
          </div>

          <!-- Stats Grid -->
          <v-row class="mb-6">
            <v-col cols="6" sm="3">
              <v-card variant="outlined" class="rounded-0 text-center pa-3">
                <div class="text-caption text-grey-darken-1 mb-1">Total Questions</div>
                <div class="text-h5 font-weight-bold">{{ gradeDetails?.total_questions }}</div>
              </v-card>
            </v-col>
            <v-col cols="6" sm="3">
              <v-card variant="outlined" class="rounded-0 text-center pa-3">
                <div class="text-caption text-grey-darken-1 mb-1">Attempted</div>
                <div class="text-h5 font-weight-bold">{{ gradeDetails?.attempted_questions }}</div>
              </v-card>
            </v-col>
            <v-col cols="6" sm="3">
              <v-card variant="outlined" class="rounded-0 text-center pa-3 border-success">
                <div class="text-caption text-success mb-1">Correct Answers</div>
                <div class="text-h5 font-weight-bold text-success">{{ gradeDetails?.correct_answers }}</div>
              </v-card>
            </v-col>
            <v-col cols="6" sm="3">
              <v-card variant="outlined" class="rounded-0 text-center pa-3 border-error">
                <div class="text-caption text-error mb-1">Wrong Answers</div>
                <div class="text-h5 font-weight-bold text-error">{{ gradeDetails?.wrong_answers }}</div>
              </v-card>
            </v-col>
          </v-row>

          <!-- Detailed Answer Key Review Section -->
          <div v-if="showDetailedReview">
            <h3 class="text-subtitle-1 font-weight-bold mb-4 d-flex align-center">
              <v-icon icon="mdi-format-list-bulleted" class="mr-2" size="20"></v-icon>
              Detailed Question-by-Question Review
            </h3>

            <div v-for="(q, index) in gradedQuestions" :key="q.question_id" class="mb-5 pb-5 border-bottom">
              <div class="d-flex align-start justify-space-between mb-2">
                <span class="font-weight-bold text-subtitle-1">Question {{ index + 1 }}</span>
                <div>
                  <v-chip
                    v-if="q.is_correct === 1"
                    color="success"
                    size="small"
                    prepend-icon="mdi-check-circle"
                    variant="flat"
                  >
                    Correct (+{{ q.marks_obtained }} Marks)
                  </v-chip>
                  <v-chip
                    v-else-if="q.selected_option_id === null"
                    color="grey-darken-1"
                    size="small"
                    prepend-icon="mdi-minus-circle"
                    variant="flat"
                  >
                    Not Attempted (0.0 Marks)
                  </v-chip>
                  <v-chip
                    v-else
                    color="error"
                    size="small"
                    prepend-icon="mdi-close-circle"
                    variant="flat"
                  >
                    Incorrect ({{ q.marks_obtained }} Marks)
                  </v-chip>
                </div>
              </div>

              <!-- Question text -->
              <div class="text-body-1 font-weight-medium mb-2">{{ q.question_text }}</div>
              <div v-if="q.question_text_secondary" class="text-body-2 text-grey-darken-1 mb-3">{{ q.question_text_secondary }}</div>

              <!-- Options -->
              <div class="graded-options-list">
                <div v-for="opt in q.options" :key="opt.id" class="mb-2">
                  <div
                    class="d-flex align-center px-4 py-2 border-thin"
                    :class="{
                      'bg-success-lighten-4 border-success': opt.is_correct === 1,
                      'bg-error-lighten-4 border-error': q.selected_option_id === opt.id && opt.is_correct !== 1,
                      'bg-grey-lighten-4': q.selected_option_id !== opt.id && opt.is_correct !== 1,
                    }"
                  >
                    <v-icon
                      v-if="opt.is_correct === 1"
                      icon="mdi-check-circle"
                      color="success"
                      class="mr-2"
                      size="20"
                    ></v-icon>
                    <v-icon
                      v-else-if="q.selected_option_id === opt.id"
                      icon="mdi-close-circle"
                      color="error"
                      class="mr-2"
                      size="20"
                    ></v-icon>
                    <v-icon
                      v-else
                      icon="mdi-circle-outline"
                      color="grey-darken-1"
                      class="mr-2"
                      size="20"
                    ></v-icon>

                    <div class="flex-grow-1">
                      <span class="text-body-2">{{ opt.option_text }}</span>
                      <div v-if="opt.option_text_secondary" class="text-caption text-grey-darken-1">
                        {{ opt.option_text_secondary }}
                      </div>
                    </div>

                    <span v-if="opt.is_correct === 1" class="text-caption text-success font-weight-bold">CORRECT ANSWER</span>
                    <span v-else-if="q.selected_option_id === opt.id" class="text-caption text-error font-weight-bold">YOUR CHOICE</span>
                  </div>
                </div>
              </div>

              <!-- Explanation -->
              <v-alert
                v-if="q.explanation"
                type="info"
                variant="outlined"
                class="mt-3 rounded-0 py-2 px-3 text-caption"
                density="comfortable"
                icon="mdi-information-outline"
              >
                <strong>Explanation:</strong> {{ q.explanation }}
              </v-alert>
            </div>
          </div>
        </v-card-text>

        <v-card-actions class="bg-grey-lighten-4 px-4 py-3 justify-space-between border-top">
          <v-btn
            v-if="!showDetailedReview"
            color="primary"
            variant="outlined"
            prepend-icon="mdi-format-list-bulleted"
            class="rounded-0"
            @click="showDetailedReview = true"
          >
            Review Answers
          </v-btn>
          <v-btn
            v-else
            color="primary"
            variant="outlined"
            prepend-icon="mdi-chevron-up"
            class="rounded-0"
            @click="showDetailedReview = false"
          >
            Hide Detailed Review
          </v-btn>

          <v-btn
            color="error"
            variant="flat"
            prepend-icon="mdi-logout"
            class="rounded-0 font-weight-bold"
            @click="exitExamMode"
          >
            Exit Examination Center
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
  height: 64px;
}

.exam-main-container {
  height: calc(100vh - 64px);
  width: 100%;
}

.exam-question-pane {
  height: 100%;
  overflow-y: auto;
}

.exam-sidebar-pane {
  width: 320px;
  height: 100%;
  box-sizing: border-box;
}

.border-bottom {
  border-bottom: 1px solid #424242 !important;
}

.border-left {
  border-left: 1px solid #424242 !important;
}

.border-top {
  border-top: 1px solid #424242 !important;
}

.border-top-dashed {
  border-top: 1px dashed #616161 !important;
}

.question-text-content {
  user-select: none;
}

.font-mono {
  font-family: monospace, Courier, monospace !important;
}

.question-grid {
  display: grid;
  grid-template-columns: repeat(5, 1fr);
  gap: 8px;
}

.grid-btn {
  padding: 0 !important;
  min-width: unset !important;
}

.border-thin-glow {
  border: 2px solid #4caf50 !important;
  box-shadow: 0 0 8px rgba(76, 175, 80, 0.5) !important;
}

.legend-color-box {
  width: 14px;
  height: 14px;
  display: inline-block;
  border-radius: 2px;
}

.animate-pulse {
  animation: pulse 1s infinite alternate;
}

@keyframes pulse {
  from {
    opacity: 1;
  }
  to {
    opacity: 0.6;
  }
}

.border-bottom-thin {
  border-bottom: 1px solid #e0e0e0;
}

.bg-success-lighten-4 {
  background-color: #e8f5e9 !important;
}

.bg-error-lighten-4 {
  background-color: #ffebee !important;
}

.bg-grey-lighten-4 {
  background-color: #f5f5f5 !important;
}

.border-success {
  border-color: #4caf50 !important;
}

.border-error {
  border-color: #f44336 !important;
}

.exam-minimized-bar {
  position: fixed;
  bottom: 58px;
  left: 50%;
  transform: translateX(-50%);
  z-index: 99999;
}
</style>
