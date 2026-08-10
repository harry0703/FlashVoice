use sysinfo::System;

#[derive(Debug, Clone)]
pub struct SystemInfo {
    pub name: String,
    pub cpu_arch: String,
    pub os_version: String,
    pub locale: String,
    pub timezone: String,
    pub target_arch: String,
    pub platform: String,
}

impl SystemInfo {
    /// Collects non-identifying platform data used by the settings and support UI.
    pub fn current() -> Self {
        let name = System::name().unwrap_or_else(|| "Unknown".to_string());
        let cpu_arch = System::cpu_arch();
        let os_version = System::long_os_version().unwrap_or_else(|| "Unknown".to_string());
        let locale = sys_locale::get_locale().unwrap_or_else(|| "en-US".to_string());
        let timezone = iana_time_zone::get_timezone().unwrap_or_else(|_| "UTC".to_string());

        let target_arch = Self::get_target_arch();

        let platform = Self::get_platform();

        Self {
            name,
            cpu_arch,
            os_version,
            locale,
            timezone,
            target_arch,
            platform,
        }
    }

    fn get_target_arch() -> String {
        #[cfg(target_arch = "aarch64")]
        {
            "arm64".to_string()
        }
        #[cfg(target_arch = "x86_64")]
        {
            "x64".to_string()
        }
        #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
        {
            "unknown".to_string()
        }
    }

    fn get_platform() -> String {
        #[cfg(target_os = "macos")]
        {
            "macos".to_string()
        }
        #[cfg(target_os = "windows")]
        {
            "windows".to_string()
        }
        #[cfg(target_os = "linux")]
        {
            "linux".to_string()
        }
        #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
        {
            "unknown".to_string()
        }
    }
}

/// Returns non-identifying information about the current operating system.
///
/// ```
/// let info = flashvoice_utils::get_system_info();
/// println!("Platform: {}", info.platform);
/// println!("OS Version: {}", info.os_version);
/// ```
pub fn get_system_info() -> SystemInfo {
    SystemInfo::current()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_system_info() {
        let info = get_system_info();
        println!("System Info: {info:?}");

        assert!(!info.cpu_arch.is_empty());
        assert!(!info.platform.is_empty());
        assert!(!info.target_arch.is_empty());
    }
}
