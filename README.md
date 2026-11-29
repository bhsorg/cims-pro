# CIMS Pro — Client Institute Management System

CIMS Pro is a lightweight desktop client application for computer institute lab PCs, built with **Tauri 2**, **Rust**, **Vue 3**, **TypeScript**, and **Vuetify 3**. It connects to **IMS Pro (Admin Hub)** over LAN for real-time student/exam/fee synchronization, daily lab time enforcement, kiosk security, and classroom monitoring.

---

## Download & Installation

| Platform | Download | Notes |
|---|---|---|
| Windows 10 / 11 (64-bit) | [Latest Installer (EXE)](https://github.com/bhsorg/cims-pro/releases/latest/download/CIMS.Pro-x64-setup.exe) · [All Releases](https://github.com/bhsorg/cims-pro/releases) | Per-machine NSIS setup, auto-startup for all NComputing / thin client users, in-app auto-updates |

**Documentation:** See the **[CIMS Pro Wiki](https://github.com/bhsorg/cims-pro/wiki)** for setup, Hub pairing, NComputing deployment, and lab time configuration.

---

## Technology Stack

- **Frontend:** Vue 3 (`<script setup lang="ts">`) + TypeScript (strict mode) + Vite 6
- **UI Library:** Vuetify 3 + Material Design Icons (`@mdi/font`)
- **State Management:** Pinia (`pinia-plugin-persistedstate`)
- **Backend:** Tauri 2 (Rust) + `sqlx` 0.9 (SQLite / MySQL) + `reqwest` + `tokio-tungstenite`
- **Security:** `bcrypt` password verification, Win32 kiosk keyboard hook, Task Manager lock, and Admin Exit/Setup password protection

---

## Key Features

- **IMS Hub Sync Worker:**
  - Pairs with IMS Pro LAN Hub (`port 8356`) via URL + Shop Code.
  - Pulls institute, student, fee, notification, and exam data into local SQLite (`C:\ProgramData\cims-pro\data\cims.sqlite`) and pushes exam submissions, student password updates, and `login_history` back to the Hub.
  - Supports instant WebSocket wake signals (`sync:wake`) plus offline queue fallback.
- **Dual Client UI Modes (Admin-Controlled):**
  - Switchable globally from IMS Pro between **CIMS UI** and **Windows UI** (`CimsLogin`/`CimsDesktop` and `WindowsLogin`/`WindowsDesktop`).
- **Daily Lab Time Limit & Topmost Lock:**
  - Enforces per-student `lab_hour` and date-specific **Practical Adjustments** (by Student, Practical, Theory, or Course).
  - 1-minute usage heartbeat persists remaining minutes across restarts or PC switches; locks fullscreen topmost on expiry with bilingual English/Hindi completion alert.
- **Fee Alerts & Access Control:**
  - Shows bilingual fee payment alerts within 7 days of `next_due_date` and blocks login when overdue.
- **Kiosk & Exit Protection:**
  - Fullscreen mode with Windows taskbar hiding, unauthorized `CloseRequested` / `ExitRequested` interception, Task Manager lock for students (auto-unlocked for teachers/admin exit), and Admin Password protection for App Exit and Database Settings.
- **Classroom Monitoring & Examinations:**
  - 1 FPS desktop screen streaming to IMS Pro over WebSocket (`port 9001`), teacher screen sharing, chat, file transfer, and student examinations.

---

## Commands

| Command | Description |
|---|---|
| `npm run dev` | Start Vite frontend dev server (port `1421`) |
| `npm run tauri dev` | Run full Tauri desktop app in dev mode |
| `npm run build` | Typecheck (`vue-tsc --noEmit`) and build frontend |
| `npm run tauri build` | Build production Windows installer |

---

## License

**Proprietary — All Rights Reserved.** See [LICENSE](./LICENSE) for details.
