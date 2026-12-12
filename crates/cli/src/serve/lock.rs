//! Screen lock reader (ST-36 T-4, RG-ST36-3.2, D-2, D-10): read on demand, never watched here.

use arbitre_core::Lock;

/// The lock state now; anything but macOS, or an unreadable session, is `Unreadable`.
pub fn read() -> Lock {
    imp::read()
}

/// The lock reader of `serve`: a sandbox store ignores the screen lock (its agent runs while the pilot is away; ST-167).
pub fn reader(sandbox: bool) -> fn() -> Lock {
    if sandbox { || Lock::Unlocked } else { read }
}

#[cfg(target_os = "macos")]
mod imp {
    use std::ffi::{c_char, c_void};

    use arbitre_core::Lock;

    const UTF8: u32 = 0x0800_0100;

    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGSessionCopyCurrentDictionary() -> *const c_void;
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFStringCreateWithCString(
            alloc: *const c_void,
            s: *const c_char,
            encoding: u32,
        ) -> *const c_void;
        fn CFDictionaryGetValue(dict: *const c_void, key: *const c_void) -> *const c_void;
        fn CFBooleanGetValue(b: *const c_void) -> u8;
        fn CFRelease(o: *const c_void);
    }

    pub fn read() -> Lock {
        // SAFETY: plain CoreFoundation calls; every object we own is released once, the value
        // from `CFDictionaryGetValue` follows the "get" rule (not owned, not released).
        unsafe {
            let dict = CGSessionCopyCurrentDictionary();
            if dict.is_null() {
                // No GUI session.
                return Lock::Unreadable;
            }
            let key = CFStringCreateWithCString(
                std::ptr::null(),
                c"CGSSessionScreenIsLocked".as_ptr(),
                UTF8,
            );
            let locked = if key.is_null() {
                None
            } else {
                let v = CFDictionaryGetValue(dict, key);
                // Absent key: unlocked (S6).
                Some(!v.is_null() && CFBooleanGetValue(v) != 0)
            };
            if !key.is_null() {
                CFRelease(key);
            }
            CFRelease(dict);
            match locked {
                None => Lock::Unreadable,
                Some(true) => Lock::Locked,
                Some(false) => Lock::Unlocked,
            }
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    use arbitre_core::Lock;

    pub fn read() -> Lock {
        Lock::Unreadable
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reader_answers_without_crashing() {
        let l = read();
        // On macOS the answer is the real screen state (locked while the Mac sleeps): no value to pin.
        if !cfg!(target_os = "macos") {
            assert_eq!(l, Lock::Unreadable);
        }
    }

    #[test]
    fn a_sandbox_ignores_the_screen_lock_a_real_store_reads_it() {
        assert_eq!(reader(true)(), Lock::Unlocked);
        assert_eq!(reader(false) as usize, read as fn() -> Lock as usize);
    }
}
