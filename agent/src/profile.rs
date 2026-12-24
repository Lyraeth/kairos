use std::env;
use std::io::{BufRead, Write};

use anyhow::{Result, ensure};
use clap::ValueEnum;
use serde::{Deserialize, Serialize};

use crate::language::tr;

const NAME_LIMIT: usize = 30;

/// Who the public page is about. Shown even while offline or paused.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    pub mascot: Mascot,
    /// `false` when the mascot must not dress up for Christmas and New Year.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hats: Option<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Mascot {
    Cat,
    Fox,
    Duck,
    Owl,
    Chicken,
    Cow,
    Goat,
    Deer,
    Monkey,
    Capybara,
}

impl Default for Profile {
    fn default() -> Self {
        let user = env::var("USER").or_else(|_| env::var("USERNAME")).unwrap_or_default();

        Self {
            name: clean_name(&user).unwrap_or_else(|_| "kairos".into()),
            mascot: Mascot::Cat,
            hats: None,
        }
    }
}

impl Profile {
    pub fn has_hats(&self) -> bool {
        self.hats != Some(false)
    }

    pub fn set_hats(&mut self, is_on: bool) {
        self.hats = (!is_on).then_some(false);
    }

    pub fn rename(&mut self, name: &str) -> Result<()> {
        self.name = clean_name(name)?;

        Ok(())
    }

    /// Asks for a name and mascot, keeping the current ones when the answer is empty.
    pub fn ask(mut self, input: &mut impl BufRead, output: &mut impl Write) -> Result<Self> {
        while let Some(answer) = question(
            input,
            output,
            &tr!("Name to show [{}]: ", "Nama yang tampil [{}]: "; self.name),
        )? {
            match self.rename(&answer) {
                Ok(()) => break,
                Err(error) => writeln!(output, "{error}")?,
            }
        }

        let choices = Mascot::value_variants().iter().map(|mascot| mascot.id());
        let choices = choices.collect::<Vec<_>>().join(", ");
        let prompt = format!("Mascot: {choices} [{}]: ", self.mascot.id());

        while let Some(answer) = question(input, output, &prompt)? {
            match Mascot::from_str(&answer, true) {
                Ok(mascot) => {
                    self.mascot = mascot;
                    break;
                }
                Err(_) => writeln!(
                    output,
                    "{}",
                    tr!("choose one of: {choices}", "pilih salah satu: {choices}")
                )?,
            }
        }

        Ok(self)
    }
}

impl Mascot {
    /// The name used in commands and on the page.
    pub fn id(self) -> &'static str {
        match self {
            Self::Cat => "cat",
            Self::Fox => "fox",
            Self::Duck => "duck",
            Self::Owl => "owl",
            Self::Chicken => "chicken",
            Self::Cow => "cow",
            Self::Goat => "goat",
            Self::Deer => "deer",
            Self::Monkey => "monkey",
            Self::Capybara => "capybara",
        }
    }
}

/// The trimmed answer, or `None` when it is empty or the input has ended.
fn question(input: &mut impl BufRead, output: &mut impl Write, prompt: &str) -> Result<Option<String>> {
    write!(output, "{prompt}")?;
    output.flush()?;

    let mut answer = String::new();
    input.read_line(&mut answer)?;
    let answer = answer.trim();

    Ok((!answer.is_empty()).then(|| answer.into()))
}

fn clean_name(name: &str) -> Result<String> {
    let name = name.trim();
    ensure!(!name.is_empty(), tr!("the name is empty", "nama kosong"));
    ensure!(
        name.chars().count() <= NAME_LIMIT,
        tr!(
            "the name can have at most {NAME_LIMIT} characters",
            "nama maksimal {NAME_LIMIT} karakter"
        )
    );

    Ok(name.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answers(input: &str) -> Profile {
        let current = Profile {
            name: "lyraeth".into(),
            mascot: Mascot::Duck,
            hats: None,
        };

        current.ask(&mut input.as_bytes(), &mut Vec::new()).unwrap()
    }

    #[test]
    fn empty_answers_keep_the_current_profile() {
        for input in ["\n\n", ""] {
            assert_eq!(answers(input).name, "lyraeth");
            assert_eq!(answers(input).mascot, Mascot::Duck);
        }
    }

    #[test]
    fn invalid_answers_are_asked_again() {
        let profile = answers(&format!("{}\n Budi \ndragon\nFox\n", "a".repeat(31)));

        assert_eq!(profile.name, "Budi");
        assert_eq!(profile.mascot, Mascot::Fox);
    }
}
