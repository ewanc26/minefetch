use serde_json::Value;
use std::{
    collections::BTreeMap,
    fs,
    path::PathBuf,
    sync::{LazyLock, RwLock},
};

const HOST_FILE: &str = "host.json";

static HOST: LazyLock<RwLock<BTreeMap<String, String>>> =
    LazyLock::new(|| RwLock::new(BTreeMap::new()));
static DATA_FOLDER: LazyLock<RwLock<String>> = LazyLock::new(|| RwLock::new(String::new()));

/// Loads the shared Minefetch host snapshot.
///
/// `core/` writes one fastfetch JSON document that both the Paper and Pumpkin
/// plugins consume. Missing or malformed snapshots only hide individual fields;
/// the command still works with Pumpkin's live host API values.
pub fn init(data_folder: &str) {
    *DATA_FOLDER.write().unwrap_or_else(|e| e.into_inner()) = data_folder.replace('\\', "/");
    reload();
}

/// Reloads the snapshot from the configured data folder.
pub fn reload() {
    let folder = DATA_FOLDER.read().unwrap_or_else(|e| e.into_inner()).clone();
    if folder.is_empty() {
        return;
    }
    let path = PathBuf::from(folder).join(HOST_FILE);

    match fs::read_to_string(&path) {
        Ok(text) => match serde_json::from_str::<Value>(&text) {
            Ok(value) => {
                let parsed = parse_fastfetch(value);
                *HOST.write().unwrap_or_else(|e| e.into_inner()) = parsed;
            }
            Err(err) => {
                tracing::warn!(path = %path.display(), error = %err, "invalid shared host snapshot");
            }
        },
        Err(err) => {
            tracing::debug!(path = %path.display(), error = %err, "shared host snapshot unavailable");
        }
    }
}

pub fn get(key: &str) -> Option<String> {
    HOST.read()
        .unwrap_or_else(|e| e.into_inner())
        .get(key)
        .cloned()
        .filter(|value| !value.is_empty())
}

fn parse_fastfetch(value: Value) -> BTreeMap<String, String> {
    let mut values = BTreeMap::new();
    let Some(entries) = value.as_array() else {
        return values;
    };

    let mut modules: BTreeMap<String, Value> = BTreeMap::new();
    for entry in entries {
        let Some(kind) = entry.get("type").and_then(Value::as_str) else {
            continue;
        };
        if let Some(result) = entry.get("result") {
            modules.insert(kind.to_string(), result.clone());
        }
    }

    if let Some(os) = modules.get("OS") {
        let name = text(os, &["name", "id"]).unwrap_or_else(|| "Unknown".into());
        let version = text(os, &["version"]).unwrap_or_default();
        let build = text(os, &["buildID"]).unwrap_or_default();
        let full_version = match (version.is_empty(), build.is_empty()) {
            (false, false) => format!("{version} ({build})"),
            (false, true) => version,
            (true, false) => format!("({build})"),
            (true, true) => String::new(),
        };
        set(&mut values, "os_name", &name);
        set(&mut values, "os_version", &full_version);
    }

    if let Some(kernel) = modules.get("Kernel") {
        let name = text(kernel, &["name"]).unwrap_or_default();
        let release = text(kernel, &["release"]).unwrap_or_default();
        set(&mut values, "kernel", &join_nonempty(&[name, release]));
        if let Some(arch) = text(kernel, &["architecture"]) {
            set(&mut values, "arch", &arch);
        }
    }

    if let Some(cpu) = modules.get("CPU") {
        if let Some(model) = text(cpu, &["cpu"]) {
            set(&mut values, "cpu_model", &model);
        }
        let cores = cpu
            .get("cores")
            .and_then(|c| number(c, &["physical", "logical", "online"]));
        if let Some(cores) = cores {
            values.insert("cpu_cores".into(), cores.to_string());
        }
    }

    if let Some(memory) = modules.get("Memory") {
        let total = number(memory, &["total"]);
        let used = number(memory, &["used"]);
        if let Some(total) = total {
            set(&mut values, "memory_total", &format_bytes(total));
        }
        if let Some(used) = used {
            set(&mut values, "memory_used", &format_bytes(used));
        }
        if let (Some(total), Some(used)) = (total, used) {
            if total > 0 {
                values.insert("memory_capacity".into(), format!("{:.0}%", used as f64 / total as f64 * 100.0));
            }
        }
    }

    if let Some(disks) = modules.get("Disk").and_then(Value::as_array) {
        let selected = disks
            .iter()
            .find(|disk| text(disk, &["mountpoint"]).as_deref() == Some("/"))
            .or_else(|| disks.first());
        if let Some(disk) = selected {
            if let Some(bytes) = disk.get("bytes") {
                let total = number(bytes, &["total"]);
                let free = number(bytes, &["free"]);
                let used = number(bytes, &["used"]).or_else(|| {
                    free.and_then(|free| total.and_then(|total| total.checked_sub(free)))
                });
                if let Some(total) = total {
                    set(&mut values, "disk_total", &format_bytes(total));
                }
                if let Some(used) = used {
                    set(&mut values, "disk_used", &format_bytes(used));
                }
                if let (Some(total), Some(used)) = (total, used) {
                    if total > 0 {
                        values.insert("disk_capacity".into(), format!("{:.0}%", used as f64 / total as f64 * 100.0));
                    }
                }
            }
        }
    }

    if let Some(uptime) = modules.get("Uptime") {
        if let Some(seconds) = number(uptime, &["uptime"]) {
            set(&mut values, "host_uptime", &human_duration(seconds));
        }
    }

    if let Some(packages) = modules.get("Packages") {
        if let Some(all) = number(packages, &["all"]) {
            values.insert("packages".into(), all.to_string());
        }
    }

    values
}

