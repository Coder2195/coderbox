use dioxus::prelude::*;
use icons::RefreshCw;

#[derive(PartialEq, Clone, Props)]
pub struct SyncButtonProps {
  should_scroll: Signal<bool>,
}

#[component]
pub fn SyncButton(SyncButtonProps { mut should_scroll }: SyncButtonProps) -> Element {
  if should_scroll() {
    rsx! {}
  } else {
    rsx! {
      button {
        class: "fixed top-8 left-1/2 -translate-1/2 z-50 bg-black px-4 rounded-full text-xl flex gap-2 items-center",
        onclick: move |_| {
          should_scroll.set(true);
          document::eval(r#"document.querySelector(".lyric-line-not-visited")?.scrollIntoView({
            behavior: 'smooth',
            inline: 'center',
            block: 'center'
          });"#);
        },
        RefreshCw {}
        "Sync"
      }
    }
  }
}
