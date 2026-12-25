use std::io::{self, IsTerminal};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::Duration;

use anyhow::{Result, ensure};
use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp};
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Style, Stylize};
use ratatui::symbols::Marker;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Axis, Chart, Dataset, GraphType, Paragraph};
use ratatui::{DefaultTerminal, Frame};

use crate::config::Config;
use crate::control::Control;
use crate::language::tr;
use crate::limits::{self, Limits, Window};
use crate::pace::{self, Pace};
use crate::status::{self, RunningAgent};
use crate::today::OnlineToday;
use crate::{sensors, tokens};

const REFRESH_EVERY: Duration = Duration::from_secs(3);
const REDRAW_EVERY: Duration = Duration::from_millis(250);
const LABEL_WIDTH: usize = 10;
const TALLEST_CHART: u16 = 12;
const SHORTEST_CHART: u16 = 6;
const TWO_COLUMNS_FROM: u16 = 90;
/// From here on a limit is close enough to stand out.
const NEARLY_USED_UP: u8 = 80;

/// Everything on the dashboard at one moment. It is only shown in this terminal.
struct Snapshot {
    name: String,
    shown_as: String,
    is_running: bool,
    is_connected: bool,
    is_paused: bool,
    limits: Option<Limits>,
    shows_limits: bool,
    pace: Option<Pace>,
    rises: Vec<(Timestamp, u8)>,
    now: Vec<(String, String)>,
    today: Vec<(String, String)>,
}

enum Request {
    SetPaused(bool),
}

struct Dashboard {
    snapshot: Option<Snapshot>,
    problem: Option<String>,
    zone: TimeZone,
}

/// Fills the terminal with live stats until `q` or Ctrl+C.
pub fn show() -> Result<()> {
    Config::load()?;
    ensure!(
        io::stdin().is_terminal() && io::stdout().is_terminal(),
        tr!(
            "the dashboard needs a terminal, use `kairos status` instead",
            "dashboard butuh terminal, pakai `kairos status` saja"
        )
    );

    let (request, requests) = mpsc::channel();
    let (update, updates) = mpsc::channel();
    // The server and sensors can be slow, so they never hold up the keys...
    let collector = thread::spawn(move || collect_until_closed(&requests, &update));

    let result = ratatui::run(|terminal| Dashboard::new().run(terminal, &updates, &request));

    // A pause requested just before leaving must still be saved...
    drop((request, updates));
    let _ = collector.join();

    result
}

