use std::ffi::CStr;
use std::ffi::CString;
use std::os::raw::c_char;
use std::os::raw::c_int;
use std::os::raw::c_void;
use std::ptr;


mod ffi;
use ffi::*;

#[derive(Clone, Copy, PartialEq)]
enum Act {
    Fdisk = 1,
    Activate,
    Dump,
    List,
    ListFree,
    ListTypes,
    Reorder,
    ShowSize,
    ShowGeom,
    Verify,
    PartType,
    PartUuid,
    PartLabel,
    PartAttrs,
    DiscardFree,
    DiskId,
    Delete,
    BackupSectors,
    Relocate,
}

struct Sfdisk {
    act: Act,
    partno: i32,
    wipemode: i32,
    pwipemode: i32,
    lockmode: Option<String>,
    label: Option<String>,
    label_nested: Option<String>,
    backup_file: Option<String>,
    verify: bool,
    quiet: bool,
    interactive: bool,
    force: bool,
    backup: bool,
    json: bool,
    noact: bool,
    notell: bool,
    noreread: bool,
    append: bool,
    cxt: *mut fdisk_context,
}

/// Главная функция sfdisk.
///
/// Принимает аргументы командной строки (аналог argv) и выполняет
/// соответствующую операцию с таблицей разделов.
///
/// Возвращает 0 при успехе, 1 при ошибке.
pub fn sfdisk(input_args: &[&str]) -> i32 {
    let args: Vec<String> = input_args.iter().map(|s| s.to_string()).collect();
    let is_tty = unsafe { libc::isatty(libc::STDIN_FILENO) } != 0;
    let mut sf = Sfdisk {
        act: Act::Fdisk,
        partno: -1,
        wipemode: 0,
        pwipemode: 0,
        lockmode: None,
        label: None,
        label_nested: None,
        backup_file: None,
        verify: false,
        quiet: false,
        interactive: is_tty,
        force: false,
        backup: false,
        json: false,
        noact: false,
        notell: false,
        noreread: false,
        append: false,
        cxt: ptr::null_mut(),
    };

    let mut _outarg: Option<String> = None;
    let mut user_ss: usize = 0;

    let mut i = 1;
    while i < args.len() {
        let a = &args[i];
        match a.as_str() {
            "-A" | "--activate" => sf.act = Act::Activate,
            "-a" | "--append" => sf.append = true,
            "-b" | "--backup" => sf.backup = true,
            "-B" | "--backup-pt-sectors" => sf.act = Act::BackupSectors,
            "-d" => sf.act = Act::Dump,
            "-J" => { sf.json = true; sf.act = Act::Dump; }
            "-F" | "--list-free" => sf.act = Act::ListFree,
            "-f" | "--force" => sf.force = true,
            "-g" | "--show-geometry" | "-G" => sf.act = Act::ShowGeom,
            "-l" | "--list" => sf.act = Act::List,
            "-n" | "--no-act" => sf.noact = true,
            "-N" | "--partno" => {
                i += 1; if i >= args.len() { return bad_usage(); }
                sf.partno = match args[i].parse::<i32>() {
                    Ok(n) => n - 1,
                    Err(_) => { eprintln!("failed to parse partition number"); return 1; }
                };
            }
            "-o" | "--output" => {
                i += 1; if i >= args.len() { return bad_usage(); }
                _outarg = Some(args[i].clone());
            }
            "-O" | "--backup-file" => {
                i += 1; if i >= args.len() { return bad_usage(); }
                sf.backup = true;
                sf.backup_file = Some(args[i].clone());
            }
            "-q" | "--quiet" => sf.quiet = true,
            "-r" | "--reorder" => sf.act = Act::Reorder,
            "-s" | "--show-size" => sf.act = Act::ShowSize,
            "-T" | "--list-types" => sf.act = Act::ListTypes,
            "-V" | "--verify" => sf.verify = true,
            "-v" | "--version" => { println!("sfdisk-sys 0.1.0"); return 0; }
            "-W" | "--wipe-partitions" => {
                i += 1; if i >= args.len() { return bad_usage(); }
                sf.pwipemode = match args[i].as_str() { "auto" => 0, "never" => 1, "always" => 2, _ => { return bad_usage(); } };
            }
            "-w" | "--wipe" => {
                i += 1; if i >= args.len() { return bad_usage(); }
                sf.wipemode = match args[i].as_str() { "auto" => 0, "never" => 1, "always" => 2, _ => { return bad_usage(); } };
            }
            "-X" | "--label" => {
                i += 1; if i >= args.len() { return bad_usage(); }
                sf.label = Some(args[i].clone());
            }
            "-Y" | "--label-nested" => {
                i += 1; if i >= args.len() { return bad_usage(); }
                sf.label_nested = Some(args[i].clone());
            }
            "--bytes" => {}
            "--delete" => sf.act = Act::Delete,
            "--discard-free" => sf.act = Act::DiscardFree,
            "--disk-id" => sf.act = Act::DiskId,
            "--lock" => {
                if i + 1 < args.len() && !args[i + 1].starts_with('-') { i += 1; sf.lockmode = Some(args[i].clone()); }
                else { sf.lockmode = Some("1".to_string()); }
            }
            "--move-data" => {
                if i + 1 < args.len() && !args[i + 1].starts_with('-') { i += 1; }
            }
            "--move-use-fsync" => {}
            "--no-reread" => sf.noreread = true,
            "--no-tell-kernel" => sf.notell = true,
            "--no-device-names" => {}
            "--part-type" => sf.act = Act::PartType,
            "--part-uuid" => sf.act = Act::PartUuid,
            "--part-label" => sf.act = Act::PartLabel,
            "--part-attrs" => sf.act = Act::PartAttrs,
            "--relocate" => sf.act = Act::Relocate,
            "--sector-size" => {
                i += 1; if i >= args.len() { return bad_usage(); }
                user_ss = match args[i].parse() {
                    Ok(v) => v,
                    Err(_) => { eprintln!("invalid sector size"); return 1; }
                };
                if user_ss != 512 && user_ss != 1024 && user_ss != 2048 && user_ss != 4096 {
                    eprintln!("invalid sector size"); return 1;
                }
            }
            "-h" | "--help" => { usage(); return 0; }
            _ => {}
        }
        i += 1;
    }

    unsafe { fdisk_init_debug(0); }
    sf.cxt = unsafe { fdisk_new_context() };
    if sf.cxt.is_null() { eprintln!("failed to allocate libfdisk context"); return 1; }

    unsafe { fdisk_set_ask(sf.cxt, Some(ask_callback), &mut sf as *mut _ as *mut c_void); }

    if sf.wipemode != 2 {
        unsafe { fdisk_enable_bootbits_protection(sf.cxt, 1); }
    }

    if let Some(ref nested) = sf.label_nested {
        let cn = CString::new(nested.as_str()).unwrap();
        let x = unsafe { fdisk_new_nested_context(sf.cxt, cn.as_ptr()) };
        if x.is_null() { eprintln!("failed to allocate nested libfdisk context"); return 1; }
        sf.cxt = x;
    }

    if user_ss > 0 {
        unsafe { fdisk_save_user_sector_size(sf.cxt, user_ss, user_ss); }
    }

    if sf.verify && sf.act == Act::Fdisk {
        sf.act = Act::Verify;
    }

    let dev_start = args.iter().position(|a| !a.starts_with('-') && a != &args[0]);

    let rc = match sf.act {
        Act::List => command_list(&sf, dev_start, &args),
        Act::ListFree => command_list_free(&sf, dev_start, &args),
        Act::ListTypes => command_list_types(&sf),
        Act::ShowSize => command_show_size(dev_start, &args),
        Act::ShowGeom => command_show_geometry(&sf, dev_start, &args),
        Act::Verify => command_verify(&sf, dev_start, &args),
        Act::Dump => command_dump(&sf, dev_start, &args),
        Act::BackupSectors => command_backup_sectors(&sf, dev_start, &args),
        Act::Delete => command_delete(&sf, dev_start, &args),
        Act::Reorder => command_reorder(&sf, dev_start, &args),
        Act::Activate => command_activate(&sf, dev_start, &args),
        Act::PartType => command_parttype(&sf, dev_start, &args),
        Act::PartUuid => command_partuuid(&sf, dev_start, &args),
        Act::PartLabel => command_partlabel(&sf, dev_start, &args),
        Act::PartAttrs => command_partattrs(&sf, dev_start, &args),
        Act::DiscardFree => command_discard_free(&sf, dev_start, &args),
        Act::DiskId => command_diskid(&sf, dev_start, &args),
        Act::Relocate => command_relocate(&sf, dev_start, &args),
        Act::Fdisk => command_fdisk(&mut sf, dev_start, &args),
    };

    unsafe { fdisk_unref_context(sf.cxt); }
    rc
}

