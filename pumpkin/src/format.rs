use crate::snapshot;
use pumpkin_plugin_api::{
    Server,
    text::TextComponent,
    wit::pumpkin::plugin::common::RgbColor,
};
const UNAVAILABLE: &str = "unavailable";
const TITLE: &str = "Minefetch";
const DIVIDER: &str = "═══════════════";
const LABEL_WIDTH: usize = 10;

struct Palette {
    accent: RgbColor,
    label: RgbColor,
    value: RgbColor,
    header: RgbColor,
    dim: RgbColor,
    tps_green: RgbColor,
    tps_yellow: RgbColor,
    tps_red: RgbColor,
}

impl Palette {
    fn new() -> Self {
        Self {
            accent: rgb(0x00, 0xAA, 0xFF),
            label: rgb(0xAA, 0xAA, 0xAA),
            value: rgb(0xFF, 0xFF, 0xFF),
            header: rgb(0xFF, 0xAA, 0x00),
            dim: rgb(0x55, 0x55, 0x55),
            tps_green: rgb(0x55, 0xFF, 0x55),
            tps_yellow: rgb(0xFF, 0xFF, 0x55),
            tps_red: rgb(0xFF, 0x55, 0x55),
        }
    }
}

fn rgb(r: u8, g: u8, b: u8) -> RgbColor {
    RgbColor { r, g, b }
}

pub struct DisplayValues {
    pub os: String,
    pub kernel: String,
    pub cpu: String,
    pub memory: String,
    pub disk: String,
    pub uptime: String,
    pub packages: String,
    pub version: String,
    pub java: String,
    pub players: String,
    pub server_memory: String,
    pub tps: f64,
    pub plugins: String,
    pub cores: String,
}

enum DisplayLineKind {
    Header,
    Blank,
    Section,
    Pair,
    Divider,
    Support,
}

struct DisplayLine {
    kind: DisplayLineKind,
    label: String,
    value: String,
    value_color: Option<RgbColor>,
}

impl DisplayLine {
    #[cfg(test)]
    fn plain(&self) -> String {
        match self.kind {
            DisplayLineKind::Header => format!("═══ {} ═══", self.label),
            DisplayLineKind::Blank => String::new(),
            DisplayLineKind::Section => self.label.clone(),
            DisplayLineKind::Pair | DisplayLineKind::Support => {
                format!("{}{}", self.label, self.value)
            }
            DisplayLineKind::Divider => DIVIDER.to_string(),
        }
    }

    fn component(&self, p: &Palette) -> TextComponent {
        match self.kind {
            DisplayLineKind::Header => TextComponent::text("")
                .add_child(TextComponent::text("═══ ").color_rgb(p.dim.clone()))
                .add_child(
                    TextComponent::text(&self.label)
                        .color_rgb(p.header.clone())
                        .bold(true),
                )
                .add_child(TextComponent::text(" ═══").color_rgb(p.dim.clone())),
            DisplayLineKind::Blank => TextComponent::text(""),
            DisplayLineKind::Section => {
                TextComponent::text(&self.label).color_rgb(p.accent.clone())
            }
            DisplayLineKind::Pair => TextComponent::text(&self.label)
                .color_rgb(p.label.clone())
                .add_child(
                    TextComponent::text(&self.value)
                        .color_rgb(self.value_color.clone().unwrap_or_else(|| p.value.clone())),
                ),
            DisplayLineKind::Divider => TextComponent::text(DIVIDER).color_rgb(p.dim.clone()),
            DisplayLineKind::Support => TextComponent::text(&self.label)
                .color_rgb(p.label.clone())
                .add_child(TextComponent::text(&self.value).color_rgb(p.dim.clone())),
        }
    }
}

/// Builds styled chat lines for `/fastfetch`, matching the shared display contract.
pub fn summary(server: &Server) -> Vec<TextComponent> {
    let values = collect(server);
    let palette = Palette::new();
    lines(&values)
        .into_iter()
        .map(|line| line.component(&palette))
        .collect()
}