fn collect_until_closed(requests: &Receiver<Request>, updates: &Sender<Result<Snapshot>>) {
    let mut problem = None;

    loop {
        // Requests sent before the dashboard closed still arrive, even when nobody reads the updates...
        let _ = updates.send(Snapshot::take());
        if let Some(error) = problem.take() {
            let _ = updates.send(Err(error));
        }

        match requests.recv_timeout(REFRESH_EVERY) {
            Ok(request) => problem = request.carry_out().err(),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

impl Request {
    fn carry_out(self) -> Result<()> {
        let Self::SetPaused(is_paused) = self;
        let control = crate::save(|control| {
            control.paused = is_paused;
            Ok(())
        })?;

        crate::send_saved(&control)
    }
}

impl Snapshot {
    fn take() -> Result<Self> {
        let control = Control::load()?;
        let config = Config::load()?;
        let is_running = RunningAgent::exists()?;
        let viewers = status::viewers(&config).ok();
        let limits = limits::current();
        let window = limits.and_then(|limits| limits.five_hour);

        Ok(Self {
            name: control.profile.clone().unwrap_or_default().name,
            shown_as: status::visible_state(is_running, &control, &config),
            is_running,
            is_connected: !config.has_page() || viewers.is_some() || status::server_is_up(&config),
            is_paused: control.paused,
            limits,
            shows_limits: control.shows_limits,
            pace: window.and_then(pace::current),
            rises: window.map(pace::rises).unwrap_or_default(),
            now: now(&control),
            today: today(&control, viewers),
        })
    }
}

fn now(control: &Control) -> Vec<(String, String)> {
    let nothing = || tr!("none", "tidak ada");
    let app = match sensors::focused_app() {
        Err(_) => tr!("unknown", "tidak diketahui"),
        Ok(None) => nothing(),
        Ok(Some(focused)) => match control.public_app(&focused) {
            Some(app) => app.name,
            None => shared(false, focused.name),
        },
    };
    let music = sensors::music().map_or_else(nothing, |music| shared(!control.music_hidden, music.to_string()));

    vec![
        ("AI".into(), status::describe_ai(control).unwrap_or_else(nothing)),
        (tr!("Music", "Musik"), music),
        (tr!("App", "Aplikasi"), app),
        (
            tr!("Message", "Pesan"),
            status::describe_note(control).unwrap_or_else(nothing),
        ),
    ]
}

fn today(control: &Control, viewers: Option<usize>) -> Vec<(String, String)> {
    let online = Duration::from_secs(OnlineToday::load().minutes() * 60);
    let tokens = tokens::today();
    let written = tr!("{} written", "{} ditulis"; status::compact(tokens.written));
    let processed = tr!("{} processed", "{} diproses"; status::compact(tokens.processed));

    vec![
        ("Online".into(), shared(control.shows_today, status::describe(online))),
        (tr!("Tokens", "Token"), shared(control.shows_tokens, written)),
        (String::new(), processed),
        (
            tr!("Viewers", "Penonton"),
            viewers.map_or_else(
                || tr!("unknown", "tidak diketahui"),
                |count| shared(control.shows_viewers, count.to_string()),
            ),
        ),
    ]
}

fn shared(is_shared: bool, value: String) -> String {
    if is_shared {
        value
    } else {
        tr!("{value} (private)", "{value} (privat)")
    }
}

impl Dashboard {
    fn new() -> Self {
        Self {
            snapshot: None,
            problem: None,
            zone: TimeZone::system(),
        }
    }

    fn run(
        mut self,
        terminal: &mut DefaultTerminal,
        updates: &Receiver<Result<Snapshot>>,
        requests: &Sender<Request>,
    ) -> Result<()> {
        loop {
            for update in updates.try_iter() {
                self.receive(update);
            }
            terminal.draw(|frame| self.draw(frame, Timestamp::now()))?;

            if !event::poll(REDRAW_EVERY)? {
                continue;
            }
            let Event::Key(key) = event::read()? else {
                continue;
            };
            if is_quit(key) {
                return Ok(());
            }
            if let (true, Some(snapshot)) = (is_press(key, 'p'), &self.snapshot) {
                requests.send(Request::SetPaused(!snapshot.is_paused))?;
            }
        }
    }

    /// Keeps the last stats on screen when something goes wrong.
    fn receive(&mut self, update: Result<Snapshot>) {
        match update {
            Ok(snapshot) => {
                self.snapshot = Some(snapshot);
                self.problem = None;
            }
            Err(error) => self.problem = Some(format!("{error:#}")),
        }
    }

    fn draw(&self, frame: &mut Frame, now: Timestamp) {
        let [content, footer] = Layout::vertical([Constraint::Fill(1), Constraint::Length(1)])
            .horizontal_margin(1)
            .areas(frame.area());

        frame.render_widget(self.footer(), footer);
        match &self.snapshot {
            Some(snapshot) => snapshot.draw(frame, content, now, &self.zone),
            None => frame.render_widget(tr!("Loading...", "Memuat...").dim(), content),
        }
    }

    fn footer(&self) -> Line<'static> {
        if let Some(problem) = &self.problem {
            return Line::from(problem.replace('\n', " ")).yellow();
        }

        let is_paused = self.snapshot.as_ref().is_some_and(|snapshot| snapshot.is_paused);
        let pause = if is_paused {
            tr!("p resume sharing", "p lanjut berbagi")
        } else {
            tr!("p pause sharing", "p jeda berbagi")
        };

        Line::from(tr!("q quit   {pause}", "q keluar   {pause}")).dim()
    }
}

fn is_press(key: KeyEvent, letter: char) -> bool {
    key.kind == KeyEventKind::Press && key.code == KeyCode::Char(letter)
}

fn is_quit(key: KeyEvent) -> bool {
    let is_interrupt = is_press(key, 'c') && key.modifiers.contains(KeyModifiers::CONTROL);

    is_press(key, 'q') || is_interrupt || (key.kind == KeyEventKind::Press && key.code == KeyCode::Esc)
}

impl Snapshot {
    fn draw(&self, frame: &mut Frame, area: Rect, now: Timestamp, zone: &TimeZone) {
        let limits = self.limit_lines(area.width, now, zone);
        let activity = section(tr!("NOW", "SEKARANG"), &self.now);
        let today = section(tr!("TODAY", "HARI INI"), &self.today);
        let has_two_columns = area.width >= TWO_COLUMNS_FROM;

        let limits_height = height(&limits) + 1;
        let lists_height = if has_two_columns {
            height(&activity).max(height(&today))
        } else {
            height(&activity) + 1 + height(&today)
        };
        // The chart takes what is left, and gives way in a small terminal...
        let left = area.height.saturating_sub(2 + limits_height + lists_height + 1);
        let window = self.limits.and_then(|limits| limits.five_hour);
        let chart_height = match window {
            Some(_) if !self.rises.is_empty() && left >= SHORTEST_CHART => left.min(TALLEST_CHART),
            _ => 0,
        };

        let [header, limits_area, chart, _, lists] = Layout::vertical([
            Constraint::Length(2),
            Constraint::Length(limits_height),
            Constraint::Length(chart_height),
            Constraint::Length(u16::from(chart_height > 0)),
            Constraint::Fill(1),
        ])
        .areas(area);

        frame.render_widget(self.header(), header);
        frame.render_widget(Paragraph::new(limits), limits_area);
        if let (Some(window), true) = (window, chart_height > 0) {
            self.draw_chart(frame, chart, window, now, zone);
        }

        let [first, second] = if has_two_columns {
            Layout::horizontal([Constraint::Fill(3), Constraint::Fill(2)])
                .spacing(2)
                .areas(lists)
        } else {
            Layout::vertical([Constraint::Length(height(&activity) + 1), Constraint::Fill(1)]).areas(lists)
        };
        frame.render_widget(Paragraph::new(activity), first);
        frame.render_widget(Paragraph::new(today), second);
    }

    fn header(&self) -> Line<'static> {
        let light = |is_on: bool, on: String, off: String| {
            if is_on {
                Span::from(format!("   ● {on}"))
            } else {
                Span::from(format!("   ○ {off}")).yellow()
            }
        };

        Line::from(vec![
            Span::from(self.name.clone()).bold(),
            Span::from(format!(" · {}", self.shown_as)),
            light(
                self.is_running,
                tr!("agent running", "agent jalan"),
                tr!("agent stopped", "agent mati"),
            ),
            light(
                self.is_connected,
                tr!("server connected", "server terhubung"),
                tr!("server unreachable", "server tidak bisa dihubungi"),
            ),
        ])
    }

    fn limit_lines(&self, width: u16, now: Timestamp, zone: &TimeZone) -> Vec<Line<'static>> {
        let mut lines = vec![Line::from(shared(self.shows_limits, tr!("CLAUDE LIMITS", "LIMIT CLAUDE"))).bold()];
        let Some(limits) = &self.limits else {
            lines.push(Line::from(tr!(
                "nothing from the Claude Code status line yet",
                "belum ada data dari statusline Claude Code"
            )));
            return lines;
        };

        let windows = [
            (tr!("5-hour", "5 jam"), limits.five_hour),
            (tr!("weekly", "mingguan"), limits.seven_day),
        ];
        for (label, window) in windows {
            lines.extend(window.map(|window| bar(&label, window, width, now)));
        }
        lines.extend(limits.gained_since_prompt.map(|gained| {
            Line::from(tr!(
                "+{gained}% since the last prompt",
                "+{gained}% sejak prompt terakhir"
            ))
        }));
        lines.extend(
            self.pace
                .as_ref()
                .map(|pace| Line::from(status::describe_pace(pace, zone))),
        );

        lines
    }

    /// The 5-hour window from its start to its reset, with the line stopping at the present.
    fn draw_chart(&self, frame: &mut Frame, area: Rect, window: Window, now: Timestamp, zone: &TimeZone) {
        let started_at = window.resets_at - pace::WINDOW_LENGTH;
        let line = steps(&self.rises, started_at, now);
        let top = f64::from(window.used_percentage.div_ceil(10).clamp(1, 10) * 10);
        let time = |at: Timestamp| at.to_zoned_datetime(zone.clone()).strftime("%H:%M").to_string();
        let middle = started_at + SignedDuration::from_secs(pace::WINDOW_LENGTH.as_secs() / 2);

        let dataset = Dataset::default()
            .marker(Marker::Braille)
            .graph_type(GraphType::Line)
            .data(&line);
        let chart = Chart::new(vec![dataset])
            .x_axis(
                Axis::default()
                    .bounds([0.0, pace::WINDOW_LENGTH.as_secs() as f64])
                    .labels([time(started_at), time(middle), time(window.resets_at)])
                    .style(Style::new().dim()),
            )
            .y_axis(
                Axis::default()
                    .bounds([0.0, top])
                    .labels(["0%".to_string(), format!("{top}%")])
                    .style(Style::new().dim()),
            );

        frame.render_widget(chart, area);
    }
}

