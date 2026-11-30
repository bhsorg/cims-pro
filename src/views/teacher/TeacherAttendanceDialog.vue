<script setup lang="ts">
import { ref, computed, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { useAuthStore } from "../../stores/auth";
import { useTeacherDb, todayIso, isoToDmy } from "../../composables/useTeacherDb";

interface MetaOption {
  id: number;
  title: string;
}

const props = defineProps<{ modelValue: boolean }>();
const emit = defineEmits<{ (e: "update:modelValue", value: boolean): void }>();

const authStore = useAuthStore();
const { setupStore, students, getDbPath, fetchStudents } = useTeacherDb();

const contextType = ref<"all" | "course" | "theory" | "practical">("all");
const selectedContextId = ref<number | null>(null);
const courses = ref<MetaOption[]>([]);
const theories = ref<MetaOption[]>([]);
const practicals = ref<MetaOption[]>([]);

const attDate = ref(todayIso());
const search = ref("");
const attMap = ref<Record<number, { status: string; remarks: string }>>({});
const loading = ref(false);
const saving = ref(false);
const errorMsg = ref("");
const statusMsg = ref("");

const contextItems = computed(() => {
  if (contextType.value === "course") return courses.value;
  if (contextType.value === "theory") return theories.value;
  if (contextType.value === "practical") return practicals.value;
  return [];
});

const filteredStudents = computed(() => {
  const q = search.value.trim().toLowerCase();
  return students.value.filter((s) => {
    if (contextType.value === "course" && selectedContextId.value && s.course_id !== selectedContextId.value) {
      return false;
    }
    if (contextType.value === "theory" && selectedContextId.value && s.theory_id !== selectedContextId.value) {
      return false;
    }
    if (contextType.value === "practical" && selectedContextId.value && s.practical_id !== selectedContextId.value) {
      return false;
    }
    if (!q) return true;
    return (
      s.full_name.toLowerCase().includes(q) ||
      s.student_code.toLowerCase().includes(q) ||
      s.course_name.toLowerCase().includes(q)
    );
  });
});

const statusCounts = computed(() => {
  const counts = { Present: 0, Absent: 0, Late: 0, Leave: 0 };
  for (const s of filteredStudents.value) {
    const st = attMap.value[s.id]?.status || "Present";
    if (st in counts) counts[st as keyof typeof counts] += 1;
  }
  return counts;
});

function markAll(status: string) {
  for (const s of filteredStudents.value) {
    if (!attMap.value[s.id]) {
      attMap.value[s.id] = { status, remarks: "" };
    } else {
      attMap.value[s.id].status = status;
    }
  }
}

async function loadAttendance() {
  loading.value = true;
  errorMsg.value = "";
  statusMsg.value = "";
  try {
    const [meta] = await Promise.all([
      invoke<{ courses: MetaOption[]; theories: MetaOption[]; practicals: MetaOption[] }>(
        "teacher_get_meta",
        { dbType: setupStore.dbType, dbPath: getDbPath() }
      ),
      fetchStudents(),
    ]);
    courses.value = meta.courses || [];
    theories.value = meta.theories || [];
    practicals.value = meta.practicals || [];
    await loadForDate();
  } catch (err: any) {
    errorMsg.value = typeof err === "string" ? err : err?.message || "Failed to load attendance.";
  } finally {
    loading.value = false;
  }
}

async function loadForDate() {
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
    // ignore if empty
  }
  attMap.value = map;
}

