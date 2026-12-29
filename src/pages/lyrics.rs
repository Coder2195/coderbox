use std::time::Duration;

use dioxus::prelude::*;
use tokio::time::sleep;

use crate::{
  components::{
    lyrics::{LyricLine, SyncButton},
    ui::LoadingCircle,
  },
  core::{
    lyrics::{Lyricsfile, parse_lyrics},
    util::LoadingResult,
  },
  testing::sample_lyrics,
};

#[component]
pub fn Lyrics() -> Element {
  let mut should_scroll: Signal<bool> = use_signal(|| true);
  let mut lyrics = use_signal(|| LoadingResult::Loading::<Lyricsfile, serde_saphyr::Error>);

  use_future(move || async move {
    sleep(Duration::from_millis(2000)).await;
    *lyrics.write() = parse_lyrics(sample_lyrics::FIREFLIES).into();
  });

  let content = match lyrics.read().as_ref() {
    LoadingResult::Ok(lyrics) => {
      if lyrics.metadata().instrumental {
        rsx! {
          h2 { "No lyrics to show!" }
        }
      } else {
        rsx! {
          div {
            class: "flex justify-center flex-col",
            {
              lyrics.lines().iter().enumerate().map(|(line_number, line)| {
                rsx! {
                  LyricLine {
                    lyric_line: line.clone(),
                    should_scroll,
                    line_number
                  }
                }
              })
            }
          }
        }
      }
    }

    LoadingResult::Err(e) => rsx! {
      h2 { "Error loading lyrics!" }
      code {
        {e.render()}
      }
    },
    LoadingResult::Loading => rsx! {
      div {
        class: "min-h-20 h-[calc(100dvh-16rem)] w-full flex items-center justify-center",

        LoadingCircle {
          class: "w-16 h-16"
        }
      }
    },
  };

  rsx! {
    main {
      onwheel: move |_| {
        *should_scroll.write() = false;
      },

      SyncButton { should_scroll }
      h1 {
        class: "text-center",
        "Lyrics"
      }

      div {
        class: "text-center",
        {
          content
        }
      }
    }
  }
}
