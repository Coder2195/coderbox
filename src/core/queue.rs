use std::{
  collections::LinkedList,
  sync::{Arc, LazyLock, Mutex},
};

use rand::seq::SliceRandom;

use crate::core::{
  playlist::Playlist,
  queue::RepeatMode::{NoRepeat, RepeatQueue},
  song::Song,
};

#[derive(Debug, PartialEq, Clone)]
pub enum RepeatMode {
  NoRepeat,
  RepeatOne,
  RepeatQueue,
}

impl RepeatMode {
  pub fn cycle(&self) -> RepeatMode {
    match self {
      NoRepeat => RepeatMode::RepeatOne,
      RepeatMode::RepeatOne => RepeatQueue,
      RepeatQueue => NoRepeat,
    }
  }
}

pub struct SongQueue {
  // queue for songs, front play first
  songs: LinkedList<Arc<Mutex<Song>>>,
  // queue/stack depending on if we cycle around, back most recent play
  played_songs: LinkedList<Arc<Mutex<Song>>>,
  repeat_mode: RepeatMode,
  shuffle: bool,
  queue_playlist: Option<Arc<Mutex<Playlist>>>,
}

impl SongQueue {
  pub fn new() -> Self {
    Self {
      songs: LinkedList::new(),
      played_songs: LinkedList::new(),
      repeat_mode: NoRepeat,
      shuffle: false,
      queue_playlist: None,
    }
  }

  pub fn add_song(&mut self, song: Arc<Mutex<Song>>) {
    self.songs.push_back(song);
  }

  pub fn add_song_owned(&mut self, song: Song) {
    self.add_song(Arc::new(Mutex::new(song)));
  }

  pub fn has_next(&mut self) -> bool {
    !self.songs.is_empty()
  }

  pub fn next(&mut self) {
    if let Some(song) = self.songs.pop_front() {
      self.played_songs.push_back(song);
    }
  }

  pub fn has_previous(&self) -> bool {
    !self.played_songs.is_empty()
  }

  pub fn previous(&mut self) {
    if let Some(song) = self.played_songs.pop_back() {
      self.songs.push_front(song);
    } else if self.repeat_mode == RepeatQueue
      && let Some(song) = self.songs.pop_back()
    {
      self.songs.push_front(song);
    }
  }

  pub fn clear(&mut self) -> Option<Arc<Mutex<Song>>> {
    let current_song = self.songs.pop_front();
    self.songs.clear();
    self.played_songs.clear();
    self.queue_playlist = None;
    current_song
  }

  fn populate_songs_shuffled<'a>(
    &mut self,
    songs: impl Iterator<Item = &'a Arc<Mutex<Song>>>,
    current_song: Option<Arc<Mutex<Song>>>,
  ) {
    songs.for_each(|song| {
      if let Some(current_song) = &current_song
        && Arc::ptr_eq(current_song, song)
      {
        self.songs.push_front(song.clone())
      } else {
        self.songs.push_back(song.clone())
      }
    });
  }

  pub fn populate_songs<'a>(
    &mut self,
    songs: impl Iterator<Item = &'a Arc<Mutex<Song>>>,
    current_song: Option<Arc<Mutex<Song>>>,
  ) {
    if self.shuffle {
      let mut song_vec: Vec<&Arc<Mutex<Song>>> = songs.into_iter().collect();
      let mut rng = rand::rng();
      song_vec.shuffle(&mut rng);

      self.populate_songs_shuffled(song_vec.into_iter(), current_song);
    } else {
      self.populate_songs_shuffled(songs, current_song);
    };
  }

  pub fn set_playlist(&mut self, playlist: Arc<Mutex<Playlist>>) {
    let clear_song = self.clear();

    let mut lock = playlist.lock();
    let songs = lock.as_mut().unwrap().songs();
    self.populate_songs(songs, clear_song);
    drop(lock);

    self.queue_playlist = playlist.into();
  }

  pub fn set_shuffle(&mut self, shuffle: bool) {
    self.shuffle = shuffle;
  }

  pub fn shuffle(&self) -> bool {
    self.shuffle
  }

  pub fn current_song(&self) -> Option<Arc<Mutex<Song>>> {
    self.songs.front().cloned()
  }

  pub fn repeat_mode(&self) -> RepeatMode {
    self.repeat_mode.clone()
  }

  pub fn set_repeat_mode(&mut self, repeat_mode: RepeatMode) {
    self.repeat_mode = repeat_mode;
  }

  pub fn currently_playing(&self) -> Option<Arc<Mutex<Song>>> {
    self.songs.front().cloned()
  }
}

pub static SONG_QUEUE: LazyLock<Mutex<SongQueue>> = LazyLock::new(|| Mutex::new(SongQueue::new()));
