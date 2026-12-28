use std::{fs::File, io::{Read, Write}, path::{Path, PathBuf}, sync::LazyLock, time::{Duration, Instant}};

use directories::ProjectDirs;
use jiff::Timestamp;
use num_enum::{IntoPrimitive, TryFromPrimitive};
use serde::{Deserialize, Serialize};

use crate::game::PlayState;

const AUTOSAVE_INTERVAL:Duration = Duration::from_mins(5);

// NOTE: doesnt work on wasm
static DIRS:LazyLock<ProjectDirs> = LazyLock::new(|| ProjectDirs::from("", "apia", "ttt").unwrap());
static SAVES_PATH:LazyLock<PathBuf> = LazyLock::new(|| {
    let path = PathBuf::from(DIRS.data_local_dir());
    std::fs::create_dir_all(&path).unwrap();
    path
});
static CONFIG_PATH:LazyLock<PathBuf> = LazyLock::new(|| {
    let mut path = PathBuf::from(DIRS.config_local_dir());
    std::fs::create_dir_all(&path).unwrap();
    path.push("config.toml");
    path
});

pub static CONFIG:LazyLock<Config> = LazyLock::new(|| Config::new() );

#[derive(Serialize, Deserialize)]
pub struct Config {
    #[serde(default="default_server_url")]
    pub server_url: String,
}

fn default_server_url() -> String {
    if cfg!(debug_assertions) { "ws://127.0.0.1:8032" } else { "wss://apia.encodeco.de/ttt" }.into()
}

impl Config {
    fn new() -> Self {
        let mut file = File::options().read(true).write(true).create(true).open(&*CONFIG_PATH).unwrap();
        let mut bytes = vec![];
        file.read(&mut bytes).unwrap();
        let config = toml::from_slice(&bytes).unwrap();
        config
    }
}

pub struct SaveState {
    save_path: PathBuf,
    session_started: Instant,
    previous_autosave: Duration,
    start_time: Timestamp,
}

pub fn open_config_file() -> anyhow::Result<()> {
    Ok(open::that_detached(&*CONFIG_PATH)?)
}

pub fn open_saves_directory() -> anyhow::Result<()> {
    Ok(open::that_detached(&*SAVES_PATH)?)
}

fn new_save_path() -> PathBuf {
    let mut save_path = SAVES_PATH.clone();
    match save_files() {
        Ok(paths) => {
            let mut number = 0_usize;
            for path in paths {
                if let Some(name) = path.file_prefix().and_then(|s| s.to_str()) {
                    let Some((a, b)) = name.split_at_checked(4) else { continue };
                    if a != "game" { continue }
                    let Ok(compare_number) : Result<usize, _> = b.parse() else { continue };
                    number = number.max(compare_number);
                }
            }
            number += 1;
            save_path.push(&format!("game{number}.ttt"));
        },
        Err(e) => {
            println!("{e:?}");
            save_path.push("game1.ttt");
        }
    }
    save_path
}

impl SaveState {
    #[must_use]
    pub fn new() -> Self {
        let save_path = new_save_path();
        SaveState { save_path, session_started: Instant::now(), previous_autosave: Duration::default(), start_time: Timestamp::now() }
    }

    pub fn process(&mut self, play_state:&PlayState) {
        if crate::app::tick(&self.session_started, &mut self.previous_autosave, &AUTOSAVE_INTERVAL).is_some() {
            if let Err(e) = self.save(play_state) { println!("{e:?}"); }
        }
    }

    #[must_use]
    pub fn save(&self, state:&PlayState) -> anyhow::Result<()> {
        let mut file = File::create(&self.save_path)?;
        let metadata = Metadata {
            start_time: self.start_time,
            save_time: Timestamp::now(),
            layers: state.board.layers,
            dynamic_board_size: state.expand_denied(),
            turns: state.turns(),
        };
        file.write(&[SaveFormat::V0_1_0.into()])?;
        let metadata = postcard::to_stdvec(&metadata)?;
        file.write(&(metadata.len() as u32).to_le_bytes())?;
        file.write(&metadata)?;
        let state = postcard::to_stdvec(state)?;
        file.write(&state)?;
        Ok(())
    }
}

#[derive(Serialize, Deserialize, IntoPrimitive, TryFromPrimitive)]
#[repr(u8)]
pub enum SaveFormat { V0_1_0 }

#[derive(Serialize, Deserialize)]
pub struct Metadata {
    pub start_time: Timestamp,
    pub save_time: Timestamp,
    pub layers: usize,
    pub dynamic_board_size: bool,
    pub turns: usize,
}

#[must_use]
pub fn read_metadata(path:&Path) -> anyhow::Result<Metadata> {
    Ok(metadata(path)?.1)
}

#[must_use]
fn metadata(path:&Path) -> anyhow::Result<(SaveFormat, Metadata, File)> {
    let mut file = File::open(path)?;
    let mut save_format = [0; 1];
    file.read_exact(&mut save_format)?;
    let save_format = SaveFormat::try_from_primitive(save_format[0])?;
    match save_format {
        SaveFormat::V0_1_0 => {
            let mut metadata_len = [0; 4];
            file.read_exact(&mut metadata_len)?;
            let mut metadata = vec![0; u32::from_le_bytes(metadata_len) as usize];
            file.read_exact(&mut metadata)?;
            let metadata = postcard::from_bytes(&metadata)?;
            Ok((save_format, metadata, file))
        }
    }
}

#[must_use]
pub fn load(save_path:PathBuf) -> anyhow::Result<(PlayState, SaveState)> {
    let (save_format, metadata, mut file) = metadata(&save_path)?;
    match save_format {
        SaveFormat::V0_1_0 => {
            let mut state = vec![];
            file.read_to_end(&mut state)?;
            Ok((postcard::from_bytes(&state)?, SaveState {
                save_path, session_started: Instant::now(),
                previous_autosave: Duration::default(), start_time: metadata.start_time
            }))
        }
    }
}

#[must_use]
pub fn save_files() -> anyhow::Result<Vec<PathBuf>> {
    let mut files = vec![];
    for entry in std::fs::read_dir(&*SAVES_PATH)? {
        let entry = entry?;
        if !entry.file_type()?.is_file() { continue }
        let path = entry.path();
        let Some(extension) = path.extension().and_then(|s| s.to_str()) else { continue };
        if extension != "ttt" { continue }
        files.push(path);
    }
    Ok(files)
}

