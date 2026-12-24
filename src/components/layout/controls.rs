use std::time::Duration;

use dioxus::prelude::*;
use dioxus_sdk_time::use_interval;
use std::str::FromStr;

use crate::core::player::{pause, play, poll_position, seek, CAN_SEEK, PAUSED, POSITION};

#[component]
pub fn Controls() -> Element {
  let paused = *PAUSED.read();
  let can_seek = *CAN_SEEK.read();
  let mut should_poll = use_signal(|| true);
  let length = 3 * 60 + 48;

  use_interval(Duration::from_secs_f64(0.25), move |_| {
    if !*should_poll.read() {
      return;
    }
    poll_position();
  });

  rsx! {
    div {
      class: "h-24 flex gap-4 w-[calc(100%-1rem)] mx-auto",
      div {
        class: "w-1/4",

        p {
          "Fireflies"
        }
        p {
          "Author"
        }
      }
      div {
        class: "flex-1 flex flex-col",

        input {
          r#type: "range",
          class: "w-11/12 h-10",
          min: 0,
          step: 0.25,
          max: length,
          disabled: !can_seek,
          value: POSITION.read().as_secs_f64(),

          onpointerdown: move |_| {
            should_poll.set(false);
          },
          onpointerup: move |_| {
            should_poll.set(true);
          },

          onchange: |e| {
            if let Ok(position) = f64::from_str(e.value().as_str()).map(Duration::from_secs_f64) {
              seek(position);
            }
          }
        }

        div {
          class: "flex justify-center",
          button {
            onclick: move |_| {
              if paused {
                play();
              } else {
                pause();
              }
            },
            {
              if paused { "Resume" } else { "Pause" }
            }
          }
        }
      }

      div {
        class: "w-1/4"
      }
    }
  }
}
