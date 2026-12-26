//! What stands in for the parts of the runtime a browser page can't have:
//! files, processes and native code. Every one of them answers with an error.

pub(crate) mod cap_std;
pub(crate) mod wait_timeout;

/// QuickJS's clock, in microseconds since the Unix epoch. Defined here, the
/// module needs no `env` import, which a page couldn't resolve.
#[unsafe(no_mangle)]
extern "C" fn __rquickjs_host_now_us() -> f64 {
    js_sys::Date::now() * 1000.0
}
