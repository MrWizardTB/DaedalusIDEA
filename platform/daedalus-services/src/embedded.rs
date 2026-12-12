//! Embedded & IoT tools: serial ports (std only: the port is configured
//! with `stty` and then read and written as a file), firmware memory maps
//! (GNU ld `.map`, `size -A`, `objdump -h`) and flashing profiles for
//! Arduino, ESP32, STM32 and the Raspberry Pi Pico.
//!
//! Nothing here touches hardware on its own: the app opens a port or runs a
//! flasher only after the user clicks Connect or Flash.

use std::path::{Path, PathBuf};

// ---- serial ----------------------------------------------------------------

/// Baud rates offered in the Serial Monitor.
pub const BAUDS: &[u32] = &[
    300, 1200, 2400, 4800, 9600, 19200, 38400, 57600, 74880, 115200, 230400, 460800, 921600,
];

/// Whether serial ports work on this OS (Linux and macOS: yes; Windows:
/// the ports are listed, but reading them needs a native API).
pub const SERIAL_SUPPORTED: bool = cfg!(unix);

/// Serial ports present now: USB adapters and on-board UARTs.
pub fn list_ports() -> Vec<String> {
    #[cfg(windows)]
    {
        windows_ports()
    }
    #[cfg(not(windows))]
    {
        let mut names: Vec<String> = std::fs::read_dir("/dev")
            .map(|rd| {
                rd.flatten()
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        names.retain(|n| is_serial_name(n));
        names.sort_by(|a, b| port_rank(a).cmp(&port_rank(b)).then(a.cmp(b)));
        names.into_iter().map(|n| format!("/dev/{n}")).collect()
    }
}

/// Device names that are serial ports (USB first, then built-in UARTs).
pub fn is_serial_name(n: &str) -> bool {
    let usb = [
        "ttyUSB",
        "ttyACM",
        "cu.usbserial",
        "cu.usbmodem",
        "cu.SLAB",
        "cu.wchusbserial",
    ];
    if usb.iter().any(|p| n.starts_with(p)) {
        return true;
    }
    // Raspberry Pi / SoC UARTs, and the first four legacy ports.
    n.starts_with("ttyAMA")
        || n.starts_with("ttyTHS")
        || n == "serial0"
        || matches!(n, "ttyS0" | "ttyS1" | "ttyS2" | "ttyS3")
}

fn port_rank(n: &str) -> u8 {
    if n.starts_with("ttyACM") || n.starts_with("cu.usbmodem") {
        0
    } else if n.starts_with("ttyUSB") || n.starts_with("cu.") {
        1
    } else {
        2
    }
}

#[cfg(windows)]
fn windows_ports() -> Vec<String> {
    // `mode` prints "Status for device COM3:" for each port.
    let out = crate::lsp::tool_command("mode").output();
    let text = out
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default();
    parse_mode_output(&text)
}

/// `COM3`, `COM4` from the output of Windows `mode`.
pub fn parse_mode_output(text: &str) -> Vec<String> {
    let mut out: Vec<String> = text
        .lines()
        .filter_map(|l| {
            let i = l.find("COM")?;
            let name: String = l[i..]
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric())
                .collect();
            (name.len() > 3).then_some(name)
        })
        .collect();
    out.dedup();
    out
}

/// The `stty` call that sets `port` to raw 8N1 at `baud`, ignoring modem
/// lines (`clocal`, so open never waits for carrier) and making reads
/// return after 100 ms without data (`min 0 time 1`).
pub fn stty_args(port: &str, baud: u32) -> Vec<String> {
    let flag = if cfg!(target_os = "macos") {
        "-f"
    } else {
        "-F"
    };
    [
        flag,
        port,
        &baud.to_string(),
        "raw",
        "-echo",
        "clocal",
        "cs8",
        "-cstopb",
        "-parenb",
        "-crtscts",
        "min",
        "0",
        "time",
        "1",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect()
}

/// Configure and open a port for reading and writing.
pub fn open_port(port: &str, baud: u32) -> Result<std::fs::File, String> {
    if !SERIAL_SUPPORTED {
        return Err("Serial ports are not supported on Windows yet (no native serial API is linked); use a terminal program".into());
    }
    if !port.starts_with("/dev/") || port.contains("..") {
        return Err(format!("{port} is not a serial device"));
    }
    let out = crate::lsp::tool_command("stty")
        .args(stty_args(port, baud))
        .output()
        .map_err(|e| format!("stty: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_owned();
        return Err(if err.contains("Permission denied") {
            format!("{err}. On Linux add yourself to the dialout (or uucp) group and log in again")
        } else {
            format!("stty: {err}")
        });
    }
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(port)
        .map_err(|e| format!("{port}: {e}"))
}

/// Line ending appended to a sent line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LineEnding {
    None,
    #[default]
    Lf,
    Cr,
    CrLf,
}

impl LineEnding {
    pub const ALL: [Self; 4] = [Self::None, Self::Lf, Self::Cr, Self::CrLf];
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "No line ending",
            Self::Lf => "LF",
            Self::Cr => "CR",
            Self::CrLf => "CR+LF",
        }
    }
    pub fn bytes(self) -> &'static [u8] {
        match self {
            Self::None => b"",
            Self::Lf => b"\n",
            Self::Cr => b"\r",
            Self::CrLf => b"\r\n",
        }
    }
}

