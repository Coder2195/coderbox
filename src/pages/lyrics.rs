use dioxus::prelude::*;

use crate::{
  components::lyrics::{LyricLine, SyncButton},
  core::lyrics::LYRICS,
};

#[component]
pub fn Lyrics() -> Element {
  let mut should_scroll = Signal::new(true);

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
          if let Some(lyrics) = LYRICS.read().as_ref() {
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
