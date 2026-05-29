# sfdisk-sys

**Rust implementation of the `sfdisk` utility** — a library for managing disk partition tables.

It is a high-level safe wrapper around [`libfdisk-sys`](../libfdisk-sys) (raw FFI bindings to `libfdisk` from [util-linux](https://github.com/util-linux/util-linux)).

## Features

- Full support for partition table formats: **MBR (DOS)**, **GPT**, **BSD**, **SGI**, **Sun**
- Interactive mode (sfdisk shell) with `write`, `quit`, `print`, `help` commands
- Script mode (read partition layout from stdin)
- JSON output (`-J`)
- Create, delete, and modify partitions
- Change partition type, UUID, label, and attributes
- Toggle bootable flag on MBR partitions
- Discard (trim) unpartitioned space
- Backup and restore partition table sectors
- Verify partition table integrity
- Relocate GPT header (`--relocate gpt-bak-mini` / `gpt-bak-std`)
- Wipe signatures (auto, always, never)

## Usage

```rust
use sfdisk_sys::sfdisk;

fn main() {
    // Emulates: sfdisk -l /dev/sda
    let rc = sfdisk(&["sfdisk", "-l", "/dev/sda"]);
    std::process::exit(rc);
}
```

## Examples

### List partitions

```rust
sfdisk(&["sfdisk", "-l", "/dev/nvme0n1"]);
```

### Dump table in script format

```rust
sfdisk(&["sfdisk", "-d", "/dev/sda"]);
```

### JSON dump

```rust
sfdisk(&["sfdisk", "-J", "/dev/sda"]);
```

### Interactive mode

```rust
// Launches the sfdisk shell for /dev/sdb
sfdisk(&["sfdisk", "/dev/sdb"]);
```

Available shell commands:
- `write` — write table to disk and exit
- `quit` — show new table and ask for confirmation
- `abort` — exit without writing
- `print` — display current table
- `help` — show help

### Delete a partition

```rust
sfdisk(&["sfdisk", "--delete", "/dev/sda", "3"]);
```

### Change partition type

```rust
sfdisk(&["sfdisk", "--part-type", "/dev/sda", "1", "L"]);
// or a GUID for GPT:
sfdisk(&["sfdisk", "--part-type", "/dev/nvme0n1", "1",
         "EBD0A0A2-B9E5-4433-87C0-68B6B72699C7"]);
```

### Change partition label

```rust
sfdisk(&["sfdisk", "--part-label", "/dev/sda", "2", "my-data"]);
```

### Change partition UUID

```rust
sfdisk(&["sfdisk", "--part-uuid", "/dev/sda", "1",
         "EBD0A0A2-B9E5-4433-87C0-68B6B72699C7"]);
```

### Verify partition table

```rust
sfdisk(&["sfdisk", "-V", "/dev/sda"]);
```

## Command-line options

| Flag | Description |
|------|-------------|
| `-A, --activate` | List or set bootable (P)MBR partitions |
| `-a, --append` | Append partitions to existing table |
| `-b, --backup` | Backup partition table sectors |
| `-B, --backup-pt-sectors` | Show backup sector locations |
| `-d, --dump` | Dump table in script format |
| `-J, --json` | Dump in JSON format |
| `-F, --list-free` | List unpartitioned free areas |
| `-f, --force` | Disable all consistency checks |
| `-g, --show-geometry` | Show device geometry |
| `-l, --list` | List partitions |
| `-n, --no-act` | Do everything except write to device |
| `-N, --partno` | Specify partition number |
| `-q, --quiet` | Suppress extra info messages |
| `-r, --reorder` | Reorder partitions (by start offset) |
| `-s, --show-size` | Show device sizes |
| `-T, --list-types` | List recognized partition types |
| `-V, --verify` | Verify partition table |
| `-v, --version` | Print version |
| `-w, --wipe` | Wipe mode (auto, always, never) |
| `-W, --wipe-partitions` | Wipe mode for new partitions |
| `-X, --label` | Label type (dos, gpt, ...) |
| `-Y, --label-nested` | Nested label type (dos, bsd) |
| `--delete` | Delete partitions |
| `--discard-free` | Discard (trim) unpartitioned areas |
| `--disk-id` | Print or change disk label ID (UUID) |
| `--lock` | Lock device |
| `--part-type` | Print or change partition type |
| `--part-uuid` | Print or change partition UUID |
| `--part-label` | Print or change partition label |
| `--part-attrs` | Print or change partition attributes |
| `--relocate` | Move partition header (gpt-bak-mini, gpt-bak-std) |

## Dependencies

- [`libfdisk-sys`](../libfdisk-sys) — raw FFI bindings to libfdisk
- [`libc`](https://crates.io/crates/libc) — libc types and functions

System requirements: `libfdisk` and `libuuid` (part of util-linux).

## Building

```bash
# System dependencies (Debian/Ubuntu)
sudo apt install build-essential pkg-config libfdisk-dev uuid-dev

# Build
cargo build --release
```

## License

MIT © 2026 Oleksandr Mametov
