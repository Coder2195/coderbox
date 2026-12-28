use std::{
  collections::HashMap,
  sync::{Arc, Mutex},
};

use crate::core::playlist::Playlist;

pub struct Song {
  id: i32,
  name: Arc<String>,
  author: Arc<String>,
  playlists: HashMap<i32, Arc<Mutex<Playlist>>>,
}

impl Song {
  pub fn id(&self) -> i32 {
    self.id
  }

  pub fn set_name(&mut self, name: Arc<String>) {
    self.name = name;
  }

  pub fn set_name_string(&mut self, name: String) {
    self.set_name(Arc::new(name));
  }

  pub fn set_author(&mut self, author: Arc<String>) {
    self.author = author;
  }

  pub fn set_author_string(&mut self, author: String) {
    self.set_author(Arc::new(author));
  }

  pub fn add_to_playlist(&mut self, playlist: Arc<Mutex<Playlist>>) {
    let id = playlist.lock().unwrap().id();
    self.playlists.insert(id, playlist);
  }

  pub fn link(playlist: Arc<Mutex<Playlist>>, song: Arc<Mutex<Song>>) {
    Playlist::link(playlist, song)
  }
}
