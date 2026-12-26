//! `cap-std` without a filesystem: no directory opens.

use std::{io, path::Path};

pub(crate) struct AmbientAuthority;

pub(crate) fn ambient_authority() -> AmbientAuthority {
    AmbientAuthority
}

pub(crate) mod time {
    pub(crate) enum SystemTime {}

    impl SystemTime {
        pub(crate) fn into_std(self) -> std::time::SystemTime {
            match self {}
        }
    }
}

pub(crate) mod fs {
    use super::*;
    pub(crate) use std::fs::{File, FileType, ReadDir};
    use std::{fs::Permissions, path::PathBuf};

    #[derive(Debug)]
    pub struct Dir(());

    fn unsupported<T>() -> io::Result<T> {
        Err(io::ErrorKind::Unsupported.into())
    }

    pub(crate) enum Metadata {}

    impl Metadata {
        pub(crate) fn file_type(&self) -> FileType {
            match *self {}
        }
        pub(crate) fn len(&self) -> u64 {
            match *self {}
        }
        pub(crate) fn permissions(&self) -> Permissions {
            match *self {}
        }
        pub(crate) fn modified(&self) -> io::Result<time::SystemTime> {
            match *self {}
        }
        pub(crate) fn accessed(&self) -> io::Result<time::SystemTime> {
            match *self {}
        }
        pub(crate) fn created(&self) -> io::Result<time::SystemTime> {
            match *self {}
        }
    }

    impl Dir {
        pub(crate) fn open_ambient_dir(
            _: impl AsRef<Path>,
            _: AmbientAuthority,
        ) -> io::Result<Self> {
            unsupported()
        }
        pub(crate) fn open(&self, _: impl AsRef<Path>) -> io::Result<File> {
            unsupported()
        }
        pub(crate) fn read_dir(&self, _: impl AsRef<Path>) -> io::Result<ReadDir> {
            unsupported()
        }
        pub(crate) fn write(&self, _: impl AsRef<Path>, _: impl AsRef<[u8]>) -> io::Result<()> {
            unsupported()
        }
        pub(crate) fn try_exists(&self, _: impl AsRef<Path>) -> io::Result<bool> {
            unsupported()
        }
        pub(crate) fn metadata(&self, _: impl AsRef<Path>) -> io::Result<Metadata> {
            unsupported()
        }
        pub(crate) fn symlink_metadata(&self, _: impl AsRef<Path>) -> io::Result<Metadata> {
            unsupported()
        }
        pub(crate) fn remove_file(&self, _: impl AsRef<Path>) -> io::Result<()> {
            unsupported()
        }
        pub(crate) fn remove_dir(&self, _: impl AsRef<Path>) -> io::Result<()> {
            unsupported()
        }
        pub(crate) fn create_dir(&self, _: impl AsRef<Path>) -> io::Result<()> {
            unsupported()
        }
        pub(crate) fn create_dir_all(&self, _: impl AsRef<Path>) -> io::Result<()> {
            unsupported()
        }
        pub(crate) fn rename(
            &self,
            _: impl AsRef<Path>,
            _: &Dir,
            _: impl AsRef<Path>,
        ) -> io::Result<()> {
            unsupported()
        }
        pub(crate) fn read_link_contents(&self, _: impl AsRef<Path>) -> io::Result<PathBuf> {
            unsupported()
        }
    }
}