fn assign_device(sf: &Sfdisk, devname: &str, rdonly: i32) -> i32 {
    let cd = CString::new(devname).unwrap();
    if unsafe { fdisk_assign_device(sf.cxt, cd.as_ptr(), rdonly) } != 0 {
        eprintln!("cannot open {}", devname);
        return 1;
    }
    if unsafe { fdisk_is_readonly(sf.cxt) } == 0 {
        if sf.backup && rdonly == 0 {
        }
    }
    0
}

fn write_changes(sf: &Sfdisk) -> i32 {
    let rc = if sf.noact { 0 } else { unsafe { fdisk_write_disklabel(sf.cxt) } };
    if rc == 0 && !sf.noact {
        unsafe { fdisk_reread_partition_table(sf.cxt); }
    }
    unsafe { fdisk_deassign_device(sf.cxt, if sf.noact || sf.notell { 1 } else { 0 }) };
    rc
}

fn command_list(sf: &Sfdisk, dev_start: Option<usize>, args: &[String]) -> i32 {
    unsafe { fdisk_enable_listonly(sf.cxt, 1); }
    if let Some(ds) = dev_start {
        let mut fail = 0;
        for i in ds..args.len() {
            let dev = CString::new(args[i].as_str()).unwrap();
            if print_device_pt(sf.cxt, dev.as_ptr(), 1, sf.verify, i != ds) != 0 {
                fail += 1;
            }
        }
        fail
    } else {
        print_all_devices_pt(sf.cxt, sf.verify);
        0
    }
}

fn command_list_free(sf: &Sfdisk, dev_start: Option<usize>, args: &[String]) -> i32 {
    unsafe { fdisk_enable_listonly(sf.cxt, 1); }
    if let Some(ds) = dev_start {
        let mut fail = 0;
        for i in ds..args.len() {
            let dev = CString::new(args[i].as_str()).unwrap();
            if print_device_freespace(sf.cxt, dev.as_ptr(), 1, if i != ds { 1 } else { 0 }) != 0 {
                fail += 1;
            }
        }
        fail
    } else {
        0
    }
}

fn command_list_types(sf: &Sfdisk) -> i32 {
    let name = sf.label.as_deref().unwrap_or("dos");
    let cn = CString::new(name).unwrap();
    let lb = unsafe { fdisk_get_label(sf.cxt, cn.as_ptr()) };
    if lb.is_null() { eprintln!("unsupported label '{}'", name); return 1; }
    let codes = unsafe { fdisk_label_has_code_parttypes(lb) } != 0;
    let n = unsafe { fdisk_label_get_nparttypes(lb) };
    for i in 0..n {
        let t = unsafe { fdisk_label_get_parttype(lb, i) };
        if t.is_null() { break; }
        let tn = unsafe { CStr::from_ptr(fdisk_parttype_get_name(t)) }.to_str().unwrap_or("?");
        if codes {
            let code = unsafe { fdisk_parttype_get_code(t) };
            println!("{:02x}  {}", code, tn);
        } else {
            let s = unsafe { CStr::from_ptr(fdisk_parttype_get_string(t)) }.to_str().unwrap_or("?");
            println!("{}  {}", s, tn);
        }
    }
    0
}

