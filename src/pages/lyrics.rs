use dioxus::prelude::*;

use crate::{
  components::lyrics::{LyricLine, SyncButton},
  core::lyrics::parse_lyrics,
  testing::sample_lyrics,
};

#[component]
pub fn Lyrics() -> Element {
  let mut should_scroll = Signal::new(true);

  let lyrics = Signal::new(parse_lyrics(sample_lyrics::FIREFLIES).ok());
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
          if let Some(lyrics) = lyrics.read().as_ref() {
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
          } else {
            rsx! {
              h2 { "No lyrics to show!" }
            }
          }
        }
      }
    }
  }
}
