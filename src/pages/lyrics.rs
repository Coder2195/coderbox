use std::time::Duration;

use dioxus::prelude::*;
use subtitler::{Subtitle, SubtitleFormat};

use crate::core::{
  lyrics::LYRICS,
  player::{seek, POSITION},
};

#[derive(PartialEq, Clone, Props)]
struct LyricLineProps {
  subtitle: Subtitle,
}

#[component]
pub fn LyricLine(LyricLineProps { subtitle }: LyricLineProps) -> Element {
  let current_pos = *POSITION.read();
  let start_pos = Duration::from_millis(subtitle.start);
  let should_bold = start_pos <= current_pos && current_pos < Duration::from_millis(subtitle.end);
  let bold_class = if should_bold { "font-bold" } else { "" };

  rsx! {
    button {
      onclick: move |_| {
        seek(start_pos);
      },
      class: "appearance-none border-0 {bold_class} text-3xl",
      {subtitle.plaintext()}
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
      {
        if let Some(lyrics) = LYRICS.read().as_ref() {
          rsx! {
            div {
              class: "flex justify-center flex-col",
              {
                lyrics.subtitles().iter().map(|subtitle| {
                  rsx! {
                    LyricLine {
                      subtitle: subtitle.clone()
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
