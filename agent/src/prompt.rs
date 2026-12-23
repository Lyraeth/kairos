use std::io::{BufRead, Write};

use anyhow::Result;

use crate::language::tr;

/// Asks whether to continue. Anything but a clear yes means no.
pub fn confirm(input: &mut impl BufRead, output: &mut impl Write) -> Result<bool> {
    write!(output, "{}", tr!("Continue? [y/N]: ", "Lanjut? [y/N]: "))?;
    output.flush()?;

    let mut answer = String::new();
    input.read_line(&mut answer)?;

    Ok(["y", "ya", "yes"].contains(&answer.trim().to_lowercase().as_str()))
}
