use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;

use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_11_0;
use windows::Win32::Graphics::Direct3D12::{
    D3D12_FEATURE_D3D12_OPTIONS16, D3D12_FEATURE_DATA_D3D12_OPTIONS16, D3D12CreateDevice,
    ID3D12Device,
};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE, IDXGIAdapter1, IDXGIFactory1,
};
use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::System::Registry::{
    HKEY_LOCAL_MACHINE, KEY_READ, RRF_RT_REG_SZ, RegCloseKey, RegGetValueW, RegOpenKeyExW,
};
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuProfile {
    IntelArcB580,
    IntelArcB570,
    IntelArcOther,
    AmdRadeon,
    NvidiaRtx,
    Unknown,
}

#[derive(Debug, Clone)]
pub struct HardwareInfo {
    pub gpu_name: String,
    pub vendor_id: u32,
    pub device_id: u32,
    pub vram_mb: u64,
    pub driver_version: Option<String>,
    pub rebar_supported: Option<bool>,
    pub profile: GpuProfile,
    pub cpu_name: String,
    pub cpu_threads: usize,
    pub ram_mb: u64,
    pub native_resolution: Option<(u32, u32)>,
}

impl HardwareInfo {
    pub fn detect() -> Self {
        let (gpu_name, vendor_id, device_id, vram_mb, rebar_supported) = detect_best_gpu();
        let driver_version = detect_gpu_driver_version(vendor_id, device_id, &gpu_name);
        let profile = classify_gpu(&gpu_name, vendor_id, device_id);
        let cpu_name = detect_cpu_name();
        let cpu_threads = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(8);
        let ram_mb = detect_ram_mb();
        let native_resolution = detect_primary_resolution();

        Self {
            gpu_name,
            vendor_id,
            device_id,
            vram_mb,
            driver_version,
            rebar_supported,
            profile,
            cpu_name,
            cpu_threads,
            ram_mb,
            native_resolution,
        }
    }

    pub fn recommended_stream_budget_mb(&self) -> u32 {
        let gpu_budget = match self.profile {
            GpuProfile::IntelArcB580 => 4600,
            GpuProfile::IntelArcB570 => 3800,
            GpuProfile::IntelArcOther => {
                if self.vram_mb >= 11500 {
                    4600
                } else if self.vram_mb >= 9500 {
                    3800
                } else {
                    2800
                }
            }
            GpuProfile::AmdRadeon | GpuProfile::NvidiaRtx | GpuProfile::Unknown => {
                if self.vram_mb >= 11500 {
                    4600
                } else if self.vram_mb >= 9500 {
                    3800
                } else {
                    2800
                }
            }
        };

        // Prevent Windows pagefile.sys swap thrashing (10 FPS slideshows + heavy SSD writes)
        // on <=16 GB RAM PCs while leaving 24 GB / 32 GB+ systems completely untouched.
        if self.has_low_ram() {
            gpu_budget.min(2200)
        } else if self.is_16gb_ram_mode() {
            gpu_budget.min(2600)
        } else {
            gpu_budget
        }
    }

