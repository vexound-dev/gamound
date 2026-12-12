use std::{
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
};

use directories::ProjectDirs;
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::{Error, Result};

#[derive(Deserialize)]
struct Header {
    schema_version: u32,
}

fn get_project_dirs() -> Result<ProjectDirs> {
    ProjectDirs::from("com", "vexound", "gamound").ok_or(Error::NoHomeDir)
}

pub fn get_settings_path() -> Result<PathBuf> {
    Ok(get_project_dirs()?.config_dir().join("settings.toml"))
}

pub fn get_library_path() -> Result<PathBuf> {
    Ok(get_project_dirs()?.data_dir().join("library.toml"))
}

pub fn save_config<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    let config_str = toml::to_string_pretty(value)?;
    let err_io = |source: std::io::Error| Error::Io {
        path: path.to_path_buf(),
        source,
    };

    let Some(dir) = path.parent() else {
        return Err(err_io(std::io::ErrorKind::InvalidInput.into()));
    };

    fs::create_dir_all(dir).map_err(err_io)?;
    let tmp_filepath = path.with_extension("toml.tmp");

    let mut file = File::create(&tmp_filepath).map_err(err_io)?;
    file.write_all(config_str.as_bytes()).map_err(err_io)?;
    file.sync_all().map_err(err_io)?;
    drop(file);

    fs::rename(&tmp_filepath, path).map_err(err_io)?;

    File::open(dir).and_then(|d| d.sync_all()).map_err(err_io)
}

pub fn load_config<T: DeserializeOwned>(path: &Path) -> Result<T> {
    let config_str = fs::read_to_string(path).map_err(|src| Error::Io {
        path: path.to_path_buf(),
        source: src,
    })?;

    let err_parse = |source| Error::Parse {
        path: path.to_path_buf(),
        source,
    };

    let header: Header = toml::from_str(&config_str).map_err(err_parse)?;
    let cur_ver = crate::schema_version();

    if header.schema_version != cur_ver {
        return Err(Error::UnsupportedSchemaVersion {
            path: path.to_path_buf(),
            fver: header.schema_version,
            cver: cur_ver,
        });
    }

    toml::from_str(&config_str).map_err(err_parse)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Library, sample_library};

    #[test]
    fn library_roundtrip_in_disk() {
        let dir = tempfile::tempdir().unwrap();

        let path = dir.path().join("nested").join("library.toml");
        let lib = sample_library();

        save_config(&path, &lib).unwrap();
        let back: Library = load_config(&path).unwrap();

        assert_eq!(back, lib);
    }

    #[test]
    fn schema_version_mismatch() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("library.toml");

        fs::write(&path, "schema_version = 99\ngames = \"nothing\"\n").unwrap();

        let err = load_config::<Library>(&path).unwrap_err();

        assert!(
            matches!(
                err,
                Error::UnsupportedSchemaVersion {
                    fver: 99,
                    cver: 1,
                    ..
                }
            ),
            "{err:?}"
        )
    }

    #[test]
    fn corrupt_config_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("library.toml");

        let cases = [
            (
                "error in writing process",
                "schema_version = 1\n[[games]]\nid = ",
            ),
            ("no schema version", "games = []\n"),
            ("wrong value type", "schema_version = \"one\""),
        ];

        for (name, test) in cases {
            fs::write(&path, test).unwrap();
            let err = load_config::<Library>(&path).unwrap_err();

            assert!(matches!(err, Error::Parse { .. }), "{name}: {err:?}");
        }
    }

    #[test]
    fn no_temp_config_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("library.toml");

        save_config(&path, &sample_library()).unwrap();

        let names: Vec<std::ffi::OsString> = fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();

        assert_eq!(names, vec![std::ffi::OsString::from("library.toml")]);
    }
}
