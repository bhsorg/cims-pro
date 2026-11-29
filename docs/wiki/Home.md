# CIMS Pro — Official Documentation Wiki

**CIMS Pro** (Client Institute Management System) is the lightweight, kiosk-locked student/teacher desktop client for **IMS Pro**. It runs on Windows lab PCs, NComputing terminals, and thin clients, syncing student, fee, exam, and lab-time data from the **IMS Pro LAN Hub**.

---

## Architecture Overview

```
+-------------------------------------------------------+
|              IMS Pro (Admin / Server PC)              |
|  - LAN Hub HTTP Server (Port 8356)                    |
|  - Classroom Monitoring WebSocket Server (Port 9001)  |
|  - Global UI Mode (CIMS / Windows) & Exit Password    |
|  - Practical History & Practical Adjustment           |
+---------------------------+---------------------------+
                            |
            LAN (HTTP 8356 + WebSocket 9001)
                            |
        +-------------------+-------------------+
        |                                       |
+-------v--------+                     +--------v-------+
|  CIMS Pro PC 1 |                     |  CIMS Pro PC 2 |
|  Local SQLite  |                     |  Local SQLite  |
|  Kiosk + Timer |                     |  Kiosk + Timer |
+----------------+                     +----------------+
```

---

## Wiki Pages

- **[[Setup and Hub Pairing|Setup-and-Hub-Pairing]]** — First-time setup, `client_pcs` registration, and NComputing multi-user deployment.
- **[[Hub Worker Sync and Security|Hub-Worker-Sync-and-Security]]** — Filtered table replication, `sync:wake`, offline queue, and fee due enforcement.
- **[[Lab Time Limits and Kiosk Lock|Lab-Time-Limits-and-Kiosk-Lock]]** — Daily `lab_hour`, Practical Adjustments, 1-minute heartbeat, topmost lock, Task Manager lock, and Admin Exit/Setup password.
- **[[Release and Auto Updater|Release-and-Auto-Updater]]** — Signing keys, GitHub Actions tag releases, and in-app updater flow.

---

## Minimum Client PC Requirements

- **OS:** Windows 10 / 11 (64-bit) with WebView2 Runtime
- **CPU / RAM / Storage:** Dual-Core 1 GHz+, 512 MB RAM+, 4 GB+ storage
- **Network:** 10/100 Mbps LAN (no internet required for daily operation)
