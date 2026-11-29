use crate::snapshot;
use pumpkin_plugin_api::{
    Server,
    text::TextComponent,
    wit::pumpkin::plugin::common::RgbColor,
};
use std::time::Instant;

struct Palette {
    accent: RgbColor,
    label: RgbColor,
    value: RgbColor,
    header: RgbColor,
    dim: RgbColor,
}

impl Palette {
    fn new() -> Self {
        Self {
            accent: RgbColor { r: 0x00, g: 0xAA, b: 0xFF },
            label: RgbColor { r: 0xAA, g: 0xAA, b: 0xAA },
            value: RgbColor { r: 0xFF, g: 0xFF, b: 0xFF },
            header: RgbColor { r: 0xFF, g: 0xAA, b: 0x00 },
            dim: RgbColor { r: 0x55, g: 0x55, b: 0x55 },
        }
    }
}

/// Builds styled chat lines for `/fastfetch`, matching Paper Minefetch layout.
pub fn summary(server: &Server, _data_folder: &str, started: Option<Instant>) -> Vec<TextComponent> {
    snapshot::reload();
    let sys = server.get_sys_info();
    let p = Palette::new();

    let os_name = snapshot::get("os_name").or(sys.os_name);
    let os_version = snapshot::get("os_version").or(sys.os_version);
    let os = join(os_name, os_version).unwrap_or_else(|| "unknown".into());

    let kernel = join(snapshot::get("kernel"), snapshot::get("arch"))
        .unwrap_or_else(|| "unavailable".into());

    let cpu = match (snapshot::get("cpu_model"), sys.cpu_count) {
        (Some(model), Some(cores)) => format!("{model} ({cores})"),
        (Some(model), None) => model,
        (None, Some(cores)) => format!("{cores} cores"),
        (None, None) => "unavailable".into(),
    };

    let memory = match (sys.used_memory, sys.total_memory) {
        (Some(used), Some(total)) if total > 0 => format!(
            "{} / {} ({:.0}%)",
            human_bytes(used),
            human_bytes(total),
            used as f64 / total as f64 * 100.0
        ),
        _ => match (
            snapshot::get("memory_used"),
            snapshot::get("memory_total"),
            snapshot::get("memory_capacity"),
        ) {
            (Some(used), Some(total), Some(capacity)) => format!("{used} / {total} ({capacity})"),
            (Some(used), Some(total), None) => format!("{used} / {total}"),
            _ => "unavailable".into(),
        },
    };

    let disk = match (
        snapshot::get("disk_used"),
        snapshot::get("disk_total"),
        snapshot::get("disk_capacity"),
    ) {
        (Some(used), Some(total), Some(cap)) => format!("{used} / {total} ({cap})"),
        (Some(used), Some(total), None) => format!("{used} / {total}"),
        _ => "unavailable".into(),
    };

    let uptime = started
        .map(|instant| human_duration(instant.elapsed().as_secs()))
        .or_else(|| snapshot::get("host_uptime"))
        .unwrap_or_else(|| "unavailable".into());

    let players = format!("{}/{}", server.get_player_count(), server.get_max_players());
    let tps = server.get_tps().clamp(0.0, 20.0);

    let mut lines = Vec::new();
    lines.push(header(&p));
    lines.push(blank());

    lines.push(section("Host", &p));
    lines.push(kv("OS", &os, &p));
    lines.push(kv("Kernel", &kernel, &p));
    lines.push(kv("CPU", &cpu, &p));
    lines.push(kv("RAM", &memory, &p));
    if disk != "unavailable" {
        lines.push(kv("Disk", &disk, &p));
    }
    lines.push(kv("Uptime", &uptime, &p));
    if let Some(packages) = snapshot::get("packages") {
        lines.push(kv("Packages", &packages, &p));
    }

    lines.push(blank());
    lines.push(section("Server", &p));
    lines.push(kv("Version", &sys.pumpkin_version, &p));
    lines.push(kv("Java", "N/A (Pumpkin)", &p));
    lines.push(kv("Players", &players, &p));
    lines.push(kv_tps(tps, &p));
    lines.push(kv("MSPT", &format!("{:.1}", server.get_mspt()), &p));
    lines.push(kv("Plugins", "N/A (Pumpkin)", &p));
    if let Some(cores) = sys.cpu_count {
        lines.push(kv("Cores", &cores.to_string(), &p));
    }

    lines.push(blank());
    lines.push(divider(&p));
    lines.push(support_line("Support:", "  Ko-fi: https://ko-fi.com/ewancroft", &p));
    lines.push(support_line("  ", "GitHub Sponsors: https://github.com/sponsors/ewanc26", &p));

    lines
}

