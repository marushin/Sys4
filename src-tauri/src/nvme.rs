//! NVMe drive temperature.
//!
//! Uses `IOCTL_STORAGE_QUERY_PROPERTY` on a volume handle opened with no access rights, so it
//! works without administrator privileges. The temperature comes from the NVMe SMART / Health
//! log; drives that are not NVMe (SATA, USB, ...) reject that query and report nothing.

use std::fs::{File, OpenOptions};
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::AsRawHandle;

use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Ioctl::{
    NVMeDataTypeLogPage, ProtocolTypeNvme, StorageDeviceProtocolSpecificProperty,
    StorageDeviceTemperatureProperty, IOCTL_STORAGE_QUERY_PROPERTY,
};
use windows::Win32::System::IO::DeviceIoControl;

/// FILE_SHARE_READ | FILE_SHARE_WRITE
const SHARE_READ_WRITE: u32 = 0x3;
/// NVMe log page identifier of "SMART / Health Information".
const HEALTH_LOG_PAGE: u32 = 0x02;
const HEALTH_LOG_SIZE: usize = 512;
/// PropertyId + QueryType, and equally Version + Size in the answer.
const HEADER_SIZE: usize = 8;
/// sizeof(STORAGE_PROTOCOL_SPECIFIC_DATA)
const PROTOCOL_DATA_SIZE: usize = 40;
const KELVIN_OFFSET: i32 = 273;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NvmeTemperature {
    pub celsius: i32,
    /// Warning / critical limits declared by the drive itself, when it has any.
    pub warning_c: Option<i32>,
    pub critical_c: Option<i32>,
}

/// Temperature of the NVMe drive behind a mount point such as `C:\`.
pub fn read_temperature(mount: &str) -> Option<NvmeTemperature> {
    let volume = OpenOptions::new()
        .access_mode(0)
        .share_mode(SHARE_READ_WRITE)
        .open(volume_path(mount)?)
        .ok()?;

    let celsius = parse_health_log(&query(
        &volume,
        &health_log_request(),
        HEADER_SIZE + PROTOCOL_DATA_SIZE + HEALTH_LOG_SIZE,
    )?)?;
    let (warning_c, critical_c) = query(&volume, &temperature_request(), 512)
        .map(|answer| parse_limits(&answer))
        .unwrap_or_default();

    Some(NvmeTemperature {
        celsius,
        warning_c,
        critical_c,
    })
}

/// `C:\` -> `\\.\C:`. Volumes mounted without a drive letter are not supported.
fn volume_path(mount: &str) -> Option<String> {
    let mut chars = mount.chars();
    let letter = chars.next().filter(char::is_ascii_alphabetic)?;
    matches!(chars.as_str(), ":" | ":\\").then(|| format!(r"\\.\{letter}:"))
}

fn query(volume: &File, request: &[u8], answer_size: usize) -> Option<Vec<u8>> {
    let mut answer = vec![0u8; answer_size];
    let mut returned = 0u32;
    unsafe {
        DeviceIoControl(
            HANDLE(volume.as_raw_handle()),
            IOCTL_STORAGE_QUERY_PROPERTY,
            Some(request.as_ptr().cast()),
            request.len() as u32,
            Some(answer.as_mut_ptr().cast()),
            answer.len() as u32,
            Some(&mut returned),
            None,
        )
    }
    .ok()?;
    answer.truncate(returned as usize);
    Some(answer)
}

/// STORAGE_PROPERTY_QUERY carrying a STORAGE_PROTOCOL_SPECIFIC_DATA. Some drivers expect the
/// request to be as large as the answer, so room for the log page is included.
fn health_log_request() -> Vec<u8> {
    let fields = [
        StorageDeviceProtocolSpecificProperty.0 as u32,
        0, // PropertyStandardQuery
        ProtocolTypeNvme.0 as u32,
        NVMeDataTypeLogPage.0 as u32,
        HEALTH_LOG_PAGE,
        0, // request sub value (log page offset)
        PROTOCOL_DATA_SIZE as u32,
        HEALTH_LOG_SIZE as u32,
    ];
    let mut request: Vec<u8> = fields.iter().flat_map(|v| v.to_le_bytes()).collect();
    request.resize(HEADER_SIZE + PROTOCOL_DATA_SIZE + HEALTH_LOG_SIZE, 0);
    request
}