    pub fn recommended_upscaler(&self) -> &'static str {
        match self.profile {
            GpuProfile::IntelArcB580
            | GpuProfile::IntelArcB570
            | GpuProfile::IntelArcOther => "xess",
            GpuProfile::AmdRadeon => "fsr",
            GpuProfile::NvidiaRtx => "dlss",
            GpuProfile::Unknown => "xess",
        }
    }

    pub fn recommended_frame_generator(&self) -> &'static str {
        match self.profile {
            GpuProfile::IntelArcB580
            | GpuProfile::IntelArcB570
            | GpuProfile::IntelArcOther => "xess",
            GpuProfile::AmdRadeon => "fsr",
            GpuProfile::NvidiaRtx => "dlss",
            GpuProfile::Unknown => "xess",
        }
    }

    pub fn recommended_in_world_workers(&self) -> u32 {
        match self.profile {
            GpuProfile::IntelArcB580
            | GpuProfile::IntelArcB570
            | GpuProfile::IntelArcOther => 1,
            _ => {
                if self.cpu_threads >= 16 {
                    2
                } else {
                    1
                }
            }
        }
    }

    pub fn required_runtime_components(&self) -> Vec<&'static str> {
        match self.profile {
            GpuProfile::IntelArcB580
            | GpuProfile::IntelArcB570
            | GpuProfile::IntelArcOther
            | GpuProfile::Unknown => vec!["D3D12", "XeSS", "SDL3"],
            GpuProfile::AmdRadeon => vec!["D3D12", "FSR", "SDL3"],
            GpuProfile::NvidiaRtx => vec!["D3D12", "DLSS", "Streamline", "MFG", "SDL3"],
        }
    }

    pub fn is_intel(&self) -> bool {
        matches!(
            self.profile,
            GpuProfile::IntelArcB580 | GpuProfile::IntelArcB570 | GpuProfile::IntelArcOther
        )
    }

    pub fn is_battlemage(&self) -> bool {
        matches!(
            self.profile,
            GpuProfile::IntelArcB580 | GpuProfile::IntelArcB570
        )
    }

    pub fn supports_xess_mfg(&self) -> bool {
        self.is_intel()
    }

    pub fn available_resolutions(&self) -> Vec<String> {
        let mut list = Vec::new();
        if let Some((w, h)) = self.native_resolution {
            list.push(format!("{w}x{h}"));
        }
        for preset in [
            "1920x1080",
            "2560x1440",
            "1280x720",
            "1920x1200",
            "2560x1080",
            "2560x1600",
            "3440x1440",
            "3840x1080",
            "3840x1600",
            "3840x2160",
        ] {
            if !list.iter().any(|existing| existing == preset) {
                list.push(preset.to_string());
            }
        }
        list
    }

    /// True for systems with < 16 GB RAM (e.g. 8 GB / 12 GB).
    pub fn has_low_ram(&self) -> bool {
        self.ram_mb > 0 && self.ram_mb < 15_500
    }

    /// True for systems with <= 16 GB RAM (GlobalMemoryStatusEx reports 16 GB as ~15,800–16,384 MB).
    /// Enables automatic Anti-Swap memory tuning; 24 GB / 32 GB+ PCs stay untouched.
    pub fn is_16gb_ram_mode(&self) -> bool {
        self.ram_mb > 0 && self.ram_mb <= 18_432
    }

    pub fn ram_tier_label(&self) -> &'static str {
        if self.has_low_ram() {
            "<16 GB (Auto Anti-Swap 2200 MB)"
        } else if self.is_16gb_ram_mode() {
            "16 GB (Auto Anti-Swap 2600 MB)"
        } else {
            "24+ GB (Full)"
        }
    }

    pub fn has_disabled_rebar_on_intel(&self) -> bool {
        self.is_intel() && self.rebar_supported == Some(false)
    }

    pub fn has_old_intel_driver(&self) -> bool {
        if !self.is_intel() {
            return false;
        }
        let Some(ver) = self.driver_version.as_deref() else {
            return false;
        };
        is_old_intel_arc_driver(ver)
    }
}

pub fn is_old_intel_arc_driver(version: &str) -> bool {
    let parts: Vec<u32> = version
        .trim()
        .split('.')
        .filter_map(|p| p.parse::<u32>().ok())
        .collect();
    if parts.len() < 4 {
        return false;
    }
    // Modern Intel Arc Xe2 Battlemage drivers are 32.0.101.6559+ (tested on 32.0.101.9261)
    let major = parts[0];
    let build = parts[3];
    major < 32 || (major == 32 && build < 6559)
}

fn classify_gpu(name: &str, vendor_id: u32, device_id: u32) -> GpuProfile {
    let upper = name.to_ascii_uppercase();
    if vendor_id == 0x8086 || upper.contains("INTEL") {
        if device_id == 0xe20b || upper.contains("B580") {
            return GpuProfile::IntelArcB580;
        }
        if device_id == 0xe20c || upper.contains("B570") {
            return GpuProfile::IntelArcB570;
        }
        return GpuProfile::IntelArcOther;
    }
    if vendor_id == 0x1002 || upper.contains("AMD") || upper.contains("RADEON") {
        return GpuProfile::AmdRadeon;
    }
    if vendor_id == 0x10de || upper.contains("NVIDIA") || upper.contains("GEFORCE") {
        return GpuProfile::NvidiaRtx;
    }
    GpuProfile::Unknown
}

