use std::{
  collections::HashMap,
  sync::{Arc, LazyLock, Mutex},
};

use indexmap::{IndexMap, map::Values};
use serde::{Deserialize, Serialize};

use crate::core::song::Song;

#[derive(Serialize, Deserialize)]
pub struct Playlist {
  id: i32,
  name: Arc<str>,
  #[serde(skip)]
  songs: IndexMap<i32, Arc<Mutex<Song>>>,
}

impl Playlist {
  pub fn new(id: i32, name: Arc<str>) -> Self {
    Self {
      id,
      name,
      songs: IndexMap::new(),
    }
  }
  pub fn id(&self) -> i32 {
    self.id
  }

  pub fn name(&self) -> Arc<str> {
    self.name.clone()
  }

  pub fn add_song(&mut self, song: Arc<Mutex<Song>>) {
    let id = song.lock().unwrap().id();
    self.songs.insert(id, song);
  }

  pub fn link(playlist: Arc<Mutex<Playlist>>, song: Arc<Mutex<Song>>) {
    playlist.lock().unwrap().add_song(song.clone());
    song.lock().unwrap().add_to_playlist(playlist);
  }

  pub fn songs(&self) -> Values<'_, i32, Arc<Mutex<Song>>> {
    self.songs.values()
  }
}

pub static PLAYLISTS: LazyLock<Mutex<HashMap<i32, Arc<Mutex<Playlist>>>>> =
  LazyLock::new(|| Mutex::new(HashMap::new()));
