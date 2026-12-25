//! Runs the agent on Windows without a terminal window, which a console program can't do by itself at login.

#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
#[path = "../autostart.rs"]
mod autostart;

#[cfg(windows)]
fn main() -> std::io::Result<()> {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    use std::{env, fs, thread, time::Duration};

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let agent = env::current_exe()?.with_file_name("kairos.exe");
    let log = env::var_os("APPDATA").map(|data| std::path::PathBuf::from(data).join("kairos").join("agent.log"));

    loop {
        // Only the newest run is kept, so the file never grows large...
        let output = log.as_ref().and_then(|log| fs::File::create(log).ok());
        let status = Command::new(&agent)
            .arg("run")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(output.map_or_else(Stdio::null, Into::into))
            .creation_flags(CREATE_NO_WINDOW)
            .status()?;

        // `kairos stop` turns the autostart off before it stops the agent...
        if status.success() || !autostart::is_enabled() {
            return Ok(());
        }
        thread::sleep(Duration::from_secs(5));
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("kairos-background is only for Windows.");
}