fn detect_rebar_for_adapter(adapter: &IDXGIAdapter1) -> Option<bool> {
    let mut device: Option<ID3D12Device> = None;
    unsafe {
        if D3D12CreateDevice(adapter, D3D_FEATURE_LEVEL_11_0, &mut device).is_err() {
            return None;
        }
    }
    let dev = device?;
    let mut opts16 = D3D12_FEATURE_DATA_D3D12_OPTIONS16::default();
    let ok = unsafe {
        dev.CheckFeatureSupport(
            D3D12_FEATURE_D3D12_OPTIONS16,
            (&mut opts16 as *mut D3D12_FEATURE_DATA_D3D12_OPTIONS16).cast(),
            std::mem::size_of::<D3D12_FEATURE_DATA_D3D12_OPTIONS16>() as u32,
        )
        .is_ok()
    };
    if ok {
        Some(opts16.GPUUploadHeapSupported.as_bool())
    } else {
        None
    }
}

fn detect_best_gpu() -> (String, u32, u32, u64, Option<bool>) {
    let factory: IDXGIFactory1 = match unsafe { CreateDXGIFactory1() } {
        Ok(f) => f,
        Err(_) => return ("Unknown GPU".to_string(), 0, 0, 0, None),
    };

    let mut best: Option<(String, u32, u32, u64, u32, IDXGIAdapter1)> = None;
    let mut index = 0u32;

    while let Ok(adapter) = unsafe { factory.EnumAdapters1(index) } {
        if let Ok(desc) = unsafe { adapter.GetDesc1() } {
            let is_sw = (desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32) != 0;
            if !is_sw {
                let len = desc
                    .Description
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(desc.Description.len());
                let name = OsString::from_wide(&desc.Description[..len])
                    .to_string_lossy()
                    .trim()
                    .to_string();
                let vram_mb = (desc.DedicatedVideoMemory as u64) / (1024 * 1024);
                let score = if desc.VendorId == 0x8086 && matches!(desc.DeviceId, 0xe20b | 0xe20c) {
                    100_000 + vram_mb as u32
                } else {
                    vram_mb as u32
                };
                let replace = match &best {
                    None => true,
                    Some((_, _, _, _, best_score, _)) => score > *best_score,
                };
                if replace {
                    best = Some((name, desc.VendorId, desc.DeviceId, vram_mb, score, adapter));
                }
            }
        }
        index += 1;
    }

    match best {
        Some((name, vid, did, vram, _, adapter)) => {
            let rebar = detect_rebar_for_adapter(&adapter);
            (name, vid, did, vram, rebar)
        }
        None => ("Unknown GPU".to_string(), 0, 0, 0, None),
    }
}

fn read_reg_sz(subkey: &str, value_name: &str) -> Option<String> {
    let subkey_w: Vec<u16> = subkey.encode_utf16().chain(std::iter::once(0)).collect();
    let value_w: Vec<u16> = value_name
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let mut hkey = std::ptr::null_mut();
    unsafe {
        if RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            subkey_w.as_ptr(),
            0,
            KEY_READ,
            &mut hkey,
        ) != ERROR_SUCCESS
        {
            return None;
        }
        let mut buf = [0u16; 256];
        let mut bytes = (buf.len() * 2) as u32;
        let rc = RegGetValueW(
            hkey,
            std::ptr::null(),
            value_w.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            buf.as_mut_ptr().cast(),
            &mut bytes,
        );
        RegCloseKey(hkey);
        if rc == ERROR_SUCCESS {
            let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            let s = OsString::from_wide(&buf[..len])
                .to_string_lossy()
                .trim()
                .to_string();
            if !s.is_empty() {
                return Some(s);
            }
        }
    }
    None
}

