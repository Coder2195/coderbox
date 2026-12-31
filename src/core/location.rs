use std::{
  path::{Path, PathBuf},
  sync::LazyLock,
};

use directories::ProjectDirs;

pub static PROJECT_DIRS: LazyLock<ProjectDirs> =
  LazyLock::new(|| ProjectDirs::from("dev", "coder2195", "Coderbox").expect("lacking dir api"));

pub static CONFIG_PATH: LazyLock<PathBuf> = LazyLock::new(|| PROJECT_DIRS.config_dir().to_owned());
pub static DATA_PATH: LazyLock<PathBuf> = LazyLock::new(|| PROJECT_DIRS.data_dir().to_owned());
pub static DATABASE_PATH: LazyLock<PathBuf> = LazyLock::new(|| DATA_PATH.join("coderbox.db"));
pub static LYRICS_CACHE_PATH: LazyLock<PathBuf> = LazyLock::new(|| DATA_PATH.join("lyrics/"));
