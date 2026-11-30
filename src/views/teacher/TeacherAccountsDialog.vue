<script setup lang="ts">
import { ref, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { useAuthStore } from "../../stores/auth";
import { useTeacherDb, todayIso, isoToDmy } from "../../composables/useTeacherDb";

const props = defineProps<{ modelValue: boolean }>();
const emit = defineEmits<{ (e: "update:modelValue", value: boolean): void }>();

const authStore = useAuthStore();
const { setupStore, students, getDbPath, fetchStudents } = useTeacherDb();

const payStudentId = ref<number | null>(null);
const payAmount = ref("");
const payDate = ref(todayIso());
const payMode = ref("Cash");
const payRef = ref("");
const payReceipt = ref("");
const payRemarks = ref("");
const loading = ref(false);
const saving = ref(false);
const errorMsg = ref("");
const statusMsg = ref("");

async function loadData() {
  loading.value = true;
  errorMsg.value = "";
  statusMsg.value = "";
  try {
    await fetchStudents();
  } catch (err: any) {
    errorMsg.value = typeof err === "string" ? err : err?.message || "Failed to load students.";
  } finally {
    loading.value = false;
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

watch(
  () => props.modelValue,
  (open) => {
    if (open) void loadData();
  }
);
</script>

<template>
  <v-dialog
    :model-value="modelValue"
    max-width="760px"
    scrollable
    :transition="false"
    @update:model-value="emit('update:modelValue', $event)"
  >
    <v-card>
      <v-card-title class="d-flex align-center justify-space-between py-3 px-4 border-b">
        <div class="d-flex align-center">
          <v-icon color="primary" class="mr-2">mdi-currency-inr</v-icon>
          <span class="text-subtitle-1 font-weight-bold">Student Accounts / Fee Entry</span>
        </div>
        <v-btn icon variant="text" size="small" @click="emit('update:modelValue', false)">
          <v-icon>mdi-close</v-icon>
        </v-btn>
      </v-card-title>

      <v-card-text class="pa-4">
        <v-alert v-if="errorMsg" type="error" density="compact" variant="tonal" class="mb-3">
          {{ errorMsg }}
        </v-alert>
        <v-alert v-if="statusMsg" type="success" density="compact" variant="tonal" class="mb-3">
          {{ statusMsg }}
        </v-alert>

        <div v-if="loading" class="text-center py-6">
          <v-progress-circular indeterminate color="primary" />
        </div>

        <v-row v-else dense>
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
      </v-card-text>

      <v-card-actions class="border-t px-4 py-3 d-flex justify-space-between">
        <v-btn variant="text" prepend-icon="mdi-close" @click="emit('update:modelValue', false)">
          Close
        </v-btn>
        <v-btn
          color="primary"
          variant="flat"
          prepend-icon="mdi-cash-plus"
          :loading="saving"
          @click="savePayment"
        >
          Add Payment (₹)
        </v-btn>
      </v-card-actions>
    </v-card>
  </v-dialog>
</template>
