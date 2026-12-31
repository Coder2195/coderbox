use std::error::Error;

use dioxus::prelude::*;
use tokio::sync::oneshot;

use crate::{
  AppContext,
  core::{
    lyrics::{LyricsResponse, Lyricsfile},
    util::LoadingResult,
  },
};

#[derive(Debug, Clone, PartialEq, Props)]
pub struct LyricsSearchProps {
  lyrics: Signal<LoadingResult<Lyricsfile, Box<dyn Error + Send + Sync>>>,
}

#[component]
pub fn LyricsSearch(LyricsSearchProps { mut lyrics }: LyricsSearchProps) -> Element {
  let AppContext { lyrics_tx }: AppContext = use_context();
  let mut fetch_lyrics: Action<(u32,), ()> = use_action(move |id: u32| {
    let lyrics_tx = lyrics_tx.clone();
    lyrics.set(LoadingResult::Loading);
    async move {
      println!("readying to refetch");
      let (tx, rx) = oneshot::channel::<LyricsResponse>();
      lyrics_tx
        .send((1, id, true, tx))
        .expect("Lyrics tx should not be broken");
      let response = rx.await;
      if let Ok(response) = response {
        *lyrics.write() = response.into();
      }

      dioxus::Ok(())
    }
  });

  if lyrics.read().loading() {
    rsx! {}
  } else {
    rsx! {
       div {
        class: "my-8",
        label {
          r#for: "lyric-search-input",
          class: "text-sm font-bold mr-2",
          "Override Lyrics"
        }
        input {
          type: "number",
          class: "text-sm",
          id: "lyric-search-input",
          onchange: move |e| {
            if let Ok(new_id) = e.value().parse::<u32>() {
              fetch_lyrics.call( new_id);
            }
          }
        }
      }
    }
  }
}
