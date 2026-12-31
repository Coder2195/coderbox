use std::{error::Error, sync::Arc, time::Duration};

use async_tempfile::TempFile;
use serde::{Deserialize, Serialize};
use tokio::{
  fs::{self, File},
  io::{AsyncReadExt, AsyncWriteExt},
  runtime::Builder,
  sync::{mpsc::UnboundedReceiver, oneshot},
  task::JoinHandle,
};

use crate::core::location::LYRICS_CACHE_PATH;

#[derive(Debug, Deserialize, Clone, Serialize)]
pub struct Lyricsfile {
  // pub version: String,
  // lrclib id, their lyrics start at 1 which is fire for 0 for unset
  #[serde(default)]
  id: u32,
  metadata: Arc<Metadata>,
  #[serde(default)]
  lines: Vec<Line>,
}

#[derive(Debug, Deserialize, PartialEq, Clone, Serialize)]
pub struct Line {
  #[serde(default = "Line::music")]
  pub text: Arc<str>,
  pub start_ms: u64,
  #[serde(default = "u64_max")]
  pub end_ms: u64,
}

#[derive(Debug, Deserialize, Clone, Serialize)]
pub struct Metadata {
  #[serde(default)]
  pub instrumental: bool,
  pub duration_ms: Option<u64>,
}

impl Lyricsfile {
  pub fn metadata(&self) -> &Metadata {
    &self.metadata
  }

  pub fn lines(&self) -> &Vec<Line> {
    &self.lines
  }

  pub fn lines_mut(&mut self) -> &mut Vec<Line> {
    &mut self.lines
  }

  pub fn establish_ending(&mut self, end_ms: u64, gap_threshold: u64) {
    let lines = self.lines_mut();
    if let Some(last_line) = lines.last_mut() {
      let last_line_end_ms = last_line.end_ms;
      if last_line_end_ms >= end_ms {
        last_line.end_ms = end_ms;

        return;
      }

      if last_line_end_ms + gap_threshold < end_ms {
        lines.push(Line::new_music(last_line_end_ms, end_ms));
      }
    } else {
      lines.push(Line::new_music(0, end_ms));
    }
  }

  pub fn fill_gaps(&mut self, gap_threshold: u64) {
    let lines = self.lines_mut();

    if let Some(first_line) = lines.first() {
      let first_start_ms = first_line.start_ms;
      if first_start_ms > gap_threshold {
        lines.insert(0, Line::new_music(0, first_start_ms));
      }
    } else {
      return;
    }

    for i in (0..lines.len() - 1).rev() {
      lines.get_mut(i + 1).unwrap().check_blank();
      let potential_start = lines[i].end_ms;
      let potential_end = lines[i + 1].start_ms;
      if potential_start == u64::MAX {
        lines[i].end_ms = lines[i + 1].start_ms;
      } else if potential_end - potential_start > gap_threshold {
        lines.insert(i + 1, Line::new_music(potential_start, potential_end));
      }
    }
  }
}

const fn u64_max() -> u64 {
  u64::MAX
}

impl Line {
  pub fn music() -> Arc<str> {
    Arc::from("♫")
  }

  pub fn new_rc(text: Arc<str>, start_ms: u64, end_ms: u64) -> Self {
    Self {
      text,
      start_ms,
      end_ms,
    }
  }

  pub fn new(text: &str, start_ms: u64, end_ms: u64) -> Self {
    Self::new_rc(Arc::from(text), start_ms, end_ms)
  }

  pub fn new_music(start_ms: u64, end_ms: u64) -> Self {
    Self::new_rc(Self::music(), start_ms, end_ms)
  }

  pub fn start_ms_duration(&self) -> Duration {
    Duration::from_millis(self.start_ms)
  }

  pub fn end_ms_duration(&self) -> Duration {
    Duration::from_millis(self.end_ms)
  }

  pub fn check_blank(&mut self) {
    if self.text.trim().is_empty() {
      self.text = Self::music();
    }
  }
}

pub fn parse_lyrics(content: &str) -> Result<Lyricsfile, serde_saphyr::Error> {
  serde_saphyr::from_str(content).map(|mut f: Lyricsfile| {
    f.fill_gaps(2000);
    if let Some(duration_ending) = f.metadata().duration_ms {
      f.establish_ending(duration_ending, 2000);
    }

    f
  })
}

pub fn serialize_lyrics(lyricsfile: &Lyricsfile) -> Result<String, serde_saphyr::SerializeError> {
  serde_saphyr::to_string(lyricsfile)
}

pub type LyricsRequest = (
  i32,
  u32,
  bool,
  oneshot::Sender<Result<Lyricsfile, Box<dyn Error + Send + Sync>>>,
);

pub type LyricsResponse = Result<Lyricsfile, Box<dyn Error + Send + Sync>>;

fn _assert_foo_send(x: &LyricsRequest) -> impl Send + Sync {
  x
}

pub fn lyrics_main(mut rx: UnboundedReceiver<LyricsRequest>) {
  let rt = Builder::new_current_thread().enable_all().build().unwrap();

  rt.block_on(async move {
    let mut active_req: Option<JoinHandle<()>> = None;

    while let Some((song_id, lyric_id, force_search, response_tx)) = rx.recv().await {
      if let Some(handle) = active_req.take() {
        println!("cancelling & starting new search");
        handle.abort();
      }

      active_req = Some(tokio::spawn(async move {
        let lyrics = fetch_lyrics(song_id, lyric_id, force_search).await;
        let _ = response_tx.send(lyrics);
      }));
    }

    if let Some(handle) = active_req.take() {
      handle.abort();
    }
  });
}

#[derive(Deserialize)]
struct LrcGetResponse {
  lyricsfile: String,
}

async fn fetch_lyrics(song_id: i32, lyrics_id: u32, force_search: bool) -> LyricsResponse {
  let lyrics_path = LYRICS_CACHE_PATH.join(format!("{}.yaml", song_id));

  if !force_search {
    if let Ok(mut file) = File::open(&lyrics_path).await {
      let mut buffer = String::new();
      if file.read_to_string(&mut buffer).await.is_ok()
        && let Ok(lyricsfile) = parse_lyrics(&buffer)
      {
        println!("cached lyrics for {} success", song_id);
        return Ok(lyricsfile);
      }
    }
    println!(
      "cached lyrics for {} errored or not found, falling back to network",
      song_id
    );
  }

  let response = reqwest::get(format!("https://lrclib.net/api/get/{}", lyrics_id)).await?;
  let response = response.json::<LrcGetResponse>().await?;
  let mut lyrics = parse_lyrics(&response.lyricsfile)?;
  lyrics.id = lyrics_id;

  if fs::create_dir_all(LYRICS_CACHE_PATH.as_path())
    .await
    .is_ok()
    && let Ok(mut temp_file) = TempFile::new_in(LYRICS_CACHE_PATH.as_path()).await
  {
    if let Ok(serialized) = serialize_lyrics(&lyrics) {
      if temp_file.write_all(&serialized.into_bytes()).await.is_ok()
        && temp_file.persist(&lyrics_path).await.is_ok()
      {
        println!("saved success {}", song_id)
      } else {
        println!("couldn't write {}", song_id)
      }
    } else {
      println!("corrupt serialization {}", song_id)
    }
  } else {
    println!("failed to make temp file {}", song_id);
  }

  println!("fetch lyrics done!");
  Ok(lyrics)
}
