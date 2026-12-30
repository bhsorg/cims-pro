<template>
  <div class="desktop" :class="[{ 'light-theme': !isDark }, `cims-theme-${activeCimsThemeId}`]"
    :style="cimsCustomThemeStyles" @click="closeAllPanels" @contextmenu.prevent="showContextMenu($event)">
    <DesktopVectorWallpaper :pattern="activeCimsVectorPattern" :is-dark="isDark" />
    <DesktopHighlightCard :is-dark="isDark" />
    <template v-if="!activeCimsVectorPattern">
      <div class="glow-orb orb-a" />
      <div class="glow-orb orb-b" />
    </template>

    <!-- Teacher screen overlay -->
    <TeacherScreen v-if="isTeacherSharing" :teacher-frame="teacherFrame" :chat-messages="chatMessages"
      :received-files="receivedFiles" :ws-status="wsStatus" @send-chat="sendChat" @send-file="handleSendFile" />

    <!-- Desktop icons -->
    <div class="desktop-icons">
      <div v-for="icon in desktopIcons" :key="icon.id" class="desktop-icon" :class="iconSizeClass" tabindex="0"
        @dblclick="handleShortcutClick(icon)">
        <v-icon v-if="!icon.iconUrl" :size="computedIconSize" :color="isDark ? 'white' : '#1e293b'">{{ icon.icon
          }}</v-icon>
        <v-img v-else :src="icon.iconUrl" :width="computedIconSize" :height="computedIconSize"
          class="mb-1 rounded desktop-icon-img" :transition="false" />
        <span>{{ icon.label }}</span>
      </div>
    </div>

    <!-- Custom Context Menu -->
    <div v-if="contextMenu.show" class="context-menu" :style="{ top: contextMenu.y + 'px', left: contextMenu.x + 'px' }"
      @click.stop>
      <div class="context-menu-item" @click="handleRefresh">
        <v-icon size="16" class="mr-2">mdi-refresh</v-icon>
        <span>Refresh</span>
      </div>

      <!-- View Submenu -->
      <div class="context-menu-item parent" @mouseenter="activeSubmenu = 'view'" @mouseleave="activeSubmenu = null">
        <v-icon size="16" class="mr-2">mdi-view-grid-outline</v-icon>
        <span>View</span>
        <v-icon size="14" class="ml-auto">mdi-chevron-right</v-icon>

        <div v-show="activeSubmenu === 'view'" class="submenu">
          <div class="context-menu-item" @click="setIconSize('large')">
            <v-icon size="16" class="mr-2" :color="iconSize === 'large' ? 'primary' : 'transparent'">mdi-check</v-icon>
            <span>Large icons</span>
          </div>
          <div class="context-menu-item" @click="setIconSize('medium')">
            <v-icon size="16" class="mr-2" :color="iconSize === 'medium' ? 'primary' : 'transparent'">mdi-check</v-icon>
            <span>Medium icons</span>
          </div>
          <div class="context-menu-item" @click="setIconSize('small')">
            <v-icon size="16" class="mr-2" :color="iconSize === 'small' ? 'primary' : 'transparent'">mdi-check</v-icon>
            <span>Small icons</span>
          </div>
        </div>
      </div>

      <!-- Sort by Submenu -->
      <div class="context-menu-item parent" @mouseenter="activeSubmenu = 'sort'" @mouseleave="activeSubmenu = null">
        <v-icon size="16" class="mr-2">mdi-sort-alphabetical-ascending</v-icon>
        <span>Sort by</span>
        <v-icon size="14" class="ml-auto">mdi-chevron-right</v-icon>

        <div v-show="activeSubmenu === 'sort'" class="submenu">
          <div class="context-menu-item" @click="setSortBy('name')">
            <v-icon size="16" class="mr-2" :color="sortBy === 'name' ? 'primary' : 'transparent'">mdi-check</v-icon>
            <span>Name</span>
          </div>
          <div class="context-menu-item" @click="setSortBy('default')">
            <v-icon size="16" class="mr-2" :color="sortBy === 'default' ? 'primary' : 'transparent'">mdi-check</v-icon>
            <span>Default</span>
          </div>
        </div>
      </div>

      <!-- Theme Submenu -->
      <div class="context-menu-item parent" @mouseenter="activeSubmenu = 'theme'" @mouseleave="activeSubmenu = null">
        <v-icon size="16" class="mr-2">mdi-palette</v-icon>
        <span>Personalize Theme</span>
        <v-icon size="14" class="ml-auto">mdi-chevron-right</v-icon>

        <div v-show="activeSubmenu === 'theme'" class="submenu">
          <div class="context-menu-item" @click="setDarkTheme(false); contextMenu.show = false">
            <v-icon size="16" class="mr-2" :color="!isDark ? 'primary' : 'transparent'">mdi-check</v-icon>
            <v-icon size="15" class="mr-2">mdi-white-balance-sunny</v-icon>
            <span>Light Mode</span>
          </div>
          <div class="context-menu-item" @click="setDarkTheme(true); contextMenu.show = false">
            <v-icon size="16" class="mr-2" :color="isDark ? 'primary' : 'transparent'">mdi-check</v-icon>
            <v-icon size="15" class="mr-2">mdi-weather-night</v-icon>
            <span>Dark Mode</span>
          </div>
          <v-divider class="my-1" />
          <div v-for="t in cimsThemes" :key="t.id" class="context-menu-item" @click="changeCimsTheme(t.id)">
            <v-icon size="16" class="mr-2"
              :color="activeCimsThemeId === t.id ? 'primary' : 'transparent'">mdi-check</v-icon>
            <span class="d-flex align-center">
              <span class="color-dot mr-2" :style="{ backgroundColor: t.secondaryColor }"></span>
              {{ t.name }}
            </span>
          </div>
          <v-divider class="my-1" />
          <div class="context-menu-item" @click="openPersonalizeModal">
            <v-icon size="16" class="mr-2">mdi-cog-outline</v-icon>
            <span>Customize...</span>
          </div>
        </div>
      </div>
    </div>

    <!-- Launcher (Start-menu equivalent) -->
    <div v-if="launcherOpen" class="launcher" @click.stop>
      <div class="launcher-header clickable-header" @click="openProfileDialog">
        <v-avatar size="28"><v-img :src="userAvatar" cover /></v-avatar>
        <span class="launcher-user-name">{{ userName }}</span>
      </div>

      <v-divider class="my-1" />

      <!-- Pinned apps section (fixed) -->
      <div style="flex-shrink: 0;">
        <div class="pinned-apps-label">Pinned</div>
        <div class="pinned-apps-grid">
          <div v-for="app in pinnedApps" :key="app.id" class="pinned-app-tile" tabindex="0" @click="openApp(app)">
            <v-icon size="18">{{ app.icon }}</v-icon>
            <span>{{ app.name }}</span>
          </div>
        </div>
      </div>

      <v-divider class="my-1" />

      <!-- Installed apps section (scrollable) -->
      <div style="flex: 1 1 auto; min-height: 0; display: flex; flex-direction: column; overflow: hidden;">
        <div class="pinned-apps-label">All Installed Apps</div>
        <div class="installed-apps-scroll mt-1">
          <div v-for="app in installedApps" :key="app.name" class="installed-app-item" tabindex="0"
            @click="handleAppClick(app)">
            <div class="installed-app-icon-wrapper mr-2">
              <v-icon v-if="!app.icon" size="18">{{ getAppIcon(app.name) }}</v-icon>
              <v-img v-else :src="app.icon" width="18" height="18" class="rounded" :transition="false" />
            </div>
            <span>{{ app.name }}</span>
          </div>
          <div v-if="!installedApps.length" class="no-apps-hint text-center py-2 text-caption opacity-60">
            No apps found
          </div>
        </div>
      </div>

      <v-divider class="my-1" />

      <!-- Footer section (fixed) -->
      <div class="launcher-footer" style="flex-shrink: 0;">
        <v-btn icon variant="text" size="small" density="compact" class="footer-btn" aria-label="Account"
          @click="openProfileDialog">
          <v-icon size="18">mdi-account-circle-outline</v-icon>
          <v-tooltip activator="parent" location="top">My Profile</v-tooltip>
        </v-btn>
        <v-btn icon variant="text" size="small" density="compact" class="footer-btn" aria-label="Change Password"
          @click="openChangePasswordDialog">
          <v-icon size="18">mdi-lock-reset</v-icon>
          <v-tooltip activator="parent" location="top">Change Password</v-tooltip>
        </v-btn>
        <v-btn icon variant="text" size="small" density="compact" class="footer-btn" aria-label="Settings">
          <v-icon size="18">mdi-cog-outline</v-icon>
        </v-btn>
        <v-btn icon variant="text" size="small" density="compact" class="footer-btn" aria-label="Power"
          @click="showLogoutPasswordDialog = true">
          <v-icon size="18">mdi-power</v-icon>
          <v-tooltip activator="parent" location="top">Logout</v-tooltip>
        </v-btn>
      </div>
    </div>

    <!-- Control Hub (Action-Center equivalent) -->
    <div v-if="controlHubOpen" class="control-hub" @click.stop>
      <div class="d-flex align-center justify-space-between mb-3 px-1">
        <span class="text-subtitle-1 font-weight-bold">Notifications</span>
        <v-btn v-if="notifications.length > 0" variant="text" size="x-small" color="primary"
          prepend-icon="mdi-delete-sweep-outline" class="text-none" @click="clearAllNotifications">
          Clear all
        </v-btn>
      </div>

      <div class="notifications-list">
        <div v-for="n in notifications" :key="n.id"
          class="notification-card d-flex align-start position-relative pa-3 pr-8 cursor-pointer"
          style="cursor: pointer; background: rgba(255, 255, 255, 0.05); border-radius: 8px; margin-bottom: 8px;"
          @click="showNotificationDetail(n)">
          <v-icon size="18" class="mr-2 mt-1" color="primary">{{ n.icon }}</v-icon>
          <div class="notif-text flex-grow-1 overflow-hidden" style="max-width: 80%;">
            <div class="notif-title font-weight-medium text-body-2 text-truncate">{{ n.title }}</div>
            <div class="notif-body text-caption text-medium-emphasis text-truncate">{{ n.body }}</div>
          </div>
          <!-- Close button to dismiss notification -->
          <v-btn icon="mdi-close" variant="text" size="x-small" class="position-absolute"
            style="right: 4px; top: 4px; opacity: 0.6;" @click.stop="dismissNotification(n.id)"></v-btn>
        </div>
        <div v-if="!notifications.length" class="no-notifications">No new notifications</div>
      </div>

      <div class="text-center mt-2 mb-3">
        <v-btn variant="text" density="compact" size="small" color="cyan" class="text-none font-weight-bold"
          prepend-icon="mdi-history" @click="openHistoryDialog">
          View all notifications
        </v-btn>
      </div>

      <v-divider class="my-2" />

      <div class="quick-actions-grid">
        <div v-for="qa in quickActions" :key="qa.id" class="quick-action-tile" :class="{ active: qa.active }"
          tabindex="0" @click="handleQuickActionClick(qa)">
          <v-icon size="20">{{ qa.icon }}</v-icon>
          <span>{{ qa.label }}</span>
        </div>
      </div>

      <v-slider v-model="brightness" prepend-icon="mdi-brightness-6" hide-details density="compact"
        class="brightness-slider mt-4" />
    </div>

    <!-- Taskbar -->
    <div class="taskbar" @click.stop>
      <v-btn icon variant="text" size="small" class="launcher-btn" :class="{ active: launcherOpen }"
        aria-label="Open launcher" title="App Launcher" @click="toggleLauncher">
        <svg viewBox="0 0 48 48" width="18" height="18">
          <polygon points="24,3 43,13.5 43,34.5 24,45 5,34.5 5,13.5" fill="none" stroke="currentColor"
            stroke-width="3.2" />
        </svg>
      </v-btn>

      <v-text-field v-model="searchQuery" placeholder="Search CIMS apps & modules..." density="compact"
        variant="outlined" hide-details clearable prepend-inner-icon="mdi-magnify" class="taskbar-search"
        @keyup.enter="handleSearchEnter" @keydown.esc="searchQuery = ''" />

      <!-- Search Results Popup -->
      <v-card v-if="searchQuery.trim().length > 0" color="surface" class="taskbar-search-results pa-2" rounded="sm"
        border @click.stop>
        <div v-if="searchResults.length === 0" class="text-caption pa-2 text-medium-emphasis">
          No matching apps or modules found
        </div>
        <v-list v-else density="compact" class="pa-0 bg-transparent">
          <v-list-item
            v-for="item in searchResults"
            :key="item.key"
            rounded="sm"
            @click="handleSearchSelect(item)"
          >
            <template #prepend>
              <v-icon size="18" class="mr-2">{{ item.icon || 'mdi-application-outline' }}</v-icon>
            </template>
            <v-list-item-title class="text-body-2">{{ item.label }}</v-list-item-title>
            <template #append>
              <span class="text-caption text-medium-emphasis">{{ item.kind }}</span>
            </template>
          </v-list-item>
        </v-list>
      </v-card>

      <div class="taskbar-divider" />

      <div class="taskbar-apps">
        <v-btn v-for="app in taskbarApps" :key="app.id" icon variant="text" size="small" class="taskbar-app-btn"
          :title="app.name" :aria-label="app.name" @click="openApp(app)">
          <v-icon size="18">{{ app.icon }}</v-icon>
        </v-btn>
      </div>

      <div class="taskbar-spacer" />

      <TaskbarSyncIndicator :ws-status="wsStatus" :is-dark="isDark" class="mr-1" />

      <v-chip
        v-if="formattedRemaining && authStore.user?.role_id === 4"
        size="small"
        variant="flat"
        :color="(remainingSeconds ?? 999) <= 300 ? 'error' : 'info'"
        prepend-icon="mdi-timer-outline"
        class="taskbar-timer-chip mr-1"
      >
        {{ formattedRemaining }}
      </v-chip>

      <div class="system-tray" @click="toggleControlHub">
        <v-icon size="15" class="tray-icon">mdi-chevron-up</v-icon>
        <button type="button" class="tray-minimize-btn" title="Minimize to Tray & Timer Strip"
          aria-label="Minimize to Tray" @click.stop="invoke('minimize_to_timer_strip')">
          <v-icon size="15" class="tray-icon">mdi-window-minimize</v-icon>
        </button>
        <div class="ws-status-dot" :class="wsStatus" :title="'Server: ' + wsStatus" />
        <v-icon size="15" class="tray-icon">mdi-signal</v-icon>
        <v-icon size="15" class="tray-icon">mdi-volume-high</v-icon>
        <v-icon size="15" class="tray-icon">mdi-battery-80</v-icon>
        <v-badge :content="notifications.length" :model-value="notifications.length > 0" color="error" offset-x="2"
          offset-y="2">
          <v-icon size="15" class="tray-icon">mdi-bell-outline</v-icon>
        </v-badge>
      </div>

      <div class="taskbar-divider" />

      <div class="taskbar-clock" @click="toggleControlHub">
        <div class="clock-time">{{ currentTime }}</div>
        <div class="clock-date">{{ currentDate }}</div>
      </div>

      <div class="show-desktop-sliver" title="Show Desktop" @click="closeAllPanels" />
    </div>
    <!-- Desktop Watermark -->
    <div class="desktop-watermark">
      <div class="watermark-title">CIMS Pro OS</div>
      <div class="watermark-sub">Evaluation Copy</div>
    </div>

    <!-- Admin alert snackbar -->
    <v-snackbar v-model="showAdminAlert" :timeout="5000" color="red-darken-3" location="top">
      {{ adminAlert?.message }}
    </v-snackbar>

    <!-- Lab time warning snackbar -->
    <v-snackbar :model-value="Boolean(labWarning)" :timeout="8000" color="warning" location="top" @update:model-value="labWarning = ''">
      {{ labWarning }}
    </v-snackbar>

    <!-- Notification Detail Dialog -->
    <v-dialog v-model="showNotifDialog" max-width="500px">
      <v-card color="surface" class="border">
        <v-card-title class="d-flex align-center justify-space-between border-b pa-4">
          <div class="d-flex align-center">
            <v-icon color="primary" class="mr-2">mdi-bell-ring-outline</v-icon>
            <span class="text-h6 font-weight-bold">Announcement</span>
          </div>
          <v-btn icon variant="text" size="small" @click="showNotifDialog = false">
            <v-icon>mdi-close</v-icon>
          </v-btn>
        </v-card-title>

        <v-card-text class="pa-4">
          <div class="text-subtitle-1 font-weight-bold mb-2 text-primary">
            {{ selectedNotification?.title }}
          </div>
          <div class="text-caption text-medium-emphasis mb-4">
            Date: {{ selectedNotification?.created_at || 'N/A' }}
          </div>
          <div class="text-body-1" style="white-space: pre-wrap; color: rgba(255, 255, 255, 0.9);">
            {{ selectedNotification?.body }}
          </div>
        </v-card-text>

        <v-card-actions class="justify-end border-t pa-3">
          <v-btn color="primary" variant="flat" prepend-icon="mdi-check" @click="showNotifDialog = false">
            Acknowledge
          </v-btn>
        </v-card-actions>
      </v-card>
    </v-dialog>

    <!-- Notifications History Dialog -->
    <NotificationHistoryDialog v-model="showHistoryDialog" :items="historyNotifications"
      @select="showNotificationDetailFromHistory" @clear-all="clearAllNotificationsFromHistory" />

    <!-- Profile Dialog -->
    <v-dialog v-model="showProfileDialog" max-width="500px">
      <v-card color="surface" class="border">
        <v-card-title class="d-flex align-center justify-space-between border-b pa-4">
          <div class="d-flex align-center">
            <v-icon color="primary" class="mr-2">mdi-account-circle-outline</v-icon>
            <span class="text-h6 font-weight-bold">My Student Profile</span>
          </div>
          <v-btn icon variant="text" size="small" @click="showProfileDialog = false">
            <v-icon>mdi-close</v-icon>
          </v-btn>
        </v-card-title>

        <v-card-text class="pa-4" style="max-height: 450px; overflow-y: auto;">
          <div v-if="loadingProfile" class="text-center py-6">
            <v-progress-circular indeterminate color="primary" />
          </div>
          <div v-else-if="profileError" class="text-center py-6 text-error">
            {{ profileError }}
          </div>
          <div v-else-if="studentProfile" class="d-flex flex-column">
            <!-- User avatar & basic info -->
            <div class="d-flex align-center mb-4 pa-2 border rounded" style="background: rgba(255, 255, 255, 0.02);">
              <v-avatar size="64" class="mr-4 border">
                <v-img :src="displayProfileAvatar" cover />
              </v-avatar>
              <div>
                <div class="text-h6 font-weight-bold text-cyan-accent-2">
                  {{ studentProfile.first_name }} {{ studentProfile.middle_name ? studentProfile.middle_name + ' ' : ''
                  }}{{ studentProfile.last_name }}
                </div>
                <div class="text-caption text-medium-emphasis">
                  Roll No: {{ studentProfile.student_code }}
                </div>
              </div>
            </div>

            <!-- Profile Details List -->
            <v-table density="compact" class="border rounded bg-transparent">
              <tbody>
                <tr>
                  <td class="font-weight-medium text-caption opacity-60 py-2" style="width: 40%;">Course</td>
                  <td class="text-body-2 py-2">{{ studentProfile.course_name || 'N/A' }}</td>
                </tr>
                <tr>
                  <td class="font-weight-medium text-caption opacity-60 py-2">Date of Birth</td>
                  <td class="text-body-2 py-2">{{ studentProfile.dob || 'N/A' }}</td>
                </tr>
                <tr>
                  <td class="font-weight-medium text-caption opacity-60 py-2">Gender</td>
                  <td class="text-body-2 py-2">{{ studentProfile.gender || 'N/A' }}</td>
                </tr>
                <tr>
                  <td class="font-weight-medium text-caption opacity-60 py-2">Father's Name</td>
                  <td class="text-body-2 py-2">{{ studentProfile.father_name || 'N/A' }}</td>
                </tr>
                <tr>
                  <td class="font-weight-medium text-caption opacity-60 py-2">Mother's Name</td>
                  <td class="text-body-2 py-2">{{ studentProfile.mother_name || 'N/A' }}</td>
                </tr>
                <tr>
                  <td class="font-weight-medium text-caption opacity-60 py-2">Phone</td>
                  <td class="text-body-2 py-2">{{ studentProfile.phone || 'N/A' }}</td>
                </tr>
                <tr>
                  <td class="font-weight-medium text-caption opacity-60 py-2">WhatsApp</td>
                  <td class="text-body-2 py-2">{{ studentProfile.whatsapp || 'N/A' }}</td>
                </tr>
                <tr>
                  <td class="font-weight-medium text-caption opacity-60 py-2">Aadhar No</td>
                  <td class="text-body-2 py-2">{{ studentProfile.aadhar_no || 'N/A' }}</td>
                </tr>
                <tr>
                  <td class="font-weight-medium text-caption opacity-60 py-2">Register Date</td>
                  <td class="text-body-2 py-2">{{ studentProfile.register_date || 'N/A' }}</td>
                </tr>
                <tr>
                  <td class="font-weight-medium text-caption opacity-60 py-2">Lab Hour</td>
                  <td class="text-body-2 py-2">{{ studentProfile.lab_hour || 'N/A' }}</td>
                </tr>
                <tr>
                  <td class="font-weight-medium text-caption opacity-60 py-2">Address</td>
                  <td class="text-body-2 py-2" style="white-space: pre-line;">{{ studentProfile.address || 'N/A' }} {{
                    studentProfile.pincode ? '(' + studentProfile.pincode + ')' : '' }}</td>
                </tr>
              </tbody>
            </v-table>
          </div>
        </v-card-text>

        <v-card-actions class="d-flex justify-space-between border-t pa-3">
          <v-btn variant="outlined" color="primary" prepend-icon="mdi-lock-reset" @click="showProfileDialog = false; openChangePasswordDialog()">
            Change Password
          </v-btn>
          <v-btn color="primary" variant="flat" prepend-icon="mdi-close" @click="showProfileDialog = false">
            Close
          </v-btn>
        </v-card-actions>
      </v-card>
    </v-dialog>

    <!-- Change Password Dialog -->
    <v-dialog v-model="showChangePasswordDialog" max-width="420px" transition="none">
      <v-card color="surface" class="border rounded-0">
        <v-card-title class="d-flex align-center justify-space-between border-b pa-4">
          <div class="d-flex align-center">
            <v-icon color="primary" class="mr-2">mdi-lock-reset</v-icon>
            <span class="text-h6 font-weight-bold">Change Password</span>
          </div>
          <v-btn icon variant="text" size="small" @click="showChangePasswordDialog = false">
            <v-icon>mdi-close</v-icon>
          </v-btn>
        </v-card-title>

        <v-card-text class="pa-4">
          <v-text-field v-model="currentPassword" :type="showCurrentPassword ? 'text' : 'password'"
            label="Current Password" variant="outlined" density="compact" class="mb-3"
            prepend-inner-icon="mdi-lock-outline" :append-inner-icon="showCurrentPassword ? 'mdi-eye-off' : 'mdi-eye'"
            @click:append-inner="showCurrentPassword = !showCurrentPassword" hide-details="auto"
            :disabled="changingPassword" />

          <v-text-field v-model="newPassword" :type="showNewPassword ? 'text' : 'password'" label="New Password"
            variant="outlined" density="compact" class="mb-3" prepend-inner-icon="mdi-lock-plus-outline"
            :append-inner-icon="showNewPassword ? 'mdi-eye-off' : 'mdi-eye'"
            @click:append-inner="showNewPassword = !showNewPassword" hide-details="auto" :disabled="changingPassword" />

          <v-text-field v-model="confirmPassword" :type="showNewPassword ? 'text' : 'password'"
            label="Confirm New Password" variant="outlined" density="compact"
            prepend-inner-icon="mdi-lock-check-outline" hide-details="auto" :disabled="changingPassword"
            @keydown.enter="handleChangePassword" />

          <div v-if="changePasswordError" class="text-caption text-error mt-3 pl-1">
            {{ changePasswordError }}
          </div>
          <div v-if="changePasswordSuccess" class="text-caption text-success mt-3 pl-1">
            {{ changePasswordSuccess }}
          </div>
        </v-card-text>

        <v-card-actions class="d-flex justify-space-between border-t pa-3">
          <v-btn variant="text" prepend-icon="mdi-close" @click="showChangePasswordDialog = false">
            Cancel
          </v-btn>
          <v-btn color="primary" variant="flat" prepend-icon="mdi-check" :loading="changingPassword"
            @click="handleChangePassword">
            Update Password
          </v-btn>
        </v-card-actions>
      </v-card>
    </v-dialog>

    <!-- Fees Dialog -->
    <v-dialog v-model="showFeesDialog" max-width="650px">
      <v-card color="surface" class="border">
        <v-card-title class="d-flex align-center justify-space-between border-b pa-4">
          <div class="d-flex align-center">
            <v-icon color="primary" class="mr-2">mdi-cash-register</v-icon>
            <span class="text-h6 font-weight-bold">My Fee Details</span>
          </div>
          <v-btn icon variant="text" size="small" @click="showFeesDialog = false">
            <v-icon>mdi-close</v-icon>
          </v-btn>
        </v-card-title>

        <v-card-text class="pa-4" style="max-height: 480px; overflow-y: auto;">
          <div v-if="loadingFees" class="text-center py-6">
            <v-progress-circular indeterminate color="primary" />
          </div>
          <div v-else-if="feesError" class="text-center py-6 text-error">
            {{ feesError }}
          </div>
          <div v-else-if="studentFeeDetails" class="d-flex flex-column">
            <div class="d-flex justify-space-between mb-4 text-caption px-1">
              <div><strong>Payment Schedule:</strong> {{ studentFeeDetails.summary.payment_schedule || 'N/A' }}</div>
              <div><strong>Next Due Date:</strong> {{ studentFeeDetails.summary.next_due_date || 'N/A' }}</div>
            </div>

            <!-- Payments History Table -->
            <div>
              <div class="text-subtitle-2 font-weight-bold mb-2">Payment History</div>
              <v-table density="compact" class="border rounded bg-transparent">
                <thead>
                  <tr>
                    <th class="text-left font-weight-bold py-2">Receipt No</th>
                    <th class="text-left font-weight-bold py-2">Date</th>
                    <th class="text-left font-weight-bold py-2">Fee Month</th>
                    <th class="text-left font-weight-bold py-2">Mode</th>
                    <th class="text-left font-weight-bold py-2">Ref No</th>
                    <th class="text-right font-weight-bold py-2">Amount</th>
                  </tr>
                </thead>
                <tbody>
                  <tr v-if="!studentFeeDetails.payments.length">
                    <td colspan="6" class="text-center py-4 text-medium-emphasis">No payment history found.</td>
                  </tr>
                  <tr v-for="(p, index) in studentFeeDetails.payments" :key="index">
                    <td class="py-2">{{ p.receipt_no || 'N/A' }}</td>
                    <td class="py-2">{{ p.payment_date }}</td>
                    <td class="py-2">{{ p.period_from ? (p.period_to && p.period_to !== p.period_from ? `${p.period_from} - ${p.period_to}` : p.period_from) : '—' }}</td>
                    <td class="py-2">{{ p.payment_mode }}</td>
                    <td class="py-2">{{ p.reference_no || 'N/A' }}</td>
                    <td class="text-right py-2 font-weight-medium text-green">₹{{ p.amount }}</td>
                  </tr>
                </tbody>
              </v-table>
            </div>
          </div>
        </v-card-text>

        <v-card-actions class="d-flex justify-end border-t pa-3">
          <v-btn color="primary" variant="flat" prepend-icon="mdi-close" @click="showFeesDialog = false">
            Close
          </v-btn>
        </v-card-actions>
      </v-card>
    </v-dialog>

    <!-- Login History Dialog -->
    <v-dialog v-model="showLoginHistoryDialog" max-width="760px" scrollable :transition="false">
      <v-card color="surface" class="border d-flex flex-column" style="max-height: 85vh;">
        <v-card-title class="d-flex align-center justify-space-between border-b px-4 py-2 flex-shrink-0">
          <div class="d-flex align-center">
            <v-icon color="primary" size="20" class="mr-2">mdi-history</v-icon>
            <span class="text-subtitle-1 font-weight-bold">User Login History</span>
          </div>
          <v-btn icon variant="text" size="x-small" @click="showLoginHistoryDialog = false">
            <v-icon size="18">mdi-close</v-icon>
          </v-btn>
        </v-card-title>

        <v-card-text class="pa-3" style="overflow: hidden;">
          <div v-if="loadingLoginHistory" class="text-center py-6">
            <v-progress-circular indeterminate color="primary" />
          </div>
          <div v-else-if="loginHistoryError" class="text-center py-6 text-error">
            {{ loginHistoryError }}
          </div>
          <div v-else class="d-flex flex-column">
            <!-- Filter Search Input -->
            <v-text-field
              v-model="loginHistorySearch"
              density="compact"
              variant="outlined"
              placeholder="Search by PC, user, IP or date..."
              prepend-inner-icon="mdi-magnify"
              hide-details
              class="mb-2 flex-shrink-0"
              clearable
              @update:model-value="loginHistoryPage = 1"
            />

            <!-- Slim Table -->
            <v-table density="compact" fixed-header height="320px"
              class="slim-history-table border rounded bg-transparent">
              <thead>
                <tr>
                  <th class="text-left font-weight-bold text-medium-emphasis">PC Name</th>
                  <th class="text-left font-weight-bold text-medium-emphasis">OS User</th>
                  <th class="text-left font-weight-bold text-medium-emphasis">IP Address</th>
                  <th class="text-left font-weight-bold text-medium-emphasis">Login Time</th>
                  <th class="text-left font-weight-bold text-medium-emphasis">Logout Time</th>
                  <th class="text-right font-weight-bold text-medium-emphasis">Usage</th>
                </tr>
              </thead>
              <tbody>
                <tr v-if="!paginatedLoginHistory.length">
                  <td colspan="6" class="text-center py-4 text-medium-emphasis">No login history found.</td>
                </tr>
                <tr v-for="log in paginatedLoginHistory" :key="log.id">
                  <td class="font-weight-medium">{{ log.pc_name }}</td>
                  <td>{{ log.pc_user_name }}</td>
                  <td>{{ log.ip_address }}</td>
                  <td class="text-medium-emphasis">{{ formatDateTime(log.login_at) }}</td>
                  <td class="text-medium-emphasis">{{ formatDateTime(log.logout_at) }}</td>
                  <td class="text-right font-weight-bold text-primary">{{ log.usage_minute }} min</td>
                </tr>
              </tbody>
            </v-table>

            <!-- Custom Pagination -->
            <div class="d-flex align-center justify-space-between mt-2 px-1">
              <div class="text-caption opacity-60">
                Showing {{ filteredLoginHistory.length === 0 ? 0 : (loginHistoryPage - 1) * loginHistoryItemsPerPage + 1
                }} to {{ Math.min(loginHistoryPage * loginHistoryItemsPerPage, filteredLoginHistory.length) }} of {{
                filteredLoginHistory.length }} entries
              </div>
              <div class="d-flex align-center gap-1">
                <v-btn icon="mdi-chevron-left" variant="text" size="x-small" :disabled="loginHistoryPage <= 1"
                  @click="loginHistoryPage--" />
                <span class="text-caption font-weight-bold mx-1">Page {{ loginHistoryPage }} of {{
                  totalLoginHistoryPages }}</span>
                <v-btn icon="mdi-chevron-right" variant="text" size="x-small"
                  :disabled="loginHistoryPage >= totalLoginHistoryPages" @click="loginHistoryPage++" />
              </div>
            </div>
          </div>
        </v-card-text>

        <v-card-actions class="d-flex justify-space-between border-t px-3 py-2">
          <v-btn size="small" variant="text" prepend-icon="mdi-close" @click="showLoginHistoryDialog = false">
            Close
          </v-btn>
          <v-btn size="small" color="primary" variant="flat" prepend-icon="mdi-refresh" @click="openLoginHistoryDialog">
            Refresh
          </v-btn>
        </v-card-actions>
      </v-card>
    </v-dialog>

    <!-- Info/Alert Dialog -->
    <v-dialog v-model="showAlertInfoDialog" max-width="400px">
      <v-card color="surface" class="border">
        <v-card-title class="d-flex align-center justify-space-between border-b pa-4">
          <div class="d-flex align-center">
            <v-icon color="primary" class="mr-2">mdi-information-outline</v-icon>
            <span class="text-h6 font-weight-bold">{{ alertInfoTitle }}</span>
          </div>
          <v-btn icon variant="text" size="small" @click="showAlertInfoDialog = false">
            <v-icon>mdi-close</v-icon>
          </v-btn>
        </v-card-title>
        <v-card-text class="pa-4 text-body-1 text-center py-6">
          {{ alertInfoMessage }}
        </v-card-text>
        <v-card-actions class="d-flex justify-end border-t pa-3">
          <v-btn color="primary" variant="flat" prepend-icon="mdi-check" @click="showAlertInfoDialog = false">
            OK
          </v-btn>
        </v-card-actions>
      </v-card>
    </v-dialog>
    <!-- Personalize Theme Dialog -->
    <v-dialog v-model="showPersonalizeDialog" max-width="640px" scrollable
      :content-class="`cims-theme-${activeCimsThemeId}`" :transition="false">
      <v-card color="surface" class="border" rounded="sm">
        <v-card-title class="d-flex align-center justify-space-between border-b px-4 py-3">
          <div class="d-flex align-center">
            <v-icon color="primary" size="20" class="mr-2">mdi-palette</v-icon>
            <span class="text-subtitle-1 font-weight-bold">Customize CIMS Desktop Theme</span>
          </div>
          <v-btn icon variant="text" size="small" @click="cancelPersonalizeModal">
            <v-icon size="18">mdi-close</v-icon>
          </v-btn>
        </v-card-title>

        <v-card-text class="pa-4">
          <!-- Appearance Mode -->
          <div class="d-flex align-center justify-space-between mb-4 pa-2 border rounded-sm">
            <div>
              <div class="text-body-2 font-weight-bold">Appearance Mode</div>
              <div class="text-caption text-medium-emphasis">Switch between Light and Dark CIMS UI</div>
            </div>
            <div class="d-flex ga-2">
              <v-btn size="small" :variant="!isDark ? 'flat' : 'outlined'" :color="!isDark ? 'primary' : undefined"
                prepend-icon="mdi-white-balance-sunny" @click="setDarkTheme(false)">
                Light
              </v-btn>
              <v-btn size="small" :variant="isDark ? 'flat' : 'outlined'" :color="isDark ? 'primary' : undefined"
                prepend-icon="mdi-weather-night" @click="setDarkTheme(true)">
                Dark
              </v-btn>
            </div>
          </div>

          <!-- Live Mini Desktop Preview -->
          <div class="mb-4">
            <div class="text-caption text-medium-emphasis font-weight-bold mb-1 text-uppercase">Live Preview</div>
            <div class="theme-preview-box border" :style="{ backgroundColor: previewCimsThemePalette.bgColor }">
              <DesktopVectorWallpaper :pattern="activeCimsVectorPattern" :is-dark="isDark" />
              <div class="preview-desktop-icons">
                <div class="preview-icon-dot"></div>
                <div class="preview-icon-dot"></div>
              </div>
              <div class="preview-start-panel" :style="{ backgroundColor: previewCimsThemePalette.panelBg }">
                <div class="preview-start-tiles">
                  <div class="preview-tile" :style="{ backgroundColor: previewCimsThemePalette.accentColor }"></div>
                  <div class="preview-tile preview-tile-muted"></div>
                </div>
              </div>
              <div class="preview-taskbar" :style="{ backgroundColor: previewCimsThemePalette.taskbarBg }">
                <div class="preview-start-btn" :style="{ backgroundColor: previewCimsThemePalette.accentColor }"></div>
                <div class="preview-taskbar-pill"></div>
                <div class="preview-taskbar-clock"></div>
              </div>
            </div>
          </div>

          <!-- Student Theme Presets -->
          <div class="mb-4">
            <div class="text-caption text-medium-emphasis font-weight-bold mb-2 text-uppercase">Student Vector Themes
            </div>
            <v-row dense>
              <v-col v-for="t in cimsThemes" :key="t.id" cols="6" sm="4">
                <v-card variant="outlined" class="pa-2 d-flex align-center justify-space-between cursor-pointer"
                  :class="activeCimsThemeId === t.id ? 'border-primary bg-surface-variant' : ''" rounded="sm"
                  @click="activeCimsThemeId = t.id">
                  <div class="d-flex align-center" style="min-width: 0;">
                    <div class="preset-swatch mr-2">
                      <span :style="{ backgroundColor: t.primaryColor }"></span>
                      <span :style="{ backgroundColor: t.secondaryColor }"></span>
                    </div>
                    <span class="text-body-2 font-weight-medium text-truncate">{{ t.name }}</span>
                  </div>
                  <div class="d-flex align-center ga-1">
                    <v-icon v-if="t.vectorPattern" size="13" color="medium-emphasis">mdi-vector-polygon</v-icon>
                    <v-icon v-if="activeCimsThemeId === t.id" color="primary" size="16">mdi-check-circle</v-icon>
                  </div>
                </v-card>
              </v-col>
              <v-col cols="6" sm="4">
                <v-card variant="outlined" class="pa-2 d-flex align-center justify-space-between cursor-pointer"
                  :class="activeCimsThemeId === 'custom' ? 'border-primary bg-surface-variant' : ''" rounded="sm"
                  @click="activeCimsThemeId = 'custom'">
                  <div class="d-flex align-center" style="min-width: 0;">
                    <div class="preset-swatch mr-2">
                      <span :style="{ backgroundColor: cimsCustomTheme.bgColor }"></span>
                      <span :style="{ backgroundColor: cimsCustomTheme.accentColor }"></span>
                    </div>
                    <span class="text-body-2 font-weight-medium text-truncate">Custom</span>
                  </div>
                  <v-icon v-if="activeCimsThemeId === 'custom'" color="primary" size="16">mdi-check-circle</v-icon>
                </v-card>
              </v-col>
            </v-row>
          </div>

          <!-- Custom Color Settings -->
          <div v-if="activeCimsThemeId === 'custom'" class="border-t pt-3">
            <div class="d-flex align-center justify-space-between mb-2">
              <span class="text-caption text-medium-emphasis font-weight-bold text-uppercase">Custom Colors</span>
              <v-btn size="x-small" variant="text" color="secondary" prepend-icon="mdi-restore"
                @click="resetCimsCustomDefaults">
                Reset Defaults
              </v-btn>
            </div>
            <v-row dense>
              <v-col v-for="field in cimsCustomFields" :key="field.key" cols="12" sm="6">
                <div class="border rounded-sm pa-2">
                  <div class="text-caption font-weight-medium mb-1">{{ field.label }}</div>
                  <div class="d-flex align-center ga-2">
                    <label class="color-picker-swatch border">
                      <input v-model="cimsCustomTheme[field.key]" type="color" />
                    </label>
                    <v-text-field v-model="cimsCustomTheme[field.key]" :rules="[cimsHexColorRule]" maxlength="7"
                      density="compact" variant="outlined" hide-details="auto" placeholder="#0f172a"
                      class="flex-grow-1" />
                  </div>
                </div>
              </v-col>
            </v-row>
          </div>
        </v-card-text>

        <v-card-actions class="d-flex justify-space-between border-t px-4 py-3">
          <v-btn color="error" variant="text" prepend-icon="mdi-close" @click="cancelPersonalizeModal">
            Cancel
          </v-btn>
          <v-btn color="primary" variant="flat" prepend-icon="mdi-content-save" :disabled="!isCimsCustomValid"
            @click="saveCimsThemeSettings">
            Save & Apply
          </v-btn>
        </v-card-actions>
      </v-card>
    </v-dialog>

    <!-- Student Examinations Center Component -->
    <StudentExaminations v-model="showExaminationsCenter" :default-tab="examCenterDefaultTab" />
    <ExitPasswordDialog v-model="showLogoutPasswordDialog" mode="logout" @verified-logout="signOut" />
    <TechVocabularyDialog v-model="showVocabularyDialog" />
    <TeacherAttendanceDialog v-model="showTeacherAttendance" />
    <TeacherAccountsDialog v-model="showTeacherAccounts" />
    <TeacherQuestionsDialog v-model="showTeacherQuestions" />
  </div>
