use crate::core::{playlist::Playlist, song::Song};
use std::{
  collections::LinkedList,
  sync::{Arc, RwLock},
};

pub enum RepeatMode {
  REPEAT_ONE,
  REPEAT_QUEUE,
}

pub struct SongQueue {
  songs: LinkedList<Song>,
  shuffle: bool,
  current_playlist: Option<Arc<RwLock<Playlist>>>,
}