/// Usage stays level between two rises, so the line climbs in steps.
fn steps(rises: &[(Timestamp, u8)], started_at: Timestamp, now: Timestamp) -> Vec<(f64, f64)> {
    let x = |at: Timestamp| at.duration_since(started_at).as_secs() as f64;
    let mut line: Vec<(f64, f64)> = Vec::new();

    for &(at, used_percentage) in rises {
        if let Some(&(_, level)) = line.last() {
            line.push((x(at), level));
        }
        line.push((x(at), f64::from(used_percentage)));
    }
    if let Some(&(_, level)) = line.last() {
        line.push((x(now), level));
    }

    line
}

fn bar(label: &str, window: Window, width: u16, now: Timestamp) -> Line<'static> {
    let left = Duration::try_from(window.resets_at.duration_since(now)).unwrap_or_default();
    let resets = tr!("resets in {}", "reset {} lagi"; status::describe(left));
    let length = usize::from(width).saturating_sub(48).clamp(10, 40);
    let filled = (usize::from(window.used_percentage) * length).div_ceil(100).min(length);
    let color = if window.used_percentage >= NEARLY_USED_UP {
        Color::Yellow
    } else {
        Color::Reset
    };

    Line::from(vec![
        Span::from(format!("{label:<LABEL_WIDTH$}")).dim(),
        Span::from("█".repeat(filled)).fg(color),
        Span::from("░".repeat(length - filled)).dim(),
        Span::from(format!(" {:>3}%   ", window.used_percentage)).fg(color),
        Span::from(resets).dim(),
    ])
}

