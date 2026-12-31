use std::{error::Error, rc::Rc, time::Duration};

use dioxus::prelude::*;
use serde::Deserialize;
use tokio::sync::oneshot;

use crate::{
  AppContext,
  components::ui::LoadingCircle,
  core::{
    format::duration_seconds_fmt,
    lyrics::{LyricsResponse, Lyricsfile},
    util::LoadingResult,
  },
};

#[derive(Debug, Clone, PartialEq, Props)]
pub struct LyricsSearchProps {
  lyrics: Signal<LoadingResult<Lyricsfile, Box<dyn Error + Send + Sync>>>,
}

#[derive(Debug, Deserialize, Clone, PartialEq, Props)]
#[serde(rename_all = "camelCase")]
struct QueryResult {
  id: u32,
  track_name: Rc<str>,
  artist_name: Rc<str>,
  duration: f64,
  instrumental: bool,
  has_word_sync: bool,
  has_synced_lyrics: bool,
  has_lyricsfile: bool,
}
#[derive(Debug, Clone, PartialEq, Props)]
struct LyricsSearchResultProps {
  query_result: QueryResult,
  fetch_lyrics: Action<(u32,), ()>,
}

#[component]
fn LyricsSearchResult(
  LyricsSearchResultProps {
    query_result:
      QueryResult {
        id,
        track_name,
        artist_name,
        duration,
        instrumental,
        has_word_sync,
        has_synced_lyrics,
        has_lyricsfile,
      },
    mut fetch_lyrics,
  }: LyricsSearchResultProps,
) -> Element {
  rsx! {
    button {
      onclick: move |_| {
        fetch_lyrics.call(id);
      },
      class: "p-1 border rounded-sm w-full",
      strong {
        class: "block",
        "{track_name} - {artist_name}"
      }

      div {
        class: "flex flex-wrap gap-2 justify-center text-sm items-center",
        span {
          "Duration: "
        {duration_seconds_fmt(duration)}
        }
        if has_word_sync {
          span {
            class: "bg-fuchsia-500 px-1 rounded-sm",
            "Word Timed"
          }
        }
        if instrumental {
          span {
            class: "bg-teal-500 px-1 rounded-sm",
            "Instrumental"
          }
        }

      }

      div {
        class: "flex flex-wrap gap-2 justify-center p-2",
        a {
          class: "text-gray-400 text-xs underline",
          href: "https://lrclib.net/tracks/{id}",
          target: "_blank",
          onclick: |e| {
            e.stop_propagation();
          },
          "id #{id}"
        }
      }




    }
  }
}

#[component]
pub fn LyricsSearch(LyricsSearchProps { mut lyrics }: LyricsSearchProps) -> Element {
  let AppContext { lyrics_tx }: AppContext = use_context();
  let fetch_lyrics: Action<(u32,), ()> = use_action(move |id: u32| {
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

  let mut query = use_action(async |query: String| {
    let mut results = reqwest::get(format!("https://lrclib.net/api/v2/search?q={}", query))
      .await?
      .json::<Vec<QueryResult>>()
      .await?;

    results
      .retain(|result| (result.has_synced_lyrics || result.instrumental) && result.has_lyricsfile);

    dioxus::Ok(results)
  });

  let mut show_menu = use_signal(|| false);

  rsx! {
    if !lyrics.read().loading() {
      div {
        class: "my-8 w-full sm:w-3/4 lg:w-1/2 2xl:w-1/3 mx-auto flex gap-4 items-center px-2",
        label {
          r#for: "lyric-search-input",
          class: "text-sm font-bold",
          "Override Lyrics"
        }
        div {
          class: "flex-1 relative",
          input {
            class: "text-sm w-full",
            id: "lyric-search-input",
            onchange: move |e| {
              *show_menu.write() = true;
              query.call(e.value());
            },
          }

          if show_menu() {
            div {
              class: "absolute top-10 left-0 w-full max-h-60 bg-black border p-2 rounded-lg overflow-y-auto flex gap-2 flex-col items-center",

              if query.pending() {
                LoadingCircle {}
              } else if let Some(results) = query.value() {
                if let Ok(results) = results {
                  if results.is_empty() {
                    "Nothing found."
                  } else {
                    for result in results.read().iter() {
                      LyricsSearchResult { key: "{result.id}", query_result:result.clone(), fetch_lyrics }
                    }
                  }
                } else if let Err(e) = results {
                  code {
                    {e.to_string()}
                  }
                }
              }

            }
          }

        }
      }
    }
  }
}
