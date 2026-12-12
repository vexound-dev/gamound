use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("cannot find the home directory")]
    NoHomeDir,

    #[error("cannot read or write to {path:?} path")]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },

    #[error("{path:?} path is not compatible gamound file")]
    Parse {
        path: PathBuf,
        source: toml::de::Error,
    },

    #[error("{path:?} file's schema version is not supported. File has {fver}, supported {cver}")]
    UnsupportedSchemaVersion { path: PathBuf, fver: u32, cver: u32 },

    #[error("cannot serialize the TOML file")]
    Serialize(#[from] toml::ser::Error),
}

pub type Result<T> = std::result::Result<T, Error>;
