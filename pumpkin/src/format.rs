use crate::snapshot;
use pumpkin_plugin_api::Server;
use std::time::Instant;

/// Builds the chat lines broadcast by `/fastfetch`.
pub fn summary(server: &Server, _data_folder: &str, started: Option<Instant>) -> Vec<String> {
    let sys = server.get_sys_info();

    let os_name = snapshot::get("os_name").or(sys.os_name);
    let os_version = snapshot::get("os_version").or(sys.os_version);
    let os = join(os_name, os_version).unwrap_or_else(|| "unknown".into());

    let kernel = join(snapshot::get("kernel"), snapshot::get("arch"))
        .unwrap_or_else(|| "unavailable".into());

    let cpu = match (snapshot::get("cpu_model"), sys.cpu_count) {
        (Some(model), Some(cores)) => format!("{model} ({cores} cores)"),
        (Some(model), None) => model,
        (None, Some(cores)) => format!("{cores} cores"),
        (None, None) => "unavailable".into(),
    };

    let memory = match (sys.used_memory, sys.total_memory) {
        (Some(used), Some(total)) if total > 0 => format!(
            "{} / {} ({:.0}% used)",
            human_bytes(used),
            human_bytes(total),
            used as f64 / total as f64 * 100.0
        ),
        _ => match (
            snapshot::get("memory_used"),
            snapshot::get("memory_total"),
            snapshot::get("memory_capacity"),
        ) {
            (Some(used), Some(total), Some(capacity)) => {
                format!("{used} / {total} ({capacity} used)")
            }
            (Some(used), Some(total), None) => format!("{used} / {total}"),
            _ => "unavailable".into(),
        },
    };

    let disk = match (
        snapshot::get("disk_used"),
        snapshot::get("disk_total"),
        snapshot::get("disk_capacity"),
    ) {
        (Some(used), Some(total), Some(cap)) => format!("{used} / {total} ({cap} used)"),
        (Some(used), Some(total), None) => format!("{used} / {total}"),
        _ => "unavailable".into(),
    };

    let uptime = started
        .map(|instant| human_duration(instant.elapsed().as_secs()))
        .or_else(|| snapshot::get("host_uptime"))
        .unwrap_or_else(|| "unavailable".into());

    let players = format!(
        "{}/{}",
        server.get_player_count(),
        server.get_max_players()
    );

    vec![
        "Minefetch for Pumpkin".to_string(),
        pair("OS", &os),
        pair("Kernel", &kernel),
        pair("CPU", &cpu),
        pair("Memory", &memory),
        pair("Disk", &disk),
        pair("Uptime", &uptime),
        pair("Server", &sys.pumpkin_version),
        pair("Players", &players),
    ]
}

fn pair(label: &str, value: &str) -> String {
    format!("  {label:<11} {value}")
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
    use super::{human_bytes, human_duration, pair};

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
        assert_eq!(pair("OS", "macOS"), "  OS          macOS");
    }
}
