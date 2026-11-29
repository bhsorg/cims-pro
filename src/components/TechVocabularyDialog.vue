<script setup lang="ts">
import { ref, computed, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { useSetupStore } from "../stores/setup";

const props = defineProps<{
  modelValue: boolean;
}>();

const emit = defineEmits<{
  (e: "update:modelValue", val: boolean): void;
}>();

interface VocabItem {
  id: number;
  word: string;
  hindi_meaning: string;
  description_en: string;
  description_hi: string;
  category: string;
}

const setupStore = useSetupStore();
const loading = ref(false);
const errorMsg = ref("");
const search = ref("");
const selectedCategory = ref("All");
const categories = ref<string[]>([]);
const items = ref<VocabItem[]>([]);
const total = ref(0);
const page = ref(1);
const pageSize = 40;

const totalPages = computed(() => Math.max(1, Math.ceil(total.value / pageSize)));

const categoryOptions = computed(() => ["All", ...categories.value]);

async function fetchVocabulary() {
  loading.value = true;
  errorMsg.value = "";
  try {
    const dbPath = setupStore.dbType === "sqlite" ? setupStore.sqlitePath : "";
    const res = await invoke<{
      total: number;
      items: VocabItem[];
      categories?: string[];
    }>("get_tech_vocabulary", {
      dbType: setupStore.dbType,
      dbPath,
      search: search.value.trim() || null,
      category: selectedCategory.value === "All" ? null : selectedCategory.value,
      limit: pageSize,
      offset: (page.value - 1) * pageSize,
    });
    total.value = res.total || 0;
    items.value = res.items || [];
    if (res.categories && res.categories.length > 0) {
      categories.value = res.categories;
    }
  } catch (err: any) {
    errorMsg.value = typeof err === "string" ? err : "Failed to load vocabulary";
  } finally {
    loading.value = false;
  }
}

let searchTimer: ReturnType<typeof setTimeout> | null = null;
function onSearchInput() {
  if (searchTimer) clearTimeout(searchTimer);
  searchTimer = setTimeout(() => {
    page.value = 1;
    void fetchVocabulary();
  }, 250);
}

function onCategoryChange() {
  page.value = 1;
  void fetchVocabulary();
}

function goPage(next: number) {
  if (next < 1 || next > totalPages.value) return;
  page.value = next;
  void fetchVocabulary();
}

watch(
  () => props.modelValue,
  (open) => {
    if (open) {
      page.value = 1;
      void fetchVocabulary();
    }
  }
);
</script>

<template>
  <v-dialog
    :model-value="modelValue"
    max-width="840px"
    scrollable
    :transition="false"
    @update:model-value="emit('update:modelValue', $event)"
  >
    <v-card color="surface" class="border d-flex flex-column" rounded="sm" style="max-height: 85vh;">
      <v-card-title class="d-flex align-center justify-space-between border-b px-4 py-2 flex-shrink-0">
        <div class="d-flex align-center ga-2">
          <v-icon color="primary" size="20">mdi-book-alphabet</v-icon>
          <span class="text-subtitle-1 font-weight-bold">Tech Vocabulary (English &amp; Hindi)</span>
          <v-chip size="x-small" color="primary" variant="tonal" label>
            {{ total }} Words
          </v-chip>
        </div>
        <v-btn icon variant="text" size="x-small" @click="emit('update:modelValue', false)">
          <v-icon size="18">mdi-close</v-icon>
        </v-btn>
      </v-card-title>

      <v-card-text class="pa-3" style="overflow: hidden;">
        <div class="d-flex flex-wrap ga-2 mb-2">
          <v-text-field
            v-model="search"
            density="compact"
            variant="outlined"
            placeholder="Search word, Hindi meaning, or description..."
            prepend-inner-icon="mdi-magnify"
            hide-details
            clearable
            class="flex-grow-1"
            style="min-width: 220px;"
            @input="onSearchInput"
            @click:clear="search = ''; page = 1; fetchVocabulary()"
          />
          <v-select
            v-model="selectedCategory"
            :items="categoryOptions"
            density="compact"
            variant="outlined"
            label="Category"
            hide-details
            style="max-width: 210px; min-width: 160px;"
            @update:model-value="onCategoryChange"
          />
        </div>

        <v-alert v-if="errorMsg" type="error" variant="tonal" density="compact" class="mb-2">
          {{ errorMsg }}
        </v-alert>

        <div v-if="loading && items.length === 0" class="text-center py-8">
          <v-progress-circular indeterminate color="primary" />
        </div>

        <v-table
          v-else
          density="compact"
          fixed-header
          height="360px"
          class="slim-history-table border rounded bg-transparent"
        >
          <thead>
            <tr>
              <th class="text-left font-weight-bold text-medium-emphasis">Word</th>
              <th class="text-left font-weight-bold text-medium-emphasis">Hindi Meaning</th>
              <th class="text-left font-weight-bold text-medium-emphasis">Category</th>
              <th class="text-left font-weight-bold text-medium-emphasis">Description</th>
            </tr>
          </thead>
          <tbody>
            <tr v-if="!items.length">
              <td colspan="4" class="text-center py-6 text-medium-emphasis">
                No vocabulary entries found.
              </td>
            </tr>
            <tr v-for="item in items" :key="item.id">
              <td class="font-weight-bold text-primary">{{ item.word }}</td>
              <td class="font-weight-medium">{{ item.hindi_meaning || "-" }}</td>
              <td>
                <v-chip size="x-small" variant="tonal" label>{{ item.category || "General" }}</v-chip>
              </td>
              <td style="white-space: normal; min-width: 240px;">
                {{ item.description_en || item.description_hi || "-" }}
              </td>
            </tr>
          </tbody>
        </v-table>

        <div class="d-flex align-center justify-space-between mt-2 px-1">
          <span class="text-caption text-medium-emphasis">
            Page {{ page }} of {{ totalPages }} ({{ total }} words)
          </span>
          <div class="d-flex align-center ga-1">
            <v-btn
              icon="mdi-chevron-left"
              variant="text"
              size="x-small"
              :disabled="page <= 1"
              @click="goPage(page - 1)"
            />
            <v-btn
              icon="mdi-chevron-right"
              variant="text"
              size="x-small"
              :disabled="page >= totalPages"
              @click="goPage(page + 1)"
            />
          </div>
        </div>
      </v-card-text>

      <v-card-actions class="d-flex justify-space-between border-t px-3 py-2">
        <v-btn size="small" variant="text" prepend-icon="mdi-close" @click="emit('update:modelValue', false)">
          Close
        </v-btn>
        <v-btn size="small" color="primary" variant="flat" prepend-icon="mdi-refresh" :loading="loading" @click="fetchVocabulary">
          Refresh
        </v-btn>
      </v-card-actions>
    </v-card>
  </v-dialog>
</template>
