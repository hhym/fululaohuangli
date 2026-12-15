//! 摇一摇：安卓直接读 NDK 的 `ASensor*` 加速度计（不经 Java，也不需要权限），
//! 桌面上按空格键模拟，方便在电脑上核对摇签筒动画。
//!
//! 对外暴露：`start()` 起后台线程、`bump()` 记一次抖动、`level()` 取衰减后的强度、
//! `is_shaking()` 判断「是不是真的在摇」（单次轻碰不算）。

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::OnceLock;
use std::time::Instant;

/// 最近一次抖动强度（0..1 的 f32，按位存）
static LEVEL: AtomicU32 = AtomicU32::new(0);
/// 记录时刻（毫秒，进程内单调）
static AT: AtomicU64 = AtomicU64::new(0);
/// 连续脉冲计数：间隔在 350 ms 内的脉冲才累加，单次轻碰只会是 1
static RUN: AtomicU32 = AtomicU32::new(0);
/// 最近一次脉冲时刻
static RUN_AT: AtomicU64 = AtomicU64::new(0);
/// 这一串连续脉冲的起点
static RUN_START: AtomicU64 = AtomicU64::new(0);
static T0: OnceLock<Instant> = OnceLock::new();

fn now_ms() -> u64 {
    T0.get_or_init(Instant::now).elapsed().as_millis() as u64
}

/// 记一次抖动；`v` 是 0..1 的强度
pub fn bump(v: f32) {
    let v = v.clamp(0.0, 1.0);
    let old = f32::from_bits(LEVEL.load(Ordering::Relaxed));
    // 同一时刻取大的那次，避免一帧里多次事件互相覆盖
    if v >= old {
        LEVEL.store(v.to_bits(), Ordering::Relaxed);
    }
    let now = now_ms();
    AT.store(now, Ordering::Relaxed);

    // 连续性判据：点一下屏幕也会给加速度计一记脉冲，所以只认「连续几下」
    let prev = RUN.load(Ordering::Relaxed);
    let run = if now.saturating_sub(RUN_AT.load(Ordering::Relaxed)) < 350 {
        prev + 1
    } else {
        RUN_START.store(now, Ordering::Relaxed);
        1
    };
    RUN.store(run, Ordering::Relaxed);
    RUN_AT.store(now, Ordering::Relaxed);
}

/// 是不是真的在摇。
///
/// 点一下屏幕、磕一下桌子都会给加速度计一记（甚至连着几记）大脉冲，
/// 所以除了「连续 6 记」，还要求这一串脉冲本身持续 0.28 秒以上——
/// 轻碰只有几十毫秒，真摇一下至少三百毫秒。
pub fn is_shaking() -> bool {
    static FORCE: OnceLock<Option<f32>> = OnceLock::new();
    let forced = *FORCE.get_or_init(|| {
        std::env::var("FLH_SHAKE")
            .ok()
            .and_then(|s| s.trim().parse::<f32>().ok())
            .map(|v| v.clamp(0.0, 1.0))
    });
    if let Some(f) = forced {
        return f > 0.14;
    }
    let now = now_ms();
    let last = RUN_AT.load(Ordering::Relaxed);
    RUN.load(Ordering::Relaxed) >= 6
        && now.saturating_sub(last) < 400
        && last.saturating_sub(RUN_START.load(Ordering::Relaxed)) >= 280
}

/// 当前有效强度：约 0.45 秒线性衰减到 0
pub fn level() -> f32 {
    // 桌面调试用：FLH_SHAKE=0.8 直接把强度钉住，方便截图核对动画
    static FORCE: OnceLock<f32> = OnceLock::new();
    let forced = *FORCE.get_or_init(|| {
        std::env::var("FLH_SHAKE")
            .ok()
            .and_then(|s| s.trim().parse::<f32>().ok())
            .map(|v| v.clamp(0.0, 1.0))
            .unwrap_or(-1.0)
    });
    if forced >= 0.0 {
        return forced;
    }
    let v = f32::from_bits(LEVEL.load(Ordering::Relaxed));
    if v <= 0.0 {
        return 0.0;
    }
    let age = now_ms().saturating_sub(AT.load(Ordering::Relaxed)) as f32 / 1000.0;
    (v - age * 2.2).max(0.0)
}

/// 起传感器线程；桌面端什么都不做（用空格键模拟）
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub fn start() {
    #[cfg(target_os = "android")]
    {
        std::thread::spawn(|| unsafe { android::run() });
    }
}

