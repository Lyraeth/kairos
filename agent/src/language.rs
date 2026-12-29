use std::sync::atomic::{AtomicBool, Ordering};

use clap::{Command, ValueEnum};
use serde::{Deserialize, Serialize};

static IS_INDONESIAN: AtomicBool = AtomicBool::new(false);

/// The language of the commands and the settings page. Visitors choose their own on the public page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    En,
    Id,
}

impl Language {
    pub fn use_everywhere(self) {
        IS_INDONESIAN.store(self == Self::Id, Ordering::Relaxed);
    }

    pub fn is_indonesian() -> bool {
        IS_INDONESIAN.load(Ordering::Relaxed)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::En => "en  English",
            Self::Id => "id  Bahasa Indonesia",
        }
    }
}

/// Formats the English or Indonesian text, whichever the owner chose. Arguments follow a semicolon.
macro_rules! tr {
    ($english:literal, $indonesian:literal $(; $($argument:expr),+)?) => {
        if $crate::language::Language::is_indonesian() {
            format!($indonesian $(, $($argument),+)?)
        } else {
            format!($english $(, $($argument),+)?)
        }
    };
}
pub(crate) use tr;

/// Translates the help of a command and everything below it.
pub fn translate_help(command: Command) -> Command {
    if !Language::is_indonesian() {
        return command;
    }

    let about = command.get_about().and_then(|about| indonesian(&about.to_string()));
    let command = match about {
        Some(about) => command.about(about),
        None => command,
    };

    command
        .mut_args(
            |argument| match argument.get_help().and_then(|help| indonesian(&help.to_string())) {
                Some(help) => argument.help(help),
                None => argument,
            },
        )
        .mut_subcommands(translate_help)
}

fn indonesian(help: &str) -> Option<&'static str> {
    Some(match help {
        "Share what you are doing on your kairos page" => "Kirim status laptop ke halaman kairos",
        "Choose a name and mascot, and create the configuration if there is none" => {
            "Atur nama dan mascot, dan buat konfigurasi kalau belum ada"
        }
        "Show or change the name on the page" => "Lihat atau ganti nama yang tampil",
        "Show or change the mascot" => "Lihat atau ganti mascot",
        "Let the mascot dress up for Christmas and New Year, or not" => {
            "Mascot pakai topi pas Natal dan Tahun Baru, atau tidak"
        }
        "Show or change the language of the commands and settings page" => {
            "Lihat atau ganti bahasa perintah dan halaman pengaturan"
        }
        "Run the agent in the background, now and at every login" => {
            "Jalankan agent di latar belakang, juga otomatis tiap login"
        }
        "Stop the agent and its autostart" => "Hentikan agent dan matikan jalan otomatis",
        "Run the agent in this terminal" => "Jalankan agent di terminal ini",
        "Appear offline and stop sharing" => "Tampil offline dan berhenti mengirim status",
        "Start sharing again" => "Kirim status lagi",
        "Show or hide music" => "Tampilkan atau sembunyikan musik",
        "Show or hide Claude and Codex limits" => "Tampilkan atau sembunyikan limit Claude dan Codex",
        "Show or hide how long you have been online today" => "Tampilkan atau sembunyikan total online hari ini",
        "Show or hide the tokens Claude used today" => "Tampilkan atau sembunyikan token Claude hari ini",
        "Show or hide how many people are watching the page" => {
            "Tampilkan atau sembunyikan jumlah orang yang lagi liat halaman"
        }
        "Show the agent and every setting, or set a status message" => {
            "Lihat kondisi agent dan pengaturan, atau pasang pesan status"
        }
        "Remove the status message" => "Hapus pesan status",
        "Remove it automatically after this long, such as 30m or 1h30m" => {
            "Hapus otomatis setelah durasi ini, misalnya 30m atau 1h30m"
        }
        "Choose which projects may be named" => "Atur project yang namanya boleh tampil",
        "Choose which apps may be shown" => "Atur aplikasi yang boleh tampil",
        "Join a room with its invite code" => "Gabung ke room pakai kode undangan",
        "The room server's address" => "Alamat server room",
        "The invite code" => "Kode undangan",
        "Leave a room and stop sending to it" => "Keluar dari room dan berhenti mengirim ke sana",
        "Open or list your rooms" => "Buka atau lihat room kamu",
        "Get a link that opens the room in your browser" => "Ambil link untuk membuka room di browser",
        "Not needed when you are in one room" => "Tidak perlu diisi kalau room kamu cuma satu",
        "List the rooms you joined" => "Lihat room yang kamu ikuti",
        "Print what rooms get instead" => "Tampilkan yang dikirim ke room",
        "Add or remove the Claude Code hooks" => "Pasang atau lepas hook di Claude Code",
        "Add or remove the Codex hooks" => "Pasang atau lepas hook di Codex",
        "Get the newest version, and build and install it" => "Ambil versi terbaru, lalu build dan pasang",
        "Where the kairos repository is, if it was moved" => "Lokasi repo kairos, kalau sudah dipindah",
        "Update without asking" => "Langsung perbarui tanpa bertanya",
        "Open the settings page, only for this computer" => "Buka halaman pengaturan, hanya untuk laptop ini",
        "Watch your stats live in this terminal" => "Pantau semua statistik langsung di terminal ini",
        "Print exactly what is being sent" => "Tampilkan persis data yang dikirim saat ini",
        "Allow a folder, this one by default" => "Izinkan sebuah folder, bawaannya folder ini",
        "The name to show, the folder's by default" => "Nama yang tampil, bawaannya nama folder",
        "Make it private again" => "Jadikan privat lagi",
        "Name the allowed projects in rooms too, or not" => {
            "Tampilkan nama project yang diizinkan di room juga, atau tidak"
        }
        "List the allowed projects" => "Lihat project yang diizinkan",
        "Add the hooks, after showing the changes" => "Pasang hook, setelah menunjukkan perubahannya",
        "Add them without asking" => "Langsung pasang tanpa bertanya",
        "Remove the hooks kairos added" => "Lepas hook yang dipasang kairos",
        "Remove them without asking" => "Langsung lepas tanpa bertanya",
        "Show every app, except the hidden ones" => "Tampilkan semua aplikasi, kecuali yang disembunyikan",
        "Never show this app" => "Jangan pernah tampilkan aplikasi ini",
        "Undo hide" => "Batalkan hide",
        "Allow the app you open within 5 seconds" => "Izinkan aplikasi yang kamu buka dalam 5 detik",
        "The name to show, the app's by default" => "Nama yang tampil, bawaannya nama aplikasi",
        "Count it as coding" => "Hitung sebagai ngoding",
        "Hide it again, by its name in `kairos app list`" => "Sembunyikan lagi, pakai nama dari `kairos app list`",
        "Show the app settings" => "Lihat pengaturan aplikasi",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::*;

    fn assert_translated(command: &Command) {
        let arguments = command.get_arguments().filter_map(|argument| argument.get_help());

        for help in command.get_about().into_iter().chain(arguments) {
            assert!(indonesian(&help.to_string()).is_some(), "no translation for {help:?}");
        }
        for subcommand in command.get_subcommands().filter(|command| !command.is_hide_set()) {
            assert_translated(subcommand);
        }
    }

    #[test]
    fn all_help_is_translated() {
        assert_translated(&crate::Cli::command());
    }
}
