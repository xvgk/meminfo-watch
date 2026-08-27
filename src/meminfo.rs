use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemInfo {
    pub mem_total_kb: u64,
    pub mem_available_kb: u64,
    pub mem_free_kb: u64,
    pub buffers_kb: u64,
    pub cached_kb: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pressure {
    Ok,
    Warn,
    Critical,
}

impl MemInfo {
    pub fn used_percent(&self) -> f64 {
        if self.mem_total_kb == 0 {
            return 0.0;
        }
        let used = self.mem_total_kb.saturating_sub(self.mem_available_kb);
        (used as f64 / self.mem_total_kb as f64) * 100.0
    }

    pub fn pressure(&self, warn: f64, critical: f64) -> Pressure {
        let used = self.used_percent();
        if used >= critical {
            Pressure::Critical
        } else if used >= warn {
            Pressure::Warn
        } else {
            Pressure::Ok
        }
    }
}

pub fn parse_meminfo<R: BufRead>(reader: R) -> io::Result<MemInfo> {
    let mut total = None;
    let mut available = None;
    let mut free = None;
    let mut buffers = None;
    let mut cached = None;

    for line in reader.lines() {
        let line = line?;
        let (key, rest) = match line.split_once(':') {
            Some(parts) => parts,
            None => continue,
        };
        let value = rest
            .split_whitespace()
            .next()
            .and_then(|raw| raw.parse::<u64>().ok());
        match key {
            "MemTotal" => total = value,
            "MemAvailable" => available = value,
            "MemFree" => free = value,
            "Buffers" => buffers = value,
            "Cached" => cached = value,
            _ => {}
        }
    }

    let mem_total_kb = total.ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidData, "MemTotal is missing")
    })?;
    let mem_free_kb = free.unwrap_or(0);
    let buffers_kb = buffers.unwrap_or(0);
    let cached_kb = cached.unwrap_or(0);
    let mem_available_kb = available.unwrap_or_else(|| {
        mem_free_kb
            .saturating_add(buffers_kb)
            .saturating_add(cached_kb)
    });

    Ok(MemInfo {
        mem_total_kb,
        mem_available_kb,
        mem_free_kb,
        buffers_kb,
        cached_kb,
    })
}

pub fn read_meminfo<P: AsRef<Path>>(path: P) -> io::Result<MemInfo> {
    let file = File::open(path)?;
    parse_meminfo(BufReader::new(file))
}

pub fn format_report(info: &MemInfo, warn: f64, critical: f64) -> String {
    let pressure = info.pressure(warn, critical);
    let label = match pressure {
        Pressure::Ok => "ok",
        Pressure::Warn => "warn",
        Pressure::Critical => "critical",
    };
    format!(
        "mem_total_kb={} mem_available_kb={} used_pct={:.1} pressure={}",
        info.mem_total_kb,
        info.mem_available_kb,
        info.used_percent(),
        label
    )
}