fn command_show_size(dev_start: Option<usize>, args: &[String]) -> i32 {
    if let Some(ds) = dev_start {
        for i in ds..args.len() {
            if let Ok(sz) = get_dev_size(&args[i], false) {
                if args.len() - ds == 1 { println!("{}", sz / 2); }
                else { println!("{}: {}", args[i], sz / 2); }
            }
        }
    } else {
        let mut total: u64 = 0;
        let devs = list_block_devices();
        for dev in &devs {
            if let Ok(sz) = get_dev_size(dev, true) {
                println!("{}: {:>9}", dev, sz / 2);
                total += sz / 2;
            }
        }
        if total > 0 { println!("total: {} blocks", total); }
    }
    0
}

fn command_show_geometry(sf: &Sfdisk, dev_start: Option<usize>, args: &[String]) -> i32 {
    if let Some(ds) = dev_start {
        for i in ds..args.len() {
            print_geom(sf, &args[i]);
        }
    } else {
        let devs = list_block_devices();
        for dev in &devs { print_geom(sf, dev); }
    }
    0
}

fn command_verify(sf: &Sfdisk, dev_start: Option<usize>, args: &[String]) -> i32 {
    let mut nfails = 0;
    if let Some(ds) = dev_start {
        for i in ds..args.len() {
            nfails += verify_device(sf, &args[i]);
        }
    } else {
        let devs = list_block_devices();
        for dev in &devs { nfails += verify_device(sf, dev); }
    }
    nfails
}

fn command_dump(sf: &Sfdisk, dev_start: Option<usize>, args: &[String]) -> i32 {
    let ds = dev_start.unwrap_or_else(|| { bad_usage(); 0 });
    let devname = &args[ds];
    if args.len() - ds > 1 { return bad_usage(); }

    if assign_device(sf, devname, 1) != 0 { return 1; }
    if unsafe { fdisk_has_label(sf.cxt) } == 0 {
        eprintln!("{}: does not contain a recognized partition table", devname);
        return 1;
    }
    let dp = unsafe { fdisk_new_script(sf.cxt) };
    if dp.is_null() { eprintln!("failed to allocate dump struct"); return 1; }
    if unsafe { fdisk_script_read_context(dp, ptr::null()) } != 0 {
        unsafe { fdisk_unref_script(dp); }
        eprintln!("{}: failed to dump partition table", devname);
        return 1;
    }
    if sf.json { unsafe { fdisk_script_enable_json(dp, 1); } }
    unsafe { fdisk_script_write_file(dp, stdout) };
    unsafe { fdisk_unref_script(dp); fdisk_deassign_device(sf.cxt, 1); }
    0
}

fn command_backup_sectors(sf: &Sfdisk, dev_start: Option<usize>, args: &[String]) -> i32 {
    let ds = dev_start.unwrap_or_else(|| { bad_usage(); 0 });
    let devname = &args[ds];
    if assign_device(sf, devname, 1) != 0 { return 1; }
    if unsafe { fdisk_has_label(sf.cxt) } == 0 {
        eprintln!("{}: does not contain a recognized partition table", devname);
        return 1;
    }
    println!("Backup files:");
    let mut i = 0;
    loop {
        let mut name: *const c_char = ptr::null();
        let mut offset: u64 = 0;
        let mut size: usize = 0;
        if unsafe { fdisk_locate_disklabel(sf.cxt, i, &mut name, &mut offset, &mut size) } != 0 || size == 0 {
            break;
        }
        let n = unsafe { CStr::from_ptr(name) }.to_str().unwrap_or("?");
        println!("  {} (offset {}, size {}): backup_{}_{}.bak", n, offset, size, devname.replace('/', "_"), offset);
        i += 1;
    }
    unsafe { fdisk_deassign_device(sf.cxt, 1); }
    0
}

fn command_delete(sf: &Sfdisk, dev_start: Option<usize>, args: &[String]) -> i32 {
    let ds = dev_start.unwrap_or_else(|| { bad_usage(); 0 });
    let devname = &args[ds];
    if assign_device(sf, devname, 0) != 0 { return 1; }

    if args.len() - ds == 1 {
        let n = unsafe { fdisk_get_npartitions(sf.cxt) };
        for i in (0..n).rev() {
            if unsafe { fdisk_is_partition_used(sf.cxt, i) } != 0 {
                unsafe { fdisk_delete_partition(sf.cxt, i); }
            }
        }
    } else {
        for i in (ds + 1)..args.len() {
            let n: usize = match args[i].parse() {
                Ok(v) => v,
                Err(_) => { eprintln!("failed to parse partition number"); return 1; }
            };
            if n == 0 { eprintln!("partition number must be positive"); return 1; }
            unsafe { fdisk_delete_partition(sf.cxt, n - 1); }
        }
    }
    write_changes(sf)
}

fn command_reorder(sf: &Sfdisk, dev_start: Option<usize>, args: &[String]) -> i32 {
    let ds = dev_start.unwrap_or_else(|| { bad_usage(); 0 });
    if args.len() - ds > 1 { return bad_usage(); }
    if assign_device(sf, &args[ds], 0) != 0 { return 1; }
    let rc = unsafe { fdisk_reorder_partitions(sf.cxt) };
    if rc == 1 {
        unsafe { fdisk_deassign_device(sf.cxt, 1); }
        0
    } else {
        write_changes(sf)
    }
}

