<script setup lang="ts">
defineProps<{
  modelValue: boolean;
  studentName: string;
  paymentSchedule?: string | null;
  regularFee?: number | string | null;
  dueDateFormatted: string;
  businessName?: string | null;
}>();

const emit = defineEmits<{
  (e: "cancel"): void;
  (e: "proceed"): void;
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
    <v-card color="surface" rounded="sm" class="border border-error border-opacity-75">
      <!-- Header -->
      <v-card-title class="d-flex align-center justify-space-between bg-error px-4 py-3 text-white">
        <div class="d-flex align-center">
          <v-icon icon="mdi-alert-circle-outline" size="22" class="mr-2" />
          <span class="text-subtitle-1 font-weight-bold">
            Fee Payment Alert / फीस भुगतान चेतावनी
          </span>
        </div>
      </v-card-title>

      <v-card-text class="pa-4">
        <!-- Student & Summary Strip -->
        <div class="d-flex align-center justify-space-between mb-3 px-1">
          <div class="text-body-2 font-weight-bold">
            <v-icon icon="mdi-account-outline" size="16" class="mr-1 text-medium-emphasis" />
            {{ studentName }}
          </div>
          <v-chip size="x-small" color="error" variant="tonal" label>
            {{ paymentSchedule || "Scheduled Payment" }}
          </v-chip>
        </div>

        <v-row dense class="mb-3">
          <v-col cols="6">
            <div class="border rounded-sm pa-2 bg-surface-variant">
              <div class="text-caption text-medium-emphasis">Due Amount / देय राशि</div>
              <div class="text-subtitle-1 font-weight-bold text-error">
                ₹{{ regularFee || 0 }}
              </div>
            </div>
          </v-col>
          <v-col cols="6">
            <div class="border rounded-sm pa-2 bg-surface-variant">
              <div class="text-caption text-medium-emphasis">Due Date / देय तिथि</div>
              <div class="text-subtitle-1 font-weight-bold">
                {{ dueDateFormatted || "-" }}
              </div>
            </div>
          </v-col>
        </v-row>

        <!-- English Notice -->
        <div class="border rounded-sm pa-3 mb-3">
          <div class="text-caption font-weight-bold text-uppercase text-primary mb-1">English</div>
          <div class="text-body-2" style="line-height: 1.55;">
            Dear <strong>{{ studentName }}</strong>, your
            <strong>{{ paymentSchedule || "scheduled payment" }}</strong> fee of
            <strong>₹{{ regularFee || 0 }}</strong> is due. Please pay before the due date
            (<strong>{{ dueDateFormatted || "-" }}</strong>), otherwise your practical lab access
            will be suspended and you will not be able to continue.
          </div>
          <div class="text-caption text-medium-emphasis text-right mt-2 font-weight-medium">
            By Order — {{ businessName || "Administration" }}
          </div>
        </div>

        <!-- Hindi Notice -->
        <div class="border rounded-sm pa-3">
          <div class="text-caption font-weight-bold text-primary mb-1">हिंदी</div>
          <div class="text-body-2" style="line-height: 1.6;">
            प्रिय <strong>{{ studentName }}</strong>, आपका
            <strong>{{ paymentSchedule || "scheduled payment" }}</strong> जिसकी फीस राशि
            <strong>₹{{ regularFee || 0 }}</strong> देय है। कृपया देय तिथि
            (<strong>{{ dueDateFormatted || "-" }}</strong>) से पहले भुगतान करें, अन्यथा आपका
            प्रैक्टिकल लैब निलंबित कर दिया जाएगा और आप जारी नहीं रख पाएंगे।
          </div>
          <div class="text-caption text-medium-emphasis text-right mt-2 font-weight-medium">
            आज्ञा से — {{ businessName || "प्रशासन" }}
          </div>
        </div>
      </v-card-text>

      <!-- Footer -->
      <v-card-actions class="d-flex justify-space-between border-t px-4 py-3">
        <v-btn
          variant="outlined"
          color="error"
          prepend-icon="mdi-close"
          @click="emit('cancel')"
        >
          Cancel / रद्द करें
        </v-btn>
        <v-btn
          variant="flat"
          color="primary"
          prepend-icon="mdi-check"
          @click="emit('proceed')"
        >
          Proceed / आगे बढ़ें
        </v-btn>
      </v-card-actions>
    </v-card>
  </v-dialog>
</template>