/// Bytes as `48 65 6C 6C 6F`.
pub fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Text with control bytes shown, newline and carriage return dropped.
pub fn printable(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes)
        .chars()
        .filter(|c| *c != '\n' && *c != '\r')
        .map(|c| {
            if c.is_control() && c != '\t' {
                char::from_u32(0x2400 + c as u32).unwrap_or('·')
            } else {
                c
            }
        })
        .collect()
}

/// Cuts a byte stream into lines at `\n`; the tail waits for more data.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LineSplitter {
    pending: Vec<u8>,
}

impl LineSplitter {
    /// Complete lines (without the `\n`) in `data` after what was pending.
    pub fn push(&mut self, data: &[u8]) -> Vec<Vec<u8>> {
        self.pending.extend_from_slice(data);
        let mut out = Vec::new();
        while let Some(i) = self.pending.iter().position(|&b| b == b'\n') {
            let mut line: Vec<u8> = self.pending.drain(..=i).collect();
            line.pop();
            if line.last() == Some(&b'\r') {
                line.pop();
            }
            out.push(line);
        }
        // A device that never sends newlines still shows up.
        if self.pending.len() >= 512 {
            out.push(std::mem::take(&mut self.pending));
        }
        out
    }

    pub fn pending(&self) -> &[u8] {
        &self.pending
    }

    pub fn take_pending(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.pending)
    }
}

/// `12:03:04.512` for milliseconds since the Unix epoch (UTC).
pub fn clock(ms: u128) -> String {
    let s = (ms / 1000) % 86_400;
    format!(
        "{:02}:{:02}:{:02}.{:03}",
        s / 3600,
        (s / 60) % 60,
        s % 60,
        ms % 1000
    )
}

// ---- memory map --------------------------------------------------------------

/// A memory region from a linker map's "Memory Configuration".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Region {
    pub name: String,
    pub origin: u64,
    pub length: u64,
}

/// An output section: where it runs (`addr`), where it is stored (`lma`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    pub name: String,
    pub size: u64,
    pub addr: u64,
    pub lma: u64,
}

/// Usage of one region: the sections placed in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegionUse {
    pub region: Region,
    pub used: u64,
    pub sections: Vec<(String, u64)>,
}

/// What the Memory Map window shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MemReport {
    pub source: String,
    pub sections: Vec<Section>,
    pub regions: Vec<RegionUse>,
    /// Region sizes were guessed (no linker map with a Memory Configuration).
    pub guessed: bool,
}

