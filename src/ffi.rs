#![allow(non_camel_case_types, non_snake_case, dead_code)]

use std::os::raw::{c_char, c_int, c_uint, c_ulong, c_void};

pub const FDISK_SIZEUNIT_BYTES: c_int = 2;

pub type fdisk_sector_t = u64;

#[repr(C)]
pub struct fdisk_context { _private: [u8; 0] }
#[repr(C)]
pub struct fdisk_label { _private: [u8; 0] }
#[repr(C)]
pub struct fdisk_ask { _private: [u8; 0] }
#[repr(C)]
pub struct fdisk_partition { _private: [u8; 0] }
#[repr(C)]
pub struct fdisk_table { _private: [u8; 0] }
#[repr(C)]
pub struct fdisk_iter { _private: [u8; 0] }
#[repr(C)]
pub struct fdisk_parttype { _private: [u8; 0] }
#[repr(C)]
pub struct fdisk_script { _private: [u8; 0] }
#[repr(C)]
pub struct fdisk_field { _private: [u8; 0] }

pub type fdisk_ask_callback =
    unsafe extern "C" fn(*mut fdisk_context, *mut fdisk_ask, *mut c_void) -> c_int;

extern "C" {
    pub fn fdisk_init_debug(mask: c_int);
    pub fn fdisk_new_context() -> *mut fdisk_context;
    pub fn fdisk_unref_context(cxt: *mut fdisk_context);
    pub fn fdisk_set_ask(cxt: *mut fdisk_context, cb: Option<fdisk_ask_callback>, data: *mut c_void);

    pub fn fdisk_assign_device(cxt: *mut fdisk_context, devname: *const c_char, readonly: c_int) -> c_int;
    pub fn fdisk_deassign_device(cxt: *mut fdisk_context, close: c_int);

    pub fn fdisk_is_readonly(cxt: *mut fdisk_context) -> c_int;
    pub fn fdisk_has_label(cxt: *mut fdisk_context) -> c_int;
    pub fn fdisk_has_user_device_properties(cxt: *mut fdisk_context) -> c_int;
    pub fn fdisk_device_is_used(cxt: *mut fdisk_context) -> c_int;
    pub fn fdisk_get_collision(cxt: *mut fdisk_context) -> *const c_char;
    pub fn fdisk_is_ptcollision(cxt: *mut fdisk_context) -> c_int;
    pub fn fdisk_is_collision_area(cxt: *mut fdisk_context, offset: u64, size: usize) -> c_int;

    pub fn fdisk_get_devname(cxt: *mut fdisk_context) -> *const c_char;
    pub fn fdisk_get_devfd(cxt: *mut fdisk_context) -> c_int;
    pub fn fdisk_get_npartitions(cxt: *mut fdisk_context) -> usize;
    pub fn fdisk_get_nsectors(cxt: *mut fdisk_context) -> u64;
    pub fn fdisk_get_sector_size(cxt: *mut fdisk_context) -> c_ulong;
    pub fn fdisk_get_physector_size(cxt: *mut fdisk_context) -> c_ulong;
    pub fn fdisk_get_geom_heads(cxt: *mut fdisk_context) -> c_uint;
    pub fn fdisk_get_geom_sectors(cxt: *mut fdisk_context) -> u64;
    pub fn fdisk_get_geom_cylinders(cxt: *mut fdisk_context) -> u64;
    pub fn fdisk_get_alignment_offset(cxt: *mut fdisk_context) -> c_ulong;
    pub fn fdisk_get_minimal_iosize(cxt: *mut fdisk_context) -> c_ulong;
    pub fn fdisk_get_optimal_iosize(cxt: *mut fdisk_context) -> c_ulong;
    pub fn fdisk_get_devmodel(cxt: *mut fdisk_context) -> *const c_char;
    pub fn fdisk_get_disklabel_id(cxt: *mut fdisk_context, id: *mut *mut c_char) -> c_int;
    pub fn fdisk_get_unit(cxt: *mut fdisk_context, plural: c_int) -> *const c_char;
    pub fn fdisk_get_units_per_sector(cxt: *mut fdisk_context) -> c_uint;

    pub fn fdisk_enable_listonly(cxt: *mut fdisk_context, enable: c_int);
    pub fn fdisk_enable_details(cxt: *mut fdisk_context, enable: c_int);
    pub fn fdisk_enable_bootbits_protection(cxt: *mut fdisk_context, enable: c_int);
    pub fn fdisk_enable_wipe(cxt: *mut fdisk_context, enable: c_int);
    pub fn fdisk_save_user_sector_size(cxt: *mut fdisk_context, logical: usize, physical: usize);
    pub fn fdisk_set_size_unit(cxt: *mut fdisk_context, unit: c_int);

    pub fn fdisk_get_label(cxt: *mut fdisk_context, name: *const c_char) -> *mut fdisk_label;
    pub fn fdisk_next_label(cxt: *mut fdisk_context, lb: *mut *mut fdisk_label) -> c_int;
    pub fn fdisk_label_set_disabled(lb: *mut fdisk_label, disabled: c_int);
    pub fn fdisk_label_get_name(lb: *mut fdisk_label) -> *const c_char;
    pub fn fdisk_label_get_nparttypes(lb: *mut fdisk_label) -> usize;
    pub fn fdisk_label_get_parttype(lb: *mut fdisk_label, n: usize) -> *const fdisk_parttype;
    pub fn fdisk_label_has_code_parttypes(lb: *mut fdisk_label) -> c_int;
    pub fn fdisk_label_has_parttypes_shortcuts(lb: *mut fdisk_label) -> c_int;
    pub fn fdisk_label_advparse_parttype(lb: *mut fdisk_label, s: *const c_char, flags: c_int) -> *mut fdisk_parttype;

    pub fn fdisk_create_disklabel(cxt: *mut fdisk_context, name: *const c_char) -> c_int;
    pub fn fdisk_list_disklabel(cxt: *mut fdisk_context);
    pub fn fdisk_verify_disklabel(cxt: *mut fdisk_context) -> c_int;
    pub fn fdisk_write_disklabel(cxt: *mut fdisk_context) -> c_int;
    pub fn fdisk_reread_partition_table(cxt: *mut fdisk_context) -> c_int;
    pub fn fdisk_reread_changes(cxt: *mut fdisk_context, tb: *mut fdisk_table) -> c_int;
    pub fn fdisk_reorder_partitions(cxt: *mut fdisk_context) -> c_int;
    pub fn fdisk_set_disklabel_id(cxt: *mut fdisk_context) -> c_int;
    pub fn fdisk_set_disklabel_id_from_string(cxt: *mut fdisk_context, id: *const c_char) -> c_int;
    pub fn fdisk_override_geometry(cxt: *mut fdisk_context, cylinders: u64, heads: u64, sectors: u64);

    pub fn fdisk_get_partitions(cxt: *mut fdisk_context, tb: *mut *mut fdisk_table) -> c_int;
    pub fn fdisk_table_get_nents(tb: *mut fdisk_table) -> usize;
    pub fn fdisk_table_get_partition_by_partno(tb: *mut fdisk_table, partno: usize) -> *mut fdisk_partition;
    pub fn fdisk_table_get_partition(tb: *mut fdisk_table, idx: usize) -> *mut fdisk_partition;
    pub fn fdisk_table_next_partition(tb: *mut fdisk_table, itr: *mut fdisk_iter, pa: *mut *mut fdisk_partition) -> c_int;
    pub fn fdisk_table_remove_partition(tb: *mut fdisk_table, pa: *mut fdisk_partition);
    pub fn fdisk_unref_table(tb: *mut fdisk_table);
    pub fn fdisk_new_iter(dir: c_int) -> *mut fdisk_iter;
    pub fn fdisk_free_iter(itr: *mut fdisk_iter);

    pub fn fdisk_new_partition() -> *mut fdisk_partition;
    pub fn fdisk_unref_partition(pa: *mut fdisk_partition);
    pub fn fdisk_ref_partition(pa: *mut fdisk_partition);
    pub fn fdisk_partition_get_partno(pa: *mut fdisk_partition) -> usize;
    pub fn fdisk_partition_has_start(pa: *mut fdisk_partition) -> c_int;
    pub fn fdisk_partition_has_size(pa: *mut fdisk_partition) -> c_int;
    pub fn fdisk_partition_get_start(pa: *mut fdisk_partition) -> fdisk_sector_t;
    pub fn fdisk_partition_get_size(pa: *mut fdisk_partition) -> fdisk_sector_t;
    pub fn fdisk_partition_get_type(pa: *mut fdisk_partition) -> *mut fdisk_parttype;
    pub fn fdisk_partition_get_uuid(pa: *mut fdisk_partition) -> *const c_char;
    pub fn fdisk_partition_get_name(pa: *mut fdisk_partition) -> *const c_char;
    pub fn fdisk_partition_get_attrs(pa: *mut fdisk_partition) -> *const c_char;
    pub fn fdisk_partition_is_used(pa: *mut fdisk_partition) -> c_int;
    pub fn fdisk_partition_is_container(pa: *mut fdisk_partition) -> c_int;
    pub fn fdisk_partition_is_bootable(pa: *mut fdisk_partition) -> c_int;
    pub fn fdisk_partition_set_uuid(pa: *mut fdisk_partition, uuid: *const c_char) -> c_int;
    pub fn fdisk_partition_set_name(pa: *mut fdisk_partition, name: *const c_char) -> c_int;
    pub fn fdisk_partition_set_attrs(pa: *mut fdisk_partition, attrs: *const c_char) -> c_int;
    pub fn fdisk_partition_to_string(pa: *mut fdisk_partition, cxt: *mut fdisk_context, id: c_int, data: *mut *mut c_char) -> c_int;

    pub fn fdisk_get_freespaces(cxt: *mut fdisk_context, tb: *mut *mut fdisk_table) -> c_int;
    pub fn fdisk_add_partition(cxt: *mut fdisk_context, pa: *mut fdisk_partition, partno: *mut usize) -> c_int;
    pub fn fdisk_delete_partition(cxt: *mut fdisk_context, partno: usize) -> c_int;
    pub fn fdisk_set_partition(cxt: *mut fdisk_context, partno: usize, pa: *mut fdisk_partition) -> c_int;
    pub fn fdisk_get_partition(cxt: *mut fdisk_context, partno: usize, pa: *mut *mut fdisk_partition) -> c_int;
    pub fn fdisk_is_partition_used(cxt: *mut fdisk_context, partno: usize) -> c_int;
    pub fn fdisk_toggle_partition_flag(cxt: *mut fdisk_context, partno: usize, flag: c_ulong) -> c_int;
    pub fn fdisk_wipe_partition(cxt: *mut fdisk_context, partno: usize, enable: c_int) -> c_int;
    pub fn fdisk_set_partition_type(cxt: *mut fdisk_context, partno: usize, t: *mut fdisk_parttype) -> c_int;
    pub fn fdisk_gpt_enable_minimize(lb: *mut fdisk_label, enable: c_int);
    pub fn fdisk_label_set_changed(lb: *mut fdisk_label, changed: c_int);
    pub fn fdisk_gpt_is_hybrid(cxt: *mut fdisk_context) -> c_int;
    pub fn fdisk_new_nested_context(cxt: *mut fdisk_context, name: *const c_char) -> *mut fdisk_context;
    pub fn fdisk_get_parent(cxt: *mut fdisk_context) -> *mut fdisk_context;

    pub fn fdisk_script_get_table(dp: *mut fdisk_script) -> *mut fdisk_table;
    pub fn fdisk_new_script(cxt: *mut fdisk_context) -> *mut fdisk_script;
    pub fn fdisk_unref_script(dp: *mut fdisk_script);
    pub fn fdisk_script_read_context(dp: *mut fdisk_script, opt: *const c_void) -> c_int;
    pub fn fdisk_script_read_line(dp: *mut fdisk_script, f: *mut libc::FILE, buf: *mut c_char, bufsz: usize) -> c_int;
    pub fn fdisk_script_set_header(dp: *mut fdisk_script, name: *const c_char, val: *const c_char) -> c_int;
    pub fn fdisk_script_get_header(dp: *mut fdisk_script, name: *const c_char) -> *const c_char;
    pub fn fdisk_set_script(cxt: *mut fdisk_context, dp: *mut fdisk_script);
    pub fn fdisk_apply_script_headers(cxt: *mut fdisk_context, dp: *mut fdisk_script) -> c_int;
    pub fn fdisk_script_has_force_label(dp: *mut fdisk_script) -> c_int;
    pub fn fdisk_script_get_nlines(dp: *mut fdisk_script) -> usize;
    pub fn fdisk_script_set_userdata(dp: *mut fdisk_script, data: *mut c_void);
    pub fn fdisk_script_write_file(dp: *mut fdisk_script, f: *mut libc::FILE) -> c_int;
    pub fn fdisk_script_enable_json(dp: *mut fdisk_script, enable: c_int);
    pub fn fdisk_script_disable_devnames(dp: *mut fdisk_script, disable: c_int);
    pub fn fdisk_script_set_fgets(dp: *mut fdisk_script, fgets: Option<unsafe extern "C" fn(*mut fdisk_script, *mut c_char, usize, *mut libc::FILE) -> *mut c_char>);

    pub fn fdisk_parttype_get_name(t: *const fdisk_parttype) -> *const c_char;
    pub fn fdisk_parttype_get_code(t: *const fdisk_parttype) -> c_int;
    pub fn fdisk_parttype_get_string(t: *const fdisk_parttype) -> *const c_char;
    pub fn fdisk_unref_parttype(t: *mut fdisk_parttype);
    pub fn fdisk_partname(devname: *const c_char, partno: usize) -> *mut c_char;

    pub fn fdisk_locate_disklabel(cxt: *mut fdisk_context, n: c_int, name: *mut *const c_char, offset: *mut u64, size: *mut usize) -> c_int;

    pub fn fdisk_info(cxt: *mut fdisk_context, msg: *const c_char, ...);
    pub fn fdisk_warnx(cxt: *mut fdisk_context, msg: *const c_char, ...);
    pub fn fdisk_warn(cxt: *mut fdisk_context, msg: *const c_char, ...);
    pub fn fdisk_ask_yesno(cxt: *mut fdisk_context, query: *const c_char, res: *mut c_int) -> c_int;

    pub fn fdisk_ask_get_type(ask: *mut fdisk_ask) -> c_int;
    pub fn fdisk_ask_get_query(ask: *mut fdisk_ask) -> *const c_char;
    pub fn fdisk_ask_yesno_set_result(ask: *mut fdisk_ask, res: c_int);
    pub fn fdisk_ask_print_get_mesg(ask: *mut fdisk_ask) -> *const c_char;
    pub fn fdisk_ask_print_get_errno(ask: *mut fdisk_ask) -> c_int;
}