</template>

<script setup>
import { ref, reactive, onMounted, onUnmounted, computed, watch } from 'vue'
import { useAuthStore } from '../../stores/auth'
import { useSetupStore } from '../../stores/setup'
import { useClock } from '../../composables/useClock'
import { useSystemSettings } from '../../composables/useSystemSettings'
import { useMonitoring } from '../../composables/useMonitoring'
import { useLabTimer } from '../../composables/useLabTimer'
import { invoke } from '@tauri-apps/api/core'
import TeacherScreen from './TeacherScreen.vue'
import StudentExaminations from './StudentExaminations.vue'
import ExitPasswordDialog from '../../components/ExitPasswordDialog.vue'
const showLogoutPasswordDialog = ref(false)
import DesktopVectorWallpaper from '../../components/DesktopVectorWallpaper.vue'
import DesktopHighlightCard from '../../components/DesktopHighlightCard.vue'
import TaskbarSyncIndicator from '../../components/TaskbarSyncIndicator.vue'
import TechVocabularyDialog from '../../components/TechVocabularyDialog.vue'
import TeacherAttendanceDialog from '../teacher/TeacherAttendanceDialog.vue'
import TeacherAccountsDialog from '../teacher/TeacherAccountsDialog.vue'
import TeacherQuestionsDialog from '../teacher/TeacherQuestionsDialog.vue'
import NotificationHistoryDialog from '../../components/NotificationHistoryDialog.vue'
import maleAvatar from '../../assets/male.png'
import femaleAvatar from '../../assets/female.png'
import teacherMaleAvatar from '../../assets/teacher_male.png'
import teacherFemaleAvatar from '../../assets/teacher_female.png'

