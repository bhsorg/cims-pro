// admin_commands.rs — Execute commands received from the admin/teacher server
// Keeps it simple: shell out to system commands

use std::process::Command;

/// Kill a process by PID using taskkill
pub fn kill_process(pid: u32) -> Result<String, String> {
    #[cfg(target_os = "windows")]
    {
        let output = Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/F"])
            .output()
            .map_err(|e| format!("Failed to execute taskkill: {}", e))?;

        if output.status.success() {
            Ok(format!("Process {} terminated", pid))
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            Err(format!("taskkill failed: {}", stderr.trim()))
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = pid;
        Err("kill_process is only supported on Windows".into())
    }
}

/// Shutdown the computer with a 5-second delay
pub fn shutdown_pc() -> Result<String, String> {
    #[cfg(target_os = "windows")]
    {
        let output = Command::new("shutdown")
            .args(["/s", "/t", "5", "/c", "Admin initiated shutdown"])
            .output()
            .map_err(|e| format!("Failed to execute shutdown: {}", e))?;

        if output.status.success() {
            Ok("Shutdown initiated (5 seconds)".into())
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            Err(format!("Shutdown failed: {}", stderr.trim()))
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        Err("shutdown is only supported on Windows".into())
    }
}

/// Restart the CIMS-Pro application
/// Spawns a new instance and signals the current one to exit
pub fn restart_app() -> Result<String, String> {
    #[cfg(target_os = "windows")]
    {
        // Get the current executable path
        let exe_path = std::env::current_exe()
            .map_err(|e| format!("Failed to get exe path: {}", e))?;

        // Spawn new instance
        Command::new(&exe_path)
            .spawn()
            .map_err(|e| format!("Failed to spawn new instance: {}", e))?;

        Ok("Restarting application...".into())
    }

    #[cfg(not(target_os = "windows"))]
    {
        Err("restart_app is only supported on Windows".into())
    }
}