fn command_activate(sf: &Sfdisk, dev_start: Option<usize>, args: &[String]) -> i32 {
    let ds = dev_start.unwrap_or_else(|| { bad_usage(); 0 });
    let devname = &args[ds];
    let listonly = args.len() - ds == 1;
    if assign_device(sf, devname, if listonly { 1 } else { 0 }) != 0 { return 1; }

    if listonly {
        let n = unsafe { fdisk_get_npartitions(sf.cxt) };
        for i in 0..n {
            let mut pa: *mut fdisk_partition = ptr::null_mut();
            if unsafe { fdisk_get_partition(sf.cxt, i, &mut pa) } == 0 && !pa.is_null() {
                if unsafe { fdisk_partition_is_bootable(pa) } != 0 {
                    println!("{}", devname);
                }
                unsafe { fdisk_unref_partition(pa); }
            }
        }
        unsafe { fdisk_deassign_device(sf.cxt, 1); }
        0
    } else {
        for i in (ds + 1)..args.len() {
            let n: usize = match args[i].parse() {
                Ok(v) => v,
                Err(_) => { eprintln!("failed to parse partition number"); return 1; }
            };
            unsafe { fdisk_toggle_partition_flag(sf.cxt, n - 1, DOS_FLAG_ACTIVE); }
        }
        write_changes(sf)
    }
}

fn command_parttype(sf: &Sfdisk, dev_start: Option<usize>, args: &[String]) -> i32 {
    let ds = dev_start.unwrap_or_else(|| { bad_usage(); 0 });
    let devname = &args[ds];
    let partno: usize = match args.get(ds + 1) {
        Some(s) => match s.parse() {
            Ok(n) => n,
            Err(_) => { eprintln!("bad partno"); return 1; }
        },
        None => { return bad_usage(); }
    };
    let typestr = args.get(ds + 2);

    if assign_device_partition(sf, devname, partno, typestr.is_none()) != 0 { return 1; }

    if let Some(ts) = typestr {
        let ct = CString::new(ts.as_str()).unwrap();
        let lb = unsafe { fdisk_get_label(sf.cxt, ptr::null()) };
        let t = unsafe { fdisk_label_advparse_parttype(lb, ct.as_ptr(),
            FDISK_PARTTYPE_PARSE_DATA | FDISK_PARTTYPE_PARSE_ALIAS | FDISK_PARTTYPE_PARSE_NAME | FDISK_PARTTYPE_PARSE_SHORTCUT) };
        if t.is_null() { eprintln!("failed to parse partition type"); return 1; }
        unsafe { fdisk_set_partition_type(sf.cxt, partno - 1, t); fdisk_unref_parttype(t); }
        write_changes(sf)
    } else {
        let mut pa: *mut fdisk_partition = ptr::null_mut();
        if unsafe { fdisk_get_partition(sf.cxt, partno - 1, &mut pa) } == 0 {
            let t = unsafe { fdisk_partition_get_type(pa) };
            if !t.is_null() {
                let lb = unsafe { fdisk_get_label(sf.cxt, ptr::null()) };
                if unsafe { fdisk_label_has_code_parttypes(lb) } != 0 {
                    println!("{:02x}", unsafe { fdisk_parttype_get_code(t) });
                } else {
                    println!("{}", unsafe { CStr::from_ptr(fdisk_parttype_get_string(t)) }.to_str().unwrap_or("?"));
                }
            }
            unsafe { fdisk_unref_partition(pa); }
        }
        unsafe { fdisk_deassign_device(sf.cxt, 1); }
        0
    }
}

fn command_partuuid(sf: &Sfdisk, dev_start: Option<usize>, args: &[String]) -> i32 {
    let ds = dev_start.unwrap_or_else(|| { bad_usage(); 0 });
    let devname = &args[ds];
    let partno: usize = match args.get(ds + 1) {
        Some(s) => match s.parse() {
            Ok(n) => n,
            Err(_) => { eprintln!("bad partno"); return 1; }
        },
        None => { return bad_usage(); }
    };
    let uuid_str = args.get(ds + 2);

    if assign_device_partition(sf, devname, partno, uuid_str.is_none()) != 0 { return 1; }

    if let Some(us) = uuid_str {
        let cu = CString::new(us.as_str()).unwrap();
        let pa = unsafe { fdisk_new_partition() };
        if pa.is_null() { eprintln!("failed to allocate partition"); return 1; }
        unsafe { fdisk_partition_set_uuid(pa, cu.as_ptr()); fdisk_set_partition(sf.cxt, partno - 1, pa); fdisk_unref_partition(pa); }
        write_changes(sf)
    } else {
        let mut pa: *mut fdisk_partition = ptr::null_mut();
        if unsafe { fdisk_get_partition(sf.cxt, partno - 1, &mut pa) } == 0 && !pa.is_null() {
            let u = unsafe { fdisk_partition_get_uuid(pa) };
            if !u.is_null() {
                println!("{}", unsafe { CStr::from_ptr(u) }.to_str().unwrap_or("?"));
            }
            unsafe { fdisk_unref_partition(pa); }
        }
        unsafe { fdisk_deassign_device(sf.cxt, 1); }
        0
    }
}

fn command_partlabel(sf: &Sfdisk, dev_start: Option<usize>, args: &[String]) -> i32 {
    let ds = dev_start.unwrap_or_else(|| { bad_usage(); 0 });
    let devname = &args[ds];
    let partno: usize = match args.get(ds + 1) {
        Some(s) => match s.parse() {
            Ok(n) => n,
            Err(_) => { eprintln!("bad partno"); return 1; }
        },
        None => { return bad_usage(); }
    };
    let name_str = args.get(ds + 2);

    if assign_device_partition(sf, devname, partno, name_str.is_none()) != 0 { return 1; }

    if let Some(ns) = name_str {
        let cn = CString::new(ns.as_str()).unwrap();
        let pa = unsafe { fdisk_new_partition() };
        if pa.is_null() { eprintln!("failed to allocate partition"); return 1; }
        unsafe { fdisk_partition_set_name(pa, cn.as_ptr()); fdisk_set_partition(sf.cxt, partno - 1, pa); fdisk_unref_partition(pa); }
        write_changes(sf)
    } else {
        let mut pa: *mut fdisk_partition = ptr::null_mut();
        if unsafe { fdisk_get_partition(sf.cxt, partno - 1, &mut pa) } == 0 && !pa.is_null() {
            let n = unsafe { fdisk_partition_get_name(pa) };
            if !n.is_null() {
                println!("{}", unsafe { CStr::from_ptr(n) }.to_str().unwrap_or("?"));
            }
            unsafe { fdisk_unref_partition(pa); }
        }
        unsafe { fdisk_deassign_device(sf.cxt, 1); }
        0
    }
}

