use dioxus::prelude::*;

/// Home page
#[component]
pub fn Home() -> Element {
  rsx! {
    h1 {
      "Home Page"
    }
  }
}
