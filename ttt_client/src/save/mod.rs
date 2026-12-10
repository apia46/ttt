use std::{fs::File, io::Write, path::PathBuf, sync::LazyLock};

use directories::ProjectDirs;

use crate::game::PlayState;

// NOTE: doesnt work on wasm
static DIRS:LazyLock<ProjectDirs> = LazyLock::new(|| ProjectDirs::from("", "apia", "ttt").unwrap());
static SAVE_PATH:LazyLock<PathBuf> = LazyLock::new(|| {
    let mut path = PathBuf::from(DIRS.data_local_dir());
    std::fs::create_dir_all(&path).unwrap();
    path.push("save");
    path
});

pub fn save(state:&PlayState) -> anyhow::Result<()> {
    let bytes = postcard::to_stdvec(state)?;
    let mut file = File::create(&*SAVE_PATH)?;
    file.write(&bytes)?;
    Ok(())
}
pub fn load() -> anyhow::Result<PlayState> {
    let bytes = std::fs::read(&*SAVE_PATH)?;
    Ok(postcard::from_bytes(&bytes)?)
}

