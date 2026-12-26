//! Git dependencies in a page: there are none to fetch.

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

use anyhow::{Result, ensure};

use crate::plugin::PluginManifest;

pub(crate) struct GitDependencyStore;

#[derive(Clone, Debug)]
pub(crate) struct MaterializedDependency {
    pub(crate) root: PathBuf,
    pub(crate) entry: PathBuf,
}

impl GitDependencyStore {
    pub(crate) fn for_user() -> Result<Self> {
        Ok(Self)
    }

    pub(crate) fn materialize_all(
        &self,
        manifest: &PluginManifest,
    ) -> Result<BTreeMap<String, MaterializedDependency>> {
        ensure!(
            manifest.dependencies().is_empty(),
            "Git dependencies aren't available in the browser"
        );
        Ok(BTreeMap::new())
    }

    pub(crate) fn link_for_editor(
        &self,
        _: &Path,
        _: &BTreeMap<String, MaterializedDependency>,
    ) -> Result<Vec<PathBuf>> {
        Ok(Vec::new())
    }
}
