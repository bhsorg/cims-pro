<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { useSetupStore } from "../stores/setup";

defineProps<{
  isDark: boolean;
}>();

interface PersonalityHighlight {
  name: string;
  name_en: string;
  birth: string;
  place: string;
  field: string;
  company: string;
  contribution: string;
  wiki_id: string;
}

interface BusinessHighlight {
  bussiness_name: string;
  address: string;
  contact_person?: string;
  phone: string;
  email: string;
  center_code?: string;
}

interface QuoteHighlight {
  quote: string;
  author: string;
  category: string;
}

const setupStore = useSetupStore();
const mode = ref<"personality" | "business" | null>(null);
const personality = ref<PersonalityHighlight | null>(null);
const business = ref<BusinessHighlight | null>(null);
const hourlyQuote = ref<QuoteHighlight | null>(null);

let lastHour = new Date().getHours();
let hourCheckTimer: ReturnType<typeof setInterval> | null = null;

const personalityInitials = computed(() => {
  const src = (personality.value?.name_en || personality.value?.name || "TL").trim();
  const parts = src.split(/\s+/).filter(Boolean);
  if (parts.length >= 2) {
    return (parts[0][0] + parts[1][0]).toUpperCase();
  }
  return src.slice(0, 2).toUpperCase();
});

const currentHourSlotLabel = computed(() => {
  const h = new Date().getHours();
  const ampm = h >= 12 ? "PM" : "AM";
  const h12 = h % 12 === 0 ? 12 : h % 12;
  return `${String(h12).padStart(2, "0")}:00 ${ampm}`;
});

async function loadHighlight() {
  try {
    const dbPath = setupStore.dbType === "sqlite" ? setupStore.sqlitePath : "";
    const res = await invoke<{
      mode: "personality" | "business";
      personality?: PersonalityHighlight;
      business?: BusinessHighlight;
      quote?: QuoteHighlight | null;
    }>("get_desktop_highlight", {
      dbType: setupStore.dbType,
      dbPath,
    });
    mode.value = res.mode;
    personality.value = res.personality ?? null;
    business.value = res.business ?? null;
    hourlyQuote.value = res.quote ?? null;
  } catch (err) {
    console.error("Failed to load desktop highlight:", err);
  }
}

onMounted(() => {
  void loadHighlight();
  // Auto-refresh quote whenever the hour changes
  hourCheckTimer = setInterval(() => {
    const currentHour = new Date().getHours();
    if (currentHour !== lastHour) {
      lastHour = currentHour;
      void loadHighlight();
    }
  }, 60_000);
});

onUnmounted(() => {
  if (hourCheckTimer) clearInterval(hourCheckTimer);
});
</script>

