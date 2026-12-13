use std::{fs::File, io::Write, path::PathBuf, sync::LazyLock, time::{Duration, Instant}};

use directories::ProjectDirs;
use jiff::Timestamp;

use crate::game::PlayState;

const AUTOSAVE_INTERVAL:Duration = Duration::from_mins(5);

// NOTE: doesnt work on wasm
static DIRS:LazyLock<ProjectDirs> = LazyLock::new(|| ProjectDirs::from("", "apia", "ttt").unwrap());
static SAVES_PATH:LazyLock<PathBuf> = LazyLock::new(|| {
    let path = PathBuf::from(DIRS.data_local_dir());
    std::fs::create_dir_all(&path).unwrap();
    path
});

pub struct SaveState {
    save_path: PathBuf,
    session_started: Instant,
    previous_autosave: Duration,
}

impl SaveState {
    #[must_use]
    pub fn new() -> Self {
        let mut save_path = SAVES_PATH.clone();
        save_path.push(Timestamp::now().round((jiff::Unit::Second, 1)).unwrap().to_string() + ".ttt");
        SaveState { save_path, session_started: Instant::now(), previous_autosave: Duration::default() }
    }

    #[must_use]
    pub fn from_path(save_path:PathBuf) -> Self {
        SaveState { save_path, session_started: Instant::now(), previous_autosave: Duration::default() }
    }

    pub fn process(&mut self, state:&PlayState) {
        if crate::app::tick(&self.session_started, &mut self.previous_autosave, &AUTOSAVE_INTERVAL).is_some() {
            if let Err(e) = self.save(state) { println!("{e:?}"); }
        }
    }

    #[must_use]
    pub fn save(&self, state:&PlayState) -> anyhow::Result<()> {
        let bytes = postcard::to_stdvec(state)?;
        let mut file = File::create(&self.save_path)?;
        file.write(&bytes)?;
        Ok(())
    }
}

#[must_use]
pub fn load(save_path:PathBuf) -> anyhow::Result<(PlayState, SaveState)> {
    let bytes = std::fs::read(&save_path)?;
    Ok((postcard::from_bytes(&bytes)?, SaveState::from_path(save_path)))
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

