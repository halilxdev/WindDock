//! Figures of the computer for the widget System: processor, memory, graphics card, space on a
//! drive, network. Read from documented Win32 calls (no admin rights, nothing leaves the
//! computer) by one thread, which runs while a widget asks and stops a little after the last
//! one stopped (a hidden dock, a screen without the widget).

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

use serde::Serialize;
use windows::Win32::Foundation::FILETIME;
use windows::Win32::NetworkManagement::IpHelper::{FreeMibTable, GetIfTable2, MIB_IF_TABLE2};
use windows::Win32::NetworkManagement::Ndis::IfOperStatusUp;
use windows::Win32::Storage::FileSystem::{
    GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDriveStringsW,
};
use windows::Win32::System::Performance::{
    PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE, PDH_HCOUNTER, PDH_HQUERY, PDH_MORE_DATA,
    PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterArrayW,
    PdhOpenQueryW,
};
use windows::Win32::System::SystemInformation::{
    GetSystemWindowsDirectoryW, GlobalMemoryStatusEx, MEMORYSTATUSEX,
};
use windows::Win32::System::Threading::GetSystemTimes;
use windows::core::{PCWSTR, w};

use crate::config::{SystemMeter, drive_name};

const BYTES_PER_GB: f64 = 1024.0 * 1024.0 * 1024.0;
/// Interval between two readings; the first two are closer, the processor needing two.
const EVERY: Duration = Duration::from_secs(2);
const FIRST: Duration = Duration::from_millis(400);
/// The thread stops when no widget asked for this long.
const IDLE_STOP: Duration = Duration::from_secs(10);
/// Drive space barely moves: read again every half minute.
const DISKS_EVERY: Duration = Duration::from_secs(30);
/// `GetDriveTypeW`: a hard drive or an SSD (a network or removable one could block the reading).
const DRIVE_FIXED: u32 = 3;
/// PDH statuses of a value that can be used (`PDH_CSTATUS_VALID_DATA`, `PDH_CSTATUS_NEW_DATA`).
const PDH_VALUE_OK: u32 = 1;
/// Bits of `MIB_IF_ROW2.InterfaceAndOperStatusFlags`.
const HARDWARE_INTERFACE: u8 = 1;
const FILTER_INTERFACE: u8 = 2;

