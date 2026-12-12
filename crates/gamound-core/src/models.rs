use std::{collections::BTreeMap, path::PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum GameKind {
    Native,
    Windows,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum GameRunnerKind {
    GeProton,
    ProtonCachyos,
    System,
    Native,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Wrapper {
    Gamescope,
    Mangohud,
    Gamemode,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameRunner {
    pub kind: GameRunnerKind,
    pub version: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    pub runner: GameRunner,
    pub prefix: Option<PathBuf>,
    pub env: BTreeMap<String, String>,
    pub args: Vec<String>,
    pub wrappers: Vec<Wrapper>,
    pub dll_overrides: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Game {
    pub id: u64,
    pub name: String,
    pub kind: GameKind,
    pub exe_path: PathBuf,
    pub install_dir: PathBuf,
    pub profiles: Vec<Profile>,
    pub current_profile: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Library {
    pub schema_version: u32,
    pub games: Vec<Game>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    pub schema_version: u32,
    pub default_runner: Option<GameRunner>,
    pub env: BTreeMap<String, String>,
}

#[cfg(test)]
pub(crate) fn sample_library() -> Library {
    let proton = Profile {
        name: "default".into(),
        runner: GameRunner {
            kind: GameRunnerKind::GeProton,
            version: Some("GE-Proton10-25".into()),
        },
        prefix: Some("/home/u/Games/witcher/prefix".into()),
        env: BTreeMap::from([("DXVK_HUD".into(), "fps".into())]),
        args: vec!["-dx11".into()],
        wrappers: vec![Wrapper::Mangohud, Wrapper::Gamemode],
        dll_overrides: BTreeMap::from([("dxgi".into(), "n,b".into())]),
    };

    let native = Profile {
        name: "default".into(),
        runner: GameRunner {
            kind: GameRunnerKind::Native,
            version: None,
        },
        prefix: None,
        env: BTreeMap::new(),
        args: vec![],
        wrappers: vec![],
        dll_overrides: BTreeMap::new(),
    };

    Library {
        schema_version: crate::schema_version(),
        games: vec![
            Game {
                id: 1,
                name: "The Witcher 3".into(),
                kind: GameKind::Windows,
                exe_path: "/home/u/Games/witcher/bin/witcher3.exe".into(),
                install_dir: "/home/u/Games/witcher".into(),
                profiles: vec![proton],
                current_profile: "default".into(),
            },
            Game {
                id: 2,
                name: "Factorio".into(),
                kind: GameKind::Native,
                exe_path: "/home/u/Games/factorio/bin/x64/factorio".into(),
                install_dir: "/home/u/Games/factorio".into(),
                profiles: vec![native],
                current_profile: "default".into(),
            },
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn library_round_trip() {
        let lib = sample_library();
        let text = toml::to_string_pretty(&lib).unwrap();
        let back: Library = toml::from_str(&text).unwrap();
        assert_eq!(back, lib);
    }

    #[test]
    fn kebab_case_enum() {
        let text = toml::to_string_pretty(&sample_library()).unwrap();
        assert!(text.contains(r#"kind = "ge-proton""#), "{text}");
        assert!(text.contains(r#"kind = "windows""#), "{text}");
    }
}