const authStore = useAuthStore()
const showTeacherAttendance = ref(false)
const showTeacherAccounts = ref(false)
const showTeacherQuestions = ref(false)
const setupStore = useSetupStore()

const showExaminationsCenter = ref(false)
const examCenterDefaultTab = ref('exams')

function formatDateTime(dateStr) {
  if (!dateStr) return "N/A";
  try {
    const d = new Date(dateStr);
    if (isNaN(d.getTime())) return dateStr;
    const day = String(d.getDate()).padStart(2, '0');
    const month = String(d.getMonth() + 1).padStart(2, '0');
    const year = d.getFullYear();
    let hours = d.getHours();
    const minutes = String(d.getMinutes()).padStart(2, '0');
    const ampm = hours >= 12 ? 'PM' : 'AM';
    hours = hours % 12;
    hours = hours ? hours : 12;
    return `${day}-${month}-${year} ${hours}:${minutes} ${ampm}`;
  } catch (e) {
    return dateStr;
  }
}


const userName = computed(() => {
  if (authStore.user) {
    if (authStore.user.first_name) {
      return `${authStore.user.first_name} ${authStore.user.last_name || ''}`.trim();
    }
    return authStore.user.login_id || 'Student';
  }
  return 'Student';
})


const userAvatar = computed(() => {
  if (authStore.user?.avatar) {
    return authStore.user.avatar;
  }
  const isTeacher = authStore.user?.role_id === 2;
  const gender = (authStore.user?.gender || "Male").toLowerCase();
  if (isTeacher) {
    return gender === "female" ? teacherFemaleAvatar : teacherMaleAvatar;
  } else {
    return gender === "female" ? femaleAvatar : maleAvatar;
  }
})

