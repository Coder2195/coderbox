use std::time::Duration;

use crate::core::player::{POSITION, seek};
use dioxus::prelude::*;

use crate::core::lyrics::Line;

#[derive(PartialEq, Clone, Props)]
pub struct LyricLineProps {
  lyric_line: Line,
  should_scroll: Signal<bool>,
  line_number: usize,
}

#[component]
pub fn LyricLine(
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
      {lyric_line.text.as_str()}
    }
  }
}
