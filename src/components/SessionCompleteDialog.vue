<script setup lang="ts">
defineProps<{
  modelValue: boolean;
  businessName?: string | null;
}>();

const emit = defineEmits<{
  (e: "close"): void;
}>();
</script>

<template>
  <v-dialog
    :model-value="modelValue"
    max-width="540"
    persistent
    no-click-animation
    :transition="false"
  >
    <v-card color="surface" rounded="sm" class="border border-warning border-opacity-75">
      <!-- Header (wraps cleanly so bilingual title never clips) -->
      <v-card-title class="d-flex align-center bg-warning px-4 py-3 text-black" style="white-space: normal; line-height: 1.3;">
        <v-icon icon="mdi-clock-alert-outline" size="22" class="mr-2 flex-shrink-0" />
        <span class="text-subtitle-1 font-weight-bold">
          Practical Session Completed / प्रैक्टिकल सेशन समाप्त
        </span>
      </v-card-title>

      <v-card-text class="pa-4">
        <!-- English Notice -->
        <div class="border rounded-sm pa-3 mb-3">
          <div class="text-caption font-weight-bold text-uppercase text-warning mb-1">English</div>
          <div class="text-body-2" style="line-height: 1.55;">
            Dear Student, your practical session for today has been completed. Please ensure to
            attend your practical on time again tomorrow. Thank you.
          </div>
          <div class="text-caption text-medium-emphasis text-right mt-2 font-weight-medium">
            By Order — {{ businessName || "Administration" }}
          </div>
        </div>

        <!-- Hindi Notice -->
        <div class="border rounded-sm pa-3">
          <div class="text-caption font-weight-bold text-warning mb-1">हिंदी</div>
          <div class="text-body-2" style="line-height: 1.6;">
            प्रिय विद्यार्थी, आपका आज का प्रैक्टिकल सेशन पूरा हो गया है, पुनः कल दुबारा समय से
            प्रैक्टिकल सुनिश्चित करें। धन्यवाद।
          </div>
          <div class="text-caption text-medium-emphasis text-right mt-2 font-weight-medium">
            आज्ञा से — {{ businessName || "प्रशासन" }}
          </div>
        </div>
      </v-card-text>

      <v-card-actions class="d-flex justify-end border-t px-4 py-3">
        <v-btn
          variant="flat"
          color="warning"
          prepend-icon="mdi-check"
          class="font-weight-bold"
          @click="emit('close')"
        >
          OK / ठीक है
        </v-btn>
      </v-card-actions>
    </v-card>
  </v-dialog>
</template>