/// Mirrored by `SystemStats` in `src/types.ts`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SystemStats {
    /// Share of processor time busy, 0 to 100; None until a second reading.
    pub processor: Option<f64>,
    /// Share of physical memory in use, 0 to 100.
    pub memory: u32,
    pub memory_used_gb: f64,
    pub memory_total_gb: f64,
    /// The busiest engine of the graphics cards, 0 to 100, as the Task Manager counts it.
    pub gpu: Option<f64>,
    pub disk: Option<DiskSpace>,
    pub network: Option<NetworkRate>,
    /// What was asked but cannot be read on this computer (no counters, no such drive...).
    pub unavailable: Vec<SystemMeter>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DiskSpace {
    /// `C:`
    pub drive: String,
    /// Share used, 0 to 100.
    pub used: f64,
    pub used_gb: f64,
    pub total_gb: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct NetworkRate {
    /// Bytes per second, in and out.
    pub down: f64,
    pub up: f64,
    /// What comes in against the speed of the link, 0 to 100.
    pub share: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Memory {
    load: u32,
    used_gb: f64,
    total_gb: f64,
}

/// The last readings of the thread.
#[derive(Debug, Default)]
struct Snapshot {
    processor: Option<f64>,
    memory: Option<Memory>,
    gpu: Option<f64>,
    gpu_missing: bool,
    disks: HashMap<String, Option<DiskSpace>>,
    network: Option<NetworkRate>,
}

#[derive(Default)]
struct Shared {
    /// What the widgets asked for lately, and when.
    asked: HashMap<SystemMeter, Instant>,
    drives: HashMap<String, Instant>,
    latest: Snapshot,
    running: bool,
}

static SHARED: LazyLock<Mutex<Shared>> = LazyLock::new(Mutex::default);

/// The figures `meters` of the widget asking, `disk` being its drive (`None`: that of Windows).
/// None until the first reading.
#[tauri::command]
pub async fn system_stats(meters: Vec<SystemMeter>, disk: Option<String>) -> Option<SystemStats> {
    let drive = disk.as_deref().and_then(drive_name).or_else(system_drive);
    let mut shared = SHARED.lock().ok()?;
    let now = Instant::now();
    for meter in &meters {
        shared.asked.insert(*meter, now);
    }
    if meters.contains(&SystemMeter::Disk)
        && let Some(drive) = &drive
    {
        shared.drives.insert(drive.clone(), now);
    }
    if !shared.running {
        shared.running = true;
        std::thread::spawn(sample);
    }
    let latest = &shared.latest;
    let memory = latest.memory?;
    let disk = drive.as_ref().and_then(|drive| latest.disks.get(drive));
    let mut unavailable = Vec::new();
    if latest.gpu_missing {
        unavailable.push(SystemMeter::Gpu);
    }
    if matches!(disk, Some(None)) || drive.is_none() {
        unavailable.push(SystemMeter::Disk);
    }
    Some(SystemStats {
        processor: latest.processor,
        memory: memory.load,
        memory_used_gb: memory.used_gb,
        memory_total_gb: memory.total_gb,
        gpu: latest.gpu,
        disk: disk.cloned().flatten(),
        network: latest.network,
        unavailable,
    })
}

/// The fixed drives of the computer (`C:`, `D:`...), for the settings.
#[tauri::command]
pub fn system_drives() -> Vec<String> {
    let mut buffer = [0u16; 512];
    // SAFETY: the buffer is writable and its length is passed with it.
    let length = unsafe { GetLogicalDriveStringsW(Some(&mut buffer)) } as usize;
    if length == 0 || length > buffer.len() {
        return Vec::new();
    }
    buffer[..length]
        .split(|unit| *unit == 0)
        .filter(|root| !root.is_empty())
        .filter(|root| {
            let root: Vec<u16> = root.iter().copied().chain(Some(0)).collect();
            // SAFETY: `root` is a NUL-terminated wide string that lives across the call.
            let kind = unsafe { GetDriveTypeW(PCWSTR(root.as_ptr())) };
            kind == DRIVE_FIXED
        })
        .filter_map(|root| drive_name(&String::from_utf16_lossy(root)))
        .collect()
}

/// The drive of Windows (`C:`).
fn system_drive() -> Option<String> {
    let mut buffer = [0u16; 260];
    // SAFETY: the buffer is writable and its length is passed with it.
    let length = unsafe { GetSystemWindowsDirectoryW(Some(&mut buffer)) } as usize;
    let path = String::from_utf16_lossy(buffer.get(..length)?);
    drive_name(path.get(..2)?)
}

/// Sets `running` back when the thread ends, even by a panic: the next request starts another.
struct Running;

impl Drop for Running {
    fn drop(&mut self) {
        if let Ok(mut shared) = SHARED.lock() {
            shared.running = false;
            // The next thread starts afresh: no figure from minutes ago.
            shared.latest = Snapshot::default();
        }
    }
}

/// The thread: reads what was asked lately, until nothing is.
fn sample() {
    let _running = Running;
    let mut times_before: Option<Times> = None;
    let mut gpu: Option<GpuQuery> = None;
    let mut gpu_missing = false;
    let mut traffic_before: Option<Traffic> = None;
    let mut disks: HashMap<String, Option<DiskSpace>> = HashMap::new();
    let mut disks_read: Option<Instant> = None;
    let mut first = true;
    loop {
        let (meters, drives) = {
            let Ok(mut shared) = SHARED.lock() else {
                return;
            };
            let now = Instant::now();
            shared
                .asked
                .retain(|_, at| now.duration_since(*at) < IDLE_STOP);
            shared
                .drives
                .retain(|_, at| now.duration_since(*at) < IDLE_STOP);
            if shared.asked.is_empty() {
                return;
            }
            let meters: Vec<SystemMeter> = shared.asked.keys().copied().collect();
            let drives: Vec<String> = shared.drives.keys().cloned().collect();
            (meters, drives)
        };

        let now = times();
        let processor = times_before
            .zip(now)
            .and_then(|(before, now)| busy(before, now));
        times_before = now;

        let gpu_value = if meters.contains(&SystemMeter::Gpu) {
            if gpu.is_none() && !gpu_missing {
                gpu = GpuQuery::open();
                gpu_missing = gpu.is_none();
            }
            gpu.as_ref().and_then(GpuQuery::read)
        } else {
            // Closed when not wanted: the heaviest of the readings.
            gpu = None;
            None
        };

        let network = if meters.contains(&SystemMeter::Network) {
            let now = traffic();
            let rate = traffic_before
                .zip(now)
                .and_then(|(before, now)| rate(before, now));
            traffic_before = now;
            rate
        } else {
            traffic_before = None;
            None
        };

        let stale = disks_read.is_none_or(|at| at.elapsed() >= DISKS_EVERY);
        if stale || drives.iter().any(|drive| !disks.contains_key(drive)) {
            disks = drives
                .iter()
                .map(|drive| (drive.clone(), disk_space(drive)))
                .collect();
            disks_read = Some(Instant::now());
        }

        let snapshot = Snapshot {
            processor,
            memory: memory(),
            gpu: gpu_value,
            gpu_missing,
            disks: disks.clone(),
            network,
        };
        if let Ok(mut shared) = SHARED.lock() {
            shared.latest = snapshot;
        }
        std::thread::sleep(if first { FIRST } else { EVERY });
        first = false;
    }
}

/// Processor time since start-up, all cores together, in 100 ns ticks.
#[derive(Debug, Clone, Copy)]
struct Times {
    idle: u64,
    total: u64,
}

fn ticks(time: FILETIME) -> u64 {
    (u64::from(time.dwHighDateTime) << 32) | u64::from(time.dwLowDateTime)
}

fn times() -> Option<Times> {
    let mut idle = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut user = FILETIME::default();
    // SAFETY: the three pointers are writable FILETIMEs.
    unsafe { GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)) }.ok()?;
    // The kernel time includes the idle time.
    Some(Times {
        idle: ticks(idle),
        total: ticks(kernel) + ticks(user),
    })
}