fn num(s: &str) -> Option<u64> {
    let s = s.trim();
    if let Some(h) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        u64::from_str_radix(h, 16).ok()
    } else {
        s.parse().ok()
    }
}

/// Sections that take space in the image (debug info and comments do not).
fn allocated(name: &str) -> bool {
    !(name.starts_with(".debug")
        || name.starts_with(".comment")
        || name.starts_with(".ARM.attributes")
        || name.starts_with(".stab")
        || name == "Total"
        || name.is_empty())
}

/// `size -A firmware.elf` (SysV format: section, size, addr).
pub fn parse_size_a(text: &str) -> Vec<Section> {
    text.lines()
        .filter_map(|l| {
            let mut f = l.split_whitespace();
            let name = f.next()?;
            let size = num(f.next()?)?;
            let addr = num(f.next()?)?;
            if f.next().is_some() || !name.starts_with('.') || !allocated(name) || size == 0 {
                return None;
            }
            Some(Section {
                name: name.into(),
                size,
                addr,
                lma: addr,
            })
        })
        .collect()
}

/// `objdump -h firmware.elf`: `Idx Name Size VMA LMA File-off Algn` rows
/// (hex), followed by a flags line that says whether it is ALLOC.
pub fn parse_objdump_h(text: &str) -> Vec<Section> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        let f: Vec<&str> = l.split_whitespace().collect();
        if f.len() < 7 || f[0].parse::<u32>().is_err() {
            continue;
        }
        let flags = lines.get(i + 1).copied().unwrap_or("");
        if !flags.contains("ALLOC") {
            continue;
        }
        let hexn = |s: &str| u64::from_str_radix(s, 16).ok();
        let (Some(size), Some(addr), Some(lma)) = (hexn(f[2]), hexn(f[3]), hexn(f[4])) else {
            continue;
        };
        if size == 0 || !allocated(f[1]) {
            continue;
        }
        out.push(Section {
            name: f[1].into(),
            size,
            addr,
            lma,
        });
    }
    out
}

/// A GNU ld map: its regions ("Memory Configuration") and the output
/// sections of "Linker script and memory map" (lines starting with `.`,
/// with address and size on the same or the next line).
pub fn parse_ld_map(text: &str) -> (Vec<Region>, Vec<Section>) {
    let mut regions = Vec::new();
    let mut sections = Vec::new();
    let mut part = 0;
    let lines: Vec<&str> = text.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        let l = lines[i];
        if l.starts_with("Memory Configuration") {
            part = 1;
        } else if l.starts_with("Linker script and memory map") {
            part = 2;
        } else if part == 1 {
            let f: Vec<&str> = l.split_whitespace().collect();
            if f.len() >= 3
                && f[0] != "Name"
                && f[0] != "*default*"
                && let (Some(origin), Some(length)) = (num(f[1]), num(f[2]))
            {
                regions.push(Region {
                    name: f[0].into(),
                    origin,
                    length,
                });
            }
        } else if part == 2 && l.starts_with('.') {
            // Only top-level output sections start in column 0.
            let mut f: Vec<&str> = l.split_whitespace().collect();
            if f.len() == 1
                && let Some(next) = lines.get(i + 1)
                && next.starts_with(' ')
            {
                f.extend(next.split_whitespace());
                i += 1;
            }
            if f.len() >= 3
                && let (Some(addr), Some(size)) = (num(f[1]), num(f[2]))
                && size > 0
                && allocated(f[0])
            {
                // "load address 0x..." follows for sections stored elsewhere.
                let lma = l.split("load address").nth(1).and_then(num).unwrap_or(addr);
                sections.push(Section {
                    name: f[0].into(),
                    size,
                    addr,
                    lma,
                });
            }
        }
        i += 1;
    }
    (regions, sections)
}