<template>
  <div v-if="mode || hourlyQuote" class="desktop-highlight-stack" @click.stop>
    <!-- Primary Card: Tech Legend Birthday OR Institute Business Detail -->
    <v-card
      v-if="mode"
      class="highlight-card border"
      :class="isDark ? 'highlight-dark' : 'highlight-light'"
      rounded="sm"
      elevation="0"
    >
      <!-- Tech Personality Birthday Today -->
      <template v-if="mode === 'personality' && personality">
        <div class="d-flex align-center justify-space-between mb-2">
          <v-chip size="x-small" color="primary" variant="flat" prepend-icon="mdi-cake-variant" label>
            Today's Tech Legend
          </v-chip>
          <v-chip v-if="personality.wiki_id" size="x-small" color="primary" variant="tonal" label>
            {{ personality.wiki_id }}
          </v-chip>
        </div>

        <div class="d-flex align-center ga-3 mb-2">
          <div class="legend-avatar bg-primary text-white">
            {{ personalityInitials }}
          </div>
          <div style="min-width: 0;">
            <div class="text-subtitle-2 font-weight-bold text-truncate">
              {{ personality.name }}
            </div>
            <div v-if="personality.name_en" class="text-caption opacity-75 text-truncate">
              {{ personality.name_en }}
            </div>
          </div>
        </div>

        <div class="d-flex flex-wrap ga-2 mb-2 text-caption opacity-85">
          <span class="d-inline-flex align-center">
            <v-icon icon="mdi-calendar-star" size="13" color="primary" class="mr-1" />
            {{ personality.birth }}
          </span>
          <span v-if="personality.company" class="d-inline-flex align-center">
            <v-icon icon="mdi-office-building-outline" size="13" color="primary" class="mr-1" />
            {{ personality.company }}
          </span>
        </div>

        <div v-if="personality.field" class="mb-2">
          <v-chip size="x-small" variant="outlined" color="primary" label>
            {{ personality.field }}
          </v-chip>
        </div>

        <div v-if="personality.contribution" class="highlight-bio-box text-caption opacity-90">
          {{ personality.contribution }}
        </div>
      </template>

      <!-- Business Detail Fallback -->
      <template v-else-if="business">
        <div class="d-flex align-center ga-3 mb-2 pb-2 border-b">
          <div class="biz-emblem">
            <v-icon icon="mdi-school-outline" size="20" color="primary" />
          </div>
          <div style="min-width: 0;">
            <div class="text-overline text-primary font-weight-bold" style="line-height: 1.1;">
              Institute Profile
            </div>
            <div class="text-subtitle-2 font-weight-bold text-truncate">
              {{ business.bussiness_name || "CIMS Pro Institute" }}
            </div>
          </div>
        </div>

        <div class="d-flex flex-column ga-1 text-caption opacity-85">
          <div v-if="business.address" class="d-flex align-start ga-2">
            <v-icon icon="mdi-map-marker-outline" size="14" color="primary" class="mt-0.5 flex-shrink-0" />
            <span>{{ business.address }}</span>
          </div>
          <div v-if="business.contact_person" class="d-flex align-center ga-2">
            <v-icon icon="mdi-account-tie-outline" size="14" color="primary" class="flex-shrink-0" />
            <span>{{ business.contact_person }}</span>
          </div>
          <div v-if="business.phone" class="d-flex align-center ga-2">
            <v-icon icon="mdi-phone-outline" size="14" color="primary" class="flex-shrink-0" />
            <span>{{ business.phone }}</span>
          </div>
          <div v-if="business.email" class="d-flex align-center ga-2">
            <v-icon icon="mdi-email-outline" size="14" color="primary" class="flex-shrink-0" />
            <span class="text-truncate">{{ business.email }}</span>
          </div>
          <div v-if="business.center_code" class="d-flex align-center ga-2">
            <v-icon icon="mdi-identifier" size="14" color="primary" class="flex-shrink-0" />
            <span>Center: {{ business.center_code }}</span>
          </div>
        </div>
      </template>
    </v-card>

    <!-- Hourly Quote Card -->
    <v-card
      v-if="hourlyQuote && hourlyQuote.quote"
      class="highlight-card quote-card border"
      :class="isDark ? 'highlight-dark' : 'highlight-light'"
      rounded="sm"
      elevation="0"
    >
      <div class="d-flex align-center justify-space-between mb-2">
        <div class="d-flex align-center ga-1">
          <v-icon icon="mdi-format-quote-open" size="15" color="primary" />
          <span class="text-overline font-weight-bold text-primary" style="line-height: 1;">
            Quote of the Hour
          </span>
        </div>
        <span class="text-caption opacity-65 font-weight-medium">{{ currentHourSlotLabel }}</span>
      </div>

      <div class="highlight-quote-box text-caption">
        “{{ hourlyQuote.quote }}”
      </div>

      <div class="d-flex align-center justify-space-between mt-2">
        <v-chip v-if="hourlyQuote.category" size="x-small" variant="tonal" color="primary" label>
          {{ hourlyQuote.category }}
        </v-chip>
        <span v-else />
        <span v-if="hourlyQuote.author" class="text-caption font-weight-bold opacity-85">
          — {{ hourlyQuote.author }}
        </span>
      </div>
    </v-card>
  </div>
</template>

<style scoped>
.desktop-highlight-stack {
  position: absolute;
  top: 14px;
  right: 16px;
  width: 316px;
  max-width: calc(100vw - 32px);
  display: flex;
  flex-direction: column;
  gap: 10px;
  z-index: 2;
}

.highlight-card {
  padding: 12px 14px;
  border-top: 3px solid rgb(var(--v-theme-primary)) !important;
}

.highlight-dark {
  background-color: #0f172a !important;
  color: #f8fafc !important;
  border-color: rgba(255, 255, 255, 0.14) !important;
}

.highlight-light {
  background-color: #ffffff !important;
  color: #0f172a !important;
  border-color: rgba(15, 23, 42, 0.16) !important;
}

.legend-avatar {
  width: 38px;
  height: 38px;
  border-radius: 6px;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 13px;
  font-weight: 700;
  flex-shrink: 0;
}

.biz-emblem {
  width: 36px;
  height: 36px;
  border-radius: 6px;
  display: flex;
  align-items: center;
  justify-content: center;
  background-color: rgba(var(--v-theme-primary), 0.12);
  flex-shrink: 0;
}

.highlight-bio-box {
  border-left: 2px solid rgb(var(--v-theme-primary));
  padding-left: 8px;
  display: -webkit-box;
  -webkit-line-clamp: 3;
  -webkit-box-orient: vertical;
  overflow: hidden;
  line-height: 1.45;
}

.highlight-quote-box {
  border-left: 2px solid rgb(var(--v-theme-primary));
  padding-left: 9px;
  line-height: 1.5;
  font-style: italic;
}
</style>