#[cfg(test)]
fn plain_lines(values: &DisplayValues) -> Vec<String> {
    lines(values).iter().map(DisplayLine::plain).collect()
}

fn collect(server: &Server) -> DisplayValues {
    snapshot::reload();
    let sys = server.get_sys_info();

    let os = snapshot::get("os")
        .or_else(|| join(sys.os_name, sys.os_version))
        .unwrap_or_else(|| UNAVAILABLE.into());
    let cpu = snapshot::get("cpu").unwrap_or_else(|| match sys.cpu_count {
        Some(cores) => format!("{cores} cores"),
        None => UNAVAILABLE.into(),
    });
    let memory = snapshot::get("memory").unwrap_or_else(|| match (sys.used_memory, sys.total_memory) {
        (Some(used), Some(total)) if total > 0 => format!(
            "{} / {} ({:.0}%)",
            human_bytes(used),
            human_bytes(total),
            used as f64 / total as f64 * 100.0
        ),
        _ => UNAVAILABLE.into(),
    });
    let cores = snapshot::get("cpu_cores")
        .or_else(|| sys.cpu_count.map(|count| count.to_string()))
        .unwrap_or_else(|| UNAVAILABLE.into());

    DisplayValues {
        os,
        kernel: snapshot::get("kernel").unwrap_or_else(|| UNAVAILABLE.into()),
        cpu,
        memory,
        disk: snapshot::get("disk").unwrap_or_else(|| UNAVAILABLE.into()),
        uptime: snapshot::get("uptime").unwrap_or_else(|| UNAVAILABLE.into()),
        packages: snapshot::get("packages").unwrap_or_else(|| UNAVAILABLE.into()),
        version: if sys.pumpkin_version.is_empty() {
            UNAVAILABLE.into()
        } else {
            sys.pumpkin_version
        },
        java: UNAVAILABLE.into(),
        players: format!("{}/{}", server.get_player_count(), server.get_max_players()),
        server_memory: UNAVAILABLE.into(),
        tps: server.get_tps().clamp(0.0, 20.0),
        plugins: UNAVAILABLE.into(),
        cores,
    }
}

fn lines(values: &DisplayValues) -> Vec<DisplayLine> {
    vec![
        DisplayLine {
            kind: DisplayLineKind::Header,
            label: TITLE.into(),
            value: String::new(),
            value_color: None,
        },
        blank(),
        section("Host"),
        pair("OS", &values.os),
        pair("Kernel", &values.kernel),
        pair("CPU", &values.cpu),
        pair("RAM", &values.memory),
        pair("Disk", &values.disk),
        pair("Uptime", &values.uptime),
        pair("Packages", &values.packages),
        blank(),
        section("Server"),
        pair("Version", &values.version),
        pair("Java", &values.java),
        pair("Players", &values.players),
        pair("Memory", &values.server_memory),
        tps_pair(values.tps),
        pair("Plugins", &values.plugins),
        pair("Cores", &values.cores),
        blank(),
        DisplayLine {
            kind: DisplayLineKind::Divider,
            label: String::new(),
            value: String::new(),
            value_color: None,
        },
        support("Support:  ", "Ko-fi: https://ko-fi.com/ewancroft"),
        support("  ", "GitHub Sponsors: https://github.com/sponsors/ewanc26"),
    ]
}

fn blank() -> DisplayLine {
    DisplayLine {
        kind: DisplayLineKind::Blank,
        label: String::new(),
        value: String::new(),
        value_color: None,
    }
}

fn section(name: &str) -> DisplayLine {
    DisplayLine {
        kind: DisplayLineKind::Section,
        label: name.into(),
        value: String::new(),
        value_color: None,
    }
}

fn pair(name: &str, value: &str) -> DisplayLine {
    DisplayLine {
        kind: DisplayLineKind::Pair,
        label: format!("  {:<width$}", format!("{name}:"), width = LABEL_WIDTH),
        value: value.into(),
        value_color: None,
    }
}