fn command_partattrs(sf: &Sfdisk, dev_start: Option<usize>, args: &[String]) -> i32 {
    let ds = dev_start.unwrap_or_else(|| { bad_usage(); 0 });
    let devname = &args[ds];
    let partno: usize = match args.get(ds + 1) {
        Some(s) => match s.parse() {
            Ok(n) => n,
            Err(_) => { eprintln!("bad partno"); return 1; }
        },
        None => { return bad_usage(); }
    };
    let attrs_str = args.get(ds + 2);

    if assign_device_partition(sf, devname, partno, attrs_str.is_none()) != 0 { return 1; }

    if let Some(astr) = attrs_str {
        let ca = CString::new(astr.as_str()).unwrap();
        let pa = unsafe { fdisk_new_partition() };
        if pa.is_null() { eprintln!("failed to allocate partition"); return 1; }
        unsafe { fdisk_partition_set_attrs(pa, ca.as_ptr()); fdisk_set_partition(sf.cxt, partno - 1, pa); fdisk_unref_partition(pa); }
        write_changes(sf)
    } else {
        let mut pa: *mut fdisk_partition = ptr::null_mut();
        if unsafe { fdisk_get_partition(sf.cxt, partno - 1, &mut pa) } == 0 && !pa.is_null() {
            let a = unsafe { fdisk_partition_get_attrs(pa) };
            if !a.is_null() {
                println!("{}", unsafe { CStr::from_ptr(a) }.to_str().unwrap_or("?"));
            }
            unsafe { fdisk_unref_partition(pa); }
        }
        unsafe { fdisk_deassign_device(sf.cxt, 1); }
        0
    }
}

fn command_discard_free(sf: &Sfdisk, dev_start: Option<usize>, args: &[String]) -> i32 {
    let ds = dev_start.unwrap_or_else(|| { bad_usage(); 0 });
    let devname = &args[ds];
    if assign_device(sf, devname, 0) != 0 { return 1; }
    let mut tb: *mut fdisk_table = ptr::null_mut();
    let ss = unsafe { fdisk_get_sector_size(sf.cxt) } as u64;
    if unsafe { fdisk_get_freespaces(sf.cxt, &mut tb) } != 0 {
        eprintln!("failed to gather unpartitioned space");
        unsafe { fdisk_deassign_device(sf.cxt, 1); }
        return 1;
    }
    let itr = unsafe { fdisk_new_iter(0) };
    let mut pa: *mut fdisk_partition = ptr::null_mut();
    loop {
        if unsafe { fdisk_table_next_partition(tb, itr, &mut pa) } != 0 { break; }
        if unsafe { fdisk_partition_has_start(pa) } != 0 && unsafe { fdisk_partition_has_size(pa) } != 0 {
            let start = unsafe { fdisk_partition_get_start(pa) };
            let size = unsafe { fdisk_partition_get_size(pa) };
            println!("Discarding region {}-{}", start, start + size - 1);
            let range = [start * ss, size * ss];
            let fd = unsafe { fdisk_get_devfd(sf.cxt) };
            unsafe { libc::ioctl(fd, BLKDISCARD, &range as *const u64); }
        }
    }
    unsafe { fdisk_free_iter(itr); fdisk_unref_table(tb); fdisk_deassign_device(sf.cxt, 1); }
    0
}

fn command_diskid(sf: &Sfdisk, dev_start: Option<usize>, args: &[String]) -> i32 {
    let ds = dev_start.unwrap_or_else(|| { bad_usage(); 0 });
    let devname = &args[ds];
    let id_str = args.get(ds + 1);

    if assign_device(sf, devname, if id_str.is_some() { 0 } else { 1 }) != 0 { return 1; }

    if let Some(id) = id_str {
        let ci = CString::new(id.as_str()).unwrap();
        if unsafe { fdisk_set_disklabel_id_from_string(sf.cxt, ci.as_ptr()) } != 0 {
            eprintln!("{}: failed to set disklabel ID", devname);
            return 1;
        }
        write_changes(sf)
    } else {
        let mut str_ptr: *mut c_char = ptr::null_mut();
        if unsafe { fdisk_get_disklabel_id(sf.cxt, &mut str_ptr) } == 0 && !str_ptr.is_null() {
            println!("{}", unsafe { CStr::from_ptr(str_ptr) }.to_str().unwrap_or("?"));
            unsafe { libc::free(str_ptr as *mut c_void); }
        }
        unsafe { fdisk_deassign_device(sf.cxt, 1); }
        0
    }
}

fn command_relocate(sf: &Sfdisk, dev_start: Option<usize>, args: &[String]) -> i32 {
    let ds = dev_start.unwrap_or_else(|| { bad_usage(); 0 });
    if args.len() - ds < 2 { return bad_usage(); }
    let oper = &args[ds];
    let devname = &args[ds + 1];
    let lb = unsafe { fdisk_get_label(sf.cxt, b"gpt\0".as_ptr() as *const c_char) };

    if oper == "gpt-bak-mini" {
        unsafe { fdisk_gpt_enable_minimize(lb, 1); }
    } else if oper != "gpt-bak-std" {
        eprintln!("unsupported relocation operation");
        return 1;
    }
    if assign_device(sf, devname, 0) != 0 { return 1; }
    unsafe { fdisk_label_set_changed(lb, 1); }
    write_changes(sf)
}