// Panel state
const launcherOpen = ref(false)
const controlHubOpen = ref(false)

const searchQuery = ref('')

const searchResults = computed(() => {
  const q = searchQuery.value.toLowerCase().trim()
  if (!q) return []
  const items = []
  for (const icon of (desktopIcons.value || [])) {
    if (icon.label && icon.label.toLowerCase().includes(q)) {
      items.push({ key: `sc-${icon.id}`, label: icon.label, icon: icon.icon, kind: 'Shortcut', raw: icon, type: 'shortcut' })
    }
  }
  for (const app of (installedApps.value || [])) {
    if (app.name && app.name.toLowerCase().includes(q)) {
      items.push({ key: `app-${app.name}`, label: app.name, icon: 'mdi-application', kind: 'App', raw: app, type: 'app' })
    }
  }
  return items.slice(0, 8)
})

async function handleSearchSelect(item) {
  searchQuery.value = ''
  if (item.type === 'shortcut') {
    await handleShortcutClick(item.raw)
  } else {
    await handleAppClick(item.raw)
  }
}

async function handleSearchEnter() {
  if (searchResults.value.length > 0) {
    await handleSearchSelect(searchResults.value[0])
  }
}

// Context menu state
const contextMenu = reactive({
  show: false,
  x: 0,
  y: 0
})
const activeSubmenu = ref(null)

// Use systemSettings store properties (which are persistent)
const { brightness, isDark, desktopIconSize: iconSize, desktopSortBy: sortBy, setDarkTheme } = useSystemSettings()

const computedIconSize = computed(() => {
  if (iconSize.value === 'small') return 24
  if (iconSize.value === 'large') return 48
  return 34
})

const iconSizeClass = computed(() => `size-${iconSize.value}`)

function setIconSize(size) {
  iconSize.value = size
  contextMenu.show = false
}

function setSortBy(sortType) {
  sortBy.value = sortType
  contextMenu.show = false
}

const cimsThemes = ref([
  { id: 'cyber', name: 'Cyber Grid', primaryColor: '#0d0b21', secondaryColor: '#ec4899', vectorPattern: 'cyber' },
  { id: 'space', name: 'Cosmic Orbit', primaryColor: '#080d1a', secondaryColor: '#38bdf8', vectorPattern: 'space' },
  { id: 'code', name: 'Dev Matrix', primaryColor: '#0a1914', secondaryColor: '#10b981', vectorPattern: 'code' },
  { id: 'campus', name: 'Study Studio', primaryColor: '#1b1429', secondaryColor: '#f59e0b', vectorPattern: 'campus' },
  { id: 'botanic', name: 'Mint Flora', primaryColor: '#0b221e', secondaryColor: '#14b8a6', vectorPattern: 'botanic' },
  { id: 'classic', name: 'Classic Slate', primaryColor: '#131a2e', secondaryColor: '#06b6d4' },
])

const activeCimsThemeId = ref('cyber')
const showPersonalizeDialog = ref(false)
const cimsThemeIdBackup = ref('cyber')
const cimsIsDarkBackup = ref(false)
const DEFAULT_CIMS_CUSTOM_THEME = {
  bgColor: '#0f172a',
  taskbarBg: '#090d16',
  panelBg: '#131c31',
  accentColor: '#06b6d4',
}
const cimsCustomTheme = ref({ ...DEFAULT_CIMS_CUSTOM_THEME })
const cimsCustomThemeBackup = ref(null)

const cimsCustomFields = [
  { key: 'bgColor', label: 'Desktop Wallpaper' },
  { key: 'taskbarBg', label: 'Taskbar Background' },
  { key: 'panelBg', label: 'Launcher & Control Hub' },
  { key: 'accentColor', label: 'Accent / Highlight' },
]

