/*! Strings */
use crate::*;

#[inline(always)]
pub unsafe fn lean_alloc_string(size: usize, capacity: usize, len: usize) -> lean_obj_res {
    let o = lean_alloc_object(lean_usize_add_checked(
        core::mem::size_of::<lean_string_object>(),
        capacity,
    )) as *mut lean_string_object;
    lean_set_st_header(o as *mut _, LeanString as u32, 0);
    (raw_field!(o, lean_string_object, m_size) as *mut usize).write(size);
    (raw_field!(o, lean_string_object, m_capacity) as *mut usize).write(capacity);
    (raw_field!(o, lean_string_object, m_length) as *mut usize).write(len);
    o as *mut _
}

#[inline(always)]
pub unsafe fn lean_string_capacity(o: *mut lean_object) -> usize {
    *raw_field!(lean_to_string(o), lean_string_object, m_capacity)
}

#[inline(always)]
pub unsafe fn lean_string_byte_size(o: *mut lean_object) -> usize {
    core::mem::size_of::<lean_string_object>() + lean_string_capacity(o)
}

#[inline(always)]
pub unsafe fn lean_string_is_marked_linear(o: b_lean_obj_arg) -> bool {
    debug_assert!(lean_is_string(o));
    lean_is_marked_linear_core(o)
}

#[inline(always)]
pub unsafe fn lean_string_mark_linear_core(o: u_lean_obj_arg) {
    debug_assert!(lean_is_string(o));
    lean_mark_linear_core(o)
}

#[inline]
pub unsafe fn lean_string_ensure_exclusive(s: lean_obj_arg) -> lean_obj_res {
    if lean_is_exclusive(s) {
        s
    } else {
        lean_copy_string_nonlinear(s, lean_string_capacity(s))
    }
}

#[inline]
pub unsafe fn lean_string_mark_linear(s: lean_obj_arg) -> lean_obj_res {
    let r = lean_string_ensure_exclusive(s);
    lean_string_mark_linear_core(r);
    r
}

#[inline]
pub unsafe fn lean_string_propagate_mark(src: b_lean_obj_arg, dst: lean_obj_arg) -> lean_obj_res {
    if !lean_string_is_marked_linear(src) {
        dst
    } else {
        lean_string_mark_linear(dst)
    }
}

/** instance : inhabited char := ⟨'A'⟩ */
#[inline(always)]
pub fn lean_char_default_value() -> c_char {
    'A' as c_char
}

#[inline(always)]
pub unsafe fn lean_string_cstr(o: b_lean_obj_arg) -> *const u8 {
    debug_assert!(lean_is_string(o));
    raw_field!(lean_to_string(o), lean_string_object, m_data) as *const _
}

#[inline(always)]
pub unsafe fn lean_string_size(o: b_lean_obj_arg) -> usize {
    *raw_field!(lean_to_string(o), lean_string_object, m_size)
}

#[inline(always)]
pub unsafe fn lean_string_len(o: b_lean_obj_arg) -> usize {
    *raw_field!(lean_to_string(o), lean_string_object, m_length)
}

#[inline(always)]
pub unsafe fn lean_string_data_byte_size(o: *mut lean_object) -> usize {
    core::mem::size_of::<lean_string_object>() + lean_string_size(o)
}

#[inline(always)]
pub unsafe fn lean_string_length(o: b_lean_obj_arg) -> lean_obj_res {
    lean_box(lean_string_len(o))
}

#[inline]
pub unsafe fn lean_string_utf8_at_end(s: b_lean_obj_arg, i: b_lean_obj_arg) -> u8 {
    (!lean_is_scalar(i) || lean_unbox(i) >= lean_string_size(s) - 1) as u8
}

#[inline(always)]
pub unsafe fn lean_string_utf8_byte_size(s: b_lean_obj_arg) -> lean_obj_res {
    lean_box(lean_string_size(s) - 1)
}

#[inline]
pub unsafe fn lean_string_eq(s1: b_lean_obj_arg, s2: b_lean_obj_arg) -> bool {
    s1 == s2 || (lean_string_size(s1) == lean_string_size(s2) && lean_string_eq_cold(s1, s2))
}

#[inline(always)]
pub unsafe fn lean_string_ne(s1: b_lean_obj_arg, s2: b_lean_obj_arg) -> bool {
    !lean_string_eq(s1, s2)
}

#[inline(always)]
pub unsafe fn lean_string_dec_eq(s1: b_lean_obj_arg, s2: b_lean_obj_arg) -> u8 {
    lean_string_eq(s1, s2) as u8
}

#[inline(always)]
pub unsafe fn lean_string_dec_lt(s1: b_lean_obj_arg, s2: b_lean_obj_arg) -> u8 {
    lean_string_lt(s1, s2) as u8
}

#[inline(always)]
pub unsafe fn lean_string_utf8_get_fast(s: b_lean_obj_arg, i: b_lean_obj_arg) -> u32 {
    let st = lean_string_cstr(s);
    let idx = lean_unbox(i);
    let c = *st.add(idx);
    if c & 0x80 == 0 {
        c as u32
    } else {
        lean_string_utf8_get_fast_cold(st, idx, lean_string_size(s), c)
    }
}

#[inline(always)]
pub unsafe fn lean_string_get_byte_fast(s: b_lean_obj_arg, i: b_lean_obj_arg) -> u8 {
    let str = lean_string_cstr(s);
    let idx = lean_unbox(i);
    *str.add(idx)
}

#[inline(always)]
pub unsafe fn lean_string_uget_byte_fast(s: b_lean_obj_arg, i: usize) -> u8 {
    *lean_string_cstr(s).add(i)
}