fn set(values: &mut BTreeMap<String, String>, key: &str, value: &str) {
    if !value.is_empty() {
        values.insert(key.to_string(), value.to_string());
    }
}

fn text(value: &Value, keys: &[&str]) -> Option<String> {
    for key in keys {
        if let Some(found) = value.get(*key).and_then(Value::as_str) {
            let found = found.trim();
            if !found.is_empty() {
                return Some(found.to_string());
            }
        }
    }
    None
}

fn number(value: &Value, keys: &[&str]) -> Option<u64> {
    for key in keys {
        let Some(found) = value.get(*key) else {
            continue;
        };
        if let Some(number) = found.as_u64() {
            return Some(number);
        }
        if let Some(number) = found.as_str().and_then(|s| s.parse::<u64>().ok()) {
            return Some(number);
        }
    }
    None
}

fn join_nonempty(parts: &[String]) -> String {
    parts
        .iter()
        .filter(|part| !part.is_empty())
        .cloned()
        .collect::<Vec<_>>()
        .join(" ")
}

fn format_bytes(bytes: u64) -> String {
    const GIB: u64 = 1 << 30;
    const MIB: u64 = 1 << 20;
    const KIB: u64 = 1 << 10;
    if bytes >= GIB {
        format!("{:.1} GiB", bytes as f64 / GIB as f64)
    } else if bytes >= MIB {
        format!("{:.1} MiB", bytes as f64 / MIB as f64)
    } else if bytes >= KIB {
        format!("{:.1} KiB", bytes as f64 / KIB as f64)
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
    use super::parse_fastfetch;

    #[test]
    fn parses_shared_fastfetch_snapshot() {
        let json = r#"[
            {"type":"OS","result":{"name":"macOS","version":"27.2.1","buildID":"26B131"}},
            {"type":"Kernel","result":{"name":"Darwin","release":"27.2.0","architecture":"arm64"}},
            {"type":"Uptime","result":{"uptime":"90061"}},
            {"type":"CPU","result":{"cpu":"Apple M4","cores":{"physical":10}}},
            {"type":"Memory","result":{"total":25769803776,"used":12884901888}},
            {"type":"Disk","result":[{"mountpoint":"/","bytes":{"total":2147483648,"free":1073741824}}]}
        ]"#;

        let values = parse_fastfetch(serde_json::from_str(json).unwrap());
        assert_eq!(values.get("os_name").map(String::as_str), Some("macOS"));
        assert_eq!(values.get("os_version").map(String::as_str), Some("27.2.1 (26B131)"));
        assert_eq!(values.get("kernel").map(String::as_str), Some("Darwin 27.2.0"));
        assert_eq!(values.get("arch").map(String::as_str), Some("arm64"));
        assert_eq!(values.get("cpu_model").map(String::as_str), Some("Apple M4"));
        assert_eq!(values.get("cpu_cores").map(String::as_str), Some("10"));
        assert_eq!(values.get("memory_used").map(String::as_str), Some("12.0 GiB"));
        assert_eq!(values.get("disk_used").map(String::as_str), Some("1.0 GiB"));
        assert_eq!(values.get("disk_capacity").map(String::as_str), Some("50%"));
        assert_eq!(values.get("host_uptime").map(String::as_str), Some("1d 1h 1m"));
    }
}
