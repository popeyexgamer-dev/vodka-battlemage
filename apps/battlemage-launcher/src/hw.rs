use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;

use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE, IDXGIFactory1,
};
use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::System::Registry::{
    HKEY_LOCAL_MACHINE, KEY_READ, RRF_RT_REG_SZ, RegCloseKey, RegGetValueW, RegOpenKeyExW,
};
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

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
    pub profile: GpuProfile,
    pub cpu_name: String,
    pub cpu_threads: usize,
    pub ram_mb: u64,
}

impl HardwareInfo {
    pub fn detect() -> Self {
        let (gpu_name, vendor_id, device_id, vram_mb) = detect_best_gpu();
        let profile = classify_gpu(&gpu_name, vendor_id, device_id);
        let cpu_name = detect_cpu_name();
        let cpu_threads = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(8);
        let ram_mb = detect_ram_mb();

        Self {
            gpu_name,
            vendor_id,
            device_id,
            vram_mb,
            profile,
            cpu_name,
            cpu_threads,
            ram_mb,
        }
    }

    pub fn recommended_stream_budget_mb(&self) -> u32 {
        match self.profile {
            GpuProfile::IntelArcB580 => 4200,
            GpuProfile::IntelArcB570 => 3600,
            GpuProfile::IntelArcOther => {
                if self.vram_mb >= 11500 {
                    4200
                } else if self.vram_mb >= 9500 {
                    3600
                } else {
                    2800
                }
            }
            GpuProfile::AmdRadeon | GpuProfile::NvidiaRtx | GpuProfile::Unknown => {
                if self.vram_mb >= 11500 {
                    4200
                } else if self.vram_mb >= 9500 {
                    3600
                } else {
                    2800
                }
            }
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

fn detect_best_gpu() -> (String, u32, u32, u64) {
    let factory: IDXGIFactory1 = match unsafe { CreateDXGIFactory1() } {
        Ok(f) => f,
        Err(_) => return ("Unknown GPU".to_string(), 0, 0, 0),
    };

    let mut best: Option<(String, u32, u32, u64, u32)> = None;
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
                    Some((_, _, _, _, best_score)) => score > *best_score,
                };
                if replace {
                    best = Some((name, desc.VendorId, desc.DeviceId, vram_mb, score));
                }
            }
        }
        index += 1;
    }

    match best {
        Some((name, vid, did, vram, _)) => (name, vid, did, vram),
        None => ("Unknown GPU".to_string(), 0, 0, 0),
    }
}

fn detect_cpu_name() -> String {
    let subkey: Vec<u16> = "HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0\0"
        .encode_utf16()
        .collect();
    let value: Vec<u16> = "ProcessorNameString\0".encode_utf16().collect();
    let mut hkey = std::ptr::null_mut();
    unsafe {
        if RegOpenKeyExW(HKEY_LOCAL_MACHINE, subkey.as_ptr(), 0, KEY_READ, &mut hkey) != ERROR_SUCCESS
        {
            return "Unknown CPU".to_string();
        }
        let mut buf = [0u16; 256];
        let mut bytes = (buf.len() * 2) as u32;
        let rc = RegGetValueW(
            hkey,
            std::ptr::null(),
            value.as_ptr(),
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
                return s;
            }
        }
    }
    "Unknown CPU".to_string()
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
