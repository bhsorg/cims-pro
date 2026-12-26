<script setup lang="ts">
import { ref, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";

const props = withDefaults(
  defineProps<{
    modelValue: boolean;
    mode?: "exit" | "setup" | "logout";
  }>(),
  { mode: "exit" }
);

const emit = defineEmits<{
  (e: "update:modelValue", value: boolean): void;
  (e: "verified-setup"): void;
  (e: "verified-logout"): void;
}>();

const password = ref("");
const errorMsg = ref("");
const checking = ref(false);

watch(
  () => props.modelValue,
  (open) => {
    if (open) {
      password.value = "";
      errorMsg.value = "";
    }
  }
);

function closeDialog() {
  emit("update:modelValue", false);
}

async function confirmExit() {
  if (!password.value) {
    errorMsg.value = "Please enter exit password";
    return;
  }
  checking.value = true;
  errorMsg.value = "";
  try {
    const ok = await invoke<boolean>("verify_exit_password", {
      password: password.value,
    });
    if (!ok) {
      errorMsg.value = "Incorrect exit password";
      return;
    }
    closeDialog();
    if (props.mode === "setup") {
      emit("verified-setup");
    } else if (props.mode === "logout") {
      emit("verified-logout");
    } else {
      await invoke("exit_cims_app");
    }
  } catch (err) {
    errorMsg.value = typeof err === "string" ? err : "Failed to verify password";
  } finally {
    checking.value = false;
  }
}
</script>

<template>
  <v-dialog
    :model-value="modelValue"
    max-width="360"
    persistent
    transition="none"
    @update:model-value="emit('update:modelValue', $event)"
  >
    <v-card class="pa-4" border>
      <v-card-title class="text-subtitle-1 font-weight-bold d-flex align-center pa-0 mb-2">
        <v-icon :color="mode === 'setup' ? 'cyan' : 'error'" size="20" class="mr-2">
          {{ mode === 'setup' ? 'mdi-cog' : mode === 'logout' ? 'mdi-logout' : 'mdi-power' }}
        </v-icon>
        {{ mode === 'setup' ? 'Database Settings' : mode === 'logout' ? 'Confirm Logout' : 'Exit CIMS Pro' }}
      </v-card-title>
      <v-card-text class="pa-0 mb-3">
        <div class="text-caption mb-2">
          {{
            mode === 'setup'
              ? 'Enter Admin Password to open Database & Terminal Setup.'
              : mode === 'logout'
                ? 'Enter Admin Password to logout from this PC.'
                : 'Enter Admin Exit Password to close the application.'
          }}
        </div>
        <v-text-field
          v-model="password"
          label="Admin Password"
          type="password"
          variant="outlined"
          density="compact"
          hide-details="auto"
          autofocus
          :error-messages="errorMsg"
          @input="errorMsg = ''"
          @keyup.enter="confirmExit"
        />
      </v-card-text>
      <v-card-actions class="pa-0 d-flex justify-space-between">
        <v-btn
          variant="flat"
          color="grey-darken-1"
          size="small"
          prepend-icon="mdi-close"
          @click="closeDialog"
        >
          Cancel
        </v-btn>
        <v-btn
          variant="flat"
          :color="mode === 'setup' ? 'cyan-darken-1' : 'error'"
          size="small"
          :prepend-icon="mode === 'setup' ? 'mdi-cog' : mode === 'logout' ? 'mdi-logout' : 'mdi-power'"
          :loading="checking"
          @click="confirmExit"
        >
          {{ mode === 'setup' ? 'Open Setup' : mode === 'logout' ? 'Logout' : 'Exit App' }}
        </v-btn>
      </v-card-actions>
    </v-card>
  </v-dialog>
</template>