const CIMS_HEX_RE = /^#[0-9A-Fa-f]{6}$/
function cimsHexColorRule(val) {
  return CIMS_HEX_RE.test((val || '').trim()) || 'Use #RRGGBB'
}

const isCimsCustomValid = computed(() => {
  if (activeCimsThemeId.value !== 'custom') return true
  return cimsCustomFields.every((f) => CIMS_HEX_RE.test((cimsCustomTheme.value[f.key] || '').trim()))
})

const activeCimsVectorPattern = computed(() => {
  return cimsThemes.value.find((t) => t.id === activeCimsThemeId.value)?.vectorPattern ?? null
})

const previewCimsThemePalette = computed(() => {
  if (activeCimsThemeId.value === 'custom') {
    return cimsCustomTheme.value
  }
  const preset = cimsThemes.value.find((t) => t.id === activeCimsThemeId.value) || cimsThemes.value[0]
  if (!isDark.value) {
    return {
      bgColor: '#e2ebf0',
      taskbarBg: '#dce1eb',
      panelBg: '#f0f4f8',
      accentColor: preset.secondaryColor,
    }
  }
  return {
    bgColor: preset.primaryColor,
    taskbarBg: preset.primaryColor,
    panelBg: preset.primaryColor,
    accentColor: preset.secondaryColor,
  }
})

const cimsCustomThemeStyles = computed(() => {
  if (activeCimsThemeId.value !== 'custom') return {}
  return {
    '--cims-bg-color': cimsCustomTheme.value.bgColor,
    '--cims-taskbar-bg': cimsCustomTheme.value.taskbarBg,
    '--cims-panel-bg': cimsCustomTheme.value.panelBg,
    '--cims-accent-color': cimsCustomTheme.value.accentColor,
  }
})

function openPersonalizeModal() {
  closeAllPanels()
  cimsCustomThemeBackup.value = { ...cimsCustomTheme.value }
  cimsThemeIdBackup.value = activeCimsThemeId.value
  cimsIsDarkBackup.value = isDark.value
  showPersonalizeDialog.value = true
}

function cancelPersonalizeModal() {
  if (cimsCustomThemeBackup.value) {
    cimsCustomTheme.value = { ...cimsCustomThemeBackup.value }
  }
  activeCimsThemeId.value = cimsThemeIdBackup.value
  setDarkTheme(cimsIsDarkBackup.value)
  showPersonalizeDialog.value = false
}

function resetCimsCustomDefaults() {
  cimsCustomTheme.value = { ...DEFAULT_CIMS_CUSTOM_THEME }
}

function saveCimsThemeSettings() {
  if (!isCimsCustomValid.value) return
  const loginId = authStore.user?.login_id || 'guest'
  localStorage.setItem(`cims-ui-custom-theme-${loginId}`, JSON.stringify(cimsCustomTheme.value))
  localStorage.setItem(`cims-ui-theme-id-${loginId}`, activeCimsThemeId.value)
  showPersonalizeDialog.value = false
}

function changeCimsTheme(themeId) {
  const loginId = authStore.user?.login_id || 'guest'
  activeCimsThemeId.value = themeId
  localStorage.setItem(`cims-ui-theme-id-${loginId}`, themeId)
  contextMenu.show = false
}

// Watch sortBy to apply sorting dynamically
watch(sortBy, () => {
  if (desktopIcons.value) {
    applySorting()
  }
})

function applySorting() {
  if (sortBy.value === 'name') {
    desktopIcons.value.sort((a, b) => a.label.toLowerCase().localeCompare(b.label.toLowerCase()))
  } else {
    // default: defaults first (id < 10), then shortcuts sorted by name
    const defaults = desktopIcons.value.filter(i => i.id < 10)
    const shortcuts = desktopIcons.value.filter(i => i.id >= 10)
    defaults.sort((a, b) => a.id - b.id)
    shortcuts.sort((a, b) => a.label.toLowerCase().localeCompare(b.label.toLowerCase()))
    desktopIcons.value = [...defaults, ...shortcuts]
  }
}

function showContextMenu(e) {
  const target = e.target
  if (
    target &&
    target.closest(
      '.desktop-icon, .taskbar, .launcher, .control-hub, .context-menu, .taskbar-search-results, .v-overlay'
    )
  ) {
    closeAllPanels()
    return
  }
  closeAllPanels()
  contextMenu.show = true
  contextMenu.x = e.clientX
  contextMenu.y = e.clientY
  activeSubmenu.value = null
}

async function handleRefresh() {
  closeAllPanels()
  contextMenu.show = false
  await fetchNotifications()

  try {
    desktopIcons.value = [
      { id: 1, icon: 'mdi-monitor', label: 'My Device', path: 'shell:MyComputerFolder' },
      { id: 2, icon: 'mdi-delete-outline', label: 'Trash', path: 'shell:RecycleBinFolder' },
      { id: 3, icon: 'mdi-file-document-outline', label: 'Documents', path: 'shell:Personal' },
      { id: 4, icon: 'mdi-cloud-outline', label: 'Cloud Drive', path: 'shell:Profile' },
      { id: 101, icon: 'mdi-account-box-outline', label: 'My Profile' },
      { id: 102, icon: 'mdi-cash-register', label: 'My Fees' },
      { id: 103, icon: 'mdi-history', label: 'Login History' },
      { id: 104, icon: 'mdi-book-alphabet', label: 'Tech Vocabulary' }
    ]
    const shortcuts = await invoke('get_desktop_shortcuts')
    let idCounter = 10
    for (const shortcut of shortcuts) {
      desktopIcons.value.push({
        id: idCounter++,
        icon: getAppIcon(shortcut.name),
        iconUrl: shortcut.icon,
        label: shortcut.name,
        path: shortcut.path
      })
    }
    applySorting()
  } catch (err) {
    console.error('Failed to refresh desktop shortcuts:', err)
  }
}

// Use clock composable
const { currentTime, currentDate } = useClock()
const { remainingSeconds, formattedRemaining, labWarning } = useLabTimer()

// Use monitoring composable
const {
  wsStatus,
  isTeacherSharing,
  teacherFrame,
  chatMessages,
  receivedFiles,
  adminAlert,
  sendChat,
  stopMonitoring,
  startMonitoring,
} = useMonitoring()

const showAdminAlert = computed({
  get: () => adminAlert.value !== null,
  set: () => { /* cleared by timeout */ },
})

async function handleSendFile() {
  // Use browser file input for simplicity (no Tauri dialog plugin needed)
  const input = document.createElement('input')
  input.type = 'file'
  input.onchange = async () => {
    const file = input.files?.[0]
    if (file) {
      // Read file path — for Tauri we need the actual path
      // Since browser file input doesn't give path, we use a workaround:
      // Save to temp and invoke send_file_to_host
      // For now, log it - file sending works via the Tauri command
      console.log('File selected:', file.name)
    }
  }
  input.click()
}

const installedApps = ref([])

function getAppIcon(name) {
  const n = name.toLowerCase();
  if (n.includes("chrome")) return "mdi-google-chrome";
  if (n.includes("edge")) return "mdi-compass-outline";
  if (n.includes("firefox")) return "mdi-firefox";
  if (n.includes("word")) return "mdi-file-word-outline";
  if (n.includes("excel")) return "mdi-file-excel-outline";
  if (n.includes("powerpoint")) return "mdi-file-powerpoint-outline";
  if (n.includes("paint")) return "mdi-palette-outline";
  if (n.includes("notepad")) return "mdi-file-document-edit-outline";
  if (n.includes("calculator")) return "mdi-calculator-variant-outline";
  if (n.includes("calendar")) return "mdi-calendar-outline";
  if (n.includes("camera")) return "mdi-camera-outline";
  if (n.includes("settings") || n.includes("control panel")) return "mdi-cog-outline";
  if (n.includes("store")) return "mdi-storefront-outline";
  if (n.includes("mail") || n.includes("outlook")) return "mdi-email-outline";
  if (n.includes("folder") || n.includes("file explorer")) return "mdi-folder-outline";
  if (n.includes("terminal") || n.includes("cmd") || n.includes("powershell")) return "mdi-console";
  if (n.includes("code") || n.includes("vs code") || n.includes("visual studio")) return "mdi-xml";
  if (n.includes("discord")) return "mdi-discord";
  if (n.includes("steam")) return "mdi-steam";
  if (n.includes("spotify")) return "mdi-spotify";
  return "mdi-application-outline";
}

async function handleAppClick(app) {
  console.log('Launching app:', app.name);
  try {
    await invoke('launch_app', { path: app.path });
  } catch (err) {
    console.error('Failed to launch app:', err);
  }
  closeAllPanels();
}

async function handleShortcutClick(icon) {
  console.log('Desktop icon double-clicked:', icon.label);
  if (icon.id === 101) {
    await openProfileDialog();
  } else if (icon.id === 102) {
    await openFeesDialog();
  } else if (icon.id === 103) {
    await openLoginHistoryDialog();
  } else if (icon.id === 104) {
    showVocabularyDialog.value = true;
  } else if (icon.id === 201) {
    showTeacherAttendance.value = true;
  } else if (icon.id === 202) {
    showTeacherAccounts.value = true;
  } else if (icon.id === 203) {
    showTeacherQuestions.value = true;
  } else if (icon.label === 'Examinations') {
    examCenterDefaultTab.value = 'exams';
    showExaminationsCenter.value = true;
  } else if (icon.label === 'Results') {
    examCenterDefaultTab.value = 'results';
    showExaminationsCenter.value = true;
  } else if (icon.path) {
    try {
      await invoke('launch_app', { path: icon.path });
    } catch (err) {
      console.error('Failed to launch app:', err);
    }
  }
}

function buildBaseDesktopIcons() {
  const isTeacher = authStore.user?.role_id === 2
  const base = [
    { id: 1, icon: 'mdi-monitor', label: 'My Device', path: 'shell:MyComputerFolder' },
    { id: 2, icon: 'mdi-delete-outline', label: 'Trash', path: 'shell:RecycleBinFolder' },
    { id: 3, icon: 'mdi-file-document-outline', label: 'Documents', path: 'shell:Personal' },
    { id: 4, icon: 'mdi-cloud-outline', label: 'Cloud Drive', path: 'shell:Profile' },
  ]
  if (isTeacher) {
    return [
      ...base,
      { id: 201, icon: 'mdi-calendar-check-outline', label: 'Attendance' },
      { id: 202, icon: 'mdi-currency-inr', label: 'Accounts' },
      { id: 203, icon: 'mdi-help-circle-outline', label: 'Questions' },
      { id: 103, icon: 'mdi-history', label: 'Login History' },
    ]
  }
  return [
    ...base,
    { id: 101, icon: 'mdi-account-box-outline', label: 'My Profile' },
    { id: 102, icon: 'mdi-cash-register', label: 'My Fees' },
    { id: 103, icon: 'mdi-history', label: 'Login History' },
    { id: 104, icon: 'mdi-book-alphabet', label: 'Tech Vocabulary' },
  ]
}

// Desktop icons
const desktopIcons = ref(buildBaseDesktopIcons())

const showVocabularyDialog = ref(false)