#[inline(always)]
pub unsafe fn lean_string_utf8_next_fast(s: b_lean_obj_arg, i: b_lean_obj_arg) -> lean_obj_res {
    let s = lean_string_cstr(s);
    let idx = lean_unbox(i);
    let c = *s.add(idx);
    if c & 0x80 == 0 {
        lean_box(idx + 1)
    } else {
        lean_string_utf8_next_fast_cold(idx, c)
    }
}

extern "C" {
    pub fn lean_utf8_strlen(str: *const u8) -> usize;
    pub fn lean_utf8_n_strlen(str: *const u8, n: usize) -> usize;
    pub fn lean_mk_string_unchecked(s: *const u8, sz: usize, len: usize) -> lean_obj_res;
    pub fn lean_mk_string_from_bytes(s: *const u8, sz: usize) -> lean_obj_res;
    pub fn lean_mk_string_from_bytes_unchecked(s: *const u8, sz: usize) -> lean_obj_res;
    pub fn lean_mk_ascii_string_unchecked(s: *const u8) -> lean_obj_res;
    pub fn lean_mk_string(s: *const u8) -> lean_obj_res;
    pub fn lean_copy_string(s: lean_obj_arg, cap: usize) -> lean_obj_res;
    /// Equivalent to [`lean_copy_string`] but used as a gadget to spot string non-linearities in
    /// profiles. Panics if `s` is marked linear.
    pub fn lean_copy_string_nonlinear(s: lean_obj_arg, cap: usize) -> lean_obj_res;
    /// The slow path of [`lean_string_push`]: copies or grows `s`.
    pub fn lean_string_push_cold(s: lean_obj_arg, c: u32) -> lean_obj_res;
    pub fn lean_string_append(s1: lean_obj_arg, s2: lean_obj_arg) -> lean_obj_res;
    pub fn lean_string_mk(cs: lean_obj_arg) -> lean_obj_res;
    pub fn lean_string_data(s: lean_obj_arg) -> lean_obj_res;
    pub fn lean_string_utf8_get(s: b_lean_obj_arg, i: b_lean_obj_arg) -> u32;
    pub fn lean_string_utf8_get_fast_cold(s: *const u8, i: usize, size: usize, c: u8) -> u32;
    pub fn lean_string_utf8_next(s: b_lean_obj_arg, i: b_lean_obj_arg) -> lean_obj_res;
    pub fn lean_string_utf8_next_fast_cold(i: usize, c: u8) -> lean_obj_res;
    pub fn lean_string_utf8_prev(s: b_lean_obj_arg, i: b_lean_obj_arg) -> lean_obj_res;
    pub fn lean_string_utf8_set(s: lean_obj_arg, i: b_lean_obj_arg, c: u32) -> lean_obj_res;
    pub fn lean_string_utf8_extract(
        s: b_lean_obj_arg,
        b: b_lean_obj_arg,
        e: b_lean_obj_arg,
    ) -> lean_obj_res;
    #[cold]
    pub fn lean_string_eq_cold(s1: b_lean_obj_arg, s2: b_lean_obj_arg) -> bool;
    pub fn lean_string_lt(s1: b_lean_obj_arg, s2: b_lean_obj_arg) -> bool;
    pub fn lean_string_hash(s: b_lean_obj_arg) -> u64;
    pub fn lean_string_of_usize(s: usize) -> lean_obj_res;
    pub fn lean_string_compare(s1: b_lean_obj_arg, s2: b_lean_obj_arg) -> u8;
    pub fn lean_string_memcmp(
        s1: b_lean_obj_arg,
        s2: b_lean_obj_arg,
        lstart: b_lean_obj_arg,
        rstart: b_lean_obj_arg,
        len: b_lean_obj_arg,
    ) -> u8;
    pub fn lean_slice_hash(s: b_lean_obj_arg) -> u64;
    pub fn lean_slice_dec_lt(s1: b_lean_obj_arg, s2: b_lean_obj_arg) -> u8;
}

/// Appends `c` in place when `s` is exclusive and has room, as lean.h does since Lean 4.36;
/// otherwise [`lean_string_push_cold`].
#[inline]
pub unsafe fn lean_string_push(s: lean_obj_arg, c: u32) -> lean_obj_res {
    if lean_is_exclusive(s) {
        let o = lean_to_string(s);
        let sz = (*o).m_size; // includes the terminating NUL
        if sz + 4 <= (*o).m_capacity {
            let d = (lean_string_cstr(s) as *mut u8).add(sz - 1);
            let n = match c {
                0..=0x7f => {
                    *d = c as u8;
                    1
                }
                0x80..=0x7ff => {
                    *d = (0xc0 | (c >> 6)) as u8;
                    *d.add(1) = (0x80 | (c & 0x3f)) as u8;
                    2
                }
                0x800..=0xffff => {
                    *d = (0xe0 | (c >> 12)) as u8;
                    *d.add(1) = (0x80 | ((c >> 6) & 0x3f)) as u8;
                    *d.add(2) = (0x80 | (c & 0x3f)) as u8;
                    3
                }
                _ => {
                    *d = (0xf0 | (c >> 18)) as u8;
                    *d.add(1) = (0x80 | ((c >> 12) & 0x3f)) as u8;
                    *d.add(2) = (0x80 | ((c >> 6) & 0x3f)) as u8;
                    *d.add(3) = (0x80 | (c & 0x3f)) as u8;
                    4
                }
            };
            *d.add(n) = 0;
            (*o).m_size = sz + n;
            (*o).m_length += 1;
            return s;
        }
    }
    lean_string_push_cold(s, c)
}
