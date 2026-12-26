//! `rquickjs_jit` without the JIT: the interpreter alone, for a build without
//! the `jit` feature, and for a page, which can't run native code.

use std::ops::Deref;

use anyhow::Result;
use rquickjs::Runtime;

pub(crate) enum Jit {}

impl Jit {
    pub(crate) fn is_suspended(&self) -> bool {
        match *self {}
    }
    pub(crate) fn suspend(&self) -> Result<()> {
        match *self {}
    }
    pub(crate) fn resume(&self) -> Result<()> {
        match *self {}
    }
}

pub(crate) struct JitConfig;

impl JitConfig {
    pub(crate) fn builder() -> Self {
        Self
    }
    #[cfg(debug_assertions)]
    pub(crate) fn call_threshold(self, _: u32) -> Self {
        self
    }
    #[cfg(debug_assertions)]
    pub(crate) fn loop_threshold(self, _: u32) -> Self {
        self
    }
    pub(crate) fn build(self) -> Result<Self> {
        Ok(self)
    }
}

pub(crate) struct JitRuntime(Runtime);

impl JitRuntime {
    pub(crate) fn builder() -> JitRuntimeBuilder {
        JitRuntimeBuilder
    }
    pub(crate) fn has_jit(&self) -> bool {
        false
    }
    pub(crate) fn jit(&self) -> &Jit {
        unreachable!("asked for the JIT of an interpreter")
    }
}

impl Deref for JitRuntime {
    type Target = Runtime;

    fn deref(&self) -> &Runtime {
        &self.0
    }
}

pub(crate) struct JitRuntimeBuilder;

impl JitRuntimeBuilder {
    pub(crate) fn config(self, _: JitConfig) -> Self {
        self
    }
    pub(crate) fn build(self) -> rquickjs::Result<JitRuntime> {
        Runtime::new().map(JitRuntime)
    }
}
