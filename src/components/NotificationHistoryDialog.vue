<script setup lang="ts">
import { ref, computed } from "vue";

export interface NotificationHistoryItem {
  id: number;
  title: string;
  body: string;
  created_at?: string | null;
  is_read?: boolean | number;
}

const props = defineProps<{
  modelValue: boolean;
  items: NotificationHistoryItem[];
}>();

const emit = defineEmits<{
  (e: "update:modelValue", val: boolean): void;
  (e: "select", item: NotificationHistoryItem): void;
  (e: "clearAll"): void;
}>();

const search = ref("");
const filterMode = ref<"all" | "unread">("all");

const unreadCount = computed(() =>
  props.items.filter((x) => !x.is_read).length
);

const filteredItems = computed(() => {
  const q = search.value.trim().toLowerCase();
  return props.items.filter((item) => {
    if (filterMode.value === "unread" && item.is_read) return false;
    if (!q) return true;
    return (
      (item.title || "").toLowerCase().includes(q) ||
      (item.body || "").toLowerCase().includes(q) ||
      (item.created_at || "").toLowerCase().includes(q)
    );
  });
});

function formatDateView(raw?: string | null): string {
  if (!raw) return "N/A";
  const parts = raw.trim().split(" ");
  const datePart = parts[0];
  const d = datePart.split("-");
  const formattedDate = d.length === 3 ? `${d[2]}-${d[1]}-${d[0]}` : datePart;
  return parts[1] ? `${formattedDate} ${parts[1].slice(0, 5)}` : formattedDate;
}
</script>

<template>
  <v-dialog
    :model-value="modelValue"
    max-width="640px"
    scrollable
    :transition="false"
    @update:model-value="emit('update:modelValue', $event)"
  >
    <v-card color="surface" class="border d-flex flex-column" rounded="sm" style="max-height: 82vh;">
      <!-- Header -->
      <v-card-title class="d-flex align-center justify-space-between border-b px-4 py-2 flex-shrink-0">
        <div class="d-flex align-center ga-2">
          <v-icon color="primary" size="20">mdi-bell-ring-outline</v-icon>
          <span class="text-subtitle-1 font-weight-bold">Notification History</span>
          <v-chip v-if="unreadCount > 0" size="x-small" color="primary" variant="flat" label>
            {{ unreadCount }} Unread
          </v-chip>
        </div>
        <v-btn icon variant="text" size="x-small" @click="emit('update:modelValue', false)">
          <v-icon size="18">mdi-close</v-icon>
        </v-btn>
      </v-card-title>

      <!-- Search & Filter Bar -->
      <div class="px-3 pt-3 pb-2 border-b d-flex flex-wrap align-center ga-2 flex-shrink-0">
        <v-text-field
          v-model="search"
          density="compact"
          variant="outlined"
          placeholder="Search notifications..."
          prepend-inner-icon="mdi-magnify"
          hide-details
          clearable
          class="flex-grow-1"
          style="min-width: 180px;"
        />
        <div class="d-flex ga-1">
          <v-btn
            size="small"
            :variant="filterMode === 'all' ? 'flat' : 'outlined'"
            :color="filterMode === 'all' ? 'primary' : undefined"
            @click="filterMode = 'all'"
          >
            All ({{ items.length }})
          </v-btn>
          <v-btn
            size="small"
            :variant="filterMode === 'unread' ? 'flat' : 'outlined'"
            :color="filterMode === 'unread' ? 'primary' : undefined"
            @click="filterMode = 'unread'"
          >
            Unread ({{ unreadCount }})
          </v-btn>
        </div>
      </div>

      <!-- Notification List -->
      <v-card-text class="pa-3" style="max-height: 400px; overflow-y: auto;">
        <div v-if="!filteredItems.length" class="text-center py-8 text-medium-emphasis text-body-2">
          <v-icon icon="mdi-bell-off-outline" size="28" class="mb-2 d-block mx-auto opacity-60" />
          No notifications found.
        </div>

        <div v-else class="d-flex flex-column ga-2">
          <div
            v-for="hn in filteredItems"
            :key="hn.id"
            class="notif-history-card border rounded-sm pa-3"
            :class="{ 'notif-unread border-primary': !hn.is_read }"
            @click="emit('select', hn)"
          >
            <div class="d-flex align-start justify-space-between ga-2 mb-1">
              <div class="d-flex align-center ga-2 min-w-0">
                <v-icon
                  :icon="hn.is_read ? 'mdi-bell-outline' : 'mdi-bell-badge-outline'"
                  :color="!hn.is_read ? 'primary' : 'medium-emphasis'"
                  size="18"
                />
                <span class="text-subtitle-2 font-weight-bold text-truncate" :class="{ 'text-primary': !hn.is_read }">
                  {{ hn.title }}
                </span>
              </div>
              <div class="d-flex align-center ga-2 flex-shrink-0">
                <v-chip v-if="!hn.is_read" size="x-small" color="primary" variant="tonal" label>
                  New
                </v-chip>
                <span class="text-caption text-medium-emphasis">
                  {{ formatDateView(hn.created_at) }}
                </span>
              </div>
            </div>
            <div class="text-body-2 notif-body-preview">
              {{ hn.body }}
            </div>
          </div>
        </div>
      </v-card-text>

      <!-- Footer -->
      <v-card-actions class="d-flex justify-space-between border-t px-3 py-2 flex-shrink-0">
        <v-btn
          size="small"
          color="error"
          variant="text"
          prepend-icon="mdi-delete-sweep"
          :disabled="!items.length"
          @click="emit('clearAll')"
        >
          Clear All
        </v-btn>
        <v-btn
          size="small"
          color="primary"
          variant="flat"
          prepend-icon="mdi-close"
          @click="emit('update:modelValue', false)"
        >
          Close
        </v-btn>
      </v-card-actions>
    </v-card>
  </v-dialog>
</template>

<style scoped>
.notif-history-card {
  cursor: pointer;
}

.notif-history-card:hover {
  background-color: rgba(128, 128, 128, 0.08);
}

.notif-unread {
  background-color: rgba(var(--v-theme-primary), 0.06);
}

.notif-body-preview {
  white-space: pre-wrap;
  line-height: 1.45;
  padding-left: 26px;
}
</style>
