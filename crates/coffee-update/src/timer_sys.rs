//! A cancellable, coalesced one-shot on the main run loop; retired builds never reschedule it.

use std::ffi::c_void;

#[repr(C)]
struct Context {
    version: isize,
    info: *mut c_void,
    retain: *const c_void,
    release: *const c_void,
    description: *const c_void,
}
#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    static kCFRunLoopCommonModes: *const c_void;
    fn CFAbsoluteTimeGetCurrent() -> f64;
    fn CFRunLoopGetMain() -> *const c_void;
    fn CFRunLoopTimerCreate(allocator: *const c_void, fire: f64, interval: f64, flags: usize, order: isize, callback: extern "C" fn(*const c_void, *mut c_void), context: *mut Context) -> *const c_void;
    fn CFRunLoopTimerSetTolerance(timer: *const c_void, tolerance: f64);
    fn CFRunLoopAddTimer(run_loop: *const c_void, timer: *const c_void, mode: *const c_void);
    fn CFRunLoopTimerInvalidate(timer: *const c_void);
    fn CFRelease(value: *const c_void);
}

pub(crate) struct Timer(*const c_void);
impl Timer {
    pub fn new(seconds: f64, f: impl Fn() + 'static) -> Self {
        extern "C" fn fire<F: Fn()>(_: *const c_void, info: *mut c_void) {
            // SAFETY: info is the closure allocation kept alive by the timer's context.
            unsafe { (*(info as *const F))(); }
        }
        extern "C" fn release<F>(info: *const c_void) {
            // SAFETY: CF invokes release once after it stops using the context.
            drop(unsafe { Box::from_raw(info as *mut F) });
        }
        fn make<F: Fn() + 'static>(seconds: f64, f: F) -> Timer {
            let mut context = Context { version: 0, info: Box::into_raw(Box::new(f)).cast(), retain: std::ptr::null(), release: release::<F> as *const c_void, description: std::ptr::null() };
            // SAFETY: the context owns the closure until CF releases it; all CF calls are on
            // the main thread, and the returned reference is owned by Timer.
            unsafe {
                let timer = CFRunLoopTimerCreate(std::ptr::null(), CFAbsoluteTimeGetCurrent() + seconds, 0.0, 0, 0, fire::<F>, &mut context);
                assert!(!timer.is_null(), "CFRunLoopTimerCreate failed for the update check");
                CFRunLoopTimerSetTolerance(timer, (seconds * 0.1).min(60.0));
                CFRunLoopAddTimer(CFRunLoopGetMain(), timer, kCFRunLoopCommonModes);
                Timer(timer)
            }
        }
        make(seconds, f)
    }
}
impl Drop for Timer {
    fn drop(&mut self) {
        // SAFETY: this owns one CF timer reference; invalidation cancels a pending wake.
        unsafe { CFRunLoopTimerInvalidate(self.0); CFRelease(self.0); }
    }
}
