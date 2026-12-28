use std::time::Duration;

use dioxus::prelude::*;
use dioxus_sdk_time::use_interval;
use std::str::FromStr;

use crate::{
  Route,
  core::{
    format::duration_seconds_fmt,
    player::{CAN_SEEK, PAUSED, POSITION, poll_position, seek, toggle_play},
  },
};

use icons::{MicVocal, Pause, Play, Repeat, Shuffle, SkipBack, SkipForward};

#[component]
fn LyricsButton() -> Element {
  let nav = navigator();
  let route: Route = use_route();

  rsx! {
    button {
      onclick: move |_| {
        if route == (Route::Lyrics {}) {
          if nav.can_go_back() {
            nav.go_back();
          } else {
            nav.push(Route::Home {  });
          }
        } else {
          nav.push(Route::Lyrics {  });
        }
      },
      class: "aspect-square h-10",
      MicVocal {  }
    }
  }
}

#[derive(Clone, PartialEq, Props)]
struct SliderProps {
  dragging_position: Signal<Option<f64>>,
  position_seconds: f64,
  length: f64,
}

#[component]
fn Slider(
  SliderProps {
    mut dragging_position,
    position_seconds,
    length,
  }: SliderProps,
) -> Element {
  let can_seek = CAN_SEEK();

  rsx! {
    input {
      r#type: "range",
      class: "w-full pt-2",
      min: 0,
      step: 0.25,
      max: length,
      disabled: !can_seek,
      value: position_seconds,

      oninput: move |e| {
        if let Ok(position) = f64::from_str(e.value().as_str()) {
          *dragging_position.write() = Some(position);
        }
      },

      onchange: move |e| {
        if let Ok(position) = f64::from_str(e.value().as_str()).map(Duration::from_secs_f64) {

          seek(position);

          *dragging_position.write() = None;
        }
      }
    }
  }
}

#[derive(Clone, PartialEq, Props)]
struct TimeRangeProps {
  dragging_position: Signal<Option<f64>>,
  position_seconds: f64,
  length: f64,
}

#[component]
pub fn TimeRange(
  TimeRangeProps {
    dragging_position,
    position_seconds,
    length,
  }: TimeRangeProps,
) -> Element {
  let resolved_position = dragging_position().unwrap_or(position_seconds);

  rsx! {
    div {
      class: "flex items-stretch justify-between text-sm w-full -mb-6 -mt-4",
      span {
        {duration_seconds_fmt(resolved_position)}
      }

      span {
        {duration_seconds_fmt(length)}
      }
    }
  }
}

#[component]
pub fn Controls() -> Element {
  let paused = PAUSED();
  let dragging_position: Signal<Option<f64>> = use_signal(|| None);
  let position_seconds = POSITION().as_secs_f64();
  let length = (3 * 60 + 48) as f64;

  use_interval(Duration::from_secs_f64(0.25), move |_| {
    if dragging_position().is_some() || paused {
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
        class: "flex-1 flex flex-col h-full justify-between",
        Slider { dragging_position, position_seconds, length }
        TimeRange { dragging_position, position_seconds, length }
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
        LyricsButton {  }
      }
    }
  }
}
