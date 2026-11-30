<script setup lang="ts">
import { ref, computed, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { useTeacherDb } from "../../composables/useTeacherDb";

interface MetaOption {
  id: number;
  title: string;
}

const props = defineProps<{
  modelValue: boolean;
  questionId: number | null;
  courses: MetaOption[];
  departments: MetaOption[];
  syllabusList: MetaOption[];
}>();

const emit = defineEmits<{
  (e: "update:modelValue", value: boolean): void;
  (e: "saved"): void;
}>();

const { setupStore, getDbPath } = useTeacherDb();

const departmentId = ref<number | null>(null);
const selectedCourseIds = ref<number[]>([]);
const selectedSyllabusIds = ref<number[]>([]);
const qType = ref("single_choice");
const qLang = ref("dual");
const qDifficulty = ref("medium");
const qMarks = ref("1");
const qNegMarks = ref("0");
const qText = ref("");
const qTextSec = ref("");
const qExplanation = ref("");
const qOptions = ref([
  { optionText: "", optionTextSecondary: "", isCorrect: true },
  { optionText: "", optionTextSecondary: "", isCorrect: false },
]);

const loading = ref(false);
const saving = ref(false);
const errorMsg = ref("");

const isEdit = computed(() => props.questionId !== null);
const showOptionsBox = computed(() => qType.value !== "subjective");
const isFillBlank = computed(() => qType.value === "fill_in_blank");

function onTypeChange(val: string) {
  if (val === "true_false") {
    qOptions.value = [
      { optionText: "True", optionTextSecondary: "सही", isCorrect: true },
      { optionText: "False", optionTextSecondary: "गलत", isCorrect: false },
    ];
  } else if (val === "fill_in_blank") {
    qOptions.value = [{ optionText: "", optionTextSecondary: "", isCorrect: true }];
  } else if (qOptions.value.length < 2) {
    qOptions.value = [
      { optionText: "", optionTextSecondary: "", isCorrect: true },
      { optionText: "", optionTextSecondary: "", isCorrect: false },
    ];
  }
}

function resetForm() {
  departmentId.value = null;
  selectedCourseIds.value = [];
  selectedSyllabusIds.value = [];
  qType.value = "single_choice";
  qLang.value = "dual";
  qDifficulty.value = "medium";
  qMarks.value = "1";
  qNegMarks.value = "0";
  qText.value = "";
  qTextSec.value = "";
  qExplanation.value = "";
  qOptions.value = [
    { optionText: "", optionTextSecondary: "", isCorrect: true },
    { optionText: "", optionTextSecondary: "", isCorrect: false },
  ];
  errorMsg.value = "";
}

async function loadDetail(id: number) {
  loading.value = true;
  errorMsg.value = "";
  try {
    const d = await invoke<any>("teacher_get_question_detail", {
      dbType: setupStore.dbType,
      dbPath: getDbPath(),
      questionId: id,
    });
    departmentId.value = d.departmentId ?? null;
    selectedCourseIds.value = d.courseIds || [];
    selectedSyllabusIds.value = d.syllabusIds || [];
    qType.value = d.questionType || "single_choice";
    qLang.value = d.questionLanguage || "dual";
    qDifficulty.value = d.difficultyLevel || "medium";
    qMarks.value = String(d.defaultMarks ?? 1);
    qNegMarks.value = String(d.negativeMarks ?? 0);
    qText.value = d.questionText || "";
    qTextSec.value = d.questionTextSecondary || "";
    qExplanation.value = d.explanation || "";
    if (Array.isArray(d.options) && d.options.length > 0) {
      qOptions.value = d.options;
    }
  } catch (err: any) {
    errorMsg.value = typeof err === "string" ? err : err?.message || "Failed to load question.";
  } finally {
    loading.value = false;
  }
}

function toggleCorrect(index: number) {
  if (qType.value === "multiple_choice") {
    qOptions.value[index].isCorrect = !qOptions.value[index].isCorrect;
  } else {
    qOptions.value.forEach((opt, i) => {
      opt.isCorrect = i === index;
    });
  }
}

function addOption() {
  qOptions.value.push({
    optionText: "",
    optionTextSecondary: "",
    isCorrect: isFillBlank.value,
  });
}

function removeOption(index: number) {
  if (qOptions.value.length > (isFillBlank.value ? 1 : 2)) {
    qOptions.value.splice(index, 1);
  }
}

async function handleSave() {
  errorMsg.value = "";
  const validOpts = showOptionsBox.value
    ? qOptions.value
        .map((o) => ({
          optionText: o.optionText.trim(),
          optionTextSecondary: o.optionTextSecondary.trim(),
          isCorrect: isFillBlank.value ? true : o.isCorrect,
        }))
        .filter((o) => o.optionText.length > 0)
    : [];

  if (!qText.value.trim()) {
    errorMsg.value = "Question text is required.";
    return;
  }
  if (isFillBlank.value && validOpts.length < 1) {
    errorMsg.value = "Enter at least 1 accepted answer.";
    return;
  }
  if (!isFillBlank.value && showOptionsBox.value) {
    if (validOpts.length < 2) {
      errorMsg.value = "Enter at least 2 options.";
      return;
    }
    if (!validOpts.some((o) => o.isCorrect)) {
      errorMsg.value = "Mark at least one option as correct.";
      return;
    }
  }

  saving.value = true;
  try {
    const payload = {
      dbType: setupStore.dbType,
      dbPath: getDbPath(),
      departmentId: departmentId.value,
      courseIds: selectedCourseIds.value,
      syllabusIds: selectedSyllabusIds.value,
      questionType: qType.value,
      questionLanguage: qLang.value,
      difficultyLevel: qDifficulty.value,
      questionText: qText.value.trim(),
      questionTextSecondary: qTextSec.value.trim(),
      defaultMarks: parseFloat(qMarks.value) || 1,
      negativeMarks: parseFloat(qNegMarks.value) || 0,
      explanation: qExplanation.value.trim(),
      options: validOpts,
    };

    if (isEdit.value && props.questionId !== null) {
      await invoke("teacher_update_question", { ...payload, questionId: props.questionId });
    } else {
      await invoke("teacher_add_question", payload);
    }
    emit("saved");
    emit("update:modelValue", false);
  } catch (err: any) {
    errorMsg.value = typeof err === "string" ? err : err?.message || "Failed to save question.";
  } finally {
    saving.value = false;
  }
}

watch(
  () => props.modelValue,
  (open) => {
    if (!open) return;
    resetForm();
    if (props.questionId !== null) void loadDetail(props.questionId);
  }
);
</script>

<template>
  <v-dialog
    :model-value="modelValue"
    width="800px"
    max-width="95vw"
    scrollable
    persistent
    :transition="false"
    @update:model-value="emit('update:modelValue', $event)"
  >
    <v-card rounded="0" elevation="0" class="ims-modal-card">
      <div class="d-flex align-center justify-space-between px-4 py-3 border-b">
        <div class="d-flex align-center ga-2">
          <v-icon size="20" color="primary">
            {{ isEdit ? "mdi-pencil-box-outline" : "mdi-plus-box-outline" }}
          </v-icon>
          <span class="text-subtitle-1 font-weight-bold">
            {{ isEdit ? `Edit Question #${questionId}` : "Add New Question" }}
          </span>
        </div>
        <v-btn icon variant="text" size="small" @click="emit('update:modelValue', false)">
          <v-icon size="18">mdi-close</v-icon>
        </v-btn>
      </div>

      <v-card-text class="pa-4" style="max-height: 76vh">
        <v-alert v-if="errorMsg" type="error" density="compact" variant="tonal" class="mb-3">
          {{ errorMsg }}
        </v-alert>

        <div v-if="loading" class="text-center py-8">
          <v-progress-circular indeterminate color="primary" />
        </div>

        <div v-else class="d-flex flex-column ga-3">
          <!-- Row 1: Type, Language, Difficulty -->
          <v-row dense>
            <v-col cols="12" sm="4">
              <v-select
                v-model="qType"
                :items="[
                  { title: 'Single Choice', value: 'single_choice' },
                  { title: 'Multiple Choice', value: 'multiple_choice' },
                  { title: 'True / False', value: 'true_false' },
                  { title: 'Fill in the Blank', value: 'fill_in_blank' },
                  { title: 'Subjective', value: 'subjective' },
                ]"
                label="Question Type *"
                variant="outlined"
                density="compact"
                hide-details
                @update:model-value="onTypeChange"
              />
            </v-col>
            <v-col cols="12" sm="4">
              <v-select
                v-model="qLang"
                :items="[
                  { title: 'Dual (Eng + Hindi)', value: 'dual' },
                  { title: 'English', value: 'english' },
                  { title: 'Hindi', value: 'hindi' },
                ]"
                label="Language *"
                variant="outlined"
                density="compact"
                hide-details
              />
            </v-col>
            <v-col cols="12" sm="4">
              <v-select
                v-model="qDifficulty"
                :items="[
                  { title: 'Easy', value: 'easy' },
                  { title: 'Medium', value: 'medium' },
                  { title: 'Hard', value: 'hard' },
                ]"
                label="Difficulty *"
                variant="outlined"
                density="compact"
                hide-details
              />
            </v-col>
          </v-row>

          <!-- Row 2: Department, Courses, Syllabus/Modules -->
          <v-row dense>
            <v-col cols="12" sm="4">
              <v-select
                v-model="departmentId"
                :items="departments"
                item-title="title"
                item-value="id"
                label="Department (Optional)"
                clearable
                variant="outlined"
                density="compact"
                hide-details
              />
            </v-col>
            <v-col cols="12" sm="4">
              <v-select
                v-model="selectedCourseIds"
                :items="courses"
                item-title="title"
                item-value="id"
                label="Courses"
                multiple
                chips
                closable-chips
                variant="outlined"
                density="compact"
                hide-details
              />
            </v-col>
            <v-col cols="12" sm="4">
              <v-select
                v-model="selectedSyllabusIds"
                :items="syllabusList"
                item-title="title"
                item-value="id"
                label="Module(s) / Syllabus"
                multiple
                chips
                closable-chips
                variant="outlined"
                density="compact"
                hide-details
              />
            </v-col>
          </v-row>

          <!-- Question Content Box -->
          <div class="ims-content-box">
            <div class="text-caption font-weight-bold text-uppercase text-medium-emphasis mb-2">
              Question Content
            </div>
            <v-textarea
              v-model="qText"
              :label="
                qLang === 'hindi'
                  ? 'Question Text (Hindi) *'
                  : qLang === 'dual'
                    ? 'Question Text (English) *'
                    : 'Question Text *'
              "
              rows="3"
              variant="outlined"
              density="compact"
              hide-details
            />
            <v-textarea
              v-if="qLang === 'dual'"
              v-model="qTextSec"
              label="Question Text (Hindi) - Optional"
              rows="2"
              variant="outlined"
              density="compact"
              hide-details
              class="mt-3"
            />
          </div>

          <!-- Options / Accepted Answers Box (IMS Pro style) -->
          <div v-if="showOptionsBox" class="ims-content-box">
            <div class="text-caption font-weight-bold text-uppercase text-medium-emphasis mb-3">
              {{ isFillBlank ? "Accepted Answers" : "Options" }}
            </div>

            <div class="d-flex flex-column ga-3">
              <div
                v-for="(opt, idx) in qOptions"
                :key="idx"
                class="d-flex align-start ga-2"
              >
                <v-btn
                  v-if="!isFillBlank"
                  icon
                  size="small"
                  rounded="circle"
                  class="mt-1"
                  :color="opt.isCorrect ? 'success' : 'default'"
                  :variant="opt.isCorrect ? 'flat' : 'outlined'"
                  :title="opt.isCorrect ? 'Correct Option' : 'Mark as Correct'"
                  @click="toggleCorrect(idx)"
                >
                  <v-icon size="16">{{ opt.isCorrect ? "mdi-check" : "mdi-circle-outline" }}</v-icon>
                </v-btn>

                <div class="flex-grow-1 d-flex flex-column ga-2">
                  <v-text-field
                    v-model="opt.optionText"
                    :placeholder="
                      qLang === 'hindi'
                        ? isFillBlank
                          ? 'Answer (Hindi)'
                          : `Option ${idx + 1} (Hindi)`
                        : isFillBlank
                          ? 'Answer (English)'
                          : `Option ${idx + 1} (English)`
                    "
                    variant="outlined"
                    density="compact"
                    hide-details
                    :readonly="qType === 'true_false'"
                  />
                  <v-text-field
                    v-if="qLang === 'dual'"
                    v-model="opt.optionTextSecondary"
                    :placeholder="
                      isFillBlank
                        ? 'Answer (Hindi) - Optional'
                        : `Option ${idx + 1} (Hindi) - Optional`
                    "
                    variant="outlined"
                    density="compact"
                    hide-details
                    :readonly="qType === 'true_false'"
                  />
                </div>

                <v-btn
                  v-if="qOptions.length > (isFillBlank ? 1 : 2) && qType !== 'true_false'"
                  icon="mdi-close"
                  size="small"
                  variant="text"
                  color="error"
                  class="mt-1"
                  title="Remove Option"
                  @click="removeOption(idx)"
                />
              </div>

              <div v-if="qType !== 'true_false'">
                <v-btn
                  size="small"
                  variant="tonal"
                  color="primary"
                  prepend-icon="mdi-plus"
                  @click="addOption"
                >
                  {{ isFillBlank ? "Add Answer" : "Add Option" }}
                </v-btn>
              </div>
            </div>
          </div>

          <!-- Marks & Explanation Row -->
          <v-row dense>
            <v-col cols="6" sm="2">
              <v-text-field
                v-model="qMarks"
                type="number"
                label="Marks *"
                variant="outlined"
                density="compact"
                hide-details
              />
            </v-col>
            <v-col cols="6" sm="2">
              <v-text-field
                v-model="qNegMarks"
                type="number"
                label="Negative Marks"
                variant="outlined"
                density="compact"
                hide-details
              />
            </v-col>
            <v-col cols="12" sm="8">
              <v-text-field
                v-model="qExplanation"
                label="Explanation (Optional)"
                placeholder="Why this answer is correct..."
                variant="outlined"
                density="compact"
                hide-details
              />
            </v-col>
          </v-row>
        </div>
      </v-card-text>

      <v-card-actions class="border-t px-4 py-3 d-flex justify-space-between">
        <v-btn variant="text" prepend-icon="mdi-close" @click="emit('update:modelValue', false)">
          Cancel
        </v-btn>
        <v-btn
          color="primary"
          variant="flat"
          :prepend-icon="isEdit ? 'mdi-content-save' : 'mdi-plus-circle'"
          :loading="saving"
          @click="handleSave"
        >
          {{ isEdit ? "Update Question" : "Save Question" }}
        </v-btn>
      </v-card-actions>
    </v-card>
  </v-dialog>
</template>

<style scoped>
.ims-modal-card {
  background-color: rgb(var(--v-theme-surface)) !important;
  border: 1px solid rgba(var(--v-border-color), 0.25);
}

.ims-content-box {
  border: 1px solid rgba(var(--v-border-color), 0.2);
  border-radius: 4px;
  padding: 12px 14px;
  background-color: rgba(var(--v-theme-on-surface), 0.02);
}
</style>