fn tps_pair(tps: f64) -> DisplayLine {
    let mut line = pair("TPS", &format!("{tps:.1}"));
    let p = Palette::new();
    line.value_color = Some(if tps < 15.0 {
        p.tps_red
    } else if tps < 19.0 {
        p.tps_yellow
    } else {
        p.tps_green
    });
    line
}

fn support(label: &str, value: &str) -> DisplayLine {
    DisplayLine {
        kind: DisplayLineKind::Support,
        label: label.into(),
        value: value.into(),
        value_color: None,
    }
}

fn join(first: Option<String>, second: Option<String>) -> Option<String> {
    match (first, second) {
        (Some(a), Some(b)) => Some(format!("{a} {b}")),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    }
}

fn human_bytes(bytes: u64) -> String {
    const GIB: f64 = (1_u64 << 30) as f64;
    const MIB: f64 = (1_u64 << 20) as f64;
    const KIB: f64 = (1_u64 << 10) as f64;
    let value = bytes as f64;
    if value >= GIB {
        format!("{:.1} GiB", value / GIB)
    } else if value >= MIB {
        format!("{:.1} MiB", value / MIB)
    } else if value >= KIB {
        format!("{:.1} KiB", value / KIB)
    } else {
        format!("{bytes} B")
    }
}

#[cfg(test)]
fn human_duration(seconds: u64) -> String {
    if seconds < 60 {
        return "0m".into();
    }
    let days = seconds / 86_400;
    let hours = (seconds % 86_400) / 3_600;
    let minutes = (seconds % 3_600) / 60;
    if days > 0 {
        format!("{days}d {hours}h {minutes}m")
    } else if hours > 0 {
        format!("{hours}h {minutes}m")
    } else {
        format!("{minutes}m")
    }
}

#[cfg(test)]
mod tests {
    use super::{DisplayValues, human_bytes, human_duration, pair, plain_lines};
    use serde_json::Value;

    #[test]
    fn formats_binary_sizes() {
        assert_eq!(human_bytes(0), "0 B");
        assert_eq!(human_bytes(2048), "2.0 KiB");
        assert_eq!(human_bytes(2 * 1024 * 1024), "2.0 MiB");
        assert_eq!(human_bytes(3 * 1024 * 1024 * 1024), "3.0 GiB");
    }

    #[test]
    fn formats_durations() {
        assert_eq!(human_duration(30), "0m");
        assert_eq!(human_duration(90), "1m");
        assert_eq!(human_duration(3_660), "1h 1m");
        assert_eq!(human_duration(90_000), "1d 1h 0m");
    }

    #[test]
    fn aligns_labels() {
        assert_eq!(pair("OS", "macOS").plain(), "  OS:       macOS");
    }

    #[test]
    fn plain_output_matches_shared_display_fixture() {
        let fixture: Value =
            serde_json::from_str(include_str!("../../core/display-fixture.json")).unwrap();
        let values = &fixture["values"];

        let actual = plain_lines(&DisplayValues {
            os: values["os"].as_str().unwrap().into(),
            kernel: values["kernel"].as_str().unwrap().into(),
            cpu: values["cpu"].as_str().unwrap().into(),
            memory: values["memory"].as_str().unwrap().into(),
            disk: values["disk"].as_str().unwrap().into(),
            uptime: values["uptime"].as_str().unwrap().into(),
            packages: values["packages"].as_str().unwrap().into(),
            version: values["version"].as_str().unwrap().into(),
            java: values["java"].as_str().unwrap().into(),
            players: values["players"].as_str().unwrap().into(),
            server_memory: values["server_memory"].as_str().unwrap().into(),
            tps: values["tps"].as_f64().unwrap(),
            plugins: values["plugins"].as_str().unwrap().into(),
            cores: values["cores"].as_str().unwrap().into(),
        });

        let expected: Vec<String> = fixture["expected_lines"]
            .as_array()
            .unwrap()
            .iter()
            .map(|line| line.as_str().unwrap().into())
            .collect();

        assert_eq!(actual, expected);
    }
}
