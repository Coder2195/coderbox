use std::time::Duration;

use dioxus::prelude::*;
use dioxus_router::components::Link;
use dioxus_sdk_time::use_interval;
use std::str::FromStr;

use crate::{
  core::player::{poll_position, seek, toggle_play, CAN_SEEK, PAUSED, POSITION},
  Route,
};

use icons::{MicVocal, Pause, Play, Repeat, Shuffle, SkipBack, SkipForward};

#[component]
pub fn Controls() -> Element {
  let paused = *PAUSED.read();
  let can_seek = *CAN_SEEK.read();
  let mut should_poll = use_signal(|| true);
  let length = 3 * 60 + 48;

  use_interval(Duration::from_secs_f64(0.25), move |_| {
    if !*should_poll.read() || paused {
      return;
    }
    poll_position();
  });

  rsx! {
    div {
      class: "h-24 flex gap-4 w-[calc(100%-2rem)] mx-auto my-4 border p-2 rounded-xl",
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
          class: "w-full h-10",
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
          class: "flex justify-center gap-2",

          button {
            class: "aspect-square h-10",
            Shuffle {}
          }
          button {
            class: "aspect-square h-10",
            SkipBack {}
          }
          button {
            class: "aspect-square h-10",
            onclick: |_| {
              toggle_play();
            },
            {
              if paused {
                rsx! {
                  Play {  }
                }
              } else {
                rsx! {
                  Pause {  }
                }
              }
            }
          }
          button {
            class: "aspect-square h-10",
            SkipForward {}
          }
          button {
            class: "aspect-square h-10",
            Repeat {}
          }
        }
      }

      div {
        class: "w-1/4 flex justify-center items-center",
        Link {
          to: Route::Lyrics {},
          class: "button aspect-square h-10",
          MicVocal {  }
        }
      }
    }
  }
}