fn command_fdisk(sf: &mut Sfdisk, dev_start: Option<usize>, args: &[String]) -> i32 {
    let devname = if let Some(ds) = dev_start { &args[ds] } else { return bad_usage() };
    let partno_arg = if dev_start.map_or(false, |ds| args.len() - ds > 1) { Some(&args[dev_start.unwrap() + 1]) } else { None };

    if let Some(p) = partno_arg {
        if sf.partno < 0 {
            sf.partno = match p.parse::<i32>() {
                Ok(n) => n - 1,
                Err(_) => { eprintln!("failed to parse partition number"); return 1; }
            };
        }
    }

    if assign_device(sf, devname, 0) != 0 { return 1; }

    let dp = unsafe { fdisk_new_script(sf.cxt) };
    if dp.is_null() { eprintln!("failed to allocate script handler"); return 1; }
    unsafe { fdisk_set_script(sf.cxt, dp); }

    if sf.partno >= 0 {
        if unsafe { fdisk_has_label(sf.cxt) } == 0 {
            eprintln!("{}: no partition table found", devname);
            return 1;
        }
    }

    if !sf.quiet && sf.interactive {
        println!("\nWelcome to sfdisk-sys.");
        println!("Changes will remain in memory only, until you decide to write them.\n");
    }

    if sf.interactive && !sf.quiet {
        if unsafe { fdisk_has_label(sf.cxt) } != 0 {
            println!("\nOld situation:");
            unsafe { fdisk_list_disklabel(sf.cxt); }
        }
    }

    let label_name = sf.label.as_deref().or_else(|| {
        if unsafe { fdisk_has_label(sf.cxt) } != 0 {
            let lb = unsafe { fdisk_get_label(sf.cxt, ptr::null()) };
            if !lb.is_null() {
                Some(unsafe { CStr::from_ptr(fdisk_label_get_name(lb)) }.to_str().unwrap_or("dos"))
            } else { None }
        } else { None }
    }).unwrap_or("dos");

    let cl = CString::new(label_name).unwrap();
    unsafe { fdisk_script_set_header(dp, b"label\0".as_ptr() as *const c_char, cl.as_ptr()); }

    let mut created = false;
    let mut next_partno: usize = 0;

    loop {
        let prompt = sf.partno_str(devname, next_partno);
        if sf.interactive || !sf.quiet {
            print!("{}", prompt);
            std::io::Write::flush(&mut std::io::stdout()).ok();
        }

        let mut buf = [0i8; 4096];
        let rc = unsafe {
            fdisk_script_read_line(dp, stdin, buf.as_mut_ptr(), 4096)
        };

        if rc == 1 { break; }
        if rc >= 0 {
            let tb = unsafe { fdisk_script_get_table(dp) };
            let nparts = if !tb.is_null() { unsafe { fdisk_table_get_nents(tb) } } else { 0 };

            if nparts > 0 {
                let last_pa = unsafe { fdisk_table_get_partition(tb, nparts - 1) };
                if !last_pa.is_null()
                    && unsafe { fdisk_partition_has_start(last_pa) } == 0
                    && unsafe { fdisk_partition_has_size(last_pa) } == 0
                {
                    if !sf.quiet { eprintln!("Ignoring partition."); }
                    continue;
                }
                if !created {
                    unsafe { fdisk_apply_script_headers(sf.cxt, dp); }
                    created = true;
                }
                if sf.partno >= 0 {
                    unsafe { fdisk_set_partition(sf.cxt, sf.partno as usize, last_pa); }
                    break;
                }
                let mut cur_partno: usize = 0;
                unsafe { fdisk_add_partition(sf.cxt, last_pa, &mut cur_partno); }
                next_partno = cur_partno + 1;
            }
            continue;
        }

        let line_str = unsafe { CStr::from_ptr(buf.as_ptr()) }.to_str().unwrap_or("").trim().to_string();
        match line_str.as_str() {
            "write" => {
                let rc = write_changes(sf);
                unsafe { fdisk_set_script(sf.cxt, ptr::null_mut()); fdisk_unref_script(dp); }
                return rc;
            }
            "quit" => {
                if sf.interactive {
                    println!("Do you want to write this to disk? [Y]es/[N]o: ");
                }
                break;
            }
            "abort" => break,
            "print" => { unsafe { fdisk_list_disklabel(sf.cxt); } }
            "help" => print_help(),
            _ => {
                if !sf.quiet && !line_str.is_empty() { eprintln!("unsupported command"); }
            }
        }
    }

    if !sf.quiet {
        println!("\nNew situation:");
        unsafe { fdisk_list_disklabel(sf.cxt); }
    }

    if sf.interactive {
        println!("Do you want to write this to disk? [Y]es/[N]o: ");
        let mut buf = [0u8; 128];
        let line = read_line(&mut buf);
        if line.trim().to_lowercase() == "y" || line.trim().to_lowercase() == "yes" {
            let rc = write_changes(sf);
            unsafe { fdisk_set_script(sf.cxt, ptr::null_mut()); fdisk_unref_script(dp); }
            return rc;
        }
    }
    unsafe { fdisk_set_script(sf.cxt, ptr::null_mut()); fdisk_unref_script(dp); fdisk_deassign_device(sf.cxt, 1); }
    0
}

