use std::process::{Command, Stdio};
use std::sync::mpsc::Sender;
use std::time::Duration;
use std::{env, thread};

use anyhow::{Context, Result, bail, ensure};
use windows::Win32::Foundation::{CloseHandle, WAIT_OBJECT_0};
use windows::Win32::System::Threading::{
    CreateEventW, EVENT_MODIFY_STATE, INFINITE, OpenEventW, SetEvent, WaitForSingleObject,
};
use windows::core::{PCWSTR, w};

use crate::autostart;
use crate::language::tr;
use crate::status::RunningAgent;

const BACKGROUND_PROGRAM: &str = "kairos-background.exe";

/// Set to ask the running agent to say goodbye and stop.
const STOP_EVENT: PCWSTR = w!(r"Local\KairosAgentStop");

/// Runs the agent in the background now and after every login.
pub fn start() -> Result<()> {
    if RunningAgent::exists()? {
        bail!(tr!(
            "the agent is already running. If it runs in another terminal, stop it there with Ctrl+C first",
            "agent sudah jalan. Kalau jalan di terminal lain, hentikan dulu dengan Ctrl+C"
        ));
    }

    let program = env::current_exe()?.with_file_name(BACKGROUND_PROGRAM);
    ensure!(
        program.exists(),
        tr!(
            "{} is missing, install kairos again",
            "{} tidak ada, pasang ulang kairos";
            program.display()
        )
    );
    autostart::enable(&program).with_context(|| {
        tr!(
            "could not turn on the autostart",
            "tidak bisa menyalakan jalan otomatis"
        )
    })?;
    Command::new(&program)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .with_context(|| tr!("could not start the agent", "tidak bisa menjalankan agent"))?;

    ensure!(
        becomes(true)?,
        tr!(
            r"the agent did not start, see %APPDATA%\kairos\agent.log",
            r"agent tidak mau jalan, lihat %APPDATA%\kairos\agent.log"
        )
    );
    println!(
        "{}",
        tr!(
            "The agent runs in the background, and starts at every login.",
            "Agent jalan di latar belakang, dan otomatis jalan tiap kamu login."
        )
    );

    Ok(())
}

pub fn stop() -> Result<()> {
    autostart::disable().with_context(|| {
        tr!(
            "could not turn off the autostart",
            "tidak bisa mematikan jalan otomatis"
        )
    })?;
    ask_to_stop();
    ensure!(
        becomes(false)?,
        tr!("the agent does not respond", "agent tidak merespons")
    );
    println!(
        "{}",
        tr!(
            "The agent stopped and no longer starts at login.",
            "Agent berhenti dan tidak lagi jalan otomatis."
        )
    );

    Ok(())
}

/// Only used by `kairos update`, which can't run on Windows.
pub fn restart_if_running() -> Result<()> {
    Ok(())
}

/// Reports it when `kairos stop` asks this agent to stop.
pub fn when_asked_to_stop(stop: Sender<()>) -> Result<()> {
    // SAFETY: the name is a constant that ends in a zero.
    let event = unsafe { CreateEventW(None, false, false, STOP_EVENT)? };
    // Handles can move between threads, which their type doesn't tell...
    let event = event.0 as usize;

    thread::spawn(move || {
        let event = windows::Win32::Foundation::HANDLE(event as *mut _);
        // SAFETY: nobody closes the event, so it lasts as long as the agent.
        if unsafe { WaitForSingleObject(event, INFINITE) } == WAIT_OBJECT_0 {
            let _ = stop.send(());
        }
    });

    Ok(())
}

fn ask_to_stop() {
    // SAFETY: the event exists only while an agent runs, and its handle is closed here.
    unsafe {
        if let Ok(event) = OpenEventW(EVENT_MODIFY_STATE, false, STOP_EVENT) {
            let _ = SetEvent(event);
            let _ = CloseHandle(event);
        }
    }
}

/// Waits until the agent runs or not. Saying goodbye to slow servers takes a while.
fn becomes(is_running: bool) -> Result<bool> {
    for _ in 0..150 {
        if RunningAgent::exists()? == is_running {
            return Ok(true);
        }
        thread::sleep(Duration::from_millis(100));
    }

    Ok(false)
}
