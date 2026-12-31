use std::error::Error;

use dioxus::prelude::*;
use tokio::sync::oneshot;

use crate::{
  AppContext,
  components::{
    lyrics::{LyricLine, LyricsSearch, SyncButton},
    ui::LoadingCircle,
  },
  core::{
    lyrics::{LyricsResponse, Lyricsfile},
    util::LoadingResult,
  },
};

#[component]
pub fn Lyrics() -> Element {
  let mut should_scroll: Signal<bool> = use_signal(|| true);
  let mut lyrics =
    use_signal(|| LoadingResult::Loading::<Lyricsfile, Box<dyn Error + Send + Sync>>);
  let AppContext { lyrics_tx }: AppContext = use_context();

  use_future(move || {
    let lyrics_tx = lyrics_tx.clone();
    async move {
      let (tx, rx) = oneshot::channel::<LyricsResponse>();
      lyrics_tx
        .send((1, 38194545, false, tx))
        .expect("Lyrics tx should not be broken");
      let response = rx.await;
      if let Ok(response) = response {
        *lyrics.write() = response.into();
      }
    }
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
        {e.to_string()}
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
      class: "text-center",
      onwheel: move |_| {
        *should_scroll.write() = false;
      },

      SyncButton { should_scroll }


      h1 {
        "Lyrics"
      }

      LyricsSearch { lyrics }
      {content}
    }
  }
}
