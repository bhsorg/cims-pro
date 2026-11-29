# Setup & Hub Pairing

## 1. Prerequisites on IMS Pro (Admin PC)

1. Open **IMS Pro** and start the **LAN Sync Hub** (default port `8356`). Note your **Shop Code**.
2. Start the **Classroom Monitoring WebSocket Server** (port `9001`).
3. Open **Client PCs** and register each student terminal (`PC Name`, `IP Address`, `Machine No.`, `Machine Code`).

---

## 2. First-Time Setup on CIMS Pro (Student PC)

1. Launch **CIMS Pro** (opens fullscreen).
2. **Tab 1 — Connection:**
   - Select **IMS Hub Sync (Recommended)**.
   - Enter **IMS Hub URL** (e.g., `http://192.168.1.10:8356`, or `http://127.0.0.1:8356` for single-PC testing).
   - Enter **Institute / Shop Code**.
   - Click **Pair & Sync** to bootstrap initial student, fee, exam, and business data into `C:\ProgramData\cims-pro\data\cims.sqlite`.
3. **Tab 2 — Terminal:**
   - Verify **PC Name**, **IP Address**, **Machine No.**, and **Machine Code** (must match `client_pcs` in IMS Pro).
   - Verify **Server IP** and **Port (`9001`)**.
   - Click **Save & Complete**.

---

## 3. NComputing / Thin Client Multi-User Deployment

- The NSIS installer uses **`perMachine`** mode (`C:\Program Files\CIMS Pro\`).
- Post-install hook registers startup under **`HKLM\Software\Microsoft\Windows\CurrentVersion\Run`** so every NComputing / thin client Windows user auto-launches CIMS Pro on logon without UAC prompts.
- `C:\ProgramData\cims-pro\data\` is granted `BUILTIN\Users` Modify permissions during install so Standard User accounts can share the local SQLite WAL database cleanly.