/// Percentage of the processor time between two readings that was not idle.
fn busy(before: Times, now: Times) -> Option<f64> {
    let total = now
        .total
        .checked_sub(before.total)
        .filter(|&total| total > 0)?;
    let idle = now.idle.saturating_sub(before.idle).min(total);
    Some(100.0 * (total - idle) as f64 / total as f64)
}

fn memory() -> Option<Memory> {
    let mut status = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    // SAFETY: `status` is a writable MEMORYSTATUSEX whose length is set, as the call requires.
    unsafe { GlobalMemoryStatusEx(&mut status) }.ok()?;
    let used = status.ullTotalPhys.saturating_sub(status.ullAvailPhys);
    Some(Memory {
        load: status.dwMemoryLoad.min(100),
        used_gb: used as f64 / BYTES_PER_GB,
        total_gb: status.ullTotalPhys as f64 / BYTES_PER_GB,
    })
}

/// Space used on `drive` (`C:`), only for a fixed drive.
fn disk_space(drive: &str) -> Option<DiskSpace> {
    let root: Vec<u16> = format!("{drive}\\").encode_utf16().chain(Some(0)).collect();
    // SAFETY: `root` is a NUL-terminated wide string that lives across the call.
    if unsafe { GetDriveTypeW(PCWSTR(root.as_ptr())) } != DRIVE_FIXED {
        return None;
    }
    let (mut total, mut free) = (0u64, 0u64);
    // SAFETY: as above for `root`; the two counts are writable u64.
    unsafe {
        GetDiskFreeSpaceExW(
            PCWSTR(root.as_ptr()),
            None,
            Some(&mut total),
            Some(&mut free),
        )
    }
    .ok()?;
    let used = total.checked_sub(free).filter(|_| total > 0)?;
    Some(DiskSpace {
        drive: drive.to_string(),
        used: 100.0 * used as f64 / total as f64,
        used_gb: used as f64 / BYTES_PER_GB,
        total_gb: total as f64 / BYTES_PER_GB,
    })
}

/// The graphics engines' use, from the counters the Task Manager reads (PDH).
struct GpuQuery {
    query: PDH_HQUERY,
    counter: PDH_HCOUNTER,
}

