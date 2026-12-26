use std::{rc::Rc, time::Duration};

use dioxus::prelude::*;

use crate::core::{
  lyrics::{LYRICS, LyricLine},
  player::{POSITION, seek},
};

#[derive(PartialEq, Clone, Props)]
struct LyricLineProps {
  lyric_line: LyricLine,
  should_scroll: Signal<bool>,
  line_number: usize,
}

#[component]
fn LyricLine(
  LyricLineProps {
    lyric_line,
    mut should_scroll,
    line_number,
  }: LyricLineProps,
) -> Element {
  let current_pos = *POSITION.read();
  let start_pos = lyric_line.start_ms_duration();
  let end_pos = lyric_line.end_ms_duration();
  let should_bold = start_pos <= current_pos && current_pos < end_pos;
  let should_gray = end_pos < current_pos;
  let bold_class = if should_bold { "font-bold" } else { "" };
  let gray_class = if should_gray {
    "text-gray-500"
  } else {
    "lyric-line-not-visited"
  };

  use_effect(move || {
    let _ = *POSITION.read();
    if should_scroll() && should_bold {
      // dioxus version scrolls to the top
      document::eval(&format!(
        r#"document.getElementById("lyric-line-{}").scrollIntoView({{
        behavior: 'smooth',
        inline: 'center',
        block: 'center'
      }});
      "#,
        line_number
      ));
    }
  });

  rsx! {
    button {
      id: "lyric-line-{line_number}",
      onclick: move |_| {
        *should_scroll.write() = true;
        seek(start_pos + Duration::from_millis(50));
      },
      class: "appearance-none border-0 {bold_class} {gray_class} text-3xl block",
      {lyric_line.text}
    }
  }
}

#[derive(PartialEq, Clone, Props)]
struct SyncButtonProps {
  should_scroll: Signal<bool>,
}

#[component]
fn SyncButton(SyncButtonProps { mut should_scroll }: SyncButtonProps) -> Element {
  if should_scroll() {
    rsx! {}
  } else {
    rsx! {
      button {
        class: "fixed top-8 left-1/2 -translate-1/2 z-50 bg-black",
        onclick: move |_| {
          should_scroll.set(true);
          document::eval(r#"document.querySelector(".lyric-line-not-visited")?.scrollIntoView({
            behavior: 'smooth',
            inline: 'center',
            block: 'center'
          });"#);
        },
        "Sync"
      }
    }
  }
}

#[component]
pub fn Lyrics() -> Element {
  let mut should_scroll = Signal::new(true);

  rsx! {
    main {
      class: "h-full overflow-auto relative",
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
