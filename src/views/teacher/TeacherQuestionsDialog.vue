<script setup lang="ts">
import { ref, computed, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { useTeacherDb } from "../../composables/useTeacherDb";
import TeacherQuestionFormDialog from "./TeacherQuestionFormDialog.vue";

interface MetaOption {
  id: number;
  title: string;
}

interface QuestionItem {
  id: number;
  question_type: string;
  question_language: string;
  difficulty_level: string;
  question_text: string;
  question_text_secondary: string;
  default_marks: number;
  negative_marks: number;
}

const props = defineProps<{ modelValue: boolean }>();
const emit = defineEmits<{ (e: "update:modelValue", value: boolean): void }>();

const { setupStore, getDbPath } = useTeacherDb();

const questions = ref<QuestionItem[]>([]);
const courses = ref<MetaOption[]>([]);
const departments = ref<MetaOption[]>([]);
const syllabusList = ref<MetaOption[]>([]);

const search = ref("");
const filterType = ref<string>("all");
const filterDifficulty = ref<string>("all");

const formOpen = ref(false);
const editQuestionId = ref<number | null>(null);

const loading = ref(false);
const errorMsg = ref("");
const statusMsg = ref("");

const filteredQuestions = computed(() => {
  const q = search.value.trim().toLowerCase();
  return questions.value.filter((item) => {
    if (filterType.value !== "all" && item.question_type !== filterType.value) return false;
    if (filterDifficulty.value !== "all" && item.difficulty_level !== filterDifficulty.value) return false;
    if (!q) return true;
    return (
      item.question_text.toLowerCase().includes(q) ||
      item.question_text_secondary.toLowerCase().includes(q) ||
      String(item.id).includes(q)
    );
  });
});

const stats = computed(() => ({
  total: questions.value.length,
  easy: questions.value.filter((q) => q.difficulty_level === "easy").length,
  medium: questions.value.filter((q) => q.difficulty_level === "medium").length,
  hard: questions.value.filter((q) => q.difficulty_level === "hard").length,
}));

function formatType(t: string): string {
  const map: Record<string, string> = {
    single_choice: "Single Choice",
    multiple_choice: "Multiple Choice",
    true_false: "True / False",
    fill_in_blank: "Fill Blank",
    subjective: "Subjective",
    mcq: "MCQ",
  };
  return map[t] || t;
}

async function loadData() {
  loading.value = true;
  errorMsg.value = "";
  try {
    const [qData, meta] = await Promise.all([
      invoke<QuestionItem[]>("teacher_get_questions", {
        dbType: setupStore.dbType,
        dbPath: getDbPath(),
      }),
      invoke<{ courses: MetaOption[]; departments: MetaOption[]; syllabus: MetaOption[] }>(
        "teacher_get_meta",
        { dbType: setupStore.dbType, dbPath: getDbPath() }
      ),
    ]);
    questions.value = qData;
    courses.value = meta.courses || [];
    departments.value = meta.departments || [];
    syllabusList.value = meta.syllabus || [];
  } catch (err: any) {
    errorMsg.value = typeof err === "string" ? err : err?.message || "Failed to load questions.";
  } finally {
    loading.value = false;
  }
}

function openCreate() {
  editQuestionId.value = null;
  formOpen.value = true;
}

function openEdit(id: number) {
  editQuestionId.value = id;
  formOpen.value = true;
}

async function deleteQuestion(id: number) {
  errorMsg.value = "";
  statusMsg.value = "";
  try {
    await invoke("teacher_delete_question", {
      dbType: setupStore.dbType,
      dbPath: getDbPath(),
      questionId: id,
    });
    statusMsg.value = `Question #${id} removed.`;
    await loadData();
  } catch (err: any) {
    errorMsg.value = typeof err === "string" ? err : err?.message || "Failed to delete question.";
  }
}

async function onFormSaved() {
  statusMsg.value = editQuestionId.value
    ? "Question updated successfully."
    : "Question added to Question Bank.";
  await loadData();
}

watch(
  () => props.modelValue,
  (open) => {
    if (open) {
      statusMsg.value = "";
      void loadData();
    }
  }
);
</script>

<template>
  <v-dialog
    :model-value="modelValue"
    width="100vw"
    max-width="100vw"
    :scrim="false"
    persistent
    content-class="qb-window-above-taskbar"
    :transition="false"
    @update:model-value="emit('update:modelValue', $event)"
  >
    <v-card rounded="0" elevation="0" class="qb-shell d-flex flex-column fill-height">
      <!-- Windows-style App Title Bar -->
      <div class="qb-titlebar d-flex align-center justify-space-between px-4 py-2 border-b">
        <div class="d-flex align-center ga-3">
          <v-avatar size="28" color="primary" variant="tonal" rounded="sm">
            <v-icon size="18">mdi-help-box-multiple-outline</v-icon>
          </v-avatar>
          <div>
            <div class="text-subtitle-2 font-weight-bold lh-sm">Institute Question Bank</div>
            <div class="text-caption text-medium-emphasis">
              Manage questions, options &amp; syllabus mapping
            </div>
          </div>
        </div>

        <div class="d-flex align-center ga-2">
          <v-chip size="small" variant="tonal" color="primary">Total: {{ stats.total }}</v-chip>
          <v-chip size="small" variant="tonal" color="success">Easy: {{ stats.easy }}</v-chip>
          <v-chip size="small" variant="tonal" color="warning">Medium: {{ stats.medium }}</v-chip>
          <v-chip size="small" variant="tonal" color="error">Hard: {{ stats.hard }}</v-chip>
          <v-divider vertical class="mx-1" />
          <v-btn
            size="small"
            color="primary"
            variant="flat"
            prepend-icon="mdi-plus"
            @click="openCreate"
          >
            New Question
          </v-btn>
          <v-btn
            icon
            variant="text"
            size="small"
            title="Close Window"
            @click="emit('update:modelValue', false)"
          >
            <v-icon>mdi-close</v-icon>
          </v-btn>
        </div>
      </div>

      <!-- Filter Toolbar -->
      <div class="qb-toolbar px-4 py-2 border-b d-flex flex-wrap align-center ga-3">
        <v-text-field
          v-model="search"
          placeholder="Search question (English / Hindi / #ID)..."
          prepend-inner-icon="mdi-magnify"
          variant="outlined"
          density="compact"
          hide-details
          clearable
          style="max-width: 360px"
        />
        <v-select
          v-model="filterType"
          :items="[
            { title: 'All Types', value: 'all' },
            { title: 'Single Choice', value: 'single_choice' },
            { title: 'Multiple Choice', value: 'multiple_choice' },
            { title: 'True / False', value: 'true_false' },
            { title: 'Fill in the Blank', value: 'fill_in_blank' },
            { title: 'Subjective', value: 'subjective' },
          ]"
          variant="outlined"
          density="compact"
          hide-details
          style="max-width: 185px"
        />
        <v-select
          v-model="filterDifficulty"
          :items="[
            { title: 'All Difficulty', value: 'all' },
            { title: 'Easy', value: 'easy' },
            { title: 'Medium', value: 'medium' },
            { title: 'Hard', value: 'hard' },
          ]"
          variant="outlined"
          density="compact"
          hide-details
          style="max-width: 165px"
        />
        <v-spacer />
        <v-btn
          size="small"
          variant="outlined"
          prepend-icon="mdi-refresh"
          :loading="loading"
          @click="loadData"
        >
          Refresh
        </v-btn>
      </div>

      <!-- Question List Body -->
      <v-card-text class="pa-4 flex-grow-1 overflow-y-auto">
        <v-alert v-if="errorMsg" type="error" density="compact" variant="tonal" class="mb-3">
          {{ errorMsg }}
        </v-alert>
        <v-alert v-if="statusMsg" type="success" density="compact" variant="tonal" class="mb-3">
          {{ statusMsg }}
        </v-alert>

        <div v-if="loading" class="text-center py-12">
          <v-progress-circular indeterminate color="primary" />
        </div>

        <v-table v-else density="comfortable" fixed-header class="qb-table border rounded">
          <thead>
            <tr>
              <th style="width: 72px">ID</th>
              <th>Question</th>
              <th style="width: 140px">Type</th>
              <th style="width: 105px">Language</th>
              <th style="width: 105px">Difficulty</th>
              <th style="width: 95px">Marks</th>
              <th style="width: 110px" class="text-right">Actions</th>
            </tr>
          </thead>
          <tbody>
            <tr v-if="!filteredQuestions.length">
              <td colspan="7" class="text-center py-10 text-medium-emphasis">
                No questions found. Click "New Question" to create one.
              </td>
            </tr>
            <tr v-for="q in filteredQuestions" :key="q.id" class="qb-row">
              <td class="text-caption font-weight-bold text-primary">#{{ q.id }}</td>
              <td class="py-2">
                <div class="text-body-2 font-weight-medium">{{ q.question_text }}</div>
                <div v-if="q.question_text_secondary" class="text-caption text-medium-emphasis mt-1">
                  {{ q.question_text_secondary }}
                </div>
              </td>
              <td>
                <v-chip size="x-small" variant="outlined">{{ formatType(q.question_type) }}</v-chip>
              </td>
              <td class="text-caption text-capitalize">{{ q.question_language }}</td>
              <td>
                <v-chip
                  size="x-small"
                  variant="tonal"
                  :color="
                    q.difficulty_level === 'hard'
                      ? 'error'
                      : q.difficulty_level === 'easy'
                        ? 'success'
                        : 'warning'
                  "
                >
                  {{ q.difficulty_level }}
                </v-chip>
              </td>
              <td class="text-caption font-weight-bold">
                +{{ q.default_marks }}
                <span v-if="q.negative_marks > 0" class="text-error"> / -{{ q.negative_marks }}</span>
              </td>
              <td class="text-right">
                <v-btn
                  icon="mdi-pencil-outline"
                  size="x-small"
                  variant="tonal"
                  color="primary"
                  class="mr-1"
                  title="Edit Question"
                  @click="openEdit(q.id)"
                />
                <v-btn
                  icon="mdi-delete-outline"
                  size="x-small"
                  variant="tonal"
                  color="error"
                  title="Delete Question"
                  @click="deleteQuestion(q.id)"
                />
              </td>
            </tr>
          </tbody>
        </v-table>
      </v-card-text>

      <!-- Footer -->
      <v-card-actions class="border-t px-4 py-2 d-flex justify-space-between">
        <v-btn variant="text" prepend-icon="mdi-close" @click="emit('update:modelValue', false)">
          Close
        </v-btn>
        <v-btn color="primary" variant="flat" prepend-icon="mdi-plus" @click="openCreate">
          New Question
        </v-btn>
      </v-card-actions>
    </v-card>

    <!-- Nested Create / Edit Modal -->
    <TeacherQuestionFormDialog
      v-model="formOpen"
      :question-id="editQuestionId"
      :courses="courses"
      :departments="departments"
      :syllabus-list="syllabusList"
      @saved="onFormSaved"
    />
  </v-dialog>
</template>

<style scoped>
.qb-shell {
  background-color: rgb(var(--v-theme-surface)) !important;
  opacity: 1 !important;
  border-bottom: 1px solid rgba(var(--v-border-color), 0.22);
}

.qb-titlebar {
  background-color: rgb(var(--v-theme-surface)) !important;
}

.qb-toolbar {
  background-color: rgba(var(--v-theme-on-surface), 0.02);
}

.qb-row:hover {
  background-color: rgba(var(--v-theme-primary), 0.06);
}

.lh-sm {
  line-height: 1.2;
}
</style>

<style>
.qb-window-above-taskbar {
  position: fixed !important;
  top: 0 !important;
  left: 0 !important;
  right: 0 !important;
  width: 100vw !important;
  max-width: 100vw !important;
  height: calc(100vh - 52px) !important;
  max-height: calc(100vh - 52px) !important;
  margin: 0 !important;
  border-radius: 0 !important;
  box-shadow: none !important;
}
</style>