/// Usual flash and RAM of common parts, when no map gives regions: the
/// address ranges decide which a section counts against.
fn guessed_regions(sections: &[Section]) -> Vec<Region> {
    let flash_like = |a: u64| (0x0800_0000..0x0900_0000).contains(&a) || a < 0x1000_0000;
    let mut flash_end = 0;
    let mut flash_start = u64::MAX;
    let mut ram_start = u64::MAX;
    let mut ram_end = 0;
    for s in sections {
        for (a, stored) in [(s.lma, true), (s.addr, false)] {
            let end = a + s.size;
            if stored && flash_like(a) && is_stored(s) {
                flash_start = flash_start.min(a);
                flash_end = flash_end.max(end);
            } else if !stored && !flash_like(a) {
                ram_start = ram_start.min(a);
                ram_end = ram_end.max(end);
            }
        }
    }
    let mut out = Vec::new();
    if flash_start != u64::MAX {
        out.push(Region {
            name: "FLASH".into(),
            origin: flash_start,
            length: flash_end - flash_start,
        });
    }
    if ram_start != u64::MAX {
        out.push(Region {
            name: "RAM".into(),
            origin: ram_start,
            length: ram_end - ram_start,
        });
    }
    out
}

/// `.bss`-like sections take no room in the stored image.
fn is_stored(s: &Section) -> bool {
    !(s.name.starts_with(".bss")
        || s.name.starts_with(".noinit")
        || s.name.starts_with(".heap")
        || s.name.starts_with(".stack")
        || s.name.starts_with(".tbss"))
}

/// Count every section against the region holding its run address, and
/// stored sections with a different load address (`.data`) also against
/// the region holding that.
pub fn usage(regions: &[Region], sections: &[Section]) -> Vec<RegionUse> {
    let mut out: Vec<RegionUse> = regions
        .iter()
        .map(|r| RegionUse {
            region: r.clone(),
            used: 0,
            sections: Vec::new(),
        })
        .collect();
    let find = |a: u64, out: &[RegionUse]| {
        out.iter()
            .position(|u| a >= u.region.origin && a < u.region.origin + u.region.length.max(1))
    };
    for s in sections {
        let run = find(s.addr, &out);
        if let Some(i) = run {
            out[i].used += s.size;
            out[i].sections.push((s.name.clone(), s.size));
        }
        if s.lma != s.addr
            && is_stored(s)
            && let Some(j) = find(s.lma, &out)
            && Some(j) != run
        {
            out[j].used += s.size;
            out[j].sections.push((format!("{} (load)", s.name), s.size));
        }
    }
    out
}

/// A report from tool output: a linker map, `size -A` or `objdump -h`
/// text. `map` (when given) supplies regions for the other two.
pub fn report(source: &str, sections_text: &str, map: Option<&str>) -> Result<MemReport, String> {
    let (mut regions, map_sections) = map.map(parse_ld_map).unwrap_or_default();
    let mut sections = if sections_text.contains("Idx Name") {
        parse_objdump_h(sections_text)
    } else if sections_text.contains("Memory Configuration") {
        parse_ld_map(sections_text).1
    } else {
        parse_size_a(sections_text)
    };
    if sections.is_empty() {
        sections = map_sections;
    }
    if sections.is_empty() {
        return Err(format!("{source}: no sections found"));
    }
    let guessed = regions.is_empty();
    if guessed {
        regions = guessed_regions(&sections);
    }
    Ok(MemReport {
        source: source.into(),
        regions: usage(&regions, &sections),
        sections,
        guessed,
    })
}