fn detect_gpu_driver_version(vendor_id: u32, device_id: u32, gpu_name: &str) -> Option<String> {
    let needle = if vendor_id != 0 && device_id != 0 {
        Some(format!("VEN_{vendor_id:04X}&DEV_{device_id:04X}"))
    } else {
        None
    };

    let mut fallback_by_name = None;
    for idx in 0..16u32 {
        let subkey = format!(
            "SYSTEM\\CurrentControlSet\\Control\\Class\\{{4d36e968-e325-11ce-bfc1-08002be10318}}\\{idx:04}"
        );
        let Some(ver) = read_reg_sz(&subkey, "DriverVersion") else {
            continue;
        };
        if let Some(ref pat) = needle {
            if let Some(mid) = read_reg_sz(&subkey, "MatchingDeviceId") {
                if mid.to_ascii_uppercase().contains(pat) {
                    return Some(ver);
                }
            }
        }
        if fallback_by_name.is_none() {
            if let Some(desc) = read_reg_sz(&subkey, "DriverDesc") {
                if desc.eq_ignore_ascii_case(gpu_name) {
                    fallback_by_name = Some(ver);
                }
            }
        }
    }
    fallback_by_name
}

fn detect_cpu_name() -> String {
    read_reg_sz(
        "HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0",
        "ProcessorNameString",
    )
    .unwrap_or_else(|| "Unknown CPU".to_string())
}

fn detect_ram_mb() -> u64 {
    unsafe {
        let mut status: MEMORYSTATUSEX = std::mem::zeroed();
        status.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        if GlobalMemoryStatusEx(&mut status) != 0 {
            return status.ullTotalPhys / (1024 * 1024);
        }
    }
    0
}

fn detect_primary_resolution() -> Option<(u32, u32)> {
    let (w, h) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
    if w >= 800 && h >= 600 && w <= 7680 && h <= 4320 {
        Some((w as u32, h as u32))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intel_driver_version_threshold_works() {
        assert!(is_old_intel_arc_driver("31.0.101.5590"));
        assert!(is_old_intel_arc_driver("32.0.101.6252"));
        assert!(!is_old_intel_arc_driver("32.0.101.6559"));
        assert!(!is_old_intel_arc_driver("32.0.101.9261"));
        assert!(!is_old_intel_arc_driver("33.0.101.1000"));
    }

    fn make_hw(profile: GpuProfile, vram_mb: u64, ram_mb: u64) -> HardwareInfo {
        HardwareInfo {
            gpu_name: "Test GPU".to_string(),
            vendor_id: 0x8086,
            device_id: 0xe20b,
            vram_mb,
            driver_version: Some("32.0.101.9261".to_string()),
            rebar_supported: Some(true),
            profile,
            cpu_name: "Test CPU".to_string(),
            cpu_threads: 16,
            ram_mb,
            native_resolution: Some((1920, 1080)),
        }
    }

    #[test]
    fn ram_tier_auto_scales_stream_budget_and_preserves_24gb_plus() {
        // 12 GB RAM -> low RAM + 16 GB anti-swap mode, capped at 2200 MB
        let b580_12gb = make_hw(GpuProfile::IntelArcB580, 12_000, 12_100);
        assert!(b580_12gb.has_low_ram());
        assert!(b580_12gb.is_16gb_ram_mode());
        assert_eq!(b580_12gb.recommended_stream_budget_mb(), 2200);

        // 16 GB RAM (~16,128 MB or 16,384 MB reported by Windows) -> anti-swap mode, capped at 2600 MB
        let b580_16gb = make_hw(GpuProfile::IntelArcB580, 12_000, 16_128);
        assert!(!b580_16gb.has_low_ram());
        assert!(b580_16gb.is_16gb_ram_mode());
        assert_eq!(b580_16gb.recommended_stream_budget_mb(), 2600);

        let b570_16gb = make_hw(GpuProfile::IntelArcB570, 10_000, 16_384);
        assert!(b570_16gb.is_16gb_ram_mode());
        assert_eq!(b570_16gb.recommended_stream_budget_mb(), 2600);

        // 24 GB RAM (~24,490 MB) & 32 GB RAM -> full untouched budgets
        let b580_24gb = make_hw(GpuProfile::IntelArcB580, 12_000, 24_490);
        assert!(!b580_24gb.has_low_ram());
        assert!(!b580_24gb.is_16gb_ram_mode());
        assert_eq!(b580_24gb.recommended_stream_budget_mb(), 4600);

        let b570_32gb = make_hw(GpuProfile::IntelArcB570, 10_000, 32_768);
        assert!(!b570_32gb.is_16gb_ram_mode());
        assert_eq!(b570_32gb.recommended_stream_budget_mb(), 3800);
    }
}
