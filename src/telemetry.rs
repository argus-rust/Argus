#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessHealth {
    Running,
    NotResponding,
    Suspended,
}

#[derive(Debug, Clone)]
pub struct ProcessSnapshot {
    pub pid: u32,
    pub name: String,
    pub cpu_pct: f32,
    pub mem_mb: f32,
    pub health: ProcessHealth,
    pub signed: bool,
}

pub struct SparklineBuffer {
    cap: usize,
    samples: Vec<f32>,
}

impl SparklineBuffer {
    pub fn new(capacity: usize) -> Self {
        Self {
            cap: capacity.max(4),
            samples: Vec::with_capacity(capacity.max(4)),
        }
    }

    pub fn push(&mut self, value: f32) {
        if self.samples.len() == self.cap {
            self.samples.remove(0);
        }
        self.samples.push(value.clamp(0.0, 100.0));
    }

    pub fn average(&self) -> f32 {
        if self.samples.is_empty() {
            return 0.0;
        }
        self.samples.iter().sum::<f32>() / self.samples.len() as f32
    }
}