/// Read a memory report for the user's file: a `.map` is parsed directly;
/// an ELF goes through `objdump -h` (any `*-objdump` on PATH), then
/// `size -A`, with a `.map` beside it (or `map`) for the regions.
pub fn load_report(file: &Path, map: Option<&Path>) -> Result<MemReport, String> {
    let name = file.display().to_string();
    let read = |p: &Path| std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()));
    let map_text = match map {
        Some(m) => Some(read(m)?),
        None => {
            let beside = file.with_extension("map");
            (beside != file && beside.is_file())
                .then(|| read(&beside).ok())
                .flatten()
        }
    };
    if file.extension().is_some_and(|e| e == "map") {
        let text = read(file)?;
        return report(&name, &text, Some(&text));
    }
    let mut errors = Vec::new();
    for tool in [
        "arm-none-eabi-objdump",
        "riscv32-esp-elf-objdump",
        "xtensa-esp32-elf-objdump",
        "avr-objdump",
        "objdump",
    ] {
        if crate::lsp::which(tool).is_none() {
            continue;
        }
        match capture(tool, &["-h", &name]) {
            Ok(text) => return report(&name, &text, map_text.as_deref()),
            Err(e) => errors.push(e),
        }
    }
    for tool in ["arm-none-eabi-size", "avr-size", "size"] {
        if crate::lsp::which(tool).is_none() {
            continue;
        }
        match capture(tool, &["-A", &name]) {
            Ok(text) => return report(&name, &text, map_text.as_deref()),
            Err(e) => errors.push(e),
        }
    }
    if errors.is_empty() {
        Err("No objdump or size on PATH (install binutils or your toolchain), or pick the .map file".into())
    } else {
        Err(errors.join("; "))
    }
}

fn capture(tool: &str, args: &[&str]) -> Result<String, String> {
    let out = crate::lsp::tool_command(tool)
        .args(args)
        .output()
        .map_err(|e| format!("{tool}: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(format!(
            "{tool}: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

/// Firmware files under the project's build folders (newest first), for
/// the Memory Map and Flash pickers.
pub fn find_artifacts(root: &Path, exts: &[&str]) -> Vec<PathBuf> {
    let mut found: Vec<(std::time::SystemTime, PathBuf)> = Vec::new();
    let mut stack = vec![(root.to_path_buf(), 0)];
    while let Some((dir, depth)) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else {
            continue;
        };
        for e in rd.flatten() {
            let p = e.path();
            let name = e.file_name().to_string_lossy().into_owned();
            let Ok(ft) = e.file_type() else { continue };
            if ft.is_dir() {
                let build_dir = depth > 0
                    || matches!(
                        name.as_str(),
                        "build"
                            | "target"
                            | ".pio"
                            | "out"
                            | "cmake-build-debug"
                            | "cmake-build-release"
                    );
                if depth < 6
                    && build_dir
                    && name != "deps"
                    && name != "incremental"
                    && name != "CMakeFiles"
                {
                    stack.push((p, depth + 1));
                }
            } else if ft.is_file() && depth > 0 {
                let ext = p.extension().and_then(|x| x.to_str()).unwrap_or("");
                let elf_like = exts.contains(&"elf") && ext.is_empty() && is_elf(&p);
                if exts.contains(&ext) || elf_like {
                    let t = e
                        .metadata()
                        .and_then(|m| m.modified())
                        .unwrap_or(std::time::UNIX_EPOCH);
                    found.push((t, p));
                }
            }
        }
    }
    found.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    found.into_iter().map(|(_, p)| p).take(40).collect()
}

/// Whether `p` starts with the ELF magic.
pub fn is_elf(p: &Path) -> bool {
    use std::io::Read;
    let mut head = [0u8; 4];
    std::fs::File::open(p)
        .and_then(|mut f| f.read_exact(&mut head))
        .is_ok()
        && head == *b"\x7fELF"
}

// ---- flashing ------------------------------------------------------------------

/// A board family and the tools that flash it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Board {
    pub id: &'static str,
    pub name: &'static str,
    /// What the target field means for this board (FQBN, chip, address).
    pub target_label: &'static str,
    pub default_target: &'static str,
    pub methods: &'static [Method],
}

/// One way to flash: a tool and the files it takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Method {
    pub id: &'static str,
    pub label: &'static str,
    pub program: &'static str,
    /// Firmware file kinds it takes (empty = the project folder).
    pub artifacts: &'static [&'static str],
    pub needs_port: bool,
}

