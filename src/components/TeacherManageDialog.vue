<script setup lang="ts">
import { ref, computed, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { useAuthStore } from "../stores/auth";
import { useSetupStore } from "../stores/setup";

interface StudentItem {
  id: number;
  student_code: string;
  full_name: string;
  course_id: number | null;
  theory_id: number | null;
  practical_id: number | null;
  course_name: string;
}

interface QuestionItem {
  id: number;
  question_type: string;
  difficulty_level: string;
  question_text: string;
  default_marks: number;
}

const props = defineProps<{ modelValue: boolean }>();
const emit = defineEmits<{ (e: "update:modelValue", value: boolean): void }>();

const authStore = useAuthStore();
const setupStore = useSetupStore();

const activeTab = ref<"attendance" | "accounts" | "questions">("attendance");
const students = ref<StudentItem[]>([]);
const loading = ref(false);
const saving = ref(false);
const statusMsg = ref("");
const errorMsg = ref("");

function todayIso(): string {
  const d = new Date();
  const y = d.getFullYear();
  const m = String(d.getMonth() + 1).padStart(2, "0");
  const day = String(d.getDate()).padStart(2, "0");
  return `${y}-${m}-${day}`;
}

function isoToDmy(iso: string): string {
  const parts = iso.split("-");
  return parts.length === 3 ? `${parts[2]}-${parts[1]}-${parts[0]}` : iso;
}

function getDbPath(): string {
  return setupStore.dbType === "sqlite"
    ? setupStore.sqlitePath
    : `mysql://${setupStore.mysqlUser}:${setupStore.mysqlPass}@${setupStore.mysqlHost}:${setupStore.mysqlPort}/${setupStore.mysqlDb}`;
}

// Attendance state
const attDate = ref(todayIso());
const attSearch = ref("");
const attMap = ref<Record<number, { status: string; remarks: string }>>({});

const filteredStudents = computed(() => {
  const q = attSearch.value.trim().toLowerCase();
  if (!q) return students.value;
  return students.value.filter(
    (s) =>
      s.full_name.toLowerCase().includes(q) ||
      s.student_code.toLowerCase().includes(q) ||
      s.course_name.toLowerCase().includes(q)
  );
});

// Accounts / Payment state
const payStudentId = ref<number | null>(null);
const payAmount = ref("");
const payDate = ref(todayIso());
const payMode = ref("Cash");
const payRef = ref("");
const payReceipt = ref("");
const payRemarks = ref("");

// Questions state
const questions = ref<QuestionItem[]>([]);
const qType = ref("mcq");
const qDifficulty = ref("medium");
const qMarks = ref("1");
const qText = ref("");
const qExplanation = ref("");
const qOptions = ref([
  { optionText: "", isCorrect: true },
  { optionText: "", isCorrect: false },
  { optionText: "", isCorrect: false },
  { optionText: "", isCorrect: false },
]);

async function loadInitialData() {
  loading.value = true;
  errorMsg.value = "";
  statusMsg.value = "";
  try {
    const dbPath = getDbPath();
    students.value = await invoke<StudentItem[]>("teacher_get_students", {
      dbType: setupStore.dbType,
      dbPath,
    });
    await loadAttendanceForDate();
    await loadQuestions();
  } catch (err: any) {
    errorMsg.value = typeof err === "string" ? err : err?.message || "Failed to load data.";
  } finally {
    loading.value = false;
  }
}

async function loadAttendanceForDate() {
  const map: Record<number, { status: string; remarks: string }> = {};
  for (const s of students.value) {
    map[s.id] = { status: "Present", remarks: "" };
  }
  try {
    const rows = await invoke<Array<{ student_id: number; status: string; remarks: string }>>(
      "teacher_get_attendance",
      { dbType: setupStore.dbType, dbPath: getDbPath(), date: attDate.value }
    );
    for (const r of rows) {
      map[r.student_id] = { status: r.status || "Present", remarks: r.remarks || "" };
    }
  } catch {
    // ignore if attendance table empty
  }
  attMap.value = map;
}

async function loadQuestions() {
  try {
    questions.value = await invoke<QuestionItem[]>("teacher_get_questions", {
      dbType: setupStore.dbType,
      dbPath: getDbPath(),
    });
  } catch {
    questions.value = [];
  }
}

async function saveAttendance() {
  saving.value = true;
  errorMsg.value = "";
  statusMsg.value = "";
  try {
    const entries = students.value.map((s) => ({
      studentId: s.id,
      courseId: s.course_id,
      theoryId: s.theory_id,
      practicalId: s.practical_id,
      status: attMap.value[s.id]?.status || "Present",
      remarks: attMap.value[s.id]?.remarks || "",
    }));
    const count = await invoke<number>("teacher_save_attendance", {
      dbType: setupStore.dbType,
      dbPath: getDbPath(),
      date: attDate.value,
      markedBy: authStore.user?.id || 1,
      entries,
    });
    statusMsg.value = `Attendance saved for ${count} students (${isoToDmy(attDate.value)}).`;
  } catch (err: any) {
    errorMsg.value = typeof err === "string" ? err : err?.message || "Failed to save attendance.";
  } finally {
    saving.value = false;
  }
}

async function savePayment() {
  errorMsg.value = "";
  statusMsg.value = "";
  const amt = parseFloat(payAmount.value);
  if (!payStudentId.value) {
    errorMsg.value = "Please select a student.";
    return;
  }
  if (isNaN(amt) || amt <= 0) {
    errorMsg.value = "Enter a valid payment amount in ₹.";
    return;
  }
  saving.value = true;
  try {
    await invoke<number>("teacher_add_payment", {
      dbType: setupStore.dbType,
      dbPath: getDbPath(),
      studentId: payStudentId.value,
      amount: amt,
      paymentDate: payDate.value,
      paymentMode: payMode.value,
      referenceNo: payRef.value.trim(),
      receiptNo: payReceipt.value.trim(),
      remarks: payRemarks.value.trim(),
      createdBy: authStore.user?.first_name || "Teacher",
    });
    statusMsg.value = `Payment of ₹${amt.toFixed(2)} recorded on ${isoToDmy(payDate.value)}.`;
    payAmount.value = "";
    payRef.value = "";
    payReceipt.value = "";
    payRemarks.value = "";
  } catch (err: any) {
    errorMsg.value = typeof err === "string" ? err : err?.message || "Failed to add payment.";
  } finally {
    saving.value = false;
  }
}

function setCorrectOption(index: number) {
  qOptions.value.forEach((opt, i) => {
    opt.isCorrect = i === index;
  });
}

async function saveQuestion() {
  errorMsg.value = "";
  statusMsg.value = "";
  const validOpts = qOptions.value
    .map((o) => ({ optionText: o.optionText.trim(), isCorrect: o.isCorrect }))
    .filter((o) => o.optionText.length > 0);
  if (!qText.value.trim()) {
    errorMsg.value = "Question text is required.";
    return;
  }
  if (validOpts.length < 2) {
    errorMsg.value = "Enter at least 2 options.";
    return;
  }
  if (!validOpts.some((o) => o.isCorrect)) {
    errorMsg.value = "Mark one option as correct.";
    return;
  }
  saving.value = true;
  try {
    await invoke<number>("teacher_add_question", {
      dbType: setupStore.dbType,
      dbPath: getDbPath(),
      questionType: qType.value,
      difficultyLevel: qDifficulty.value,
      questionText: qText.value.trim(),
      defaultMarks: parseFloat(qMarks.value) || 1,
      explanation: qExplanation.value.trim(),
      options: validOpts,
    });
    statusMsg.value = "Question added to Question Bank.";
    qText.value = "";
    qExplanation.value = "";
    qOptions.value = [
      { optionText: "", isCorrect: true },
      { optionText: "", isCorrect: false },
      { optionText: "", isCorrect: false },
      { optionText: "", isCorrect: false },
    ];
    await loadQuestions();
  } catch (err: any) {
    errorMsg.value = typeof err === "string" ? err : err?.message || "Failed to add question.";
  } finally {
    saving.value = false;
  }
}

watch(
  () => props.modelValue,
  (open) => {
    if (open) void loadInitialData();
  }
);
</script>

<template>
  <v-dialog
    :model-value="modelValue"
    max-width="900px"
    scrollable
    :transition="false"
    @update:model-value="emit('update:modelValue', $event)"
  >
    <v-card>
      <v-card-title class="d-flex align-center justify-space-between py-3 px-4 border-b">
        <div class="d-flex align-center">
          <v-icon color="primary" class="mr-2">mdi-account-cog-outline</v-icon>
          <span class="text-subtitle-1 font-weight-bold">Teacher — Student Management</span>
        </div>
        <v-btn icon variant="text" size="small" @click="emit('update:modelValue', false)">
          <v-icon>mdi-close</v-icon>
        </v-btn>
      </v-card-title>

      <v-tabs v-model="activeTab" density="compact" color="primary" class="border-b px-2">
        <v-tab value="attendance" prepend-icon="mdi-calendar-check-outline">Attendance</v-tab>
        <v-tab value="accounts" prepend-icon="mdi-currency-inr">Accounts / Fees</v-tab>
        <v-tab value="questions" prepend-icon="mdi-help-circle-outline">Questions</v-tab>
      </v-tabs>

      <v-card-text class="pa-4" style="max-height: 68vh">
        <v-alert v-if="errorMsg" type="error" density="compact" variant="tonal" class="mb-3">
          {{ errorMsg }}
        </v-alert>
        <v-alert v-if="statusMsg" type="success" density="compact" variant="tonal" class="mb-3">
          {{ statusMsg }}
        </v-alert>

        <div v-if="loading" class="text-center py-8">
          <v-progress-circular indeterminate color="primary" />
        </div>

        <v-window v-else v-model="activeTab" :touch="false">
          <!-- Attendance Tab -->
          <v-window-item value="attendance">
            <div class="d-flex ga-3 mb-3 align-center">
              <v-text-field
                v-model="attDate"
                type="date"
                :label="`Date (${isoToDmy(attDate)})`"
                density="compact"
                variant="outlined"
                hide-details
                style="max-width: 210px"
                @change="loadAttendanceForDate"
              />
              <v-text-field
                v-model="attSearch"
                label="Search student / ID / course"
                prepend-inner-icon="mdi-magnify"
                density="compact"
                variant="outlined"
                hide-details
                clearable
              />
            </div>

            <v-table density="compact" fixed-header height="340px" class="border rounded">
              <thead>
                <tr>
                  <th>Student ID</th>
                  <th>Name</th>
                  <th>Course</th>
                  <th style="width: 150px">Status</th>
                  <th style="width: 180px">Remarks</th>
                </tr>
              </thead>
              <tbody>
                <tr v-for="s in filteredStudents" :key="s.id">
                  <td class="text-caption font-weight-bold">{{ s.student_code }}</td>
                  <td>{{ s.full_name }}</td>
                  <td class="text-caption">{{ s.course_name || "—" }}</td>
                  <td>
                    <v-select
                      v-if="attMap[s.id]"
                      v-model="attMap[s.id].status"
                      :items="['Present', 'Absent', 'Late', 'Leave']"
                      density="compact"
                      variant="outlined"
                      hide-details
                    />
                  </td>
                  <td>
                    <v-text-field
                      v-if="attMap[s.id]"
                      v-model="attMap[s.id].remarks"
                      placeholder="Optional"
                      density="compact"
                      variant="outlined"
                      hide-details
                    />
                  </td>
                </tr>
              </tbody>
            </v-table>
          </v-window-item>

          <!-- Accounts / Fees Tab -->
          <v-window-item value="accounts">
            <v-row dense>
              <v-col cols="12" sm="6">
                <v-autocomplete
                  v-model="payStudentId"
                  :items="students"
                  :item-title="(s) => `${s.full_name} (${s.student_code})`"
                  item-value="id"
                  label="Select Student"
                  variant="outlined"
                  density="compact"
                />
              </v-col>
              <v-col cols="12" sm="3">
                <v-text-field
                  v-model="payAmount"
                  type="number"
                  label="Amount (₹)"
                  prefix="₹"
                  variant="outlined"
                  density="compact"
                />
              </v-col>
              <v-col cols="12" sm="3">
                <v-text-field
                  v-model="payDate"
                  type="date"
                  :label="`Date (${isoToDmy(payDate)})`"
                  variant="outlined"
                  density="compact"
                />
              </v-col>
              <v-col cols="12" sm="4">
                <v-select
                  v-model="payMode"
                  :items="['Cash', 'UPI', 'Bank Transfer', 'Card']"
                  label="Payment Mode"
                  variant="outlined"
                  density="compact"
                />
              </v-col>
              <v-col cols="12" sm="4">
                <v-text-field
                  v-model="payReceipt"
                  label="Receipt No. (Optional)"
                  variant="outlined"
                  density="compact"
                />
              </v-col>
              <v-col cols="12" sm="4">
                <v-text-field
                  v-model="payRef"
                  label="Reference / UTR (Optional)"
                  variant="outlined"
                  density="compact"
                />
              </v-col>
              <v-col cols="12">
                <v-text-field
                  v-model="payRemarks"
                  label="Remarks (Optional)"
                  variant="outlined"
                  density="compact"
                />
              </v-col>
            </v-row>
          </v-window-item>

          <!-- Questions Tab -->
          <v-window-item value="questions">
            <v-row dense>
              <v-col cols="12" sm="4">
                <v-select
                  v-model="qType"
                  :items="['mcq', 'true_false']"
                  label="Question Type"
                  variant="outlined"
                  density="compact"
                />
              </v-col>
              <v-col cols="12" sm="4">
                <v-select
                  v-model="qDifficulty"
                  :items="['easy', 'medium', 'hard']"
                  label="Difficulty"
                  variant="outlined"
                  density="compact"
                />
              </v-col>
              <v-col cols="12" sm="4">
                <v-text-field
                  v-model="qMarks"
                  type="number"
                  label="Marks"
                  variant="outlined"
                  density="compact"
                />
              </v-col>
              <v-col cols="12">
                <v-textarea
                  v-model="qText"
                  label="Question Text"
                  rows="2"
                  variant="outlined"
                  density="compact"
                />
              </v-col>
              <v-col v-for="(opt, idx) in qOptions" :key="idx" cols="12" sm="6">
                <div class="d-flex align-center ga-2">
                  <v-checkbox-btn
                    :model-value="opt.isCorrect"
                    color="success"
                    title="Correct Answer"
                    @update:model-value="setCorrectOption(idx)"
                  />
                  <v-text-field
                    v-model="opt.optionText"
                    :label="`Option ${idx + 1}`"
                    variant="outlined"
                    density="compact"
                    hide-details
                  />
                </div>
              </v-col>
              <v-col cols="12" class="mt-2">
                <v-text-field
                  v-model="qExplanation"
                  label="Explanation (Optional)"
                  variant="outlined"
                  density="compact"
                  hide-details
                />
              </v-col>
            </v-row>

            <div class="text-caption font-weight-bold mt-4 mb-1">
              Recent Questions ({{ questions.length }})
            </div>
            <v-table density="compact" fixed-header height="150px" class="border rounded">
              <thead>
                <tr>
                  <th>ID</th>
                  <th>Question</th>
                  <th>Type</th>
                  <th>Marks</th>
                </tr>
              </thead>
              <tbody>
                <tr v-for="q in questions" :key="q.id">
                  <td>{{ q.id }}</td>
                  <td>{{ q.question_text }}</td>
                  <td class="text-caption">{{ q.question_type }}</td>
                  <td>{{ q.default_marks }}</td>
                </tr>
              </tbody>
            </v-table>
          </v-window-item>
        </v-window>
      </v-card-text>

      <v-card-actions class="border-t px-4 py-3 d-flex justify-space-between">
        <v-btn
          variant="text"
          prepend-icon="mdi-close"
          @click="emit('update:modelValue', false)"
        >
          Close
        </v-btn>
        <v-btn
          v-if="activeTab === 'attendance'"
          color="primary"
          variant="flat"
          prepend-icon="mdi-content-save"
          :loading="saving"
          @click="saveAttendance"
        >
          Save Attendance
        </v-btn>
        <v-btn
          v-else-if="activeTab === 'accounts'"
          color="primary"
          variant="flat"
          prepend-icon="mdi-cash-plus"
          :loading="saving"
          @click="savePayment"
        >
          Add Payment (₹)
        </v-btn>
        <v-btn
          v-else
          color="primary"
          variant="flat"
          prepend-icon="mdi-plus-circle"
          :loading="saving"
          @click="saveQuestion"
        >
          Add Question
        </v-btn>
      </v-card-actions>
    </v-card>
  </v-dialog>
</template>