fn header(p: &Palette) -> TextComponent {
    let mut line = TextComponent::text("");
    let left = TextComponent::text("═══ ").color_rgb(p.dim.clone());
    let title = TextComponent::text("Minefetch")
        .color_rgb(p.header.clone())
        .bold(true);
    let right = TextComponent::text(" ═══").color_rgb(p.dim.clone());
    line = line.add_child(left);
    line = line.add_child(title);
    line = line.add_child(right);
    line
}

fn divider(p: &Palette) -> TextComponent {
    TextComponent::text("═══════════════").color_rgb(p.dim.clone())
}

fn blank() -> TextComponent {
    TextComponent::text("")
}

fn section(name: &str, p: &Palette) -> TextComponent {
    TextComponent::text(name).color_rgb(p.accent.clone())
}

fn kv(label: &str, value: &str, p: &Palette) -> TextComponent {
    let mut line = TextComponent::text("  ");
    let k = TextComponent::text(&format!("{label:<9} ")).color_rgb(p.label.clone());
    let v = TextComponent::text(value).color_rgb(p.value.clone());
    line = line.add_child(k);
    line = line.add_child(v);
    line
}

fn kv_tps(tps: f64, p: &Palette) -> TextComponent {
    let mut line = TextComponent::text("  ");
    let k = TextComponent::text(&format!("{:<9} ", "TPS")).color_rgb(p.label.clone());
    let color = if tps < 15.0 {
        RgbColor { r: 0xFF, g: 0x55, b: 0x55 }
    } else if tps < 19.0 {
        RgbColor { r: 0xFF, g: 0xFF, b: 0x55 }
    } else {
        RgbColor { r: 0x55, g: 0xFF, b: 0x55 }
    };
    let v = TextComponent::text(&format!("{tps:.1}")).color_rgb(color);
    line = line.add_child(k);
    line = line.add_child(v);
    line
}

fn support_line(label: &str, value: &str, p: &Palette) -> TextComponent {
    let mut line = TextComponent::text("");
    let k = TextComponent::text(label).color_rgb(p.label.clone());
    let v = TextComponent::text(value).color_rgb(p.dim.clone());
    line = line.add_child(k);
    line = line.add_child(v);
    line
}

#[cfg(test)]
fn kv_plain(label: &str, value: &str) -> String {
    format!("  {label:<9} {value}")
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

fn human_duration(seconds: u64) -> String {
    if seconds < 60 {
        return format!("{seconds}s");
    }
    let days = seconds / 86_400;
    let hours = (seconds % 86_400) / 3_600;
    let minutes = (seconds % 3_600) / 60;
    let secs = seconds % 60;
    if days > 0 {
        format!("{days}d {hours}h {minutes}m")
    } else if hours > 0 {
        format!("{hours}h {minutes}m")
    } else if minutes > 0 {
        format!("{minutes}m {secs}s")
    } else {
        format!("{secs}s")
    }
}

#[cfg(test)]
mod tests {
    use super::{human_bytes, human_duration, kv_plain};

    #[test]
    fn formats_binary_sizes() {
        assert_eq!(human_bytes(0), "0 B");
        assert_eq!(human_bytes(2048), "2.0 KiB");
        assert_eq!(human_bytes(2 * 1024 * 1024), "2.0 MiB");
        assert_eq!(human_bytes(3 * 1024 * 1024 * 1024), "3.0 GiB");
    }

    #[test]
    fn formats_durations() {
        assert_eq!(human_duration(30), "30s");
        assert_eq!(human_duration(90), "1m 30s");
        assert_eq!(human_duration(3_660), "1h 1m");
        assert_eq!(human_duration(90_000), "1d 1h 0m");
    }

    #[test]
    fn aligns_labels() {
        assert_eq!(kv_plain("OS", "macOS"), "  OS        macOS");
    }
}
