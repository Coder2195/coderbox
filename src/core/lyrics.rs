use std::{rc::Rc, time::Duration};

use dioxus::signals::GlobalSignal;
use serde::Deserialize;

use crate::testing::sample_lyrics;

#[derive(Debug, Deserialize)]
pub struct Lyricsfile {
  // pub version: String,
  metadata: Metadata,
  #[serde(default)]
  lines: Vec<Line>,
  pub plain: Option<String>,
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

#[derive(Debug, Deserialize)]
pub struct Metadata {
  #[serde(default)]
  pub instrumental: bool,
  pub duration_ms: Option<u64>,
}

const fn u64_max() -> u64 {
  u64::MAX
}

#[derive(Debug, Deserialize, PartialEq, Clone)]
pub struct Line {
  #[serde(default = "Line::music")]
  pub text: Rc<String>,
  pub start_ms: u64,
  #[serde(default = "u64_max")]
  pub end_ms: u64,
}

impl Line {
  pub fn music() -> Rc<String> {
    Rc::new("♫".to_string())
  }

  pub fn new_rc(text: Rc<String>, start_ms: u64, end_ms: u64) -> Self {
    Self {
      text,
      start_ms,
      end_ms,
    }
  }

  pub fn new(text: String, start_ms: u64, end_ms: u64) -> Self {
    Self::new_rc(Rc::new(text), start_ms, end_ms)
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

pub static LYRICS: GlobalSignal<Option<Lyricsfile>> =
  GlobalSignal::new(|| parse(sample_lyrics::HURRICANE).ok());

fn parse(content: &str) -> Result<Lyricsfile, serde_saphyr::Error> {
  serde_saphyr::from_str(content).map(|mut f: Lyricsfile| {
    f.fill_gaps(2000);
    if let Some(duration_ending) = f.metadata().duration_ms {
      f.establish_ending(duration_ending, 2000);
    }

    f
  })
}