async function saveAttendance() {
  if (!filteredStudents.value.length) return;
  saving.value = true;
  errorMsg.value = "";
  statusMsg.value = "";
  try {
    const entries = filteredStudents.value.map((s) => ({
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

watch(contextType, () => {
  selectedContextId.value = null;
});

watch(
  () => props.modelValue,
  (open) => {
    if (open) void loadAttendance();
  }
);
</script>

<template>
  <v-dialog
    :model-value="modelValue"
    max-width="960px"
    scrollable
    :transition="false"
    @update:model-value="emit('update:modelValue', $event)"
  >
    <v-card>
      <v-card-title class="d-flex align-center justify-space-between py-3 px-4 border-b">
        <div class="d-flex align-center">
          <v-icon color="primary" class="mr-2">mdi-calendar-check-outline</v-icon>
          <span class="text-subtitle-1 font-weight-bold">Institute Attendance</span>
        </div>
        <v-btn icon variant="text" size="small" @click="emit('update:modelValue', false)">
          <v-icon>mdi-close</v-icon>
        </v-btn>
      </v-card-title>

      <v-card-text class="pa-4" style="max-height: 70vh">
        <v-alert v-if="errorMsg" type="error" density="compact" variant="tonal" class="mb-3">
          {{ errorMsg }}
        </v-alert>
        <v-alert v-if="statusMsg" type="success" density="compact" variant="tonal" class="mb-3">
          {{ statusMsg }}
        </v-alert>

        <v-row dense class="mb-2 align-center">
          <v-col cols="12" sm="3">
            <v-select
              v-model="contextType"
              :items="[
                { title: 'All Students', value: 'all' },
                { title: 'By Course', value: 'course' },
                { title: 'By Theory', value: 'theory' },
                { title: 'By Practical', value: 'practical' },
              ]"
              label="Filter Mode"
              density="compact"
              variant="outlined"
              hide-details
            />
          </v-col>
          <v-col v-if="contextType !== 'all'" cols="12" sm="3">
            <v-select
              v-model="selectedContextId"
              :items="contextItems"
              item-title="title"
              item-value="id"
              :label="`Select ${contextType}`"
              density="compact"
              variant="outlined"
              clearable
              hide-details
            />
          </v-col>
          <v-col cols="12" sm="3">
            <v-text-field
              v-model="attDate"
              type="date"
              :label="`Date (${isoToDmy(attDate)})`"
              density="compact"
              variant="outlined"
              hide-details
              @change="loadForDate"
            />
          </v-col>
          <v-col cols="12" :sm="contextType === 'all' ? 6 : 3">
            <v-text-field
              v-model="search"
              label="Search student / Roll No."
              prepend-inner-icon="mdi-magnify"
              density="compact"
              variant="outlined"
              hide-details
              clearable
            />
          </v-col>
        </v-row>

        <div class="d-flex flex-wrap align-center justify-space-between ga-2 mb-3">
          <div class="d-flex ga-2 text-caption">
            <v-chip size="small" color="success" variant="tonal">Present: {{ statusCounts.Present }}</v-chip>
            <v-chip size="small" color="error" variant="tonal">Absent: {{ statusCounts.Absent }}</v-chip>
            <v-chip size="small" color="warning" variant="tonal">Late: {{ statusCounts.Late }}</v-chip>
            <v-chip size="small" color="info" variant="tonal">Leave: {{ statusCounts.Leave }}</v-chip>
          </div>
          <div class="d-flex ga-2">
            <v-btn size="x-small" variant="tonal" color="success" @click="markAll('Present')">
              Mark All Present
            </v-btn>
            <v-btn size="x-small" variant="tonal" color="error" @click="markAll('Absent')">
              Mark All Absent
            </v-btn>
          </div>
        </div>

        <div v-if="loading" class="text-center py-8">
          <v-progress-circular indeterminate color="primary" />
        </div>

        <v-table v-else density="compact" fixed-header height="340px" class="border rounded">
          <thead>
            <tr>
              <th>Roll No.</th>
              <th>Student Name</th>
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
                  placeholder="Remarks"
                  density="compact"
                  variant="outlined"
                  hide-details
                />
              </td>
            </tr>
          </tbody>
        </v-table>
      </v-card-text>

      <v-card-actions class="border-t px-4 py-3 d-flex justify-space-between">
        <v-btn variant="text" prepend-icon="mdi-close" @click="emit('update:modelValue', false)">
          Close
        </v-btn>
        <v-btn
          color="primary"
          variant="flat"
          prepend-icon="mdi-content-save"
          :loading="saving"
          @click="saveAttendance"
        >
          Save Attendance ({{ filteredStudents.length }})
        </v-btn>
      </v-card-actions>
    </v-card>
  </v-dialog>
</template>
