mod rules;
mod telemetry;

use rules::{evaluate_alerts, AlertThresholds};
use telemetry::{ProcessHealth, ProcessSnapshot, SparklineBuffer};

fn main() {
    let rules = AlertThresholds {
        cpu_warn_pct: 80.0,
        mem_warn_mb: 2048.0,
    };
    let mut cpu_ring = SparklineBuffer::new(8);
    for sample in [18.5, 24.0, 41.0, 39.2, 42.1] {
        cpu_ring.push(sample);
    }

    let procs = [
        ProcessSnapshot { pid: 16071, name: "argus.exe".into(), cpu_pct: 0.2, mem_mb: 17.8, health: ProcessHealth::Running, signed: true },
        ProcessSnapshot { pid: 17962, name: "notepad++.exe".into(), cpu_pct: 0.3, mem_mb: 112.5, health: ProcessHealth::NotResponding, signed: true },
        ProcessSnapshot { pid: 8844, name: "code.exe".into(), cpu_pct: 27.0, mem_mb: 3480.0, health: ProcessHealth::Running, signed: false },
    ];

    println!("Argus v0.9.2 Probe | CPU avg: {:.1}%", cpu_ring.average());
    for p in &procs {
        let alerts = evaluate_alerts(p, &rules);
        println!("[PID {:>5}] {:<16} cpu={:>4.1}% mem={:>6.1}MB alerts={:?}", p.pid, p.name, p.cpu_pct, p.mem_mb, alerts);
    }
}
