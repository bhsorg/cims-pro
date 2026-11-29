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

#[cfg(target_os = "windows")]
mod win_input {
    use std::mem::size_of;

    const INPUT_MOUSE: u32 = 0;
    const INPUT_KEYBOARD: u32 = 1;

    const MOUSEEVENTF_MOVE: u32 = 0x0001;
    const MOUSEEVENTF_LEFTDOWN: u32 = 0x0002;
    const MOUSEEVENTF_LEFTUP: u32 = 0x0004;
    const MOUSEEVENTF_RIGHTDOWN: u32 = 0x0008;
    const MOUSEEVENTF_RIGHTUP: u32 = 0x0010;
    const MOUSEEVENTF_MIDDLEDOWN: u32 = 0x0020;
    const MOUSEEVENTF_MIDDLEUP: u32 = 0x0040;
    const MOUSEEVENTF_WHEEL: u32 = 0x0800;
    const MOUSEEVENTF_ABSOLUTE: u32 = 0x8000;

    const KEYEVENTF_KEYUP: u32 = 0x0002;
    const KEYEVENTF_UNICODE: u32 = 0x0004;

    #[repr(C)]
    #[derive(Copy, Clone)]
    struct MouseInput {
        dx: i32,
        dy: i32,
        mouse_data: u32,
        dw_flags: u32,
        time: u32,
        dw_extra_info: usize,
    }

    #[repr(C)]
    #[derive(Copy, Clone)]
    struct KeybdInput {
        w_vk: u16,
        w_scan: u16,
        dw_flags: u32,
        time: u32,
        dw_extra_info: usize,
    }

    #[repr(C)]
    #[derive(Copy, Clone)]
    struct HardwareInput {
        u_msg: u32,
        w_param_l: u16,
        w_param_h: u16,
    }

    #[repr(C)]
    #[derive(Copy, Clone)]
    union InputUnion {
        mi: MouseInput,
        ki: KeybdInput,
        hi: HardwareInput,
    }

    #[repr(C)]
    #[derive(Copy, Clone)]
    struct Input {
        r#type: u32,
        u: InputUnion,
    }

    extern "system" {
        fn SendInput(c_inputs: u32, p_inputs: *const Input, cb_size: i32) -> u32;
    }

    fn send_inputs(inputs: &[Input]) {
        if inputs.is_empty() {
            return;
        }
        unsafe {
            SendInput(
                inputs.len() as u32,
                inputs.as_ptr(),
                size_of::<Input>() as i32,
            );
        }
    }

    fn to_abs(val: f64) -> i32 {
        (val.clamp(0.0, 1.0) * 65535.0).round() as i32
    }