// Pinned launcher apps
const pinnedApps = computed(() => {
  const isTeacher = authStore.user?.role_id === 2
  const roleApps = isTeacher
    ? [
        { id: 201, name: 'Attendance', icon: 'mdi-calendar-check-outline' },
        { id: 202, name: 'Accounts', icon: 'mdi-currency-inr' },
        { id: 203, name: 'Questions', icon: 'mdi-help-circle-outline' },
        { id: 13, name: 'Login History', icon: 'mdi-history' },
      ]
    : [
        { id: 1, name: 'My Profile', icon: 'mdi-account-box-outline' },
        { id: 2, name: 'My Fee', icon: 'mdi-cash-register' },
        { id: 13, name: 'Login History', icon: 'mdi-history' },
        { id: 14, name: 'Tech Vocabulary', icon: 'mdi-book-alphabet' },
        { id: 4, name: 'Examinations', icon: 'mdi-file-document-multiple-outline' },
        { id: 5, name: 'Results', icon: 'mdi-trophy-outline' },
      ]
  return [
    ...roleApps,
    { id: 3, name: 'Notifications', icon: 'mdi-bell-outline' },
    { id: 6, name: 'Settings', icon: 'mdi-cog-outline' },
    { id: 7, name: 'Calculator', icon: 'mdi-calculator-variant-outline', path: 'calc.exe' },
    { id: 8, name: 'Calendar', icon: 'mdi-calendar-outline', path: 'outlookcal:' },
    { id: 9, name: 'Docs', icon: 'mdi-file-document-edit-outline', path: 'notepad.exe' },
    { id: 10, name: 'Sheets', icon: 'mdi-table-large', path: 'excel.exe' },
    { id: 11, name: 'Presentation', icon: 'mdi-file-presentation-box', path: 'powerpnt.exe' },
    { id: 12, name: 'Live Lab', icon: 'mdi-monitor-screenshot' }
  ]
})

const taskbarApps = ref([
  { id: 1, name: 'Files', icon: 'mdi-folder-outline' },
  { id: 2, name: 'Browser', icon: 'mdi-compass-outline' },
  { id: 3, name: 'Mail', icon: 'mdi-email-outline' },
  { id: 4, name: 'Store', icon: 'mdi-storefront-outline' },
  { id: 5, name: 'Settings', icon: 'mdi-cog-outline' }
])

const notifications = ref([])

const dbPath = computed(() => {
  if (setupStore.dbType === "sqlite") {
    return setupStore.sqlitePath;
  } else {
    return `mysql://${setupStore.mysqlUser}:${setupStore.mysqlPass}@${setupStore.mysqlHost}:${setupStore.mysqlPort}/${setupStore.mysqlDb}`;
  }
});

let notifFetchInFlight = false;
async function fetchNotifications() {
  if (!setupStore.isConfigured || notifFetchInFlight) return;
  notifFetchInFlight = true;
  try {
    const list = await invoke("get_client_notifications", {
      dbType: setupStore.dbType,
      dbPath: dbPath.value
    });
    notifications.value = list;
  } catch (err) {
    console.error("Failed to fetch notifications from database:", err);
  } finally {
    notifFetchInFlight = false;
  }
}

const showNotifDialog = ref(false);
const selectedNotification = ref(null);

const showHistoryDialog = ref(false);
const historyNotifications = ref([]);

async function openHistoryDialog() {
  closeAllPanels();
  try {
    const list = await invoke("get_all_client_notifications", {
      dbType: setupStore.dbType,
      dbPath: dbPath.value
    });
    historyNotifications.value = list;
    showHistoryDialog.value = true;
  } catch (err) {
    console.error("Failed to fetch notification history:", err);
  }
}

async function clearAllNotificationsFromHistory() {
  await clearAllNotifications();
  await openHistoryDialog();
}

async function showNotificationDetailFromHistory(notif) {
  selectedNotification.value = {
    id: notif.id,
    title: notif.title,
    body: notif.body,
    created_at: notif.created_at
  };
  showNotifDialog.value = true;
  if (!notif.is_read) {
    await dismissNotification(notif.id);
    try {
      const list = await invoke("get_all_client_notifications", {
        dbType: setupStore.dbType,
        dbPath: dbPath.value
      });
      historyNotifications.value = list;
    } catch (err) {
      console.error("Failed to refresh history after marking read:", err);
    }
  }
}

async function showNotificationDetail(notif) {
  selectedNotification.value = notif;
  showNotifDialog.value = true;
  await dismissNotification(notif.id);
}

const showAlertInfoDialog = ref(false);
const alertInfoTitle = ref("");
const alertInfoMessage = ref("");

const showProfileDialog = ref(false);
const loadingProfile = ref(false);
const profileError = ref("");
const studentProfile = ref(null);

const displayProfileAvatar = computed(() => {
  if (studentProfile.value?.avatar) {
    return studentProfile.value.avatar;
  }
  const isTeacher = authStore.user?.role_id === 2;
  const gender = (studentProfile.value?.gender || authStore.user?.gender || "Male").toLowerCase();
  if (isTeacher) {
    return gender === "female" ? teacherFemaleAvatar : teacherMaleAvatar;
  } else {
    return gender === "female" ? femaleAvatar : maleAvatar;
  }
});

const showFeesDialog = ref(false);
const loadingFees = ref(false);
const feesError = ref("");
const studentFeeDetails = ref(null);

// Login History state
const showLoginHistoryDialog = ref(false);
const loadingLoginHistory = ref(false);
const loginHistoryError = ref("");
const loginHistoryList = ref([]);
const loginHistorySearch = ref("");
const loginHistoryPage = ref(1);
const loginHistoryItemsPerPage = ref(10);

const filteredLoginHistory = computed(() => {
  if (!loginHistoryList.value) return [];
  const q = loginHistorySearch.value.toLowerCase().trim();
  if (!q) return loginHistoryList.value;
  return loginHistoryList.value.filter(item => {
    return (
      (item.pc_name || "").toLowerCase().includes(q) ||
      (item.pc_user_name || "").toLowerCase().includes(q) ||
      (item.ip_address || "").toLowerCase().includes(q) ||
      (item.login_at || "").toLowerCase().includes(q) ||
      (item.logout_at || "").toLowerCase().includes(q)
    );
  });
});

const totalLoginHistoryPages = computed(() => {
  return Math.ceil(filteredLoginHistory.value.length / loginHistoryItemsPerPage.value) || 1;
});

const paginatedLoginHistory = computed(() => {
  const start = (loginHistoryPage.value - 1) * loginHistoryItemsPerPage.value;
  const end = start + loginHistoryItemsPerPage.value;
  return filteredLoginHistory.value.slice(start, end);
});

async function openLoginHistoryDialog() {
  if (!authStore.user?.id) {
    loginHistoryError.value = "No student logged in.";
    showLoginHistoryDialog.value = true;
    return;
  }
  showLoginHistoryDialog.value = true;
  loadingLoginHistory.value = true;
  loginHistoryError.value = "";
  loginHistoryPage.value = 1;
  loginHistorySearch.value = "";
  try {
    const list = await invoke("get_login_history", {
      dbType: setupStore.dbType,
      dbPath: dbPath.value,
      userId: authStore.user.id
    });
    loginHistoryList.value = list;
  } catch (err) {
    console.error("Failed to load login history:", err);
    loginHistoryError.value = String(err);
  } finally {
    loadingLoginHistory.value = false;
  }
}

const showChangePasswordDialog = ref(false);
const changingPassword = ref(false);
const changePasswordError = ref("");
const changePasswordSuccess = ref("");
const currentPassword = ref("");
const newPassword = ref("");
const confirmPassword = ref("");
const showCurrentPassword = ref(false);
const showNewPassword = ref(false);

function openChangePasswordDialog() {
  currentPassword.value = "";
  newPassword.value = "";
  confirmPassword.value = "";
  changePasswordError.value = "";
  changePasswordSuccess.value = "";
  showChangePasswordDialog.value = true;
}

async function handleChangePassword() {
  changePasswordError.value = "";
  changePasswordSuccess.value = "";

  if (!currentPassword.value) {
    changePasswordError.value = "Please enter your current password";
    return;
  }
  if (!newPassword.value) {
    changePasswordError.value = "Please enter a new password";
    return;
  }
  if (newPassword.value.length < 2) {
    changePasswordError.value = "New password must be at least 2 characters";
    return;
  }
  if (newPassword.value !== confirmPassword.value) {
    changePasswordError.value = "New passwords do not match";
    return;
  }
  if (currentPassword.value === newPassword.value) {
    changePasswordError.value = "New password must be different from current password";
    return;
  }

  changingPassword.value = true;
  try {
    const msg = await invoke("change_student_password", {
      dbType: setupStore.dbType,
      dbPath: dbPath.value,
      loginId: authStore.user?.login_id || "",
      currentPassword: currentPassword.value,
      newPassword: newPassword.value,
    });
    changePasswordSuccess.value = String(msg);
    currentPassword.value = "";
    newPassword.value = "";
    confirmPassword.value = "";
  } catch (err) {
    console.error("Change password failed:", err);
    changePasswordError.value = String(err);
  } finally {
    changingPassword.value = false;
  }
}

async function openProfileDialog() {
  if (!authStore.user?.id) {
    profileError.value = "No student logged in.";
    showProfileDialog.value = true;
    return;
  }
  showProfileDialog.value = true;
  loadingProfile.value = true;
  profileError.value = "";
  try {
    const detail = await invoke("get_student_profile", {
      dbType: setupStore.dbType,
      dbPath: dbPath.value,
      studentId: authStore.user.id
    });
    studentProfile.value = detail;
  } catch (err) {
    console.error("Failed to load student profile:", err);
    profileError.value = String(err);
  } finally {
    loadingProfile.value = false;
  }
}

async function openFeesDialog() {
  if (!authStore.user?.id) {
    feesError.value = "No student logged in.";
    showFeesDialog.value = true;
    return;
  }
  showFeesDialog.value = true;
  loadingFees.value = true;
  feesError.value = "";
  try {
    const details = await invoke("get_student_fee_details", {
      dbType: setupStore.dbType,
      dbPath: dbPath.value,
      studentId: authStore.user.id
    });
    studentFeeDetails.value = details;
  } catch (err) {
    console.error("Failed to load student fees:", err);
    feesError.value = String(err);
  } finally {
    loadingFees.value = false;
  }
}

async function dismissNotification(id) {
  try {
    await invoke("mark_client_notification_read", {
      dbType: setupStore.dbType,
      dbPath: dbPath.value,
      notificationId: id
    });
    await fetchNotifications();
  } catch (err) {
    console.error("Failed to dismiss notification:", err);
  }
}

async function clearAllNotifications() {
  try {
    await invoke("mark_all_client_notifications_read", {
      dbType: setupStore.dbType,
      dbPath: dbPath.value
    });
    await fetchNotifications();
  } catch (err) {
    console.error("Failed to clear all notifications:", err);
  }
}

const quickActions = reactive([
  { id: 1, label: 'Wi-Fi', icon: 'mdi-wifi', active: true },
  { id: 2, label: 'Bluetooth', icon: 'mdi-bluetooth', active: false },
  { id: 3, label: 'Airplane', icon: 'mdi-airplane', active: false },
  { id: 4, label: 'Dark mode', icon: 'mdi-weather-night', active: isDark.value },
  { id: 5, label: 'Class Connect+', icon: 'mdi-lan-connect', active: false },
  { id: 6, label: 'Focus', icon: 'mdi-moon-waning-crescent', active: false }
])

watch(() => quickActions[3].active, (isNight) => {
  setDarkTheme(isNight)
})

watch(isDark, (newVal) => {
  quickActions[3].active = newVal
})

watch(wsStatus, (status) => {
  const isConnected = status !== "disconnected";
  const qa = quickActions.find((q) => q.label === "Class Connect+");
  if (qa) {
    qa.active = isConnected;
  }
}, { immediate: true });

async function handleQuickActionClick(qa) {
  if (qa.label === "Class Connect+") {
    if (qa.active) {
      setupStore.isClassConnectEnabled = false;
      await stopMonitoring();
    } else {
      setupStore.isClassConnectEnabled = true;
      await startMonitoring();
    }
  } else {
    qa.active = !qa.active;
  }
}