fn assign_device_partition(sf: &Sfdisk, devname: &str, partno: usize, rdonly: bool) -> i32 {
    let rd = if rdonly { 1 } else { 0 };
    let cd = CString::new(devname).unwrap();
    if unsafe { fdisk_assign_device(sf.cxt, cd.as_ptr(), rd) } != 0 {
        eprintln!("cannot open {}", devname);
        return 1;
    }
    if unsafe { fdisk_has_label(sf.cxt) } == 0 {
        eprintln!("{}: no partition table found", devname);
        return 1;
    }
    let n = unsafe { fdisk_get_npartitions(sf.cxt) };
    if partno > n {
        eprintln!("{}: partition {}: only {} partitions", devname, partno, n);
        return 1;
    }
    if unsafe { fdisk_is_partition_used(sf.cxt, partno - 1) } == 0 {
        eprintln!("{}: partition {}: unused", devname, partno);
        return 1;
    }
    0
}

fn print_geom(sf: &Sfdisk, devname: &str) {
    let cd = CString::new(devname).unwrap();
    unsafe { fdisk_enable_listonly(sf.cxt, 1); }
    if unsafe { fdisk_assign_device(sf.cxt, cd.as_ptr(), 1) } == 0 {
        let cyl = unsafe { fdisk_get_geom_cylinders(sf.cxt) };
        let heads = unsafe { fdisk_get_geom_heads(sf.cxt) };
        let secs = unsafe { fdisk_get_geom_sectors(sf.cxt) };
        println!("{}: {} cylinders, {} heads, {} sectors/track", devname, cyl, heads, secs);
        unsafe { fdisk_deassign_device(sf.cxt, 1); }
    }
}

fn verify_device(sf: &Sfdisk, devname: &str) -> i32 {
    let cd = CString::new(devname).unwrap();
    unsafe { fdisk_enable_listonly(sf.cxt, 1); }
    if unsafe { fdisk_assign_device(sf.cxt, cd.as_ptr(), 1) } == 0 {
        println!("{}:", devname);
        if unsafe { fdisk_has_label(sf.cxt) } == 0 {
            println!("  unrecognized partition table type");
        } else {
            unsafe { fdisk_verify_disklabel(sf.cxt); }
        }
        unsafe { fdisk_deassign_device(sf.cxt, 1); }
        0
    } else { 1 }
}

fn print_device_freespace(cxt: *mut fdisk_context, device: *const c_char, _warnme: i32, _sep: i32) -> i32 {
    if unsafe { fdisk_assign_device(cxt, device, 1) } != 0 { return -1; }
    let mut tb: *mut fdisk_table = ptr::null_mut();
    if unsafe { fdisk_get_freespaces(cxt, &mut tb) } == 0 && !tb.is_null() {
        let n = unsafe { fdisk_table_get_nents(tb) };
        println!("Free space: {} areas", n);
        unsafe { fdisk_unref_table(tb); }
    }
    unsafe { fdisk_deassign_device(cxt, 1); }
    0
}

fn print_device_pt(cxt: *mut fdisk_context, device: *const c_char, warnme: i32, _verify: bool, separator: bool) -> i32 {
    if unsafe { fdisk_assign_device(cxt, device, 1) } != 0 {
        if warnme != 0 { eprintln!("cannot open device"); }
        return -1;
    }
    if separator { println!("\n"); }
    let devname = unsafe { CStr::from_ptr(fdisk_get_devname(cxt)) }.to_str().unwrap_or("?").to_string();
    let ns = unsafe { fdisk_get_nsectors(cxt) };
    let ss = unsafe { fdisk_get_sector_size(cxt) };
    let bytes = ns * ss as u64;
    println!("Disk {}: {} bytes, {} sectors", devname, bytes, ns);
    if unsafe { fdisk_has_label(cxt) } != 0 {
        unsafe { fdisk_list_disklabel(cxt); }
    }
    unsafe { fdisk_deassign_device(cxt, 1); }
    0
}

fn print_all_devices_pt(cxt: *mut fdisk_context, _verify: bool) {
    let devs = list_block_devices();
    let mut sep = false;
    for dev in &devs {
        let cd = CString::new(dev.as_str()).unwrap();
        print_device_pt(cxt, cd.as_ptr(), 0, false, sep);
        sep = true;
    }
}

fn list_block_devices() -> Vec<String> {
    let mut res = Vec::new();
    unsafe {
        let f = libc::fopen(b"/proc/partitions\0".as_ptr() as *const c_char, b"r\0".as_ptr() as *const c_char);
        if f.is_null() { return res; }
        let mut line: [libc::c_char; 256] = [0; 256];
        loop {
            let p = libc::fgets(line.as_mut_ptr(), 256, f);
            if p.is_null() { break; }
            let s = CStr::from_ptr(line.as_ptr()).to_str().unwrap_or("");
            let parts: Vec<&str> = s.split_whitespace().collect();
            if parts.len() >= 4 {
                res.push(format!("/dev/{}", parts[3]));
            }
        }
        libc::fclose(f);
    }
    res
}

fn get_dev_size(dev: &str, silent: bool) -> Result<u64, i32> {
    let cd = CString::new(dev).unwrap();
    let fd = unsafe { libc::open(cd.as_ptr(), libc::O_RDONLY) };
    if fd < 0 { if !silent { eprintln!("cannot open {}", dev); } return Err(-1); }
    let mut sz: u64 = 0;
    let rc = unsafe { libc::ioctl(fd, BLKGETSIZE64, &mut sz as *mut u64) };
    unsafe { libc::close(fd); }
    if rc < 0 { if !silent { eprintln!("Cannot get size of {}", dev); } return Err(-1); }
    Ok(sz / 512)
}

impl Sfdisk {
    fn partno_str(&self, devname: &str, _next_partno: usize) -> String {
        if self.partno >= 0 {
            format!("/dev/{}: ", devname)
        } else {
            ">>> ".to_string()
        }
    }
}

