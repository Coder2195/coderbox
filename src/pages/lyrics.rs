use dioxus::prelude::*;

use crate::core::{
  lyrics::{LyricLine, LYRICS},
  player::{seek, POSITION},
};

#[derive(PartialEq, Clone, Props)]
struct LyricLineProps {
  lyric_line: LyricLine,
}

#[component]
pub fn LyricLine(LyricLineProps { lyric_line }: LyricLineProps) -> Element {
  let current_pos = *POSITION.read();
  let start_pos = lyric_line.start_ms_duration();
  let should_bold = start_pos <= current_pos && current_pos < lyric_line.end_ms_duration();
  let bold_class = if should_bold { "font-bold" } else { "" };

  rsx! {
    button {
      onclick: move |_| {
        seek(start_pos);
      },
      class: "appearance-none border-0 {bold_class} text-3xl",
      {lyric_line.text}
    }
  }
}

#[component]
pub fn Lyrics() -> Element {
  rsx! {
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
                lyrics.lines().iter().map(|line| {
                  rsx! {
                    LyricLine {
                      lyric_line: line.clone()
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