function toggleLauncher() {
  launcherOpen.value = !launcherOpen.value
  if (launcherOpen.value) controlHubOpen.value = false
}
function toggleControlHub() {
  controlHubOpen.value = !controlHubOpen.value
  if (controlHubOpen.value) launcherOpen.value = false
}
function closeAllPanels() {
  launcherOpen.value = false
  controlHubOpen.value = false
  contextMenu.show = false
  searchQuery.value = ''
}
async function openApp(app) {
  console.log('Opening app:', app.name)
  launcherOpen.value = false

  if (app.name === 'My Profile') {
    await openProfileDialog()
  } else if (app.name === 'My Fee') {
    await openFeesDialog()
  } else if (app.name === 'Attendance') {
    showTeacherAttendance.value = true
  } else if (app.name === 'Accounts') {
    showTeacherAccounts.value = true
  } else if (app.name === 'Questions') {
    showTeacherQuestions.value = true
  } else if (app.name === 'Login History') {
    await openLoginHistoryDialog()
  } else if (app.name === 'Tech Vocabulary') {
    showVocabularyDialog.value = true
  } else if (app.name === 'Notifications') {
    await openHistoryDialog()
  } else if (app.name === 'Settings') {
    toggleControlHub()
  } else if (app.name === 'Examinations') {
    examCenterDefaultTab.value = 'exams'
    showExaminationsCenter.value = true
  } else if (app.name === 'Results') {
    examCenterDefaultTab.value = 'results'
    showExaminationsCenter.value = true
  } else if (app.name === 'Live Lab') {
    alertInfoTitle.value = "Live Lab"
    alertInfoMessage.value = "Live Lab portal is active. Waiting for instructor stream invitation."
    showAlertInfoDialog.value = true
  } else if (app.path) {
    try {
      await invoke('launch_app', { path: app.path })
    } catch (err) {
      console.error('Failed to launch pinned app:', err)
    }
  }
}
async function signOut() {
  stopMonitoring()
  if (authStore.user?.login_history_id) {
    const dbPathVal = setupStore.dbType === "sqlite"
      ? setupStore.sqlitePath
      : `mysql://${setupStore.mysqlUser}:${setupStore.mysqlPass}@${setupStore.mysqlHost}:${setupStore.mysqlPort}/${setupStore.mysqlDb}`;
    try {
      await invoke("logout", {
        dbType: setupStore.dbType,
        dbPath: dbPathVal,
        loginHistoryId: authStore.user.login_history_id,
      });
    } catch (err) {
      console.error("Failed to update logout history:", err);
    }
  }
  authStore.logout()
  console.log('Signed out')
}

function handleKeydown(e) {
  if (e.key === 'Escape') closeAllPanels()
}

let notifIntervalId = null;
let notifPollStopped = false;
// Poll every 30s (+ up to 10s jitter), scheduled only after the previous
// fetch finishes so a slow DB cannot stack overlapping invokes.
function scheduleNotificationPoll() {
  notifIntervalId = setTimeout(async () => {
    await fetchNotifications();
    if (!notifPollStopped) scheduleNotificationPoll();
  }, 30000 + Math.floor(Math.random() * 10000));
}

onMounted(async () => {
  window.addEventListener('keydown', handleKeydown)

  const loginId = authStore.user?.login_id || 'guest'
  const savedCimsTheme = localStorage.getItem(`cims-ui-theme-id-${loginId}`)
  if (savedCimsTheme && (savedCimsTheme === 'custom' || cimsThemes.value.some((t) => t.id === savedCimsTheme))) {
    activeCimsThemeId.value = savedCimsTheme
  }
  const savedCimsCustom = localStorage.getItem(`cims-ui-custom-theme-${loginId}`)
  if (savedCimsCustom) {
    try {
      cimsCustomTheme.value = JSON.parse(savedCimsCustom)
    } catch (e) {
      console.error('Failed to parse CIMS custom theme:', e)
    }
  }

  // Fetch database notifications initially and poll periodically
  await fetchNotifications();
  scheduleNotificationPoll();

  try {
    const apps = await invoke('get_installed_apps');
    installedApps.value = apps;
  } catch (err) {
    console.error('Failed to fetch installed apps:', err);
  }

  try {
    const shortcuts = await invoke('get_desktop_shortcuts');
    let idCounter = 10;
    for (const shortcut of shortcuts) {
      desktopIcons.value.push({
        id: idCounter++,
        icon: getAppIcon(shortcut.name),
        iconUrl: shortcut.icon,
        label: shortcut.name,
        path: shortcut.path
      });
    }
    applySorting();
  } catch (err) {
    console.error('Failed to fetch desktop shortcuts:', err);
  }
})

onUnmounted(() => {
  window.removeEventListener('keydown', handleKeydown)
  notifPollStopped = true;
  if (notifIntervalId) {
    clearTimeout(notifIntervalId);
  }
})
</script>

<style scoped>
.desktop {
  width: 100vw;
  height: 100vh;
  position: relative;
  overflow: hidden;
  background: radial-gradient(ellipse at top, #131a2e 0%, #060810 70%);
  font-family: 'Segoe UI', 'Inter', Roboto, Arial, sans-serif;
  user-select: none;
}

.glow-orb {
  position: absolute;
  border-radius: 50%;
  pointer-events: none;
  filter: blur(140px);
}

.orb-a {
  width: 600px;
  height: 600px;
  top: -200px;
  left: -100px;
  background: rgba(6, 229, 240, 0.08);
}

.orb-b {
  width: 500px;
  height: 500px;
  bottom: -150px;
  right: -100px;
  background: rgba(155, 92, 255, 0.06);
}

/* ---------- Desktop icons ---------- */
.desktop-icons {
  position: absolute;
  z-index: 1;
  left: 20px;
  top: 20px;
  display: flex;
  flex-direction: column;
  flex-wrap: wrap;
  align-content: flex-start;
  gap: 16px;
  max-height: calc(100vh - 100px);
  z-index: 2;
}

.desktop-icon {
  display: flex;
  flex-direction: column;
  align-items: center;
  padding: 8px 4px;
  border-radius: 6px;
  cursor: pointer;
  text-align: center;
}

.desktop-icon.size-small {
  width: 66px;
}

.desktop-icon.size-medium {
  width: 76px;
}

.desktop-icon.size-large {
  width: 88px;
}

.desktop-icon span {
  margin-top: 6px;
  font-size: 0.72rem;
  color: #fff;
  display: -webkit-box;
  line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
  text-overflow: ellipsis;
  word-break: break-word;
  line-height: 1.2;
  max-width: 100%;
}

.desktop-icon-img {
  image-rendering: -webkit-optimize-contrast;
  image-rendering: crisp-edges;
}

.desktop-icon:hover,
.desktop-icon:focus {
  background: rgba(255, 255, 255, 0.1);
  outline: none;
}

/* ---------- Taskbar ---------- */
.taskbar {
  position: absolute;
  left: 0;
  right: 0;
  bottom: 0;
  height: 44px;
  display: flex;
  align-items: center;
  gap: 6px;
    padding: 0 4px 0 8px;
  background: #0a0e1a;
  border-top: 1px solid rgba(255, 255, 255, 0.1);
  z-index: 20;
}

.launcher-btn {
  color: var(--cims-accent-color, #38bdf8) !important;
    border-radius: 4px !important;
    width: 34px !important;
    height: 34px !important;
}

.launcher-btn:hover,
.launcher-btn.active {
  background: rgba(255, 255, 255, 0.1) !important;
  }
  
  .desktop.light-theme .launcher-btn:hover,
  .desktop.light-theme .launcher-btn.active {
    background: rgba(0, 0, 0, 0.08) !important;
}

.taskbar-search {
  width: 240px;
    max-width: 28vw;
}

.taskbar-search-results {
  position: fixed;
  bottom: 50px;
    left: 48px;
  width: 300px;
  max-height: 340px;
  overflow-y: auto;
  z-index: 2500;
}

.taskbar-search :deep(.v-field) {
  border-radius: 4px;
    background: rgba(255, 255, 255, 0.07);
    min-height: 30px !important;
    height: 30px !important;
  }
  
  .taskbar-search :deep(.v-field__input) {
    min-height: 30px !important;
    padding-top: 0 !important;
    padding-bottom: 0 !important;
    font-size: 0.78rem;
}

.taskbar-search :deep(input) {
  color: #fff;
  font-size: 0.78rem;
}

.taskbar-search :deep(.v-icon) {
  color: rgba(255, 255, 255, 0.7);
  font-size: 16px;
  }
  
  .taskbar-divider {
    width: 1px;
    height: 22px;
    background: rgba(255, 255, 255, 0.12);
    margin: 0 2px;
    flex-shrink: 0;
  }
  
  .desktop.light-theme .taskbar-divider {
    background: rgba(0, 0, 0, 0.12);
}

.taskbar-apps {
  display: flex;
  align-items: center;
  gap: 2px;
}

.taskbar-app-btn {
  color: #fff !important;
  border-radius: 4px !important;
    width: 34px !important;
    height: 34px !important;
}

.taskbar-app-btn:hover {
  background: rgba(255, 255, 255, 0.1) !important;
}

.desktop.light-theme .taskbar-app-btn:hover {
  background: rgba(0, 0, 0, 0.08) !important;
}

.taskbar-spacer {
  flex: 1 1 auto;
}

.taskbar-timer-chip {
  font-family: monospace;
  font-variant-numeric: tabular-nums;
  font-weight: 700;
  height: 26px !important;
}
.system-tray {
  display: flex;
  align-items: center;
  gap: 8px;
    padding: 0 8px;
    height: 34px;
  cursor: pointer;
  border-radius: 4px;
}

.system-tray:hover {
  background: rgba(255, 255, 255, 0.08);
}

.desktop.light-theme .system-tray:hover {
  background: rgba(0, 0, 0, 0.06);
}

.tray-minimize-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 24px;
  height: 24px;
  border: none;
  background: transparent;
  border-radius: 3px;
  cursor: pointer;
  padding: 0;
}

.tray-minimize-btn:hover {
  background: rgba(255, 255, 255, 0.14);
}

.desktop.light-theme .tray-minimize-btn:hover {
  background: rgba(0, 0, 0, 0.1);
}
.tray-icon {
  color: #fff !important;
}

.ws-status-dot {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  background: #666;
}

.ws-status-dot.connected {
  background: #4caf50;
}

.ws-status-dot.disconnected {
  background: #f44336;
}

.ws-status-dot.connecting,
.ws-status-dot.reconnecting {
  background: #ff9800;
}

.taskbar-clock {
  padding: 4px 10px;
    height: 34px;
    display: flex;
    flex-direction: column;
    justify-content: center;
  text-align: right;
  cursor: pointer;
  border-radius: 4px;
    line-height: 1.15;
}

.taskbar-clock:hover {
  background: rgba(255, 255, 255, 0.08);
}

.desktop.light-theme .taskbar-clock:hover {
  background: rgba(0, 0, 0, 0.06);
}
.clock-time {
  color: #fff;
  font-size: 0.76rem;
    font-weight: 600;
}

.clock-date {
  color: rgba(255, 255, 255, 0.65);
    font-size: 0.68rem;
  }
  
  .show-desktop-sliver {
    width: 5px;
    height: 100%;
    border-left: 1px solid rgba(255, 255, 255, 0.14);
    cursor: pointer;
    flex-shrink: 0;
  }
  
  .show-desktop-sliver:hover {
    background: rgba(255, 255, 255, 0.12);
  }
  
  .desktop.light-theme .show-desktop-sliver {
    border-left-color: rgba(0, 0, 0, 0.14);
  }
  
  .desktop.light-theme .show-desktop-sliver:hover {
    background: rgba(0, 0, 0, 0.08);
}

/* ---------- Launcher ---------- */
.launcher {
  position: absolute;
  left: 8px;
  bottom: 58px;
  width: 380px;
  max-width: 90vw;
  height: 480px;
  display: flex;
  flex-direction: column;
  background: #101422;
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 12px;
  box-shadow: 0 20px 60px rgba(0, 0, 0, 0.55);
  padding: 12px;
  z-index: 30;
  color: #fff;
  overflow: hidden;
}

.installed-apps-scroll {
  flex: 1 1 auto;
  overflow-y: auto;
  min-height: 0;
}

.launcher-header {
  display: flex;
  align-items: center;
  gap: 8px;
  border-radius: 6px;
  padding: 2px 4px;
}

.launcher-header.clickable-header {
  cursor: pointer;
}

.launcher-header.clickable-header:hover {
  background: rgba(255, 255, 255, 0.08);
}

.launcher-user-name {
  font-size: 0.82rem;
  font-weight: 500;
}

.pinned-apps-label {
  font-size: 0.7rem;
  color: rgba(255, 255, 255, 0.6);
  margin: 2px 0 4px;
}

.pinned-apps-grid {
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  gap: 6px;
}

.pinned-app-tile {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 2px;
  padding: 4px;
  aspect-ratio: 1 / 1;
  border-radius: 6px;
  cursor: pointer;
  background: rgba(255, 255, 255, 0.04);
  transition: background 0.15s ease, box-shadow 0.15s ease;
}

.pinned-app-tile span {
  font-size: 0.62rem;
  text-align: center;
  line-height: 1.1;
}

.pinned-app-tile:hover,
.pinned-app-tile:focus {
  background: rgba(255, 255, 255, 0.12);
  box-shadow: 0 0 12px rgba(155, 92, 255, 0.35);
  outline: none;
}

.launcher-footer {
  display: flex;
  justify-content: space-between;
  padding-top: 2px;
}

.footer-btn {
  color: #fff !important;
}

.footer-btn:hover {
  background: rgba(255, 255, 255, 0.1) !important;
}

/* ---------- Control Hub ---------- */
.control-hub {
  position: absolute;
  right: 8px;
  bottom: 58px;
  width: 340px;
  max-width: 90vw;
  max-height: 75vh;
  overflow-y: auto;
  background: #101422;
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 12px;
  box-shadow: 0 20px 60px rgba(0, 0, 0, 0.55);
  padding: 16px;
  z-index: 30;
  color: #fff;
}

.control-hub-title {
  font-size: 0.85rem;
  font-weight: 500;
  margin-bottom: 8px;
}

.notifications-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
  max-height: 220px;
  overflow-y: auto;
}

