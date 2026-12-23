use crate::telemetry::{ProcessHealth, ProcessSnapshot};

pub struct AlertThresholds {
    pub cpu_warn_pct: f32,
    pub mem_warn_mb: f32,
}

pub fn evaluate_alerts(proc_item: &ProcessSnapshot, rules: &AlertThresholds) -> Vec<&'static str> {
    let mut flags = Vec::new();
    if proc_item.health == ProcessHealth::NotResponding {
        flags.push("HUNG_WINDOW");
    }
    if proc_item.cpu_pct >= rules.cpu_warn_pct {
        flags.push("HIGH_CPU");
    }
    if proc_item.mem_mb >= rules.mem_warn_mb {
        flags.push("HIGH_MEMORY");
    }
    if !proc_item.signed {
        flags.push("UNSIGNED_BINARY");
    }
    flags
}
