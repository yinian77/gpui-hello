use sysinfo::System;

#[allow(dead_code)]
#[derive(Clone, Debug, Default)]
pub(crate) struct SystemInfo {
    pub os: String,
    pub host_name: String,
    pub kernel: String,
    pub cpu: String,
    pub logical_cpus: usize,
    pub physical_cores: Option<usize>,
    pub total_memory_mb: u64,
    pub used_memory_mb: u64,
    pub uptime_secs: u64,
}

fn bytes_to_mb(bytes: u64) -> u64 {
    bytes / 1024 / 1024
}

/// 采集一次系统信息。纯函数，不持有状态，任何模块都可以直接调用。
pub(crate) fn collect() -> Result<SystemInfo, String> {
    let sys = System::new_all();
    let cpus = sys.cpus();
    let cpu = cpus
        .first()
        .map(|value| value.brand().trim().to_string())
        .unwrap_or_default();

    if cpu.is_empty() {
        return Err("未检测到 CPU 信息".to_string());
    }

    Ok(SystemInfo {
        os: System::long_os_version().unwrap_or_else(|| "未知系统".to_string()),
        host_name: System::host_name().unwrap_or_default(),
        kernel: System::kernel_version().unwrap_or_default(),
        cpu,
        logical_cpus: cpus.len(),
        physical_cores: sys.physical_core_count(),
        total_memory_mb: bytes_to_mb(sys.total_memory()),
        used_memory_mb: bytes_to_mb(sys.used_memory()),
        uptime_secs: System::uptime(),
    })
}