#[cfg(target_os = "android")]
mod android {
    use super::bump;
    use std::ffi::{c_char, c_void};

    const ASENSOR_TYPE_ACCELEROMETER: i32 = 1;
    const ALOOPER_PREPARE_ALLOW_NON_CALLBACKS: i32 = 1;

    /// android/sensor.h：开头 24 字节头 + 64 字节联合体 + 4 + 12，合计 104
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct ASensorEvent {
        version: i32,
        sensor: i32,
        type_: i32,
        reserved0: i32,
        timestamp: i64,
        data: [f32; 16],
        flags: u32,
        reserved1: [i32; 3],
    }

    impl Default for ASensorEvent {
        fn default() -> Self {
            Self {
                version: 0,
                sensor: 0,
                type_: 0,
                reserved0: 0,
                timestamp: 0,
                data: [0.0; 16],
                flags: 0,
                reserved1: [0; 3],
            }
        }
    }

    #[link(name = "android")]
    unsafe extern "C" {
        fn ASensorManager_getInstanceForPackage(name: *const c_char) -> *mut c_void;
        fn ASensorManager_getDefaultSensor(mgr: *mut c_void, ty: i32) -> *const c_void;
        fn ASensorManager_createEventQueue(
            mgr: *mut c_void,
            looper: *mut c_void,
            ident: i32,
            callback: *const c_void,
            data: *mut c_void,
        ) -> *mut c_void;
        fn ASensorEventQueue_enableSensor(q: *mut c_void, s: *const c_void) -> i32;
        fn ASensorEventQueue_setEventRate(q: *mut c_void, s: *const c_void, usec: i32) -> i32;
        fn ASensorEventQueue_getEvents(q: *mut c_void, ev: *mut ASensorEvent, n: usize) -> isize;
        fn ALooper_prepare(opts: i32) -> *mut c_void;
        fn ALooper_pollOnce(
            timeout_ms: i32,
            fd: *mut i32,
            events: *mut i32,
            data: *mut *mut c_void,
        ) -> i32;
    }

    pub unsafe fn run() {
        // getInstanceForPackage 要求 API 26+，正好是我们包的 minSdk
        let mgr = unsafe { ASensorManager_getInstanceForPackage(c"com.hhym.laohuangli".as_ptr()) };
        if mgr.is_null() {
            return;
        }
        let sensor = unsafe { ASensorManager_getDefaultSensor(mgr, ASENSOR_TYPE_ACCELEROMETER) };
        if sensor.is_null() {
            return;
        }
        // 这个线程自己 prepare 一个 looper，轮询式取事件，不需要回调
        let looper = unsafe { ALooper_prepare(ALOOPER_PREPARE_ALLOW_NON_CALLBACKS) };
        if looper.is_null() {
            return;
        }
        let q = unsafe {
            ASensorManager_createEventQueue(
                mgr,
                looper,
                8,
                std::ptr::null(),
                std::ptr::null_mut(),
            )
        };
        if q.is_null() {
            return;
        }
        if unsafe { ASensorEventQueue_enableSensor(q, sensor) } < 0 {
            return;
        }
        // 20 ms 一个采样点，50 Hz 够摇动识别，也不至于白耗电
        unsafe {
            ASensorEventQueue_setEventRate(q, sensor, 20_000);
        }

        let mut ev = ASensorEvent::default();
        let mut prev: Option<[f32; 3]> = None;
        loop {
            unsafe {
                ALooper_pollOnce(200, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
            }
            loop {
                let n = unsafe { ASensorEventQueue_getEvents(q, &mut ev, 1) };
                if n <= 0 {
                    break;
                }
                if ev.type_ != ASENSOR_TYPE_ACCELEROMETER {
                    continue;
                }
                let a = [ev.data[0], ev.data[1], ev.data[2]];
                if let Some(p) = prev {
                    // 用相邻采样的差值判抖：重力是常量，做差就抵消了
                    let dx = a[0] - p[0];
                    let dy = a[1] - p[1];
                    let dz = a[2] - p[2];
                    let d = (dx * dx + dy * dy + dz * dz).sqrt();
                    // 4.0 m/s² 起步：轻碰、走路晃手都不够，得真挥起来
                    if d > 4.0 {
                        bump(((d - 4.0) / 14.0).clamp(0.0, 1.0));
                    }
                }
                prev = Some(a);
            }
        }
    }
}