fn temperature_request() -> Vec<u8> {
    // PropertyId, QueryType (standard), AdditionalParameters + padding
    [StorageDeviceTemperatureProperty.0 as u32, 0, 0]
        .iter()
        .flat_map(|v| v.to_le_bytes())
        .collect()
}

fn u16_at(bytes: &[u8], offset: usize) -> Option<u16> {
    let pair = bytes.get(offset..offset.checked_add(2)?)?;
    Some(u16::from_le_bytes([pair[0], pair[1]]))
}

fn u32_at(bytes: &[u8], offset: usize) -> Option<u32> {
    let quad = bytes.get(offset..offset.checked_add(4)?)?;
    Some(u32::from_le_bytes([quad[0], quad[1], quad[2], quad[3]]))
}

/// STORAGE_PROTOCOL_DATA_DESCRIPTOR -> composite temperature in °C.
fn parse_health_log(answer: &[u8]) -> Option<i32> {
    // ProtocolDataOffset is relative to the protocol data that follows the header.
    let log = HEADER_SIZE.checked_add(u32_at(answer, HEADER_SIZE + 16)? as usize)?;
    // Byte 0 is the critical warning bitmap, bytes 1-2 the composite temperature in Kelvin.
    let kelvin = u16_at(answer, log.checked_add(1)?)?;
    // 0 means "not reported".
    (kelvin != 0).then(|| i32::from(kelvin) - KELVIN_OFFSET)
}

/// STORAGE_TEMPERATURE_DATA_DESCRIPTOR -> (warning, critical) limits in °C.
fn parse_limits(answer: &[u8]) -> (Option<i32>, Option<i32>) {
    // Unspecified limits are reported as 0 or 0x8000 (negative).
    let limit = |offset| {
        u16_at(answer, offset)
            .map(|v| i32::from(v as i16))
            .filter(|&v| v > 0)
    };
    (limit(10), limit(8))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn health_answer(kelvin: u16) -> Vec<u8> {
        let mut a = vec![0u8; HEADER_SIZE + PROTOCOL_DATA_SIZE + HEALTH_LOG_SIZE];
        a[HEADER_SIZE + 16..HEADER_SIZE + 20].copy_from_slice(&40u32.to_le_bytes());
        a[49..51].copy_from_slice(&kelvin.to_le_bytes());
        a
    }

    #[test]
    fn volume_paths() {
        assert_eq!(volume_path("C:\\").as_deref(), Some(r"\\.\C:"));
        assert_eq!(volume_path("f:").as_deref(), Some(r"\\.\f:"));
        assert_eq!(volume_path("C:\\mnt\\data\\"), None);
        assert_eq!(volume_path("\\\\server\\share"), None);
        assert_eq!(volume_path(""), None);
    }

    #[test]
    fn health_log_temperature() {
        assert_eq!(parse_health_log(&health_answer(307)), Some(34));
        assert_eq!(parse_health_log(&health_answer(268)), Some(-5));
        assert_eq!(parse_health_log(&health_answer(0)), None);
    }

    #[test]
    fn malformed_health_log_is_ignored() {
        assert_eq!(parse_health_log(&[]), None);
        assert_eq!(parse_health_log(&health_answer(307)[..50]), None);
        let mut bad_offset = health_answer(307);
        bad_offset[24..28].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(parse_health_log(&bad_offset), None);
    }

    #[test]
    fn limits_skip_unspecified_values() {
        let answer = |critical: i16, warning: i16| {
            let mut a = vec![0u8; 40];
            a[8..10].copy_from_slice(&critical.to_le_bytes());
            a[10..12].copy_from_slice(&warning.to_le_bytes());
            a
        };
        assert_eq!(parse_limits(&answer(85, 70)), (Some(70), Some(85)));
        assert_eq!(parse_limits(&answer(i16::MIN, 0)), (None, None));
        assert_eq!(parse_limits(&[]), (None, None));
    }

    /// Hardware diagnostic: `cargo test -- --ignored --nocapture nvme_live_sample`
    #[test]
    #[ignore]
    fn nvme_live_sample() {
        for letter in 'A'..='Z' {
            let started = std::time::Instant::now();
            if let Some(t) = read_temperature(&format!("{letter}:\\")) {
                println!("{letter}: {t:?} ({:?})", started.elapsed());
            }
        }
    }
}