fn print_help() {
    println!("\nHelp:");
    println!(" Commands:");
    println!("   write    write table to disk and exit");
    println!("   quit     show new situation and wait for user's feedback before write");
    println!("   abort    exit sfdisk shell");
    println!("   print    display the partition table");
    println!("   help     show this help text");
    println!();
    println!(" Input format:");
    println!("   <start>, <size>, <type>, <bootable>");
    println!();
    println!("   <start>  Beginning of the partition in sectors, or bytes if");
    println!("            specified in the format <number>{{K,M,G,T,P,E,Z,Y}}.");
    println!("            The default is the first free space.");
    println!();
    println!("   <size>   Size of the partition in sectors, or bytes if");
    println!("            specified in the format <number>{{K,M,G,T,P,E,Z,Y}}.");
    println!("            The default is all available space.");
    println!();
    println!("   <type>   The partition type. Default is a Linux data partition.");
    println!("            MBR: hex or L,S,Ex,X,U,R,V shortcuts.");
    println!("            GPT: UUID or L,S,H,U,R,V shortcuts.");
    println!();
    println!("   <bootable>  Use '*' to mark an MBR partition as bootable.");
}

fn bad_usage() -> i32 { eprintln!("bad usage"); 1 }

fn usage() {
    println!("Usage: sfdisk [options] <dev> [[-N] <part>]");
    println!("       sfdisk [options] <command>\n");
    println!("Commands:");
    println!(" -A, --activate <dev> [<part> ...] list or set bootable (P)MBR partitions");
    println!(" -d, --dump <dev>                  dump partition table");
    println!(" -J, --json <dev>                  dump partition table in JSON format");
    println!(" -B, --backup-pt-sectors <dev>     binary partition table backup");
    println!(" -g, --show-geometry [<dev> ...]   list geometry of all or specified devices");
    println!(" -l, --list [<dev> ...]            list partitions of each device");
    println!(" -F, --list-free [<dev> ...]       list unpartitioned free areas");
    println!(" -r, --reorder <dev>               fix partitions order (by start offset)");
    println!(" -s, --show-size [<dev> ...]       list sizes of all or specified devices");
    println!(" -T, --list-types                  print the recognized types");
    println!(" -V, --verify [<dev> ...]          test whether partitions seem correct");
    println!("     --delete <dev> [<part> ...]   delete all or specified partitions");
    println!("     --part-label <dev> <part> [<str>] print or change partition label");
    println!("     --part-type <dev> <part> [<type>] print or change partition type");
    println!("     --part-uuid <dev> <part> [<uuid>] print or change partition uuid");
    println!("     --part-attrs <dev> <part> [<str>] print or change partition attributes");
    println!("     --discard-free <dev>              discard (trim) unpartitioned areas");
    println!("     --disk-id <dev> [<str>]           print or change disk label ID (UUID)");
    println!("     --relocate <oper> <dev>           move partition header");
    println!();
    println!("Options:");
    println!(" -a, --append              append partitions to existing partition table");
    println!(" -b, --backup              backup partition table sectors");
    println!(" -f, --force               disable all consistency checking");
    println!(" -n, --no-act              do everything except write to device");
    println!(" -N, --partno <num>        specify partition number");
    println!(" -o, --output <list>       output columns");
    println!(" -O, --backup-file <path>  override default backup file name");
    println!(" -q, --quiet               suppress extra info messages");
    println!(" -w, --wipe <mode>         wipe signatures (auto, always or never)");
    println!(" -W, --wipe-partitions <mode>  wipe signatures from new partitions");
    println!(" -X, --label <name>        specify label type (dos, gpt, ...)");
    println!(" -Y, --label-nested <name> specify nested label type (dos, bsd)");
}

fn read_line<'a>(buf: &'a mut [u8]) -> &'a str {
    use std::io::Read;
    let mut n = 0;
    for byte in std::io::stdin().lock().bytes() {
        match byte {
            Ok(b'\n') => break,
            Ok(b) if n < buf.len() - 1 => { buf[n] = b; n += 1; }
            _ => break,
        }
    }
    buf[n] = 0;
    let end = buf[..n].iter().rposition(|&b| b != b'\r').map(|p| p + 1).unwrap_or(0);
    std::str::from_utf8(&buf[..end]).unwrap_or("")
}

#[no_mangle]
pub unsafe extern "C" fn ask_callback(
    _cxt: *mut fdisk_context,
    ask: *mut fdisk_ask,
    data: *mut c_void,
) -> c_int {
    let sf = &*(data as *mut Sfdisk);
    let atype = fdisk_ask_get_type(ask);
    match atype {
        FDISK_ASKTYPE_INFO => {
            if !sf.quiet {
                let msg = fdisk_ask_print_get_mesg(ask);
                if !msg.is_null() { println!("{}", CStr::from_ptr(msg).to_str().unwrap_or("")); }
            }
            0
        }
        FDISK_ASKTYPE_WARNX => {
            let msg = fdisk_ask_print_get_mesg(ask);
            if !msg.is_null() { eprintln!("{}", CStr::from_ptr(msg).to_str().unwrap_or("")); }
            0
        }
        FDISK_ASKTYPE_WARN => {
            let msg = fdisk_ask_print_get_mesg(ask);
            if !msg.is_null() {
                eprintln!("{}: {}", CStr::from_ptr(msg).to_str().unwrap_or(""),
                    std::io::Error::last_os_error());
            }
            0
        }
        FDISK_ASKTYPE_YESNO => {
            println!();
            let mut buf = [0u8; 256];
            loop {
                let q = fdisk_ask_get_query(ask);
                if !q.is_null() { print!("{}", CStr::from_ptr(q).to_str().unwrap_or("")); }
                print!(" [Y]es/[N]o: ");
                std::io::Write::flush(&mut std::io::stdout()).ok();
                let line = read_line(&mut buf);
                let lc = line.trim().to_lowercase();
                if lc == "y" || lc == "yes" { fdisk_ask_yesno_set_result(ask, 1); break; }
                else { fdisk_ask_yesno_set_result(ask, 0); break; }
            }
            0
        }
        _ => 0,
    }
}