pub const BOARDS: &[Board] = &[
    Board {
        id: "arduino",
        name: "Arduino (arduino-cli)",
        target_label: "FQBN",
        default_target: "arduino:avr:uno",
        methods: &[
            Method {
                id: "arduino-upload",
                label: "Compile + upload sketch",
                program: "arduino-cli",
                artifacts: &[],
                needs_port: true,
            },
            Method {
                id: "pio-upload",
                label: "PlatformIO upload",
                program: "pio",
                artifacts: &[],
                needs_port: true,
            },
        ],
    },
    Board {
        id: "esp32",
        name: "ESP32 (ESP-IDF / esptool)",
        target_label: "Flash offset",
        default_target: "0x10000",
        methods: &[
            Method {
                id: "idf-flash",
                label: "idf.py flash (project)",
                program: "idf.py",
                artifacts: &[],
                needs_port: true,
            },
            Method {
                id: "esptool",
                label: "esptool.py write_flash",
                program: "esptool.py",
                artifacts: &["bin"],
                needs_port: true,
            },
        ],
    },
    Board {
        id: "stm32",
        name: "STM32 (st-flash / probe-rs)",
        target_label: "Chip / address",
        default_target: "0x08000000",
        methods: &[
            Method {
                id: "st-flash",
                label: "st-flash write (ST-LINK)",
                program: "st-flash",
                artifacts: &["bin"],
                needs_port: false,
            },
            Method {
                id: "probe-rs",
                label: "probe-rs download",
                program: "probe-rs",
                artifacts: &["elf"],
                needs_port: false,
            },
        ],
    },
    Board {
        id: "pico",
        name: "Raspberry Pi Pico (picotool)",
        target_label: "",
        default_target: "",
        methods: &[Method {
            id: "picotool",
            label: "picotool load (BOOTSEL)",
            program: "picotool",
            artifacts: &["uf2", "elf"],
            needs_port: false,
        }],
    },
];

/// What the user chose in the Flash window.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FlashSpec {
    pub board: usize,
    pub method: usize,
    pub port: String,
    /// The firmware file (empty when the method takes the project).
    pub artifact: String,
    /// FQBN, chip name or flash address, per board.
    pub target: String,
}

fn option_like(s: &str) -> bool {
    s.trim_start().starts_with('-')
}

/// The flasher's program and arguments. Values that could be read as
/// options are refused, so a file name cannot change what the tool does.
pub fn flash_command(spec: &FlashSpec) -> Result<(String, Vec<String>), String> {
    let board = BOARDS.get(spec.board).ok_or("Pick a board")?;
    let m = board.methods.get(spec.method).ok_or("Pick a method")?;
    let port = spec.port.trim();
    let file = spec.artifact.trim();
    let target = match spec.target.trim() {
        "" => board.default_target,
        t => t,
    };
    for (what, v) in [("port", port), ("file", file), (board.target_label, target)] {
        if option_like(v) {
            return Err(format!("The {what} may not start with '-'"));
        }
    }
    if m.needs_port && port.is_empty() {
        return Err("Pick a serial port".into());
    }
    if !m.artifacts.is_empty() && file.is_empty() {
        return Err(format!("Pick a firmware file ({})", m.artifacts.join(", ")));
    }
    let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    let args = match m.id {
        "arduino-upload" => s(&["compile", "--upload", "--fqbn", target, "--port", port, "."]),
        "pio-upload" => s(&["run", "--target", "upload", "--upload-port", port]),
        "idf-flash" => s(&["-p", port, "flash"]),
        "esptool" => {
            num(target).ok_or("The flash offset must be a number such as 0x10000")?;
            s(&[
                "--port",
                port,
                "--baud",
                "460800",
                "write_flash",
                target,
                file,
            ])
        }
        "st-flash" => {
            let addr = if num(target).is_some() {
                target
            } else {
                "0x08000000"
            };
            s(&["write", file, addr])
        }
        "probe-rs" => {
            if target.is_empty() || num(target).is_some() {
                return Err("Enter the chip for probe-rs, e.g. STM32F401RETx".into());
            }
            s(&["download", "--chip", target, file])
        }
        "picotool" => s(&["load", "-x", "-v", file]),
        other => return Err(format!("Unknown method {other}")),
    };
    Ok((m.program.to_owned(), args))
}