fn section(title: String, rows: &[(String, String)]) -> Vec<Line<'static>> {
    let rows = rows.iter().map(|(label, value)| {
        Line::from(vec![
            Span::from(format!("{label:<LABEL_WIDTH$}")).dim(),
            Span::from(value.clone()),
        ])
    });

    [Line::from(title).bold()].into_iter().chain(rows).collect()
}

fn height(lines: &[Line]) -> u16 {
    lines.len().try_into().unwrap_or(u16::MAX)
}

#[cfg(test)]
mod tests {
    use anyhow::anyhow;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    use super::*;

    fn at(minutes: i64) -> Timestamp {
        Timestamp::UNIX_EPOCH + SignedDuration::from_mins(minutes)
    }

    fn dashboard() -> Dashboard {
        let snapshot = Snapshot {
            name: "Budi".into(),
            shown_as: "online".into(),
            is_running: true,
            is_connected: false,
            is_paused: false,
            limits: Some(Limits {
                five_hour: Some(Window {
                    used_percentage: 14,
                    resets_at: at(300),
                }),
                seven_day: None,
                gained_since_prompt: Some(2),
            }),
            shows_limits: false,
            pace: None,
            rises: vec![(at(60), 5), (at(120), 14)],
            now: vec![("Music".into(), "Resonance - HOME".into())],
            today: vec![("Online".into(), "5h 20m".into())],
        };

        Dashboard {
            snapshot: Some(snapshot),
            problem: None,
            zone: TimeZone::UTC,
        }
    }

    fn drawn(dashboard: &Dashboard, width: u16, height: u16) -> String {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal.draw(|frame| dashboard.draw(frame, at(180))).unwrap();

        terminal.backend().to_string()
    }

    #[test]
    fn a_large_terminal_shows_everything() {
        let screen = drawn(&dashboard(), 100, 30);

        for text in [
            "Budi · online",
            "● agent running",
            "○ server unreachable",
            "CLAUDE LIMITS (private)",
            "14%   resets in 2h 0m",
            "+2% since the last prompt",
            "20%",
            "00:00",
            "05:00",
            "Resonance - HOME",
            "5h 20m",
            "q quit   p pause sharing",
        ] {
            assert!(screen.contains(text), "{text} is missing from\n{screen}");
        }
    }

    #[test]
    fn a_small_terminal_gives_up_the_chart_first() {
        let screen = drawn(&dashboard(), 60, 14);

        assert!(!screen.contains("05:00"), "{screen}");
        assert!(screen.contains("Resonance - HOME"), "{screen}");
        assert!(screen.contains("5h 20m"), "{screen}");

        drawn(&dashboard(), 1, 1);
    }

    #[test]
    fn a_problem_keeps_the_last_stats() {
        let mut dashboard = dashboard();
        dashboard.receive(Err(anyhow!("control.json is not valid")));
        let screen = drawn(&dashboard, 100, 30);

        assert!(screen.contains("control.json is not valid"), "{screen}");
        assert!(screen.contains("Budi · online"), "{screen}");
    }

    #[test]
    fn usage_climbs_in_steps_until_now() {
        let line = steps(&[(at(1), 5), (at(2), 14)], at(0), at(3));

        assert_eq!(line, [(60.0, 5.0), (120.0, 5.0), (120.0, 14.0), (180.0, 14.0)]);
    }
}
