//! What Windows starts at every login, shared with the `kairos-background` program.

use windows::Win32::Foundation::ERROR_FILE_NOT_FOUND;
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW,
};
use windows::core::{HSTRING, PCWSTR, Result, w};

const KEY: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const NAME: PCWSTR = w!("Kairos");

#[allow(dead_code, reason = "only `kairos` changes it")]
pub fn enable(program: &std::path::Path) -> Result<()> {
    let command = HSTRING::from(format!("\"{}\"", program.display()));
    let size = (command.len() + 1) * size_of::<u16>();

    // SAFETY: the text ends in a zero, which the size counts too.
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            KEY,
            NAME,
            REG_SZ.0,
            Some(command.as_ptr().cast()),
            size as u32,
        )
    }
    .ok()
}

#[allow(dead_code, reason = "only `kairos` changes it")]
pub fn disable() -> Result<()> {
    // SAFETY: both names are constants that end in a zero.
    match unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, KEY, NAME) } {
        ERROR_FILE_NOT_FOUND => Ok(()),
        result => result.ok(),
    }
}

#[allow(dead_code, reason = "only `kairos-background` asks")]
pub fn is_enabled() -> bool {
    // SAFETY: only asks whether the value exists, without a buffer to fill.
    let result = unsafe { RegGetValueW(HKEY_CURRENT_USER, KEY, NAME, RRF_RT_REG_SZ, None, None, None) };

    result.is_ok()
}
