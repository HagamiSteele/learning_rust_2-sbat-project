use std::{
    io::{BufRead, BufReader},
    path::Path,
    process::{Command, ExitStatus, Stdio},
    time::Instant,
};
use windows::Win32::Foundation::WPARAM;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    MOD_NOREPEAT, RegisterHotKey, UnregisterHotKey, VK_F13,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, MSG, TranslateMessage, WM_HOTKEY,
};

const HOTKEY_ID: i32 = 1;

pub fn listen() -> anyhow::Result<()> {
    let hotkey_vk = u32::from(VK_F13.0);

    unsafe {
        RegisterHotKey(None, HOTKEY_ID, MOD_NOREPEAT, hotkey_vk)?;
    }

    let overlay_exe = std::env::current_exe()?.with_file_name("overlay.exe");
    let mut message = MSG::default();

    loop {
        let result = unsafe { GetMessageW(&mut message, None, 0, 0) };

        match result.0 {
            -1 => return Err(std::io::Error::last_os_error().into()),
            0 => break, // WM_QUIT
            _ => {}
        }

        if message.message == WM_HOTKEY && message.wParam == WPARAM(HOTKEY_ID as usize) {
            let hotkey_pressed_at = Instant::now();
            unsafe {
                UnregisterHotKey(None, HOTKEY_ID)?;
            }

            let overlay_result = run_overlay(&overlay_exe, hotkey_pressed_at);
            let register_result =
                unsafe { RegisterHotKey(None, HOTKEY_ID, MOD_NOREPEAT, hotkey_vk) };

            let status = overlay_result?;
            register_result?;

            if !status.success() {
                anyhow::bail!("overlay exited with status {status}");
            }
        } else {
            unsafe {
                TranslateMessage(&message).ok()?;
                DispatchMessageW(&message);
            }
        }
    }

    unsafe {
        UnregisterHotKey(None, HOTKEY_ID)?;
    }

    Ok(())
}

fn run_overlay(overlay_exe: &Path, hotkey_pressed_at: Instant) -> anyhow::Result<ExitStatus> {
    let mut child = Command::new(overlay_exe)
        .stdout(Stdio::piped())
        .spawn()?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| anyhow::anyhow!("Overlay stdout was not piped"))?;
    let mut reader = BufReader::new(stdout);
    let mut line = String::new();
    let mut reported_first_frame = false;

    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            break;
        }

        if !reported_first_frame && line.trim_end() == "OVERLAY_FIRST_UI_FRAME" {
            println!(
                "F13 to first overlay UI frame: {:?}",
                hotkey_pressed_at.elapsed()
            );
            reported_first_frame = true;
        }
    }

    let status = child.wait()?;
    if !reported_first_frame {
        eprintln!("Overlay exited before reporting its first UI frame.");
    }
    println!("F13 to overlay exit: {:?}", hotkey_pressed_at.elapsed());

    Ok(status)
}
