<script setup lang="ts">
import { ref, nextTick, watch } from "vue";
import type { ChatMessage, ReceivedFile } from "../../composables/useMonitoring";

const props = defineProps<{
  teacherFrame: string;
  chatMessages: ChatMessage[];
  receivedFiles: ReceivedFile[];
  wsStatus: string;
}>();

const emit = defineEmits<{
  (e: "send-chat", text: string): void;
  (e: "send-file"): void;
  (e: "minimize"): void;
}>();

const chatOpen = ref(false);
const chatInput = ref("");
const chatListRef = ref<HTMLElement | null>(null);
const isMinimized = ref(false);

function handleSendChat() {
  const text = chatInput.value.trim();
  if (!text) return;
  emit("send-chat", text);
  chatInput.value = "";
}

function toggleChat() {
  chatOpen.value = !chatOpen.value;
  if (chatOpen.value) {
    nextTick(() => {
      scrollChatToBottom();
    });
  }
}

function scrollChatToBottom() {
  if (chatListRef.value) {
    chatListRef.value.scrollTop = chatListRef.value.scrollHeight;
  }
}

function handleMinimize() {
  isMinimized.value = !isMinimized.value;
  if (isMinimized.value) {
    emit("minimize");
  }
}

// Auto-scroll chat when new messages arrive
watch(
  () => props.chatMessages.length,
  () => {
    if (chatOpen.value) {
      nextTick(() => scrollChatToBottom());
    }
  }
);

function formatFileSize(bytes: number): string {
  if (bytes < 1024) return bytes + " B";
  if (bytes < 1024 * 1024) return (bytes / 1024).toFixed(1) + " KB";
  return (bytes / (1024 * 1024)).toFixed(1) + " MB";
}
</script>

<template>
  <!-- Minimized bar -->
  <div v-if="isMinimized" class="minimized-bar">
    <v-btn
      color="cyan-darken-2"
      variant="flat"
      size="small"
      prepend-icon="mdi-monitor-share"
      @click="isMinimized = false"
    >
      Teacher is sharing screen — Click to view
    </v-btn>
  </div>

  <!-- Full screen overlay -->
  <div v-else class="teacher-overlay">
    <!-- Screen display -->
    <div class="screen-area">
      <img
        v-if="teacherFrame"
        :src="teacherFrame"
        class="teacher-screen-img"
        alt="Teacher's screen"
      />
      <div v-else class="screen-placeholder">
        <v-icon size="48" color="grey">mdi-monitor-share</v-icon>
        <div class="mt-2 text-grey">Waiting for teacher's screen...</div>
      </div>
    </div>

    <!-- Bottom toolbar -->
    <div class="bottom-toolbar">
      <div class="toolbar-left">
        <v-btn
          size="small"
          variant="flat"
          :color="chatOpen ? 'cyan-darken-2' : 'grey-darken-3'"
          prepend-icon="mdi-chat-outline"
          @click="toggleChat"
        >
          Chat
          <v-badge
            v-if="chatMessages.length > 0"
            :content="chatMessages.length"
            color="red"
            inline
            class="ml-1"
          />
        </v-btn>

        <v-btn
          size="small"
          variant="flat"
          color="grey-darken-3"
          prepend-icon="mdi-paperclip"
          @click="$emit('send-file')"
        >
          Send File
        </v-btn>
      </div>

      <div class="toolbar-right">
        <v-chip
          size="x-small"
          :color="wsStatus === 'connected' ? 'green' : 'red'"
          variant="flat"
        >
          {{ wsStatus }}
        </v-chip>

        <v-btn
          size="small"
          variant="flat"
          color="grey-darken-3"
          icon="mdi-window-minimize"
          @click="handleMinimize"
        />
      </div>
    </div>

    <!-- Chat panel (slide from bottom-left) -->
    <div v-if="chatOpen" class="chat-panel">
      <div class="chat-header">
        <span>Chat with Teacher</span>
        <v-btn
          icon
          size="x-small"
          variant="text"
          @click="chatOpen = false"
        >
          <v-icon size="16">mdi-close</v-icon>
        </v-btn>
      </div>

      <div ref="chatListRef" class="chat-list">
        <div v-if="chatMessages.length === 0" class="no-messages">
          No messages yet
        </div>
        <div
          v-for="(msg, idx) in chatMessages"
          :key="idx"
          class="chat-msg"
          :class="{ 'own-msg': msg.isOwn }"
        >
          <div class="msg-header">
            <span class="msg-from">{{ msg.from }}</span>
            <span class="msg-time">{{ msg.time }}</span>
          </div>
          <div class="msg-text">{{ msg.text }}</div>
        </div>
      </div>

      <!-- Received files -->
      <div v-if="receivedFiles.length > 0" class="received-files">
        <div
          v-for="(file, idx) in receivedFiles"
          :key="idx"
          class="file-item"
        >
          <v-icon size="16" class="mr-1">mdi-file-outline</v-icon>
          <span class="file-name">{{ file.filename }}</span>
          <span class="file-size">({{ formatFileSize(file.size) }})</span>
        </div>
      </div>

      <div class="chat-input-row">
        <v-text-field
          v-model="chatInput"
          placeholder="Type a message..."
          variant="solo"
          density="compact"
          hide-details
          class="chat-input"
          @keydown.enter="handleSendChat"
        />
        <v-btn
          icon
          size="small"
          color="cyan-darken-2"
          variant="flat"
          @click="handleSendChat"
        >
          <v-icon size="18">mdi-send</v-icon>
        </v-btn>
      </div>
    </div>
  </div>