pub const FDISK_ASKTYPE_INFO: c_int = 4;
pub const FDISK_ASKTYPE_WARNX: c_int = 5;
pub const FDISK_ASKTYPE_WARN: c_int = 6;
pub const FDISK_ASKTYPE_YESNO: c_int = 7;

pub const FDISK_FIELD_DEVICE: c_int = 1;
pub const FDISK_FIELD_START: c_int = 2;
pub const FDISK_FIELD_END: c_int = 5;
pub const FDISK_FIELD_SIZE: c_int = 8;
pub const FDISK_FIELD_TYPE: c_int = 9;
pub const FDISK_FIELD_FSTYPE: c_int = 12;

pub const DOS_FLAG_ACTIVE: c_ulong = 1;

pub const FDISK_PARTTYPE_PARSE_DATA: c_int = 1;
pub const FDISK_PARTTYPE_PARSE_ALIAS: c_int = 2;
pub const FDISK_PARTTYPE_PARSE_NAME: c_int = 4;
pub const FDISK_PARTTYPE_PARSE_SHORTCUT: c_int = 8;

// These are weak symbols in musl's libc; libc crate doesn't expose them.
extern "C" {
    pub static mut stdin: *mut libc::FILE;
    pub static mut stdout: *mut libc::FILE;
}

// Not exposed by libc crate for musl target.
pub const BLKDISCARD: c_int = 0x1277;
pub const BLKGETSIZE64: c_int = 0x80081272u32 as i32;
