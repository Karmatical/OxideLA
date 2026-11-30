//! Operating system, power and memory facts for the benchmark record. Each probe
//! returns None where the platform does not expose the value, never a guess.

pub struct Os {
    pub name: String,
    pub version: Option<String>,
    pub kernel: Option<String>,
}

#[cfg(target_os = "windows")]
pub fn os() -> Os {
    #[repr(C)]
    struct VersionInfo {
        size: u32,
        major: u32,
        minor: u32,
        build: u32,
        platform: u32,
        service_pack: [u16; 128],
    }
    #[link(name = "ntdll")]
    unsafe extern "system" {
        fn RtlGetVersion(info: *mut VersionInfo) -> i32;
    }
    // RtlGetVersion fills a caller-owned structure whose size is set first; unlike
    // GetVersionEx it is not subject to compatibility shims.
    let version = unsafe {
        let mut info: VersionInfo = std::mem::zeroed();
        info.size = std::mem::size_of::<VersionInfo>() as u32;
        (RtlGetVersion(&mut info) == 0).then_some((info.major, info.minor, info.build))
    };
    let key = r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    let revision =
        registry(key, "UBR").and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok());
    let display = registry(key, "DisplayVersion");
    let name = match version {
        // Windows 11 still reports major version 10; build 22000 is its first release.
        Some((10, _, build)) if build >= 22_000 => "Windows 11".to_owned(),
        Some((major, _, _)) => format!("Windows {major}"),
        None => "Windows".to_owned(),
    };
    Os {
        name: match display {
            Some(display) => format!("{name} {display}"),
            None => name,
        },
        version: version.map(|(major, minor, build)| match revision {
            Some(ubr) => format!("{major}.{minor}.{build}.{ubr}"),
            None => format!("{major}.{minor}.{build}"),
        }),
        kernel: None,
    }
}

/// One value of a registry key, through reg.exe as the CPU model is read.
#[cfg(target_os = "windows")]
fn registry(key: &str, value: &str) -> Option<String> {
    use std::os::windows::process::CommandExt;
    let reg = std::path::PathBuf::from(std::env::var_os("SystemRoot")?)
        .join("System32")
        .join("reg.exe");
    let output = std::process::Command::new(reg)
        .args(["query", key, "/v", value])
        .creation_flags(0x08000000) // CREATE_NO_WINDOW
        .output()
        .ok()?;
    output.status.success().then_some(())?;
    let text = String::from_utf8_lossy(&output.stdout);
    let line = text.lines().find(|l| l.trim_start().starts_with(value))?;
    let found = line.split_whitespace().nth(2)?.trim();
    (!found.is_empty()).then(|| found.to_owned())
}

#[cfg(target_os = "linux")]
pub fn os() -> Os {
    let release = std::fs::read_to_string("/etc/os-release").unwrap_or_default();
    let field = |key: &str| {
        release
            .lines()
            .find_map(|l| l.strip_prefix(key)?.strip_prefix('='))
            .map(|v| v.trim().trim_matches('"').to_owned())
    };
    Os {
        name: field("PRETTY_NAME")
            .or_else(|| field("NAME"))
            .unwrap_or_else(|| "Linux".into()),
        version: field("VERSION_ID"),
        kernel: std::fs::read_to_string("/proc/sys/kernel/osrelease")
            .ok()
            .map(|v| v.trim().to_owned()),
    }
}

#[cfg(target_os = "macos")]
pub fn os() -> Os {
    let sw_vers = |flag: &str| command("/usr/bin/sw_vers", &[flag]);
    Os {
        name: format!("macOS {}", sw_vers("-productVersion").unwrap_or_default())
            .trim()
            .to_owned(),
        version: sw_vers("-buildVersion"),
        kernel: command("/usr/bin/uname", &["-r"]),
    }
}

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
pub fn os() -> Os {
    Os {
        name: std::env::consts::OS.to_owned(),
        version: None,
        kernel: None,
    }
}

#[cfg(target_os = "macos")]
fn command(program: &str, args: &[&str]) -> Option<String> {
    let output = std::process::Command::new(program)
        .args(args)
        .output()
        .ok()?;
    output.status.success().then_some(())?;
    let text = String::from_utf8(output.stdout).ok()?;
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

/// Whether the machine is running from a battery: laptops throttle there.
#[cfg(target_os = "windows")]
pub fn on_battery() -> Option<bool> {
    #[repr(C)]
    #[derive(Default)]
    struct PowerStatus {
        ac_line: u8,
        battery_flag: u8,
        battery_percent: u8,
        saver: u8,
        battery_seconds: u32,
        full_battery_seconds: u32,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetSystemPowerStatus(status: *mut PowerStatus) -> i32;
    }
    let mut status = PowerStatus::default();
    // Fills a caller-owned SYSTEM_POWER_STATUS.
    if unsafe { GetSystemPowerStatus(&mut status) } == 0 {
        return None;
    }
    match status.ac_line {
        0 => Some(true),
        1 => Some(false),
        _ => None,
    }
}

#[cfg(target_os = "linux")]
pub fn on_battery() -> Option<bool> {
    let supplies = std::fs::read_dir("/sys/class/power_supply").ok()?;
    let mut discharging = false;
    for entry in supplies.flatten() {
        let read = |name: &str| {
            std::fs::read_to_string(entry.path().join(name))
                .map(|v| v.trim().to_owned())
                .unwrap_or_default()
        };
        if read("type") == "Battery" && read("status") == "Discharging" {
            discharging = true;
        }
    }
    // A desktop has no battery at all, which is mains power.
    Some(discharging)
}

#[cfg(target_os = "macos")]
pub fn on_battery() -> Option<bool> {
    let text = command("/usr/bin/pmset", &["-g", "batt"])?;
    if text.contains("'Battery Power'") {
        Some(true)
    } else if text.contains("'AC Power'") {
        Some(false)
    } else {
        None
    }
}

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
pub fn on_battery() -> Option<bool> {
    None
}

/// Installed memory where the F3 memory probe has no implementation.
#[cfg(target_os = "macos")]
pub fn total_memory() -> Option<u64> {
    command("/usr/sbin/sysctl", &["-n", "hw.memsize"])?
        .parse()
        .ok()
}

#[cfg(not(target_os = "macos"))]
pub fn total_memory() -> Option<u64> {
    None
}