.notification-card {
  display: flex;
  align-items: flex-start;
  background: rgba(255, 255, 255, 0.05);
  border-radius: 8px;
  padding: 10px;
}

.notif-title {
  font-size: 0.78rem;
  font-weight: 600;
}

.notif-body {
  font-size: 0.72rem;
  color: rgba(255, 255, 255, 0.7);
}

.no-notifications {
  font-size: 0.78rem;
  color: rgba(255, 255, 255, 0.5);
  text-align: center;
  padding: 16px 0;
}

.quick-actions-grid {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 8px;
}

.quick-action-tile {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 4px;
  padding: 12px 4px;
  border-radius: 8px;
  background: rgba(255, 255, 255, 0.05);
  cursor: pointer;
  transition: background 0.15s ease, box-shadow 0.15s ease;
}

.quick-action-tile span {
  font-size: 0.62rem;
  text-align: center;
}

.quick-action-tile:hover,
.quick-action-tile:focus {
  background: rgba(255, 255, 255, 0.14);
  outline: none;
}

.quick-action-tile.active {
  background: linear-gradient(135deg, #06e5f0, #9b5cff);
  color: #06101f;
  box-shadow: 0 0 14px rgba(6, 229, 240, 0.4);
}

.brightness-slider :deep(.v-icon) {
  color: #fff;
}

/* ---------- Responsive breakpoints ---------- */
@media (max-width: 1366px) {

  .launcher,
  .control-hub {
    width: 320px;
  }

  .taskbar-search {
    width: 200px;
  }
}

@media (min-width: 1920px) {
  .taskbar {
    height: 54px;
  }

  .launcher,
  .control-hub {
    width: 400px;
  }
}

@media (min-width: 2560px) {
  .taskbar {
    height: 62px;
  }

  .launcher,
  .control-hub {
    width: 460px;
    padding: 22px;
  }

  .clock-time {
    font-size: 0.95rem;
  }

  .clock-date {
    font-size: 0.85rem;
  }
}

/* ---------- Light theme overrides ---------- */
.desktop.light-theme {
  background: radial-gradient(ellipse at top, #e2ebf0 0%, #cfd9df 70%);
  color: #1a1a1a;
}

.desktop.light-theme .desktop-icon span {
  color: #1a1a1a;
  text-shadow: 1px 1px 1px rgba(255, 255, 255, 0.8);
}

.desktop.light-theme .taskbar {
  background: #dce1eb;
  border-top: 1px solid rgba(0, 0, 0, 0.1);
}

.desktop.light-theme .taskbar-search :deep(.v-field) {
  background: rgba(0, 0, 0, 0.05) !important;
}

.desktop.light-theme .taskbar-search :deep(input) {
  color: #1a1a1a;
}

.desktop.light-theme .taskbar-search :deep(.v-icon) {
  color: rgba(0, 0, 0, 0.6);
}

.desktop.light-theme .tray-icon,
.desktop.light-theme .clock-time,
.desktop.light-theme .clock-date,
.desktop.light-theme .taskbar-app-btn {
  color: #1a1a1a !important;
}

.desktop.light-theme .launcher,
.desktop.light-theme .control-hub {
  background: #f0f4f8;
  border: 1px solid rgba(0, 0, 0, 0.1);
  color: #1a1a1a;
  box-shadow: 0 20px 60px rgba(0, 0, 0, 0.15);
}

.desktop.light-theme .pinned-apps-label,
.desktop.light-theme .control-hub-title {
  color: rgba(0, 0, 0, 0.6);
}

.desktop.light-theme .pinned-app-tile {
  background: rgba(0, 0, 0, 0.04);
}

.desktop.light-theme .pinned-app-tile span {
  color: #1a1a1a;
}

.desktop.light-theme .pinned-app-tile:hover {
  background: rgba(0, 0, 0, 0.08);
}

.desktop.light-theme .footer-btn {
  color: #1a1a1a !important;
}

.desktop.light-theme .quick-action-tile {
  background: rgba(0, 0, 0, 0.05);
  color: #1a1a1a;
}

.desktop.light-theme .quick-action-tile span {
  color: #1a1a1a;
}

.desktop.light-theme .quick-action-tile:hover {
  background: rgba(0, 0, 0, 0.1);
}

.desktop.light-theme .quick-action-tile.active {
  background: linear-gradient(135deg, #0078d7, #505050);
  color: #ffffff;
}

.desktop.light-theme .quick-action-tile.active span,
.desktop.light-theme .quick-action-tile.active .v-icon {
  color: #ffffff !important;
}

.desktop.light-theme .brightness-slider :deep(.v-icon) {
  color: #1a1a1a;
}

.desktop.light-theme .notif-body {
  color: rgba(0, 0, 0, 0.7);
}

.desktop.light-theme .notification-card {
  background: rgba(0, 0, 0, 0.05);
}

/* ---------- Installed Apps styling ---------- */
.installed-apps-scroll {
  max-height: 200px;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.installed-app-item {
  display: flex;
  align-items: center;
  padding: 6px 8px;
  border-radius: 6px;
  cursor: pointer;
  font-size: 0.75rem;
  color: rgba(255, 255, 255, 0.9);
}

.installed-app-icon-wrapper {
  width: 18px;
  height: 18px;
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.installed-app-item:hover,
.installed-app-item:focus {
  background: rgba(255, 255, 255, 0.08);
  outline: none;
}

.desktop.light-theme .installed-app-item {
  color: #1a1a1a;
}

.desktop.light-theme .installed-app-item:hover,
.desktop.light-theme .installed-app-item:focus {
  background: rgba(0, 0, 0, 0.05);
}

/* ---------- Context Menu ---------- */
.context-menu {
  position: absolute;
  background: #101422;
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 6px;
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.4);
  padding: 4px 0;
  z-index: 999;
  min-width: 140px;
  display: flex;
  flex-direction: column;
}

.desktop.light-theme .context-menu {
  background: #f0f4f8;
  border: 1px solid rgba(0, 0, 0, 0.1);
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.15);
}

.context-menu-item {
  display: flex;
  align-items: center;
  padding: 6px 12px;
  cursor: pointer;
  font-size: 0.75rem;
  color: #fff;
  position: relative;
  white-space: nowrap;
}

.desktop.light-theme .context-menu-item {
  color: #1a1a1a;
}

.context-menu-item:hover {
  background: rgba(255, 255, 255, 0.08);
}

.desktop.light-theme .context-menu-item:hover {
  background: rgba(0, 0, 0, 0.05);
}

/* Submenu container */
.context-menu-item.parent {
  display: flex;
}

.submenu {
  position: absolute;
  left: 98%;
  top: 0;
  background: #101422;
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 6px;
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.4);
  padding: 4px 0;
  min-width: 120px;
  display: flex;
  flex-direction: column;
  z-index: 1000;
}

.desktop.light-theme .submenu {
  background: #f0f4f8;
  border: 1px solid rgba(0, 0, 0, 0.1);
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.15);
}

/* ---------- Desktop Watermark ---------- */
.desktop-watermark {
  position: absolute;
  right: 24px;
  bottom: 74px;
  text-align: right;
  pointer-events: none;
  opacity: 0.25;
  z-index: 2;
  user-select: none;
}

.watermark-title {
  font-size: 0.9rem;
  font-weight: 600;
  color: #ffffff;
}

.watermark-sub {
  font-size: 0.7rem;
  color: rgba(255, 255, 255, 0.8);
}

.desktop.light-theme .watermark-title {
  color: #000000;
}

.desktop.light-theme .watermark-sub {
  color: rgba(0, 0, 0, 0.6);
}

/* ---------- Fees Summary Grid ---------- */
.grid-summary-fees {
  display: grid;
  grid-template-columns: repeat(5, 1fr);
  gap: 8px;
}

@media (max-width: 600px) {
  .grid-summary-fees {
    grid-template-columns: repeat(2, 1fr);
  }
}
.color-dot {
  display: inline-block;
  width: 10px;
  height: 10px;
  border-radius: 50%;
  border: 1px solid rgba(255, 255, 255, 0.2);
}

.theme-preview-box {
  position: relative;
  height: 112px;
  border-radius: 4px;
  overflow: hidden;
}

.preview-desktop-icons {
  position: absolute;
  top: 10px;
  left: 10px;
  display: flex;
  flex-direction: column;
  gap: 6px;
  z-index: 1;
}

.preview-icon-dot {
  width: 14px;
  height: 14px;
  border-radius: 2px;
  background-color: rgba(255, 255, 255, 0.85);
}

.preview-start-panel {
  position: absolute;
  left: 10px;
  bottom: 26px;
  width: 112px;
  height: 62px;
  padding: 8px;
  border: 1px solid rgba(255, 255, 255, 0.16);
  z-index: 1;
}

.preview-start-tiles {
  display: flex;
  gap: 6px;
}

.preview-tile {
  width: 36px;
  height: 24px;
  border-radius: 2px;
}

.preview-tile-muted {
  background-color: rgba(255, 255, 255, 0.18);
}

.preview-taskbar {
  position: absolute;
  left: 0;
  right: 0;
  bottom: 0;
  height: 22px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 8px;
  border-top: 1px solid rgba(255, 255, 255, 0.14);
  z-index: 1;
}

.preview-start-btn {
  width: 14px;
  height: 12px;
  border-radius: 2px;
}

.preview-taskbar-pill {
  width: 48px;
  height: 10px;
  border-radius: 2px;
  background-color: rgba(255, 255, 255, 0.2);
}

.preview-taskbar-clock {
  width: 26px;
  height: 8px;
  border-radius: 2px;
  background-color: rgba(255, 255, 255, 0.65);
}

.preset-swatch {
  display: flex;
  width: 22px;
  height: 22px;
  border-radius: 3px;
  overflow: hidden;
  border: 1px solid rgba(255, 255, 255, 0.25);
  flex-shrink: 0;
}

.preset-swatch span {
  flex: 1;
  height: 100%;
}

.color-picker-swatch {
  width: 36px;
  height: 36px;
  border-radius: 4px;
  overflow: hidden;
  cursor: pointer;
  flex-shrink: 0;
  display: block;
}

.color-picker-swatch input[type="color"] {
  width: 48px;
  height: 48px;
  margin: -6px;
  padding: 0;
  border: none;
  cursor: pointer;
  background: transparent;
}
</style>
