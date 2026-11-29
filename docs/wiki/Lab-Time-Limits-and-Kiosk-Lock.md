# Lab Time Limits & Kiosk Lock

## Daily Lab Time Enforcement

1. **Default Limit:** Configured per student in `institute_academics.lab_hour` (e.g., `60 min`, `1 hour`, or `0`/blank for unlimited).
2. **Date-Specific Practical Adjustments:** Managed in IMS Pro (**SYSTEM → Practical Adjustment**) for any date by:
   - **Specific Student(s)** (single or bulk)
   - **Practical**
   - **Theory**
   - **Course**
   - Resolution priority: `Student` → `Practical` → `Theory` → `Course` → Default `lab_hour`.
3. **1-Minute Heartbeat:** Every 60 seconds, `login_history.usage_minute` and `logout_at` are updated locally and queued to the Hub — preserving remaining minutes across power loss, logout, or switching PCs.
4. **Expiry & Topmost Lock:**
   - Warnings appear at **5 minutes** and **1 minute** remaining.
   - At `00:00`, CIMS Pro logs the student out, enforces `always_on_top + fullscreen` on the Login screen, and blocks re-login for the rest of that calendar date with a bilingual **Practical Session Completed / प्रैक्टिकल सेशन समाप्त** alert.

---

## Kiosk & Admin Controls

- **Global UI Switch:** Admin toggles **CIMS UI** vs **Windows UI** in IMS Pro (**Client PCs**); all CIMS Pro terminals switch live.
- **Taskbar & Close Interception:** Windows taskbar (`Shell_TrayWnd`) is hidden during operation, and `CloseRequested` / `ExitRequested` are blocked unless authorized.
- **Task Manager Lock:** Disabled (`DisableTaskMgr = 1` + `Ctrl+Shift+Esc` hook) on Login screen and for Students (`role_id = 4`); automatically unlocked for Teachers (`role_id = 2`) and on Admin Exit.
- **Exit & Database Setup Password:** Controlled globally in IMS Pro (**Client PCs → Exit Password**, default `EXIT`). Required before closing CIMS Pro or opening Setup from the Login screen.