impl GpuQuery {
    /// None where the counters are missing (a virtual machine, a remote session, no driver).
    fn open() -> Option<Self> {
        let mut query = PDH_HQUERY::default();
        // SAFETY: `query` is a writable handle; no data source (null) means the live figures.
        if unsafe { PdhOpenQueryW(PCWSTR::null(), 0, &mut query) } != 0 {
            return None;
        }
        let mut counter = PDH_HCOUNTER::default();
        // The English name: Windows translates the names of its counters (`PdhAddCounterW`
        // would need the French one on a French Windows).
        // SAFETY: the query was just opened; the path is a static NUL-terminated wide string.
        let added = unsafe {
            PdhAddEnglishCounterW(
                query,
                w!("\\GPU Engine(*)\\Utilization Percentage"),
                0,
                &mut counter,
            )
        };
        if added != 0 {
            // SAFETY: the query was opened above and is not used again.
            unsafe { PdhCloseQuery(query) };
            return None;
        }
        // A rate: the first collection gives nothing, the next ones a figure.
        // SAFETY: the query is open.
        unsafe { PdhCollectQueryData(query) };
        Some(Self { query, counter })
    }

    fn read(&self) -> Option<f64> {
        // SAFETY: the query is open until `drop`.
        if unsafe { PdhCollectQueryData(self.query) } != 0 {
            return None;
        }
        // The names are written after the items in the same buffer: its size is asked first,
        // and asked again if processes started meanwhile.
        for _ in 0..3 {
            let (mut size, mut count) = (0u32, 0u32);
            // SAFETY: the counter belongs to the open query; no buffer: only the size is asked.
            let asked = unsafe {
                PdhGetFormattedCounterArrayW(
                    self.counter,
                    PDH_FMT_DOUBLE,
                    &mut size,
                    &mut count,
                    None,
                )
            };
            if asked != PDH_MORE_DATA {
                return None;
            }
            let item = size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>();
            let mut items =
                vec![PDH_FMT_COUNTERVALUE_ITEM_W::default(); (size as usize).div_ceil(item)];
            let mut size = (items.len() * item) as u32;
            // SAFETY: `items` is a writable, aligned buffer of `size` bytes.
            let status = unsafe {
                PdhGetFormattedCounterArrayW(
                    self.counter,
                    PDH_FMT_DOUBLE,
                    &mut size,
                    &mut count,
                    Some(items.as_mut_ptr()),
                )
            };
            if status == PDH_MORE_DATA {
                continue;
            }
            if status != 0 {
                return None;
            }
            let engines: Vec<(String, f64)> = items
                .iter()
                .take(count as usize)
                .filter(|item| item.FmtValue.CStatus <= PDH_VALUE_OK)
                .filter_map(|item| {
                    // SAFETY: the name points into `items`, written by the call above, and the
                    // value was asked as a double.
                    let name = unsafe { item.szName.to_string() }.ok()?;
                    let value = unsafe { item.FmtValue.Anonymous.doubleValue };
                    Some((name, value))
                })
                .collect();
            return busiest_engine(&engines);
        }
        None
    }
}

impl Drop for GpuQuery {
    fn drop(&mut self) {
        // SAFETY: the query was opened in `open` and is closed once, here.
        unsafe { PdhCloseQuery(self.query) };
    }
}

/// The figure of the Task Manager: each engine's use summed over the processes (the instances
/// are `pid_<n>_luid_<adapter>_phys_<n>_eng_<n>_engtype_<kind>`), then the busiest engine.
fn busiest_engine(instances: &[(String, f64)]) -> Option<f64> {
    let mut engines: HashMap<&str, f64> = HashMap::new();
    for (name, value) in instances {
        let engine = name.find("luid_").map_or(name.as_str(), |at| &name[at..]);
        *engines.entry(engine).or_default() += value;
    }
    engines
        .into_values()
        .reduce(f64::max)
        .map(|busiest| busiest.clamp(0.0, 100.0))
}

/// What went through the network adapters since start-up.
#[derive(Debug, Clone, Copy)]
struct Traffic {
    down: u64,
    up: u64,
    /// Bits per second of the fastest link up.
    link: u64,
    at: Instant,
}