    fn map_vk(key: &str) -> Option<u16> {
        match key {
            "Backspace" => Some(0x08),
            "Tab" => Some(0x09),
            "Enter" => Some(0x0D),
            "Shift" => Some(0x10),
            "Control" => Some(0x11),
            "Alt" => Some(0x12),
            "Escape" => Some(0x1B),
            " " | "Space" => Some(0x20),
            "PageUp" => Some(0x21),
            "PageDown" => Some(0x22),
            "End" => Some(0x23),
            "Home" => Some(0x24),
            "ArrowLeft" => Some(0x25),
            "ArrowUp" => Some(0x26),
            "ArrowRight" => Some(0x27),
            "ArrowDown" => Some(0x28),
            "Delete" => Some(0x2E),
            "F1" => Some(0x70),
            "F2" => Some(0x71),
            "F3" => Some(0x72),
            "F4" => Some(0x73),
            "F5" => Some(0x74),
            "F6" => Some(0x75),
            "F7" => Some(0x76),
            "F8" => Some(0x77),
            "F9" => Some(0x78),
            "F10" => Some(0x79),
            "F11" => Some(0x7A),
            "F12" => Some(0x7B),
            s if s.len() == 1 => {
                let b = s.as_bytes()[0].to_ascii_uppercase();
                if b.is_ascii_alphanumeric() {
                    Some(b as u16)
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    fn vk_input(vk: u16, key_up: bool) -> Input {
        Input {
            r#type: INPUT_KEYBOARD,
            u: InputUnion {
                ki: KeybdInput {
                    w_vk: vk,
                    w_scan: 0,
                    dw_flags: if key_up { KEYEVENTF_KEYUP } else { 0 },
                    time: 0,
                    dw_extra_info: 0,
                },
            },
        }
    }

    pub fn inject(
        kind: &str,
        x_norm: f64,
        y_norm: f64,
        button: i64,
        delta_y: f64,
        key: &str,
        ctrl: bool,
        alt: bool,
    ) {
        let abs_x = to_abs(x_norm);
        let abs_y = to_abs(y_norm);

        match kind {
            "move" => {
                send_inputs(&[Input {
                    r#type: INPUT_MOUSE,
                    u: InputUnion {
                        mi: MouseInput {
                            dx: abs_x,
                            dy: abs_y,
                            mouse_data: 0,
                            dw_flags: MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE,
                            time: 0,
                            dw_extra_info: 0,
                        },
                    },
                }]);
            }
            "mousedown" | "mouseup" => {
                let is_down = kind == "mousedown";
                let btn_flag = match (button, is_down) {
                    (2, true) => MOUSEEVENTF_RIGHTDOWN,
                    (2, false) => MOUSEEVENTF_RIGHTUP,
                    (1, true) => MOUSEEVENTF_MIDDLEDOWN,
                    (1, false) => MOUSEEVENTF_MIDDLEUP,
                    (_, true) => MOUSEEVENTF_LEFTDOWN,
                    (_, false) => MOUSEEVENTF_LEFTUP,
                };
                send_inputs(&[
                    Input {
                        r#type: INPUT_MOUSE,
                        u: InputUnion {
                            mi: MouseInput {
                                dx: abs_x,
                                dy: abs_y,
                                mouse_data: 0,
                                dw_flags: MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE,
                                time: 0,
                                dw_extra_info: 0,
                            },
                        },
                    },
                    Input {
                        r#type: INPUT_MOUSE,
                        u: InputUnion {
                            mi: MouseInput {
                                dx: abs_x,
                                dy: abs_y,
                                mouse_data: 0,
                                dw_flags: btn_flag | MOUSEEVENTF_ABSOLUTE,
                                time: 0,
                                dw_extra_info: 0,
                            },
                        },
                    },
                ]);
            }
            "wheel" => {
                let wheel_delta = if delta_y < 0.0 { 120i32 } else { -120i32 } as u32;
                send_inputs(&[Input {
                    r#type: INPUT_MOUSE,
                    u: InputUnion {
                        mi: MouseInput {
                            dx: abs_x,
                            dy: abs_y,
                            mouse_data: wheel_delta,
                            dw_flags: MOUSEEVENTF_WHEEL,
                            time: 0,
                            dw_extra_info: 0,
                        },
                    },
                }]);
            }
            "keydown" => {
                if !ctrl && !alt && key.chars().count() == 1 {
                    if let Some(ch) = key.chars().next() {
                        let mut buf = [0u16; 2];
                        let units = ch.encode_utf16(&mut buf);
                        let mut seq = Vec::with_capacity(units.len() * 2);
                        for &u in units.iter() {
                            seq.push(Input {
                                r#type: INPUT_KEYBOARD,
                                u: InputUnion {
                                    ki: KeybdInput {
                                        w_vk: 0,
                                        w_scan: u,
                                        dw_flags: KEYEVENTF_UNICODE,
                                        time: 0,
                                        dw_extra_info: 0,
                                    },
                                },
                            });
                            seq.push(Input {
                                r#type: INPUT_KEYBOARD,
                                u: InputUnion {
                                    ki: KeybdInput {
                                        w_vk: 0,
                                        w_scan: u,
                                        dw_flags: KEYEVENTF_UNICODE | KEYEVENTF_KEYUP,
                                        time: 0,
                                        dw_extra_info: 0,
                                    },
                                },
                            });
                        }
                        send_inputs(&seq);
                        return;
                    }
                }
                if let Some(vk) = map_vk(key) {
                    let mut seq = Vec::new();
                    if ctrl {
                        seq.push(vk_input(0x11, false));
                    }
                    if alt {
                        seq.push(vk_input(0x12, false));
                    }
                    seq.push(vk_input(vk, false));
                    seq.push(vk_input(vk, true));
                    if alt {
                        seq.push(vk_input(0x12, true));
                    }
                    if ctrl {
                        seq.push(vk_input(0x11, true));
                    }
                    send_inputs(&seq);
                }
            }
            _ => {}
        }
    }
}

pub fn inject_remote_input(
    kind: &str,
    x_norm: f64,
    y_norm: f64,
    button: i64,
    delta_y: f64,
    key: &str,
    ctrl: bool,
    alt: bool,
) {
    #[cfg(target_os = "windows")]
    win_input::inject(kind, x_norm, y_norm, button, delta_y, key, ctrl, alt);
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (kind, x_norm, y_norm, button, delta_y, key, ctrl, alt);
    }
}
