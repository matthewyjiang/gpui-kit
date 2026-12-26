//! LLRT-backed, authority-free Standard Runtime modules.
//!
//! Privileged modules live behind Shell adapters; this module only registers
//! implementations that cannot bypass the active [`crate::Policy`].
//!
//! So the upstream crates behind `fs`, `net`, `os`, `console` and `fetch` are
//! not dependencies at all. Registering one directly would grant ambient
//! filesystem, process or network authority — the thing [`crate::Capabilities`]
//! exists to prevent — so Shell writes those five itself and depends only on
//! the ones it actually serves: `buffer`, `crypto`, `path`, `url` and `zlib`.

use rquickjs::{Ctx, Result, loader::BuiltinResolver, loader::ModuleLoader};

mod connect;
mod console;
mod encoding;
#[cfg_attr(target_family = "wasm", path = "../../../web/fetch.rs")]
mod fetch;
mod fs;
mod net;
mod os;
mod process;
#[cfg(not(target_family = "wasm"))]
mod websocket;

#[cfg(test)]
pub(super) fn direct_test_http_client()
-> std::result::Result<reqwest::blocking::Client, reqwest::Error> {
    fetch::direct_test_client()
}

/// What `fetch` and the WebSocket handshake send when the script names no
/// `User-Agent`. Some APIs — GitHub's among them — refuse a request without one.
const USER_AGENT: &str = concat!("gpui-shell/", env!("CARGO_PKG_VERSION"));

pub(super) const NAMES: &[&str] = &[
    "buffer",
    "console",
    #[cfg(not(target_family = "wasm"))]
    "crypto",
    "fs/promises",
    "net",
    "os",
    "path",
    "process",
    #[cfg(not(target_family = "wasm"))]
    "url",
    #[cfg(not(target_family = "wasm"))]
    "websocket",
    #[cfg(not(target_family = "wasm"))]
    "zlib",
];

pub(super) fn resolver() -> BuiltinResolver {
    NAMES
        .iter()
        .fold(BuiltinResolver::default(), |resolver, name| {
            resolver.with_module(*name)
        })
}

pub(super) fn loader() -> ModuleLoader {
    let loader = ModuleLoader::default()
        .with_module("buffer", quickjs_jit_stdlib::buffer::BufferModule)
        .with_module("console", console::ConsoleModule)
        .with_module("fs/promises", fs::FsModule)
        .with_module("net", net::NetModule)
        .with_module("os", os::OsModule)
        .with_module("path", quickjs_jit_stdlib::path::PathModule)
        .with_module("process", process::ProcessModule);
    #[cfg(not(target_family = "wasm"))]
    let loader = loader
        .with_module("crypto", quickjs_jit_stdlib::crypto::CryptoModule)
        .with_module("url", quickjs_jit_stdlib::url::UrlModule)
        .with_module("websocket", websocket::WebSocketModule)
        .with_module("zlib", quickjs_jit_stdlib::zlib::ZlibModule);
    loader
}

pub(super) fn install(ctx: &Ctx<'_>) -> Result<()> {
    // Order is significant: URL and Crypto consume Buffer-compatible byte
    // classes installed by the first initializer.
    #[cfg(not(target_family = "wasm"))]
    quickjs_jit_stdlib::init(ctx)?;
    #[cfg(target_family = "wasm")]
    {
        quickjs_jit_stdlib::buffer::init(ctx)?;
        // `File` needs `SystemTime`, which a page doesn't have.
        ctx.globals().remove("File")?;
    }
    console::install(ctx)?;
    encoding::install(ctx)?;
    super::sandbox::install_process(ctx)?;
    fetch::install(ctx)?;
    Ok(())
}