/// The adapters that are up, real ones only (not the filters Windows stacks on them, which
/// would count the same bytes twice).
fn traffic() -> Option<Traffic> {
    let mut table: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
    // SAFETY: Windows allocates the table and writes its address; it is freed below.
    if unsafe { GetIfTable2(&mut table) }.0 != 0 || table.is_null() {
        return None;
    }
    // SAFETY: the table holds `NumEntries` rows, laid out one after the other from `Table`.
    let rows = unsafe {
        std::slice::from_raw_parts((*table).Table.as_ptr(), (*table).NumEntries as usize)
    };
    let mut traffic = Traffic {
        down: 0,
        up: 0,
        link: 0,
        at: Instant::now(),
    };
    for row in rows {
        let flags = row.InterfaceAndOperStatusFlags._bitfield;
        let real = flags & HARDWARE_INTERFACE != 0 && flags & FILTER_INTERFACE == 0;
        if real && row.OperStatus == IfOperStatusUp {
            traffic.down = traffic.down.saturating_add(row.InOctets);
            traffic.up = traffic.up.saturating_add(row.OutOctets);
            traffic.link = traffic.link.max(row.ReceiveLinkSpeed);
        }
    }
    // SAFETY: the table came from GetIfTable2 and is not used after this.
    unsafe { FreeMibTable(table as *const _) };
    Some(traffic)
}

/// Bytes per second between two readings; None if an adapter was reset meanwhile.
fn rate(before: Traffic, now: Traffic) -> Option<NetworkRate> {
    let seconds = now.at.duration_since(before.at).as_secs_f64();
    if seconds <= 0.0 {
        return None;
    }
    let down = now.down.checked_sub(before.down)? as f64 / seconds;
    let up = now.up.checked_sub(before.up)? as f64 / seconds;
    let share = if now.link > 0 {
        (800.0 * down / now.link as f64).min(100.0)
    } else {
        0.0
    };
    Some(NetworkRate { down, up, share })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_processor_is_busy_for_what_was_not_idle() {
        let before = Times {
            idle: 1000,
            total: 4000,
        };
        let now = Times {
            idle: 1750,
            total: 5000,
        };
        assert_eq!(busy(before, now), Some(25.0));
        assert_eq!(busy(before, before), None);
        // A clock that went back gives nothing rather than nonsense.
        assert_eq!(busy(now, before), None);
    }

    #[test]
    fn the_gpu_is_its_busiest_engine() {
        let engine = |pid: u32, eng: u32, kind: &str, value: f64| {
            (
                format!("pid_{pid}_luid_0x00000000_0x0000D1F2_phys_0_eng_{eng}_engtype_{kind}"),
                value,
            )
        };
        let instances = [
            engine(10, 0, "3D", 20.0),
            engine(11, 0, "3D", 35.0),
            engine(10, 4, "VideoDecode", 40.0),
        ];
        // The 3D engine: 20 + 35 for two processes.
        assert_eq!(busiest_engine(&instances), Some(55.0));
        assert_eq!(busiest_engine(&[]), None);
        assert_eq!(busiest_engine(&[engine(1, 0, "3D", 140.0)]), Some(100.0));
    }

    #[test]
    fn the_network_rate_is_per_second() {
        let at = Instant::now();
        let before = Traffic {
            down: 1_000,
            up: 500,
            link: 100_000_000,
            at,
        };
        let now = Traffic {
            down: 2_001_000,
            up: 100_500,
            link: 100_000_000,
            at: at + Duration::from_secs(2),
        };
        let rate = rate(before, now).expect("a rate");
        assert_eq!((rate.down, rate.up), (1_000_000.0, 50_000.0));
        // 8 Mbit/s of 100.
        assert!((rate.share - 8.0).abs() < 1e-9);
        // An adapter reset: no rate rather than a huge one.
        assert_eq!(super::rate(now, before), None);
    }

    #[test]
    #[ignore = "reads this computer"]
    fn windows_gives_the_figures() {
        let first = memory().expect("memory status");
        assert!(first.load <= 100 && first.total_gb > 0.5);
        let drive = system_drive().expect("the drive of Windows");
        let space = disk_space(&drive).expect("its space");
        assert!(space.used > 0.0 && space.used <= 100.0);
        assert!(system_drives().contains(&drive));
        assert!(traffic().is_some());
        if let Some(gpu) = GpuQuery::open() {
            std::thread::sleep(Duration::from_millis(300));
            let figure = gpu.read();
            assert!(figure.is_none_or(|figure| (0.0..=100.0).contains(&figure)));
        }
    }
}
