use std::sync::{Arc, Mutex};

use indexmap::{IndexMap, map::Values};

use crate::core::song::Song;

pub struct Playlist {
  id: i32,
  title: Arc<String>,
  songs: IndexMap<i32, Arc<Mutex<Song>>>,
}

impl Playlist {
  pub fn id(&self) -> i32 {
    self.id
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