/// Every flashing program and whether it is on PATH.
pub fn detect_tools() -> Vec<(&'static str, bool)> {
    let mut seen: Vec<&'static str> = Vec::new();
    for b in BOARDS {
        for m in b.methods {
            if !seen.contains(&m.program) {
                seen.push(m.program);
            }
        }
    }
    seen.into_iter()
        .map(|p| (p, crate::lsp::which(p).is_some()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE_A: &str = "firmware.elf  :
section             size        addr
.isr_vector          392   134217728
.text               5320   134218120
.rodata              212   134223440
.data                 36   536870912
.bss                1040   536870948
.comment              69           0
.ARM.attributes       46           0
Total               7115
";

    const OBJDUMP: &str = "
firmware.elf:     file format elf32-littlearm

Sections:
Idx Name          Size      VMA       LMA       File off  Algn
  0 .isr_vector   00000188  08000000  08000000  00010000  2**0
                  CONTENTS, ALLOC, LOAD, READONLY, DATA
  1 .text         000014c8  08000188  08000188  00010188  2**2
                  CONTENTS, ALLOC, LOAD, READONLY, CODE
  2 .data         00000024  20000000  08001650  00020000  2**2
                  CONTENTS, ALLOC, LOAD, DATA
  3 .bss          00000410  20000024  08001674  00020024  2**2
                  ALLOC
  4 .comment      00000045  00000000  00000000  00020024  2**0
                  CONTENTS, READONLY
";

    const MAP: &str = "Archive member included to satisfy reference by file (symbol)

Memory Configuration

Name             Origin             Length             Attributes
FLASH            0x0000000008000000 0x0000000000040000 xr
RAM              0x0000000020000000 0x0000000000010000 xrw
*default*        0x0000000000000000 0xffffffffffffffff

Linker script and memory map

.isr_vector     0x0000000008000000      0x188
 *(.isr_vector)
.text           0x0000000008000188     0x14c8
 *(.text*)
.data           0x0000000020000000       0x24 load address 0x0000000008001650
.bss            0x0000000020000024      0x410
.debug_info
                0x0000000000000000     0x2000
.ARM.attributes
                0x0000000000000000       0x2e
";

    #[test]
    fn size_objdump_and_map_agree() {
        let a = parse_size_a(SIZE_A);
        assert_eq!(
            a.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(),
            [".isr_vector", ".text", ".rodata", ".data", ".bss"]
        );
        assert_eq!(a[1].addr, 0x0800_0188);
        let o = parse_objdump_h(OBJDUMP);
        assert_eq!(o.len(), 4, "comment is not ALLOC");
        assert_eq!(o[2].lma, 0x0800_1650);
        let (regions, m) = parse_ld_map(MAP);
        assert_eq!(regions.len(), 2);
        assert_eq!(regions[0].length, 256 * 1024);
        assert_eq!(m.len(), 4, "debug sections dropped: {m:?}");
        assert_eq!(m[2].lma, 0x0800_1650);
    }

    #[test]
    fn usage_counts_data_in_flash_and_ram() {
        let r = report("fw", OBJDUMP, Some(MAP)).unwrap();
        assert!(!r.guessed);
        let flash = &r.regions[0];
        assert_eq!(flash.used, 0x188 + 0x14c8 + 0x24);
        assert!(flash.sections.iter().any(|(n, _)| n == ".data (load)"));
        let ram = &r.regions[1];
        assert_eq!(ram.used, 0x24 + 0x410);
        // Without a map the regions are guessed from addresses.
        let g = report("fw", SIZE_A, None).unwrap();
        assert!(g.guessed);
        assert_eq!(g.regions.len(), 2);
        assert_eq!(g.regions[1].used, 36 + 1040);
        assert!(report("x", "nothing here", None).is_err());
    }

    #[test]
    fn serial_helpers() {
        assert!(is_serial_name("ttyUSB0") && is_serial_name("ttyACM1"));
        assert!(is_serial_name("cu.usbmodem1101") && !is_serial_name("tty7"));
        assert!(!is_serial_name("ttyS12"));
        let a = stty_args("/dev/ttyUSB0", 115200);
        assert!(a.contains(&"clocal".to_string()) && a.contains(&"115200".to_string()));
        assert_eq!(hex(b"Hi\n"), "48 69 0A");
        assert_eq!(printable(b"ok\x07\r\n"), "ok\u{2407}");
        let mut sp = LineSplitter::default();
        assert_eq!(sp.push(b"one\r\ntw"), vec![b"one".to_vec()]);
        assert_eq!(sp.pending(), b"tw");
        assert_eq!(sp.push(b"o\n"), vec![b"two".to_vec()]);
        assert_eq!(clock(3_723_004), "01:02:03.004");
        assert_eq!(
            parse_mode_output("Status for device COM3:\n---\nStatus for device COM10:"),
            ["COM3", "COM10"]
        );
        assert_eq!(LineEnding::CrLf.bytes(), b"\r\n");
    }

    #[test]
    fn flash_commands() {
        let spec = |b, m, port: &str, file: &str, target: &str| FlashSpec {
            board: b,
            method: m,
            port: port.into(),
            artifact: file.into(),
            target: target.into(),
        };
        let (p, a) = flash_command(&spec(0, 0, "/dev/ttyACM0", "", "")).unwrap();
        assert_eq!(p, "arduino-cli");
        assert_eq!(
            a,
            [
                "compile",
                "--upload",
                "--fqbn",
                "arduino:avr:uno",
                "--port",
                "/dev/ttyACM0",
                "."
            ]
        );
        let (p, a) = flash_command(&spec(1, 1, "/dev/ttyUSB0", "build/app.bin", "")).unwrap();
        assert_eq!(p, "esptool.py");
        assert_eq!(a[a.len() - 2..], ["0x10000", "build/app.bin"]);
        let (_, a) = flash_command(&spec(2, 0, "", "fw.bin", "")).unwrap();
        assert_eq!(a, ["write", "fw.bin", "0x08000000"]);
        assert!(
            flash_command(&spec(2, 1, "", "fw.elf", "")).is_err(),
            "probe-rs needs a chip"
        );
        let (_, a) = flash_command(&spec(2, 1, "", "fw.elf", "STM32F401RETx")).unwrap();
        assert_eq!(a, ["download", "--chip", "STM32F401RETx", "fw.elf"]);
        let (p, a) = flash_command(&spec(3, 0, "", "build/x.uf2", "")).unwrap();
        assert_eq!((p.as_str(), a[0].as_str()), ("picotool", "load"));
        // Missing port, missing file, option-like values.
        assert!(flash_command(&spec(0, 0, "", "", "")).is_err());
        assert!(flash_command(&spec(3, 0, "", "", "")).is_err());
        assert!(flash_command(&spec(3, 0, "", "--help", "")).is_err());
        assert!(flash_command(&spec(0, 0, "/dev/x", "", "-x")).is_err());
        assert_eq!(detect_tools().len(), 7);
    }
}