</template>

<style scoped>
/* Full screen overlay — sits on top of desktop */
.teacher-overlay {
  position: fixed;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  z-index: 100;
  background: #000;
  display: flex;
  flex-direction: column;
}

/* Screen area — takes all available space */
.screen-area {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  overflow: hidden;
  background: #111;
}

.teacher-screen-img {
  max-width: 100%;
  max-height: 100%;
  object-fit: contain;
}

.screen-placeholder {
  display: flex;
  flex-direction: column;
  align-items: center;
  color: #666;
  font-size: 0.85rem;
}

/* Bottom toolbar */
.bottom-toolbar {
  height: 44px;
  background: #1a1a1a;
  border-top: 1px solid #333;
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 8px;
  gap: 8px;
}

.toolbar-left,
.toolbar-right {
  display: flex;
  align-items: center;
  gap: 6px;
}

/* Chat panel */
.chat-panel {
  position: absolute;
  left: 8px;
  bottom: 52px;
  width: 320px;
  max-height: 400px;
  background: #1e1e1e;
  border: 1px solid #333;
  border-radius: 8px;
  display: flex;
  flex-direction: column;
  z-index: 110;
}

.chat-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 8px 12px;
  font-size: 0.8rem;
  font-weight: 600;
  color: #ccc;
  border-bottom: 1px solid #333;
}

.chat-list {
  flex: 1;
  overflow-y: auto;
  padding: 8px;
  max-height: 250px;
  min-height: 100px;
}

.no-messages {
  text-align: center;
  color: #666;
  font-size: 0.75rem;
  padding: 20px 0;
}

.chat-msg {
  margin-bottom: 8px;
  padding: 6px 8px;
  background: #2a2a2a;
  border-radius: 6px;
  border-left: 3px solid #555;
}

.chat-msg.own-msg {
  border-left-color: #00acc1;
  background: #1a2a2d;
}

.msg-header {
  display: flex;
  justify-content: space-between;
  margin-bottom: 2px;
}

.msg-from {
  font-size: 0.7rem;
  font-weight: 600;
  color: #aaa;
}

.msg-time {
  font-size: 0.65rem;
  color: #666;
}

.msg-text {
  font-size: 0.78rem;
  color: #ddd;
  word-break: break-word;
}

/* Received files */
.received-files {
  border-top: 1px solid #333;
  padding: 6px 8px;
  max-height: 80px;
  overflow-y: auto;
}

.file-item {
  display: flex;
  align-items: center;
  font-size: 0.72rem;
  color: #aaa;
  padding: 2px 0;
}

.file-name {
  color: #00acc1;
  margin-right: 4px;
}

.file-size {
  color: #666;
}

/* Chat input */
.chat-input-row {
  display: flex;
  align-items: center;
  gap: 4px;
  padding: 6px 8px;
  border-top: 1px solid #333;
}

.chat-input {
  flex: 1;
}

.chat-input :deep(.v-field) {
  background: #2a2a2a !important;
  border-radius: 6px;
  min-height: 32px;
}

.chat-input :deep(input) {
  color: #ddd;
  font-size: 0.78rem;
}

/* Minimized bar — shows at bottom when teacher is sharing but student minimized */
.minimized-bar {
  position: fixed;
  bottom: 58px;
  left: 50%;
  transform: translateX(-50%);
  z-index: 90;
}
</style>
